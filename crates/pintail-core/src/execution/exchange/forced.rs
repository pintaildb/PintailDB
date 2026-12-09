//! Forced exchanges, a test mode (`docs/DISTRIBUTED.md` §9): with `PINTAIL_FORCE_EXCHANGE=N` in the environment,
//! every hash aggregate that groups by columns runs as `N` copies, one for each partition of a hash exchange on its
//! group columns, in fragments over the in-memory transport, and [`PhysicalFragmentGather`] hands on what they
//! produced. Results must not change: the corpus run in this mode checks the exchange path on real plans before
//! the distributed planner (phase 3) places exchanges itself.

use super::{
    ExchangeId, ExchangeSpec, ExchangeTransport, Fragment, InMemoryTransport, Partitioning, PhysicalExchangeSink,
    PhysicalExchangeSource, run_fragments,
};
use crate::execution::execute_plan_with;
use crate::execution::physical::{PhysicalOperator, SourceState};
use crate::planner::expression::{BoundExpr, BoundExprKind};
use parking_lot::Mutex;
use pintail_common::Result;
use pintail_common::column_data::ColumnDataCollection;
use pintail_common::types::LogicalType;
use pintail_common::vector::DataChunk;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

/// The environment variable that turns the mode on, with the number of partitions.
pub const FORCE_EXCHANGE_VARIABLE: &str = "PINTAIL_FORCE_EXCHANGE";

/// What a forced exchange holds before its producer pauses: small, so that the corpus exercises backpressure.
pub const FORCED_BYTE_CAP: usize = 64 << 10;

thread_local! {
    /// what a test sets in place of the environment variable
    static OVERRIDE: Cell<Option<Option<usize>>> = const { Cell::new(None) };
}

/// How many partitions forced exchanges have, or `None` when the mode is off.
pub fn forced_partitions() -> Option<usize> {
    static FROM_ENVIRONMENT: OnceLock<Option<usize>> = OnceLock::new();
    OVERRIDE.with(Cell::get).unwrap_or_else(|| {
        *FROM_ENVIRONMENT.get_or_init(|| {
            std::env::var(FORCE_EXCHANGE_VARIABLE)
                .ok()
                .and_then(|n| n.trim().parse().ok())
                .filter(|&n| n > 0)
        })
    })
}

/// Runs `f` with the mode set to `partitions` on this thread, whatever the environment says.
pub fn with_forced_partitions<T>(partitions: Option<usize>, f: impl FnOnce() -> T) -> T {
    let before = OVERRIDE.with(|o| o.replace(Some(partitions)));
    let result = f();
    OVERRIDE.with(|o| o.set(before));
    result
}

/// The columns a hash aggregate's rows can be partitioned on: its groups, when each is a column of its input and it
/// has one grouping set and no `GROUPING()`. Then every group lands in one partition, and each copy of the aggregate
/// sees all the rows of its groups.
pub fn aggregate_keys(
    groups: &[BoundExpr],
    grouping_sets: &[BTreeSet<usize>],
    grouping_functions: &[Vec<usize>],
) -> Option<Vec<usize>> {
    let one_set = grouping_sets.is_empty() || (grouping_sets.len() == 1 && grouping_sets[0].len() == groups.len());
    if groups.is_empty() || !one_set || !grouping_functions.is_empty() {
        return None;
    }
    groups
        .iter()
        .map(|group| match group.kind {
            BoundExprKind::Reference(column) => Some(column),
            _ => None,
        })
        .collect()
}

/// `child` hash-partitioned on `keys` into `partitions`, with `operator` built over each partition.
pub fn partitioned(
    child: Box<dyn PhysicalOperator>,
    keys: Vec<usize>,
    partitions: usize,
    operator: impl Fn(Box<dyn PhysicalOperator>) -> Box<dyn PhysicalOperator>,
) -> Box<dyn PhysicalOperator> {
    let transport: Arc<dyn ExchangeTransport> = Arc::new(InMemoryTransport::new());
    let id = ExchangeId { query: 0, exchange: 0 };
    let input_types = child.types().to_vec();
    let producer = PhysicalExchangeSink::new(child, Arc::clone(&transport), id, Partitioning::Hash(keys), partitions);
    let consumers: Vec<GatherCollect> = (0..partitions)
        .map(|partition| {
            let source = PhysicalExchangeSource {
                types: input_types.clone(),
                transport: Arc::clone(&transport),
                id,
                partition,
            };
            GatherCollect::new(operator(Box::new(source)))
        })
        .collect();
    Box::new(PhysicalFragmentGather {
        types: consumers[0].types.clone(),
        transport,
        id,
        partitions,
        producer: vec![Box::new(producer)],
        consumers,
    })
}

/// The root of a consumer fragment: keeps the rows of the operator over one partition.
#[derive(Debug)]
struct GatherCollect {
    types: Vec<LogicalType>,
    children: Vec<Box<dyn PhysicalOperator>>,
    rows: Mutex<ColumnDataCollection>,
}

impl GatherCollect {
    fn new(child: Box<dyn PhysicalOperator>) -> Self {
        let types = child.types().to_vec();
        Self {
            rows: Mutex::new(ColumnDataCollection::new(types.clone())),
            types,
            children: vec![child],
        }
    }
}

impl PhysicalOperator for GatherCollect {
    fn name(&self) -> &'static str {
        "GATHER_COLLECT"
    }
    fn types(&self) -> &[LogicalType] {
        &self.types
    }
    fn children(&self) -> &[Box<dyn PhysicalOperator>] {
        &self.children
    }
    fn is_sink(&self) -> bool {
        true
    }
    fn sink(&self, chunk: &DataChunk) -> Result<()> {
        self.rows.lock().append(chunk);
        Ok(())
    }
}

/// Runs a producer fragment, which writes its input into a hash exchange, and one consumer fragment for each
/// partition, at once; then hands on the rows of the consumers, partition by partition. Each run opens the exchange
/// and closes it again. Its child is the producer, which `EXPLAIN` and the profile show; the pipelines of the query
/// stop at it, as it is a source.
#[derive(Debug)]
pub struct PhysicalFragmentGather {
    types: Vec<LogicalType>,
    transport: Arc<dyn ExchangeTransport>,
    id: ExchangeId,
    partitions: usize,
    producer: Vec<Box<dyn PhysicalOperator>>,
    consumers: Vec<GatherCollect>,
}

/// Where a [`PhysicalFragmentGather`] is in handing on its rows.
struct GatherState {
    ran: bool,
    partition: usize,
    chunk: usize,
}

impl PhysicalFragmentGather {
    fn run(&self) -> Result<()> {
        for consumer in &self.consumers {
            consumer.rows.lock().reset();
        }
        let spec = ExchangeSpec {
            partitions: self.partitions,
            producers: 1,
            byte_cap: FORCED_BYTE_CAP,
        };
        self.transport.open(self.id, spec)?;
        let threads = crate::execution::temporary::current().threads();
        let mut fragments: Vec<Fragment<'_>> = vec![Box::new(|| execute_plan_with(self.producer[0].as_ref(), threads))];
        for consumer in &self.consumers {
            fragments.push(Box::new(move || execute_plan_with(consumer, threads)));
        }
        let result = run_fragments(self.transport.as_ref(), &[self.id], fragments);
        self.transport.close(self.id);
        result
    }
}

impl PhysicalOperator for PhysicalFragmentGather {
    fn name(&self) -> &'static str {
        "FRAGMENT_GATHER"
    }
    fn explain_details(&self) -> Vec<String> {
        vec![
            format!("Partitions: {}", self.partitions),
            format!("Fragment: {}", self.consumers[0].children[0].name()),
        ]
    }
    fn children(&self) -> &[Box<dyn PhysicalOperator>] {
        &self.producer
    }
    fn types(&self) -> &[LogicalType] {
        &self.types
    }
    fn is_source(&self) -> bool {
        true
    }
    fn source_state(&self) -> SourceState {
        Box::new(GatherState {
            ran: false,
            partition: 0,
            chunk: 0,
        })
    }
    fn get_data(&self, state: &mut SourceState) -> Result<Option<DataChunk>> {
        let state = state.downcast_mut::<GatherState>().expect("fragment gather state");
        if !state.ran {
            state.ran = true;
            self.run()?;
        }
        while let Some(consumer) = self.consumers.get(state.partition) {
            let rows = consumer.rows.lock();
            if state.chunk < rows.chunk_count() {
                state.chunk += 1;
                return Ok(Some(rows.chunk(state.chunk - 1).clone()));
            }
            state.partition += 1;
            state.chunk = 0;
        }
        Ok(None)
    }
}

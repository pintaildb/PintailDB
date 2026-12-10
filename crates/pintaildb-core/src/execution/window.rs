// Ported from the semantics of cpp-baseline/src/execution/operator/aggregate/physical_window.cpp and
// cpp-baseline/src/function/window/*.cpp @ rust-port-baseline
//
//! `PhysicalWindow`. C++ answers frames with segment and merge sort trees, streams and works in
//! parallel. This operator gathers its input, sorts it per window and walks each frame row by
//! row, which is right in all cases and quadratic in the worst ones. Phases 8 and 13 bring the
//! fast paths; only frames that grow from a fixed start are incremental here.

use super::expression_executor::{evaluate_scalar, execute};
use super::physical::{PhysicalOperator, SourceState};
use crate::function::aggregates::{AggregateKind, AggregateState, value_key_buffer};
use crate::planner::expression::{BoundExpr, BoundWindow, WindowFunction};
use parking_lot::Mutex;
use pintaildb_common::column_data::ColumnDataCollection;
use pintaildb_common::sort_key::{OrderModifiers, SortKeys, create_sort_keys};
use pintaildb_common::types::{LogicalType, LogicalTypeId};
use pintaildb_common::value::{Value, ValueData};
use pintaildb_common::vector::{DataChunk, SelectionVector, StringCopy, UnifiedFormat, Vector};
use pintaildb_common::{Error, ErrorKind, Result, STANDARD_VECTOR_SIZE};
use pintaildb_parser::ast::{WindowBoundary, WindowExclude};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Debug)]
pub struct PhysicalWindow {
    types: Vec<LogicalType>,
    windows: Vec<BoundWindow>,
    children: Vec<Box<dyn PhysicalOperator>>,
    data: Mutex<ColumnDataCollection>,
    output: Mutex<Option<Arc<Output>>>,
}

/// The rows of a window operator, which leave it a vector at a time in the order of one of its windows.
#[derive(Debug)]
struct Output {
    order: Arc<Sorted>,
    /// the columns of the input, by row
    input: Vec<Vector>,
    /// the results of each window by its positions, and where its order is another one, the position of each row
    results: Vec<(Vector, Option<Vec<u32>>)>,
}

impl Output {
    /// The vector of rows at `batch`, which share the columns; `None` past the last.
    fn chunk(&self, batch: usize) -> Option<DataChunk> {
        let rows = self.order.rows.chunks(STANDARD_VECTOR_SIZE).nth(batch)?;
        let first = (batch * STANDARD_VECTOR_SIZE) as u32;
        let sliced = |column: &Vector, sel: &SelectionVector| {
            let mut column = column.clone();
            column.slice(sel, rows.len());
            column
        };
        let sel = SelectionVector::from_vec(rows.iter().map(|&row| row as u32).collect());
        let mut columns: Vec<Vector> = self.input.iter().map(|column| sliced(column, &sel)).collect();
        let in_order = SelectionVector::from_vec((first..first + rows.len() as u32).collect());
        for (result, positions) in &self.results {
            columns.push(match positions {
                Some(positions) => {
                    let sel = rows.iter().map(|&row| positions[row]).collect();
                    sliced(result, &SelectionVector::from_vec(sel))
                }
                None => sliced(result, &in_order),
            });
        }
        Some(DataChunk::from_columns(columns, rows.len()))
    }
}

/// [`pintaildb_common::hash::hash_bytes`] of a key, for a map by keys.
#[derive(Default)]
struct KeyHasher(u64);

impl std::hash::Hasher for KeyHasher {
    fn write(&mut self, bytes: &[u8]) {
        self.0 ^= pintaildb_common::hash::hash_bytes(bytes);
    }
    fn write_usize(&mut self, _: usize) {
        // the length of the key, which the hash of its bytes takes in
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

/// The place of each row's key among the different keys in their order.
fn key_ranks(keys: &SortKeys) -> Vec<u32> {
    let mut ids: HashMap<&[u8], u32, std::hash::BuildHasherDefault<KeyHasher>> = HashMap::default();
    let mut distinct: Vec<&[u8]> = Vec::new();
    let mut ranks: Vec<u32> = keys
        .iter()
        .map(|key| {
            *ids.entry(key).or_insert_with(|| {
                distinct.push(key);
                distinct.len() as u32 - 1
            })
        })
        .collect();
    let mut order: Vec<u32> = (0..distinct.len() as u32).collect();
    order.sort_unstable_by_key(|&id| distinct[id as usize]);
    let mut rank_of = vec![0; distinct.len()];
    for (rank, &id) in order.iter().enumerate() {
        rank_of[id as usize] = rank as u32;
    }
    ranks.iter_mut().for_each(|id| *id = rank_of[*id as usize]);
    ranks
}

impl PhysicalWindow {
    pub fn new(types: Vec<LogicalType>, windows: Vec<BoundWindow>, children: Vec<Box<dyn PhysicalOperator>>) -> Self {
        let input = types[..types.len() - windows.len()].to_vec();
        Self {
            output: Mutex::new(None),
            types,
            windows,
            children,
            data: Mutex::new(ColumnDataCollection::new(input)),
        }
    }
}

thread_local! {
    /// `enable_optimizer`: without it, no window streams
    static STREAMING: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Whether windows can stream, from `enable_optimizer`.
pub fn set_streaming(enabled: bool) {
    STREAMING.with(|s| s.set(enabled));
}

/// `GetSources`: how many sources feed the pipeline of `op`.
fn sources(op: &dyn PhysicalOperator) -> usize {
    if op.name() == "UNION" {
        return op.children().iter().map(|child| sources(child.as_ref())).sum();
    }
    if op.is_source() || op.children().is_empty() {
        return 1;
    }
    sources(op.children()[0].as_ref())
}

/// `PhysicalPlanGenerator::CreatePlan(LogicalWindow &)`: the windows that share their partitions
/// and whose orders are prefixes of one another are computed together; each such group is a
/// window operator on top of the one before, and a projection puts the results back in place.
/// Streaming windows go in one operator below the others. The rows leave in the order of the last group, ties in the order the group below left them.
pub fn plan(
    types: Vec<LogicalType>,
    windows: Vec<BoundWindow>,
    mut children: Vec<Box<dyn PhysicalOperator>>,
) -> Box<dyn PhysicalOperator> {
    let input_width = types.len() - windows.len();
    // the streaming windows come first, in one operator, and the others go on top of them
    let can_stream = STREAMING.with(std::cell::Cell::get) && children.len() == 1 && sources(children[0].as_ref()) == 1;
    let streaming: Vec<usize> = if can_stream {
        (0..windows.len())
            .filter(|&at| super::streaming_window::is_streaming(&windows[at]))
            .collect()
    } else {
        Vec::new()
    };
    let text = |expr: &BoundExpr| format!("{expr:?}");
    let partitions_equivalent = |a: &BoundWindow, b: &BoundWindow| {
        a.partitions.len() == b.partitions.len() && {
            let others: Vec<String> = b.partitions.iter().map(text).collect();
            a.partitions.iter().all(|p| others.contains(&text(p)))
        }
    };
    let shared_orders = |a: &BoundWindow, b: &BoundWindow| {
        a.orders
            .iter()
            .zip(&b.orders)
            .take_while(|((x, xm), (y, ym))| xm == ym && text(x) == text(y))
            .count()
    };
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut remaining: Vec<usize> = (0..windows.len()).filter(|at| !streaming.contains(at)).collect();
    while !remaining.is_empty() {
        let mut over = remaining[0];
        let mut matching = Vec::new();
        let mut unprocessed = Vec::new();
        for &at in &remaining {
            if at == over && matching.is_empty() {
                matching.push(at);
                continue;
            }
            let (over_window, window) = (&windows[over], &windows[at]);
            if !partitions_equivalent(over_window, window) {
                unprocessed.push(at);
                continue;
            }
            let prefix = shared_orders(over_window, window);
            if prefix != over_window.orders.len().min(window.orders.len()) {
                unprocessed.push(at);
                continue;
            }
            matching.push(at);
            if prefix < window.orders.len() {
                over = at;
            }
        }
        remaining = unprocessed;
        groups.push(matching);
    }
    let mut slots: Vec<Option<BoundWindow>> = windows.into_iter().map(Some).collect();
    let mut layer_types = types[..input_width].to_vec();
    let mut position = vec![0; slots.len()];
    let mut plan: Option<Box<dyn PhysicalOperator>> = None;
    if !streaming.is_empty() {
        let mut group_windows = Vec::with_capacity(streaming.len());
        for &at in &streaming {
            position[at] = layer_types.len();
            layer_types.push(types[input_width + at].clone());
            group_windows.push(slots[at].take().expect("each window is in one group"));
        }
        plan = Some(Box::new(super::streaming_window::PhysicalStreamingWindow::new(
            layer_types.clone(),
            group_windows,
            std::mem::take(&mut children),
        )));
    }
    for group in groups {
        let mut group_windows = Vec::with_capacity(group.len());
        for at in group {
            position[at] = layer_types.len();
            layer_types.push(types[input_width + at].clone());
            group_windows.push(slots[at].take().expect("each window is in one group"));
        }
        let below = match plan.take() {
            Some(op) => vec![op],
            None => std::mem::take(&mut children),
        };
        plan = Some(Box::new(PhysicalWindow::new(layer_types.clone(), group_windows, below)));
    }
    let expressions = (0..types.len())
        .map(|column| {
            let source = if column < input_width {
                column
            } else {
                position[column - input_width]
            };
            BoundExpr::new(
                crate::planner::expression::BoundExprKind::Reference(source),
                types[column].clone(),
            )
        })
        .collect();
    Box::new(super::physical::PhysicalProjection {
        types,
        expressions,
        children: vec![plan.expect("at least one group")],
    })
}

impl PhysicalOperator for PhysicalWindow {
    fn name(&self) -> &'static str {
        "WINDOW"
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
        self.data.lock().append_dense(chunk);
        Ok(())
    }
    fn finalize(&self) -> Result<()> {
        let mut data = self.data.lock();
        let chunks: Vec<&DataChunk> = data.chunks().collect();
        let count = data.len();
        if count == 0 {
            return Ok(());
        }
        // windows over the same partitions and orders share their sort
        let mut sorts: HashMap<String, Arc<Sorted>> = HashMap::new();
        let mut results = Vec::with_capacity(self.windows.len());
        // `PhysicalWindow::order_idx`: the rows leave in the order of the window with the most orders
        let mut most_orders = 0;
        for (at, window) in self.windows.iter().enumerate() {
            if window.orders.len() > self.windows[most_orders].orders.len() {
                most_orders = at;
            }
        }
        let mut first_order = None;
        for (at, window) in self.windows.iter().enumerate() {
            let key = format!("{:?}{:?}", window.partitions, window.orders);
            let sorted = match sorts.get(&key) {
                Some(sorted) => sorted.clone(),
                None => {
                    let sorted = Arc::new(Sorted::new(window, &chunks, count)?);
                    sorts.insert(key, sorted.clone());
                    sorted
                }
            };
            crate::execution::interrupt::check()?;
            results.push((sorted.clone(), Evaluation::new(window, &sorted, &chunks, count)?.run()?));
            if at == most_orders {
                first_order = Some(sorted);
            }
        }
        let first_order = first_order.expect("a window operator has windows");
        let results = results
            .into_iter()
            .map(|(sorted, result)| {
                let positions = (!Arc::ptr_eq(&sorted, &first_order)).then(|| {
                    let mut positions = vec![0u32; count];
                    for (position, &row) in sorted.rows.iter().enumerate() {
                        positions[row] = position as u32;
                    }
                    positions
                });
                (result, positions)
            })
            .collect();
        let input: Vec<Vector> = (0..self.types.len() - self.windows.len())
            .map(|c| {
                let columns = chunks.iter().map(|chunk| (chunk.column(c).clone(), chunk.len()));
                concatenate(&self.types[c], columns, count)
            })
            .collect();
        *self.output.lock() = Some(Arc::new(Output {
            order: first_order,
            input,
            results,
        }));
        // the columns of the output keep the strings they share with it
        let types = data.types().to_vec();
        *data = ColumnDataCollection::new(types);
        Ok(())
    }
    fn is_source(&self) -> bool {
        true
    }
    fn source_state(&self) -> SourceState {
        Box::new(0usize)
    }
    fn get_data(&self, state: &mut SourceState) -> Result<Option<DataChunk>> {
        let next = state.downcast_mut::<usize>().expect("window scan state");
        let output = self.output.lock().clone();
        let chunk = output.and_then(|output| output.chunk(*next));
        *next += 1;
        Ok(chunk)
    }
}

/// The rows a loop has worked on since it last checked the query's interrupt: for loops whose work per step varies
/// (each step a frame, of one row or of all of them), checked every [`CHECK_EVERY`] rows of work.
#[derive(Default)]
struct Work(usize);

impl Work {
    fn add(&mut self, rows: usize) -> Result<()> {
        self.0 += rows + 1;
        if self.0 >= CHECK_EVERY {
            self.0 = 0;
            crate::execution::interrupt::check()?;
        }
        Ok(())
    }
}

/// How many rows a loop over them goes between checks of the query's interrupt.
const CHECK_EVERY: usize = 4096;

/// The query's interrupt (Stop, a deadline), checked at every [`CHECK_EVERY`]th row of a loop over the rows: the
/// operator's work happens in `finalize`, which no pipeline check reaches, and on many rows it takes a while
/// (`InterruptCheck` in the C++ window tasks).
fn check_at(row: usize) -> Result<()> {
    if row.is_multiple_of(CHECK_EVERY) {
        crate::execution::interrupt::check()?;
    }
    Ok(())
}

fn invalid_input(message: &str) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

fn out_of_range(message: &str) -> Error {
    Error::new(ErrorKind::OutOfRange, message)
}

/// The first rows of each of `columns`, as many as it comes with, in one flat vector.
fn concatenate(ty: &LogicalType, columns: impl Iterator<Item = (Vector, usize)>, count: usize) -> Vector {
    let mut all = Vector::new(ty.clone(), count.max(1));
    let mut at = 0;
    for (column, len) in columns {
        all.copy_range_from(&column, 0, len, at, StringCopy::Reference);
        at += len;
    }
    all
}

/// What `expr` is for each of the rows, by position.
fn evaluate_sorted(expr: &BoundExpr, chunks: &[&DataChunk], rows: &[usize]) -> Result<Vector> {
    let mut columns = Vec::with_capacity(chunks.len());
    for chunk in chunks {
        crate::execution::interrupt::check()?;
        columns.push((execute(expr, chunk)?, chunk.len()));
    }
    let mut all = concatenate(&expr.return_type, columns.into_iter(), rows.len());
    let sel = SelectionVector::from_vec(rows.iter().map(|&row| row as u32).collect());
    all.slice(&sel, rows.len());
    all.flatten(rows.len());
    Ok(all)
}

/// The results of a window, by position.
struct Results {
    column: Vector,
    len: usize,
    /// states whose results come next: numbers, finalized a vector at a time
    pending: Vec<AggregateState>,
}

impl Results {
    fn push(&mut self, value: &Value) -> Result<()> {
        self.column.set_value(self.len, value)?;
        self.len += 1;
        Ok(())
    }

    /// The result of `state`, with those of the states before it once they are a vector's.
    fn push_state(&mut self, state: AggregateState, window: &BoundWindow) -> Result<()> {
        self.pending.push(state);
        if self.pending.len() == STANDARD_VECTOR_SIZE {
            self.flush(window)?;
        }
        Ok(())
    }

    fn flush(&mut self, window: &BoundWindow) -> Result<()> {
        if self.pending.is_empty() {
            return Ok(());
        }
        let function = window.aggregate.as_ref().expect("an aggregate window has a function");
        let input_type = window.children.first().map(|c| &c.return_type);
        let count = self.pending.len();
        let mut column = Vector::new(window.return_type.clone(), count);
        function.finalize_into(&self.pending, &window.return_type, input_type, &mut column)?;
        self.column
            .copy_range_from(&column, 0, count, self.len, StringCopy::Deep);
        self.len += count;
        self.pending.clear();
        Ok(())
    }
}

/// The value of `expr` for each of the rows, by row.
fn evaluate(expr: &BoundExpr, chunks: &[&DataChunk]) -> Result<Vec<Value>> {
    let mut values = Vec::new();
    for chunk in chunks {
        crate::execution::interrupt::check()?;
        let column = execute(expr, chunk)?;
        values.extend((0..chunk.len()).map(|row| column.get_value(row)));
    }
    Ok(values)
}

/// The sort key of each row in `orders`, by row.
fn order_keys(orders: &[(&BoundExpr, OrderModifiers)], chunks: &[&DataChunk], count: usize) -> Result<SortKeys> {
    if orders.is_empty() {
        return Ok(SortKeys::empty(count));
    }
    let mut keys = SortKeys::default();
    for chunk in chunks {
        crate::execution::interrupt::check()?;
        let columns = orders
            .iter()
            .map(|(expr, _)| execute(expr, chunk))
            .collect::<Result<Vec<Vector>>>()?;
        let columns: Vec<(&Vector, OrderModifiers)> = columns.iter().zip(orders).map(|(c, (_, m))| (c, *m)).collect();
        keys.append(&columns, chunk.len())?;
    }
    Ok(keys)
}

/// The rows of a window in order, with their partitions and groups of peers.
#[derive(Debug)]
struct Sorted {
    /// position -> row
    rows: Vec<usize>,
    /// the sort keys of the order, by row
    order_keys: SortKeys,
    /// where each partition is
    partitions: Vec<(usize, usize)>,
    /// the first and the end of the peers of each position
    peers: Vec<(usize, usize)>,
}

impl Sorted {
    fn new(window: &BoundWindow, chunks: &[&DataChunk], count: usize) -> Result<Self> {
        let partitions: Vec<(&BoundExpr, OrderModifiers)> = window
            .partitions
            .iter()
            .map(|p| (p, OrderModifiers::ASC_NULLS_LAST))
            .collect();
        let partition_keys = order_keys(&partitions, chunks, count)?;
        let orders: Vec<(&BoundExpr, OrderModifiers)> = window.orders.iter().map(|(e, m)| (e, *m)).collect();
        let keys = order_keys(&orders, chunks, count)?;
        // Most comparisons are decided by 16 bytes: the two keys after each other, or where a partition's key would
        // take most of them, its place among the partitions and the key of the order. What all keys start with is left out:
        // of a 128-bit sum, that is most of its bytes.
        let ranks = partition_keys
            .iter()
            .any(|key| key.len() > 8)
            .then(|| key_ranks(&partition_keys));
        let (partition_common, common) = (partition_keys.common_prefix(), keys.common_prefix());
        let prefix = |row: usize| {
            let mut bytes = [0u8; 16];
            let mut taken = 0;
            let mut take = |key: &[u8]| {
                let len = key.len().min(16 - taken);
                bytes[taken..taken + len].copy_from_slice(&key[..len]);
                taken += len;
            };
            match &ranks {
                Some(ranks) => take(&ranks[row].to_be_bytes()),
                None => take(&partition_keys[row][partition_common..]),
            }
            take(&keys[row][common..]);
            u128::from_be_bytes(bytes)
        };
        let compare_partitions = |a: usize, b: usize| match &ranks {
            Some(ranks) => ranks[a].cmp(&ranks[b]),
            None => partition_keys[a].cmp(&partition_keys[b]),
        };
        let mut entries: Vec<(u128, usize)> = (0..count).map(|row| (prefix(row), row)).collect();
        // a sort can't be left half way: once the query is stopped, every pair compares equal, which ends it soon
        let compared = std::cell::Cell::new(0usize);
        let stopped = std::cell::Cell::new(false);
        entries.sort_by(|(a_prefix, a), (b_prefix, b)| {
            if stopped.get() {
                return std::cmp::Ordering::Equal;
            }
            compared.set(compared.get() + 1);
            if check_at(compared.get()).is_err() {
                stopped.set(true);
                return std::cmp::Ordering::Equal;
            }
            a_prefix
                .cmp(b_prefix)
                .then_with(|| compare_partitions(*a, *b).then_with(|| keys[*a].cmp(&keys[*b])))
        });
        crate::execution::interrupt::check()?;
        let rows: Vec<usize> = entries.into_iter().map(|(_, row)| row).collect();
        let mut partitions = Vec::new();
        let mut peers = vec![(0, 0); count];
        let mut partition_start = 0;
        let mut peer_start = 0;
        for position in 1..=count {
            let new_partition = position == count || compare_partitions(rows[position], rows[position - 1]).is_ne();
            if new_partition || keys[rows[position]] != keys[rows[position - 1]] {
                peers[peer_start..position].fill((peer_start, position));
                peer_start = position;
            }
            if new_partition {
                partitions.push((partition_start, position));
                partition_start = position;
            }
        }
        Ok(Self {
            rows,
            order_keys: keys,
            partitions,
            peers,
        })
    }
}

/// One boundary of the frame, ready to use: its value by position.
enum Boundary {
    /// `ROWS` and `GROUPS` offsets.
    Offsets(Vec<Value>),
    /// The sort keys of the values `RANGE` searches for; `None` where they are NULL.
    RangeKeys(Vec<Option<Vec<u8>>>),
    Fixed,
}

struct Evaluation<'a> {
    window: &'a BoundWindow,
    sorted: &'a Sorted,
    /// by child, by position; none for an aggregate, which has its argument below
    children: Vec<Vec<Value>>,
    /// an aggregate's argument, by position: partitions share it, so it is built once
    input: Option<Vector>,
    /// `input`, to read a row at a time
    unified: Option<UnifiedFormat>,
    /// `value_key_buffer` of `input`, for what compares it: DISTINCT, `min` and `max`
    input_keys: Option<SortKeys>,
    /// by position: whether FILTER lets the row in
    filtered_in: Vec<bool>,
    arg_keys: Option<Vec<Vec<u8>>>,
    start: Boundary,
    end: Boundary,
    /// by position, with RANGE: whether the order is NULL
    null_order: Vec<bool>,
}

impl<'a> Evaluation<'a> {
    fn new(window: &'a BoundWindow, sorted: &'a Sorted, chunks: &[&DataChunk], count: usize) -> Result<Self> {
        let by_position =
            |values: Vec<Value>| -> Vec<Value> { sorted.rows.iter().map(|r| values[*r].clone()).collect() };
        let mut children = Vec::new();
        let mut input = None;
        for (at, child) in window.children.iter().enumerate() {
            if window.aggregate.is_none() {
                children.push(by_position(evaluate(child, chunks)?));
            } else if at == 0 {
                input = Some(evaluate_sorted(child, chunks, &sorted.rows)?);
            } else {
                // not read, but it may fail
                chunks.iter().try_for_each(|chunk| execute(child, chunk).map(|_| ()))?;
            }
        }
        let unified = input.as_ref().map(|input| input.to_unified(count));
        let compares = window.distinct
            || window
                .aggregate
                .as_ref()
                .is_some_and(|f| matches!(f.kind, AggregateKind::Min | AggregateKind::Max));
        let input_keys = match &input {
            Some(input) if compares => Some(value_key_buffer(input, count)?),
            _ => None,
        };
        let filtered_in = match &window.filter {
            Some(filter) => by_position(evaluate(filter, chunks)?)
                .iter()
                .map(|v| matches!(v.data(), ValueData::Bool(true)))
                .collect(),
            None => vec![true; count],
        };
        let arg_keys = if window.arg_orders.is_empty() {
            None
        } else {
            let orders: Vec<(&BoundExpr, OrderModifiers)> = window.arg_orders.iter().map(|(e, m)| (e, *m)).collect();
            let keys = order_keys(&orders, chunks, count)?;
            Some(sorted.rows.iter().map(|r| keys[*r].to_vec()).collect())
        };
        let is_range = |b: WindowBoundary| {
            matches!(
                b,
                WindowBoundary::ExprPrecedingRange | WindowBoundary::ExprFollowingRange
            )
        };
        let boundary = |expr: &Option<BoundExpr>, kind: WindowBoundary| -> Result<Boundary> {
            let Some(expr) = expr else {
                return Ok(Boundary::Fixed);
            };
            if !is_range(kind) {
                return Ok(Boundary::Offsets(by_position(evaluate(expr, chunks)?)));
            }
            // evaluated once: the offset may have effects, as `nextval` does
            let modifiers = window.orders[0].1;
            let mut keys = Vec::with_capacity(count);
            let mut valid = Vec::with_capacity(count);
            for chunk in chunks {
                let column = execute(expr, chunk)?;
                keys.extend(create_sort_keys(&[(&column, modifiers)], chunk.len())?);
                valid.extend((0..chunk.len()).map(|i| column.is_valid(i)));
            }
            Ok(Boundary::RangeKeys(
                sorted
                    .rows
                    .iter()
                    .map(|r| valid[*r].then(|| keys[*r].clone()))
                    .collect(),
            ))
        };
        let start = boundary(&window.start_expr, window.start)?;
        let end = boundary(&window.end_expr, window.end)?;
        let null_order = if is_range(window.start) || is_range(window.end) {
            by_position(evaluate(&window.orders[0].0, chunks)?)
                .iter()
                .map(Value::is_null)
                .collect()
        } else {
            Vec::new()
        };
        Ok(Self {
            window,
            sorted,
            children,
            input,
            unified,
            input_keys,
            filtered_in,
            arg_keys,
            start,
            end,
            null_order,
        })
    }

    fn run(&self) -> Result<Vector> {
        let count = self.sorted.rows.len();
        let mut result = Results {
            column: Vector::new(self.window.return_type.clone(), count.max(1)),
            len: 0,
            pending: Vec::new(),
        };
        // a rank goes by the peers alone; offsets are still looked at, for the errors of those that can't be
        let framed = !matches!(
            self.window.function,
            WindowFunction::RowNumber
                | WindowFunction::Rank
                | WindowFunction::DenseRank
                | WindowFunction::PercentRank
                | WindowFunction::CumeDist
        ) || self.arg_keys.is_some()
            || !matches!((&self.start, &self.end), (Boundary::Fixed, Boundary::Fixed));
        for &(begin, end) in &self.sorted.partitions {
            check_at(begin)?;
            let groups = self.peer_groups(begin, end);
            let frames = if framed {
                self.frames(begin, end, &groups)?
            } else {
                Vec::new()
            };
            self.run_partition(begin, end, &groups, &frames, &mut result)?;
        }
        result.flush(self.window)?;
        Ok(result.column)
    }

    /// The groups of peers of a partition.
    fn peer_groups(&self, begin: usize, end: usize) -> Vec<(usize, usize)> {
        let mut groups = Vec::new();
        let mut at = begin;
        while at < end {
            groups.push(self.sorted.peers[at]);
            at = self.sorted.peers[at].1;
        }
        groups
    }

    /// The frame of each position of a partition, `WindowBoundariesState`.
    fn frames(&self, begin: usize, end: usize, groups: &[(usize, usize)]) -> Result<Vec<(usize, usize)>> {
        let window = self.window;
        // RANGE only looks at the rows with an order
        let (valid_begin, valid_end) = if self.null_order.is_empty() {
            (begin, end)
        } else {
            let first = (begin..end).find(|p| !self.null_order[*p]).unwrap_or(end);
            let last = (begin..end).rfind(|p| !self.null_order[*p]).map_or(first, |p| p + 1);
            (first, last)
        };
        let keys = &self.sorted.order_keys;
        let mut frames = Vec::with_capacity(end - begin);
        let mut group = 0;
        for position in begin..end {
            check_at(position)?;
            let peers = self.sorted.peers[position];
            if peers.0 >= groups[group].1 {
                group += 1;
            }
            let offset = |boundary: &Boundary, name: &str, kind: &str| -> Result<i64> {
                let Boundary::Offsets(values) = boundary else {
                    unreachable!("the binder gives this boundary an expression");
                };
                let value = &values[position];
                if value.is_null() {
                    return Err(invalid_input(&format!(
                        "Window {kind} {name} expression cannot be NULL"
                    )));
                }
                let offset = value.as_i128().expect("cast to BIGINT") as i64;
                if offset < 0 {
                    return Err(invalid_input(&format!(
                        "Window {kind} {name} expression cannot be negative"
                    )));
                }
                Ok(offset)
            };
            let groups_offset = |boundary: &Boundary, name: &str| -> Result<Option<usize>> {
                let Boundary::Offsets(values) = boundary else {
                    unreachable!("the binder gives this boundary an expression");
                };
                let value = &values[position];
                if value.is_null() {
                    return Ok(None);
                }
                let offset = value.as_i128().expect("cast to BIGINT");
                if offset < 0 {
                    return Err(out_of_range(&format!("Invalid GROUPS {name} value")));
                }
                Ok(Some(offset as usize))
            };
            let search = |key: &Vec<u8>, after_equals: bool| -> usize {
                let rows = &self.sorted.rows[valid_begin..valid_end];
                valid_begin
                    + rows.partition_point(|&row| {
                        if after_equals {
                            &keys[row] <= key.as_slice()
                        } else {
                            &keys[row] < key.as_slice()
                        }
                    })
            };
            let frame_begin = match window.start {
                WindowBoundary::UnboundedPreceding | WindowBoundary::Invalid => begin,
                WindowBoundary::CurrentRowRows => position,
                WindowBoundary::CurrentRowRange | WindowBoundary::CurrentRowGroups => peers.0,
                WindowBoundary::ExprPrecedingRows => {
                    position.saturating_sub(offset(&self.start, "PRECEDING", "ROWS")? as usize)
                }
                WindowBoundary::ExprFollowingRows => {
                    position.saturating_add(offset(&self.start, "FOLLOWING", "ROWS")? as usize)
                }
                WindowBoundary::ExprPrecedingRange => match self.range_key(&self.start, position, true)? {
                    Some(key) => search(key, false),
                    None => peers.0,
                },
                WindowBoundary::ExprFollowingRange => match self.range_key(&self.start, position, false)? {
                    Some(key) => search(key, false),
                    None => peers.0,
                },
                WindowBoundary::ExprPrecedingGroups => match groups_offset(&self.start, "PRECEDING")? {
                    Some(n) => group.checked_sub(n).map_or(begin, |g| groups[g].0),
                    None => peers.0,
                },
                WindowBoundary::ExprFollowingGroups => match groups_offset(&self.start, "FOLLOWING")? {
                    Some(n) => groups.get(group.saturating_add(n)).map_or(end, |g| g.0),
                    None => peers.0,
                },
                WindowBoundary::UnboundedFollowing => end,
            };
            let frame_end = match window.end {
                WindowBoundary::UnboundedFollowing => end,
                WindowBoundary::CurrentRowRows => position + 1,
                WindowBoundary::CurrentRowRange | WindowBoundary::CurrentRowGroups | WindowBoundary::Invalid => peers.1,
                WindowBoundary::ExprPrecedingRows => {
                    (position + 1).saturating_sub(offset(&self.end, "PRECEDING", "ROWS")? as usize)
                }
                WindowBoundary::ExprFollowingRows => {
                    (position + 1).saturating_add(offset(&self.end, "FOLLOWING", "ROWS")? as usize)
                }
                WindowBoundary::ExprPrecedingRange => match self.range_key(&self.end, position, true)? {
                    Some(key) => search(key, true),
                    None => peers.1,
                },
                WindowBoundary::ExprFollowingRange => match self.range_key(&self.end, position, false)? {
                    Some(key) => search(key, true),
                    None => peers.1,
                },
                WindowBoundary::ExprPrecedingGroups => match groups_offset(&self.end, "PRECEDING")? {
                    Some(n) => group.checked_sub(n).map_or(begin, |g| groups[g].1),
                    None => peers.1,
                },
                WindowBoundary::ExprFollowingGroups => match groups_offset(&self.end, "FOLLOWING")? {
                    Some(n) => groups.get(group.saturating_add(n)).map_or(end, |g| g.1),
                    None => peers.1,
                },
                WindowBoundary::UnboundedPreceding => begin,
            };
            frames.push((frame_begin.clamp(begin, end), frame_end.clamp(begin, end)));
        }
        Ok(frames)
    }

    /// What a RANGE boundary searches for at `position`, `FindOrderedRangeBound`.
    fn range_key<'b>(&self, boundary: &'b Boundary, position: usize, preceding: bool) -> Result<Option<&'b Vec<u8>>> {
        let Boundary::RangeKeys(values) = boundary else {
            unreachable!("the binder gives this boundary an expression");
        };
        let key = values[position].as_ref();
        if let Some(key) = key {
            let own = &self.sorted.order_keys[self.sorted.rows[position]];
            if preceding && key.as_slice() > own {
                return Err(out_of_range("Invalid RANGE PRECEDING value"));
            }
            if !preceding && key.as_slice() < own {
                return Err(out_of_range("Invalid RANGE FOLLOWING value"));
            }
        }
        Ok(key)
    }

    /// The parts of a frame that EXCLUDE leaves, `WindowAggregator::EvaluateSubFrames`.
    fn sub_frames(&self, frame: (usize, usize), position: usize) -> Vec<(usize, usize)> {
        let (begin, end) = frame;
        if begin >= end {
            return Vec::new();
        }
        let peers = self.sorted.peers[position];
        let cut = |from: usize, to: usize| (from.clamp(begin, end), to.clamp(begin, end));
        let parts = match self.window.exclude {
            WindowExclude::NoOther => return vec![frame],
            WindowExclude::CurrentRow => vec![cut(begin, position), cut(position + 1, end)],
            WindowExclude::Group => vec![cut(begin, peers.0), cut(peers.1, end)],
            WindowExclude::Ties => vec![cut(begin, peers.0), cut(position, position + 1), cut(peers.1, end)],
        };
        parts.into_iter().filter(|(from, to)| from < to).collect()
    }

    /// The positions of a frame the function sees, in the order it sees them.
    fn frame_rows(&self, frame: (usize, usize), position: usize, skip_nulls: bool) -> Vec<usize> {
        let nulls = self.children.first().filter(|_| skip_nulls);
        let mut rows: Vec<usize> = self
            .sub_frames(frame, position)
            .into_iter()
            .flat_map(|(from, to)| from..to)
            .filter(|p| self.filtered_in[*p] && !nulls.is_some_and(|values| values[*p].is_null()))
            .collect();
        if let Some(keys) = &self.arg_keys {
            rows.sort_by(|a, b| keys[*a].cmp(&keys[*b]).then(a.cmp(b)));
        }
        rows
    }

    fn run_partition(
        &self,
        begin: usize,
        end: usize,
        groups: &[(usize, usize)],
        frames: &[(usize, usize)],
        result: &mut Results,
    ) -> Result<()> {
        use WindowFunction::*;
        let window = self.window;
        let null = || Value::null(window.return_type.clone());
        match window.function {
            Aggregate => self.run_aggregate(begin, frames, result),
            Fill => self.run_fill(begin, end, result),
            RowNumber | Rank | DenseRank | PercentRank | CumeDist | Ntile if self.arg_keys.is_some() => {
                let mut work = Work::default();
                for position in begin..end {
                    let rows = self.frame_rows(frames[position - begin], position, false);
                    work.add(rows.len())?;
                    result.push(&self.ranking_in_frame(position, &rows)?)?;
                }
                Ok(())
            }
            RowNumber => {
                let out = &mut result.column.data_mut::<i64>()[begin..end];
                for (index, slot) in out.iter_mut().enumerate() {
                    *slot = index as i64 + 1;
                }
                result.len = end;
                Ok(())
            }
            Ntile => {
                for position in begin..end {
                    check_at(position)?;
                    result.push(&ntile(&self.children[0][position], end - begin, position - begin)?)?;
                }
                Ok(())
            }
            Rank | DenseRank => {
                let out = &mut result.column.data_mut::<i64>()[begin..end];
                for (index, &(from, to)) in groups.iter().enumerate() {
                    let rank = if window.function == Rank { from - begin } else { index };
                    out[from - begin..to - begin].fill(rank as i64 + 1);
                }
                result.len = end;
                Ok(())
            }
            PercentRank | CumeDist => {
                let count = end - begin;
                let out = &mut result.column.data_mut::<f64>()[begin..end];
                for &(from, to) in groups {
                    out[from - begin..to - begin].fill(match window.function {
                        CumeDist => (to - begin) as f64 / count as f64,
                        _ if count > 1 => (from - begin) as f64 / (count - 1) as f64,
                        _ => 0.0,
                    });
                }
                result.len = end;
                Ok(())
            }
            Lag | Lead => {
                for position in begin..end {
                    check_at(position)?;
                    result.push(&self.lead_lag(position, begin, end, frames[position - begin])?)?;
                }
                Ok(())
            }
            FirstValue | LastValue | NthValue => {
                let mut work = Work::default();
                for position in begin..end {
                    let rows = self.frame_rows(frames[position - begin], position, window.ignore_nulls);
                    work.add(rows.len())?;
                    let row = match window.function {
                        FirstValue => rows.first(),
                        LastValue => rows.last(),
                        _ => {
                            let n = self.children[1][position].as_i128().filter(|n| *n >= 1);
                            n.and_then(|n| rows.get(usize::try_from(n - 1).ok()?))
                        }
                    };
                    result.push(&row.map_or_else(null, |row| self.children[0][*row].clone()))?;
                }
                Ok(())
            }
        }
    }

    /// RANK and its kind with ORDER BY among their arguments: over the frame, in that order.
    fn ranking_in_frame(&self, position: usize, rows: &[usize]) -> Result<Value> {
        use WindowFunction::*;
        let keys = self.arg_keys.as_ref().expect("checked by the caller");
        let own = &keys[position];
        let count = rows.len();
        let below = rows.iter().filter(|r| keys[**r] < *own).count();
        let own_or_below = rows.iter().filter(|r| keys[**r] <= *own).count();
        let row_number = below + rows.iter().filter(|r| keys[**r] == *own && **r < position).count() + 1;
        Ok(match self.window.function {
            RowNumber => Value::bigint(row_number as i64),
            Rank => Value::bigint(below as i64 + 1),
            DenseRank => {
                let distinct: HashSet<&Vec<u8>> = rows.iter().map(|r| &keys[*r]).filter(|k| **k < *own).collect();
                Value::bigint(distinct.len() as i64 + 1)
            }
            PercentRank if count > 1 => Value::double(below as f64 / (count - 1) as f64),
            PercentRank => Value::double(0.0),
            CumeDist if count > 0 => Value::double(own_or_below as f64 / count as f64),
            CumeDist => Value::double(0.0),
            _ if count == 0 => Value::null(LogicalType::BIGINT),
            _ => ntile(&self.children[0][position], count, (row_number - 1).min(count - 1))?,
        })
    }

    fn lead_lag(&self, position: usize, begin: usize, end: usize, frame: (usize, usize)) -> Result<Value> {
        let window = self.window;
        let lead = window.function == WindowFunction::Lead;
        let offset = match self.children.get(1) {
            Some(offsets) => match offsets[position].as_i128() {
                Some(offset) => offset,
                None => return Ok(Value::null(window.return_type.clone())),
            },
            None => 1,
        };
        let forward = if lead { offset } else { -offset };
        let default = || match self.children.get(2) {
            Some(defaults) => defaults[position].clone(),
            None => Value::null(window.return_type.clone()),
        };
        if let Some(keys) = &self.arg_keys {
            let rows = self.frame_rows(frame, position, window.ignore_nulls);
            let own_key = (&keys[position], position);
            // the rows before this one, and if it isn't there, the place where it would go
            let own_row = rows.iter().filter(|r| (&keys[**r], **r) < own_key).count() as i128;
            let mut target = own_row + forward;
            if frame.0 > position || position >= frame.1 {
                if offset == 0 {
                    return Ok(self.children[0][position].clone());
                }
                if lead == (offset > 0) {
                    target -= 1;
                }
            }
            return Ok(usize::try_from(target)
                .ok()
                .and_then(|at| rows.get(at))
                .map_or_else(default, |row| self.children[0][*row].clone()));
        }
        if forward == 0 {
            return Ok(self.children[0][position].clone());
        }
        let usable = |p: usize| self.filtered_in[p] && !(window.ignore_nulls && self.children[0][p].is_null());
        let mut remaining = forward.unsigned_abs();
        let target = if forward > 0 {
            (position + 1..end).find(|p| {
                if usable(*p) {
                    remaining -= 1;
                }
                remaining == 0
            })
        } else {
            (begin..position).rev().find(|p| {
                if usable(*p) {
                    remaining -= 1;
                }
                remaining == 0
            })
        };
        Ok(target.map_or_else(default, |row| self.children[0][row].clone()))
    }

    fn run_aggregate(&self, begin: usize, frames: &[(usize, usize)], result: &mut Results) -> Result<()> {
        let window = self.window;
        let function = window.aggregate.as_ref().expect("an aggregate window has a function");
        let count = self.sorted.rows.len();
        let input = self.input.as_ref();
        let input_type = window.children.first().map(|c| &c.return_type);
        let keys = self.input_keys.as_ref();
        let incremental = window.exclude == WindowExclude::NoOther && !window.distinct && self.arg_keys.is_none();
        let mut states = [function.kind.initial_state()];
        let mut previous: Option<(usize, usize)> = None;
        // the result of the frame before, where a state is more than numbers
        let mut last: Option<Value> = None;
        let mut work = Work::default();
        let mut rows: Vec<(usize, usize)> = Vec::new();
        for (index, frame) in frames.iter().enumerate() {
            let position = begin + index;
            let same = incremental && previous == Some(*frame);
            rows.clear();
            if incremental {
                let extends = previous.filter(|(from, to)| *from == frame.0 && *to <= frame.1 && *from < *to);
                let from = match extends {
                    Some((_, to)) => to,
                    None => {
                        states = [function.kind.initial_state()];
                        frame.0
                    }
                };
                rows.extend((from..frame.1).filter(|p| self.filtered_in[*p]).map(|p| (p, 0)));
                previous = Some(*frame);
            } else {
                states = [function.kind.initial_state()];
                rows.extend(self.frame_rows(*frame, position, false).into_iter().map(|p| (p, 0)));
                if let Some(keys) = keys.filter(|_| window.distinct) {
                    let mut seen = HashSet::new();
                    let is_null = |p: usize| input.is_some_and(|input| !input.is_valid(p));
                    rows.retain(|(p, _)| !is_null(*p) && seen.insert(&keys[*p]));
                }
            }
            // the check goes by the rows summed, not by the frames: a frame that slides is summed again at each row
            work.add(rows.len())?;
            let added = match (rows.as_slice(), &self.unified) {
                ([], _) => true,
                ([(row, _)], Some(input)) => function.update_row(input, *row, &mut states[0]),
                _ => false,
            };
            if !added {
                function.update_keyed(input, count, &rows, &mut states, keys)?;
            }
            if let AggregateState::Count(_)
            | AggregateState::Integer { .. }
            | AggregateState::Double { .. }
            | AggregateState::Deviation(_) = &states[0]
            {
                result.push_state(states[0].clone(), window)?;
                continue;
            }
            // the states before it may have been numbers, as a deviation's are from its first row on
            result.flush(window)?;
            let value = match last.take().filter(|_| same) {
                Some(value) => value,
                None => function.finalize(&states[0], &window.return_type, input_type)?,
            };
            result.push(&value)?;
            last = Some(value);
        }
        Ok(())
    }

    /// `WindowFillExecutor`: NULLs become what a line through their neighbours says.
    fn run_fill(&self, begin: usize, end: usize, result: &mut Results) -> Result<()> {
        let window = self.window;
        let values = &self.children[0];
        // the order to measure along: the argument's, or else the window's
        let along = &self.children[1];
        let mut rows: Vec<usize> = (begin..end).collect();
        if let Some(keys) = &self.arg_keys {
            rows.sort_by(|a, b| keys[*a].cmp(&keys[*b]).then(a.cmp(b)));
        }
        // `FillValueFunction`: a value counts if it is there and finite
        let finite = |v: &Value| number(v).filter(|n| n.is_finite());
        let points: Vec<(usize, Option<f64>, Option<f64>)> = rows
            .iter()
            .map(|p| (*p, finite(&along[*p]), finite(&values[*p])))
            .collect();
        let mut all = values[begin..end].to_vec();
        // the neighbours with values, up to an order value that does not count
        let neighbours = |side: &mut dyn Iterator<Item = &(usize, Option<f64>, Option<f64>)>| {
            let mut found = Vec::new();
            for (p, x, y) in side {
                let Some(x) = x else { break };
                if let Some(y) = y {
                    found.push(((*x, *y), *p));
                    if found.len() == 2 {
                        break;
                    }
                }
            }
            found
        };
        for (at, (position, x, _)) in points.iter().enumerate() {
            if !values[*position].is_null() {
                continue;
            }
            let Some(x) = *x else {
                continue;
            };
            let before = neighbours(&mut points[..at].iter().rev());
            let after = neighbours(&mut points[at + 1..].iter());
            let line = match (before.as_slice(), after.as_slice()) {
                ([low, ..], [high, ..]) => Some((*low, *high)),
                ([last, previous], []) => Some((*previous, *last)),
                ([], [first, next]) => Some((*first, *next)),
                ([only], []) | ([], [only]) => Some((*only, *only)),
                _ => None,
            };
            let Some((((x0, y0), p0), ((x1, y1), p1))) = line else {
                continue;
            };
            // halved, for orders whose span doesn't fit in a double
            let span = x1 / 2.0 - x0 / 2.0;
            let along_line = if span == 0.0 { 0.0 } else { (x / 2.0 - x0 / 2.0) / span };
            let filled = y0 + (y1 - y0) * along_line;
            // `FillInterpolateFunc`: an interpolated integer lies between the two values, which the
            // double can round past
            let integral = !matches!(
                window.return_type.physical_type(),
                pintaildb_common::types::PhysicalType::Float | pintaildb_common::types::PhysicalType::Double
            );
            let hugeint = window.return_type.physical_type() == pintaildb_common::types::PhysicalType::Int128;
            let value = if hugeint && (0.0..=1.0).contains(&along_line) {
                // `InterpolateOperator::Operation(hugeint_t)`: from the exact difference, which can overflow
                let (Some(lo), Some(hi)) = (values[p0].as_i128(), values[p1].as_i128()) else {
                    continue;
                };
                let interpolated = match hi.checked_sub(lo) {
                    Some(delta) => {
                        let offset = (delta as f64 * along_line) as i128;
                        lo.checked_add(offset).ok_or_else(|| {
                            Error::new(
                                ErrorKind::OutOfRange,
                                format!("Overflow in HUGEINT addition: {lo} + {offset}"),
                            )
                        })?
                    }
                    None => (lo as f64 + (hi as f64 - lo as f64) * along_line) as i128,
                };
                Value::new(window.return_type.clone(), ValueData::Int128(interpolated))?
            } else if integral && (0.0..=1.0).contains(&along_line) {
                let ((low, low_at), (high, high_at)) = if y0 <= y1 {
                    ((y0, p0), (y1, p1))
                } else {
                    ((y1, p1), (y0, p0))
                };
                if filled <= low {
                    values[low_at].clone()
                } else if filled >= high {
                    values[high_at].clone()
                } else {
                    like(&window.return_type, filled)?
                }
            } else {
                like(&window.return_type, filled)?
            };
            all[*position - begin] = value;
        }
        all.iter().try_for_each(|value| result.push(value))
    }
}

/// The number a value stands for, the unscaled one for DECIMAL.
fn number(value: &Value) -> Option<f64> {
    match value.data() {
        ValueData::Float(v) => Some(f64::from(*v)),
        ValueData::Double(v) => Some(*v),
        _ => value.as_i128().map(|v| v as f64),
    }
}

/// `number` in reverse.
fn like(ty: &LogicalType, number: f64) -> Result<Value> {
    use pintaildb_common::types::PhysicalType as P;
    let rounded = number.round();
    // a value the type cannot hold is NULL: past an integer's range, or a DECIMAL's width
    let range = match ty.physical_type() {
        P::Int8 => Some((f64::from(i8::MIN), f64::from(i8::MAX))),
        P::Int16 => Some((f64::from(i16::MIN), f64::from(i16::MAX))),
        P::Int32 => Some((f64::from(i32::MIN), f64::from(i32::MAX))),
        P::Int64 => Some((i64::MIN as f64, i64::MAX as f64)),
        P::Int128 => Some((i128::MIN as f64, i128::MAX as f64)),
        P::UInt8 => Some((0.0, f64::from(u8::MAX))),
        P::UInt16 => Some((0.0, f64::from(u16::MAX))),
        P::UInt32 => Some((0.0, f64::from(u32::MAX))),
        P::UInt64 => Some((0.0, u64::MAX as f64)),
        P::UInt128 => Some((0.0, u128::MAX as f64)),
        _ => None,
    };
    // (exclusive bounds) a DECIMAL holds fewer digits than its integer, and coarse timestamps have to
    // be timestamps in microseconds, short of the infinities
    let micros = i64::MAX as f64;
    let range = match (ty.decimal_properties(), ty.id()) {
        (Some((width, _)), _) => {
            let limit = 10f64.powi(i32::from(width));
            Some((-limit, limit))
        }
        (None, LogicalTypeId::TimestampSec) => Some((-micros / 1e6, micros / 1e6)),
        (None, LogicalTypeId::TimestampMs) => Some((-micros / 1e3, micros / 1e3)),
        // an integer's minimum is a double, its maximum plus one is the double past it
        (None, _) => range.map(|(low, high)| (low.next_down(), high + 1.0)),
    };
    if let Some((low, high)) = range
        && (!rounded.is_finite() || rounded <= low || rounded >= high)
    {
        return Ok(Value::null(ty.clone()));
    }
    let data = match ty.physical_type() {
        P::Float => ValueData::Float(number as f32),
        P::Double => ValueData::Double(number),
        P::Int8 => ValueData::Int8(rounded as i8),
        P::Int16 => ValueData::Int16(rounded as i16),
        P::Int32 => ValueData::Int32(rounded as i32),
        P::Int64 => ValueData::Int64(rounded as i64),
        P::Int128 => ValueData::Int128(rounded as i128),
        P::UInt8 => ValueData::UInt8(rounded as u8),
        P::UInt16 => ValueData::UInt16(rounded as u16),
        P::UInt32 => ValueData::UInt32(rounded as u32),
        P::UInt64 => ValueData::UInt64(rounded as u64),
        P::UInt128 => ValueData::UInt128(rounded as u128),
        _ => return evaluate_scalar(&BoundExpr::constant(Value::double(number)).cast_to(ty, false)),
    };
    // times stop at the end of the day
    let day = match ty.id() {
        LogicalTypeId::Time => Some(86_400_000_000.0),
        LogicalTypeId::TimeNs => Some(86_400_000_000_000.0),
        _ => None,
    };
    if day.is_some_and(|day| !(0.0..=day).contains(&rounded)) {
        return Ok(Value::null(ty.clone()));
    }
    Value::new(ty.clone(), data)
}

/// `WindowNtileExecutor`, with thanks from SQLite's ntileValueFunc().
fn ntile(buckets: &Value, total: usize, row: usize) -> Result<Value> {
    let Some(buckets) = buckets.as_i128() else {
        return Ok(Value::null(LogicalType::BIGINT));
    };
    if buckets <= 0 {
        return Err(invalid_input("Argument for ntile must be greater than zero"));
    }
    let total = total as i128;
    let buckets = buckets.min(total);
    let size = total / buckets;
    let large = total - buckets * size;
    let small_start = large * (size + 1);
    let row = row as i128;
    let bucket = if row < small_start {
        1 + row / (size + 1)
    } else {
        1 + large + (row - small_start) / size
    };
    Ok(Value::bigint(bucket as i64))
}

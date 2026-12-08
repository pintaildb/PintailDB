# Distributed queries: design draft ("Level 3")

Status, 2026-12-08: a draft, nothing built. Revised the same day after a survey of about 25 distributed
engines (Spark, Flink, Daft, Ray Data, Trino, Prestissimo/Velox, Impala, Greenplum, StarRocks, Doris,
ClickHouse, CockroachDB, Ballista, datafusion-distributed, Databend, Polars Cloud, Sail, Snowflake,
BigQuery/Dremel, Redshift, Polaris, MotherDuck, smallpond); the main sources are in §13.
`PINTAIL_SERVER_DESIGN.md` §9 says distributed queries are not planned and that nothing in the server
design blocks a coordinator built on top later. This document says what that coordinator, and the engine
changes under it, would be.

## 1. Goal

Run one query across several processes, on one machine or many, for joins, aggregations and ETL whose
working set is larger than one node's memory and local disk.

The levels of the cloud plan:

- **Level 1:** `pintail-server`, one process, many clients (`PINTAIL_SERVER_DESIGN.md`). Built.
- **Level 2:** data on object storage (`OBJECT_STORAGE_DESIGN.md`). Built.
- **Level 2b:** many users at once: several `pintail-server` instances over the same object storage, a
  router in front, a result cache (§11). Needs none of Level 3.
- **Level 3:** one query runs across several workers. This document.

### 1.1 When distribution pays

Distribution buys memory and I/O bandwidth for a long tail of large queries, not linear CPU speedup:

- Fleet traces: more than 95% of databases are under 1 TB and more than 95% of queries touch under
  10 GB (MotherDuck, CIDR 2024). At BigQuery, 90% of queries processed under 100 MB. In half of Redshift
  clusters, 80% of queries exactly repeat earlier ones (Redset, VLDB 2024).
- Distributing HyPer, the source of our morsel-driven design, over Gigabit Ethernet made TPC-H SF100
  6× slower than one server; with RDMA and network scheduling it reached 3.5× on six servers
  (Rödiger et al., VLDB 2016).
- Engines that keep each node efficient do win on large data: datafusion-distributed, 12 nodes, TPC-H
  SF100 on S3: 42 s, against Trino 93 s and Spark 261 s (its README).

So concurrency (Level 2b) comes first, and in Level 3 **distribution is an optimizer decision**: a
cluster-configured PintailDB still runs a query in single mode unless the estimated bytes to ship justify
spreading it (as CockroachDB and Datadog's datafusion-distributed do).

## 2. Principle: one engine, two modes

Single-process and distributed are the same code. Every engine in the survey that distributes well keeps
one efficient local engine per node and adds four thin layers: a planner pass that inserts exchanges, a
fragment format, an exchange transport, and a coordinator (Daft Flotilla, Doris, Polaris, Prestissimo,
datafusion-distributed). Spark `local[*]` and Flink's MiniCluster, which run the distributed machinery
in one process, pay for shuffle and serialization even on one machine; we don't.

```
SQL → parser → binder → optimizer → physical plan
                                       │
                 ┌─────────────────────┴─────────────────────┐
        single-process (today)                   distributed (added)
        run the plan as it is              distributed planner inserts
        on the local thread pool           exchanges, cuts the plan into
                                           fragments; workers run each
                                           fragment with the SAME executor
```

A fragment is a set of local pipelines whose first source or last sink is an exchange. Inside a node the
morsel scheduler stays in charge of the cores; the cluster schedules coarse fragments, with one worker
process per node owning all its cores (Daft Flotilla replaced Spark-style one-task-per-core with this).

Shared by both modes: parser, binder, catalog, functions, optimizer, physical operators, pipelines, hash
tables, sort, Parquet reader, storage, file systems. Added for distributed mode only: the distributed
planner pass (§4), exchange operators and transport (§5), fragment serialization (§3), the cluster runtime
(§7).

Rules:

1. **Single mode pays nothing.** No exchanges, no serialization, no extra copies without a cluster.
   Exchanges inside a node stay the in-process pipeline machinery, never a loopback network exchange.
   TPC-H timings against the C++ baseline must not change.
2. **Small queries stay single** in cluster mode (§1.1).
3. **No process-wide state in the engine.** Workers and tests run several engine instances in one
   process; function registry, buffer pool and settings belong to an instance. Known cases to fix:
   the process-wide `RANDOM_STATE` in `function/generic.rs` and the optimizer's thread-local state in
   `optimizer/unused_columns.rs`. Phase 0 audits the rest.
4. **Same results in both modes.** The SQL logic tests run in three modes (§9).
5. **Behaviour one mode lacks fails clearly.** For example, writes to a local `.pintail` file are refused
   in cluster mode with an error, not run differently.

## 3. Fragments: serialized logical subtrees

Workers receive **optimized logical fragments** and plan them physically themselves, as Polars Cloud and
Polaris do (Polaris even re-optimizes each task with fresh statistics). Physical operator structs then
carry no serialization code, and workers resolve functions against their own registry.

- Format: the plan serializer we already have, `storage/serialization/plan.rs` on top of the versioned
  field-id `pintail_common::serializer::BinarySerializer` (what `json_serialize_plan` uses). Its known
  gaps must be closed: `LateralJoin`, `MatchRecognize`, subquery expressions, and file readers that don't
  write their options. An operator that can't be serialized fails the distributed plan with a clear
  error, never a silent fallback.
- Fragment envelope: the logical subtree, the exchange contract (§5: partitioning, keys, order), and the
  split parameters (which files or row groups this task scans).
- The worker's physical planner may choose differently from the coordinator. That is fine except where
  partitioning or order is part of the exchange contract, so the contract is stated on the exchange
  operator, never inferred.
- **Protobuf** (prost, already in `pintail-server`) only for control-plane RPC messages. **Substrait**
  only at the front door, for interop; it is a logical format with few physical operators and deep plans
  hit protobuf nesting limits.
- Capability check: workers register with build ID and extension names and versions (through
  `pintail-ext-host`); the coordinator refuses to send a fragment a worker can't run. Prestissimo's
  experience is that this check is what prevents coordinator–worker skew.
- Acceptance: a `verify_fragment_serialization` setting round-trips every optimized plan before
  execution, and the whole SQL logic corpus passes with it on.

## 4. Distributed planner

A rewrite pass after the optimizer, off unless a cluster is configured. It works from a **distribution
property** on every operator: `single`, `hash(keys)`, `broadcast`, `any`, later `bucketed`. Exchanges are
inserted where a required property isn't met (Polaris's enforcers, Impala's two-phase planning), not case
by case. The plan is then cut into fragments at the exchanges.

| Operator | Plan |
|---|---|
| Scan | split into units (files, Parquet row groups, storage row groups), enumerated lazily in batches; zone maps and the page index prune per split |
| Filter, projection | stay in the fragment of their input |
| Aggregate | partial aggregate per worker → shuffle by group key → final aggregate (existing partial/final split). Holistic aggregates (median, quantile, mode, ordered `string_agg`) shuffle raw rows |
| Join | broadcast when the build side is under a cap (default 100 MB, as Trino, to survive misestimates; Spark uses 10 MB); otherwise shuffle both sides on the key. Co-located joins once storage exposes a stable bucket layout (§6) |
| ORDER BY / Top-N | local sort or top-N, merge at the coordinator. Full sort: range repartition from a sample (Ray uses about 10 sampled rows per output partition) |
| Window | shuffle by PARTITION BY; a window without partition runs on one node |
| DISTINCT, set operations | shuffle by all columns |
| Recursive CTE | one node in version 1 |
| LIMIT | pushed into fragments, applied again at the gather |

Also in the planner:

- **Placeholder exchanges** (Ballista's `UnresolvedShuffleExec`): a downstream fragment starts from a
  placeholder that is bound to real upstream locations when the task is dispatched, and unbound again for
  a retry (§7).
- **Runtime filters across nodes.** We already build min/max and Bloom join filters locally
  (`execution/join_filter.rs`). Broadcast join: the filter goes to the local probe scan and to the
  coordinator, which prunes splits not yet handed out. Partitioned join: the coordinator merges the
  per-worker filters and sends them back (Trino). Scans wait for filters at most a bounded time
  (Doris: 1,000 ms) and filters judged useless from statistics are dropped. Building and merging filters
  stays in typed kernels (CLAUDE.md item 2).
- **Skew inside a node:** a local rebalancing exchange after a shuffle (Doris's Local Exchange).
- **Distribute or not:** the decision of §1.1, from estimated shipped bytes.
- `EXPLAIN` shows fragments, exchanges and their contracts; `EXPLAIN ANALYZE` shows per-node timings.

## 5. Exchange operators (execution)

The exchange decides latency, recovery and adaptivity at once, so it is the one abstraction to get right
early. A sink/source pair in `execution/`:

- **Shuffle:** hash-repartition rows by key to N receivers.
- **Broadcast:** every receiver gets all rows.
- **Gather:** many to one (final result, merge of sorted runs; keeps insertion order with batch indices).
- **Range repartition:** for distributed sort.

### 5.1 Buffers and protocol

- Each exchange sink writes into an **output buffer** addressed by (query, stage, task, partition,
  sequence number), with a byte cap. Starting numbers from Trino: 32 MB shared sink buffer for hash
  partitions, 200 MB for broadcast, 16 MB per response.
- **Receiver-driven:** the consumer asks for data from a sequence number (a token) and acknowledges; the
  producer frees acknowledged data. A re-fetch is therefore idempotent, which makes retry trivial.
  Producers slow down as their buffers fill: that is the backpressure.
- **Streaming by default** (Trino, datafusion-distributed, BigQuery's in-memory tier). The same buffer can
  later spill to the temporary-file manager or persist to object storage **without changing the
  protocol**: that is what task retry and adaptive execution need in phase 6 (Dremel: persisted shuffle
  is the checkpoint that made preemption and runtime re-planning possible).
- When a buffer closes it records **bytes and rows per partition**. Adaptive execution needs exactly
  these, so they are in the format from the start.
- Materialized layout (phase 6): **one data file plus an index per map task, clustered by partition**,
  not one file per partition. Tiny shuffle blocks were the costliest lesson in the survey (LinkedIn: blocks
  of tens of KB, about 15% of compute waiting on fetches; Ballista and Celeborn both moved away from
  them). Over-partition modestly and coalesce on the reduce side (Spark's advisory size: 64 MB).

### 5.2 Pausable pipelines (prerequisite)

A full output buffer must pause the producing pipeline, not block a worker thread; otherwise a few slow
receivers stall the whole morsel pool. MotherDuck had to make DuckDB pipelines pausable for exactly this.
There is no blocked or paused pipeline state under `execution/` today, so a "sink blocked, reschedule
later" result is added to the executor before any exchange is written. Exchange sources need the matching
"source not ready" result.

### 5.3 Transport

The operators talk to an `ExchangeTransport` trait defined in `execution/`; they don't know which
implementation is behind it:

1. **In-memory:** for tests and for running distributed plans inside one process.
2. **Local IPC:** several processes on one machine.
3. **Network:** Arrow Flight (`DoGet`/`DoExchange`) for data, gRPC (tonic) for control.

Each node has **one multiplexer** that batches, serializes and schedules sends for all exchanges of all
queries, instead of every thread holding its own connections (Rödiger et al.: "decoupled exchanges").
That multiplexer is the network implementation of the trait. It lives in `pintail-cluster` (§8) and is
passed in, as CLAUDE.md item 1 asks: `execution` imports nothing above it.

### 5.4 Wire format

**PintailDB's own chunk encoding, carried as opaque bytes in Flight messages**, not Arrow IPC:

- Databend does the same with its own `DataBlock`; Prestissimo even switches to a row format for wide
  shuffles to save memory and network.
- Converting our vectors to Arrow costs most for inline `string_t`, constant and dictionary vectors and
  validity masks, and the Arrow conversion code lives in the top-level `pintail` crate
  (`arrow_import.rs`, `arrow_export.rs`), above `execution`: using it here would break the one-way order.
- A versioned **chunk codec in `pintail-common/vector`** (where `unsafe` is allowed and Miri-checked)
  keeps constant and dictionary vectors compact and compresses with LZ4 by default (about 1.2 GB/s per
  core against about 0.5 GB/s for ZSTD; ZSTD as an option).
- Flight `FlightData` bodies are opaque, so Flight works as framing and transport around our bytes.
  `pintail-server` already depends on `arrow-flight`, `tonic` and `arrow-ipc` with lz4/zstd. Published
  Flight throughput is 1.5–2 GB/s per stream pair, so the transport won't be the first limit.
- Arrow IPC stays the format at the edge: the final result to Flight SQL clients and any interop.
- Phase 2 benchmarks the codec against Arrow IPC export before the choice is final; no published number
  for this conversion exists.

Operators work on typed vector data (CLAUDE.md item 2); per-row `Value` stays out of the exchange path.

## 6. Storage and catalog

- The `.pintail` database file belongs to one machine and has local MVCC, so it is not distributed.
  (MotherDuck's one-writer, many-snapshot-readers storage shows a later path if needed.)
- Version 1 reads shared object storage: Parquet, CSV and JSON on S3, Azure or HTTP(S), through the
  `FileSystem` trait of Level 2. A read-only `ATTACH 's3://...'` database can be scanned the same way,
  split by row group.
- **Shared catalog: an Iceberg REST catalog** (Apache Polaris, Glue, Unity), not one of our own. The
  coordinator holds only cached metadata, so it is stateless and running several coordinators is no
  problem. Iceberg REST **server-side scan planning** (`planTableScan`, `fetchScanTasks`) is a ready-made
  split source: the coordinator fetches file scan tasks and hands them out. Puffin NDV sketches feed the
  cost model.
- **File assignment** (Snowflake): consistent hashing over file names, so each worker's local cache keeps
  hitting and a node joining or leaving moves no data; **file stealing** for skew: an idle worker takes
  over a peer's remaining file and reads it from object storage itself, adding no load to the slow peer.
- **Writes** (phase 7) follow one pattern everywhere: workers write data files and return their metadata;
  the coordinator makes one optimistic atomic commit (an Iceberg metadata swap through the catalog, or a
  Delta put-if-absent of the next log file, now possible on S3 with conditional writes). Distributed
  `COPY ... TO` with one file set per worker can come earlier. Caveat: iceberg-rust 0.10 still lists
  write-conflict validation as in progress; Delta through `delta_kernel`, whose `Engine` trait fits our
  `FileSystem` trait.
- Co-location: once tables expose a stable hash-bucket layout (Iceberg bucket transforms), co-located joins
  skip the shuffle; Redshift KEY distribution, Polaris cells and StarRocks/Doris colocate groups show this
  is the biggest shuffle saver.

## 7. Cluster runtime

- Roles: **coordinator** (parse, plan, schedule, gather) and **worker** (run fragments). Every system
  surveyed uses a central coordinator, not gossip.
- Membership: workers register with a shared secret, a capability descriptor (§3), cores and memory;
  heartbeats carry per-query memory use.
- Scheduling:
  - phased, like Trino's default: probe-side fragments start after their build sides; this lifts the
    pipeline dependency graph we already have from pipelines to fragments;
  - lazy split enumeration in batches, with a cap of pending splits per node;
  - cache-affine assignment and file stealing (§6).
- **Fault tolerance**, in order:
  1. **Whole-query retry** when a worker dies (Snowflake, Presto at Meta), transparent to the client while
     the results already sent fit a dedup buffer (Trino: 32 MB).
  2. **Task retry** (phase 6) from persisted exchange buffers (§5.1): re-run only lost tasks and unbind
     their placeholders. Tasks must be deterministic; a stage with non-deterministic output is marked
     indeterminate and all its consumers re-run (Spark, Dremel).
  - Orchestration as **hierarchical state machines** for task, stage and query, retrying at a coarser level
    when a finer retry fails (Polaris).
- **Adaptive execution** (phase 6), at materialized stage boundaries, from the per-partition statistics of
  §5.1: coalesce small partitions, switch to broadcast join when a side is small, split partitions over
  5× the median and 256 MB (Spark AQE defaults).
- **Memory:**
  - a per-node pool tracking query and operator reservations, which reclaims by spilling at morsel
    boundaries instead of failing (Velox's arbitrator, Photon in Spark's memory manager);
  - a separate budget for exchange buffers (Flink, Databend);
  - per-query caps across the cluster and per node, and a coordinator policy that kills a query when a
    node is blocked (Trino's low-memory killer);
  - the memory-pool trait sits low in the stack, so storage and execution can use it.
- Cancellation and deadlines reach every worker of a query.
- The executor keeps its own thread pool; tokio stays inside the transport and RPC layer (DataFusion had to
  add this split after the fact).
- Security: TLS and the shared secret between nodes, from the server's existing configuration.
- Observability: OpenTelemetry spans across coordinator and workers.
- The coordinator, membership, retry and commit logic is written against an abstract clock, RNG and network
  so it can run under deterministic simulation (§9).

## 8. Crates and binaries

- `pintail-common`: the chunk codec (§5.4); the memory-pool trait.
- `execution/` (later `pintail-execution`): exchange operators, the `ExchangeTransport` trait, the
  in-memory transport, pausable pipelines.
- `planner/` or `optimizer/`: the distributed planner pass, off unless a cluster is configured.
- `storage/serialization/plan.rs`: fragment serialization (§3).
- New crate `pintail-cluster`, above `pintail-main`: coordinator, worker, scheduler, the exchange
  multiplexer and network transport, RPC. Reuses the `tonic`, `prost` and `arrow-flight` versions already
  in `pintail-server`. Behind a Cargo feature, so `pintail`, `libpintail_capi` and the Python package don't
  pull in tokio or gRPC.
- `pintail-server` gains `--coordinator` and `--worker <coordinator-address>`; plain `pintail` stays as
  it is.

**Prerequisite: the crate split of `pintail-core`** (CLAUDE.md item 1). The distributed planner and the
exchange trait need the boundaries the split creates; building a cluster on today's cycle would make the
split harder.

## 9. Testing

Meta's Prestissimo migration report suggests correctness tooling takes as much work as the operators.

- **One corpus, three modes:** every SQL logic test runs in
  1. single mode;
  2. distributed mode with the in-memory transport and N workers (1, 3, 4);
  3. distributed mode with **forced exchanges and forced spill**: every join partitioned, every aggregate
     two-phase, tiny memory limits, exchange buffers small enough to exercise backpressure. Most
     distributed bugs hide in paths ordinary plans never choose.

  Results must match. MotherDuck reused DuckDB's test suite the same way, with a fake network in one
  process. This runs in the normal test suite, before any networking exists.
- **Random strategy forcing:** broadcast vs partitioned join chosen at random gives identical results.
- **Differential runner** in CI: MD5 of sorted results, single vs distributed, over the corpus and TPC-H.
  SQLancer-style oracles (TLP, NoREC, differential query plans) later.
- **Deterministic simulation** of the control plane (madsim or turmoil, as RisingWave does), with injected
  crashes, network partitions and slow nodes. Vector kernels are not simulated.
- A local multi-process cluster for the network transport. Mind the machine's limits (8 cores, 16 GB):
  one cluster run at a time.
- TPC-H at scale factors past one node's memory, on object storage, for the cluster acceptance run.
- Single-mode TPC-H timings must not change (§2 rule 1).

## 10. Phases

Phases 0–3 run on one laptop and bring most of the design risk into the open. Phase 4 is the first version
that runs real queries on several nodes.

| Phase | Work | Done when | Study |
|---|---|---|---|
| 0 | Crate split of `pintail-core`. Move process-wide and thread-local state (`RANDOM_STATE`, optimizer thread-locals, others found) onto the database instance | Clippy gate clean; two engine instances in one process with different settings and extensions give independent results; TPC-H timings unchanged | Doris (per-task local state) |
| 1 | Close the plan serializer's gaps; fragment envelope; `verify_fragment_serialization`; worker capability descriptor | Corpus passes with round-trip verification on; unsupported operators fail clearly | Polars Cloud, Polaris, Prestissimo (capability check) |
| 2 | Pausable pipelines; exchange sink/source (hash, broadcast, gather, range); sequence-numbered capped buffers with per-partition statistics; `ExchangeTransport` and the in-memory transport; chunk codec in `pintail-common`, benchmarked against Arrow IPC | Corpus matches in distributed in-process mode (N = 1, 3, 4) and in forced mode; a slow-consumer test shows bounded memory and no stalled thread pool; single-mode TPC-H within noise | MotherDuck bridge operators, Trino output buffers, Rödiger (multiplexer), Databend exchange |
| 3 | Distributed planner: distribution property and enforcers; scan splits; two-phase aggregate; broadcast join with cap; top-N and gather; LIMIT pushdown; placeholder exchanges; distribute-or-not heuristic; `EXPLAIN` of fragments | Corpus passes in all three modes; random strategy forcing gives identical results; small queries plan as single mode | Impala, datafusion-distributed, Ballista `planner.rs`, CockroachDB |
| 4 | `pintail-cluster`: coordinator and worker roles, registration with capability check, heartbeats, tonic control plane, Flight data plane through the multiplexer; one worker per node; consistent-hash file assignment and stealing; broadcast-join runtime filters with split pruning; whole-query retry; cancellation; TLS and secret; OpenTelemetry; deterministic simulation suite | Local multi-process cluster runs the corpus; TPC-H on Parquet in S3 past one node's memory completes; scan-heavy queries beat single node; killing a worker mid-query retries transparently | Daft Flotilla, Snowflake, Trino, Sail |
| 5 | Partitioned hash join; distributed sort; window; DISTINCT and set operations; holistic aggregates; partitioned-join runtime filters merged at the coordinator; local rebalancing after shuffles; per-node memory pool with exchange budget; differential runner in CI | All 22 TPC-H queries and a TPC-DS subset distributed; a one-hot-key skew test completes without OOM | Greenplum Motions, Doris runtime filters and Local Exchange, Ray range sampling |
| 6 | Buffers that spill or persist (one file plus index per map task, local disk or object storage); task retry with placeholder rollback; indeterminate stages; hierarchical state machines; adaptive execution at stage boundaries; memory arbitrator and coordinator killer | Killing a worker re-runs only lost tasks; long TPC-H runs survive injected failures; AQE helps skewed and misestimated queries without regressing others; forced-spill mode passes the corpus | Ballista shuffle, Trino fault-tolerant execution, Spark AQE, Dremel, Polaris, Velox, Magnet/Celeborn |
| 7 | Iceberg REST catalog as the shared catalog, REST scan planning as the split source; distributed `COPY TO`; Iceberg append and overwrite through one coordinator commit with conflict validation; Delta through `delta_kernel` second | Concurrent-writer tests lose no commits; Puffin NDV statistics feed the cost model; Iceberg v2/v3 delete files are honoured in scans | Iceberg spec and REST protocol, iceberg-rust, Delta |

## 11. Alongside the phases

- **Concurrency scaling (Level 2b):** several `pintail-server` instances over shared object storage behind
  a router, plus a result cache keyed on exact repetition. Needs none of phases 1–3 and can ship before
  phase 4; the traces of §1.1 suggest it serves more users than anything in §10. Redshift handles load
  spikes the same way, by attaching whole extra clusters to the same storage.
- **Correctness tooling (§9):** the three-mode corpus from phase 2, deterministic simulation from phase 4,
  the differential runner from phase 5.

## 12. Decisions and open questions

Decided by the survey:

- Protobuf or serde for plans: **neither for fragments**; they use the existing field-id binary plan
  serializer as logical subtrees (§3). Protobuf for RPC messages only.
- Arrow Flight or our own framing: **both**; Flight is the framing and transport, our chunk codec is the
  payload (§5.4).
- Where the metastore lives: **an external Iceberg REST catalog**; coordinators hold only cached state (§6).
- Is the target data larger than one machine, or many users? **Both: many users
  first** (§11), then intra-query distribution for the tail of queries larger than one machine (§1.1).

Still open:

- The cost of converting our vectors to Arrow IPC against our own codec: measure in phase 2.
- Default broadcast cap and the distribute-or-not threshold: tune on TPC-H and TPC-DS in phases 3–5.
- Pull (Flight `DoGet` with tokens) or credit-based push (`DoExchange`) for the network transport; both fit
  the buffer protocol of §5.1.

## 13. Main sources

- Rödiger et al., "High-Speed Query Processing over High-Speed Networks", VLDB 2016:
  https://www.vldb.org/pvldb/vol9/p228-roediger.pdf
- MotherDuck, CIDR 2024: https://www.cidrdb.org/cidr2024/papers/p46-atwal.pdf
- Redset, VLDB 2024: https://www.vldb.org/pvldb/vol17/p3694-saxena.pdf
- Snowflake, SIGMOD 2016: https://www.cs.cmu.edu/~15721-f24/papers/Snowflake.pdf
- Dremel, VLDB 2020: https://www.vldb.org/pvldb/vol13/p3461-melnik.pdf
- Polaris, VLDB 2020: https://www.vldb.org/pvldb/vol13/p3204-saborit.pdf
- Redshift, SIGMOD 2022: https://www.cs.cmu.edu/~15721-f24/papers/Redshift_Revinvented.pdf
- Prestissimo, PVLDB 19: https://www.vldb.org/pvldb/vol19/p4399-dutta.pdf
- Presto, ICDE 2019: https://trino.io/Presto_SQL_on_Everything.pdf
- Impala, CIDR 2015: https://cidrdb.org/cidr2015/Papers/CIDR15_Paper28.pdf
- Greenplum: https://arxiv.org/pdf/2103.11080
- Magnet, VLDB 2020: https://www.vldb.org/pvldb/vol13/p3382-shen.pdf
- Photon, SIGMOD 2022: https://people.eecs.berkeley.edu/~matei/papers/2022/sigmod_photon.pdf
- Trino docs: fault-tolerant execution https://trino.io/docs/current/admin/fault-tolerant-execution.html,
  exchange https://trino.io/docs/current/admin/properties-exchange.html,
  dynamic filtering https://trino.io/docs/current/admin/dynamic-filtering.html
- Doris pipeline engine:
  https://doris.apache.org/docs/4.x/query-acceleration/optimization-technology-principle/pipeline-execution-engine/
- Spark SQL tuning (AQE): https://spark.apache.org/docs/latest/sql-performance-tuning.html
- Ballista planner: https://github.com/apache/datafusion-ballista/blob/main/ballista/scheduler/src/planner.rs
- datafusion-distributed: https://github.com/datafusion-contrib/datafusion-distributed
- Daft Flotilla:
  https://www.eventual.ai/blog/introducing-flotilla-simplifying-multimodal-data-processing-at-scale
- Polars Cloud distributed engine: https://docs.nanook.pola.rs/run/distributed-engine/
- CockroachDB SQL layer: https://docs.cockroachlabs.com/docs/stable/architecture/sql-layer
- Iceberg REST protocol: https://iceberg.apache.org/docs/nightly/rest-protocol/
- Velox memory: https://facebookincubator.github.io/velox/develop/memory.html
- madsim: https://github.com/madsim-rs/madsim

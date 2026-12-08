# Distributed queries: design draft ("Level 3")

Status, 2026-12-08: a draft, nothing built. `PINTAIL_SERVER_DESIGN.md` §9 says distributed queries are not
planned and that nothing in the server design blocks a coordinator built on top later. This document says
what that coordinator, and the engine changes under it, would be.

## 1. Goal

Run one query across several processes, on one machine or many, the way Spark, Trino or Ballista do,
for data that is larger than one machine or for many users at once.

The levels of the cloud plan:

- **Level 1:** `pintail-server`, one process, many clients (`PINTAIL_SERVER_DESIGN.md`). Built.
- **Level 2:** data on object storage (`OBJECT_STORAGE_DESIGN.md`). Built.
- **Level 3:** one query runs across several workers. This document.

## 2. Principle: one engine, two modes

Single-process and distributed are the same code. Single-process is the degenerate case of the
distributed design, not a separate engine:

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

Shared by both modes (almost everything): parser, binder, catalog, functions, optimizer, physical
operators, pipelines, hash tables, sort, Parquet reader, storage, file systems. A worker is a PintailDB
engine that receives a plan fragment instead of a SQL string.

Added for distributed mode only:

- a distributed planner pass after the optimizer, skipped in single mode (§4);
- exchange operators behind a transport trait (§5);
- plan serialization, needed only to ship fragments (§3);
- a cluster runtime: coordinator, worker registration, scheduler (§7).

Rules that keep single mode as it is:

1. **Single mode pays nothing.** No exchanges, no serialization, no extra copies without a cluster.
   TPC-H timings against the C++ baseline must not change.
2. **No process-wide state in the engine.** Workers and tests run several engine instances in one
   process; function registry, buffer pool and settings belong to an instance.
3. **Same results in both modes.** The SQL logic tests run in both (§9).
4. **Behaviour one mode lacks fails clearly.** For example, writes to a local `.pintail` file are refused
   in cluster mode with an error, not run differently.

## 3. Serializable plans (planner, execution)

- Physical plans, expressions, types and constants serialize to bytes (serde or protobuf). No raw
  pointers or `Arc` handles into the catalog cross the wire; tables are referenced by name and
  snapshot, functions by name and signature.
- Workers resolve functions again against their own registry. Every worker must load the same
  extensions, by name and version, through the extension host (`pintail-ext-host`). The coordinator
  checks this when a worker registers.
- Acceptance: every query in the SQL logic test corpus round-trips its physical plan through
  serialization and gives the same result.

## 4. Distributed planner

A pass after the optimizer that inserts exchanges and cuts the plan into fragments (stages) at them.

| Operator | Plan |
|---|---|
| Scan | split into units (files, Parquet row groups, storage row groups); zone maps and the page index prune per split |
| Filter, projection | stay in the fragment of their input |
| Aggregate | partial aggregate per worker → shuffle by group key → final aggregate. Uses the existing partial/final split. Holistic aggregates (median, quantile, mode, ordered `string_agg`) shuffle raw rows |
| Join | broadcast join when the build side is small; otherwise shuffle both sides on the key. Co-located joins later |
| ORDER BY / Top-N | local sort or top-N, merge at the coordinator. Full distributed sort: range repartition from a sample |
| Window | shuffle by PARTITION BY; a window without partition runs on one node |
| DISTINCT, set operations | shuffle by all columns |
| Recursive CTE | one node in version 1 |
| LIMIT | pushed into fragments, applied again at the gather |

The cost model gains a network cost and needs row-count estimates that hold across nodes.
`EXPLAIN` shows fragments and exchanges; `EXPLAIN ANALYZE` shows per-node timings.

## 5. Exchange operators (execution)

A sink/source pair in `execution/`:

- **Shuffle:** hash-repartition rows by key to N receivers.
- **Broadcast:** every receiver gets all rows.
- **Gather:** many to one (final result, merge of sorted runs).
- **Range repartition:** for distributed sort.

The operators talk to an `ExchangeTransport` trait defined in `execution/`. Implementations:

1. **In-memory channels:** for tests and for running distributed plans inside one process.
2. **Local IPC** (sockets or shared memory): several processes on one machine.
3. **Network** (Arrow Flight for data, gRPC for control): a real cluster.

Operators don't know which one they talk to. The network implementation lives in a higher crate
(§8) and is passed in, as CLAUDE.md item 1 asks: `execution` imports nothing above it.

Data on the wire: `DataChunk` as Arrow IPC batches. The transport needs flow control (backpressure)
and spills to disk when a receiver is slow, through the existing temporary-file manager. Operators
work on typed vector data (CLAUDE.md item 2); per-row `Value` stays out of the exchange path.

## 6. Storage and catalog

- The `.pintail` database file belongs to one machine and has local MVCC, so it is not distributed.
- Version 1 reads shared object storage: Parquet, CSV and JSON on S3, Azure or HTTP(S), through the
  `FileSystem` trait of Level 2. A read-only `ATTACH 's3://...'` database can be scanned the same way,
  split by row group.
- A shared catalog (metastore) on the coordinator, so every node sees the same tables and views.
  Later: Iceberg or Delta table formats.
- Writes need a commit protocol (two-phase commit, or a table format's atomic commit). Version 1 is
  read-only; `COPY ... TO` from a distributed query may come first, with each worker writing its own files.

## 7. Cluster runtime

- Roles: **coordinator** (parse, plan, schedule, gather) and **worker** (run fragments).
- Membership: workers register with the coordinator and send heartbeats; each reports slots
  (threads) and memory.
- Scheduler: a DAG of stages; tasks go to workers, preferring workers near the data.
- Fault tolerance, in order:
  1. retry the whole query when a worker dies (version 1);
  2. keep shuffle output on disk and re-run only the lost tasks (later).
- Cancellation and timeouts reach every worker of a query. Memory limits apply per query and per node.
- The executor keeps its own thread pool; tokio stays inside the transport and RPC layer.
- Security: TLS and authentication between nodes, from the server's existing configuration.

## 8. Crates and binaries

- `execution/` (and later `pintail-execution`): exchange operators, the `ExchangeTransport` trait,
  the in-memory transport.
- `planner/` or `optimizer/`: the distributed planner pass, off unless a cluster is configured.
- New crate `pintail-cluster`, above `pintail-main`: coordinator, worker, scheduler, network
  transport, RPC. Behind a Cargo feature, so `pintail`, `libpintail_capi` and the Python package
  don't pull in tokio or gRPC.
- `pintail-server` gains `--coordinator` and `--worker <coordinator-address>`; plain `pintail` stays
  as it is.

**Prerequisite: the crate split of `pintail-core`** (CLAUDE.md item 1). The distributed planner and the
exchange trait need the boundaries the split creates; building a cluster on today's cycle would make
the split harder.

## 9. Testing

- Every SQL logic test runs in single mode and in distributed mode with the in-memory transport and
  N workers (for example 1, 3 and 4), and results must match. With the in-memory transport this runs
  in the normal test suite, before any networking exists.
- A local multi-process cluster on one machine for the network transport. Mind the machine's limits
  (8 cores, 16 GB): one cluster run at a time.
- TPC-H at scale factors past one machine's memory, on object storage, for the cluster acceptance run.
- Single-mode TPC-H timings must not change (§2 rule 1).

## 10. Phases

| Phase | Work | Needs |
|---|---|---|
| 0 | crate split of `pintail-core` | all sessions pause (CLAUDE.md) |
| 1 | serializable physical plans; round trip over the test corpus | 0 |
| 2 | exchange operators and the in-memory transport; per-instance engine state | 1 |
| 3 | distributed planner: scan splits, filter, projection, aggregate, broadcast join, top-N, gather | 2 |
| 4 | `pintail-cluster`: worker processes, RPC, network transport; Parquet on object storage | 3 |
| 5 | shuffle joins, distributed sort, window, DISTINCT and set operations | 4 |
| 6 | fault tolerance: shuffle output on disk, task retry | 5 |
| 7 | writes and a table format | 6 |

Phases 1–3 run on one laptop and bring most of the design risk into the open. Phase 4 is the first
version that runs real TPC-H queries on several nodes.

## 11. Open questions

- Is the target data larger than one machine, or many concurrent users? If only the second, scan
  splits across nodes (phase 4 on its own, for Parquet on S3) may be enough.
- Protobuf or serde for plans: protobuf gives a stable format across versions; serde is less work
  while coordinator and workers always run the same build.
- Arrow Flight or our own framing on gRPC for data.
- Where the metastore lives once there is more than one coordinator.

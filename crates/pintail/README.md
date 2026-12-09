# pintail

The public Rust API of PintailDB, an analytical SQL database engine. A `Database` lives in memory or in a file;
a `Connection` runs SQL on it, prepares statements, appends rows with an `Appender`, streams results a chunk at
a time or as Arrow record batches, and runs `Relation`s, queries built a step at a time. It wraps
`pintail-main` and re-exports the common types (`Value`, `LogicalType`, `DataChunk`, `Error`); the C API,
shell, notebook, server and Python crates are built on it.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `Database` (`open_in_memory`, `open`, `open_remote`, `connect`), `Connection` (`query`, `prepare`, `execute`, `stream`, `query_arrow`, `appender`, function and type registration), `Appender`, `PreparedStatement`, `ChunkedResult`, `WeakDatabase`, and the re-exports of the public types. |
| `src/relation.rs` | `Relation`: a query built step by step (`table`, `from_sql`, `values`, then `filter`, `project`, `aggregate`, `order`, `limit`, `distinct`, joins) that runs on a connection. |
| `src/arrow_export.rs` | Results as Arrow: `arrow_type`, `arrow_schema`, `arrow_array`, `record_batches` and `chunk_batch` convert result types and rows to Arrow `Schema`s and `RecordBatch`es. |
| `src/arrow_import.rs` | Arrow as data chunks: `arrow_logical_type`, `arrow_into_vector` and `arrow_chunks` read Arrow record batches (for example a Flight SQL bulk ingest) into typed vectors. |

## Example

```rust
use pintail::{Database, Result, Value};

fn main() -> Result<()> {
    let db = Database::open_in_memory()?;
    let mut con = db.connect()?;
    con.query("CREATE TABLE t (i INTEGER, s VARCHAR); INSERT INTO t VALUES (1, 'a'), (2, 'b')")?;

    let result = con.query("SELECT i, s FROM t ORDER BY i")?;
    assert_eq!(result.names, ["i", "s"]);

    let prepared = con.prepare("SELECT s FROM t WHERE i = $1")?;
    let result = con.execute(&prepared, &[Value::integer(2)])?;
    assert_eq!(result.value(0, 0), Value::varchar("b"));
    Ok(())
}
```

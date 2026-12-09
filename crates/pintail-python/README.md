# pintaildb: PintailDB for Python

PintailDB is an in-process analytical SQL database. This package runs it inside Python through a DB API 2.0
(PEP 249) connection, with results as Python values or as Arrow for pyarrow, pandas and Polars, dataframes read as
tables by name, relations built a step at a time, and Python functions callable from SQL. The native part is
written in Rust over the `pintail` crate and built with maturin.

```bash
pip install pintaildb
```

```python
import pintail

con = pintail.connect("analytics.db")          # pintail.connect() for a database in memory
con.execute("CREATE TABLE t AS SELECT * FROM range(10) t(i)")
con.execute("SELECT sum(i) FROM t WHERE i > ?", [4]).fetchone()   # (35,)

# results as pyarrow, pandas or Polars, through Arrow
con.execute("SELECT * FROM t").arrow()      # also .df(), .pl(), .fetch_record_batch(n)

# relations: queries built a step at a time, run when their rows are asked for
rel = con.table("t").filter("i > 2").aggregate("i % 2 AS odd, count(*) AS n", "i % 2")
rel.show()
```

The full guide is [the Python page of the manual](https://pintaildb.github.io/pintaildb/interfaces/python.html).

## Files

### Python package (`python/pintail/`)

| File | What it does |
|---|---|
| `python/pintail/__init__.py` | The `pintail` module: re-exports `Connection` and `Relation` from the native module, `connect` and the module-level functions from `_default`, and the exceptions. |
| `python/pintail/_default.py` | The default connection (an in-memory database opened when first needed): `connect`, `default_connection`, `set_default_connection`, and module-level `execute`, `fetchone`, `fetchall`, ... that run on it or on `connection=`. |
| `python/pintail/exceptions.py` | The exceptions: the PEP 249 classes (`Error`, `DatabaseError`, `ProgrammingError`, ...) and the engine's own errors, which derive from them. |
| `python/pintail/_scan.py` | `pandas_schema` and `pandas_reader`: a pandas frame's schema and an Arrow stream of some of its columns, a batch at a time, for the scan in `src/scan.rs`. |
| `python/pintail/_pintail.pyi` | Type stubs of the native module (`Connection`, `Relation`, `connect`). |
| `python/pintail/py.typed` | Marks the package as typed (PEP 561). |

### Native module (`src/`)

| File | What it does |
|---|---|
| `src/lib.rs` | The `pintail._pintail` module: `PyConnection` (`Connection`), the DB-API connection that is its own cursor, with `execute`, the `fetch*` methods, Arrow results, `register`, `append`, `create_function` and `interrupt`. |
| `src/relation.rs` | `PyRelation` (`Relation`): a query built a step at a time (`filter`, `aggregate`, `join`, ...), bound when made and run when its rows are asked for. |
| `src/stream.rs` | Streamed results: `start` runs the query on a thread of its own and sends record batches through a `Channel`, so `fetchmany`, iteration and record batch readers read a result larger than memory. |
| `src/arrow_io.rs` | Arrow across the Python boundary through `pyo3-arrow`: results out to pyarrow, pandas and Polars, and Python dataframes in (`read`, `ScanState`). |
| `src/scan.rs` | Python dataframes read as a table function while the query runs: `register` adds the function, `replacement` maps an object's name to it, and only the columns the query reads are converted. |
| `src/convert.rs` | `column` and `value`: result columns, as Arrow arrays, to Python objects for `fetchone` / `fetchall`, by SQL type. |
| `src/params.rs` | `to_value`: Python parameters to SQL values for prepared statements. |
| `src/pytypes.rs` | `PyTypes`: the standard-library classes (datetime, Decimal, UUID, ...) that results and parameters use, looked up once per call; date helpers. |
| `src/udf.rs` | Python functions as SQL scalar functions (`create_function`): `PythonFunction` called per row (`native`) or per chunk with pyarrow arrays (`arrow`), results written back through Arrow. |
| `src/writers.rs` | `Relation.write_csv` / `to_csv` and `write_parquet` / `to_parquet`: `CopyOptions` turns keyword arguments into `COPY ... TO` options. |
| `src/error.rs` | Engine errors as the exceptions of `pintail.exceptions` (`engine`, `programming`, `closed`, `not_supported`). |

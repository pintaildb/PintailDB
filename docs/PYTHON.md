# PintailDB for Python

The `pintaildb` package runs PintailDB inside your Python process: no server to start, and the database is a
file (or memory). You import it as `pintail`. It follows the DB API 2.0 (PEP 249). Results come out as Python
tuples, pyarrow tables, pandas or Polars dataframes, and dataframes in your program can be queried by their
variable name.

How the package is built, and why, is in [PYTHON_PACKAGE_DESIGN.md](PYTHON_PACKAGE_DESIGN.md).

## Install

```bash
pip install pintaildb
```

There are wheels for Linux (x86_64, aarch64; glibc 2.28 or later), macOS (Apple silicon and Intel) and
Windows (x64). Each one works with every CPython from 3.9 on. The package needs nothing else. pyarrow, pandas
and Polars are optional: install the ones you use. Python functions in SQL need pyarrow.

On another platform, pip builds the package from source. That needs a Rust toolchain (1.95 or later).

## Connect and query

```python
import pintail

con = pintail.connect()                  # a database in memory, gone when the process ends
con = pintail.connect("sales.db")        # a database file, made if it isn't there
con = pintail.connect("sales.db", read_only=True)
con = pintail.connect(config={"threads": 4, "memory_limit": "2GB"})
```

A connection is a cursor too, as in the `pintaildb` package: `execute` returns the connection, so calls chain.

```python
con.execute("CREATE TABLE trips AS SELECT * FROM 'trips.parquet'")
con.execute("SELECT count(*) FROM trips").fetchone()          # (1048576,)
con.execute("SELECT * FROM trips LIMIT 3").fetchall()         # a list of tuples
con.execute("SELECT * FROM trips").fetchmany(100)
for row in con.execute("SELECT city, fare FROM trips"):
    ...
con.description                                               # names and types of the last result's columns
```

Parameters are `?` (a sequence) or `$name` (a mapping). They are sent as values, never pasted into the SQL:

```python
con.execute("SELECT * FROM trips WHERE city = ? AND fare > ?", ["Pune", 20.0])
con.execute("SELECT * FROM trips WHERE city = $city", {"city": "Pune"})
con.executemany("INSERT INTO cities VALUES (?, ?)", [("Pune", 7), ("Delhi", 32)])   # prepared once
```

`con.close()` closes the connection. Use `with pintail.connect(...) as con:` to close it at the end of a block.

### The default connection

The module has functions of the same names as the connection's methods: `pintail.sql`, `pintail.execute`,
`pintail.fetchall`, `pintail.register`, `pintail.from_df`, `pintail.read_parquet`, `pintail.begin`, ... They run on the
connection passed as `connection=`, or else on the module's default connection, a database in memory opened the first
time it is needed:

```python
pintail.execute("CREATE TABLE t AS SELECT * FROM range(10)")
pintail.sql("SELECT sum(range) FROM t").fetchall()                # [(45,)]
pintail.sql("SELECT 1", connection=con)                            # on `con` instead
pintail.filter(frame, "fare > 20")                                 # a relation over a DataFrame
pintail.default_connection()                                       # the same as pintail.connect(":default:")
pintail.set_default_connection(con)
```

Closing the default connection (`pintail.close()`) loses what its database held; the next call opens a new one.

### Big results

A result streams while its query runs. `execute` returns once the first rows are ready, and `fetchone`, `fetchmany`,
iteration and `fetch_record_batch` read the rest as the query makes them, so a result larger than memory can be read
through. The query waits while its reader falls behind, holding only a few chunks. An error the query hits later is
raised by the fetch that reaches it.

```python
con.execute("SELECT * FROM 'events/*.parquet'")
while rows := con.fetchmany(100_000):
    ...
```

One connection has one open result. Running another statement with `execute` drops the rows of the open result not
fetched yet and stops its query (a record batch reader of it then raises an error). Other uses of the connection, such
as `con.sql(...)` or a transaction call, read the open result in first, so it can still be fetched afterwards. To read
two results at once, use a cursor for each: `con.cursor()`.

`arrow()`, `df()`, `pl()` and `__arrow_c_stream__` build the whole result. So does a query with `$name` parameters.

### Types

| SQL | Python |
|---|---|
| BOOLEAN | `bool` |
| TINYINT … BIGINT, UTINYINT … UBIGINT, HUGEINT, UHUGEINT | `int` |
| FLOAT, DOUBLE | `float` |
| DECIMAL | `decimal.Decimal` |
| VARCHAR, ENUM | `str` |
| BLOB | `bytes` |
| DATE | `datetime.date` (`infinity` is `date.max`, `-infinity` is `date.min`) |
| TIME | `datetime.time` |
| TIMESTAMP (and `_S`, `_MS`, `_NS`) | `datetime.datetime`, naive; nanoseconds are cut to microseconds |
| TIMESTAMP WITH TIME ZONE | `datetime.datetime` in the session's `TimeZone` (`zoneinfo.ZoneInfo`) |
| INTERVAL | `datetime.timedelta` (a month is 30 days) |
| UUID | `uuid.UUID` |
| LIST, ARRAY | `list` |
| STRUCT, MAP | `dict` |
| UNION | the value of its member |
| NULL | `None` |

Every connection has ICU loaded, as in the C++ baseline's Python package: `SET TimeZone = 'Asia/Kolkata'` sets the zone a
connection reads and shows times in (the machine's own zone by default; each cursor has its own setting), and
`Calendar` the calendar. A TIMESTAMP WITH TIME ZONE value comes to Python in the zone the statement ran in. Arrow,
pandas and Polars results still label those columns `UTC`: the instants are the same, shown in UTC.

Parameters go the other way. `int` becomes BIGINT, or HUGEINT or UHUGEINT if it is too large. `list`/`tuple` become a
LIST, and `dict` becomes a STRUCT. An aware `datetime` becomes TIMESTAMP WITH TIME ZONE.

## Arrow, pandas and Polars

Any result can come out as Arrow or a dataframe. It goes through Arrow, so the columns are not copied one value at a time:

```python
con.execute("SELECT * FROM trips").arrow()          # pyarrow.Table
con.execute("SELECT * FROM trips").df()             # pandas.DataFrame
con.execute("SELECT * FROM trips").pl()             # polars.DataFrame
reader = con.execute("SELECT * FROM trips").fetch_record_batch(100_000)   # pyarrow.RecordBatchReader
```

`to_arrow_table(batch_size)` and `to_arrow_reader(batch_size)`, the newer names of the C++ baseline's package, are the same as
`arrow()` and `fetch_record_batch()`.

A connection or relation also has `__arrow_c_stream__`, the Arrow PyCapsule interface. Libraries that take Arrow
streams read it directly, for example `pyarrow.table(con.execute(...))` or `polars.DataFrame(rel)`.

Dataframes go in the other way, by name. A query that names a table the database doesn't have looks for a Python
variable of that name: a pandas or Polars DataFrame (or LazyFrame), a pyarrow Table, RecordBatch or RecordBatchReader,
or anything else with `__arrow_c_stream__` or `__arrow_c_array__`.

```python
import polars as pl

targets = pl.DataFrame({"city": ["Pune", "Delhi"], "target": [100, 300]})
con.execute("""
    SELECT city, count(*) AS trips, any_value(target) AS target
    FROM trips JOIN targets USING (city)
    GROUP BY city
""").pl()
```

To give an object a name that lasts, register it: `con.register("targets", targets)`. Then
`con.unregister("targets")` removes the name. pandas needs pyarrow to be read. A pyarrow dataset
(`pyarrow.dataset.dataset(...)`) can be named too.

An object is read when the query runs, a chunk at a time, and only the columns the query uses: the rows are not
copied into the database first, so a frame is never in memory twice. A pandas frame converts only those columns, a
Polars LazyFrame computes only those, and a dataset reads only those from its files. A pyarrow RecordBatchReader
can be read only once, as in pyarrow.

## Relations

A relation is a query built a step at a time. It runs only when you ask for its rows:

```python
rel = (
    con.table("trips")
    .filter("fare > 10")
    .aggregate("city, avg(fare) AS avg_fare, count(*) AS n", "city")
    .order("n DESC")
    .limit(5)
)
rel.show()                    # prints a table
rel.pl()                      # or fetchall(), arrow(), df(), ...
rel.sql_query()               # the SQL it runs
rel.explain()                 # its plan
```

| Start from | |
|---|---|
| `con.table(name)`, `con.view(name)` | a table or view |
| `con.sql(query, alias="name", params=...)` | a query (`None` for a statement without rows, which it runs); `alias` names it, `params` gives values for its markers |
| `con.from_arrow(obj)`, `con.from_df(df)` | a Python object |
| `con.read_csv(path, **options)`, `con.read_parquet(...)`, `con.read_json(...)` | files; options as in the SQL functions, for example `header=True` |

`params` takes a sequence (`?`, `$1`) or a mapping (`$name`), as `execute` does. The values are converted at the call and
bound each time the relation's rows are read, so a read sees the table as it is then; the column types come from the
values. Relations made from it keep its values, and two relations with values combine (`cross`, `union`, `join`, ...)
when both use `?` or both use names that don't clash. A view can't be made from one, and a query can't name one yet.

```python
recent = con.sql("SELECT * FROM trips WHERE fare > ?", params=[20.0])
recent.filter("city = 'Pune'").fetchall()
pintail.query_df(frame, "f", "SELECT count(*) FROM f")       # a DataFrame named `f` in the query
```

The steps are `filter`, `project`/`select`, `aggregate`, `order`/`sort`, `limit`, `distinct`, `join` (`how` is
`inner`, `left`, `right`, `outer`, `semi` or `anti`; the condition is SQL, or a list of column names for `USING`),
`cross`, `union`, `except_`, `intersect` and `set_alias`. `rel.column_name` is a relation of that column.

A relation can be saved with `rel.create("table")`, `rel.insert_into("table")`, or `rel.create_view("name")`, and
written to a file with `rel.write_csv(path, ...)` / `rel.to_csv` or `rel.write_parquet(path, ...)` / `rel.to_parquet`
(`COPY ... TO`). Their keyword arguments are the C++ baseline's package's: for CSV `sep`, `na_rep`, `header`,
`quotechar`, `escapechar`, `date_format`, `timestamp_format`, `quoting` (`"ALL"` or `csv.QUOTE_ALL`) and `encoding`
(UTF-8 only); for Parquet `field_ids`, `row_group_size`, `row_group_size_bytes`, `append`, `filename_pattern` and
`file_size_bytes`; for both `compression`, `partition_by` (a list of columns), `write_partition_columns`,
`per_thread_output`, `use_tmp_file` and `overwrite` (`False` refuses a file that is there):

```python
rel.write_parquet("trips.parquet", compression="zstd")
rel.write_csv("by_city", partition_by=["city"])
pintail.write_csv(frame, "frame.csv")                  # a DataFrame, on the default connection
```

A query can name a relation, as it names a dataframe: `con.sql("SELECT * FROM rel JOIN other USING (id)")`. The
relation's query is read in its place, with the Python objects it read when it was made, so a name reused later
(`rel = con.sql("SELECT ... FROM rel")`) still means what it meant then. The relation must be of the same database: one
made on `con` or on one of its cursors. A relation of another database, or of a closed connection, raises
`InvalidInputException`.

## Loading data

A file is read with SQL (`FROM 'data/*.parquet'`) or a relation (`con.read_parquet(...)`). For rows already in Python,
`append` adds a dataframe, Arrow object or list of tuples to a table. It goes in one bulk insert, much faster than
`executemany`:

```python
con.execute("CREATE TABLE cities (name VARCHAR, population INTEGER)")
con.append("cities", [("Pune", 7), ("Delhi", 32)])
con.append("cities", population_df, by_name=True)     # columns matched by name, not position
```

## Python functions in SQL

```python
def shout(s: str) -> str:
    return s.upper() + "!"

con.create_function("shout", shout)            # types from the annotations
con.execute("SELECT shout(city) FROM trips").fetchall()

con.create_function("half", lambda d: d / 2, ["DECIMAL(10,2)"], "DECIMAL(10,3)")   # or SQL type names
con.create_function("lengths", lambda xs: [len(x) for x in xs], [list[str]], list[int])
```

A `native` function (the default) is called once per row with Python values. With `type="arrow"`, the function is
called once per chunk of up to 2048 rows. It gets pyarrow arrays and returns one, which is much faster for
anything pyarrow.compute can do:

```python
import pyarrow.compute as pc
con.create_function("plus", lambda a, b: pc.add(a, b), [int, int], int, type="arrow")
```

The options:

- **`null_handling`**: the default skips the function for NULL arguments and returns NULL. Pass `"special"` to
  call it with `None`.
- **`exception_handling`**: the default fails the query with the exception's message. Pass `"return_null"` to
  make the row NULL instead.
- **`side_effects=True`**: call the function for every row even when the arguments repeat, and never fold it into
  a constant.

The function holds Python's GIL while it runs, so Python functions don't run in parallel with each other. The rest
of the query does.

## Transactions

Each statement commits on its own, unless you open a transaction:

```python
con.begin()
con.execute("UPDATE accounts SET balance = balance - 10 WHERE id = 1")
con.execute("UPDATE accounts SET balance = balance + 10 WHERE id = 2")
con.commit()             # or con.rollback()
```

`BEGIN`, `COMMIT` and `ROLLBACK` in SQL do the same.

## Threads and stopping queries

A query releases the GIL while it runs, so other Python threads keep going. One connection runs one statement at a
time. For parallel queries, give each thread its own cursor: `con.cursor()` returns a new connection to the same
database.

Ctrl-C stops a running query: it raises `KeyboardInterrupt` within about 50 ms, and the connection stays usable.
From another thread, `con.interrupt()` stops the query running on `con`.

## Errors

Errors are the PEP 249 classes, with subclasses for the engine's kinds of error. All of them are subclasses of
`pintail.Error`:

```python
try:
    con.execute("SELECT * FROM no_such_table")
except pintail.CatalogException as e:      # a ProgrammingError
    print(e)
```

| Class | Its PEP 249 parent | When |
|---|---|---|
| `ParserException` | `ProgrammingError` | the SQL doesn't parse |
| `CatalogException` | `ProgrammingError` | a table, column or function that doesn't exist |
| `BinderException` | `ProgrammingError` | a query that doesn't make sense, e.g. wrong types |
| `InvalidInputException` | `ProgrammingError` | bad arguments, or an exception in a Python function |
| `ConstraintException` | `IntegrityError` | a key or `NOT NULL` violated |
| `ConversionException`, `OutOfRangeException`, `DivideByZeroException` | `DataError` | a value that doesn't fit |
| `TransactionException`, `IOException`, `InterruptException`, `OutOfMemoryException` | `OperationalError` | the database couldn't do it |
| `ConnectionException` | `OperationalError` and `ProgrammingError` | the connection is closed |
| `NotImplementedException` | `NotSupportedError` | a feature PintailDB doesn't have yet |
| `InternalException` | `InternalError` | a bug in PintailDB: the statement fails, and the connection goes on working |

## From the `pintaildb` package

Code written for `pintaildb` mostly runs with the import changed. These are the differences:

- `import pintail`, and `pintail.connect` instead of `pintaildb.connect`. The module-level functions take the same
  `connection=` keyword; the type functions (`list_type`, ...) and the
  appender are not there yet.
- Bulk inserts use `con.append(table, data)`, not an appender object. There is no `remove_function`.
- There is no progress bar. pandas input goes through pyarrow.

The import name `pintail` is also used by an unrelated PyPI package (`pintail`, a documentation site builder).
Don't install both in one environment.

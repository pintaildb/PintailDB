# Connecting: `pintaildb.connect`

`pintaildb.connect(database, read_only, config)` opens a database and returns one connection to it. Each call opens
a **new** database instance, even for a file that is already open in the same process. Only `con.cursor()` gives a
second connection to the same instance. `config` is not given to the database when it opens. It is applied
afterwards as one `SET` per entry on the new connection.

## Step 1: The Python wrapper

`pintaildb.connect` is [`connect` in _default.py](../../crates/pintaildb-python/python/pintaildb/_default.py). It does
two things before the native call:

- `os.fspath(database)`, so a `pathlib.Path` works as well as a string.
- `":default:"` (any case) returns the module's default connection, the one `pintaildb.sql(...)` and the other
  module-level functions use. Passing `read_only` or `config` together with it raises.

```python
pintaildb.connect(":default:") is pintaildb.default_connection()   # True
pintaildb.connect(":default:", config={"threads": 1})
# InvalidInputException: Default connection fetching is only allowed without additional options
```

Everything else goes to the native [`connect` in lib.rs](../../crates/pintaildb-python/src/lib.rs), with the
defaults `database=":memory:"`, `read_only=False`, `config=None`. `config` must be a `dict`. A list of pairs raises
`TypeError: 'list' object is not an instance of 'dict'`.

## Step 2: Open the database, in memory or from a file

Without the GIL, `connect` does the following:

| `database` | Opens |
| --- | --- |
| `":memory:"` or `""` | `Database::open_in_memory()`: a new, empty, private database |
| anything else | `Database::open(path, read_only)`: the file, created if missing (unless `read_only`) |

```python
a = pintaildb.connect(); b = pintaildb.connect("")
a.execute("CREATE TABLE t AS SELECT 1 AS x")
b.execute("SELECT * FROM t")
```

```
CatalogException Catalog Error: Table with name t does not exist!
```

Two in-memory connects are two separate databases. An in-memory `connect()` took 5.9 ms.

A file database writes commits to a write-ahead log (WAL) next to it, `<name>.wal`. The log is moved into the main
file on `CHECKPOINT`, when it gets large, and when the database instance goes away:

```python
con = pintaildb.connect(pathlib.Path("c2.db"))       # 0.012 s for a new file
con.execute("CREATE TABLE t AS SELECT range AS x FROM range(100000)")
```

```
after create: [('c2.db', 12288), ('c2.db.wal', 802616)]
```

`read_only=True` opens the file for reading. Writes to it fail, but temporary tables still work. A missing file is
an error and is not created. For an in-memory database the flag is ignored.

```
read: [(5,)]
INSERT INTO t VALUES (9) -> InvalidInputException: Invalid Input Error: Cannot execute statement of type "INSERT" on database "c1" which is attached in read-only mode!
CREATE TEMP TABLE tt AS SELECT 1 -> ok
read_only missing file -> IOException IO Error: Cannot open database ".../missing.db" in read-only mode: database does not exist
missing.db created? False
in-memory read_only -> CREATE TABLE ok
```

## Step 3: Prepare the first connection

Still without the GIL, `connect` then:

1. calls `database.connect()` to get the engine connection;
2. registers the table function the replacement scan reads Python objects with
   ([`scan::register` in scan.rs](../../crates/pintaildb-python/src/scan.rs)). A replacement scan lets a query name
   a pandas, Polars or pyarrow variable as if it were a table;
3. runs `LOAD icu`, as the C++ baseline's package has ICU built in. This makes the `TimeZone` and `Calendar`
   settings exist.

Any engine error here becomes the matching Python exception. Then `PyConnection::new` wraps the connection. It adds
the replacement scan, takes the connection's interrupt handle (see
[22-interrupt-and-abort.md](22-interrupt-and-abort.md)), and sets `arraysize` to 1. It keeps an `Arc` (a
reference-counted pointer) to the `Database`, so the database lives as long as any Python connection object made
from it.

## Step 4: Apply `config`

Each `(name, value)` pair becomes a statement run through the normal `execute` path:

```
SET "<name>" = <value>
```

The name is quoted (so case and spaces are kept), and the value is turned into a literal by
[`setting_literal` in lib.rs](../../crates/pintaildb-python/src/lib.rs). A `bool` becomes `true` / `false`, an
`int` or `float` is written as is, and anything else becomes a quoted string of `str(value)`. Afterwards the result
is cleared, so `description` is `None` on the new connection.

```python
con = pintaildb.connect(config={"threads": 2, "TimeZone": "Asia/Tokyo",
                                "memory_limit": "1GB", "preserve_insertion_order": False})
```

```
settings: {'threads': 2, 'TimeZone': 'Asia/Tokyo', 'memory_limit': '953.6 MiB', 'preserve_insertion_order': False}
description: None
```

Because it is a plain `SET`, the scope is that of each setting:

| Setting kind | Example | Seen by `con.cursor()` | Seen by another `connect()` |
| --- | --- | --- | --- |
| global (database-wide) | `threads`, `memory_limit`, `preserve_insertion_order` | yes (`threads` 2) | no (`threads` 8) |
| session (per connection) | `TimeZone` | no (the machine's local zone) | no |

Errors are those of `SET`:

```
{'no_such_setting': 1} -> CatalogException Catalog Error: unrecognized configuration parameter no_such_setting
{'threads': 'abc'} -> InvalidInputException Invalid Input Error: Failed to cast value: Could not convert string 'abc' to INT64
{'access_mode': 'READ_ONLY'} -> InvalidInputException Invalid Input Error: Cannot change access_mode setting while database is running
{'default_order': 'DESC'} -> ok, {'default_order': 'DESC'}
```

## Step 5: More connections to the same database

There is no cache of open databases (the C++ baseline's package has one, `DBInstanceCache`). So:

| Call | Database instance |
| --- | --- |
| `con.cursor()` | the same one: shares tables, global settings and the file; has its own transaction and result |
| `pintaildb.connect(same_path)` again | a new one on the same file, with no lock between them |

[`cursor` in lib.rs](../../crates/pintaildb-python/src/lib.rs) calls `self.database.connect()` and wraps the new
connection. It runs neither `LOAD icu` nor `config`; the global settings and ICU belong to the database, so the
cursor has them already. A cursor keeps working after the connection it came from is closed:

```python
c = pintaildb.connect(); cur = c.cursor(); c.close()
cur.execute("SELECT 5").fetchall()      # [(5,)]
```

Two `connect` calls on one file give two databases that do not see each other's writes. One of them loses its
writes (see Gotchas). Within one process, open the file once and use `cursor()` for each other thread or
connection.

## Step 6: Closing

[`close` in lib.rs](../../crates/pintaildb-python/src/lib.rs) marks the connection closed, stops a result that is
still streaming, drops the result and the objects given to `register`, and drops the engine connection without the
GIL. An open transaction is rolled back. Closing twice does nothing. Afterwards every method that uses the engine,
and every relation made on the connection, raises `ConnectionException: Connection already closed`:

```
execute -> ConnectionException Connection already closed
rel.fetchall -> ConnectionException Connection already closed
cursor -> ConnectionException Connection already closed
sql -> ConnectionException Connection already closed
```

`close()` does **not** close the database. The Python object still holds its `Arc<Database>`, so the database (and
its WAL) stays until the object is garbage collected:

```python
con.close()           # after close(): [('c2.db', 12288), ('c2.db.wal', 802616)]
del con; gc.collect() # after del con: [('c2.db', 536576)]
```

A closed default connection is replaced the next time it is needed:
`pintaildb.default_connection() is not d` gives `True` after `d.close()`.

## Step 7: The `with` block

`__enter__` returns the connection, and `__exit__` calls `close()` and returns `False`, so an exception inside the
block is raised again. Nothing is committed or rolled back on purpose. Autocommit statements are already committed,
and a transaction started with `begin()` is rolled back by the close:

```python
with pintaildb.connect("c6.db") as con:
    con.execute("CREATE TABLE t (x INTEGER)")
    con.begin()
    con.execute("INSERT INTO t VALUES (1)")
# reopened: SELECT count(*) FROM t -> [(0,)]

try:
    with pintaildb.connect("c2.db") as con:
        con.execute("INSERT INTO t VALUES (2)")
        raise ValueError("boom")
except ValueError as e:
    print("ValueError propagates:", e)        # the INSERT is kept
```

As with `close()`, the database stays open after the block while the name `con` still refers to the object.

## Gotchas

**Two `connect()` calls on one file lose writes.** Each call opens its own instance and nothing locks the file:

```python
a = pintaildb.connect("c3.db")
a.execute("CREATE TABLE t (x INTEGER)"); a.execute("INSERT INTO t VALUES (1)")
b = pintaildb.connect("c3.db")
a.execute("INSERT INTO t VALUES (2)")
b.execute("INSERT INTO t VALUES (3)")
a.close(); b.close(); del a, b; gc.collect()
pintaildb.connect("c3.db").execute("SELECT * FROM t ORDER BY x").fetchall()
```

```
b opened while a is open; b sees: [(1,)]
a inserted 2; b sees: [(1,)]
b inserted 3; a sees: [(1,), (2,)]
reopened: [(1,), (3,)]
```

The row `2` is gone. `connect(path, read_only=True)` and `connect(path)` on the same file at the same time also
both succeed. This also happens with a `with` block: the closed connection keeps its database open until the
object is collected, so a later `connect` to the same file opens a second instance.

**`close()` and the end of a `with` block do not checkpoint.** The WAL stays until the connection object is
garbage collected (Step 6). Call `pintaildb.checkpoint(connection=con)` (or `con.execute("CHECKPOINT")`) before
closing if the file must be complete, or `del` the object.

**Settings that must be given at open cannot be passed in `config`.** `config` runs `SET` on a database that is
already open, so `{"access_mode": "READ_ONLY"}` fails with "Cannot change access_mode setting while database is
running". Use `read_only=True` instead.

**A bad `config` still creates the file.** `pintaildb.connect("c5.db", config={"nope": 1})` raises
`CatalogException`, but `c5.db` exists afterwards.

**`read_only=True` is silently ignored for `":memory:"`.** `CREATE TABLE` works on it.

## In short

| Want | Do |
| --- | --- |
| A private scratch database | `pintaildb.connect()` |
| A file | `pintaildb.connect("x.db")`, once per process |
| Another connection or thread on the same database | `con.cursor()` |
| Settings | `config={...}` (runs `SET`; session settings apply to this connection only) |
| Read-only | `read_only=True` (files only) |
| Everything written into the main file | `pintaildb.checkpoint(connection=con)`, or drop the last reference |

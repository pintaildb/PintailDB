# pintaildb: PintailDB for Python

PintailDB in-process from Python, through a DB API 2.0 (PEP 249) connection. Design and later phases:
`docs/PYTHON_PACKAGE_DESIGN.md`.

```python
import pintail

con = pintail.connect("analytics.db")          # pintail.connect() for a database in memory
con.execute("CREATE TABLE t AS SELECT * FROM range(10) t(i)")
con.execute("SELECT sum(i) FROM t WHERE i > ?", [4]).fetchone()   # (35,)
con.execute("SELECT $name AS greeting", {"name": "hi"}).fetchall()

# results as pyarrow, pandas or Polars, through Arrow
con.execute("SELECT * FROM t").arrow()      # also .df(), .pl(), .fetch_record_batch(n)

# Python dataframes are tables, by their variable name
import polars as pl
scores = pl.DataFrame({"i": [1, 2], "score": [10, 20]})
con.execute("SELECT * FROM t JOIN scores USING (i)").pl()
con.register("scores_view", scores)        # a name that outlives the variable

# relations: queries built a step at a time, run when their rows are asked for
rel = con.table("t").filter("i > 2").aggregate("i % 2 AS odd, count(*) AS n", "i % 2")
rel.show()
con.read_csv("data.csv", header=True).join(con.table("t"), "i").pl()
con.append("t", scores.select("i"))         # bulk insert from a dataframe or a list of tuples

# Python functions in SQL (results go through pyarrow, which must be installed)
def shout(s: str) -> str:
    return s.upper() + "!"
con.create_function("shout", shout)
import pyarrow.compute as pc
con.create_function("plus", lambda a, b: pc.add(a, b), [int, int], int, type="arrow")  # a chunk at a time

# Ctrl-C stops a running query (KeyboardInterrupt); con.interrupt() stops it from another thread
```

## Develop

From this folder, in a virtual environment:

```bash
pip install maturin pytest
maturin develop            # builds the extension and installs the package, editable
pytest tests
```

`maturin develop --release` for an optimized engine. `maturin build --release` makes a wheel in
`../../target/wheels`; it is an abi3 wheel, one per platform for every CPython from 3.9.

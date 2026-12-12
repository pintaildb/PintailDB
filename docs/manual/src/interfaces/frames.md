# Frames

A frame is a query written as a chain of method calls over expressions, the way you write one in Polars or Spark,
instead of as SQL text. You get it from Python and from Rust.

```python
import pintaildb
from pintaildb import col

con = pintaildb.connect()
revenue = (
    con.scan_parquet("orders.parquet")
    .filter(col("status") == "shipped")
    .with_columns(total=col("price") * col("qty"))
    .group_by("region")
    .agg(revenue=col("total").sum(), orders=col("id").count())
    .sort("revenue", descending=True)
)
revenue.to_polars()
```

Building a frame reads no data. The query runs when you ask for its rows. Then the frame becomes the same SQL you
would have written, and the optimizer plans it as it plans that SQL: filters are pushed into the scan, only the
columns used are read, and so on. `sql()` shows that SQL and `explain()` the plan.

## Starting a frame

| Python | Rust | Reads |
|---|---|---|
| `con.frame("orders")` | `Frame::table("orders")` | a table or view (`"schema.name"` in Python, `Frame::table_in` in Rust) |
| `con.frame(df)` | | a pandas or Polars DataFrame, a pyarrow Table, anything Arrow can read |
| `con.frame(con.sql("..."))` | `Frame::sql("...")?` | a query |
| `con.scan_parquet(path, **options)` | `Frame::scan_parquet(path)` | Parquet files; `scan_csv` and `scan_json` too, with `read_csv` / `read_json` options |
| | `Frame::values(rows, names)` | constant rows |

`pintaildb.frame(...)`, `pintaildb.scan_parquet(...)` and the others run on the default connection.

## Steps

| Step | Does |
|---|---|
| `filter(pred, ...)` | keeps the rows where every predicate holds |
| `select(expr, ..., name=expr)` | these columns or expressions, in this order |
| `with_columns(expr, ..., name=expr)` | adds columns; one with the name of an existing column replaces it in place |
| `drop(name, ...)` | every column but these |
| `rename({old: new})` | renames, keeping the column's place |
| `group_by(key, ...).agg(expr, ..., name=expr)` | one row per group: the keys, then the aggregates |
| `sort(key, ..., descending=..., nulls_last=...)` | orders the rows; `descending` is one flag or one per key |
| `limit(n)`, `head(n)`, `slice(offset, length)` | some of the rows |
| `unique(subset=None)` | distinct rows, or one row per distinct value of `subset` |
| `join(other, on=..., how=...)` | `how` is `inner`, `left`, `right`, `full`, `semi`, `anti` or `cross`; `left_on` / `right_on` for keys of different names |
| `concat([frames], how=...)` | rows one after the other: `vertical` matches columns by position, `diagonal` by name |

A join keeps the left side's columns, then the right side's without its keys (`full` keeps them). A right column
whose name the left has gets the suffix `_right` (`suffix=` changes it).

## Expressions

| Expression | SQL |
|---|---|
| `col("price")` | the column `price` |
| `lit(3)`, `lit("x")` | a constant |
| `+ - * / // %`, `-e` | arithmetic |
| `== != < <= > >=` | comparisons |
| `&`, `\|`, `~` | AND, OR, NOT |
| `e.is_null()`, `e.is_not_null()`, `e.is_in([...])`, `e.is_between(a, b)`, `e.fill_null(v)` | tests and `coalesce` |
| `e.cast("DECIMAL(10, 2)")` | `CAST` |
| `when(c).then(v).when(c2).then(v2).otherwise(v3)` | `CASE WHEN` |
| `e.sum()`, `mean`, `median`, `min`, `max`, `count`, `n_unique`, `first`, `last`, `std`, `var`, `implode` | aggregates |
| `len()` | `count(*)` |
| `all()`, `exclude("a", ...)` | `*`, `* EXCLUDE (...)` |
| `call("levenshtein", col("a"), col("b"))` | any function by name, including extension functions and your own |
| `sql_expr("price * qty")` | an expression written as SQL |

In Python a plain value next to an expression is a constant: `col("a") == "x"` compares with the text `x`, and
`2 * col("a")` works. Where a column goes (`select`, `sort`, `group_by`), a string is a column name.

Combine conditions with `&`, `|` and `~`, not `and`, `or` and `not`. Python can't overload those, so
`col("a") == 1 and col("b") == 2` raises a `TypeError` instead of silently using one side.

`col`, `lit`, `when` and `concat` are in the `pintaildb` package itself. All of them, `len`, `all`, `exclude`,
`call` and `sql_expr` included, are in `pintaildb.frames`.

### Column names

An expression is named after the column it starts from, as in Polars: `col("price").sum()` is `price`,
`col("a") + col("b")` is `a`, a constant is `literal` and `len()` is `len`. `alias("name")`, or `name=expr` in
`select`, `with_columns` and `agg`, gives another name.

## Results

| Python | Gives |
|---|---|
| `collect()`, `to_arrow()` | a pyarrow Table |
| `to_pandas()`, `to_polars()` | a pandas or Polars DataFrame |
| `fetchall()` | a list of tuples |
| `show()` | prints the first rows |
| `write_parquet(path, ...)`, `write_csv(path, ...)` | writes a file, with the options of `Relation.write_parquet` / `write_csv` |
| `relation()` | a [Relation](python.md#relations) of the frame's query, for everything else a relation does |
| `columns`, `schema` | the names and types of the columns, found without running the query |
| `sql()`, `explain()` | the SQL and the plan |

A frame also hands its rows to anything that reads the Arrow stream interface: `pl.DataFrame(frame)` and
`pa.table(frame)` work.

In Rust the frame holds no connection: pass one to `collect(&mut conn)`, `to_arrow`, `stream_arrow`, `schema`,
`explain` and `to_sql`.

```rust
use pintaildb::frame::{col, lit, Frame};

let db = pintaildb::Database::open_in_memory()?;
let mut conn = db.connect()?;
let result = Frame::table("orders")
    .filter(col("region").eq(lit(1)))
    .group_by(["name"])
    .agg([col("price").sum().alias("revenue")])
    .sort([col("revenue").desc()])
    .collect(&mut conn)?;
```

Rust comparisons are methods (`eq`, `neq`, `lt`, `lt_eq`, `gt`, `gt_eq`), because Rust's `==` must give a `bool`.
Arithmetic and `!`, `&`, `|` are operators.

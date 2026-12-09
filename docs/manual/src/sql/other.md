# Other statements

This page covers the statements that don't query or change data directly: statements that describe tables
and queries (`DESCRIBE`, `SHOW`, `SUMMARIZE`, `EXPLAIN`), settings (`SET`, `RESET`, `PRAGMA`), `CALL`,
prepared statements, `VACUUM` and `ANALYZE`, secrets and a short look at `COPY`.

The examples use this table:

```sql
CREATE TABLE products (
    id    INTEGER PRIMARY KEY,
    name  VARCHAR NOT NULL,
    price DECIMAL(8, 2),
    tags  VARCHAR[]
);
INSERT INTO products VALUES
    (1, 'pen',   1.50, ['office']),
    (2, 'ink',   4.25, NULL),
    (3, 'paper', 3.00, ['office', 'bulk']);
```

## DESCRIBE

`DESCRIBE` shows the columns of a table or view, with their types and whether they may be NULL:

```sql
DESCRIBE products;
```

```text
┌──────────────────────────┐
│         products         │
│                          │
│ id    integer   not null │
│ name  varchar   not null │
│ price decimal            │
│ tags  varchar[]          │
└──────────────────────────┘
```

`DESCRIBE` followed by a query shows the columns that the query returns, without running it:

```sql
DESCRIBE SELECT name, price * 2 AS doubled FROM products;
```

```text
┌──────────────────────────┐
│         products         │
│                          │
│ name    varchar not null │
│ doubled decimal          │
└──────────────────────────┘
```

The shell draws the result of `DESCRIBE` as a box. As a subquery it is an ordinary table, with one row per
column, so you can filter it:

```sql
SELECT column_name, column_type, "null", key
FROM (DESCRIBE products);
```

```text
┌─────────────┬──────────────┬─────────┬─────────┐
│ column_name │ column_type  │  null   │   key   │
│   varchar   │   varchar    │ varchar │ varchar │
├─────────────┼──────────────┼─────────┼─────────┤
│ id          │ INTEGER      │ NO      │ PRI     │
│ name        │ VARCHAR      │ NO      │ NULL    │
│ price       │ DECIMAL(8,2) │ YES     │ NULL    │
│ tags        │ VARCHAR[]    │ YES     │ NULL    │
└─────────────┴──────────────┴─────────┴─────────┘
```

`DESCRIBE TABLE products` and `SHOW products` are the same as `DESCRIBE products`.

## SHOW

`SHOW TABLES` lists the tables and views of the current schema:

```sql
SHOW TABLES;
```

```text
┌──────────┐
│   name   │
│ varchar  │
├──────────┤
│ products │
└──────────┘
```

`SHOW TABLES FROM name` lists those of another database or schema. `SHOW ALL TABLES` lists the tables of every
attached database, with their columns:

```sql
SHOW ALL TABLES;
```

```text
┌──────────┬─────────┬──────────┬─────────────────────────┬─────────────────────────────────────────────────┬───────────┐
│ database │ schema  │   name   │      column_names       │                  column_types                   │ temporary │
│ varchar  │ varchar │ varchar  │        varchar[]        │                    varchar[]                    │  boolean  │
├──────────┼─────────┼──────────┼─────────────────────────┼─────────────────────────────────────────────────┼───────────┤
│ memory   │ main    │ products │ [id, name, price, tags] │ [INTEGER, VARCHAR, 'DECIMAL(8,2)', 'VARCHAR[]'] │ false     │
└──────────┴─────────┴──────────┴─────────────────────────┴─────────────────────────────────────────────────┴───────────┘
```

`SHOW DATABASES` lists the attached databases (see [Databases and transactions](databases.md#list-the-databases)).
`SHOW` followed by the name of a setting shows its value:

```sql
SHOW default_order;
```

```text
┌───────────────┐
│ default_order │
│    varchar    │
├───────────────┤
│ ASC           │
└───────────────┘
```

## SUMMARIZE

`SUMMARIZE` computes statistics for every column of a table or query: the type, smallest and largest value,
an estimate of the number of distinct values, average, standard deviation, quartiles, the number of rows and
the share of NULLs. The average, standard deviation and quartiles are given for numbers and dates only.

```sql
SUMMARIZE products;
```

Its result has a column per statistic and is wide, so it is often used as a subquery to pick some of them:

```sql
SELECT column_name, column_type, min, max, avg, null_percentage
FROM (SUMMARIZE products);
```

```text
┌─────────────┬──────────────┬──────────┬────────────────┬────────────────────┬─────────────────┐
│ column_name │ column_type  │   min    │      max       │        avg         │ null_percentage │
│   varchar   │   varchar    │ varchar  │    varchar     │      varchar       │  decimal(9,2)   │
├─────────────┼──────────────┼──────────┼────────────────┼────────────────────┼─────────────────┤
│ id          │ INTEGER      │ 1        │ 3              │ 2.0                │            0.00 │
│ name        │ VARCHAR      │ ink      │ pen            │ NULL               │            0.00 │
│ price       │ DECIMAL(8,2) │ 1.50     │ 4.25           │ 2.9166666666666665 │            0.00 │
│ tags        │ VARCHAR[]    │ [office] │ [office, bulk] │ NULL               │           33.33 │
└─────────────┴──────────────┴──────────┴────────────────┴────────────────────┴─────────────────┘
```

It also accepts a query instead of a table:

```sql
SELECT column_name, min, max, approx_unique
FROM (SUMMARIZE SELECT name, tags FROM products);
```

```text
┌─────────────┬──────────┬────────────────┬───────────────┐
│ column_name │   min    │      max       │ approx_unique │
│   varchar   │ varchar  │    varchar     │     int64     │
├─────────────┼──────────┼────────────────┼───────────────┤
│ name        │ ink      │ pen            │             3 │
│ tags        │ [office] │ [office, bulk] │             2 │
└─────────────┴──────────┴────────────────┴───────────────┘
```

## EXPLAIN

`EXPLAIN` shows the plan PintailDB chooses for a query, without running it. The plan is a tree of operators,
read from the bottom up: here a scan of `products` that applies the filter and reads only the column `name`.

```sql
EXPLAIN SELECT name FROM products WHERE price > 2;
```

```text,no-check
╭─ Seq Scan ──────────────────╮
│ Table: memory.main.products │
│ Type: Sequential Scan       │
│ Projections: name           │
│ Filters: price > 2.00       │
│ ~1 row                      │
╰─────────────────────────────╯
```

The numbers with `~` are the planner's estimates of the rows each operator returns.

`EXPLAIN ANALYZE` runs the query and shows the plan with what really happened: the rows each operator
returned, and the time taken.

```sql
EXPLAIN ANALYZE SELECT name FROM products WHERE price > 2;
```

```text,no-check
╭─ Summary ───────────╮
│ Total Time: 0.0002s │
╰─────────────────────╯
╭─ Table Scan ────────────────╮
│ Table: memory.main.products │
│ Type: Sequential Scan       │
│ Projections: name           │
│ Filters: price > 2.00       │
│ Row Groups Scanned: 1 / 1   │
│ 2 rows                      │
╰─────────────────────────────╯
```

`EXPLAIN (FORMAT json)` gives the plan as JSON, for programs to read.

## SET and RESET

`SET` changes a setting, `RESET` puts it back to its default. `current_setting(name)` returns the value of a
setting, and the table function `pintaildb_settings()` lists all of them with their values, a description and
their scope.

```sql
SET default_order = 'DESC';
SELECT name FROM products ORDER BY price;
```

```text
┌─────────┐
│  name   │
│ varchar │
├─────────┤
│ ink     │
│ paper   │
│ pen     │
└─────────┘
```

```sql
SELECT current_setting('default_order');
```

```text
┌──────────────────────────────────┐
│ current_setting('default_order') │
│             varchar              │
├──────────────────────────────────┤
│ DESC                             │
└──────────────────────────────────┘
```

```sql
RESET default_order;
SELECT current_setting('default_order');
```

```text
┌──────────────────────────────────┐
│ current_setting('default_order') │
│             varchar              │
├──────────────────────────────────┤
│ ASC                              │
└──────────────────────────────────┘
```

`SET name TO value` is the same as `SET name = value`.

```sql
SELECT name, value, scope
FROM pintaildb_settings()
WHERE name IN ('default_order', 'default_null_order', 'threads');
```

```text,no-check
┌────────────────────┬────────────┬─────────┐
│        name        │   value    │  scope  │
│      varchar       │  varchar   │ varchar │
├────────────────────┼────────────┼─────────┤
│ default_null_order │ NULLS_LAST │ GLOBAL  │
│ default_order      │ ASC        │ LOCAL   │
│ threads            │ 8          │ GLOBAL  │
└────────────────────┴────────────┴─────────┘
```

### Global and session settings

A setting is either *global*, for the whole database and every connection to it, or *local* to one
connection (its session). `scope` in `pintaildb_settings()` says which by default.

- `SET GLOBAL name = value` changes it for every connection.
- `SET SESSION name = value` changes it for this connection only, and overrides the global value.
- Plain `SET` changes a local setting for the session and a global one globally.

`RESET` takes the same words. `RESET SESSION name` (or plain `RESET` on a local setting) drops the session's own
value, so the global value applies again:

```sql
SET GLOBAL default_order = 'DESC';
SET SESSION default_order = 'ASC';
SELECT current_setting('default_order');
```

```text
┌──────────────────────────────────┐
│ current_setting('default_order') │
│             varchar              │
├──────────────────────────────────┤
│ ASC                              │
└──────────────────────────────────┘
```

```sql
RESET SESSION default_order;
SELECT current_setting('default_order');
```

```text
┌──────────────────────────────────┐
│ current_setting('default_order') │
│             varchar              │
├──────────────────────────────────┤
│ DESC                             │
└──────────────────────────────────┘
```

```sql
RESET GLOBAL default_order;
```

Some settings can only be global:

```sql
SET SESSION threads = 2;
```

```text
Catalog Error: option threads cannot be set locally
```

Every setting is listed in [Settings](../config/settings.md).

### Variables

`SET VARIABLE` stores a value under a name for the rest of the session; `getvariable(name)` reads it, and is
NULL for a name that is not set. `RESET VARIABLE` removes it.

```sql
SET VARIABLE min_price = 2;
SELECT name FROM products WHERE price > getvariable('min_price') ORDER BY name;
```

```text
┌─────────┐
│  name   │
│ varchar │
├─────────┤
│ ink     │
│ paper   │
└─────────┘
```

```sql
RESET VARIABLE min_price;
```

## PRAGMA

`PRAGMA` statements are an older way to change settings and to ask about the database. `PRAGMA name = value`
is the same as `SET name = value`; other pragmas return a result:

```sql
PRAGMA table_info('products');
```

```text
┌───────┬─────────┬──────────────┬─────────┬────────────┬─────────┐
│  cid  │  name   │     type     │ notnull │ dflt_value │   pk    │
│ int32 │ varchar │   varchar    │ boolean │  varchar   │ boolean │
├───────┼─────────┼──────────────┼─────────┼────────────┼─────────┤
│     0 │ id      │ INTEGER      │ true    │ NULL       │ true    │
│     1 │ name    │ VARCHAR      │ true    │ NULL       │ false   │
│     2 │ price   │ DECIMAL(8,2) │ false   │ NULL       │ false   │
│     3 │ tags    │ VARCHAR[]    │ false   │ NULL       │ false   │
└───────┴─────────┴──────────────┴─────────┴────────────┴─────────┘
```

Pragmas that return a result are also table functions, named with a `pragma_` prefix, so they can be used in a
query:

```sql
SELECT name, type FROM pragma_table_info('products') WHERE pk;
```

```text
┌─────────┬─────────┐
│  name   │  type   │
│ varchar │ varchar │
├─────────┼─────────┤
│ id      │ INTEGER │
└─────────┴─────────┘
```

Other pragmas include `PRAGMA show_tables`, `PRAGMA database_list`, `PRAGMA database_size` and
`PRAGMA version`. [PRAGMA statements](../config/pragmas.md) lists them all.

## CALL

`CALL` runs a table function and returns its result. It is the same as `SELECT * FROM function(...)`:

```sql
CALL range(3);
```

```text
┌───────┐
│ range │
│ int64 │
├───────┤
│     0 │
│     1 │
│     2 │
└───────┘
```

Table functions that do something rather than return data are run with `CALL` too, such as `dbgen`, which
generates the TPC-H data (see the [tutorial](../getting-started/tutorial.md)).

## PREPARE, EXECUTE and DEALLOCATE

A prepared statement is a statement with placeholders for values, planned once and run many times with
different values. `PREPARE` creates one, `EXECUTE` runs it with values for the placeholders, and
`DEALLOCATE` removes it.

```sql,no-run
PREPARE name AS statement;
EXECUTE name[(value, ...)];
DEALLOCATE [PREPARE] name;
```

Placeholders are numbered (`$1`, `$2`, ...), named (`$name`) or `?`, which are numbered in order:

```sql
PREPARE cheaper_than AS
    SELECT name, price FROM products WHERE price < $1 ORDER BY price;
EXECUTE cheaper_than(3);
```

```text
┌─────────┬──────────────┐
│  name   │    price     │
│ varchar │ decimal(8,2) │
├─────────┼──────────────┤
│ pen     │         1.50 │
└─────────┴──────────────┘
```

```sql
EXECUTE cheaper_than(5);
```

```text
┌─────────┬──────────────┐
│  name   │    price     │
│ varchar │ decimal(8,2) │
├─────────┼──────────────┤
│ pen     │         1.50 │
│ paper   │         3.00 │
│ ink     │         4.25 │
└─────────┴──────────────┘
```

Named placeholders take their values by name, with `:=`:

```sql
PREPARE in_range AS
    SELECT name FROM products WHERE price BETWEEN $low AND $high ORDER BY name;
EXECUTE in_range(low := 2, high := 5);
```

```text
┌─────────┐
│  name   │
│ varchar │
├─────────┤
│ ink     │
│ paper   │
└─────────┘
```

Any statement can be prepared, not only queries:

```sql
PREPARE add_product AS INSERT INTO products VALUES (?, ?, ?, NULL);
EXECUTE add_product(4, 'glue', 2.10);
SELECT count(*) FROM products;
```

```text
┌──────────────┐
│ count_star() │
│    int64     │
├──────────────┤
│            4 │
└──────────────┘
```

Every placeholder needs a value:

```sql
EXECUTE cheaper_than;
```

```text
Invalid Input Error: Values were not provided for the following parameters: 1
```

A prepared statement lasts until the end of the session or until it is removed:

```sql
DEALLOCATE cheaper_than;
DEALLOCATE PREPARE in_range;
DEALLOCATE add_product;
```

## VACUUM and ANALYZE

`VACUUM`, `ANALYZE` and `VACUUM ANALYZE` are accepted for compatibility with PostgreSQL, with or without a
table and a list of its columns. PintailDB keeps its statistics up to date by itself and reclaims space on a
[checkpoint](databases.md#checkpoints-and-the-write-ahead-log), so they only check that the table and columns
exist.

```sql
ANALYZE products;
VACUUM ANALYZE products (price);
```

## CREATE SECRET

A secret holds the credentials PintailDB uses to read and write files on remote storage, such as S3 or
Azure. `CREATE SECRET` makes one for the session; `CREATE PERSISTENT SECRET` stores it in your home
directory, so later sessions have it too. `DROP SECRET` removes one, and `pintaildb_secrets()` lists them,
without the secret values.

```sql,no-run
CREATE [PERSISTENT] SECRET [IF NOT EXISTS] name (
    TYPE s3,
    KEY_ID 'AKIA...',
    SECRET '...',
    REGION 'eu-west-1'
);
DROP [PERSISTENT] SECRET [IF EXISTS] name;
SELECT name, type, persistent FROM pintaildb_secrets();
```

The types and their options are described in the chapter on remote files.

## COPY

`COPY ... TO` writes a table or the result of a query to a file; `COPY ... FROM` reads a file into an existing
table. The format follows from the file's extension, or is given with `FORMAT`. [COPY, EXPORT and IMPORT
DATABASE](../data/copy.md) covers it in full, and each format has its own page.

```sql
COPY products TO 'products.csv' (HEADER);
COPY (SELECT name, price FROM products WHERE price > 2) TO 'dear.csv';
```

Read the files back, into a table with `COPY ... FROM` or directly in a query:

```sql
CREATE TABLE products_copy AS SELECT * FROM products LIMIT 0;
COPY products_copy FROM 'products.csv';
SELECT count(*) FROM products_copy;
```

```text
┌──────────────┐
│ count_star() │
│    int64     │
├──────────────┤
│            4 │
└──────────────┘
```

```sql
SELECT * FROM 'dear.csv';
```

```text
┌─────────┬────────┐
│  name   │ price  │
│ varchar │ double │
├─────────┼────────┤
│ ink     │   4.25 │
│ paper   │    3.0 │
│ glue    │    2.1 │
└─────────┴────────┘
```

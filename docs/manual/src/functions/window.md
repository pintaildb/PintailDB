# Window functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions that only run in a window (`OVER (...)`). The result of each example is shown under it.

| Function | Description |
|---|---|
| [`cume_dist`](#cume_dist) | The number of partition rows preceding or peer with current row / total partition rows. |
| [`dense_rank`](#dense_rank) | The rank of the current row without gaps |
| [`fill`](#fill) | Fill in missing values using linear interpolation with ORDER BY as the X-axis. |
| [`first_value`](#first_value) | The first value of expr in the frame. |
| [`lag`](#lag) | The value of expr n rows after the current row, or the default. |
| [`last_value`](#last_value) | The last value of expr in the frame. |
| [`lead`](#lead) | The value of expr n rows after the current row, or the default. |
| [`match_recognize`](#match_recognize) | Internal window function implementing row pattern matching for MATCH_RECOGNIZE |
| [`nth_value`](#nth_value) | The nth value of expr in the frame. |
| [`ntile`](#ntile) | The row bucket in a window partition for a given bucket count |
| [`percent_rank`](#percent_rank) | The relative rank of the current row as a fraction |
| [`rank`](#rank) | The rank of the current row with gaps |
| [`row_number`](#row_number) | The row number in a window partition |

## cume_dist

```text
cume_dist() → DOUBLE
```

The number of partition rows preceding or peer with current row / total partition rows.

```sql,no-run
SELECT CUME_DIST() OVER (PARTITION BY event ORDER BY points);
```

## dense_rank

```text
dense_rank() → BIGINT
```

The rank of the current row without gaps

Also: `rank_dense`.

```sql,no-run
SELECT DENSE_RANK() OVER (PARTITION BY event ORDER BY points);
```

## fill

```text
fill(expr ANY) → ANY
```

Fill in missing values using linear interpolation with ORDER BY as the X-axis.

```sql,no-run
SELECT FILL(usage) OVER (PARTITION BY customer ORDER BY date);
```

## first_value

```text
first_value(expr ANY) → ANY
```

The first value of expr in the frame. Can IGNORE or RESPECT NULLS.

```sql,no-run
SELECT FIRST_VALUE(athlete) OVER (PARTITION BY event ORDER BY points) AS gold;
```

## lag

```text
lag(col T, offset BIGINT, default ANY) → T
```

The value of expr n rows after the current row, or the default. Can IGNORE or RESPECT NULLS.

```sql,no-run
SELECT LAG(athlete, 1, NULL) OVER (PARTITION BY event ORDER BY points) AS defeated_by;
```

## last_value

```text
last_value(expr ANY) → ANY
```

The last value of expr in the frame. Can IGNORE or RESPECT NULLS.

```sql,no-run
SELECT LAST_VALUE(athlete) OVER (PARTITION BY event ORDER BY points) AS bottom;
```

## lead

```text
lead(col T, offset BIGINT, default ANY) → T
```

The value of expr n rows after the current row, or the default. Can IGNORE or RESPECT NULLS.

```sql,no-run
SELECT LEAD(athlete, 1, NULL) OVER (PARTITION BY event ORDER BY points) AS victorious_over;
```

## match_recognize

```text
match_recognize(columns ANY) → STRUCT(classifier VARCHAR, match_number UBIGINT, is_match_start BOOLEAN, is_match_end BOOLEAN, match_start UBIGINT, match_end UBIGINT, is_excluded BOOLEAN, is_empty BOOLEAN, row_index UBIGINT)[]
```

Internal window function implementing row pattern matching for MATCH_RECOGNIZE

```sql,no-run
SELECT MATCH_RECOGNIZE(PATTERN (A B) DEFINE A AS x > 0, B AS y > 0);
```

## nth_value

```text
nth_value(expr ANY, n BIGINT) → ANY
```

The nth value of expr in the frame. Can IGNORE or RESPECT NULLS.

```sql,no-run
SELECT NTH_VALUE(athlete, 2) OVER (PARTITION BY event ORDER BY points) AS silver;
```

## ntile

```text
ntile(num_buckets BIGINT) → BIGINT
```

The row bucket in a window partition for a given bucket count

```sql,no-run
SELECT NTILE(12) OVER (PARTITION BY client ORDER BY month);
```

## percent_rank

```text
percent_rank() → DOUBLE
```

The relative rank of the current row as a fraction

```sql,no-run
SELECT PERCENT_RANK() OVER (PARTITION BY event ORDER BY points);
```

## rank

```text
rank() → BIGINT
```

The rank of the current row with gaps

```sql,no-run
SELECT RANK() OVER (PARTITION BY event ORDER BY points);
```

## row_number

```text
row_number() → BIGINT
```

The row number in a window partition

```sql,no-run
SELECT ROW_NUMBER() OVER (PARTITION BY client ORDER BY date);
```

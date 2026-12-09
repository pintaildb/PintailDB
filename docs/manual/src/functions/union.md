# Union functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on UNION values. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`union_extract`](#union_extract) | Extract the value with the named tags from the union. |
| [`union_tag`](#union_tag) | Retrieve the currently selected tag of the union as an ENUM |
| [`union_value`](#union_value) | Create a single member UNION containing the argument value. |

## union_extract

```text
union_extract(union UNION, tag VARCHAR) → ANY
```

Extract the value with the named tags from the union. NULL if the tag is not currently selected

```sql,no-run
SELECT union_extract(s, 'k');
```

## union_tag

```text
union_tag(union UNION) → ANY
```

Retrieve the currently selected tag of the union as an ENUM

```sql
SELECT union_tag(union_value(k := 'foo'));
```

```text
k
```

## union_value

```text
union_value() → UNION
```

Create a single member UNION containing the argument value. The tag of the value will be the bound variable name

```sql
SELECT union_value(k := 'hello');
```

```text
hello
```

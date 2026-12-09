# Struct functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on STRUCT values. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`remap_struct`](#remap_struct) | Map a struct to another struct type, potentially re-ordering, renaming and casting members and filling in defaults for missing values |
| [`row`](#row) | Create an unnamed STRUCT (tuple) containing the argument values. |
| [`struct_concat`](#struct_concat) | Merge the multiple STRUCTs into a single STRUCT. |
| [`struct_contains`](#struct_contains) | Check if an unnamed STRUCT contains the value. |
| [`struct_extract`](#struct_extract) | Extract the named entry from the STRUCT. |
| [`struct_extract_at`](#struct_extract_at) | Extract the entry from the STRUCT by position (starts at 1!). |
| [`struct_insert`](#struct_insert) | Adds field(s)/value(s) to an existing STRUCT with the argument values. |
| [`struct_keys`](#struct_keys) | Returns the field names of a STRUCT as a list |
| [`struct_pack`](#struct_pack) | Create a STRUCT containing the argument values. |
| [`struct_position`](#struct_position) | Get the position of the entry in an unnamed STRUCT, starting at 1. |
| [`struct_update`](#struct_update) | Changes field(s)/value(s) to an existing STRUCT with the argument values. |
| [`struct_values`](#struct_values) | Returns the field values of a STRUCT as an UnnamedStruct |

## remap_struct

```text
remap_struct(input ANY, target_type ANY, mapping ANY, defaults ANY) → ANY
```

Map a struct to another struct type, potentially re-ordering, renaming and casting members and filling in defaults for missing values

```sql
SELECT remap_struct({'i': 1, 'j': 2}, NULL::ROW(v1 INT, v2 INT, v3 INT), {'v1': 'j', 'v3': 'i'}, {'v2': NULL::INTEGER});
```

```text
{'v1': 2, 'v2': NULL, 'v3': 1}
```

## row

```text
row() → TUPLE
```

Create an unnamed STRUCT (tuple) containing the argument values.

```sql,no-run
SELECT row(i, i % 4, i / 4);
```

## struct_concat

```text
struct_concat() → STRUCT
```

Merge the multiple STRUCTs into a single STRUCT.

```sql
SELECT struct_concat(struct_pack(i := 4), struct_pack(s := 'string'));
```

```text
{'i': 4, 's': string}
```

## struct_contains

```text
struct_contains(struct TUPLE, entry ANY) → BOOLEAN
```

Check if an unnamed STRUCT contains the value.

Also: `struct_has`.

```sql
SELECT struct_contains(ROW(3, 3, 0), 3);
```

```text
true
```

## struct_extract

```text
struct_extract(struct STRUCT, entry VARCHAR) → ANY
struct_extract(tuple TUPLE, index BIGINT) → ANY
```

Extract the named entry from the STRUCT.

```sql
SELECT struct_extract({'i': 3, 'v2': 3, 'v3': 0}, 'i');
```

```text
3
```

## struct_extract_at

```text
struct_extract_at(struct STRUCT, index BIGINT) → ANY
```

Extract the entry from the STRUCT by position (starts at 1!).

```sql
SELECT struct_extract_at({'i': 3, 'v2': 3, 'v3': 0}, 2);
```

```text
3
```

## struct_insert

```text
struct_insert(struct ANY) → STRUCT
```

Adds field(s)/value(s) to an existing STRUCT with the argument values. The entry name(s) will be the bound variable name(s)

```sql
SELECT struct_insert({'a': 1}, b := 2);
```

```text
{'a': 1, 'b': 2}
```

## struct_keys

```text
struct_keys(struct ANY) → VARCHAR[]
```

Returns the field names of a STRUCT as a list

```sql
SELECT struct_keys({'a': 1, 'b': 2});
```

```text
[a, b]
```

## struct_pack

```text
struct_pack() → STRUCT
```

Create a STRUCT containing the argument values. The entry name will be the bound variable name.

```sql
SELECT struct_pack(i := 4, s := 'string');
```

```text
{'i': 4, 's': string}
```

## struct_position

```text
struct_position(struct TUPLE, entry ANY) → INTEGER
```

Get the position of the entry in an unnamed STRUCT, starting at 1.

Also: `struct_indexof`.

```sql
SELECT struct_position(ROW(3, 3, 0), 3);
```

```text
1
```

## struct_update

```text
struct_update(struct ANY) → STRUCT
```

Changes field(s)/value(s) to an existing STRUCT with the argument values. The entry name(s) will be the bound variable name(s)

```sql
SELECT struct_update({'a': 1}, a := 2);
```

```text
{'a': 2}
```

## struct_values

```text
struct_values(struct STRUCT) → TUPLE
```

Returns the field values of a STRUCT as an UnnamedStruct

```sql
SELECT struct_values({'a': 1, 'b': 'world'});
```

```text
(1, world)
```

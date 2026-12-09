# Enum functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on ENUM types and values. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`enum_code`](#enum_code) | Returns the numeric value backing the given enum value |
| [`enum_first`](#enum_first) | Returns the first value of the input enum type |
| [`enum_last`](#enum_last) | Returns the last value of the input enum type |
| [`enum_range`](#enum_range) | Returns all values of the input enum type as an array |
| [`enum_range_boundary`](#enum_range_boundary) | Returns the range between the two given enum values as an array. |

## enum_code

```text
enum_code(enum ANY) → ANY
```

Returns the numeric value backing the given enum value

```sql,no-run
SELECT enum_code('happy'::mood);
```

## enum_first

```text
enum_first(enum ANY) → VARCHAR
```

Returns the first value of the input enum type

```sql,no-run
SELECT enum_first(NULL::mood);
```

## enum_last

```text
enum_last(enum ANY) → VARCHAR
```

Returns the last value of the input enum type

```sql,no-run
SELECT enum_last(NULL::mood);
```

## enum_range

```text
enum_range(enum ANY) → VARCHAR[]
```

Returns all values of the input enum type as an array

```sql,no-run
SELECT enum_range(NULL::mood);
```

## enum_range_boundary

```text
enum_range_boundary(start ANY, end ANY) → VARCHAR[]
```

Returns the range between the two given enum values as an array. The values must be of the same enum type. When the first parameter is NULL, the result starts with the first value of the enum type. When the second parameter is NULL, the result ends with the last value of the enum type

```sql,no-run
SELECT enum_range_boundary(NULL, 'happy'::mood);
```

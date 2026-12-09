# Variant functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on VARIANT values. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`variant_array_length`](#variant_array_length) | Returns the number of elements in the array for each specified path in the variant, or `0` if not an array. |
| [`variant_bytes_to_variant`](#variant_bytes_to_variant) | Decodes `blob`, a value in the binary Parquet Variant encoding (metadata followed by value), into a `VARIANT`. |
| [`variant_comparator`](#variant_comparator) | Returns a binary sort key that orders `input_variant` according to the logical ordering of VARIANT values (used internally for comparison and ordering). |
| [`variant_contains`](#variant_contains) | Returns whether the needle is contained in the haystack, recursively checking nested arrays and objects. |
| [`variant_exists`](#variant_exists) | Returns a boolean for each specified path, indicating whether that path exists in the variant. |
| [`variant_extract`](#variant_extract) | Returns the entry at `index` from the `input_variant` if it's an ARRAY. |
| [`variant_extract_string`](#variant_extract_string) | Returns the stringified representation for each `path` from the `input_variant`. |
| [`variant_group_array`](#variant_group_array) | Collects the values of `x` into a list and returns it as a `VARIANT`. |
| [`variant_keys`](#variant_keys) | Returns the keys present at the root level of the object. |
| [`variant_normalize`](#variant_normalize) | Normalizes the `input_variant` to a canonical representation. |
| [`variant_to_parquet_variant`](#variant_to_parquet_variant) | Encodes `variant` in the binary Parquet Variant encoding, as a struct of `metadata` and `value` blobs. |
| [`variant_type`](#variant_type) | Returns a list of types for the values at each specified path. |
| [`variant_typeof`](#variant_typeof) | Returns the internal type of the `input_variant`. |

## variant_array_length

```text
variant_array_length(input_variant VARIANT, path VARCHAR[]) → UBIGINT[]
variant_array_length(input_variant VARIANT, path VARCHAR) → UBIGINT
variant_array_length(input_variant VARIANT) → UBIGINT
```

- `variant_array_length(input_variant VARIANT, path VARCHAR[]) → UBIGINT[]`: Returns the number of elements in the array for each specified path in the variant, or `0` if not an array.
- `variant_array_length(input_variant VARIANT, path VARCHAR) → UBIGINT`: Returns the number of elements in the array at the specified path in the variant, or `0` if not an array.
- `variant_array_length(input_variant VARIANT) → UBIGINT`: Returns the number of elements in the variant, or `0` if not an array.

```sql
SELECT variant_array_length({'a': 1, 'b': ['duck', 'goose']}::VARIANT, ['a', 'b']);
```

```text
[0, 2]
```

```sql
SELECT variant_array_length({'a': ['duck', 'goose']}::VARIANT, 'a');
```

```text
2
```

```sql
SELECT variant_array_length(['duck', 'goose']::VARIANT);
```

```text
2
```

## variant_bytes_to_variant

```text
variant_bytes_to_variant(blob BLOB) → VARIANT
```

Decodes `blob`, a value in the binary Parquet Variant encoding (metadata followed by value), into a `VARIANT`.

```sql
SELECT variant_bytes_to_variant('\x01\x00\x00\x14\x2A\x00\x00\x00'::BLOB);
```

```text
42
```

```sql
SELECT variant_bytes_to_variant('\x01\x01\x00\x01a\x02\x01\x00\x00\x05\x14\x01\x00\x00\x00'::BLOB);
```

```text
{'a': 1}
```

## variant_comparator

```text
variant_comparator(input_variant VARIANT) → BLOB
```

Returns a binary sort key that orders `input_variant` according to the logical ordering of VARIANT values (used internally for comparison and ordering).

```sql
SELECT variant_comparator({'a': 1, 'b': 2}::VARIANT);
```

```text
\x0Fb\x00\x02\x02\x80\x02\x00c\x00\x02\x02\x80\x03\x00\x00
```

## variant_contains

```text
variant_contains(variant_haystack VARIANT, variant_needle VARIANT) → BOOLEAN
```

Returns whether the needle is contained in the haystack, recursively checking nested arrays and objects.

```sql
SELECT variant_contains({'a': {'b': 42}}::VARIANT, {'b': 42}::VARIANT);
```

```text
true
```

## variant_exists

```text
variant_exists(input_variant VARIANT, path VARCHAR[]) → BOOLEAN[]
variant_exists(input_variant VARIANT, path VARCHAR) → BOOLEAN
```

- `variant_exists(input_variant VARIANT, path VARCHAR[]) → BOOLEAN[]`: Returns a boolean for each specified path, indicating whether that path exists in the variant.
- `variant_exists(input_variant VARIANT, path VARCHAR) → BOOLEAN`: Returns whether the specified path exists in the variant.

```sql
SELECT variant_exists({'a': 1, 'b': 2}::VARIANT, ['a', 'c']);
```

```text
[true, false]
```

```sql
SELECT variant_exists({'a': { 'a': 1, 'b': 2}}::VARIANT, 'a');
```

```text
true
```

## variant_extract

```text
variant_extract(input_variant VARIANT, index UINTEGER) → VARIANT
variant_extract(input_variant VARIANT, field VARCHAR) → VARIANT
```

- `variant_extract(input_variant VARIANT, index UINTEGER) → VARIANT`: Returns the entry at `index` from the `input_variant` if it's an ARRAY.
- `variant_extract(input_variant VARIANT, field VARCHAR) → VARIANT`: Returns the `field` from the `input_variant` if it's an OBJECT.

```sql,no-run
SELECT variant_extract([1,2,3]::VARIANT, 0);
```

```sql,no-run
SELECT variant_extract({'a': 42, 'b': [1,2,3]::VARIANT, 'b');
```

## variant_extract_string

```text
variant_extract_string(input_variant VARIANT, path VARCHAR[]) → VARCHAR[]
variant_extract_string(input_variant VARIANT, path VARCHAR) → VARCHAR
```

- `variant_extract_string(input_variant VARIANT, path VARCHAR[]) → VARCHAR[]`: Returns the stringified representation for each `path` from the `input_variant`.
- `variant_extract_string(input_variant VARIANT, path VARCHAR) → VARCHAR`: Returns the stringified representation at `path` from the `input_variant`.

```sql,no-run
SELECT variant_extract_string({'a': 42, 'b': [1,2,3]::VARIANT, ['a', 'b']);
```

```sql,no-run
SELECT variant_extract_string({'a': 42, 'b': [1,2,3]::VARIANT, 'b');
```

## variant_group_array

```text
variant_group_array(x)
```

Collects the values of `x` into a list and returns it as a `VARIANT`.

```sql
SELECT variant_group_array(x) FROM (VALUES (1), (2), (3)) t(x);
```

```text,no-check
[1, 2, 3]
```

## variant_keys

```text
variant_keys(input_variant VARIANT) → VARCHAR[]
variant_keys(input_variant VARIANT, path VARCHAR[]) → VARCHAR[][]
variant_keys(input_variant VARIANT, path VARCHAR) → VARCHAR[]
```

- `variant_keys(input_variant VARIANT) → VARCHAR[]`: Returns the keys present at the root level of the object.
- `variant_keys(input_variant VARIANT, path VARCHAR[]) → VARCHAR[][]`: Returns a list of keys present at the level of each specified path.
- `variant_keys(input_variant VARIANT, path VARCHAR) → VARCHAR[]`: Returns the keys present at the level of the specified path.

```sql
SELECT variant_keys({'a': { 'a': 1, 'b': 2}}::VARIANT);
```

```text
[a]
```

```sql
SELECT variant_keys({'a': { 'a': 1, 'b': 2}, 'b': {'c': 3}}::VARIANT, ['a', 'b']);
```

```text
[[a, b], [c]]
```

```sql
SELECT variant_keys({'a': { 'a': 1, 'b': 2}}::VARIANT, 'a');
```

```text
[a, b]
```

## variant_normalize

```text
variant_normalize(input_variant VARIANT) → VARIANT
```

Normalizes the `input_variant` to a canonical representation.

```sql
SELECT variant_normalize({'b': [1,2,3], 'a': 42}::VARIANT);
```

```text
{'a': 42, 'b': [1, 2, 3]}
```

## variant_to_parquet_variant

```text
variant_to_parquet_variant(variant VARIANT) → ANY
```

Encodes `variant` in the binary Parquet Variant encoding, as a struct of `metadata` and `value` blobs.

```sql
SELECT variant_to_parquet_variant(42::VARIANT);
```

```text
{'metadata': '\\x01\\x00\\x00', 'value': '\\x14*\\x00\\x00\\x00'}
```

```sql
SELECT variant_to_parquet_variant({'a': 1}::VARIANT);
```

```text
{'metadata': '\\x01\\x01\\x00\\x01a', 'value': '\\x02\\x01\\x00\\x00\\x05\\x14\\x01\\x00\\x00\\x00'}
```

## variant_type

```text
variant_type(input_variant VARIANT, path VARCHAR[]) → VARCHAR[]
variant_type(input_variant VARIANT) → VARCHAR
variant_type(input_variant VARIANT, path VARCHAR) → VARCHAR
```

- `variant_type(input_variant VARIANT, path VARCHAR[]) → VARCHAR[]`: Returns a list of types for the values at each specified path.
- `variant_type(input_variant VARIANT) → VARCHAR`: Returns the type of the root `input_variant`.
- `variant_type(input_variant VARIANT, path VARCHAR) → VARCHAR`: Returns the type of the value at the specified path.

```sql
SELECT variant_type({'a': { 'a': 1, 'b': 2}, 'b': {'c': 3}}::VARIANT, ['a', 'b']);
```

```text
[OBJECT, OBJECT]
```

```sql
SELECT variant_type({'a': { 'a': 1, 'b': 2}}::VARIANT);
```

```text
OBJECT
```

```sql
SELECT variant_type({'a': { 'a': 1, 'b': 2}}::VARIANT, 'a');
```

```text
OBJECT
```

## variant_typeof

```text
variant_typeof(input_variant VARIANT) → VARCHAR
```

Returns the internal type of the `input_variant`.

```sql
SELECT variant_typeof({'a': 42, 'b': [1,2,3]}::VARIANT);
```

```text
OBJECT(a, b)
```

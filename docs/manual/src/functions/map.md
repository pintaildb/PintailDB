# Map functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on MAP values. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`cardinality`](#cardinality) | Returns the size of the map (or the number of entries in the map) |
| [`map`](#map) | Creates a map from a set of keys and values |
| [`map_concat`](#map_concat) | Returns a map created from merging the input maps, on key collision the value is taken from the last map with that key |
| [`map_contains`](#map_contains) | Checks if a map contains a given key. |
| [`map_contains_entry`](#map_contains_entry) | Returns `true` if `map` contains an entry with the key `key` and the value `value`. |
| [`map_contains_value`](#map_contains_value) | Returns `true` if `map` contains `value` as one of its values. |
| [`map_entries`](#map_entries) | Returns the map entries as a list of keys/values |
| [`map_extract`](#map_extract) | Returns a list containing the value for a given key or an empty list if the key is not contained in the map. |
| [`map_extract_value`](#map_extract_value) | Returns the value for a given key or NULL if the key is not contained in the map. |
| [`map_from_entries`](#map_from_entries) | Returns a map created from the entries of the array |
| [`map_keys`](#map_keys) | Returns the keys of a map as a list |
| [`map_values`](#map_values) | Returns the values of a map as a list |
| [`switch`](#switch) | Creates a switch statement similar to CASE WHEN/THEN |

## cardinality

```text
cardinality(map ANY) → UBIGINT
```

Returns the size of the map (or the number of entries in the map)

```sql
SELECT cardinality( map([4, 2], ['a', 'b']) );
```

```text
2
```

## map

```text
map() → MAP("NULL", "NULL")
map(keys K[], values V[]) → MAP(K, V)
```

Creates a map from a set of keys and values

```sql
SELECT map(['key1', 'key2'], ['val1', 'val2']);
```

```text
{key1=val1, key2=val2}
```

## map_concat

```text
map_concat() → LIST
```

Returns a map created from merging the input maps, on key collision the value is taken from the last map with that key

```sql
SELECT map_concat(map([1, 2], ['a', 'b']), map([2, 3], ['c', 'd']));
```

```text
{1=a, 2=c, 3=d}
```

## map_contains

```text
map_contains(map MAP(K, V), key K) → BOOLEAN
```

Checks if a map contains a given key.

```sql
SELECT map_contains(MAP {'key1': 10, 'key2': 20, 'key3': 30}, 'key2');
```

```text
true
```

## map_contains_entry

```text
map_contains_entry(map, key, value)
```

Returns `true` if `map` contains an entry with the key `key` and the value `value`.

```sql
SELECT map_contains_entry(MAP {'a': 1, 'b': 2}, 'b', 2);
```

```text,no-check
true
```

```sql
SELECT map_contains_entry(MAP {'a': 1, 'b': 2}, 'b', 1);
```

```text,no-check
false
```

## map_contains_value

```text
map_contains_value(map, value)
```

Returns `true` if `map` contains `value` as one of its values.

```sql
SELECT map_contains_value(MAP {'a': 1, 'b': 2}, 2);
```

```text,no-check
true
```

## map_entries

```text
map_entries(map MAP(K, V)) → STRUCT("key" K, "value" V)[]
```

Returns the map entries as a list of keys/values

```sql
SELECT map_entries(map(['key'], ['val']));
```

```text
[{'key': key, 'value': val}]
```

## map_extract

```text
map_extract(map MAP(K, V), key K) → V[]
```

Returns a list containing the value for a given key or an empty list if the key is not contained in the map. The type of the key provided in the second parameter must match the type of the map’s keys else an error is returned

Also: `element_at`.

```sql
SELECT map_extract(map(['key'], ['val']), 'key');
```

```text
[val]
```

## map_extract_value

```text
map_extract_value(map MAP(K, V), key K) → V
```

Returns the value for a given key or NULL if the key is not contained in the map. The type of the key provided in the second parameter must match the type of the map’s keys else an error is returned

```sql
SELECT map_extract_value(map(['key'], ['val']), 'key');
```

```text
val
```

## map_from_entries

```text
map_from_entries(map TUPLE(K, V)[]) → MAP(K, V)
```

Returns a map created from the entries of the array

```sql
SELECT map_from_entries([{k: 5, v: 'val1'}, {k: 3, v: 'val2'}]);
```

```text
{5=val1, 3=val2}
```

## map_keys

```text
map_keys(map MAP(K, V)) → K[]
```

Returns the keys of a map as a list

```sql
SELECT map_keys(map(['key'], ['val']));
```

```text
[key]
```

## map_values

```text
map_values(map MAP(K, V)) → V[]
```

Returns the values of a map as a list

```sql
SELECT map_values(map(['key'], ['val']));
```

```text
[val]
```

## switch

```text
switch(key K, map MAP(K, V)) → V
switch(key K, map MAP(K, V), value V) → V
switch(map MAP(K, V), value V) → V
switch(map MAP(K, V)) → V
```

Creates a switch statement similar to CASE WHEN/THEN

```sql,no-run
SELECT switch(x, map({1 : 1}, default);
```

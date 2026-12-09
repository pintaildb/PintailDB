# List and array functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on LIST and ARRAY values, including lambda functions. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`array_cosine_distance`](#array_cosine_distance) | Computes the cosine distance between two arrays of the same size. |
| [`array_cosine_similarity`](#array_cosine_similarity) | Computes the cosine similarity between two arrays of the same size. |
| [`array_cross_product`](#array_cross_product) | Computes the cross product of two arrays of size 3. |
| [`array_distance`](#array_distance) | Computes the distance between two arrays of the same size. |
| [`array_extract`](#array_extract) | Extracts a single character from a `string` using a (1-based) `index`. |
| [`array_inner_product`](#array_inner_product) | Computes the inner product between two arrays of the same size. |
| [`array_negative_inner_product`](#array_negative_inner_product) | Computes the negative inner product between two arrays of the same size. |
| [`array_value`](#array_value) | Creates an `ARRAY` containing the argument values. |
| [`flatten`](#flatten) | Flattens a nested list by one level. |
| [`generate_series`](#generate_series) | Creates a list of values between `start` and `stop` - the stop parameter is inclusive. |
| [`list_aggregate`](#list_aggregate) | Executes the aggregate function `function_name` on the elements of `list`. |
| [`list_contains`](#list_contains) | Returns true if the list contains the element. |
| [`list_cosine_distance`](#list_cosine_distance) | Computes the cosine distance between two same-sized lists. |
| [`list_cosine_similarity`](#list_cosine_similarity) | Computes the cosine similarity between two same-sized lists. |
| [`list_distance`](#list_distance) | Calculates the Euclidean distance between two points with coordinates given in two inputs lists of equal length. |
| [`list_distinct`](#list_distinct) | Removes all duplicates and `NULL` values from a list. |
| [`list_extract`](#list_extract) | Extract the `index`th (1-based) value from the list. |
| [`list_filter`](#list_filter) | Constructs a list from those elements of the input `list` for which the `lambda` function returns `true`. |
| [`list_grade_up`](#list_grade_up) | Works like list_sort, but the results are the indexes that correspond to the position in the original list instead of the actual values. |
| [`list_has_all`](#list_has_all) | Returns true if all elements of list2 are in list1. |
| [`list_has_any`](#list_has_any) | Returns true if the lists have any element in common. |
| [`list_inner_product`](#list_inner_product) | Computes the inner product between two same-sized lists. |
| [`list_intersect`](#list_intersect) | Returns a list containing the distinct elements that are present in both `list1` and `list2`. |
| [`list_negative_inner_product`](#list_negative_inner_product) | Computes the negative inner product between two same-sized lists. |
| [`list_position`](#list_position) | Returns the index of the `element` if the `list` contains the `element`. |
| [`list_reduce`](#list_reduce) | Reduces all elements of the input `list` into a single scalar value by executing the `lambda` function on a running result and the next list element. |
| [`list_resize`](#list_resize) | Resizes the `list` to contain `size` elements. |
| [`list_reverse_sort`](#list_reverse_sort) | Sorts the elements of the list in reverse order. |
| [`list_select`](#list_select) | Returns a list based on the elements selected by the `index_list`. |
| [`list_slice`](#list_slice) | Extracts a sublist or substring using slice conventions. |
| [`list_sort`](#list_sort) | Sorts the elements of the list. |
| [`list_transform`](#list_transform) | Returns a list that is the result of applying the `lambda` function to each element of the input `list`. |
| [`list_unique`](#list_unique) | Counts the unique elements of a `list`. |
| [`list_value`](#list_value) | Creates a LIST containing the argument values. |
| [`list_where`](#list_where) | Returns a list with the `BOOLEAN`s in `mask_list` applied as a mask to the `value_list`. |
| [`list_zip`](#list_zip) | Zips n `LIST`s to a new `LIST` whose length will be that of the longest list. |
| [`range`](#range) | Creates a list of values between `start` and `stop` - the stop parameter is exclusive. |
| [`unpivot_list`](#unpivot_list) | Identical to list_value, but generated as part of unpivot for better error messages. |

## array_cosine_distance

```text
array_cosine_distance(array1 DOUBLE[ANY], array2 DOUBLE[ANY]) → DOUBLE
array_cosine_distance(array1 FLOAT[ANY], array2 FLOAT[ANY]) → FLOAT
```

Computes the cosine distance between two arrays of the same size. The array elements can not be `NULL`. The arrays can have any size as long as the size is the same for both arguments.

```sql
SELECT array_cosine_distance(array_value(1.0::FLOAT, 2.0::FLOAT, 3.0::FLOAT), array_value(2.0::FLOAT, 3.0::FLOAT, 4.0::FLOAT));
```

```text
0.007416666
```

## array_cosine_similarity

```text
array_cosine_similarity(array1 DOUBLE[ANY], array2 DOUBLE[ANY]) → DOUBLE
array_cosine_similarity(array1 FLOAT[ANY], array2 FLOAT[ANY]) → FLOAT
```

Computes the cosine similarity between two arrays of the same size. The array elements can not be `NULL`. The arrays can have any size as long as the size is the same for both arguments.

```sql
SELECT array_cosine_similarity(array_value(1.0::FLOAT, 2.0::FLOAT, 3.0::FLOAT), array_value(2.0::FLOAT, 3.0::FLOAT, 4.0::FLOAT));
```

```text
0.99258333
```

## array_cross_product

```text
array_cross_product(array1 DOUBLE[3], array2 DOUBLE[3]) → DOUBLE[3]
array_cross_product(array1 FLOAT[3], array2 FLOAT[3]) → FLOAT[3]
```

Computes the cross product of two arrays of size 3. The array elements can not be `NULL`.

```sql
SELECT array_cross_product(array_value(1.0::FLOAT, 2.0::FLOAT, 3.0::FLOAT), array_value(2.0::FLOAT, 3.0::FLOAT, 4.0::FLOAT));
```

```text
[-1.0, 2.0, -1.0]
```

## array_distance

```text
array_distance(array1 DOUBLE[ANY], array2 DOUBLE[ANY]) → DOUBLE
array_distance(array1 FLOAT[ANY], array2 FLOAT[ANY]) → FLOAT
```

Computes the distance between two arrays of the same size. The array elements can not be `NULL`. The arrays can have any size as long as the size is the same for both arguments.

```sql
SELECT array_distance(array_value(1.0::FLOAT, 2.0::FLOAT, 3.0::FLOAT), array_value(2.0::FLOAT, 3.0::FLOAT, 4.0::FLOAT));
```

```text
1.7320508
```

## array_extract

```text
array_extract(list T[], index BIGINT) → T
array_extract(string VARCHAR, index BIGINT) → VARCHAR
array_extract(struct STRUCT, entry VARCHAR) → ANY
array_extract(tuple TUPLE, index BIGINT) → ANY
```

Extracts a single character from a `string` using a (1-based) `index`.

```sql
SELECT array_extract('PintailDB', 2);
```

```text
i
```

## array_inner_product

```text
array_inner_product(array1 FLOAT[ANY], array2 FLOAT[ANY]) → FLOAT
array_inner_product(array1 DOUBLE[ANY], array2 DOUBLE[ANY]) → DOUBLE
```

Computes the inner product between two arrays of the same size. The array elements can not be `NULL`. The arrays can have any size as long as the size is the same for both arguments.

Also: `array_dot_product`.

```sql
SELECT array_inner_product(array_value(1.0::FLOAT, 2.0::FLOAT, 3.0::FLOAT), array_value(2.0::FLOAT, 3.0::FLOAT, 4.0::FLOAT));
```

```text
20.0
```

## array_negative_inner_product

```text
array_negative_inner_product(array1 DOUBLE[ANY], array2 DOUBLE[ANY]) → DOUBLE
array_negative_inner_product(array1 FLOAT[ANY], array2 FLOAT[ANY]) → FLOAT
```

Computes the negative inner product between two arrays of the same size. The array elements can not be `NULL`. The arrays can have any size as long as the size is the same for both arguments.

Also: `array_negative_dot_product`.

```sql
SELECT array_negative_inner_product(array_value(1.0::FLOAT, 2.0::FLOAT, 3.0::FLOAT), array_value(2.0::FLOAT, 3.0::FLOAT, 4.0::FLOAT));
```

```text
-20.0
```

## array_value

```text
array_value() → ARRAY
```

Creates an `ARRAY` containing the argument values.

```sql
SELECT array_value(1.0::FLOAT, 2.0::FLOAT, 3.0::FLOAT);
```

```text
[1.0, 2.0, 3.0]
```

## flatten

```text
flatten(nested_list T[][]) → T[]
```

Flattens a nested list by one level.

```sql
SELECT flatten([[1, 2, 3], [4, 5]]);
```

```text
[1, 2, 3, 4, 5]
```

## generate_series

```text
generate_series(start TIMESTAMP WITH TIME ZONE, stop TIMESTAMP WITH TIME ZONE, step INTERVAL) → TIMESTAMP WITH TIME ZONE[]
generate_series(start TIMESTAMP, stop TIMESTAMP, step INTERVAL) → TIMESTAMP[]
generate_series(start BIGINT, stop BIGINT, step BIGINT) → BIGINT[]
generate_series(start BIGINT, stop BIGINT) → BIGINT[]
generate_series(stop BIGINT) → BIGINT[]
```

Creates a list of values between `start` and `stop` - the stop parameter is inclusive.

```sql
SELECT generate_series(2, 5, 3);
```

```text,no-check
[2, 5]
```

## list_aggregate

```text
list_aggregate(list ANY[], function_name VARCHAR) → ANY
```

Executes the aggregate function `function_name` on the elements of `list`.

Also: `array_aggregate`, `list_aggr`, `array_aggr`, `aggregate`.

```sql
SELECT list_aggregate([1, 2, NULL], 'min');
```

```text
1
```

## list_contains

```text
list_contains(list T[], element T) → BOOLEAN
```

Returns true if the list contains the element.

Also: `array_contains`, `list_has`, `array_has`.

```sql
SELECT list_contains([1, 2, NULL], 1);
```

```text
true
```

## list_cosine_distance

```text
list_cosine_distance(list1 DOUBLE[], list2 DOUBLE[]) → DOUBLE
list_cosine_distance(list1 FLOAT[], list2 FLOAT[]) → FLOAT
```

Computes the cosine distance between two same-sized lists.

```sql
SELECT list_cosine_distance([1, 2, 3], [1, 2, 3]);
```

```text
0.0
```

## list_cosine_similarity

```text
list_cosine_similarity(list1 DOUBLE[], list2 DOUBLE[]) → DOUBLE
list_cosine_similarity(list1 FLOAT[], list2 FLOAT[]) → FLOAT
```

Computes the cosine similarity between two same-sized lists.

```sql
SELECT list_cosine_similarity([1, 2, 3], [1, 2, 3]);
```

```text
1.0
```

## list_distance

```text
list_distance(list1 DOUBLE[], list2 DOUBLE[]) → DOUBLE
list_distance(list1 FLOAT[], list2 FLOAT[]) → FLOAT
```

Calculates the Euclidean distance between two points with coordinates given in two inputs lists of equal length.

```sql
SELECT list_distance([1, 2, 3], [1, 2, 5]);
```

```text
2.0
```

## list_distinct

```text
list_distinct(list T[]) → T[]
```

Removes all duplicates and `NULL` values from a list. Does not preserve the original order.

Also: `array_distinct`.

```sql
SELECT list_distinct([1, 1, NULL, -3, 1, 5]);
```

```text
[1, -3, 5]
```

## list_extract

```text
list_extract(string VARCHAR, index BIGINT) → VARCHAR
list_extract(list T[], index BIGINT) → T
```

Extract the `index`th (1-based) value from the list.

Also: `list_element`.

```sql
SELECT list_extract([4, 5, 6], 3);
```

```text
6
```

## list_filter

```text
list_filter(list ANY[], lambda LAMBDA) → ANY[]
```

Constructs a list from those elements of the input `list` for which the `lambda` function returns `true`. PintailDB must be able to cast the `lambda` function's return type to `BOOL`. The return type of `list_filter` is the same as the input list's.

Also: `array_filter`, `filter`.

```sql
SELECT list_filter([3, 4, 5], lambda x : x > 4);
```

```text
[5]
```

## list_grade_up

```text
list_grade_up(list ANY[]) → BIGINT[]
list_grade_up(list ANY[], sort_order VARCHAR) → BIGINT[]
list_grade_up(list ANY[], sort_order VARCHAR, null_order VARCHAR) → BIGINT[]
```

Works like list_sort, but the results are the indexes that correspond to the position in the original list instead of the actual values.

Also: `array_grade_up`, `grade_up`.

```sql
SELECT list_grade_up([3, 6, 1, 2]);
```

```text
[3, 4, 1, 2]
```

## list_has_all

```text
list_has_all(list1 T[], list2 T[]) → BOOLEAN
```

Returns true if all elements of list2 are in list1. NULLs are ignored.

Also: `array_has_all`.

```sql
SELECT list_has_all([1, 2, 3], [2, 3]);
```

```text
true
```

## list_has_any

```text
list_has_any(list1 T[], list2 T[]) → BOOLEAN
```

Returns true if the lists have any element in common. NULLs are ignored.

Also: `array_has_any`.

```sql
SELECT list_has_any([1, 2, 3], [2, 3, 4]);
```

```text
true
```

## list_inner_product

```text
list_inner_product(list1 FLOAT[], list2 FLOAT[]) → FLOAT
list_inner_product(list1 DOUBLE[], list2 DOUBLE[]) → DOUBLE
```

Computes the inner product between two same-sized lists.

Also: `list_dot_product`.

```sql
SELECT list_inner_product([1, 2, 3], [1, 2, 3]);
```

```text
14.0
```

## list_intersect

```text
list_intersect(list1 T[], list2 T[]) → T[]
```

Returns a list containing the distinct elements that are present in both `list1` and `list2`.

Also: `array_intersect`.

```sql
SELECT list_intersect([1, 2, 3], [2, 3, 4]);
```

```text
[2, 3]
```

## list_negative_inner_product

```text
list_negative_inner_product(list1 FLOAT[], list2 FLOAT[]) → FLOAT
list_negative_inner_product(list1 DOUBLE[], list2 DOUBLE[]) → DOUBLE
```

Computes the negative inner product between two same-sized lists.

Also: `list_negative_dot_product`.

```sql
SELECT list_negative_inner_product([1, 2, 3], [1, 2, 3]);
```

```text
-14.0
```

## list_position

```text
list_position(list T[], element T) → INTEGER
```

Returns the index of the `element` if the `list` contains the `element`. If the `element` is not found, it returns `NULL`.

Also: `list_indexof`, `array_position`, `array_indexof`.

```sql
SELECT list_position([1, 2, NULL], 2);
```

```text
2
```

## list_reduce

```text
list_reduce(list ANY[], lambda LAMBDA) → ANY
list_reduce(list ANY[], lambda LAMBDA, initial_value ANY) → ANY
```

Reduces all elements of the input `list` into a single scalar value by executing the `lambda` function on a running result and the next list element. The `lambda` function has an optional `initial_value` argument.

Also: `array_reduce`, `reduce`.

```sql
SELECT list_reduce([1, 2, 3], lambda x, y : x + y);
```

```text
6
```

## list_resize

```text
list_resize(list ANY[], size ANY) → ANY[]
list_resize(list ANY[], size ANY, value ANY) → ANY[]
```

Resizes the `list` to contain `size` elements. Initializes new elements with `value` or `NULL` if `value` is not set.

Also: `array_resize`.

```sql
SELECT list_resize([1, 2, 3], 5, 0);
```

```text
[1, 2, 3, 0, 0]
```

## list_reverse_sort

```text
list_reverse_sort(list ANY[]) → ANY[]
list_reverse_sort(list ANY[], null_order VARCHAR) → ANY[]
```

Sorts the elements of the list in reverse order.

Also: `array_reverse_sort`.

```sql
SELECT list_reverse_sort([3, 6, 1, 2]);
```

```text
[6, 3, 2, 1]
```

## list_select

```text
list_select(value_list T[], index_list BIGINT[]) → T[]
```

Returns a list based on the elements selected by the `index_list`.

Also: `array_select`.

```sql
SELECT list_select([10, 20, 30, 40], [1, 4]);
```

```text
[10, 40]
```

## list_slice

```text
list_slice(list ANY, begin ANY, end ANY) → ANY
list_slice(list ANY, begin ANY, end ANY, step BIGINT) → ANY
```

- `list_slice(list ANY, begin ANY, end ANY) → ANY`: Extracts a sublist or substring using slice conventions. Negative values are accepted.
- `list_slice(list ANY, begin ANY, end ANY, step BIGINT) → ANY`: list_slice with added step feature.

Also: `array_slice`.

```sql
SELECT list_slice([4, 5, 6], 2, 3);
```

```text
[5, 6]
```

```sql
SELECT list_slice([4, 5, 6], 1, 3, 2);
```

```text
[4, 6]
```

## list_sort

```text
list_sort(list ANY[]) → ANY[]
list_sort(list ANY[], sort_order VARCHAR) → ANY[]
list_sort(list ANY[], sort_order VARCHAR, null_order VARCHAR) → ANY[]
```

Sorts the elements of the list.

Also: `array_sort`.

```sql
SELECT list_sort([3, 6, 1, 2]);
```

```text
[1, 2, 3, 6]
```

## list_transform

```text
list_transform(list ANY[], lambda LAMBDA) → ANY[]
```

Returns a list that is the result of applying the `lambda` function to each element of the input `list`. The return type is defined by the return type of the `lambda` function.

Also: `array_transform`, `list_apply`, `array_apply`, `apply`.

```sql
SELECT list_transform([1, 2, 3], lambda x : x + 1);
```

```text
[2, 3, 4]
```

## list_unique

```text
list_unique(list ANY[]) → UBIGINT
```

Counts the unique elements of a `list`.

Also: `array_unique`.

```sql
SELECT list_unique([1, 1, NULL, -3, 1, 5]);
```

```text
3
```

## list_value

```text
list_value() → "NULL"[]
list_value(value T) → T[]
```

Creates a LIST containing the argument values.

Also: `list_pack`.

```sql
SELECT list_value(4, 5, 6);
```

```text
[4, 5, 6]
```

## list_where

```text
list_where(value_list T[], mask_list BOOLEAN[]) → T[]
```

Returns a list with the `BOOLEAN`s in `mask_list` applied as a mask to the `value_list`.

Also: `array_where`.

```sql
SELECT list_where([10, 20, 30, 40], [true, false, false, true]);
```

```text
[10, 40]
```

## list_zip

```text
list_zip() → STRUCT[]
```

Zips n `LIST`s to a new `LIST` whose length will be that of the longest list. Its elements are structs of n elements from each list `list_1`, …, `list_n`, missing elements are replaced with `NULL`. If `truncate` is set, all lists are truncated to the smallest list length.

Also: `array_zip`.

```sql
SELECT list_zip([1, 2], [3, 4], [5, 6]);
```

```text
[(1, 3, 5), (2, 4, 6)]
```

```sql
SELECT list_zip([1, 2], [3, 4], [5, 6, 7]);
```

```text
[(1, 3, 5), (2, 4, 6), (NULL, NULL, 7)]
```

```sql
SELECT list_zip([1, 2], [3, 4], [5, 6, 7], true);
```

```text
[(1, 3, 5), (2, 4, 6)]
```

## range

```text
range(stop BIGINT) → BIGINT[]
range(start TIMESTAMP WITH TIME ZONE, stop TIMESTAMP WITH TIME ZONE, step INTERVAL) → TIMESTAMP WITH TIME ZONE[]
range(start BIGINT, stop BIGINT) → BIGINT[]
range(start BIGINT, stop BIGINT, step BIGINT) → BIGINT[]
range(start TIMESTAMP, stop TIMESTAMP, step INTERVAL) → TIMESTAMP[]
```

Creates a list of values between `start` and `stop` - the stop parameter is exclusive.

```sql
SELECT range(2, 5, 3);
```

```text,no-check
[2]
```

## unpivot_list

```text
unpivot_list() → LIST
```

Identical to list_value, but generated as part of unpivot for better error messages.

```sql
SELECT unpivot_list(4, 5, 6);
```

```text
[4, 5, 6]
```

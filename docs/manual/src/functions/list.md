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
| [`array_pop_back`](#array_pop_back) | Returns the list `arr` without its last element. |
| [`array_pop_front`](#array_pop_front) | Returns the list `arr` without its first element. |
| [`array_push_front`](#array_push_front) | Prepends the element `e` to the start of the list `arr`. |
| [`array_to_string`](#array_to_string) | Casts the elements of `arr` to VARCHAR and concatenates them, separated by `sep`. |
| [`array_to_string_comma_default`](#array_to_string_comma_default) | Casts the elements of `arr` to VARCHAR and concatenates them, separated by `sep` (default `','`). |
| [`array_value`](#array_value) | Creates an `ARRAY` containing the argument values. |
| [`flatten`](#flatten) | Flattens a nested list by one level. |
| [`generate_series`](#generate_series) | Creates a list of values between `start` and `stop` - the stop parameter is inclusive. |
| [`generate_subscripts`](#generate_subscripts) | Returns one row for each subscript (1, 2, ...) of dimension `dim` (default 1) of the list `arr`. |
| [`list_aggregate`](#list_aggregate) | Executes the aggregate function `function_name` on the elements of `list`. |
| [`list_any_value`](#list_any_value) | Returns the first non-NULL element of `l`. |
| [`list_append`](#list_append) | Appends the element `e` to the end of the list `l`. |
| [`list_approx_count_distinct`](#list_approx_count_distinct) | Returns the approximate number of distinct non-NULL elements of `l`, using HyperLogLog. |
| [`list_avg`](#list_avg) | Returns the average of the non-NULL elements of `l`. |
| [`list_bit_and`](#list_bit_and) | Returns the bitwise AND of the elements of `l`. |
| [`list_bit_or`](#list_bit_or) | Returns the bitwise OR of the elements of `l`. |
| [`list_bit_xor`](#list_bit_xor) | Returns the bitwise XOR of the elements of `l`. |
| [`list_bool_and`](#list_bool_and) | Returns TRUE if every non-NULL element of `l` is TRUE, otherwise FALSE. |
| [`list_bool_or`](#list_bool_or) | Returns TRUE if any element of `l` is TRUE, otherwise FALSE. |
| [`list_contains`](#list_contains) | Returns true if the list contains the element. |
| [`list_cosine_distance`](#list_cosine_distance) | Computes the cosine distance between two same-sized lists. |
| [`list_cosine_similarity`](#list_cosine_similarity) | Computes the cosine similarity between two same-sized lists. |
| [`list_count`](#list_count) | Returns the number of non-NULL elements of `l`. |
| [`list_distance`](#list_distance) | Calculates the Euclidean distance between two points with coordinates given in two inputs lists of equal length. |
| [`list_distinct`](#list_distinct) | Removes all duplicates and `NULL` values from a list. |
| [`list_entropy`](#list_entropy) | Returns the log-2 entropy of the elements of `l`. |
| [`list_extract`](#list_extract) | Extract the `index`th (1-based) value from the list. |
| [`list_filter`](#list_filter) | Constructs a list from those elements of the input `list` for which the `lambda` function returns `true`. |
| [`list_first`](#list_first) | Returns the first element of `l`, NULL or not. |
| [`list_grade_up`](#list_grade_up) | Works like list_sort, but the results are the indexes that correspond to the position in the original list instead of the actual values. |
| [`list_has_all`](#list_has_all) | Returns true if all elements of list2 are in list1. |
| [`list_has_any`](#list_has_any) | Returns true if the lists have any element in common. |
| [`list_histogram`](#list_histogram) | Returns a map from each distinct non-NULL element of `l` to the number of times it occurs. |
| [`list_inner_product`](#list_inner_product) | Computes the inner product between two same-sized lists. |
| [`list_intersect`](#list_intersect) | Returns a list containing the distinct elements that are present in both `list1` and `list2`. |
| [`list_kurtosis`](#list_kurtosis) | Returns the excess kurtosis (Fisher's definition) of the elements of `l`, with a bias correction according to the sample size. |
| [`list_kurtosis_pop`](#list_kurtosis_pop) | Returns the excess kurtosis (Fisher's definition) of the elements of `l`, without bias correction. |
| [`list_last`](#list_last) | Returns the last element of `l`, NULL or not. |
| [`list_mad`](#list_mad) | Returns the median absolute deviation of the elements of `l`. |
| [`list_max`](#list_max) | Returns the largest element of `l`. |
| [`list_median`](#list_median) | Returns the median of the elements of `l`. |
| [`list_min`](#list_min) | Returns the smallest element of `l`. |
| [`list_mode`](#list_mode) | Returns the most frequent element of `l`. |
| [`list_negative_inner_product`](#list_negative_inner_product) | Computes the negative inner product between two same-sized lists. |
| [`list_position`](#list_position) | Returns the index of the `element` if the `list` contains the `element`. |
| [`list_prepend`](#list_prepend) | Prepends the element `e` to the start of the list `l`. |
| [`list_product`](#list_product) | Returns the product of the elements of `l`. |
| [`list_reduce`](#list_reduce) | Reduces all elements of the input `list` into a single scalar value by executing the `lambda` function on a running result and the next list element. |
| [`list_resize`](#list_resize) | Resizes the `list` to contain `size` elements. |
| [`list_reverse`](#list_reverse) | Reverses the order of the elements of the list `l`. |
| [`list_reverse_sort`](#list_reverse_sort) | Sorts the elements of the list in reverse order. |
| [`list_select`](#list_select) | Returns a list based on the elements selected by the `index_list`. |
| [`list_sem`](#list_sem) | Returns the standard error of the mean of the elements of `l`. |
| [`list_skewness`](#list_skewness) | Returns the skewness of the elements of `l`. |
| [`list_slice`](#list_slice) | Extracts a sublist or substring using slice conventions. |
| [`list_sort`](#list_sort) | Sorts the elements of the list. |
| [`list_stddev_pop`](#list_stddev_pop) | Returns the population standard deviation of the elements of `l`. |
| [`list_stddev_samp`](#list_stddev_samp) | Returns the sample standard deviation of the elements of `l`. |
| [`list_string_agg`](#list_string_agg) | Concatenates the elements of `l` as strings, separated by commas. |
| [`list_sum`](#list_sum) | Returns the sum of the elements of `l`. |
| [`list_transform`](#list_transform) | Returns a list that is the result of applying the `lambda` function to each element of the input `list`. |
| [`list_unique`](#list_unique) | Counts the unique elements of a `list`. |
| [`list_value`](#list_value) | Creates a LIST containing the argument values. |
| [`list_var_pop`](#list_var_pop) | Returns the population variance of the elements of `l`. |
| [`list_var_samp`](#list_var_samp) | Returns the sample variance of the elements of `l`. |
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

## array_pop_back

```text
array_pop_back(arr)
```

Returns the list `arr` without its last element.

```sql
SELECT array_pop_back([1, 2, 3]);
```

```text,no-check
[1, 2]
```

## array_pop_front

```text
array_pop_front(arr)
```

Returns the list `arr` without its first element.

```sql
SELECT array_pop_front([1, 2, 3]);
```

```text,no-check
[2, 3]
```

## array_push_front

```text
array_push_front(arr, e)
```

Prepends the element `e` to the start of the list `arr`. Same as `list_prepend`, with the arguments in the other order.

```sql
SELECT array_push_front([2, 3], 1);
```

```text,no-check
[1, 2, 3]
```

## array_to_string

```text
array_to_string(arr, sep)
```

Casts the elements of `arr` to VARCHAR and concatenates them, separated by `sep`. `NULL` elements are skipped, and an empty list gives an empty string.

```sql
SELECT array_to_string([1, 2, 3], '-');
```

```text,no-check
1-2-3
```

```sql
SELECT array_to_string(['a', NULL, 'c'], ', ');
```

```text,no-check
a, c
```

## array_to_string_comma_default

```text
array_to_string_comma_default(arr, sep)
```

Casts the elements of `arr` to VARCHAR and concatenates them, separated by `sep` (default `','`). `NULL` elements are skipped, and an empty list gives an empty string.

```sql
SELECT array_to_string_comma_default([1, 2, 3]);
```

```text,no-check
1,2,3
```

```sql
SELECT array_to_string_comma_default(['a', 'b'], ' | ');
```

```text,no-check
a | b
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

## generate_subscripts

```text
generate_subscripts(arr, dim)
```

Returns one row for each subscript (1, 2, ...) of dimension `dim` (default 1) of the list `arr`. Only dimension 1 is supported.

```sql
SELECT generate_subscripts([4, 5, 6], 1);
```

```text,no-check
1
2
3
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

## list_any_value

```text
list_any_value(l)
```

Returns the first non-NULL element of `l`.

```sql
SELECT list_any_value([NULL, 7, 8]);
```

```text,no-check
7
```

## list_append

```text
list_append(l, e)
```

Appends the element `e` to the end of the list `l`. A NULL `l` is treated as an empty list.

Also: `array_append`, `array_push_back`.

```sql
SELECT list_append([1, 2], 3);
```

```text,no-check
[1, 2, 3]
```

## list_approx_count_distinct

```text
list_approx_count_distinct(l)
```

Returns the approximate number of distinct non-NULL elements of `l`, using HyperLogLog.

```sql
SELECT list_approx_count_distinct([1, 2, 2, 3, NULL]);
```

```text,no-check
3
```

## list_avg

```text
list_avg(l)
```

Returns the average of the non-NULL elements of `l`.

```sql
SELECT list_avg([1, 2, 3, 4]);
```

```text,no-check
2.5
```

## list_bit_and

```text
list_bit_and(l)
```

Returns the bitwise AND of the elements of `l`.

```sql
SELECT list_bit_and([7, 3, 11]);
```

```text,no-check
3
```

## list_bit_or

```text
list_bit_or(l)
```

Returns the bitwise OR of the elements of `l`.

```sql
SELECT list_bit_or([1, 2, 4]);
```

```text,no-check
7
```

## list_bit_xor

```text
list_bit_xor(l)
```

Returns the bitwise XOR of the elements of `l`.

```sql
SELECT list_bit_xor([1, 3, 4]);
```

```text,no-check
6
```

## list_bool_and

```text
list_bool_and(l)
```

Returns TRUE if every non-NULL element of `l` is TRUE, otherwise FALSE.

```sql
SELECT list_bool_and([true, true, false]);
```

```text,no-check
false
```

## list_bool_or

```text
list_bool_or(l)
```

Returns TRUE if any element of `l` is TRUE, otherwise FALSE.

```sql
SELECT list_bool_or([false, NULL, true]);
```

```text,no-check
true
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

## list_count

```text
list_count(l)
```

Returns the number of non-NULL elements of `l`.

```sql
SELECT list_count([1, NULL, 3]);
```

```text,no-check
2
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

## list_entropy

```text
list_entropy(l)
```

Returns the log-2 entropy of the elements of `l`.

```sql
SELECT list_entropy([1, 1, 2, 2]);
```

```text,no-check
1.0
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

## list_first

```text
list_first(l)
```

Returns the first element of `l`, NULL or not.

```sql
SELECT list_first([1, 2, 3]);
```

```text,no-check
1
```

```sql
SELECT list_first([NULL, 2, 3]);
```

```text,no-check
NULL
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

## list_histogram

```text
list_histogram(l)
```

Returns a map from each distinct non-NULL element of `l` to the number of times it occurs.

```sql
SELECT list_histogram([1, 1, 2, 5]);
```

```text,no-check
{1=2, 2=1, 5=1}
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

## list_kurtosis

```text
list_kurtosis(l)
```

Returns the excess kurtosis (Fisher's definition) of the elements of `l`, with a bias correction according to the sample size.

```sql
SELECT list_kurtosis([1, 2, 3, 4, 10]);
```

```text,no-check
3.152000000000001
```

## list_kurtosis_pop

```text
list_kurtosis_pop(l)
```

Returns the excess kurtosis (Fisher's definition) of the elements of `l`, without bias correction.

```sql
SELECT list_kurtosis_pop([1, 2, 3, 4, 10]);
```

```text,no-check
-0.21199999999999974
```

## list_last

```text
list_last(l)
```

Returns the last element of `l`, NULL or not.

```sql
SELECT list_last([1, 2, 3]);
```

```text,no-check
3
```

```sql
SELECT list_last([1, 2, NULL]);
```

```text,no-check
NULL
```

## list_mad

```text
list_mad(l)
```

Returns the median absolute deviation of the elements of `l`. NULL elements are ignored.

```sql
SELECT list_mad([1, 2, 3, 4, 10]);
```

```text,no-check
1.0
```

## list_max

```text
list_max(l)
```

Returns the largest element of `l`. NULL elements are ignored.

```sql
SELECT list_max([3, 7, NULL, 1]);
```

```text,no-check
7
```

## list_median

```text
list_median(l)
```

Returns the median of the elements of `l`. NULL elements are ignored; for an even count of numeric or date/time values, the two middle values are averaged.

```sql
SELECT list_median([1, 2, 3, 10]);
```

```text,no-check
2.5
```

## list_min

```text
list_min(l)
```

Returns the smallest element of `l`. NULL elements are ignored.

```sql
SELECT list_min([3, 7, NULL, 1]);
```

```text,no-check
1
```

## list_mode

```text
list_mode(l)
```

Returns the most frequent element of `l`. NULL elements are ignored.

```sql
SELECT list_mode([1, 2, 2, 3]);
```

```text,no-check
2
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

## list_prepend

```text
list_prepend(e, l)
```

Prepends the element `e` to the start of the list `l`. A NULL `l` is treated as an empty list.

Also: `array_prepend`.

```sql
SELECT list_prepend(1, [2, 3]);
```

```text,no-check
[1, 2, 3]
```

## list_product

```text
list_product(l)
```

Returns the product of the elements of `l`.

```sql
SELECT list_product([2, 3, 4]);
```

```text,no-check
24.0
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

## list_reverse

```text
list_reverse(l)
```

Reverses the order of the elements of the list `l`.

Also: `array_reverse`.

```sql
SELECT list_reverse([1, 2, NULL, 4]);
```

```text,no-check
[4, NULL, 2, 1]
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

## list_sem

```text
list_sem(l)
```

Returns the standard error of the mean of the elements of `l`.

```sql
SELECT list_sem([1, 2, 3, 4]);
```

```text,no-check
0.5590169943749475
```

## list_skewness

```text
list_skewness(l)
```

Returns the skewness of the elements of `l`.

```sql
SELECT list_skewness([1, 2, 3, 10]);
```

```text,no-check
1.763632614803888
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

## list_stddev_pop

```text
list_stddev_pop(l)
```

Returns the population standard deviation of the elements of `l`.

```sql
SELECT list_stddev_pop([2, 4, 4, 4, 5, 5, 7, 9]);
```

```text,no-check
2.0
```

## list_stddev_samp

```text
list_stddev_samp(l)
```

Returns the sample standard deviation of the elements of `l`.

```sql
SELECT list_stddev_samp([1, 2, 3, 4]);
```

```text,no-check
1.2909944487358056
```

## list_string_agg

```text
list_string_agg(l)
```

Concatenates the elements of `l` as strings, separated by commas. NULL elements are skipped.

```sql
SELECT list_string_agg(['a', 'b', 'c']);
```

```text,no-check
a,b,c
```

```sql
SELECT list_string_agg(['a', NULL, 'c']);
```

```text,no-check
a,c
```

## list_sum

```text
list_sum(l)
```

Returns the sum of the elements of `l`. NULL elements are ignored; an empty list gives NULL.

```sql
SELECT list_sum([1, 2, 3]);
```

```text,no-check
6
```

```sql
SELECT list_sum([1, NULL, 3]);
```

```text,no-check
4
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

## list_var_pop

```text
list_var_pop(l)
```

Returns the population variance of the elements of `l`.

```sql
SELECT list_var_pop([2, 4, 4, 4, 5, 5, 7, 9]);
```

```text,no-check
4.0
```

## list_var_samp

```text
list_var_samp(l)
```

Returns the sample variance of the elements of `l`.

```sql
SELECT list_var_samp([1, 2, 3, 4]);
```

```text,no-check
1.6666666666666667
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

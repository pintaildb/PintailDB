# Aggregate functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Aggregate functions: they combine the values of many rows into one, with GROUP BY or as window functions. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`any_value`](#any_value) | Returns the first non-NULL value from arg. |
| [`approx_count_distinct`](#approx_count_distinct) | Computes the approximate count of distinct elements using HyperLogLog. |
| [`approx_quantile`](#approx_quantile) | Computes the approximate quantile using T-Digest. |
| [`approx_top_k`](#approx_top_k) | Finds the k approximately most occurring values in the data set |
| [`arg_max`](#arg_max) | Finds the row with the maximum val. |
| [`arg_max_null`](#arg_max_null) | Finds the row with the maximum val. |
| [`arg_max_nulls_last`](#arg_max_nulls_last) | Finds the rows with N maximum vals, including nulls. |
| [`arg_min`](#arg_min) | Finds the row with the minimum val. |
| [`arg_min_null`](#arg_min_null) | Finds the row with the minimum val. |
| [`arg_min_nulls_last`](#arg_min_nulls_last) | Finds the rows with N minimum vals, including nulls. |
| [`avg`](#avg) | Calculates the average value for all tuples in x. |
| [`bit_and`](#bit_and) | Returns the bitwise AND of all bits in a given expression. |
| [`bit_or`](#bit_or) | Returns the bitwise OR of all bits in a given expression. |
| [`bit_xor`](#bit_xor) | Returns the bitwise XOR of all bits in a given expression. |
| [`bitstring_agg`](#bitstring_agg) | Returns a bitstring with bits set for each distinct value. |
| [`bool_and`](#bool_and) | Returns TRUE if every input value is TRUE, otherwise FALSE. |
| [`bool_or`](#bool_or) | Returns TRUE if any input value is TRUE, otherwise FALSE. |
| [`combine_aggr`](#combine_aggr) | Combines exported aggregate states |
| [`corr`](#corr) | Returns the correlation coefficient for non-NULL pairs in a group. |
| [`count`](#count) | Returns the number of non-NULL values in arg. |
| [`count_if`](#count_if) | Counts the total number of TRUE values for a boolean column |
| [`count_star`](#count_star) |  |
| [`covar_pop`](#covar_pop) | Returns the population covariance of input values. |
| [`covar_samp`](#covar_samp) | Returns the sample covariance for non-NULL pairs in a group. |
| [`decimal_average`](#decimal_average) | Computes the average of a DECIMAL column using exact integer arithmetic with banker's rounding. |
| [`entropy`](#entropy) | Returns the log-2 entropy of count input-values. |
| [`favg`](#favg) | Calculates the average using a more accurate floating point summation (Kahan Sum) |
| [`first`](#first) | Returns the first value (NULL or non-NULL) from arg. |
| [`geomean`](#geomean) | Calculates the geometric mean of the values in `x`: the n-th root of their product. |
| [`histogram`](#histogram) | Returns a LIST of STRUCTs with the fields bucket and count. |
| [`histogram_exact`](#histogram_exact) | Returns a LIST of STRUCTs with the fields bucket and count matching the buckets exactly. |
| [`kahan_sum`](#kahan_sum) | Calculates the sum using a more accurate floating point summation (Kahan Sum). |
| [`kurtosis`](#kurtosis) | Returns the excess kurtosis (Fisher’s definition) of all input values, with a bias correction according to the sample size |
| [`kurtosis_pop`](#kurtosis_pop) | Returns the excess kurtosis (Fisher’s definition) of all input values, without bias correction |
| [`last`](#last) | Returns the last value of a column. |
| [`list`](#list) | Returns a LIST containing all the values of a column. |
| [`mad`](#mad) | Returns the median absolute deviation for the values within x. |
| [`max`](#max) | Returns the maximum value present in arg. |
| [`median`](#median) | Returns the middle value of the set. |
| [`min`](#min) | Returns the minimum value present in arg. |
| [`mode`](#mode) | Returns the most frequent value for the values within x. |
| [`product`](#product) | Calculates the product of all tuples in arg. |
| [`quantile_cont`](#quantile_cont) | Returns the interpolated quantile number between 0 and 1 . |
| [`quantile_disc`](#quantile_disc) | Returns the exact quantile number between 0 and 1 . |
| [`regr_avgx`](#regr_avgx) | Returns the average of the independent variable for non-NULL pairs in a group, where x is the independent variable and y is the dependent variable. |
| [`regr_avgy`](#regr_avgy) | Returns the average of the dependent variable for non-NULL pairs in a group, where x is the independent variable and y is the dependent variable. |
| [`regr_count`](#regr_count) | Returns the number of non-NULL number pairs in a group. |
| [`regr_intercept`](#regr_intercept) | Returns the intercept of the univariate linear regression line for non-NULL pairs in a group. |
| [`regr_r2`](#regr_r2) | Returns the coefficient of determination for non-NULL pairs in a group. |
| [`regr_slope`](#regr_slope) | Returns the slope of the linear regression line for non-NULL pairs in a group. |
| [`regr_sxx`](#regr_sxx) |  |
| [`regr_sxy`](#regr_sxy) | Returns the population covariance of input values |
| [`regr_syy`](#regr_syy) |  |
| [`reservoir_quantile`](#reservoir_quantile) | Gives the approximate quantile using reservoir sampling, the sample size is optional and uses 8192 as a default size. |
| [`sem`](#sem) | Returns the standard error of the mean |
| [`skewness`](#skewness) | Returns the skewness of all input values. |
| [`stddev_pop`](#stddev_pop) | Returns the population standard deviation. |
| [`stddev_samp`](#stddev_samp) | Returns the sample standard deviation |
| [`string_agg`](#string_agg) | Concatenates the column string values with an optional separator. |
| [`sum`](#sum) | Calculates the sum value for all tuples in arg. |
| [`sum_no_overflow`](#sum_no_overflow) | Internal only. |
| [`var_pop`](#var_pop) | Returns the population variance. |
| [`var_samp`](#var_samp) | Returns the sample variance of all input values. |
| [`variant_group_object`](#variant_group_object) | Returns a VARIANT object containing all key, value pairs in the aggregation. |
| [`weighted_avg`](#weighted_avg) | Calculates the average of `value` weighted by `weight`: `sum(value * weight)` divided by the sum of the weights of the rows where `value` is not NULL. |

## any_value

```text
any_value(arg ANY) → ANY
```

Returns the first non-NULL value from arg. This function is affected by ordering.

## approx_count_distinct

```text
approx_count_distinct(any ANY) → BIGINT
```

Computes the approximate count of distinct elements using HyperLogLog.

```sql,no-run
SELECT approx_count_distinct(A);
```

## approx_quantile

```text
approx_quantile(x ANY, pos ANY) → ANY
```

Computes the approximate quantile using T-Digest.

```sql,no-run
SELECT approx_quantile(x, 0.5);
```

## approx_top_k

```text
approx_top_k(val ANY, k ANY) → ANY
```

Finds the k approximately most occurring values in the data set

```sql,no-run
SELECT approx_top_k(x, 5);
```

## arg_max

```text
arg_max(arg ANY, val ANY) → ANY
arg_max(arg ANY, val ANY, N ANY) → ANY
```

Finds the row with the maximum val. Calculates the non-NULL arg expression at that row.

Also: `argmax`, `max_by`.

```sql,no-run
SELECT arg_max(A, B);
```

## arg_max_null

```text
arg_max_null(arg ANY, val ANY) → ANY
```

Finds the row with the maximum val. Calculates the arg expression at that row.

```sql,no-run
SELECT arg_max_null(A, B);
```

## arg_max_nulls_last

```text
arg_max_nulls_last(arg ANY, val ANY) → ANY
arg_max_nulls_last(arg ANY, val ANY, N ANY) → ANY
```

Finds the rows with N maximum vals, including nulls. Calculates the arg expression at that row.

```sql,no-run
SELECT arg_min_null_val(A, B, N);
```

## arg_min

```text
arg_min(arg ANY, val ANY) → ANY
arg_min(arg ANY, val ANY, N ANY) → ANY
```

Finds the row with the minimum val. Calculates the non-NULL arg expression at that row.

Also: `argmin`, `min_by`.

```sql,no-run
SELECT arg_min(A, B);
```

## arg_min_null

```text
arg_min_null(arg ANY, val ANY) → ANY
```

Finds the row with the minimum val. Calculates the arg expression at that row.

```sql,no-run
SELECT arg_min_null(A, B);
```

## arg_min_nulls_last

```text
arg_min_nulls_last(arg ANY, val ANY) → ANY
arg_min_nulls_last(arg ANY, val ANY, N ANY) → ANY
```

Finds the rows with N minimum vals, including nulls. Calculates the arg expression at that row.

```sql,no-run
SELECT arg_min_null_val(A, B, N);
```

## avg

```text
avg(x DECIMAL) → DOUBLE
avg(x SMALLINT) → DOUBLE
avg(x INTEGER) → DOUBLE
avg(x BIGINT) → DOUBLE
avg(x HUGEINT) → DOUBLE
avg(x DOUBLE) → DOUBLE
avg(x INTERVAL) → INTERVAL
avg(x TIMESTAMP) → TIMESTAMP
avg(x TIMESTAMP WITH TIME ZONE) → TIMESTAMP WITH TIME ZONE
avg(x TIMESTAMP_NS) → TIMESTAMP_NS
avg(x TIMESTAMPTZ_NS) → TIMESTAMPTZ_NS
avg(x TIME) → TIME
avg(x TIME WITH TIME ZONE) → TIME WITH TIME ZONE
```

Calculates the average value for all tuples in x.

Also: `mean`.

```sql,no-run
SELECT SUM(x) / COUNT(*);
```

## bit_and

```text
bit_and(arg ANY) → ANY
```

Returns the bitwise AND of all bits in a given expression.

```sql,no-run
SELECT bit_and(A);
```

## bit_or

```text
bit_or(arg ANY) → ANY
```

Returns the bitwise OR of all bits in a given expression.

```sql,no-run
SELECT bit_or(A);
```

## bit_xor

```text
bit_xor(arg ANY) → ANY
```

Returns the bitwise XOR of all bits in a given expression.

```sql,no-run
SELECT bit_xor(A);
```

## bitstring_agg

```text
bitstring_agg(arg ANY) → BIT
bitstring_agg(arg ANY, min ANY, max ANY) → BIT
```

Returns a bitstring with bits set for each distinct value.

```sql,no-run
SELECT bitstring_agg(A);
```

## bool_and

```text
bool_and(arg BOOLEAN) → BOOLEAN
```

Returns TRUE if every input value is TRUE, otherwise FALSE.

```sql,no-run
SELECT bool_and(A);
```

## bool_or

```text
bool_or(arg BOOLEAN) → BOOLEAN
```

Returns TRUE if any input value is TRUE, otherwise FALSE.

```sql,no-run
SELECT bool_or(A);
```

## combine_aggr

```text
combine_aggr(arg ANY) → ANY
combine_aggr(arg ANY, multiplicities BIGINT) → ANY
```

Combines exported aggregate states

```sql,no-run
SELECT combine_aggr(state_column);
```

## corr

```text
corr(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the correlation coefficient for non-NULL pairs in a group.

```sql,no-run
SELECT COVAR_POP(y, x) / (STDDEV_POP(x) * STDDEV_POP(y));
```

## count

```text
count(arg ANY) → BIGINT
count() → BIGINT
```

Returns the number of non-NULL values in arg.

```sql,no-run
SELECT count(A);
```

## count_if

```text
count_if(arg BOOLEAN) → HUGEINT
```

Counts the total number of TRUE values for a boolean column

Also: `countif`.

```sql,no-run
SELECT count_if(A);
```

## count_star

```text
count_star() → BIGINT
```


## covar_pop

```text
covar_pop(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the population covariance of input values.

```sql,no-run
SELECT (SUM(x*y) - SUM(x) * SUM(y) / COUNT(*)) / COUNT(*);
```

## covar_samp

```text
covar_samp(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the sample covariance for non-NULL pairs in a group.

```sql,no-run
SELECT (SUM(x*y) - SUM(x) * SUM(y) / COUNT(*)) / (COUNT(*) - 1);
```

## decimal_average

```text
decimal_average(arg DECIMAL) → DECIMAL
```

Computes the average of a DECIMAL column using exact integer arithmetic with banker's rounding. Returns a DECIMAL with the same width and scale as the input.

```sql,no-run
SELECT decimal_average(col::DECIMAL(18,2));
```

## entropy

```text
entropy(x ANY) → DOUBLE
```

Returns the log-2 entropy of count input-values.

## favg

```text
favg(x DOUBLE) → DOUBLE
```

Calculates the average using a more accurate floating point summation (Kahan Sum)

```sql,no-run
SELECT favg(A);
```

## first

```text
first(arg ANY) → ANY
```

Returns the first value (NULL or non-NULL) from arg. This function is affected by ordering.

Also: `arbitrary`.

```sql,no-run
SELECT first(A);
```

## geomean

```text
geomean(x DOUBLE) → DOUBLE
geomean(x)
```

Calculates the geometric mean of the values in `x`: the n-th root of their product.

Also: `geometric_mean`.

```sql
SELECT geomean(x) FROM (VALUES (1), (4)) t(x);
```

```text,no-check
2.0
```

```sql
SELECT geometric_mean(x) FROM (VALUES (2), (8)) t(x);
```

```text,no-check
4.0
```

## histogram

```text
histogram(arg ANY) → ANY
histogram(arg ANY, bins ANY) → ANY
```

Returns a LIST of STRUCTs with the fields bucket and count.

```sql,no-run
SELECT histogram(A);
```

## histogram_exact

```text
histogram_exact(arg ANY, bins ANY) → ANY
```

Returns a LIST of STRUCTs with the fields bucket and count matching the buckets exactly.

```sql,no-run
SELECT histogram_exact(A, [0, 1, 2]);
```

## kahan_sum

```text
kahan_sum(arg DOUBLE) → DOUBLE
```

Calculates the sum using a more accurate floating point summation (Kahan Sum).

Also: `fsum`, `sumkahan`.

```sql,no-run
SELECT kahan_sum(A);
```

## kurtosis

```text
kurtosis(x DOUBLE) → DOUBLE
```

Returns the excess kurtosis (Fisher’s definition) of all input values, with a bias correction according to the sample size

## kurtosis_pop

```text
kurtosis_pop(x DOUBLE) → DOUBLE
```

Returns the excess kurtosis (Fisher’s definition) of all input values, without bias correction

## last

```text
last(arg ANY) → ANY
```

Returns the last value of a column. This function is affected by ordering.

```sql,no-run
SELECT last(A);
```

## list

```text
list(arg ANY) → ANY
```

Returns a LIST containing all the values of a column.

Also: `array_agg`.

```sql,no-run
SELECT list(A);
```

## mad

```text
mad(x DOUBLE) → DOUBLE
mad(x DATE) → INTERVAL
mad(x TIMESTAMP) → INTERVAL
mad(x TIME) → INTERVAL
mad(x TIMESTAMP WITH TIME ZONE) → INTERVAL
mad(x TIME WITH TIME ZONE) → INTERVAL
```

Returns the median absolute deviation for the values within x. NULL values are ignored. Temporal types return a positive INTERVAL.	

```sql,no-run
SELECT mad(x);
```

## max

```text
max(arg ANY) → ANY
max(arg ANY, n BIGINT) → ANY
```

Returns the maximum value present in arg.

```sql,no-run
SELECT max(A);
```

## median

```text
median(x ANY) → ANY
```

Returns the middle value of the set. NULL values are ignored. For even value counts, interpolate-able types (numeric, date/time) return the average of the two middle values. Non-interpolate-able types (everything else) return the lower of the two middle values.

```sql,no-run
SELECT median(x);
```

## min

```text
min(arg ANY) → ANY
min(arg ANY, n BIGINT) → ANY
```

Returns the minimum value present in arg.

```sql,no-run
SELECT min(A);
```

## mode

```text
mode(x ANY) → ANY
```

Returns the most frequent value for the values within x. NULL values are ignored.

## product

```text
product(arg DOUBLE) → DOUBLE
```

Calculates the product of all tuples in arg.

```sql,no-run
SELECT product(A);
```

## quantile_cont

```text
quantile_cont(x ANY) → ANY
quantile_cont(x ANY, quantile ANY) → ANY
```

Returns the interpolated quantile number between 0 and 1 . If pos is a LIST of FLOATs, then the result is a LIST of the corresponding interpolated quantiles.	

```sql,no-run
SELECT quantile_cont(x, 0.5);
```

## quantile_disc

```text
quantile_disc(x ANY) → ANY
quantile_disc(x ANY, quantile ANY) → ANY
```

Returns the exact quantile number between 0 and 1 . If pos is a LIST of FLOATs, then the result is a LIST of the corresponding exact quantiles.

Also: `quantile`.

```sql,no-run
SELECT quantile_disc(x, 0.5);
```

## regr_avgx

```text
regr_avgx(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the average of the independent variable for non-NULL pairs in a group, where x is the independent variable and y is the dependent variable.

## regr_avgy

```text
regr_avgy(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the average of the dependent variable for non-NULL pairs in a group, where x is the independent variable and y is the dependent variable.

## regr_count

```text
regr_count(y DOUBLE, x DOUBLE) → UINTEGER
```

Returns the number of non-NULL number pairs in a group.

```sql,no-run
SELECT (SUM(x*y) - SUM(x) * SUM(y) / COUNT(*)) / COUNT(*);
```

## regr_intercept

```text
regr_intercept(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the intercept of the univariate linear regression line for non-NULL pairs in a group.

```sql,no-run
SELECT AVG(y)-REGR_SLOPE(y, x)*AVG(x);
```

## regr_r2

```text
regr_r2(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the coefficient of determination for non-NULL pairs in a group.

## regr_slope

```text
regr_slope(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the slope of the linear regression line for non-NULL pairs in a group.

```sql,no-run
SELECT COVAR_POP(x, y) / VAR_POP(x);
```

## regr_sxx

```text
regr_sxx(y DOUBLE, x DOUBLE) → DOUBLE
```


```sql,no-run
SELECT REGR_COUNT(y, x) * VAR_POP(x);
```

## regr_sxy

```text
regr_sxy(y DOUBLE, x DOUBLE) → DOUBLE
```

Returns the population covariance of input values

```sql,no-run
SELECT REGR_COUNT(y, x) * COVAR_POP(y, x);
```

## regr_syy

```text
regr_syy(y DOUBLE, x DOUBLE) → DOUBLE
```


```sql,no-run
SELECT REGR_COUNT(y, x) * VAR_POP(y);
```

## reservoir_quantile

```text
reservoir_quantile(x ANY, quantile ANY) → ANY
```

Gives the approximate quantile using reservoir sampling, the sample size is optional and uses 8192 as a default size.

```sql,no-run
SELECT reservoir_quantile(A, 0.5, 1024);
```

## sem

```text
sem(x DOUBLE) → DOUBLE
```

Returns the standard error of the mean

## skewness

```text
skewness(x DOUBLE) → DOUBLE
```

Returns the skewness of all input values.

```sql,no-run
SELECT skewness(A);
```

## stddev_pop

```text
stddev_pop(x DOUBLE) → DOUBLE
```

Returns the population standard deviation.

```sql,no-run
SELECT sqrt(var_pop(x));
```

## stddev_samp

```text
stddev_samp(x DOUBLE) → DOUBLE
```

Returns the sample standard deviation

Also: `stddev`.

```sql,no-run
SELECT sqrt(var_samp(x));
```

## string_agg

```text
string_agg(str ANY) → VARCHAR
string_agg(str ANY, arg VARCHAR) → VARCHAR
```

Concatenates the column string values with an optional separator.

Also: `group_concat`, `listagg`.

```sql,no-run
SELECT string_agg(A, '-');
```

## sum

```text
sum(arg DECIMAL) → DECIMAL
sum(arg BOOLEAN) → HUGEINT
sum(arg SMALLINT) → HUGEINT
sum(arg INTEGER) → HUGEINT
sum(arg BIGINT) → HUGEINT
sum(arg HUGEINT) → HUGEINT
sum(arg DOUBLE) → DOUBLE
sum(arg BIGNUM) → BIGNUM
```

Calculates the sum value for all tuples in arg.

```sql,no-run
SELECT sum(A);
```

## sum_no_overflow

```text
sum_no_overflow(arg INTEGER) → HUGEINT
sum_no_overflow(arg BIGINT) → HUGEINT
sum_no_overflow(arg DECIMAL) → DECIMAL
```

Internal only. Calculates the sum value for all tuples in arg without overflow checks.

```sql,no-run
SELECT sum_no_overflow(A);
```

## var_pop

```text
var_pop(x DOUBLE) → DOUBLE
```

Returns the population variance.

## var_samp

```text
var_samp(x DOUBLE) → DOUBLE
```

Returns the sample variance of all input values.

Also: `variance`.

```sql,no-run
SELECT (SUM(x^2) - SUM(x)^2 / COUNT(x)) / (COUNT(x) - 1);
```

## variant_group_object

```text
variant_group_object(key VARCHAR, value VARIANT) → VARIANT
```

Returns a VARIANT object containing all key, value pairs in the aggregation.

```sql,no-run
SELECT variant_group_object(key, value);
```

## weighted_avg

```text
weighted_avg(value, weight)
```

Calculates the average of `value` weighted by `weight`: `sum(value * weight)` divided by the sum of the weights of the rows where `value` is not NULL.

Also: `wavg`.

```sql
SELECT weighted_avg(v, w) FROM (VALUES (10, 1), (20, 3)) t(v, w);
```

```text,no-check
17.5
```

```sql
SELECT wavg(v, w) FROM (VALUES (10, 1), (NULL, 3)) t(v, w);
```

```text,no-check
10.0
```

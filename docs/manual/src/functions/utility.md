# Utility functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions about the system, random values, sequences and types, and other utilities. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`alias`](#alias) | Returns the name of a given expression |
| [`assert_true`](#assert_true) | Returns NULL if `condition` is true, and raises an error otherwise (also when it is NULL). |
| [`can_cast_implicitly`](#can_cast_implicitly) | Whether or not we can implicitly cast from the source type to the other type |
| [`cast_to_type`](#cast_to_type) | Casts the first argument to the type of the second argument |
| [`combine`](#combine) |  |
| [`constant_or_null`](#constant_or_null) | If arg2 is NULL, return NULL. |
| [`create_sort_key`](#create_sort_key) | Constructs a binary-comparable sort key based on a set of input parameters and sort qualifiers |
| [`current_connection_id`](#current_connection_id) | Get the current connection_id |
| [`current_database`](#current_database) | Returns the name of the currently active database |
| [`current_query`](#current_query) | Returns the current query as a string |
| [`current_query_id`](#current_query_id) | Get the current query_id |
| [`current_schema`](#current_schema) | Returns the name of the currently active schema. |
| [`current_schemas`](#current_schemas) | Returns list of schemas. |
| [`current_setting`](#current_setting) | Returns the current value of the configuration setting |
| [`current_transaction_id`](#current_transaction_id) | Get the current global transaction_id |
| [`currval`](#currval) | Return the current value of the sequence. |
| [`equi_width_bins`](#equi_width_bins) | Generates bin_count equi-width bins between the min and max. |
| [`error`](#error) | Throws the given error message |
| [`finalize`](#finalize) |  |
| [`get_block_size`](#get_block_size) | Returns the block size in bytes of the attached database `db_name`, as `pragma_database_size()` reports it; 0 for an in-memory database and NULL for an unknown name. |
| [`get_type`](#get_type) | Returns the type of the result of the expression |
| [`getvariable`](#getvariable) |  |
| [`greatest`](#greatest) | Returns the largest value. |
| [`has_error`](#has_error) | Returns true when evaluating the expression raises an error and false otherwise. |
| [`hash`](#hash) | Returns a `UBIGINT` with the hash of the `value`. |
| [`if`](#if) | Returns `b` if `a` is true, and `c` otherwise (also when `a` is NULL). |
| [`in_search_path`](#in_search_path) | Returns whether or not the database/schema are in the search path |
| [`invoke`](#invoke) | Invokes a lambda function with the given arguments |
| [`is_histogram_other_bin`](#is_histogram_other_bin) | Whether or not the provided value is the histogram "other" bin (used for values not belonging to any provided bin) |
| [`least`](#least) | Returns the smallest value. |
| [`make_type`](#make_type) | Construct a type from its name and optional parameters |
| [`nextval`](#nextval) | Return the following value of the sequence. |
| [`nullif`](#nullif) | Returns NULL if `a` equals `b`, and `a` otherwise. |
| [`parse_pintaildb_log_message`](#parse_pintaildb_log_message) | Parse the message into the expected logical type |
| [`random`](#random) | Returns a random number between 0 and 1 |
| [`replace_type`](#replace_type) | Casts all fields of type1 to type2 |
| [`setseed`](#setseed) | Sets the seed to be used for the random function |
| [`setval`](#setval) | Set the value of the sequence to the specified value. |
| [`stats`](#stats) | Returns a string with statistics about the expression. |
| [`to_aggregate_state`](#to_aggregate_state) | Converts a value into the aggregate state of the aggregate function with the given name and signature. |
| [`txid_current`](#txid_current) | Returns the current transaction’s ID (a BIGINT). |
| [`typeof`](#typeof) | Returns the name of the data type of the result of the expression |
| [`uuid`](#uuid) | Returns a random UUID v4 similar to this: eeccb8c5-9943-b2bb-bb5e-222f4e14b687 |
| [`uuid_extract_timestamp`](#uuid_extract_timestamp) | Extract the timestamp for the given UUID v7. |
| [`uuid_extract_version`](#uuid_extract_version) | Extract a version for the given UUID. |
| [`uuidv4`](#uuidv4) | Returns a random UUIDv4 similar to this: eeccb8c5-9943-b2bb-bb5e-222f4e14b687 |
| [`uuidv7`](#uuidv7) | Returns a random UUID v7 similar to this: 019482e4-1441-7aad-8127-eec99573b0a0 |
| [`version`](#version) | Returns the currently active version of PintailDB in this format: v0.3.2 |
| [`write_log`](#write_log) | Writes to the logger |

## alias

```text
alias(expr ANY) → VARCHAR
```

Returns the name of a given expression

```sql
SELECT alias(42 + 1);
```

```text
(42 + 1)
```

## assert_true

```text
assert_true(condition)
assert_true(condition, message)
```

Returns NULL if `condition` is true, and raises an error otherwise (also when it is NULL). The error text includes `message` when given.

```sql
SELECT assert_true(1 < 2);
```

```text,no-check
NULL
```

```sql
SELECT assert_true(1 < 2, 'one must be less than two');
```

```text,no-check
NULL
```

## can_cast_implicitly

```text
can_cast_implicitly(source_type ANY, target_type ANY) → BOOLEAN
```

Whether or not we can implicitly cast from the source type to the other type

```sql
SELECT can_cast_implicitly(NULL::INTEGER, NULL::BIGINT);
```

```text
true
```

## cast_to_type

```text
cast_to_type(param ANY, type ANY) → ANY
```

Casts the first argument to the type of the second argument

```sql
SELECT cast_to_type('42', NULL::INTEGER);
```

```text
42
```

## combine

```text
combine(state1 ANY, state2 ANY) → ANY
```


## constant_or_null

```text
constant_or_null(arg1 ANY, arg2 ANY) → BOOLEAN
constant_or_null(arg1 ANY, arg2 ANY, ANY) → BOOLEAN
constant_or_null(arg1 ANY, arg2 ANY, ANY, ANY) → BOOLEAN
constant_or_null(arg1 ANY, arg2 ANY, ANY, ANY, ANY) → BOOLEAN
```

If arg2 is NULL, return NULL. Otherwise, return arg1.

```sql
SELECT constant_or_null(42, NULL);
```

```text
NULL
```

## create_sort_key

```text
create_sort_key(key1 ANY) → BLOB
```

Constructs a binary-comparable sort key based on a set of input parameters and sort qualifiers

```sql,no-run
SELECT create_sort_key('A', 'DESC');
```

## current_connection_id

```text
current_connection_id() → UBIGINT
```

Get the current connection_id

```sql
SELECT current_connection_id();
```

```text,no-check
0
```

## current_database

```text
current_database()
```

Returns the name of the currently active database

```sql
SELECT current_database();
```

```text,no-check
memory
```

## current_query

```text
current_query()
```

Returns the current query as a string

```sql
SELECT current_query();
```

```text,no-check
SELECT current_query();
```

## current_query_id

```text
current_query_id() → UBIGINT
```

Get the current query_id

```sql
SELECT current_query_id();
```

```text,no-check
89
```

## current_schema

```text
current_schema()
```

Returns the name of the currently active schema. Default is main

```sql
SELECT current_schema();
```

```text,no-check
main
```

## current_schemas

```text
current_schemas(include_implicit)
```

Returns list of schemas. Pass a parameter of True to include implicit schemas

```sql
SELECT current_schemas(true);
```

```text,no-check
[main, main, main, pg_catalog]
```

## current_setting

```text
current_setting(setting_name VARCHAR) → ANY
```

Returns the current value of the configuration setting

```sql
SELECT current_setting('access_mode');
```

```text,no-check
NULL
```

## current_transaction_id

```text
current_transaction_id() → UBIGINT
```

Get the current global transaction_id

```sql
SELECT current_transaction_id();
```

```text,no-check
94
```

## currval

```text
currval(sequence_name VARCHAR) → BIGINT
```

Return the current value of the sequence. Note that nextval must be called at least once prior to calling currval.

```sql,no-run
SELECT currval('my_sequence_name');
```

## equi_width_bins

```text
equi_width_bins(min DOUBLE, max DOUBLE, bin_count BIGINT, nice_rounding BOOLEAN) → ANY[]
equi_width_bins(min TIMESTAMP, max TIMESTAMP, bin_count BIGINT, nice_rounding BOOLEAN) → ANY[]
equi_width_bins(min ANY, max ANY, bin_count BIGINT, nice_rounding BOOLEAN) → ANY[]
equi_width_bins(min BIGINT, max BIGINT, bin_count BIGINT, nice_rounding BOOLEAN) → ANY[]
```

Generates bin_count equi-width bins between the min and max. If enabled nice_rounding makes the numbers more readable/less jagged

```sql
SELECT equi_width_bins(0, 10, 2, true);
```

```text
[5, 10]
```

## error

```text
error(message VARCHAR) → "NULL"
```

Throws the given error message

```sql,no-run
SELECT error('access_mode');
```

## finalize

```text
finalize(state ANY) → INVALID
```


## get_block_size

```text
get_block_size(db_name)
```

Returns the block size in bytes of the attached database `db_name`, as `pragma_database_size()` reports it; 0 for an in-memory database and NULL for an unknown name.

```sql
SELECT get_block_size(current_database());
```

```text,no-check
0
```

## get_type

```text
get_type(expression ANY) → TYPE
```

Returns the type of the result of the expression

```sql
SELECT get_type('abc');
```

```text
VARCHAR
```

## getvariable

```text
getvariable(variable_name VARCHAR) → ANY
```


## greatest

```text
greatest(arg1 ANY) → ANY
```

Returns the largest value. For strings lexicographical ordering is used. Note that lowercase characters are considered “larger” than uppercase characters and collations are not supported.

```sql
SELECT greatest(42, 84);
```

```text
84
```

```sql
SELECT greatest('abc', 'bcd', 'cde', 'EFG');
```

```text
cde
```

## has_error

```text
has_error(expr ANY) → BOOLEAN
```

Returns true when evaluating the expression raises an error and false otherwise. Errors are captured per row, exactly where try(expr) returns NULL.

```sql
SELECT has_error(1 // 0);
```

```text
true
```

## hash

```text
hash(value ANY) → UBIGINT
```

Returns a `UBIGINT` with the hash of the `value`. Note that this is not a cryptographic hash.

```sql
SELECT hash('🦆');
```

```text
4164431626903154684
```

## if

```text
if(a, b, c)
```

Returns `b` if `a` is true, and `c` otherwise (also when `a` is NULL).

```sql
SELECT if(2 > 1, 'yes', 'no');
```

```text,no-check
yes
```

```sql
SELECT if(NULL, 'yes', 'no');
```

```text,no-check
no
```

## in_search_path

```text
in_search_path(database_name VARCHAR, schema_name VARCHAR) → BOOLEAN
```

Returns whether or not the database/schema are in the search path

```sql
SELECT in_search_path('memory', 'main');
```

```text,no-check
true
```

## invoke

```text
invoke(lambda LAMBDA, arg1 ANY) → ANY
```

Invokes a lambda function with the given arguments

```sql
SELECT invoke(x -> x + 1, 5);
```

```text
6
```

## is_histogram_other_bin

```text
is_histogram_other_bin(val ANY) → BOOLEAN
```

Whether or not the provided value is the histogram "other" bin (used for values not belonging to any provided bin)

```sql,no-run
SELECT is_histogram_other_bin(v);
```

## least

```text
least(arg1 ANY) → ANY
```

Returns the smallest value. For strings lexicographical ordering is used. Note that uppercase characters are considered “smaller” than lowercase characters, and collations are not supported.

```sql
SELECT least(42, 84);
```

```text
42
```

```sql
SELECT least('abc', 'bcd', 'cde', 'EFG');
```

```text
EFG
```

## make_type

```text
make_type(name VARCHAR) → TYPE
```

Construct a type from its name and optional parameters

```sql
SELECT make_type('DECIMAL', 10, 2);
```

```text
DECIMAL(10,2)
```

## nextval

```text
nextval(sequence_name VARCHAR) → BIGINT
```

Return the following value of the sequence.

```sql,no-run
SELECT nextval('my_sequence_name');
```

## nullif

```text
nullif(a, b)
```

Returns NULL if `a` equals `b`, and `a` otherwise.

```sql
SELECT nullif(1, 1);
```

```text,no-check
NULL
```

```sql
SELECT nullif(1, 2);
```

```text,no-check
1
```

## parse_pintaildb_log_message

```text
parse_pintaildb_log_message(type VARCHAR, message VARCHAR) → ANY
```

Parse the message into the expected logical type

```sql,no-run
SELECT parse_pintaildb_log_message('FileSystem', log_message);
```

## random

```text
random() → DOUBLE
```

Returns a random number between 0 and 1

```sql
SELECT random();
```

```text,no-check
0.2684610357095187
```

## replace_type

```text
replace_type(param ANY, type1 ANY, type2 ANY) → ANY
```

Casts all fields of type1 to type2

```sql
SELECT replace_type({duck: 3.141592653589793::DOUBLE}, NULL::DOUBLE, NULL::DECIMAL(15,2));
```

```text
{'duck': 3.14}
```

## setseed

```text
setseed(seed DOUBLE) → "NULL"
```

Sets the seed to be used for the random function

```sql
SELECT setseed(0.42);
```

```text,no-check
NULL
```

## setval

```text
setval(sequence_name VARCHAR, value BIGINT) → BIGINT
setval(sequence_name VARCHAR, value BIGINT, is_called BOOLEAN) → BIGINT
```

Set the value of the sequence to the specified value. If is_called is true, the sequence is called. If is_called is false, the sequence is not called.

```sql,no-run
SELECT setval('my_sequence_name', 100, true);
```

## stats

```text
stats(expression ANY) → VARIANT
```

Returns a string with statistics about the expression. Expression can be a column, constant, or SQL expression

```sql
SELECT stats(5);
```

```text,no-check
{'has_no_null': true, 'has_null': false, 'max': 5, 'min': 5}
```

## to_aggregate_state

```text
to_aggregate_state(data ANY, name VARCHAR, signature ANY[]) → ANY
to_aggregate_state(data ANY, name VARCHAR, signature ANY[], constant_parameters ANY) → ANY
to_aggregate_state(data ANY, name VARCHAR, signature ANY[], constant_parameters ANY, order_by ANY) → ANY
```

Converts a value into the aggregate state of the aggregate function with the given name and signature. The type of the value must exactly match the state layout of the aggregate function. An optional fourth argument supplies constant parameter values (e.g. string_agg's separator) as a list with one entry per argument, using NULL for arguments that are not bound to a constant.

```sql
SELECT to_aggregate_state({'count': 1, 'value': 42.0}, 'avg', ['DOUBLE']);
```

```text
{'count': 1, 'value': 42.0}
```

## txid_current

```text
txid_current() → UBIGINT
```

Returns the current transaction’s ID (a BIGINT). It will assign a new one if the current transaction does not have one already

```sql
SELECT txid_current();
```

```text,no-check
566
```

## typeof

```text
typeof(expression ANY) → VARCHAR
```

Returns the name of the data type of the result of the expression

```sql
SELECT typeof('abc');
```

```text
VARCHAR
```

## uuid

```text
uuid() → UUID
```

Returns a random UUID v4 similar to this: eeccb8c5-9943-b2bb-bb5e-222f4e14b687

Also: `gen_random_uuid`.

```sql
SELECT uuid();
```

```text,no-check
100d3e5b-5277-4598-9c31-8dbeffce5ef5
```

## uuid_extract_timestamp

```text
uuid_extract_timestamp(uuid UUID) → TIMESTAMP WITH TIME ZONE
```

Extract the timestamp for the given UUID v7.

```sql
SELECT uuid_extract_timestamp('019482e4-1441-7aad-8127-eec99573b0a0');
```

```text
2025-01-20 08:46:13.057+00
```

## uuid_extract_version

```text
uuid_extract_version(uuid UUID) → UINTEGER
```

Extract a version for the given UUID.

```sql
SELECT uuid_extract_version('019482e4-1441-7aad-8127-eec99573b0a0');
```

```text
7
```

## uuidv4

```text
uuidv4() → UUID
```

Returns a random UUIDv4 similar to this: eeccb8c5-9943-b2bb-bb5e-222f4e14b687

```sql
SELECT uuidv4();
```

```text,no-check
e199a409-67d9-42cf-a1d6-83afb20ef15b
```

## uuidv7

```text
uuidv7() → UUID
```

Returns a random UUID v7 similar to this: 019482e4-1441-7aad-8127-eec99573b0a0

```sql
SELECT uuidv7();
```

```text,no-check
01a25903-d796-799a-a5c6-7f27a7c03c3b
```

## version

```text
version() → VARCHAR
```

Returns the currently active version of PintailDB in this format: v0.3.2	

```sql
SELECT version();
```

```text
v1.0.0
```

## write_log

```text
write_log(string VARCHAR) → ANY
```

Writes to the logger

```sql
SELECT write_log('Hello');
```

```text,no-check
NULL
```

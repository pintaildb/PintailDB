# Text functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on strings (VARCHAR): searching, slicing, formatting and comparing text. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`array_length`](#array_length) | `array_length` for lists with dimensions other than 1 not implemented |
| [`ascii`](#ascii) | Returns an integer that represents the Unicode code point of the first character of the `string`. |
| [`bar`](#bar) | Draws a band whose width is proportional to (`x - min`) and equal to `width` characters when `x` = `max`. |
| [`bin`](#bin) | Converts the `string` to binary representation. |
| [`bit_length`](#bit_length) | Number of bits in a `string`. |
| [`chr`](#chr) | Returns a character which is corresponding the ASCII code value or Unicode code point. |
| [`concat`](#concat) | Concatenates multiple strings or lists. |
| [`concat_ws`](#concat_ws) | Concatenates many strings, separated by `separator`. |
| [`contains`](#contains) | Returns `true` if `search_string` is found within `string`. |
| [`damerau_levenshtein`](#damerau_levenshtein) | Extension of Levenshtein distance to also include transposition of adjacent characters as an allowed edit operation. |
| [`format`](#format) | Formats a string using the fmt syntax. |
| [`format_bytes`](#format_bytes) | Converts `integer` to a human-readable representation using units based on powers of 2 (KiB, MiB, GiB, etc.). |
| [`hamming`](#hamming) | The Hamming distance between to strings, i.e., the number of positions with different characters for two strings of equal length. |
| [`hex`](#hex) | Converts the `string` to hexadecimal representation. |
| [`hive_partition_component`](#hive_partition_component) | Returns the hive partition directory for a partition column and its value, e.g. |
| [`ilike_escape`](#ilike_escape) | Returns `true` if the `string` matches the `like_specifier` (see Pattern Matching) using case-insensitive matching. |
| [`instr`](#instr) | Returns location of first occurrence of `search_string` in `string`, counting from 1. |
| [`jaccard`](#jaccard) | The Jaccard similarity between two strings. |
| [`jaro_similarity`](#jaro_similarity) | The Jaro similarity between two strings. |
| [`jaro_winkler_similarity`](#jaro_winkler_similarity) | The Jaro-Winkler similarity between two strings. |
| [`left`](#left) | Extracts the left-most count characters. |
| [`left_grapheme`](#left_grapheme) | Extracts the left-most count grapheme clusters. |
| [`length`](#length) | Number of characters in `string`. |
| [`length_grapheme`](#length_grapheme) | Number of grapheme clusters in `string`. |
| [`levenshtein`](#levenshtein) | The minimum number of single-character edits (insertions, deletions or substitutions) required to change one string to the other. |
| [`like_escape`](#like_escape) | Returns `true` if the `string` matches the `like_specifier` (see Pattern Matching) using case-sensitive matching. |
| [`list_concat`](#list_concat) | Concatenates lists. |
| [`lower`](#lower) | Converts `string` to lower case. |
| [`lpad`](#lpad) | Pads the `string` with the `character` on the left until it has `count` characters. |
| [`ltrim`](#ltrim) | Removes any occurrences of any of the `characters` from the left side of the `string`. |
| [`md5`](#md5) | Returns the MD5 hash of the `string` as a `VARCHAR`. |
| [`md5_number`](#md5_number) | Returns the MD5 hash of the `string` as a `HUGEINT`. |
| [`md5_number_lower`](#md5_number_lower) | Returns the last 8 bytes of the MD5 hash of `param`, read as a little-endian `UBIGINT`; this is the high 64 bits of `md5_number(param)`. |
| [`md5_number_upper`](#md5_number_upper) | Returns the first 8 bytes of the MD5 hash of `param`, read as a little-endian `UBIGINT`; this is the low 64 bits of `md5_number(param)`. |
| [`nfc_normalize`](#nfc_normalize) | Converts `string` to Unicode NFC normalized string. |
| [`not_ilike_escape`](#not_ilike_escape) | Returns `false` if the `string` matches the `like_specifier` (see Pattern Matching) using case-insensitive matching. |
| [`not_like_escape`](#not_like_escape) | Returns `false` if the `string` matches the `like_specifier` (see Pattern Matching) using case-sensitive matching. |
| [`octet_length`](#octet_length) | Returns the number of bytes in the `bitstring`. |
| [`overlay`](#overlay) | Replaces a substring of `string` starting at character `start` with `replacement`. |
| [`parse_dirname`](#parse_dirname) | Returns the top-level directory name from the given `path`. |
| [`parse_dirpath`](#parse_dirpath) | Returns the head of the `path` (the pathname until the last slash) similarly to Python's `os.path.dirname`. |
| [`parse_filename`](#parse_filename) | Returns the last component of the `path` similarly to Python's `os.path.basename` function. |
| [`parse_formatted_bytes`](#parse_formatted_bytes) | Parses a human-readable representation of a size in bytes into an integer. |
| [`parse_path`](#parse_path) | Returns a list of the components (directories and filename) in the `path` similarly to Python's `pathlib.parts` function. |
| [`path_join`](#path_join) | Joins path components using the platform separator, normalizing duplicate separators and dot segments. |
| [`prefix`](#prefix) | Returns `true` if `string` starts with `search_string`. |
| [`printf`](#printf) | Formats a `string` using printf syntax. |
| [`regexp_escape`](#regexp_escape) | Escapes special patterns to turn `string` into a regular expression similarly to Python's `re.escape` function. |
| [`regexp_extract`](#regexp_extract) | If `string` contains the `regex` pattern, returns the capturing group specified by optional parameter `group`; otherwise, returns the empty string. |
| [`regexp_extract_all`](#regexp_extract_all) | Finds non-overlapping occurrences of the `regex` in the `string` and returns the corresponding values of the capturing `group`. |
| [`regexp_full_match`](#regexp_full_match) | Returns `true` if the entire `string` matches the `regex`. |
| [`regexp_matches`](#regexp_matches) | Returns `true` if `string` contains the `regex`, `false` otherwise. |
| [`regexp_replace`](#regexp_replace) | If `string` contains the `regex`, replaces the matching part with `replacement`. |
| [`regexp_split_to_table`](#regexp_split_to_table) | Splits `text` at each match of the regular expression `pattern` and returns one row per part. |
| [`repeat`](#repeat) | Repeats the `string` `count` number of times. |
| [`replace`](#replace) | Replaces any occurrences of the `source` with `target` in `string`. |
| [`reverse`](#reverse) | Reverses the `string`. |
| [`right`](#right) | Extract the right-most `count` characters. |
| [`right_grapheme`](#right_grapheme) | Extracts the right-most `count` grapheme clusters. |
| [`rpad`](#rpad) | Pads the `string` with the `character` on the right until it has `count` characters. |
| [`rtrim`](#rtrim) | Removes any occurrences of any of the `characters` from the right side of the `string`. |
| [`sha1`](#sha1) | Returns a `VARCHAR` with the SHA-1 hash of the `value`. |
| [`sha256`](#sha256) | Returns a `VARCHAR` with the SHA-256 hash of the `value` |
| [`split_part`](#split_part) | Splits `string` at `delimiter` and returns the part at `position` (1-based; a negative `position` counts from the end). |
| [`starts_with`](#starts_with) | Returns `true` if `string` begins with `search_string`. |
| [`string_split`](#string_split) | Splits the `string` along the `separator`. |
| [`string_split_regex`](#string_split_regex) | Splits the `string` along the `regex`. |
| [`strip_accents`](#strip_accents) | Strips accents from `string`. |
| [`strlen`](#strlen) | Number of bytes in `string`. |
| [`substring`](#substring) | Extracts substring starting from character `start` up to the end of the string. |
| [`substring_grapheme`](#substring_grapheme) | Extracts substring starting from grapheme clusters `start` up to the end of the string. |
| [`suffix`](#suffix) | Returns `true` if `string` ends with `search_string`. |
| [`to_base`](#to_base) | Converts `number` to a string in the given base `radix`, optionally padding with leading zeros to `min_length`. |
| [`translate`](#translate) | Replaces each character in `string` that matches a character in the `from` set with the corresponding character in the `to` set. |
| [`trim`](#trim) | Removes any occurrences of any of the `characters` from either side of the `string`. |
| [`unbin`](#unbin) | Converts a `value` from binary representation to a blob. |
| [`unhex`](#unhex) | Converts a `value` from hexadecimal representation to a blob. |
| [`unicode`](#unicode) | Returns an `INTEGER` representing the `unicode` codepoint of the first character in the `string`. |
| [`upper`](#upper) | Converts `string` to upper case. |
| [`url_decode`](#url_decode) | Decodes a URL from a representation using Percent-Encoding. |
| [`url_encode`](#url_encode) | Encodes a URL to a representation using Percent-Encoding. |

## array_length

```text
array_length(list ANY[], dimension BIGINT) → BIGINT
array_length(list ANY[]) → BIGINT
```

- `array_length(list ANY[], dimension BIGINT) → BIGINT`: `array_length` for lists with dimensions other than 1 not implemented
- `array_length(list ANY[]) → BIGINT`: Returns the length of the `list`.

```sql
SELECT array_length([1, 2, 3]);
```

```text
3
```

## ascii

```text
ascii(string VARCHAR) → INTEGER
```

Returns an integer that represents the Unicode code point of the first character of the `string`.

```sql
SELECT ascii('Ω');
```

```text
937
```

## bar

```text
bar(x DOUBLE, min DOUBLE, max DOUBLE) → VARCHAR
bar(x DOUBLE, min DOUBLE, max DOUBLE, width DOUBLE) → VARCHAR
```

Draws a band whose width is proportional to (`x - min`) and equal to `width` characters when `x` = `max`. `width` defaults to 80.

```sql
SELECT bar(5, 0, 20, 10);
```

```text
██▌
```

## bin

```text
bin(string VARCHAR) → VARCHAR
bin(value BLOB) → VARCHAR
bin(value BIGINT) → VARCHAR
bin(value UBIGINT) → VARCHAR
bin(value HUGEINT) → VARCHAR
bin(value UHUGEINT) → VARCHAR
bin(value BIGNUM) → VARCHAR
```

- `bin(string VARCHAR) → VARCHAR`: Converts the `string` to binary representation.
- `bin(value BLOB) → VARCHAR`: Converts the `value` to binary representation.
- `bin(value BIGINT) → VARCHAR`: Converts the `value` to binary representation.
- `bin(value UBIGINT) → VARCHAR`: Converts the `value` to binary representation.
- `bin(value HUGEINT) → VARCHAR`: Converts the `value` to binary representation.
- `bin(value UHUGEINT) → VARCHAR`: Converts the `value` to binary representation.
- `bin(value BIGNUM) → VARCHAR`: Converts the `value` to binary representation.

Also: `to_binary`.

```sql
SELECT bin('Aa');
```

```text
0100000101100001
```

```sql
SELECT bin(42);
```

```text
101010
```

## bit_length

```text
bit_length(string VARCHAR) → BIGINT
bit_length(bit BIT) → BIGINT
```

- `bit_length(string VARCHAR) → BIGINT`: Number of bits in a `string`.
- `bit_length(bit BIT) → BIGINT`: Returns the bit-length of the `bit` argument.

```sql
SELECT bit_length('abc');
```

```text
24
```

```sql
SELECT bit_length(42::TINYINT::BIT);
```

```text
8
```

## chr

```text
chr(code_point INTEGER) → VARCHAR
```

Returns a character which is corresponding the ASCII code value or Unicode code point.

```sql
SELECT chr(65);
```

```text
A
```

## concat

```text
concat(value ANY) → ANY
```

Concatenates multiple strings or lists. `NULL` inputs are skipped. See also operator `||`.

```sql
SELECT concat('Hello', ' ', 'World');
```

```text
Hello World
```

```sql
SELECT concat([1, 2, 3], NULL, [4, 5, 6]);
```

```text
[1, 2, 3, 4, 5, 6]
```

## concat_ws

```text
concat_ws(separator VARCHAR, string ANY) → VARCHAR
```

Concatenates many strings, separated by `separator`. `NULL` inputs are skipped.

```sql
SELECT concat_ws(', ', 'Banana', 'Apple', 'Melon');
```

```text
Banana, Apple, Melon
```

## contains

```text
contains(map MAP(K, V), key K) → BOOLEAN
contains(string VARCHAR, search_string VARCHAR) → BOOLEAN
contains(list T[], element T) → BOOLEAN
contains(struct TUPLE, entry ANY) → BOOLEAN
```

Returns `true` if `search_string` is found within `string`.

```sql
SELECT contains('abc', 'a');
```

```text
true
```

## damerau_levenshtein

```text
damerau_levenshtein(s1 VARCHAR, s2 VARCHAR) → BIGINT
```

Extension of Levenshtein distance to also include transposition of adjacent characters as an allowed edit operation. In other words, the minimum number of edit operations (insertions, deletions, substitutions or transpositions) required to change one string to another. Characters of different cases (e.g., `a` and `A`) are considered different.

```sql
SELECT damerau_levenshtein('pintaildb', 'udckbd');
```

```text
8
```

## format

```text
format(format VARCHAR) → VARCHAR
```

Formats a string using the fmt syntax.

```sql
SELECT format('Benchmark "{}" took {} seconds', 'CSV', 42);
```

```text
Benchmark "CSV" took 42 seconds
```

## format_bytes

```text
format_bytes(integer BIGINT) → VARCHAR
```

Converts `integer` to a human-readable representation using units based on powers of 2 (KiB, MiB, GiB, etc.).

```sql
SELECT format_bytes(16_000);
```

```text
15.6 KiB
```

## hamming

```text
hamming(s1 VARCHAR, s2 VARCHAR) → BIGINT
```

The Hamming distance between to strings, i.e., the number of positions with different characters for two strings of equal length. Strings must be of equal length. Characters of different cases (e.g., `a` and `A`) are considered different.

Also: `mismatches`.

```sql
SELECT hamming('duck', 'luck');
```

```text
1
```

## hex

```text
hex(string VARCHAR) → VARCHAR
hex(blob BLOB) → VARCHAR
hex(value BIGINT) → VARCHAR
hex(value UBIGINT) → VARCHAR
hex(value HUGEINT) → VARCHAR
hex(value UHUGEINT) → VARCHAR
hex(value BIGNUM) → VARCHAR
```

- `hex(string VARCHAR) → VARCHAR`: Converts the `string` to hexadecimal representation.
- `hex(blob BLOB) → VARCHAR`: Converts `blob` to `VARCHAR` using hexadecimal encoding.
- `hex(value BIGINT) → VARCHAR`: Converts the `value` to `VARCHAR` using hexadecimal representation.
- `hex(value UBIGINT) → VARCHAR`: Converts the `value` to `VARCHAR` using hexadecimal representation.
- `hex(value HUGEINT) → VARCHAR`: Converts the `value` to `VARCHAR` using hexadecimal representation.
- `hex(value UHUGEINT) → VARCHAR`: Converts the `value` to `VARCHAR` using hexadecimal representation.
- `hex(value BIGNUM) → VARCHAR`: Converts the `value` to `VARCHAR` using hexadecimal representation.

Also: `to_hex`.

```sql
SELECT hex('Hello');
```

```text
48656C6C6F
```

```sql
SELECT hex('\xAA\xBB'::BLOB);
```

```text
AABB
```

```sql
SELECT hex(42);
```

```text
2A
```

## hive_partition_component

```text
hive_partition_component(name VARCHAR, value ANY) → VARCHAR
```

Returns the hive partition directory for a partition column and its value, e.g. name=value. The name and the value are escaped like url_encode does, a NULL value becomes __HIVE_DEFAULT_PARTITION__.

```sql
SELECT hive_partition_component('year', 2024);
```

```text
year=2024
```

## ilike_escape

```text
ilike_escape(string VARCHAR, like_specifier VARCHAR, escape_character VARCHAR) → BOOLEAN
```

Returns `true` if the `string` matches the `like_specifier` (see Pattern Matching) using case-insensitive matching. `escape_character` is used to search for wildcard characters in the `string`.

```sql
SELECT ilike_escape('A%c', 'a$%C', '$');
```

```text
true
```

## instr

```text
instr(string VARCHAR, search_string VARCHAR) → BIGINT
```

Returns location of first occurrence of `search_string` in `string`, counting from 1. Returns 0 if no match found.

Also: `strpos`, `position`.

```sql
SELECT instr('test test', 'es');
```

```text
2
```

## jaccard

```text
jaccard(s1 VARCHAR, s2 VARCHAR) → DOUBLE
```

The Jaccard similarity between two strings. Characters of different cases (e.g., `a` and `A`) are considered different. Returns a number between 0 and 1.

```sql
SELECT jaccard('duck', 'luck');
```

```text
0.6
```

## jaro_similarity

```text
jaro_similarity(s1 VARCHAR, s2 VARCHAR) → DOUBLE
jaro_similarity(s1 VARCHAR, s2 VARCHAR, score_cutoff DOUBLE) → DOUBLE
```

The Jaro similarity between two strings. Characters of different cases (e.g., `a` and `A`) are considered different. Returns a number between 0 and 1. For similarity < `score_cutoff`, 0 is returned instead. `score_cutoff` defaults to 0.

```sql
SELECT jaro_similarity('duck', 'pintaildb');
```

```text
0.0
```

## jaro_winkler_similarity

```text
jaro_winkler_similarity(s1 VARCHAR, s2 VARCHAR) → DOUBLE
jaro_winkler_similarity(s1 VARCHAR, s2 VARCHAR, score_cutoff DOUBLE) → DOUBLE
```

The Jaro-Winkler similarity between two strings. Characters of different cases (e.g., `a` and `A`) are considered different. Returns a number between 0 and 1. For similarity < `score_cutoff`, 0 is returned instead. `score_cutoff` defaults to 0.

```sql
SELECT jaro_winkler_similarity('duck', 'pintaildb');
```

```text
0.0
```

## left

```text
left(string VARCHAR, count BIGINT) → VARCHAR
```

Extracts the left-most count characters.

```sql
SELECT left('Hello🦆', 2);
```

```text
He
```

## left_grapheme

```text
left_grapheme(string VARCHAR, count BIGINT) → VARCHAR
```

Extracts the left-most count grapheme clusters.

```sql
SELECT left_grapheme('🤦🏼‍♂️🤦🏽‍♀️', 1);
```

```text
🤦🏼‍♂️
```

## length

```text
length(string VARCHAR) → BIGINT
length(bit BIT) → BIGINT
length(list ANY[]) → BIGINT
```

- `length(string VARCHAR) → BIGINT`: Number of characters in `string`.
- `length(bit BIT) → BIGINT`: Returns the bit-length of the `bit` argument.
- `length(list ANY[]) → BIGINT`: Returns the length of the `list`.

Also: `len`, `char_length`, `character_length`.

```sql
SELECT length('Hello🦆');
```

```text
6
```

```sql
SELECT length(42::TINYINT::BIT);
```

```text
8
```

```sql
SELECT length([1,2,3]);
```

```text
3
```

## length_grapheme

```text
length_grapheme(string VARCHAR) → BIGINT
```

Number of grapheme clusters in `string`.

```sql
SELECT length_grapheme('🤦🏼‍♂️🤦🏽‍♀️');
```

```text
2
```

## levenshtein

```text
levenshtein(s1 VARCHAR, s2 VARCHAR) → BIGINT
```

The minimum number of single-character edits (insertions, deletions or substitutions) required to change one string to the other. Characters of different cases (e.g., `a` and `A`) are considered different.

Also: `editdist3`.

```sql
SELECT levenshtein('duck', 'db');
```

```text
3
```

## like_escape

```text
like_escape(string VARCHAR, like_specifier VARCHAR, escape_character VARCHAR) → BOOLEAN
```

Returns `true` if the `string` matches the `like_specifier` (see Pattern Matching) using case-sensitive matching. `escape_character` is used to search for wildcard characters in the `string`.

```sql
SELECT like_escape('a%c', 'a$%c', '$');
```

```text
true
```

## list_concat

```text
list_concat() → ANY[]
```

Concatenates lists. `NULL` inputs are skipped. See also operator `||`.

Also: `list_cat`, `array_concat`, `array_cat`.

```sql
SELECT list_concat([2, 3], [4, 5, 6], [7]);
```

```text
[2, 3, 4, 5, 6, 7]
```

## lower

```text
lower(string VARCHAR) → VARCHAR
```

Converts `string` to lower case.

Also: `lcase`.

```sql
SELECT lower('Hello');
```

```text
hello
```

## lpad

```text
lpad(string VARCHAR, count INTEGER, character VARCHAR) → VARCHAR
```

Pads the `string` with the `character` on the left until it has `count` characters. Truncates the `string` on the right if it has more than `count` characters.

```sql
SELECT lpad('hello', 8, '>');
```

```text
>>>hello
```

## ltrim

```text
ltrim(string VARCHAR) → VARCHAR
ltrim(string VARCHAR, characters VARCHAR) → VARCHAR
```

Removes any occurrences of any of the `characters` from the left side of the `string`. `characters` defaults to `space`.

```sql
SELECT ltrim('    test  ');
```

```text
test
```

```sql
SELECT ltrim('>>>>test<<', '><');
```

```text
test<<
```

## md5

```text
md5(string VARCHAR) → VARCHAR
md5(blob BLOB) → VARCHAR
```

- `md5(string VARCHAR) → VARCHAR`: Returns the MD5 hash of the `string` as a `VARCHAR`.
- `md5(blob BLOB) → VARCHAR`: Returns the MD5 hash of the `blob` as a `VARCHAR`.

```sql
SELECT md5('abc');
```

```text
900150983cd24fb0d6963f7d28e17f72
```

```sql
SELECT md5('\xAA\xBB'::BLOB);
```

```text
58cea1f6b2b06520613e09af90dc1c47
```

## md5_number

```text
md5_number(string VARCHAR) → UHUGEINT
md5_number(blob BLOB) → UHUGEINT
```

- `md5_number(string VARCHAR) → UHUGEINT`: Returns the MD5 hash of the `string` as a `HUGEINT`.
- `md5_number(blob BLOB) → UHUGEINT`: Returns the MD5 hash of the `blob` as a `HUGEINT`.

```sql
SELECT md5_number('abc');
```

```text
152195979970564155685860391459828531600
```

```sql
SELECT md5_number('\xAA\xBB'::BLOB);
```

```text
94525045605907259200829535064523132504
```

## md5_number_lower

```text
md5_number_lower(param)
```

Returns the last 8 bytes of the MD5 hash of `param`, read as a little-endian `UBIGINT`; this is the high 64 bits of `md5_number(param)`.

```sql
SELECT md5_number_lower('abc');
```

```text,no-check
8250560606382298838
```

## md5_number_upper

```text
md5_number_upper(param)
```

Returns the first 8 bytes of the MD5 hash of `param`, read as a little-endian `UBIGINT`; this is the low 64 bits of `md5_number(param)`.

```sql
SELECT md5_number_upper('abc');
```

```text,no-check
12704604231530709392
```

## nfc_normalize

```text
nfc_normalize(string VARCHAR) → VARCHAR
```

Converts `string` to Unicode NFC normalized string. Useful for comparisons and ordering if text data is mixed between NFC normalized and not.

```sql
SELECT nfc_normalize('ardèch');
```

```text
ardèch
```

## not_ilike_escape

```text
not_ilike_escape(string VARCHAR, like_specifier VARCHAR, escape_character VARCHAR) → BOOLEAN
```

Returns `false` if the `string` matches the `like_specifier` (see Pattern Matching) using case-insensitive matching. `escape_character` is used to search for wildcard characters in the `string`.

```sql
SELECT not_ilike_escape('A%c', 'a$%C', '$');
```

```text
false
```

## not_like_escape

```text
not_like_escape(string VARCHAR, like_specifier VARCHAR, escape_character VARCHAR) → BOOLEAN
```

Returns `false` if the `string` matches the `like_specifier` (see Pattern Matching) using case-sensitive matching. `escape_character` is used to search for wildcard characters in the `string`.

```sql
SELECT not_like_escape('a%c', 'a$%c', '$');
```

```text
false
```

## octet_length

```text
octet_length(bitstring BIT) → BIGINT
octet_length(blob BLOB) → BIGINT
```

- `octet_length(bitstring BIT) → BIGINT`: Returns the number of bytes in the `bitstring`.
- `octet_length(blob BLOB) → BIGINT`: Number of bytes in `blob`.

```sql
SELECT octet_length('1101011'::BITSTRING);
```

```text
1
```

```sql
SELECT octet_length('\xAA\xBB'::BLOB);
```

```text
2
```

## overlay

```text
overlay(string VARCHAR, replacement VARCHAR, start BIGINT) → VARCHAR
overlay(string VARCHAR, replacement VARCHAR, start BIGINT, count BIGINT) → VARCHAR
```

Replaces a substring of `string` starting at character `start` with `replacement`. If `count` is not specified, it defaults to the length of `replacement`. Note that a `start` value of `1` refers to the first character of the `string`.

```sql
SELECT overlay('hello' placing 'xyz' from 2 for 3);
```

```text
hxyzo
```

```sql
SELECT overlay('hello' placing 'xyz' from 2);
```

```text
hxyzo
```

## parse_dirname

```text
parse_dirname(path VARCHAR) → VARCHAR
parse_dirname(path VARCHAR, separator VARCHAR) → VARCHAR
```

Returns the top-level directory name from the given `path`. `separator` options: `system`, `both_slash` (default), `forward_slash`, `backslash`.

```sql
SELECT parse_dirname('path/to/file.csv', 'system');
```

```text
path
```

## parse_dirpath

```text
parse_dirpath(path VARCHAR) → VARCHAR
parse_dirpath(path VARCHAR, separator VARCHAR) → VARCHAR
```

Returns the head of the `path` (the pathname until the last slash) similarly to Python's `os.path.dirname`. `separator` options: `system`, `both_slash` (default), `forward_slash`, `backslash`.

```sql
SELECT parse_dirpath('path/to/file.csv', 'forward_slash');
```

```text
path/to
```

## parse_filename

```text
parse_filename(string VARCHAR) → VARCHAR
parse_filename(string VARCHAR, separator VARCHAR) → VARCHAR
parse_filename(string VARCHAR, trim_extension BOOLEAN) → VARCHAR
parse_filename(string VARCHAR, trim_extension BOOLEAN, separator VARCHAR) → VARCHAR
```

Returns the last component of the `path` similarly to Python's `os.path.basename` function. If `trim_extension` is `true`, the file extension will be removed (defaults to `false`). `separator` options: `system`, `both_slash` (default), `forward_slash`, `backslash`.

```sql
SELECT parse_filename('path/to/file.csv', true, 'forward_slash');
```

```text
file
```

## parse_formatted_bytes

```text
parse_formatted_bytes(string VARCHAR) → UBIGINT
```

Parses a human-readable representation of a size in bytes into an integer.

```sql
SELECT parse_formatted_bytes('16 KiB');
```

```text
16384
```

## parse_path

```text
parse_path(path VARCHAR) → VARCHAR[]
parse_path(path VARCHAR, separator VARCHAR) → VARCHAR[]
```

Returns a list of the components (directories and filename) in the `path` similarly to Python's `pathlib.parts` function. `separator` options: `system`, `both_slash` (default), `forward_slash`, `backslash`.

```sql
SELECT parse_path('path/to/file.csv', 'system');
```

```text
[path, to, file.csv]
```

## path_join

```text
path_join(path VARCHAR) → VARCHAR
```

Joins path components using the platform separator, normalizing duplicate separators and dot segments. Absolute RHS components must be compatible (same scheme/parent) or raise an error.

```sql
SELECT path_join('dir', 'subdir', 'file');
```

```text
dir/subdir/file
```

## prefix

```text
prefix(string VARCHAR, search_string VARCHAR) → BOOLEAN
```

Returns `true` if `string` starts with `search_string`.

```sql
SELECT prefix('abc', 'ab');
```

```text
true
```

## printf

```text
printf(format VARCHAR) → VARCHAR
```

Formats a `string` using printf syntax.

```sql
SELECT printf('Benchmark "%s" took %d seconds', 'CSV', 42);
```

```text
Benchmark "CSV" took 42 seconds
```

## regexp_escape

```text
regexp_escape(string VARCHAR) → VARCHAR
```

Escapes special patterns to turn `string` into a regular expression similarly to Python's `re.escape` function.

```sql
SELECT regexp_escape('https://pintaildb.org');
```

```text
https\:\/\/pintaildb\.org
```

## regexp_extract

```text
regexp_extract(string VARCHAR, regex VARCHAR) → VARCHAR
regexp_extract(string VARCHAR, regex VARCHAR, group INTEGER) → VARCHAR
regexp_extract(string VARCHAR, regex VARCHAR, group INTEGER, options VARCHAR) → VARCHAR
```

If `string` contains the `regex` pattern, returns the capturing group specified by optional parameter `group`; otherwise, returns the empty string. The `group` must be a constant value. If no `group` is given, it defaults to 0. A set of optional regex `options` can be set.

```sql
SELECT regexp_extract('abcde', '[a-z]{3}');
```

```text
abc
```

```sql
SELECT regexp_extract('abc', '([a-z])(b)', 1);
```

```text
a
```

```sql
SELECT regexp_extract('ABC', '([a-z])(b)', 1, 'i');
```

```text
A
```

## regexp_extract_all

```text
regexp_extract_all(string VARCHAR, regex VARCHAR) → VARCHAR[]
regexp_extract_all(string VARCHAR, regex VARCHAR, group INTEGER) → VARCHAR[]
regexp_extract_all(string VARCHAR, regex VARCHAR, group INTEGER, options VARCHAR) → VARCHAR[]
```

Finds non-overlapping occurrences of the `regex` in the `string` and returns the corresponding values of the capturing `group`. A set of optional regex `options` can be set.

```sql
SELECT regexp_extract_all('Peter: 33, Paul:14', '(\w+):\s*(\d+)', 2);
```

```text
[33, 14]
```

## regexp_full_match

```text
regexp_full_match(string VARCHAR, regex VARCHAR) → BOOLEAN
regexp_full_match(string VARCHAR, regex VARCHAR, options VARCHAR) → BOOLEAN
```

Returns `true` if the entire `string` matches the `regex`. A set of optional regex `options` can be set.

```sql
SELECT regexp_full_match('anabanana', '(an)*');
```

```text
false
```

## regexp_matches

```text
regexp_matches(string VARCHAR, regex VARCHAR) → BOOLEAN
regexp_matches(string VARCHAR, regex VARCHAR, options VARCHAR) → BOOLEAN
```

Returns `true` if `string` contains the `regex`, `false` otherwise. A set of optional regex `options` can be set.

```sql
SELECT regexp_matches('anabanana', '(an)*');
```

```text
true
```

## regexp_replace

```text
regexp_replace(string VARCHAR, regex VARCHAR, replacement VARCHAR) → VARCHAR
regexp_replace(string VARCHAR, regex VARCHAR, replacement VARCHAR, options VARCHAR) → VARCHAR
```

If `string` contains the `regex`, replaces the matching part with `replacement`. A set of optional regex `options` can be set.

```sql
SELECT regexp_replace('hello', '[lo]', '-');
```

```text
he-lo
```

## regexp_split_to_table

```text
regexp_split_to_table(text, pattern)
```

Splits `text` at each match of the regular expression `pattern` and returns one row per part.

```sql
SELECT regexp_split_to_table('a1b22c', '\d+');
```

```text,no-check
a
b
c
```

```sql
SELECT regexp_split_to_table('a,b,,c', ',');
```

```text,no-check
a
b

c
```

## repeat

```text
repeat(string VARCHAR, count BIGINT) → VARCHAR
repeat(blob BLOB, count BIGINT) → BLOB
repeat(list T[], count BIGINT) → T[]
```

- `repeat(string VARCHAR, count BIGINT) → VARCHAR`: Repeats the `string` `count` number of times.
- `repeat(blob BLOB, count BIGINT) → BLOB`: Repeats the `blob` `count` number of times.

```sql
SELECT repeat('A', 5);
```

```text
AAAAA
```

```sql
SELECT repeat('\xAA\xBB'::BLOB, 5);
```

```text
\xAA\xBB\xAA\xBB\xAA\xBB\xAA\xBB\xAA\xBB
```

## replace

```text
replace(string VARCHAR, source VARCHAR, target VARCHAR) → VARCHAR
```

Replaces any occurrences of the `source` with `target` in `string`.

```sql
SELECT replace('hello', 'l', '-');
```

```text
he--o
```

## reverse

```text
reverse(string VARCHAR) → VARCHAR
```

Reverses the `string`.

```sql
SELECT reverse('hello');
```

```text
olleh
```

## right

```text
right(string VARCHAR, count BIGINT) → VARCHAR
```

Extract the right-most `count` characters.

```sql
SELECT right('Hello🦆', 3);
```

```text
lo🦆
```

## right_grapheme

```text
right_grapheme(string VARCHAR, count BIGINT) → VARCHAR
```

Extracts the right-most `count` grapheme clusters.

```sql
SELECT right_grapheme('🤦🏼‍♂️🤦🏽‍♀️', 1);
```

```text
🤦🏽‍♀️
```

## rpad

```text
rpad(string VARCHAR, count INTEGER, character VARCHAR) → VARCHAR
```

Pads the `string` with the `character` on the right until it has `count` characters. Truncates the `string` on the right if it has more than `count` characters.

```sql
SELECT rpad('hello', 10, '<');
```

```text
hello<<<<<
```

## rtrim

```text
rtrim(string VARCHAR) → VARCHAR
rtrim(string VARCHAR, characters VARCHAR) → VARCHAR
```

Removes any occurrences of any of the `characters` from the right side of the `string`. `characters` defaults to `space`.

```sql
SELECT rtrim('    test  ');
```

```text
    test
```

```sql
SELECT rtrim('>>>>test<<', '><');
```

```text
>>>>test
```

## sha1

```text
sha1(value VARCHAR) → VARCHAR
sha1(blob BLOB) → VARCHAR
```

- `sha1(value VARCHAR) → VARCHAR`: Returns a `VARCHAR` with the SHA-1 hash of the `value`.
- `sha1(blob BLOB) → VARCHAR`: Returns a `VARCHAR` with the SHA-1 hash of the `blob`.

```sql
SELECT sha1('🦆');
```

```text
949bf843dc338be348fb9525d1eb535d31241d76
```

```sql
SELECT sha1('\xAA\xBB'::BLOB);
```

```text
65b1e351a6cbfeb41c927222bc9ef53aad3396b0
```

## sha256

```text
sha256(value VARCHAR) → VARCHAR
sha256(blob BLOB) → VARCHAR
```

- `sha256(value VARCHAR) → VARCHAR`: Returns a `VARCHAR` with the SHA-256 hash of the `value`
- `sha256(blob BLOB) → VARCHAR`: Returns a `VARCHAR` with the SHA-256 hash of the `blob`.

```sql
SELECT sha256('🦆');
```

```text
d7a5c5e0d1d94c32218539e7e47d4ba9c3c7b77d61332fb60d633dde89e473fb
```

```sql
SELECT sha256('\xAA\xBB'::BLOB);
```

```text
d798d1fac6bd4bb1c11f50312760351013379a0ab6f0a8c0af8a506b96b2525a
```

## split_part

```text
split_part(string VARCHAR, delimiter VARCHAR, position BIGINT) → VARCHAR
split_part(string, delimiter, position)
```

Splits `string` at `delimiter` and returns the part at `position` (1-based; a negative `position` counts from the end). Returns an empty string when there is no such part, and NULL when any argument is NULL.

```sql
SELECT split_part('a;b;c', ';', 2);
```

```text,no-check
b
```

```sql
SELECT split_part('a;b;c', ';', -1);
```

```text,no-check
c
```

## starts_with

```text
starts_with(string VARCHAR, search_string VARCHAR) → BOOLEAN
```

Returns `true` if `string` begins with `search_string`.

```sql
SELECT starts_with('abc', 'a');
```

```text
true
```

## string_split

```text
string_split(string VARCHAR, separator VARCHAR) → VARCHAR[]
```

Splits the `string` along the `separator`.

Also: `str_split`, `string_to_array`, `split`.

```sql
SELECT string_split('hello-world', '-');
```

```text
[hello, world]
```

## string_split_regex

```text
string_split_regex(string VARCHAR, regex VARCHAR) → VARCHAR[]
string_split_regex(string VARCHAR, regex VARCHAR, options VARCHAR) → VARCHAR[]
```

Splits the `string` along the `regex`. A set of optional regex `options` can be set.

Also: `str_split_regex`, `regexp_split_to_array`.

```sql
SELECT string_split_regex('hello world; 42', ';? ');
```

```text
[hello, world, 42]
```

## strip_accents

```text
strip_accents(string VARCHAR) → VARCHAR
```

Strips accents from `string`.

```sql
SELECT strip_accents('mühleisen');
```

```text
muhleisen
```

## strlen

```text
strlen(string VARCHAR) → BIGINT
```

Number of bytes in `string`.

```sql
SELECT strlen('🦆');
```

```text
4
```

## substring

```text
substring(string VARCHAR, start BIGINT) → VARCHAR
substring(string VARCHAR, start BIGINT, length BIGINT) → VARCHAR
```

Extracts substring starting from character `start` up to the end of the string. If optional argument `length` is set, extracts a substring of `length` characters instead. Note that a `start` value of `1` refers to the first character of the `string`.

Also: `substr`.

```sql
SELECT substring('Hello', 2);
```

```text
ello
```

```sql
SELECT substring('Hello', 2, 2);
```

```text
el
```

## substring_grapheme

```text
substring_grapheme(string VARCHAR, start BIGINT) → VARCHAR
substring_grapheme(string VARCHAR, start BIGINT, length BIGINT) → VARCHAR
```

Extracts substring starting from grapheme clusters `start` up to the end of the string. If optional argument `length` is set, extracts a substring of `length` grapheme clusters instead. Note that a `start` value of `1` refers to the `first` character of the `string`.

```sql
SELECT substring_grapheme('🦆🤦🏼‍♂️🤦🏽‍♀️🦆', 3);
```

```text
🤦🏽‍♀️🦆
```

```sql
SELECT substring_grapheme('🦆🤦🏼‍♂️🤦🏽‍♀️🦆', 3, 2);
```

```text
🤦🏽‍♀️🦆
```

## suffix

```text
suffix(string VARCHAR, search_string VARCHAR) → BOOLEAN
```

Returns `true` if `string` ends with `search_string`.

Also: `ends_with`.

```sql
SELECT suffix('abc', 'bc');
```

```text
true
```

## to_base

```text
to_base(number BIGINT, radix INTEGER, min_length INTEGER) → VARCHAR
```

Converts `number` to a string in the given base `radix`, optionally padding with leading zeros to `min_length`.

```sql
SELECT to_base(42, 16, 5);
```

```text
0002A
```

## translate

```text
translate(string VARCHAR, from VARCHAR, to VARCHAR) → VARCHAR
```

Replaces each character in `string` that matches a character in the `from` set with the corresponding character in the `to` set. If `from` is longer than `to`, occurrences of the extra characters in `from` are deleted.

```sql
SELECT translate('12345', '143', 'ax');
```

```text
a2x5
```

## trim

```text
trim(string VARCHAR) → VARCHAR
trim(string VARCHAR, characters VARCHAR) → VARCHAR
```

Removes any occurrences of any of the `characters` from either side of the `string`. `characters` defaults to `space`.

```sql
SELECT trim('    test  ');
```

```text
test
```

```sql
SELECT trim('>>>>test<<', '><');
```

```text
test
```

## unbin

```text
unbin(value VARCHAR) → BLOB
```

Converts a `value` from binary representation to a blob.

Also: `from_binary`.

```sql
SELECT unbin('0110');
```

```text
\x06
```

## unhex

```text
unhex(value VARCHAR) → BLOB
```

Converts a `value` from hexadecimal representation to a blob.

Also: `from_hex`.

```sql
SELECT unhex('2A');
```

```text
*
```

## unicode

```text
unicode(string VARCHAR) → INTEGER
```

Returns an `INTEGER` representing the `unicode` codepoint of the first character in the `string`.

Also: `ord`.

```sql
SELECT [unicode('âbcd'), unicode('â'), unicode(''), unicode(NULL)];
```

```text
[226, 226, -1, NULL]
```

## upper

```text
upper(string VARCHAR) → VARCHAR
```

Converts `string` to upper case.

Also: `ucase`.

```sql
SELECT upper('Hello');
```

```text
HELLO
```

## url_decode

```text
url_decode(string VARCHAR) → VARCHAR
```

Decodes a URL from a representation using Percent-Encoding.

```sql
SELECT url_decode('https%3A%2F%2Fpintaildb.org%2Fwhy_pintaildb%23portable');
```

```text
https://pintaildb.org/why_pintaildb#portable
```

## url_encode

```text
url_encode(string VARCHAR) → VARCHAR
```

Encodes a URL to a representation using Percent-Encoding.

```sql
SELECT url_encode('this string has/ special+ characters>');
```

```text
this%20string%20has%2F%20special%2B%20characters%3E
```

# Bit string functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on bit strings (BIT). The result of each example is shown under it.

| Function | Description |
|---|---|
| [`bit_position`](#bit_position) | Returns first starting index of the specified substring within bits, or zero if it is not present. |
| [`bitstring`](#bitstring) | Pads the bitstring until the specified length |
| [`bitstring_byte_comparable`](#bitstring_byte_comparable) | Converts a BIT to a binary comparable sort key |
| [`get_bit`](#get_bit) | Extracts the nth bit from bitstring; the first (leftmost) bit is indexed 0 |
| [`set_bit`](#set_bit) | Sets the nth bit in bitstring to newvalue; the first (leftmost) bit is indexed 0. |

## bit_position

```text
bit_position(substring BIT, bitstring BIT) → INTEGER
```

Returns first starting index of the specified substring within bits, or zero if it is not present. The first (leftmost) bit is indexed 1

```sql
SELECT bit_position('010'::BIT, '1110101'::BIT);
```

```text
4
```

## bitstring

```text
bitstring(bitstring VARCHAR, length INTEGER) → BIT
bitstring(bitstring BIT, length INTEGER) → BIT
```

Pads the bitstring until the specified length

```sql
SELECT bitstring('1010'::BIT, 7);
```

```text
0001010
```

## bitstring_byte_comparable

```text
bitstring_byte_comparable(bitstring BIT) → BLOB
```

Converts a BIT to a binary comparable sort key

```sql
SELECT bitstring_byte_comparable('1010'::BIT);
```

```text
\x03\x02\x03\x02
```

## get_bit

```text
get_bit(bitstring BIT, index INTEGER) → INTEGER
```

Extracts the nth bit from bitstring; the first (leftmost) bit is indexed 0

```sql
SELECT get_bit('0110010'::BIT, 2);
```

```text
1
```

## set_bit

```text
set_bit(bitstring BIT, index INTEGER, new_value INTEGER) → BIT
```

Sets the nth bit in bitstring to newvalue; the first (leftmost) bit is indexed 0. Returns a new bitstring

```sql
SELECT set_bit('0110010'::BIT, 2, 0);
```

```text
0100010
```

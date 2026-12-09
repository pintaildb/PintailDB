# Numeric functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Arithmetic and mathematical functions on numbers. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`abs`](#abs) | Absolute value |
| [`acos`](#acos) | Computes the arccosine of x |
| [`acosh`](#acosh) | Computes the inverse hyperbolic cos of x |
| [`add`](#add) |  |
| [`asin`](#asin) | Computes the arcsine of x |
| [`asinh`](#asinh) | Computes the inverse hyperbolic sin of x |
| [`atan`](#atan) | Computes the arctangent of x |
| [`atan2`](#atan2) | Computes the arctangent (y, x) |
| [`atanh`](#atanh) | Computes the inverse hyperbolic tan of x |
| [`binom`](#binom) | Returns binom(n,k) |
| [`bit_count`](#bit_count) | Returns the number of bits that are set |
| [`cbrt`](#cbrt) | Returns the cube root of x |
| [`ceil`](#ceil) | Rounds the number up |
| [`cos`](#cos) | Computes the cos of x |
| [`cosh`](#cosh) | Computes the hyperbolic cos of x |
| [`cot`](#cot) | Computes the cotangent of x |
| [`decimal_division`](#decimal_division) | Divides two DECIMAL values using exact integer arithmetic and round-half-to-even, returning a DECIMAL result with scale determined by SQL Server semantics (result_scale = max(6, s1 + p2 + 1)). |
| [`degrees`](#degrees) | Converts radians to degrees |
| [`divide`](#divide) |  |
| [`even`](#even) | Rounds x to next even number by rounding away from zero |
| [`exp`](#exp) | Computes e to the power of x |
| [`factorial`](#factorial) | Factorial of x. |
| [`fdiv`](#fdiv) | Divides `x` by `y` and rounds the result down to the nearest integer, returned as a `DOUBLE`. |
| [`floor`](#floor) | Rounds the number down |
| [`fmod`](#fmod) | Calculates the modulo value with the sign of y. |
| [`gamma`](#gamma) | Interpolation of (x-1) factorial (so decimal inputs are allowed) |
| [`greatest_common_divisor`](#greatest_common_divisor) | Computes the greatest common divisor of x and y |
| [`isfinite`](#isfinite) | Returns true if the floating point value is finite, false otherwise |
| [`isinf`](#isinf) | Returns true if the floating point value is infinite, false otherwise |
| [`isnan`](#isnan) | Returns true if the floating point value is not a number, false otherwise |
| [`least_common_multiple`](#least_common_multiple) | Computes the least common multiple of x and y |
| [`lgamma`](#lgamma) | Computes the log of the gamma function |
| [`ln`](#ln) | Computes the natural logarithm of x |
| [`log`](#log) | Computes the logarithm of x to base b. |
| [`log10`](#log10) | Computes the 10-log of x |
| [`log2`](#log2) | Computes the 2-log of x |
| [`mod`](#mod) |  |
| [`multiply`](#multiply) |  |
| [`nextafter`](#nextafter) | Returns the next floating point value after x in the direction of y |
| [`pi`](#pi) | Returns the value of pi |
| [`pow`](#pow) | Computes x to the power of y |
| [`power`](#power) | Computes x to the power of y |
| [`radians`](#radians) | Converts degrees to radians |
| [`round`](#round) | Rounds x to s decimal places |
| [`round_even`](#round_even) | Rounds x to s decimal places, rounding halfway cases to the nearest even digit |
| [`sign`](#sign) | Returns the sign of x as -1, 0 or 1 |
| [`signbit`](#signbit) | Returns whether the signbit is set or not |
| [`sin`](#sin) | Computes the sin of x |
| [`sinh`](#sinh) | Computes the hyperbolic sin of x |
| [`sqrt`](#sqrt) | Returns the square root of x |
| [`subtract`](#subtract) |  |
| [`tan`](#tan) | Computes the tan of x |
| [`tanh`](#tanh) | Computes the hyperbolic tan of x |
| [`trunc`](#trunc) | Truncates the number |
| [`xor`](#xor) | Bitwise XOR |

## abs

```text
abs(x TINYINT) → TINYINT
abs(x SMALLINT) → SMALLINT
abs(x INTEGER) → INTEGER
abs(x BIGINT) → BIGINT
abs(x HUGEINT) → HUGEINT
abs(x FLOAT) → FLOAT
abs(x DOUBLE) → DOUBLE
abs(x DECIMAL) → DECIMAL
abs(x UTINYINT) → UTINYINT
abs(x USMALLINT) → USMALLINT
abs(x UINTEGER) → UINTEGER
abs(x UBIGINT) → UBIGINT
abs(x UHUGEINT) → UHUGEINT
```

Absolute value

```sql
SELECT abs(-17.4);
```

```text
17.4
```

## acos

```text
acos(x DOUBLE) → DOUBLE
```

Computes the arccosine of x

```sql
SELECT acos(0.5);
```

```text
1.0471975511965976
```

## acosh

```text
acosh(x DOUBLE) → DOUBLE
```

Computes the inverse hyperbolic cos of x

```sql
SELECT acosh(2.3);
```

```text
1.4750447812414251
```

## add

```text
add(left TINYINT) → TINYINT
add(left TINYINT, right TINYINT) → TINYINT
add(left SMALLINT) → SMALLINT
add(left SMALLINT, right SMALLINT) → SMALLINT
add(left INTEGER) → INTEGER
add(left INTEGER, right INTEGER) → INTEGER
add(left BIGINT) → BIGINT
add(left BIGINT, right BIGINT) → BIGINT
add(left HUGEINT) → HUGEINT
add(left HUGEINT, right HUGEINT) → HUGEINT
add(left FLOAT) → FLOAT
add(left FLOAT, right FLOAT) → FLOAT
add(left DOUBLE) → DOUBLE
add(left DOUBLE, right DOUBLE) → DOUBLE
add(left DECIMAL) → DECIMAL
add(left DECIMAL, right DECIMAL) → DECIMAL
add(left UTINYINT) → UTINYINT
add(left UTINYINT, right UTINYINT) → UTINYINT
add(left USMALLINT) → USMALLINT
add(left USMALLINT, right USMALLINT) → USMALLINT
add(left UINTEGER) → UINTEGER
add(left UINTEGER, right UINTEGER) → UINTEGER
add(left UBIGINT) → UBIGINT
add(left UBIGINT, right UBIGINT) → UBIGINT
add(left UHUGEINT) → UHUGEINT
add(left UHUGEINT, right UHUGEINT) → UHUGEINT
add(left BIGNUM, right BIGNUM) → BIGNUM
add(left BIGNUM) → BIGNUM
add(left DATE, right INTEGER) → DATE
add(left INTEGER, right DATE) → DATE
add(left DATE, right INTERVAL) → TIMESTAMP
add(left INTERVAL, right DATE) → TIMESTAMP
add(left TIMESTAMP, right INTERVAL) → TIMESTAMP
add(left INTERVAL, right TIMESTAMP) → TIMESTAMP
add(left TIMESTAMP_S, right INTERVAL) → TIMESTAMP
add(left INTERVAL, right TIMESTAMP_S) → TIMESTAMP
add(left TIMESTAMP_MS, right INTERVAL) → TIMESTAMP
add(left INTERVAL, right TIMESTAMP_MS) → TIMESTAMP
add(left TIMESTAMP_NS, right INTERVAL) → TIMESTAMP_NS
add(left INTERVAL, right TIMESTAMP_NS) → TIMESTAMP_NS
add(left TIMESTAMP WITH TIME ZONE, right INTERVAL) → TIMESTAMP WITH TIME ZONE
add(left INTERVAL, right TIMESTAMP WITH TIME ZONE) → TIMESTAMP WITH TIME ZONE
add(left TIME, right INTERVAL) → TIME
add(left INTERVAL, right TIME) → TIME
add(left INTERVAL, right INTERVAL) → INTERVAL
add(left DATE, right TIME) → TIMESTAMP
add(left TIME, right DATE) → TIMESTAMP
add(left TIME WITH TIME ZONE, right INTERVAL) → TIME WITH TIME ZONE
add(left INTERVAL, right TIME WITH TIME ZONE) → TIME WITH TIME ZONE
add(left DATE, right TIME WITH TIME ZONE) → TIMESTAMP WITH TIME ZONE
add(left TIME WITH TIME ZONE, right DATE) → TIMESTAMP WITH TIME ZONE
```


## asin

```text
asin(x DOUBLE) → DOUBLE
```

Computes the arcsine of x

```sql
SELECT asin(0.5);
```

```text
0.5235987755982988
```

## asinh

```text
asinh(x DOUBLE) → DOUBLE
```

Computes the inverse hyperbolic sin of x

```sql
SELECT asinh(0.5);
```

```text
0.48121182505960347
```

## atan

```text
atan(x DOUBLE) → DOUBLE
```

Computes the arctangent of x

```sql
SELECT atan(0.5);
```

```text
0.46364760900080615
```

## atan2

```text
atan2(y DOUBLE, x DOUBLE) → DOUBLE
```

Computes the arctangent (y, x)

```sql
SELECT atan2(1.0, 0.0);
```

```text
1.5707963267948966
```

## atanh

```text
atanh(x DOUBLE) → DOUBLE
```

Computes the inverse hyperbolic tan of x

```sql
SELECT atanh(0.5);
```

```text
0.5493061443340549
```

## binom

```text
binom(n INTEGER, k INTEGER) → HUGEINT
```

Returns binom(n,k)

```sql
SELECT binom(5,2);
```

```text
10
```

## bit_count

```text
bit_count(x BIT) → BIGINT
bit_count(x TINYINT) → TINYINT
bit_count(x SMALLINT) → TINYINT
bit_count(x INTEGER) → TINYINT
bit_count(x BIGINT) → TINYINT
bit_count(x HUGEINT) → SMALLINT
```

Returns the number of bits that are set

```sql
SELECT bit_count(31);
```

```text
5
```

## cbrt

```text
cbrt(x DOUBLE) → DOUBLE
```

Returns the cube root of x

```sql
SELECT cbrt(8);
```

```text
2.0
```

## ceil

```text
ceil(x DOUBLE) → DOUBLE
```

Rounds the number up

Also: `ceiling`.

```sql
SELECT ceil(17.4);
```

```text
18.0
```

## cos

```text
cos(x DOUBLE) → DOUBLE
```

Computes the cos of x

```sql
SELECT cos(90);
```

```text
-0.4480736161291702
```

## cosh

```text
cosh(x DOUBLE) → DOUBLE
```

Computes the hyperbolic cos of x

```sql
SELECT cosh(1);
```

```text
1.5430806348152437
```

## cot

```text
cot(x DOUBLE) → DOUBLE
```

Computes the cotangent of x

```sql
SELECT cot(0.5);
```

```text
1.830487721712452
```

## decimal_division

```text
decimal_division(x DECIMAL, y DECIMAL) → DECIMAL
decimal_division(x DECIMAL, y DECIMAL, scale INTEGER) → DECIMAL
```

Divides two DECIMAL values using exact integer arithmetic and round-half-to-even, returning a DECIMAL result with scale determined by SQL Server semantics (result_scale = max(6, s1 + p2 + 1)).

```sql
SELECT decimal_division(10.00::DECIMAL(10,2), 3.00::DECIMAL(10,2));
```

```text
3.3333333333333
```

## degrees

```text
degrees(x DOUBLE) → DOUBLE
```

Converts radians to degrees

```sql
SELECT degrees(pi());
```

```text
180.0
```

## divide

```text
divide(left TINYINT, right TINYINT) → TINYINT
divide(left SMALLINT, right SMALLINT) → SMALLINT
divide(left INTEGER, right INTEGER) → INTEGER
divide(left BIGINT, right BIGINT) → BIGINT
divide(left HUGEINT, right HUGEINT) → HUGEINT
divide(left FLOAT, right FLOAT) → FLOAT
divide(left DOUBLE, right DOUBLE) → DOUBLE
divide(left UTINYINT, right UTINYINT) → UTINYINT
divide(left USMALLINT, right USMALLINT) → USMALLINT
divide(left UINTEGER, right UINTEGER) → UINTEGER
divide(left UBIGINT, right UBIGINT) → UBIGINT
divide(left UHUGEINT, right UHUGEINT) → UHUGEINT
divide(left BIGNUM, right BIGNUM) → BIGNUM
```


## even

```text
even(x DOUBLE) → DOUBLE
```

Rounds x to next even number by rounding away from zero

```sql
SELECT even(2.9);
```

```text
4.0
```

## exp

```text
exp(x DOUBLE) → DOUBLE
```

Computes e to the power of x

```sql
SELECT exp(1);
```

```text
2.718281828459045
```

## factorial

```text
factorial(x INTEGER) → HUGEINT
```

Factorial of x. Computes the product of the current integer and all integers below it

```sql
SELECT 4!;
```

```text
24
```

## fdiv

```text
fdiv(x, y)
```

Divides `x` by `y` and rounds the result down to the nearest integer, returned as a `DOUBLE`. Division by zero gives `inf`.

```sql
SELECT fdiv(7, 2);
```

```text,no-check
3.0
```

```sql
SELECT fdiv(-7, 2);
```

```text,no-check
-4.0
```

## floor

```text
floor(x DOUBLE) → DOUBLE
```

Rounds the number down

```sql
SELECT floor(17.4);
```

```text
17.0
```

## fmod

```text
fmod(x FLOAT, y FLOAT) → FLOAT
fmod(x DOUBLE, y DOUBLE) → DOUBLE
```

Calculates the modulo value with the sign of y. Always returns a floating point number.

```sql
SELECT fmod(-10, 3);
```

```text
2.0
```

## gamma

```text
gamma(x DOUBLE) → DOUBLE
```

Interpolation of (x-1) factorial (so decimal inputs are allowed)

```sql
SELECT gamma(5.5);
```

```text
52.34277778455353
```

## greatest_common_divisor

```text
greatest_common_divisor(x BIGINT, y BIGINT) → BIGINT
greatest_common_divisor(x HUGEINT, y HUGEINT) → HUGEINT
```

Computes the greatest common divisor of x and y

Also: `gcd`.

```sql
SELECT greatest_common_divisor(42, 57);
```

```text
3
```

## isfinite

```text
isfinite(x FLOAT) → BOOLEAN
isfinite(x DOUBLE) → BOOLEAN
isfinite(x DATE) → BOOLEAN
isfinite(x TIMESTAMP) → BOOLEAN
isfinite(x TIMESTAMP WITH TIME ZONE) → BOOLEAN
```

Returns true if the floating point value is finite, false otherwise

```sql
SELECT isfinite(5.5);
```

```text
true
```

## isinf

```text
isinf(x FLOAT) → BOOLEAN
isinf(x DOUBLE) → BOOLEAN
isinf(x DATE) → BOOLEAN
isinf(x TIMESTAMP) → BOOLEAN
isinf(x TIMESTAMP WITH TIME ZONE) → BOOLEAN
```

Returns true if the floating point value is infinite, false otherwise

```sql
SELECT isinf('Infinity'::float);
```

```text
true
```

## isnan

```text
isnan(x FLOAT) → BOOLEAN
isnan(x DOUBLE) → BOOLEAN
```

Returns true if the floating point value is not a number, false otherwise

```sql
SELECT isnan('NaN'::FLOAT);
```

```text
true
```

## least_common_multiple

```text
least_common_multiple(x BIGINT, y BIGINT) → BIGINT
least_common_multiple(x HUGEINT, y HUGEINT) → HUGEINT
```

Computes the least common multiple of x and y

Also: `lcm`.

```sql
SELECT least_common_multiple(42, 57);
```

```text
798
```

## lgamma

```text
lgamma(x DOUBLE) → DOUBLE
```

Computes the log of the gamma function

```sql
SELECT lgamma(2);
```

```text
0.0
```

## ln

```text
ln(x DOUBLE) → DOUBLE
```

Computes the natural logarithm of x

```sql
SELECT ln(2);
```

```text
0.6931471805599453
```

## log

```text
log(b DOUBLE) → DOUBLE
log(b DOUBLE, x DOUBLE) → DOUBLE
```

Computes the logarithm of x to base b. b may be omitted, in which case the default 10

```sql
SELECT log(2, 64);
```

```text
6.0
```

## log10

```text
log10(x DOUBLE) → DOUBLE
```

Computes the 10-log of x

```sql
SELECT log10(1000);
```

```text
3.0
```

## log2

```text
log2(x DOUBLE) → DOUBLE
```

Computes the 2-log of x

```sql
SELECT log2(8);
```

```text
3.0
```

## mod

```text
mod(left TINYINT, right TINYINT) → TINYINT
mod(left SMALLINT, right SMALLINT) → SMALLINT
mod(left INTEGER, right INTEGER) → INTEGER
mod(left BIGINT, right BIGINT) → BIGINT
mod(left HUGEINT, right HUGEINT) → HUGEINT
mod(left FLOAT, right FLOAT) → FLOAT
mod(left DOUBLE, right DOUBLE) → DOUBLE
mod(left DECIMAL, right DECIMAL) → DECIMAL
mod(left UTINYINT, right UTINYINT) → UTINYINT
mod(left USMALLINT, right USMALLINT) → USMALLINT
mod(left UINTEGER, right UINTEGER) → UINTEGER
mod(left UBIGINT, right UBIGINT) → UBIGINT
mod(left UHUGEINT, right UHUGEINT) → UHUGEINT
mod(left BIGNUM, right BIGNUM) → BIGNUM
```


## multiply

```text
multiply(left TINYINT, right TINYINT) → TINYINT
multiply(left SMALLINT, right SMALLINT) → SMALLINT
multiply(left INTEGER, right INTEGER) → INTEGER
multiply(left BIGINT, right BIGINT) → BIGINT
multiply(left HUGEINT, right HUGEINT) → HUGEINT
multiply(left FLOAT, right FLOAT) → FLOAT
multiply(left DOUBLE, right DOUBLE) → DOUBLE
multiply(left DECIMAL, right DECIMAL) → DECIMAL
multiply(left UTINYINT, right UTINYINT) → UTINYINT
multiply(left USMALLINT, right USMALLINT) → USMALLINT
multiply(left UINTEGER, right UINTEGER) → UINTEGER
multiply(left UBIGINT, right UBIGINT) → UBIGINT
multiply(left UHUGEINT, right UHUGEINT) → UHUGEINT
multiply(left BIGNUM, right BIGNUM) → BIGNUM
multiply(left INTERVAL, right BIGINT) → INTERVAL
multiply(left BIGINT, right INTERVAL) → INTERVAL
multiply(left INTERVAL, right DOUBLE) → INTERVAL
multiply(left DOUBLE, right INTERVAL) → INTERVAL
```


## nextafter

```text
nextafter(x DOUBLE, y DOUBLE) → DOUBLE
nextafter(x FLOAT, y FLOAT) → FLOAT
```

Returns the next floating point value after x in the direction of y

```sql
SELECT nextafter(1::float, 2::float);
```

```text
1.0000001
```

## pi

```text
pi() → DOUBLE
```

Returns the value of pi

```sql
SELECT pi();
```

```text
3.141592653589793
```

## pow

```text
pow(x DOUBLE, y DOUBLE) → DOUBLE
```

Computes x to the power of y

```sql
SELECT pow(2, 3);
```

```text
8.0
```

```sql
SELECT power(2, 3);
```

```text
8.0
```

## power

```text
power(x DOUBLE, y DOUBLE) → DOUBLE
```

Computes x to the power of y

```sql
SELECT power(2, 3);
```

```text
8.0
```

## radians

```text
radians(x DOUBLE) → DOUBLE
```

Converts degrees to radians

```sql
SELECT radians(90);
```

```text
1.5707963267948966
```

## round

```text
round(x DOUBLE) → DOUBLE
round(x TINYINT, precision INTEGER) → TINYINT
round(x SMALLINT, precision INTEGER) → SMALLINT
round(x INTEGER, precision INTEGER) → INTEGER
round(x BIGINT, precision INTEGER) → BIGINT
round(x HUGEINT, precision INTEGER) → HUGEINT
round(x DOUBLE, precision INTEGER) → DOUBLE
```

Rounds x to s decimal places

```sql
SELECT round(42.4332, 2);
```

```text
42.43
```

## round_even

```text
round_even(x DOUBLE) → DOUBLE
round_even(x DOUBLE, precision INTEGER) → DOUBLE
```

Rounds x to s decimal places, rounding halfway cases to the nearest even digit

Also: `roundbankers`.

```sql
SELECT round_even(24.5, 0);
```

```text
24
```

## sign

```text
sign(x TINYINT) → TINYINT
sign(x SMALLINT) → TINYINT
sign(x INTEGER) → TINYINT
sign(x BIGINT) → TINYINT
sign(x HUGEINT) → TINYINT
sign(x DOUBLE) → TINYINT
```

Returns the sign of x as -1, 0 or 1

```sql
SELECT sign(-349);
```

```text
-1
```

## signbit

```text
signbit(x FLOAT) → BOOLEAN
signbit(x DOUBLE) → BOOLEAN
```

Returns whether the signbit is set or not

```sql
SELECT signbit(-0.0);
```

```text
false
```

## sin

```text
sin(x DOUBLE) → DOUBLE
```

Computes the sin of x

```sql
SELECT sin(90);
```

```text
0.8939966636005579
```

## sinh

```text
sinh(x DOUBLE) → DOUBLE
```

Computes the hyperbolic sin of x

```sql
SELECT sinh(1);
```

```text
1.1752011936438014
```

## sqrt

```text
sqrt(x DOUBLE) → DOUBLE
```

Returns the square root of x

```sql
SELECT sqrt(4);
```

```text
2.0
```

## subtract

```text
subtract(left TINYINT) → TINYINT
subtract(left TINYINT, right TINYINT) → TINYINT
subtract(left SMALLINT) → SMALLINT
subtract(left SMALLINT, right SMALLINT) → SMALLINT
subtract(left INTEGER) → INTEGER
subtract(left INTEGER, right INTEGER) → INTEGER
subtract(left BIGINT) → BIGINT
subtract(left BIGINT, right BIGINT) → BIGINT
subtract(left HUGEINT) → HUGEINT
subtract(left HUGEINT, right HUGEINT) → HUGEINT
subtract(left FLOAT) → FLOAT
subtract(left FLOAT, right FLOAT) → FLOAT
subtract(left DOUBLE) → DOUBLE
subtract(left DOUBLE, right DOUBLE) → DOUBLE
subtract(left DECIMAL) → DECIMAL
subtract(left DECIMAL, right DECIMAL) → DECIMAL
subtract(left UTINYINT) → UTINYINT
subtract(left UTINYINT, right UTINYINT) → UTINYINT
subtract(left USMALLINT) → USMALLINT
subtract(left USMALLINT, right USMALLINT) → USMALLINT
subtract(left UINTEGER) → UINTEGER
subtract(left UINTEGER, right UINTEGER) → UINTEGER
subtract(left UBIGINT) → UBIGINT
subtract(left UBIGINT, right UBIGINT) → UBIGINT
subtract(left UHUGEINT) → UHUGEINT
subtract(left UHUGEINT, right UHUGEINT) → UHUGEINT
subtract(left INTERVAL) → INTERVAL
subtract(left BIGNUM, right BIGNUM) → BIGNUM
subtract(left BIGNUM) → BIGNUM
subtract(left DATE, right DATE) → BIGINT
subtract(left DATE, right INTEGER) → DATE
subtract(left DATE, right INTERVAL) → TIMESTAMP
subtract(left TIMESTAMP, right INTERVAL) → TIMESTAMP
subtract(left TIMESTAMP_S, right INTERVAL) → TIMESTAMP
subtract(left TIMESTAMP_MS, right INTERVAL) → TIMESTAMP
subtract(left TIMESTAMP_NS, right INTERVAL) → TIMESTAMP_NS
subtract(left TIMESTAMP WITH TIME ZONE, right INTERVAL) → TIMESTAMP WITH TIME ZONE
subtract(left TIME, right INTERVAL) → TIME
subtract(left TIME WITH TIME ZONE, right INTERVAL) → TIME WITH TIME ZONE
subtract(left INTERVAL, right INTERVAL) → INTERVAL
subtract(left TIMESTAMP, right TIMESTAMP) → INTERVAL
subtract(left TIMESTAMP WITH TIME ZONE, right TIMESTAMP WITH TIME ZONE) → INTERVAL
```


## tan

```text
tan(x DOUBLE) → DOUBLE
```

Computes the tan of x

```sql
SELECT tan(90);
```

```text
-1.995200412208242
```

## tanh

```text
tanh(x DOUBLE) → DOUBLE
```

Computes the hyperbolic tan of x

```sql
SELECT tanh(1);
```

```text
0.7615941559557649
```

## trunc

```text
trunc(x DOUBLE) → DOUBLE
trunc(x DOUBLE, precision INTEGER) → DOUBLE
```

Truncates the number

```sql
SELECT trunc(17.4);
```

```text
17.0
```

## xor

```text
xor(left BIT, right BIT) → BIT
xor(left TINYINT, right TINYINT) → TINYINT
xor(left SMALLINT, right SMALLINT) → SMALLINT
xor(left INTEGER, right INTEGER) → INTEGER
xor(left BIGINT, right BIGINT) → BIGINT
xor(left HUGEINT, right HUGEINT) → HUGEINT
xor(left UTINYINT, right UTINYINT) → UTINYINT
xor(left USMALLINT, right USMALLINT) → USMALLINT
xor(left UINTEGER, right UINTEGER) → UINTEGER
xor(left UBIGINT, right UBIGINT) → UBIGINT
xor(left UHUGEINT, right UHUGEINT) → UHUGEINT
```

Bitwise XOR

```sql
SELECT xor(17, 5);
```

```text
20
```

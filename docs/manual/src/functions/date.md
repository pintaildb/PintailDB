# Date and time functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on DATE, TIME, TIMESTAMP and INTERVAL values. The result of each example is shown under it.

| Function | Description |
|---|---|
| [`age`](#age) | Subtract arguments, resulting in the time difference between the two timestamps |
| [`ago`](#ago) | Returns the current timestamp minus the interval `i`. |
| [`century`](#century) | Extract the century component from a date or timestamp |
| [`current_date`](#current_date) | Returns the current date, in the time zone of the session. |
| [`current_timestamp`](#current_timestamp) | Returns the current timestamp with time zone; the same as `get_current_timestamp()`. |
| [`date_add`](#date_add) | Adds `interval` to `date`, the same as `date + interval`. |
| [`date_diff`](#date_diff) | The number of partition boundaries between the timestamps |
| [`date_part`](#date_part) | Get subfield (equivalent to extract) |
| [`date_sub`](#date_sub) | The number of complete partitions between the timestamps |
| [`date_trunc`](#date_trunc) | Truncate to specified precision |
| [`day`](#day) | Extract the day component from a date or timestamp |
| [`dayname`](#dayname) | The (English) name of the weekday |
| [`dayofmonth`](#dayofmonth) | Extract the dayofmonth component from a date or timestamp |
| [`dayofweek`](#dayofweek) | Extract the dayofweek component from a date or timestamp |
| [`dayofyear`](#dayofyear) | Extract the dayofyear component from a date or timestamp |
| [`days_in_month`](#days_in_month) | Returns the number of days in the month of `date`. |
| [`decade`](#decade) | Extract the decade component from a date or timestamp |
| [`epoch`](#epoch) | Extract the epoch component from a temporal type |
| [`epoch_ms`](#epoch_ms) | Extract the epoch component in milliseconds from a temporal type |
| [`epoch_ns`](#epoch_ns) | Extract the epoch component in nanoseconds from a temporal type |
| [`epoch_us`](#epoch_us) | Extract the epoch component in microseconds from a temporal type |
| [`era`](#era) | Extract the era component from a date or timestamp |
| [`get_current_timestamp`](#get_current_timestamp) | Returns the current timestamp |
| [`hour`](#hour) | Extract the hour component from a date or timestamp |
| [`isodow`](#isodow) | Extract the isodow component from a date or timestamp |
| [`isoyear`](#isoyear) | Extract the isoyear component from a date or timestamp |
| [`julian`](#julian) | Extract the Julian Day number from a date or timestamp |
| [`last_day`](#last_day) | Returns the last day of the month |
| [`make_date`](#make_date) | The date for the given parts. |
| [`make_time`](#make_time) | The time for the given parts |
| [`make_timestamp`](#make_timestamp) | The timestamp for the given parts |
| [`make_timestamp_ms`](#make_timestamp_ms) | The timestamp for the given microseconds since the epoch |
| [`make_timestamp_ns`](#make_timestamp_ns) | The timestamp for the given nanoseconds since epoch |
| [`microsecond`](#microsecond) | Extract the microsecond component from a date or timestamp |
| [`millennium`](#millennium) | Extract the millennium component from a date or timestamp |
| [`millisecond`](#millisecond) | Extract the millisecond component from a date or timestamp |
| [`minute`](#minute) | Extract the minute component from a date or timestamp |
| [`month`](#month) | Extract the month component from a date or timestamp |
| [`monthname`](#monthname) | The (English) name of the month |
| [`nanosecond`](#nanosecond) | Extract the nanosecond component from a date or timestamp |
| [`normalized_interval`](#normalized_interval) | Normalizes an INTERVAL to an equivalent interval |
| [`quarter`](#quarter) | Extract the quarter component from a date or timestamp |
| [`second`](#second) | Extract the second component from a date or timestamp |
| [`strftime`](#strftime) | Converts a `date` to a string according to the format string. |
| [`strptime`](#strptime) | Converts the `string` text to timestamp according to the format string. |
| [`time_bucket`](#time_bucket) | Truncate TIMESTAMPTZ by the specified interval bucket_width. |
| [`timetz_byte_comparable`](#timetz_byte_comparable) | Converts a TIME WITH TIME ZONE to an integer sort key |
| [`timezone`](#timezone) | Extract the timezone component from a date or timestamp |
| [`timezone_hour`](#timezone_hour) | Extract the timezone_hour component from a date or timestamp |
| [`timezone_minute`](#timezone_minute) | Extract the timezone_minute component from a date or timestamp |
| [`to_centuries`](#to_centuries) | Construct a century interval |
| [`to_days`](#to_days) | Construct a day interval |
| [`to_decades`](#to_decades) | Construct a decade interval |
| [`to_hours`](#to_hours) | Construct a hour interval |
| [`to_microseconds`](#to_microseconds) | Construct a microsecond interval |
| [`to_millennia`](#to_millennia) | Construct a millenium interval |
| [`to_milliseconds`](#to_milliseconds) | Construct a millisecond interval |
| [`to_minutes`](#to_minutes) | Construct a minute interval |
| [`to_months`](#to_months) | Construct a month interval |
| [`to_quarters`](#to_quarters) | Construct a quarter interval |
| [`to_seconds`](#to_seconds) | Construct a second interval |
| [`to_timestamp`](#to_timestamp) | Converts secs since epoch to a timestamp with time zone |
| [`to_weeks`](#to_weeks) | Construct a week interval |
| [`to_years`](#to_years) | Construct a year interval |
| [`try_strptime`](#try_strptime) | Converts the `string` text to timestamp according to the format string. |
| [`week`](#week) | Extract the week component from a date or timestamp |
| [`weekday`](#weekday) | Extract the weekday component from a date or timestamp |
| [`weekofyear`](#weekofyear) | Extract the weekofyear component from a date or timestamp |
| [`year`](#year) | Extract the year component from a date or timestamp |
| [`yearweek`](#yearweek) | Extract the yearweek component from a date or timestamp |

## age

```text
age(timestamp1 TIMESTAMP, timestamp2 TIMESTAMP) → INTERVAL
age(timestamp1 TIMESTAMP) → INTERVAL
age(timestamp1 TIMESTAMP WITH TIME ZONE, timestamp2 TIMESTAMP WITH TIME ZONE) → INTERVAL
```

Subtract arguments, resulting in the time difference between the two timestamps

```sql
SELECT age(TIMESTAMP '2001-04-10', TIMESTAMP '1992-09-20');
```

```text
8 years 6 months 20 days
```

## ago

```text
ago(i)
```

Returns the current timestamp minus the interval `i`. A string such as '2 days' is cast to an interval.

```sql
SELECT ago(INTERVAL '1 hour');
```

```text,no-check
2026-12-09 03:15:42.80329+00
```

```sql
SELECT ago('2 days');
```

```text,no-check
2026-12-07 04:15:42.810844+00
```

## century

```text
century(ts DATE) → BIGINT
century(ts TIMESTAMP) → BIGINT
century(ts TIMESTAMP WITH TIME ZONE) → BIGINT
century(ts INTERVAL) → BIGINT
```

Extract the century component from a date or timestamp

```sql
SELECT century(timestamp '2021-08-03 11:59:44.123456');
```

```text
21
```

## current_date

```text
current_date() → DATE
```

Returns the current date, in the time zone of the session. It stays the same for the whole transaction.

Also: `today`.

```sql
SELECT current_date;
```

```text,no-check
2026-12-09
```

## current_timestamp

```text
current_timestamp() → TIMESTAMP WITH TIME ZONE
```

Returns the current timestamp with time zone; the same as `get_current_timestamp()`. It stays the same for the whole transaction.

```sql
SELECT current_timestamp;
```

```text,no-check
2026-12-09 04:15:44.245825+00
```

## date_add

```text
date_add(date, interval)
```

Adds `interval` to `date`, the same as `date + interval`. A `DATE` plus an interval gives a `TIMESTAMP`.

```sql
SELECT date_add(DATE '1992-03-22', INTERVAL 5 DAY);
```

```text,no-check
1992-03-27 00:00:00
```

```sql
SELECT date_add(TIMESTAMP '1992-03-22 01:02:03', INTERVAL '1 month');
```

```text,no-check
1992-04-22 01:02:03
```

## date_diff

```text
date_diff(part VARCHAR, startdate DATE, enddate DATE) → BIGINT
date_diff(part VARCHAR, startdate TIMESTAMP, enddate TIMESTAMP) → BIGINT
date_diff(part VARCHAR, startdate TIMESTAMP WITH TIME ZONE, enddate TIMESTAMP WITH TIME ZONE) → BIGINT
date_diff(part VARCHAR, startdate TIME, enddate TIME) → BIGINT
```

The number of partition boundaries between the timestamps

Also: `datediff`.

```sql
SELECT date_diff('hour', TIMESTAMPTZ '1992-09-30 23:59:59', TIMESTAMPTZ '1992-10-01 01:58:00');
```

```text
2
```

## date_part

```text
date_part(part_list VARCHAR[], ts TIMESTAMP) → STRUCT
date_part(part_list VARCHAR[], ts DATE) → STRUCT
date_part(part VARCHAR, ts TIMESTAMPTZ_NS) → DOUBLE
date_part(part_list VARCHAR[], ts INTERVAL) → STRUCT
date_part(part_list VARCHAR[], ts TIME) → STRUCT
date_part(part VARCHAR, ts TIMESTAMP WITH TIME ZONE) → DOUBLE
date_part(part_list VARCHAR[], ts TIMESTAMPTZ_NS) → STRUCT
date_part(part_list VARCHAR[], ts TIMESTAMP WITH TIME ZONE) → STRUCT
date_part(part VARCHAR, ts TIME_NS) → DOUBLE
date_part(part VARCHAR, ts TIME WITH TIME ZONE) → DOUBLE
date_part(part VARCHAR, ts TIMESTAMP_NS) → DOUBLE
date_part(part VARCHAR, ts TIMESTAMP) → DOUBLE
date_part(part VARCHAR, ts TIME) → DOUBLE
date_part(part VARCHAR, ts INTERVAL) → DOUBLE
date_part(part VARCHAR, ts DATE) → DOUBLE
date_part(part_list VARCHAR[], ts TIME_NS) → STRUCT
date_part(part_list VARCHAR[], ts TIME WITH TIME ZONE) → STRUCT
date_part(part_list VARCHAR[], ts TIMESTAMP_NS) → STRUCT
```

Get subfield (equivalent to extract)

Also: `datepart`.

```sql
SELECT date_part('minute', TIMESTAMP '1992-09-20 20:38:40');
```

```text,no-check
38
```

## date_sub

```text
date_sub(part VARCHAR, startdate DATE, enddate DATE) → BIGINT
date_sub(part VARCHAR, startdate TIMESTAMP, enddate TIMESTAMP) → BIGINT
date_sub(part VARCHAR, startdate TIMESTAMP WITH TIME ZONE, enddate TIMESTAMP WITH TIME ZONE) → BIGINT
date_sub(part VARCHAR, startdate TIME, enddate TIME) → BIGINT
```

The number of complete partitions between the timestamps

Also: `datesub`.

```sql
SELECT date_sub('hour', TIMESTAMPTZ '1992-09-30 23:59:59', TIMESTAMPTZ '1992-10-01 01:58:00');
```

```text
1
```

## date_trunc

```text
date_trunc(part VARCHAR, timestamp TIMESTAMP WITH TIME ZONE) → TIMESTAMP WITH TIME ZONE
date_trunc(part VARCHAR, timestamp DATE) → TIMESTAMP
date_trunc(part VARCHAR, timestamp INTERVAL) → INTERVAL
date_trunc(part VARCHAR, timestamp TIMESTAMP) → TIMESTAMP
date_trunc(part VARCHAR, timestamp TIMESTAMPTZ_NS) → TIMESTAMP WITH TIME ZONE
```

Truncate to specified precision

Also: `datetrunc`.

```sql
SELECT date_trunc('hour', TIMESTAMPTZ '1992-09-20 20:38:40');
```

```text,no-check
1992-09-20 20:00:00+00
```

## day

```text
day(ts DATE) → BIGINT
day(ts TIMESTAMP) → BIGINT
day(ts TIMESTAMP WITH TIME ZONE) → BIGINT
day(ts INTERVAL) → BIGINT
```

Extract the day component from a date or timestamp

```sql
SELECT day(timestamp '2021-08-03 11:59:44.123456');
```

```text
3
```

## dayname

```text
dayname(ts DATE) → VARCHAR
dayname(ts TIMESTAMP) → VARCHAR
dayname(ts TIMESTAMP WITH TIME ZONE) → VARCHAR
```

The (English) name of the weekday

```sql
SELECT dayname(TIMESTAMP '1992-03-22');
```

```text
Sunday
```

## dayofmonth

```text
dayofmonth(ts DATE) → BIGINT
dayofmonth(ts TIMESTAMP) → BIGINT
dayofmonth(ts TIMESTAMP WITH TIME ZONE) → BIGINT
dayofmonth(ts INTERVAL) → BIGINT
```

Extract the dayofmonth component from a date or timestamp

```sql
SELECT dayofmonth(timestamp '2021-08-03 11:59:44.123456');
```

```text
3
```

## dayofweek

```text
dayofweek(ts DATE) → BIGINT
dayofweek(ts TIMESTAMP) → BIGINT
dayofweek(ts TIMESTAMP WITH TIME ZONE) → BIGINT
dayofweek(ts INTERVAL) → BIGINT
```

Extract the dayofweek component from a date or timestamp

```sql
SELECT dayofweek(timestamp '2021-08-03 11:59:44.123456');
```

```text
2
```

## dayofyear

```text
dayofyear(ts DATE) → BIGINT
dayofyear(ts TIMESTAMP) → BIGINT
dayofyear(ts TIMESTAMP WITH TIME ZONE) → BIGINT
dayofyear(ts INTERVAL) → BIGINT
```

Extract the dayofyear component from a date or timestamp

```sql
SELECT dayofyear(timestamp '2021-08-03 11:59:44.123456');
```

```text
215
```

## days_in_month

```text
days_in_month(date)
```

Returns the number of days in the month of `date`.

```sql
SELECT days_in_month(DATE '2024-02-10');
```

```text,no-check
29
```

```sql
SELECT days_in_month(TIMESTAMP '2024-04-15 10:00:00');
```

```text,no-check
30
```

## decade

```text
decade(ts DATE) → BIGINT
decade(ts TIMESTAMP) → BIGINT
decade(ts TIMESTAMP WITH TIME ZONE) → BIGINT
decade(ts INTERVAL) → BIGINT
```

Extract the decade component from a date or timestamp

```sql
SELECT decade(timestamp '2021-08-03 11:59:44.123456');
```

```text
202
```

## epoch

```text
epoch(temporal DATE) → DOUBLE
epoch(temporal TIMESTAMP) → DOUBLE
epoch(temporal TIMESTAMP WITH TIME ZONE) → DOUBLE
epoch(temporal TIME) → DOUBLE
epoch(temporal TIME WITH TIME ZONE) → DOUBLE
epoch(temporal INTERVAL) → DOUBLE
epoch(temporal TIMESTAMP_NS) → DOUBLE
epoch(temporal TIME_NS) → DOUBLE
```

Extract the epoch component from a temporal type

```sql
SELECT epoch(timestamp '2021-08-03 11:59:44.123456');
```

```text
1627991984.123456
```

## epoch_ms

```text
epoch_ms(temporal DATE) → BIGINT
epoch_ms(temporal TIMESTAMP) → BIGINT
epoch_ms(temporal TIMESTAMP WITH TIME ZONE) → BIGINT
epoch_ms(temporal TIMESTAMP_NS) → BIGINT
epoch_ms(temporal BIGINT) → TIMESTAMP
epoch_ms(temporal INTERVAL) → BIGINT
epoch_ms(temporal TIME) → BIGINT
epoch_ms(temporal TIME_NS) → BIGINT
epoch_ms(temporal TIME WITH TIME ZONE) → BIGINT
```

Extract the epoch component in milliseconds from a temporal type

```sql
SELECT epoch_ms(timestamp '2021-08-03 11:59:44.123456');
```

```text
1627991984123
```

## epoch_ns

```text
epoch_ns(temporal DATE) → BIGINT
epoch_ns(temporal TIMESTAMP) → BIGINT
epoch_ns(temporal TIMESTAMP WITH TIME ZONE) → BIGINT
epoch_ns(temporal TIMESTAMP_NS) → BIGINT
epoch_ns(temporal TIMESTAMPTZ_NS) → BIGINT
epoch_ns(temporal INTERVAL) → BIGINT
epoch_ns(temporal TIME) → BIGINT
epoch_ns(temporal TIME_NS) → BIGINT
epoch_ns(temporal TIME WITH TIME ZONE) → BIGINT
```

Extract the epoch component in nanoseconds from a temporal type

```sql
SELECT epoch_ns(timestamp '2021-08-03 11:59:44.123456');
```

```text
1627991984123456000
```

## epoch_us

```text
epoch_us(temporal DATE) → BIGINT
epoch_us(temporal TIMESTAMP) → BIGINT
epoch_us(temporal TIMESTAMP WITH TIME ZONE) → BIGINT
epoch_us(temporal TIMESTAMP_NS) → BIGINT
epoch_us(temporal INTERVAL) → BIGINT
epoch_us(temporal TIME) → BIGINT
epoch_us(temporal TIME_NS) → BIGINT
epoch_us(temporal TIME WITH TIME ZONE) → BIGINT
```

Extract the epoch component in microseconds from a temporal type

```sql
SELECT epoch_us(timestamp '2021-08-03 11:59:44.123456');
```

```text
1627991984123456
```

## era

```text
era(ts DATE) → BIGINT
era(ts TIMESTAMP) → BIGINT
era(ts TIMESTAMP WITH TIME ZONE) → BIGINT
era(ts INTERVAL) → BIGINT
```

Extract the era component from a date or timestamp

```sql
SELECT era(timestamp '2021-08-03 11:59:44.123456');
```

```text
1
```

## get_current_timestamp

```text
get_current_timestamp() → TIMESTAMP WITH TIME ZONE
```

Returns the current timestamp

Also: `now`, `transaction_timestamp`.

```sql
SELECT get_current_timestamp();
```

```text,no-check
2026-12-09 04:15:46.785406+00
```

## hour

```text
hour(ts DATE) → BIGINT
hour(ts TIMESTAMP) → BIGINT
hour(ts TIMESTAMP WITH TIME ZONE) → BIGINT
hour(ts TIME) → BIGINT
hour(ts TIME WITH TIME ZONE) → BIGINT
hour(ts INTERVAL) → BIGINT
hour(ts TIMESTAMP_NS) → BIGINT
hour(ts TIME_NS) → BIGINT
```

Extract the hour component from a date or timestamp

```sql
SELECT hour(timestamp '2021-08-03 11:59:44.123456');
```

```text
11
```

## isodow

```text
isodow(ts DATE) → BIGINT
isodow(ts TIMESTAMP) → BIGINT
isodow(ts TIMESTAMP WITH TIME ZONE) → BIGINT
isodow(ts INTERVAL) → BIGINT
```

Extract the isodow component from a date or timestamp

```sql
SELECT isodow(timestamp '2021-08-03 11:59:44.123456');
```

```text
2
```

## isoyear

```text
isoyear(ts DATE) → BIGINT
isoyear(ts TIMESTAMP) → BIGINT
isoyear(ts TIMESTAMP WITH TIME ZONE) → BIGINT
isoyear(ts INTERVAL) → BIGINT
```

Extract the isoyear component from a date or timestamp

```sql
SELECT isoyear(timestamp '2021-08-03 11:59:44.123456');
```

```text
2021
```

## julian

```text
julian(ts DATE) → DOUBLE
julian(ts TIMESTAMP) → DOUBLE
julian(ts TIMESTAMP WITH TIME ZONE) → DOUBLE
julian(ts INTERVAL) → DOUBLE
```

Extract the Julian Day number from a date or timestamp

```sql
SELECT julian(timestamp '2006-01-01 12:00');
```

```text
2453737.5
```

## last_day

```text
last_day(ts DATE) → DATE
last_day(ts TIMESTAMP) → DATE
last_day(ts TIMESTAMP WITH TIME ZONE) → DATE
```

Returns the last day of the month

```sql
SELECT last_day(TIMESTAMP '1992-03-22 01:02:03.1234');
```

```text
1992-03-31
```

## make_date

```text
make_date(year BIGINT, month BIGINT, day BIGINT) → DATE
make_date(INTEGER) → DATE
make_date(date-struct STRUCT("year" BIGINT, "month" BIGINT, "day" BIGINT)) → DATE
```

- `make_date(year BIGINT, month BIGINT, day BIGINT) → DATE`: The date for the given parts.
- `make_date(date-struct STRUCT("year" BIGINT, "month" BIGINT, "day" BIGINT)) → DATE`: The date for the given struct.

```sql
SELECT make_date(1992, 9, 20);
```

```text
1992-09-20
```

```sql
SELECT make_date({'year': 2024, 'month': 11, 'day': 14});
```

```text
2024-11-14
```

## make_time

```text
make_time(hour BIGINT, minute BIGINT, seconds DOUBLE) → TIME
```

The time for the given parts

```sql
SELECT make_time(13, 34, 27.123456);
```

```text
13:34:27.123456
```

## make_timestamp

```text
make_timestamp(year BIGINT, month BIGINT, day BIGINT, hour BIGINT, minute BIGINT, seconds DOUBLE) → TIMESTAMP
make_timestamp(year BIGINT) → TIMESTAMP
```

The timestamp for the given parts

```sql
SELECT make_timestamp(1992, 9, 20, 13, 34, 27.123456);
```

```text
1992-09-20 13:34:27.123456
```

## make_timestamp_ms

```text
make_timestamp_ms(nanos BIGINT) → TIMESTAMP
```

The timestamp for the given microseconds since the epoch

```sql
SELECT make_timestamp_ms(1732117793000000);
```

```text
56858-08-17 15:23:20
```

## make_timestamp_ns

```text
make_timestamp_ns(nanos BIGINT) → TIMESTAMP_NS
```

The timestamp for the given nanoseconds since epoch

```sql
SELECT make_timestamp_ns(1732117793000000000);
```

```text
2024-11-20 15:49:53
```

## microsecond

```text
microsecond(ts DATE) → BIGINT
microsecond(ts TIMESTAMP) → BIGINT
microsecond(ts TIMESTAMP WITH TIME ZONE) → BIGINT
microsecond(ts TIME) → BIGINT
microsecond(ts TIME WITH TIME ZONE) → BIGINT
microsecond(ts INTERVAL) → BIGINT
microsecond(ts TIMESTAMP_NS) → BIGINT
microsecond(ts TIME_NS) → BIGINT
```

Extract the microsecond component from a date or timestamp

```sql
SELECT microsecond(timestamp '2021-08-03 11:59:44.123456');
```

```text
44123456
```

## millennium

```text
millennium(ts DATE) → BIGINT
millennium(ts TIMESTAMP) → BIGINT
millennium(ts TIMESTAMP WITH TIME ZONE) → BIGINT
millennium(ts INTERVAL) → BIGINT
```

Extract the millennium component from a date or timestamp

```sql
SELECT millennium(timestamp '2021-08-03 11:59:44.123456');
```

```text
3
```

## millisecond

```text
millisecond(ts DATE) → BIGINT
millisecond(ts TIMESTAMP) → BIGINT
millisecond(ts TIMESTAMP WITH TIME ZONE) → BIGINT
millisecond(ts TIME) → BIGINT
millisecond(ts TIME WITH TIME ZONE) → BIGINT
millisecond(ts INTERVAL) → BIGINT
millisecond(ts TIMESTAMP_NS) → BIGINT
millisecond(ts TIME_NS) → BIGINT
```

Extract the millisecond component from a date or timestamp

```sql
SELECT millisecond(timestamp '2021-08-03 11:59:44.123456');
```

```text
44123
```

## minute

```text
minute(ts DATE) → BIGINT
minute(ts TIMESTAMP) → BIGINT
minute(ts TIMESTAMP WITH TIME ZONE) → BIGINT
minute(ts TIME) → BIGINT
minute(ts TIME WITH TIME ZONE) → BIGINT
minute(ts INTERVAL) → BIGINT
minute(ts TIMESTAMP_NS) → BIGINT
minute(ts TIME_NS) → BIGINT
```

Extract the minute component from a date or timestamp

```sql
SELECT minute(timestamp '2021-08-03 11:59:44.123456');
```

```text
59
```

## month

```text
month(ts DATE) → BIGINT
month(ts TIMESTAMP) → BIGINT
month(ts TIMESTAMP WITH TIME ZONE) → BIGINT
month(ts INTERVAL) → BIGINT
```

Extract the month component from a date or timestamp

```sql
SELECT month(timestamp '2021-08-03 11:59:44.123456');
```

```text
8
```

## monthname

```text
monthname(ts DATE) → VARCHAR
monthname(ts TIMESTAMP) → VARCHAR
monthname(ts TIMESTAMP WITH TIME ZONE) → VARCHAR
```

The (English) name of the month

```sql
SELECT monthname(TIMESTAMP '1992-09-20');
```

```text
September
```

## nanosecond

```text
nanosecond(tsns DATE) → BIGINT
nanosecond(tsns TIMESTAMP) → BIGINT
nanosecond(tsns TIMESTAMP WITH TIME ZONE) → BIGINT
nanosecond(tsns TIME) → BIGINT
nanosecond(tsns TIME WITH TIME ZONE) → BIGINT
nanosecond(tsns INTERVAL) → BIGINT
nanosecond(tsns TIMESTAMP_NS) → BIGINT
nanosecond(tsns TIME_NS) → BIGINT
```

Extract the nanosecond component from a date or timestamp

```sql
SELECT nanosecond(timestamp_ns '2021-08-03 11:59:44.123456789');
```

```text
44123456789
```

## normalized_interval

```text
normalized_interval(interval INTERVAL) → INTERVAL
```

Normalizes an INTERVAL to an equivalent interval

```sql
SELECT normalized_interval(INTERVAL '30 days');
```

```text
1 month
```

## quarter

```text
quarter(ts DATE) → BIGINT
quarter(ts TIMESTAMP) → BIGINT
quarter(ts TIMESTAMP WITH TIME ZONE) → BIGINT
quarter(ts INTERVAL) → BIGINT
```

Extract the quarter component from a date or timestamp

```sql
SELECT quarter(timestamp '2021-08-03 11:59:44.123456');
```

```text
3
```

## second

```text
second(ts DATE) → BIGINT
second(ts TIMESTAMP) → BIGINT
second(ts TIMESTAMP WITH TIME ZONE) → BIGINT
second(ts TIME) → BIGINT
second(ts TIME WITH TIME ZONE) → BIGINT
second(ts INTERVAL) → BIGINT
second(ts TIMESTAMP_NS) → BIGINT
second(ts TIME_NS) → BIGINT
```

Extract the second component from a date or timestamp

```sql
SELECT second(timestamp '2021-08-03 11:59:44.123456');
```

```text
44
```

## strftime

```text
strftime(data DATE, format VARCHAR) → VARCHAR
strftime(data VARCHAR, format DATE) → VARCHAR
strftime(data TIMESTAMP, format VARCHAR) → VARCHAR
strftime(data VARCHAR, format TIMESTAMP) → VARCHAR
strftime(data TIMESTAMP_NS, format VARCHAR) → VARCHAR
strftime(data VARCHAR, format TIMESTAMP_NS) → VARCHAR
strftime(data TIMESTAMP WITH TIME ZONE, format VARCHAR) → VARCHAR
strftime(data VARCHAR, format TIMESTAMP WITH TIME ZONE) → VARCHAR
```

Converts a `date` to a string according to the format string.

```sql
SELECT strftime(date '1992-01-01', '%a, %-d %B %Y');
```

```text
Wed, 1 January 1992
```

## strptime

```text
strptime(text VARCHAR, format VARCHAR) → TIMESTAMP
strptime(text VARCHAR, format-list VARCHAR[]) → TIMESTAMP
```

- `strptime(text VARCHAR, format VARCHAR) → TIMESTAMP`: Converts the `string` text to timestamp according to the format string. Throws an error on failure. To return `NULL` on failure, use try_strptime.
- `strptime(text VARCHAR, format-list VARCHAR[]) → TIMESTAMP`: Converts the `string` text to timestamp applying the format strings in the list until one succeeds. Throws an error on failure. To return `NULL` on failure, use try_strptime.

```sql
SELECT strptime('Wed, 1 January 1992 - 08:38:40 PM', '%a, %-d %B %Y - %I:%M:%S %p');
```

```text
1992-01-01 20:38:40
```

```sql
SELECT strptime('4/15/2023 10:56:00', ['%d/%m/%Y %H:%M:%S', '%m/%d/%Y %H:%M:%S']);
```

```text
2023-04-15 10:56:00
```

## time_bucket

```text
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMP WITH TIME ZONE, origin TIMESTAMP WITH TIME ZONE) → TIMESTAMP WITH TIME ZONE
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMPTZ_NS, timezone VARCHAR) → TIMESTAMP WITH TIME ZONE
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMP WITH TIME ZONE, offset INTERVAL) → TIMESTAMP WITH TIME ZONE
time_bucket(bucket_width INTERVAL, timestamp DATE, origin DATE) → DATE
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMP WITH TIME ZONE, timezone VARCHAR) → TIMESTAMP WITH TIME ZONE
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMPTZ_NS) → TIMESTAMP WITH TIME ZONE
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMPTZ_NS, offset INTERVAL) → TIMESTAMP WITH TIME ZONE
time_bucket(bucket_width INTERVAL, timestamp DATE, offset INTERVAL) → DATE
time_bucket(bucket_width INTERVAL, timestamp TIME, offset INTERVAL) → TIME
time_bucket(bucket_width INTERVAL, timestamp TIME, origin TIME) → TIME
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMP) → TIMESTAMP
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMP, offset INTERVAL) → TIMESTAMP
time_bucket(bucket_width INTERVAL, timestamp TIME) → TIME
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMP, origin TIMESTAMP) → TIMESTAMP
time_bucket(bucket_width INTERVAL, timestamp DATE) → DATE
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMPTZ_NS, origin TIMESTAMP WITH TIME ZONE) → TIMESTAMP WITH TIME ZONE
time_bucket(bucket_width INTERVAL, timestamp TIMESTAMP WITH TIME ZONE) → TIMESTAMP WITH TIME ZONE
```

Truncate TIMESTAMPTZ by the specified interval bucket_width. Buckets are aligned relative to origin TIMESTAMPTZ. The origin defaults to 2000-01-03 00:00:00+00 for buckets that do not include a month or year interval, and to 2000-01-01 00:00:00+00 for month and year buckets

```sql
SELECT time_bucket(INTERVAL '2 weeks', TIMESTAMP '1992-04-20 15:26:00-07', TIMESTAMP '1992-04-01 00:00:00-07');
```

```text,no-check
1992-04-15 00:00:00
```

## timetz_byte_comparable

```text
timetz_byte_comparable(time_tz TIME WITH TIME ZONE) → UBIGINT
```

Converts a TIME WITH TIME ZONE to an integer sort key

```sql
SELECT timetz_byte_comparable('18:18:16.21-07:00'::TIMETZ);
```

```text
2494691656335442799
```

## timezone

```text
timezone(ts DATE) → BIGINT
timezone(ts TIMESTAMP) → BIGINT
timezone(ts TIMESTAMP WITH TIME ZONE) → BIGINT
timezone(ts TIME) → BIGINT
timezone(ts TIME WITH TIME ZONE) → BIGINT
timezone(ts INTERVAL) → BIGINT
timezone(ts TIMESTAMP_NS) → BIGINT
timezone(ts TIME_NS) → BIGINT
timezone(ts INTERVAL, TIME WITH TIME ZONE) → TIME WITH TIME ZONE
```

Extract the timezone component from a date or timestamp

```sql
SELECT timezone(timestamp '2021-08-03 11:59:44.123456');
```

```text
0
```

## timezone_hour

```text
timezone_hour(ts DATE) → BIGINT
timezone_hour(ts TIMESTAMP) → BIGINT
timezone_hour(ts TIMESTAMP WITH TIME ZONE) → BIGINT
timezone_hour(ts TIME) → BIGINT
timezone_hour(ts TIME WITH TIME ZONE) → BIGINT
timezone_hour(ts INTERVAL) → BIGINT
timezone_hour(ts TIMESTAMP_NS) → BIGINT
timezone_hour(ts TIME_NS) → BIGINT
```

Extract the timezone_hour component from a date or timestamp

```sql
SELECT timezone_hour(timestamp '2021-08-03 11:59:44.123456');
```

```text
0
```

## timezone_minute

```text
timezone_minute(ts DATE) → BIGINT
timezone_minute(ts TIMESTAMP) → BIGINT
timezone_minute(ts TIMESTAMP WITH TIME ZONE) → BIGINT
timezone_minute(ts TIME) → BIGINT
timezone_minute(ts TIME WITH TIME ZONE) → BIGINT
timezone_minute(ts INTERVAL) → BIGINT
timezone_minute(ts TIMESTAMP_NS) → BIGINT
timezone_minute(ts TIME_NS) → BIGINT
```

Extract the timezone_minute component from a date or timestamp

```sql
SELECT timezone_minute(timestamp '2021-08-03 11:59:44.123456');
```

```text
0
```

## to_centuries

```text
to_centuries(integer INTEGER) → INTERVAL
to_centuries(integer BIGINT) → INTERVAL
```

Construct a century interval

```sql
SELECT to_centuries(5);
```

```text
500 years
```

## to_days

```text
to_days(integer INTEGER) → INTERVAL
to_days(integer BIGINT) → INTERVAL
```

Construct a day interval

```sql
SELECT to_days(5);
```

```text
5 days
```

## to_decades

```text
to_decades(integer INTEGER) → INTERVAL
to_decades(integer BIGINT) → INTERVAL
```

Construct a decade interval

```sql
SELECT to_decades(5);
```

```text
50 years
```

## to_hours

```text
to_hours(integer BIGINT) → INTERVAL
```

Construct a hour interval

```sql
SELECT to_hours(5);
```

```text
05:00:00
```

## to_microseconds

```text
to_microseconds(integer BIGINT) → INTERVAL
```

Construct a microsecond interval

```sql
SELECT to_microseconds(5);
```

```text
00:00:00.000005
```

## to_millennia

```text
to_millennia(integer INTEGER) → INTERVAL
to_millennia(integer BIGINT) → INTERVAL
```

Construct a millenium interval

```sql
SELECT to_millennia(1);
```

```text
1000 years
```

## to_milliseconds

```text
to_milliseconds(double DOUBLE) → INTERVAL
```

Construct a millisecond interval

```sql
SELECT to_milliseconds(5.5);
```

```text
00:00:00.0055
```

## to_minutes

```text
to_minutes(integer BIGINT) → INTERVAL
```

Construct a minute interval

```sql
SELECT to_minutes(5);
```

```text
00:05:00
```

## to_months

```text
to_months(integer INTEGER) → INTERVAL
to_months(integer BIGINT) → INTERVAL
```

Construct a month interval

```sql
SELECT to_months(5);
```

```text
5 months
```

## to_quarters

```text
to_quarters(integer INTEGER) → INTERVAL
to_quarters(integer BIGINT) → INTERVAL
```

Construct a quarter interval

```sql
SELECT to_quarters(5);
```

```text
1 year 3 months
```

## to_seconds

```text
to_seconds(double DOUBLE) → INTERVAL
```

Construct a second interval

```sql
SELECT to_seconds(5.5);
```

```text
00:00:05.5
```

## to_timestamp

```text
to_timestamp(sec DOUBLE) → TIMESTAMP WITH TIME ZONE
```

Converts secs since epoch to a timestamp with time zone

```sql
SELECT to_timestamp(1284352323.5);
```

```text
2010-09-13 04:32:03.5+00
```

## to_weeks

```text
to_weeks(integer INTEGER) → INTERVAL
to_weeks(integer BIGINT) → INTERVAL
```

Construct a week interval

```sql
SELECT to_weeks(5);
```

```text
35 days
```

## to_years

```text
to_years(integer INTEGER) → INTERVAL
to_years(integer BIGINT) → INTERVAL
```

Construct a year interval

```sql
SELECT to_years(5);
```

```text
5 years
```

## try_strptime

```text
try_strptime(text VARCHAR, format VARCHAR) → TIMESTAMP
try_strptime(text VARCHAR, format VARCHAR[]) → TIMESTAMP
```

Converts the `string` text to timestamp according to the format string. Returns `NULL` on failure.

```sql
SELECT try_strptime('Wed, 1 January 1992 - 08:38:40 PM', '%a, %-d %B %Y - %I:%M:%S %p');
```

```text
1992-01-01 20:38:40
```

## week

```text
week(ts DATE) → BIGINT
week(ts TIMESTAMP) → BIGINT
week(ts TIMESTAMP WITH TIME ZONE) → BIGINT
week(ts INTERVAL) → BIGINT
```

Extract the week component from a date or timestamp

```sql
SELECT week(timestamp '2021-08-03 11:59:44.123456');
```

```text
31
```

## weekday

```text
weekday(ts DATE) → BIGINT
weekday(ts TIMESTAMP) → BIGINT
weekday(ts TIMESTAMP WITH TIME ZONE) → BIGINT
weekday(ts INTERVAL) → BIGINT
```

Extract the weekday component from a date or timestamp

```sql
SELECT weekday(timestamp '2021-08-03 11:59:44.123456');
```

```text
2
```

## weekofyear

```text
weekofyear(ts DATE) → BIGINT
weekofyear(ts TIMESTAMP) → BIGINT
weekofyear(ts TIMESTAMP WITH TIME ZONE) → BIGINT
weekofyear(ts INTERVAL) → BIGINT
```

Extract the weekofyear component from a date or timestamp

```sql
SELECT weekofyear(timestamp '2021-08-03 11:59:44.123456');
```

```text
31
```

## year

```text
year(ts DATE) → BIGINT
year(ts TIMESTAMP) → BIGINT
year(ts TIMESTAMP WITH TIME ZONE) → BIGINT
year(ts INTERVAL) → BIGINT
```

Extract the year component from a date or timestamp

```sql
SELECT year(timestamp '2021-08-03 11:59:44.123456');
```

```text
2021
```

## yearweek

```text
yearweek(ts DATE) → BIGINT
yearweek(ts TIMESTAMP) → BIGINT
yearweek(ts TIMESTAMP WITH TIME ZONE) → BIGINT
yearweek(ts INTERVAL) → BIGINT
```

Extract the yearweek component from a date or timestamp

```sql
SELECT yearweek(timestamp '2021-08-03 11:59:44.123456');
```

```text
202131
```

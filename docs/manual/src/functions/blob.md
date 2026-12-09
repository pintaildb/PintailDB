# Blob functions

<!-- doccheck: sql .mode list -->
<!-- doccheck: sql .headers off -->

Functions on binary data (BLOB). The result of each example is shown under it.

| Function | Description |
|---|---|
| [`decode`](#decode) | Converts `blob` to `VARCHAR`. |
| [`encode`](#encode) | Converts the `string` to `BLOB`. |
| [`from_base64`](#from_base64) | Converts a base64 encoded `string` to a character string (`BLOB`). |
| [`to_base64`](#to_base64) | Converts a `blob` to a base64 encoded string. |

## decode

```text
decode(blob BLOB) → VARCHAR
decode(blob BLOB, error_option VARCHAR) → VARCHAR
```

Converts `blob` to `VARCHAR`. Invalid UTF-8 is handled based on the error behavior argument. Can be 'strict' (default, fail), 'replace' to replace invalid characters with '?', or 'ignore' to skip invalid characters.

```sql
SELECT decode('\xC3\xBC'::BLOB);
```

```text
ü
```

```sql
SELECT decode('\xA0'::BLOB, 'replace');
```

```text
?
```

```sql
SELECT decode('\xA0'::BLOB, 'ignore');
```

```text

```

## encode

```text
encode(string VARCHAR) → BLOB
```

Converts the `string` to `BLOB`. Converts UTF-8 characters into literal encoding.

```sql
SELECT encode('my_string_with_ü');
```

```text
my_string_with_\xC3\xBC
```

## from_base64

```text
from_base64(string VARCHAR) → BLOB
```

Converts a base64 encoded `string` to a character string (`BLOB`).

```sql
SELECT from_base64('QQ==');
```

```text
A
```

## to_base64

```text
to_base64(blob BLOB) → VARCHAR
```

Converts a `blob` to a base64 encoded string.

Also: `base64`.

```sql
SELECT to_base64('A'::BLOB);
```

```text
QQ==
```

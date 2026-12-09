# pintail-inet

The `INET` type for PintailDB: an IPv4 or IPv6 address with its prefix length, as in `'192.168.0.0/16'::INET`.
It adds the type with its casts to and from VARCHAR, the functions `host`, `family`, `netmask`, `network` and
`broadcast`, `+` and `-` with an integer to move an address, and the string functions `html_escape` and
`html_unescape`. `INET` is a STRUCT of three fields under that name, so it can be stored in a database file and
compared and sorted. `pintail-main` registers it on every new database when built with the `inet` feature.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `register`: adds the `INET` type, its casts, the scalar functions and the `+` / `-` overloads; `inet_type` is the type |
| `src/ipaddress.rs` | `IpAddress`: parsing and formatting IPv4 and IPv6 addresses with a prefix length, and the masks of its network (`IP_ADDRESS_V4`, `IP_ADDRESS_V6`, the default masks) |
| `src/functions.rs` | the casts and functions on the struct's typed fields: `InetText` (text to and from INET), `host`, `family`, `netmask`, `network`, `broadcast`, `add_function`, `subtract_function` |
| `src/escape.rs` | `html_escape` and `html_unescape` |
| `src/charref.rs` | `NAMED`: the table of HTML5 named character references (2,231 entries) that `html_unescape` decodes |

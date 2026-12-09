# pintail-encodings

`pintail-encodings` lets the CSV reader read files in the encodings it does not decode itself: Shift-JIS, GBK,
Big5, EUC-JP, KOI8-R, the Windows and IBM code pages, and the rest of ICU's conversion tables, with
`read_csv(..., encoding = '...')`. It also adds the table function `pintaildb_encodings()`, which lists every
encoding name the reader takes. It is a port of the C++ baseline's encodings extension (at commit 2d1447a; its
repository is listed in [`third_party/cpp-baseline/LINKS.md`](../../third_party/cpp-baseline/LINKS.md)). The
extension compiles one C++ map per ICU code page; here the same tables are data, packed into one zstd file and
unpacked on first use. The crate sits on `pintail-common` and `pintail-core` (the CSV reader's `ExternalEncodings`
hook and the user-function interfaces) and uses `zstd`. The only crate that uses it is
[`pintail-main`](../pintail-main/README.md), which registers it on every new database when its `encodings` feature
(on by default) is enabled.

## At a glance

| | |
|---|---|
| Lines of Rust | 2,402 (`find src -name '*.rs' \| xargs cat \| wc -l`), of which 2,058 are the generated `src/generated.rs` |
| Data | [`data/tables.zst`](data/tables.zst), about 260 KB packed and 6.8 MB unpacked: 692 distinct tables, reached by 1,348 names |
| Entry points | `register(&UserFunctions)`; for the reader, the `ExternalEncodings` implementation it installs |
| C++ it ports | the C++ baseline's encodings extension: `src/encodings_extension.cpp` and `src/generated_encoded_functions.cpp` (the generated maps under `src/generated/`) |

## Using it

```sql
-- a CSV file in Shift-JIS; the name is matched in any case
SELECT * FROM read_csv('names_sjis.csv', encoding = 'shift_jis');
SELECT * FROM read_csv('legacy.csv', encoding = 'windows-1251', header = true);
SELECT * FROM read_csv('mainframe.csv', encoding = 'cp037');

-- every name read_csv takes, with the longest byte sequence each decodes at once (max_input_bytes),
-- the most UTF-8 bytes it gives for one (max_output_bytes) and how many sequences it maps (map_size)
SELECT * FROM pintaildb_encodings() WHERE name ILIKE '%jis%';
```

The names are those the extension registers: ICU's names for each code page, plus Python's codec names as
aliases (`shift_jis`, `shiftjis`, `gbk`, `big5`, `euc-jp`, `koi8-r`, `windows-1252`, `cp1252`, ...).
`pintaildb_encodings()` lists them together with the reader's own three, `utf-8`, `latin-1` and `utf-16`
(1,351 rows), sorted by name. There are no settings.

## Layout

| File | What it holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `Table` (an unpacked table) and its `parse` and `decode`, the varint reader, the lazily filled table cache, the name lookup, the `ExternalEncodings` implementation, `pintaildb_encodings()`, `register`, and the unit tests |
| [`src/generated.rs`](src/generated.rs) | generated, do not edit: `UNPACKED_SIZE`, `TABLES` (offset, length, `max_input_bytes`, `max_output_bytes`, `map_size` of each table in the unpacked data) and `NAMES` (every name with its table's index, sorted without case) |
| [`data/tables.zst`](data/tables.zst) | the tables, one after the other, compressed as one zstd frame with a long window (related code pages are much alike, so this is about a tenth of compressing each on its own) |
| [`tools/generate.py`](tools/generate.py) | writes `data/tables.zst` and `src/generated.rs` from a checkout of the extension, reading its generated `src/generated/*_map.cpp` (so the tables, names and aliases are exactly the extension's) |

## Key types and APIs

- **`register(functions: &UserFunctions) -> Result<()>`** (`LoadInternal`): installs the encodings for the CSV
  reader with `pintail_core::execution::csv::register_external_encodings` (process-wide; only the first call
  takes effect) and adds `pintaildb_encodings()` to the database's functions. `pintail-main` calls it in
  `new_user_functions`.
- **`Encodings`** (private) implements `pintail_core::execution::csv::ExternalEncodings`:
  `decode(name, data) -> Option<Vec<u8>>` is the whole file as UTF-8, or `None` when no encoding has that name.
- **`Table`** (private): `single` (the character of each one-byte sequence), `lead` (the bytes that start a
  longer sequence) and `multi` (the 2-, 3- and 4-byte sequences as big-endian numbers, sorted, with their
  characters).

## How it works

1. `read_csv_file` in `pintail-core` reads the file, lower-cases the `encoding` option, and, unless it is one of
   the reader's own (`CORE_ENCODINGS`), asks the registered `ExternalEncodings` first. If that has no such name,
   the reader tries its own decoders (which also take `utf8` and `utf16`) or fails with
   `The CSV Reader does not support the encoding`.
2. `find` looks the name up in `NAMES` by binary search, comparing in ASCII lower case.
3. `table(index)` unpacks `data/tables.zst` and parses that table the first time it is asked for, and keeps it in
   a `OnceLock` per table.
4. A table, as `tools/generate.py` writes it, is four counts (sequences of 1, 2, 3 and 4 bytes), then each group's
   entries in byte order: the sequence less the one before it, and the code point less the one before it
   (zig-zag), each as a LEB128 varint.
5. `decode` (`GeneratedEncodedFunction::Decode`) walks the file: at each byte that can start a longer sequence it
   tries the longest sequence the table maps (no longer than what is left of the file) down to two bytes, then the
   single byte; a byte the table does not map is passed through unchanged, so the reader's UTF-8 check reports it
   as a file not in that encoding.

To regenerate the data (needs a checkout of the extension and a `zstd` binary):

```sh
python3 -I tools/generate.py <checkout of the encodings extension> [zstd binary]
```

## Status and gaps

From item 51a of [`docs/REMAINING_WORK.md`](../../docs/REMAINING_WORK.md):

- A file in one of these encodings is decoded whole, not a buffer at a time as the reader does latin-1 and
  utf-16, so a file larger than memory is not streamed.
- The C++ baseline's `test/sql/copy/csv/test_encodings.test_slow:21` expects `'Shift-JIS'` to be refused, which
  holds only without the extension; with it built in, `shift-jis` is one of its names.
- The error for an unknown encoding does not list the encodings there are, as the C++ baseline's does.

## Testing

Unit tests in `src/lib.rs`:

- `names_are_ascii_and_sorted_without_case`: `NAMES` is sorted the way `find` searches it, and lookups ignore case.
- `every_table_unpacks_with_its_size`: the data unpacks to `UNPACKED_SIZE`, and each table has `map_size` entries.
- `decodes_the_longest_sequence_and_passes_unmapped_bytes`: Shift-JIS and windows-1252 samples.
- `decodes_as_the_manifest_says`: with `PINTAIL_ENCODINGS_MANIFEST` set to a file of lines
  `name<TAB>input<TAB>expected output` (written by a reference decoder over the extension's own C++ maps), each
  input must decode to exactly the expected bytes. Without the variable it does nothing.

```sh
cargo test -p pintail-encodings --lib
PINTAIL_ENCODINGS_MANIFEST=/path/to/manifest.tsv cargo test -p pintail-encodings --lib decodes_as_the_manifest_says
```

`docs/REMAINING_WORK.md` (item 51a) records that the extension's 9 test files pass and that its 990 sample files
decode byte for byte as the extension does.

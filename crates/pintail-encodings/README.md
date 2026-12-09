# pintail-encodings

`pintail-encodings` lets the CSV reader decode files in encodings beyond its own UTF-8, Latin-1 and UTF-16:
Shift-JIS, GBK, Big5, EUC-JP, KOI8-R, the Windows and IBM code pages and the rest of ICU's conversion tables, used as
`read_csv(..., encoding = 'shift_jis')`. It also adds the table function `pintaildb_encodings()`, which lists every
encoding name the reader accepts. The conversion tables are data, packed in one zstd file and unpacked on first use.
`pintail-main` registers it on every new database when its `encodings` feature is on.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `register`: installs the `ExternalEncodings` hook for the CSV reader and adds `pintaildb_encodings()`; `Table::parse` / `decode`, the name lookup and the lazily filled table cache |
| `src/generated.rs` | generated, do not edit: `UNPACKED_SIZE`, `TABLES` (offset, length and sizes of each table) and `NAMES` (every encoding name with its table index) |
| `data/tables.zst` | the conversion tables, one after the other, compressed as one zstd frame |
| `tools/generate.py` | builds `data/tables.zst` and `src/generated.rs` from the ICU code-page maps of an encodings extension checkout |

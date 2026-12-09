# pintail-excel

`pintail-excel` reads and writes Excel workbooks (`.xlsx`) from SQL: the table function `read_xlsx`, the copy
function `xlsx` (`COPY ... TO 'file.xlsx'` and `COPY t FROM 'file.xlsx'`), a replacement scan that reads a table
named like an `.xlsx` file, and the scalar functions `text` and `excel_text`, which format a number with an Excel
number format. It is a port of the C++ baseline's excel extension (at commit 253b166; its repository is listed in
[`third_party/cpp-baseline/LINKS.md`](../../third_party/cpp-baseline/LINKS.md)). It is written as an extension, on
the extension SDK [`pintail-extension`](../pintail-extension/README.md) and `pintail-common`: casts, files,
globbing and the keyword list come from the host through the extension ABI. It is used two ways, the same code
behind both: [`pintail-main`](../pintail-main/README.md) links it in and registers it on every new database through
the ABI when its `excel` feature (on by default) is enabled, and
[`extensions/excel`](../../extensions/excel/src/lib.rs) builds it as `excel.pintail_extension`, which `LOAD` takes
into a PintailDB built without that feature. Besides those it uses `flate2` (deflate), `quick-xml` (in place of the extension's
expat) and `unicode-normalization`.

## At a glance

| | |
|---|---|
| Lines of Rust | 11,031 (`find src -name '*.rs' \| xargs cat \| wc -l`), of which 7,409 are the number formatter in `src/numformat/` |
| Entry points | `init(&mut Extension)`, `entry()`, `read_xlsx_function()`, `numformat::{format_number, try_format_number}` |
| C++ it ports | the C++ baseline's excel extension: `src/excel/xlsx/read_xlsx.cpp`, `copy_xlsx.cpp`, `zip_file.cpp`, the headers under `src/excel/include/xlsx/` (parsers, appender, writer), `src/excel/excel_extension.cpp`, and `src/excel/numformat` (itself a port of Apache OpenOffice's number formatter) |

## Using it

```sql
-- the first sheet; the first row is taken as a header when it looks like one
SELECT * FROM read_xlsx('sales.xlsx');
-- a table named like an .xlsx file is read_xlsx of that file
SELECT count(*) FROM 'sales.xlsx';
-- a sheet by name, a range, no header, every column as VARCHAR
SELECT * FROM read_xlsx('sales.xlsx', sheet = 'Q2', range = 'B2:F100', header = false, all_varchar = true);

-- write a workbook (one sheet), then add a second sheet and rewrite the first
COPY (SELECT * FROM orders) TO 'orders.xlsx' (FORMAT xlsx, HEADER true);
COPY (SELECT 42 AS answer) TO 'orders.xlsx' (FORMAT xlsx, HEADER true, SHEET 'Second', MODE 'append');
COPY (SELECT 'new' AS v) TO 'orders.xlsx' (FORMAT xlsx, HEADER true, SHEET 'Sheet1', MODE 'replace');

-- read into an existing table: the cells are cast to the table's columns
COPY orders FROM 'orders.xlsx' (FORMAT xlsx, range 'A1:Z10');

-- a number in an Excel number format
SELECT text(1234567.897, '$#,##0');          -- $1,234,568
SELECT excel_text(1234567.897, '0.00E+00');  -- 1.23E+06
```

`read_xlsx(path, ...)` takes these named parameters (`ReadXLSX::ParseOptions`):

| Parameter | Type | What it does |
|---|---|---|
| `sheet` | VARCHAR | the sheet to read; by default the first sheet of the workbook. An unknown name fails with a "Did you mean" list |
| `header` | BOOLEAN | `true` takes the first row as names, `false` never does; unset, the header is sniffed |
| `all_varchar` | BOOLEAN | every column as VARCHAR instead of the type its first data row gives |
| `ignore_errors` | BOOLEAN | a cell that does not cast to its column's type becomes NULL instead of an error |
| `range` | VARCHAR | the cells to read, such as `A1:C10`; without it, the range is sniffed from the first row with data |
| `stop_at_empty` | BOOLEAN | stop at the first empty row (the default, except when `range` is given) |
| `empty_as_varchar` | BOOLEAN | an empty cell in the first data row makes a VARCHAR column instead of a DOUBLE one |
| `normalize_names` | BOOLEAN | column names in lower-case ASCII letters, digits and `_`, with `_` before a reserved word or a leading digit |

The path is globbed, and only the first file it matches is read. COPY TO takes `HEADER` (boolean, default false),
`SHEET` (default `Sheet1`), `SHEET_ROW_LIMIT` (an integer, by default the most rows a sheet holds) and `MODE`
(`'create'`, the default, `'append'` or `'replace'`); other options are ignored, as in the extension. `MODE 'append'`
adds a sheet (a sheet of the same name is an error) and writes a new file if there is none; `MODE 'replace'`
rewrites a sheet of that name and keeps the others. Both work on local files only.

## Layout

| File | What it holds | Ported from |
|---|---|---|
| [`src/lib.rs`](src/lib.rs) | `init` (what the extension registers), `entry` (its entry point, to link it in), `read_xlsx_function`, the replacement scan | `ReadXLSX::GetFunction`, `XLSXReplacementScan`, `WriteXLSX::Register`, `LoadInternal` |
| [`src/read.rs`](src/read.rs) | the bind of `read_xlsx` (options, sheet lookup, header and type sniffing, COPY FROM's column check) and its scan (`ReadRun`), column names, serial numbers to dates and times | `src/excel/xlsx/read_xlsx.cpp` |
| [`src/sheet.rs`](src/sheet.rs) | `SheetEvents` (the rows and cells of a sheet's `sheetData`), `sniff_range`, `sniff_header` | `parsers/worksheet_parser.hpp` |
| [`src/parsers.rs`](src/parsers.rs) | the workbook's sheets, relationships, cell styles and shared strings (`StringTable`) | `parsers/{workbook,relationship,stylesheet,shared_strings}_parser.hpp`, `string_table.hpp` |
| [`src/parts.rs`](src/parts.rs) | `CellPos`, `CellRange`, `CellType`, `Cell` (and the type a cell gives its column), `StyleSheet` | `xlsx_parts.hpp` |
| [`src/copy.rs`](src/copy.rs) | `WriteXlsx`, the copy function: COPY TO options, the sheet XML of inline strings, numbers and styled dates and times, the workbook parts | `src/excel/xlsx/copy_xlsx.cpp`, `xlsx_writer.hpp` |
| [`src/append.rs`](src/append.rs) | `Appender`: `MODE 'append'` and `'replace'`, which rebuild the archive, copying its other entries as they are stored and patching the workbook, relationships, content types and styles | `xlsx_appender.hpp`, `parsers/{workbook,styles}_append_parser.hpp` |
| [`src/zip.rs`](src/zip.rs) | `ZipArchive`: the central directory (with ZIP64), entries stored or deflated | `zip_file.cpp` (`ZipFileReader`) |
| [`src/zip_write.rs`](src/zip_write.rs) | `ZipWriter`: deflated entries with data descriptors, then the central directory (ZIP64 where needed) | `zip_file.cpp` (`ZipFileWriter`) |
| [`src/xml.rs`](src/xml.rs) | `XmlReader`, a pull reader over quick-xml, and attribute and tag helpers | `xml_parser.hpp` |
| [`src/text.rs`](src/text.rs) | the scalar functions `text(DOUBLE, VARCHAR)` and `excel_text` | `excel_extension.cpp` (`NumberFormatFunction`) |
| [`src/numformat/`](src/numformat/mod.rs) | the number formatter: `mod.rs` (entry points), `zforscan.rs`, `zformat.rs`, `scan.rs` and `rtl_math.rs` (format scanning and formatting), `calendar.rs`, `locale.rs` (en-US data), `tests.rs` | `src/excel/numformat` (`nf_zformat.cpp`, `nf_calendar.cpp`, `nf_localedata.cpp`) |

`numformat` is the only public module. Its ported files keep the Apache license header of the OpenOffice code
they come from.

## Key types and APIs

- **`init(ext: &mut Extension) -> Result<()>`**: registers `read_xlsx`, the copy function `xlsx` (COPY TO with
  `copy::WriteXlsx`, COPY FROM with `read_xlsx`), `text`, `excel_text` and the replacement scan of names ending in
  `.xlsx` (any case), which become `read_xlsx('<name>')`.
- **`entry() -> ExtensionInitFn`**: the entry point of the extension, for `pintail_ext_host::load_static`;
  `pintail-main` calls it in `new_user_functions`. `extensions/excel` exports the same `init` with
  `export_extension!`.
- **`read_xlsx_function() -> Table`**: one overload, `(VARCHAR)` with the named parameters above. Its function is
  `read::ReadXlsx`, a `TableFunction`; the bind gives a `TableBinding` whose scan is `ReadData`.
- **`numformat::try_format_number(f64, &str) -> Option<String>`** and **`format_number`**: the formatter. Where the
  C++ throws, `try_format_number` gives `None` (the SQL function then fails with `Unexpected result for number
  format`) and `format_number` gives `""`.

## How it works

**Reading.** The bind opens the archive (`ZipArchive`, which reads the central directory and inflates an entry as
it is read), checks for `[Content_Types].xml`, reads `xl/workbook.xml` and `xl/_rels/workbook.xml.rels` to find the
sheet's part, and `xl/styles.xml` to learn which number styles are dates, times or timestamps. Without `range`,
`sniff_range` takes the columns of the first row with data. `sniff_header` then decides whether the first row is a
header and finds the first data row, whose cells give the column types: a number cell takes its style's type
(DATE, TIME, TIMESTAMP) or DOUBLE, `true`/`false` gives BOOLEAN, strings and errors give VARCHAR. Header names that
are shared strings are looked up in `xl/sharedStrings.xml`, trimmed (or normalized), and made unique (`a`, `a_1`,
...). For COPY FROM the table's columns replace these; a different column count fails with the extension's message.

The scan loads the shared strings once, then pulls the sheet's XML one event at a time, filling up to 2048 rows as
VARCHAR vectors of its own, and has the host cast each column to its type at the end of a chunk
(`pintail_extension::cast_vector`) before it writes the chunk out. Number cells in date and time columns
are Excel serial numbers and are converted from DOUBLE. With `stop_at_empty` an empty or missing row ends the
scan; without it, missing rows are read as NULL rows, and an explicit range is read to its last row.

**Writing.** `WriteXlsx` writes one sheet of inline strings and numbers, with styles for dates, times, timestamps
and booleans, and the fixed parts of a workbook, through `ZipWriter`, which deflates each entry as it is written.
`MODE 'append'` and `'replace'` go through `Appender`: the archive is rebuilt beside the workbook, its other entries
copied as stored, the workbook, relationships, content types and styles patched, and the new file moved over the
old one.

**`text`.** `format_number` scans the format code (`zforscan.rs`), then formats the number the way the
OpenOffice-derived C++ does. A string is a `Vec<char>` here, one `char` per byte of the format, as the C++ widens
bytes into `wchar_t`, so UTF-8 in a format passes through unchanged.

## Status and gaps

- Not ported in the number formatter (see the header of [`src/numformat/mod.rs`](src/numformat/mod.rs)): the fr-FR
  locale data (the C++ only loads en-US), the calendar-switching stubs, paths `GetNumberFormatString` never takes,
  and date and time values in condition values such as `[>100]`. String positions are `usize`, where the C++ keeps
  many in `uint16_t`, so format codes of 64K characters and more can differ.
- `MODE 'append'` and `'replace'` fail on a remote file system (the archive is rebuilt beside the file and moved).
- Only the first file a glob matches is read.
- Zip entries other than stored or deflated are refused (`compression method N is not supported`).
- Open in [`docs/REMAINING_WORK.md`](../../docs/REMAINING_WORK.md): item 49c, building this crate as a loadable
  extension too, with the extension's tests passing against the loaded build.

## Testing

- Unit tests (11): `src/numformat/tests.rs` runs every `query` case (113) of the extension's
  `test_excel_numformat.test`, `test_excel_numformat_currency_text.test` and
  `test_excel_numformat_long_format.test`, plus C++ quirks kept on purpose, inputs that throw in C++, and a check
  that no input panics; `src/read.rs` checks column-name normalization and deduplication, XML entities and serial
  numbers; `src/parts.rs` cell positions and ranges; `src/append.rs` style lookup and relationship ids.
- Integration test [`../pintail/tests/excel.rs`](../pintail/tests/excel.rs): COPY TO xlsx with every kind of cell,
  read back with `read_xlsx` and through the replacement scan (names and types), then `MODE 'append'` and
  `'replace'` and their errors.
- [`../pintail-cli/tests/excel_output.rs`](../pintail-cli/tests/excel_output.rs) tests the shell's `.excel` command,
  which writes CSV and does not use this crate.

```sh
cargo test -p pintail-excel --lib
cargo test -p pintail --test excel
```

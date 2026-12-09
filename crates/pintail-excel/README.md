# pintail-excel

`pintail-excel` reads and writes Excel workbooks (`.xlsx`) from SQL. It adds the table function `read_xlsx`, the
copy format `xlsx` (`COPY ... TO 'file.xlsx' (FORMAT xlsx)` with `MODE 'append'` and `'replace'`, and
`COPY t FROM 'file.xlsx'`), a replacement scan so `SELECT * FROM 'file.xlsx'` works, and the scalar functions `text`
and `excel_text`, which format a number with an Excel number format. It reads and writes the zip container and its
XML itself. It is written as an extension on the SDK (`pintail-extension`), which gives it casts, files and the
keyword list from the host, and is used two ways: `pintail-main` links it in and registers it on every new database
through the extension ABI when its `excel` feature is on, and `extensions/excel` builds it as
`excel.pintail_extension`, which `LOAD` takes.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | `init`, `entry`, `read_xlsx_function`: what the extension registers (`read_xlsx`, the copy format, `text`, the `.xlsx` replacement scan) and its entry point for linking it in |
| `src/read.rs` | `ReadXlsx`: the bind of `read_xlsx` (options, sheet lookup, header and type sniffing, COPY FROM column check) and its scan; serial numbers to dates and times |
| `src/sheet.rs` | `SheetEvents`, `sniff_range`, `sniff_header`: streams the rows and cells of a sheet and detects its range and header |
| `src/parsers.rs` | `workbook_sheets`, `relations`, `cell_styles`, `StringTable`: reads the workbook's sheets, relationships, styles and shared strings |
| `src/parts.rs` | `CellPos`, `CellRange`, `CellType`, `Cell`: cell addresses, ranges and cell kinds, and the column type a cell gives |
| `src/copy.rs` | `WriteXlsx`: the COPY TO function; writes a sheet of inline strings, numbers and styled dates and times, plus the workbook parts |
| `src/append.rs` | `Appender`: `MODE 'append'` and `'replace'`, which rebuild the archive and patch the workbook, relationships, content types and styles |
| `src/zip.rs` | `ZipArchive`, `EntryReader`: reads the central directory (with ZIP64) and stored or deflated entries |
| `src/zip_write.rs` | `ZipWriter`: writes deflated entries with data descriptors, then the central directory (ZIP64 where needed) |
| `src/xml.rs` | `XmlReader`, `match_tag`, `attribute`: a pull reader over quick-xml with tag and attribute helpers |
| `src/text.rs` | `functions`: the scalar functions `text(DOUBLE, VARCHAR)` and `excel_text` |
| `src/numformat/mod.rs` | `format_number`, `try_format_number`: the Excel number formatter's entry points |
| `src/numformat/zforscan.rs` | `ImpSvNumberformatScan`: scans a format code into its sections and symbols |
| `src/numformat/zformat.rs` | `SvNumberformat`: formats a number with a scanned format code (`get_output_string`) |
| `src/numformat/scan.rs` | `ImpSvNumberInputScan`: reads numbers in condition values such as `[>100]` |
| `src/numformat/rtl_math.rs` | `double_to_ustring`, `math_round`: number-to-text conversion and rounding |
| `src/numformat/calendar.rs` | `Calendar`, `Date`, `Time`, `DateTime`: the calendar arithmetic behind date and time formats |
| `src/numformat/locale.rs` | `LocaleData`: en-US month, day, era and keyword names |
| `src/numformat/tests.rs` | unit tests of the formatter over many format codes, including inputs that must not panic |

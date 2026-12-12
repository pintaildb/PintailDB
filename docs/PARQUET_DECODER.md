# PintailDB's own Parquet decoder

A Parquet scan reads its files with the `parquet` crate's Arrow reader: the crate decodes every page into Arrow
arrays, and the scan then copies those arrays into vectors (`parquet_typed.rs`). The copy, and the arrays freed after
it, took about a sixth of the CPU time of a scan-and-aggregate query on a 108 million row file; the crate's decoding
took a further 0.1 s more than C++'s reader does for the same pages. The native decoder decodes pages straight into
vectors, as C++'s `ColumnReader`s do.

## What it reuses

The crate still reads the footer, the page headers and the compressed pages: `SerializedPageReader` gives each
column chunk's pages decompressed, from the same `PrefetchFile` the Arrow reader reads, so read-ahead and the byte
ranges it fetches stay as they are. Statistics, row group pruning, the page index, the bloom filters and the schema
are the scan's, unchanged. What is new is what turns a page's bytes into values.

## Where it plugs in

`open_file` decides per file, after it has planned the row groups to read. The native reader reads a file when every
column the scan reads of it is one it supports (below) and no page is skipped by the page index; otherwise the file
is read by the Arrow reader as before. The scan's reader is `ScanReader::{Arrow, Native}` and a batch is
`ScanBatch::{Arrow(RecordBatch), Native(NativeBatch)}`: a native batch holds, for each column read, the vector of its
rows, of the type the Arrow path would have made (`read_type`). `batch_chunk` takes such a vector as it is, and does
everything after (casts to the scan's type, byte lengths, virtual columns, filters) the same way for both.

The setting `parquet_native_decoder` (default `true`) turns it off, for comparing the two and as a way around a
problem in it.

## Phase 1 (532): flat columns

- Columns: top-level leaves, not repeated, required or optional (definition level 0 or 1).
- Types: INT32 read as TINYINT, SMALLINT, INTEGER, UTINYINT, USMALLINT, UINTEGER, DATE or DECIMAL; INT64 as BIGINT,
  UBIGINT or DECIMAL; FLOAT; DOUBLE; BOOLEAN; BYTE_ARRAY as VARCHAR with `utf8_validation` strict.
- Encodings: PLAIN, PLAIN_DICTIONARY and RLE_DICTIONARY for values; RLE (and booleans' RLE) for levels; data pages
  of version 1 and 2.
- Strings of a column chunk whose pages are all dictionary-encoded come out as dictionary vectors over the
  dictionary, with a `DictionaryHashes` per dictionary, as `dictionary_vector` makes them; numbers of a dictionary
  are gathered into flat vectors, as C++ does.

## Later phases

1. TIMESTAMP and TIME of every unit, FIXED_LEN_BYTE_ARRAY decimals and UUIDs, BLOB.
2. DELTA_BINARY_PACKED, DELTA_LENGTH_BYTE_ARRAY, DELTA_BYTE_ARRAY, BYTE_STREAM_SPLIT.
3. Page skipping (the page index's row ranges) in the native reader.
4. Strings of plain pages shared with the page buffer rather than copied (`set_strs_shared` with the length
   prefixes stepped over).
5. Lists and structs (repetition levels).
6. Aggregates over dictionary codes in the decoder (sums and counts of a dictionary column by group without
   expanding the values), which the C++ reader does not do.

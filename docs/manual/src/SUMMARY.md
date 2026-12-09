# Summary

[PintailDB](README.md)

# Introduction

- [What is PintailDB](introduction/what-is-pintaildb.md)
- [Features at a glance](introduction/features.md)
- [Status and compatibility](introduction/status.md)

# Getting started

- [Install](getting-started/install.md)
- [Quick start](getting-started/quick-start.md)
- [Tutorial: analyse a dataset](getting-started/tutorial.md)

# Interfaces

- [The pintail shell](interfaces/shell.md)
- [Notebook](interfaces/notebook.md)
- [Python](interfaces/python.md)
- [Rust](interfaces/rust.md)
- [C API](interfaces/c-api.md)
- [Server](interfaces/server.md)

# Data import and export

- [CSV]()
- [JSON]()
- [Parquet]()
- [Excel and Avro]()
- [Remote files and secrets]()
- [COPY, EXPORT and IMPORT DATABASE]()

# SQL reference

- [The SQL dialect](sql/README.md)
- [Data types](sql/types/README.md)
  - [Numbers](sql/types/numeric.md)
  - [Text and binary](sql/types/text.md)
  - [Dates and times](sql/types/datetime.md)
  - [Nested types](sql/types/nested.md)
  - [Other types](sql/types/other.md)
  - [Casting](sql/types/casting.md)
- [Expressions and NULL](sql/expressions.md)
- [SELECT](sql/select.md)
- [Joins](sql/joins.md)
- [Window functions](sql/window.md)
- [PIVOT and UNPIVOT](sql/pivot.md)
- [INSERT, UPDATE, DELETE and MERGE](sql/dml.md)
- [CREATE, ALTER and DROP](sql/ddl.md)
- [Databases and transactions](sql/databases.md)
- [Other statements](sql/other.md)

# Function reference

- [Functions](functions/README.md)
  - [Text](functions/text.md)
  - [Numeric](functions/numeric.md)
  - [Date and time](functions/date.md)
  - [List and array](functions/list.md)
  - [Struct](functions/struct.md)
  - [Map](functions/map.md)
  - [Union](functions/union.md)
  - [Variant](functions/variant.md)
  - [JSON](functions/json.md)
  - [Blob](functions/blob.md)
  - [Bit string](functions/bit.md)
  - [Enum](functions/enum.md)
  - [Geometry](functions/geometry.md)
  - [Aggregate](functions/aggregate.md)
  - [Window](functions/window.md)
  - [PostgreSQL compatibility](functions/postgres.md)
  - [Utility](functions/utility.md)
  - [Not yet described](functions/undescribed.md)

# Configuration

- [Settings]()
- [PRAGMA statements]()
- [Memory, threads and temporary files]()

# Storage and performance

- [The database file]()
- [Compression]()
- [Performance tips]()

# Extensions

- [Built-in extensions]()
- [Writing an extension]()

# More

- [Benchmarks]()
- [Release notes](more/release-notes.md)
- [Internals for contributors](more/internals.md)

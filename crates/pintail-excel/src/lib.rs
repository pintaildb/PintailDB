//! `read_xlsx` and COPY TO/FROM xlsx for PintailDB: a port of the C++ baseline's excel extension
//! ([duckdb/duckdb-excel](third_party/cpp-baseline/LINKS.md) @ 253b166, `src/excel/xlsx/read_xlsx.cpp` and
//! `copy_xlsx.cpp`, with `xlsx_appender.hpp` for MODE 'append' and 'replace'), and the `text`/`excel_text` number-format
//! functions (`excel_extension.cpp`, with the formatter in `numformat`).
//!
//! The extension reads the zip archive with minizip-ng and its XML with expat; this crate reads the zip format
//! itself (`zip`, `zip_write`) and its XML with quick-xml (`xml`). It is compiled in, as httpfs is: `pintail-main` registers
//! it on every new database with the `excel` feature.

mod append;
mod copy;
pub mod numformat;
mod parsers;
mod parts;
mod read;
mod sheet;
mod text;
mod xml;
mod zip;
mod zip_write;

use std::sync::Arc;

use pintail_common::Result;
use pintail_common::types::LogicalType;
use pintail_common::value::Value;
use pintail_core::function::udf::{TableUdfOverload, TableUdfSet, UserCopyFunction, UserFunctions};
use pintail_core::planner::binder::{Replacement, ReplacementScan};

/// `ReadXLSX::GetFunction`: `read_xlsx(file_path, ...)` with its named parameters.
pub fn read_xlsx_function() -> TableUdfSet {
    let named = |name: &str, ty: LogicalType| (name.to_string(), ty);
    TableUdfSet {
        name: "read_xlsx".to_string(),
        functions: vec![Arc::new(TableUdfOverload {
            name: "read_xlsx".to_string(),
            arguments: vec![LogicalType::VARCHAR],
            named_parameters: vec![
                named("header", LogicalType::BOOLEAN),
                named("all_varchar", LogicalType::BOOLEAN),
                named("ignore_errors", LogicalType::BOOLEAN),
                named("range", LogicalType::VARCHAR),
                named("sheet", LogicalType::VARCHAR),
                named("stop_at_empty", LogicalType::BOOLEAN),
                named("empty_as_varchar", LogicalType::BOOLEAN),
                named("normalize_names", LogicalType::BOOLEAN),
            ],
            projection_pushdown: false,
            function: Arc::new(read::ReadXlsx),
        })],
    }
}

/// `XLSXReplacementScan`: a table named like a file that ends in ".xlsx" is `read_xlsx` of that file.
pub fn replacement_scan() -> ReplacementScan {
    Arc::new(|name: &str| {
        if !name.to_lowercase().ends_with(".xlsx") {
            return None;
        }
        Some(Ok(Replacement::TableFunction {
            name: "read_xlsx".to_string(),
            parameters: vec![Value::varchar(name)],
        }))
    })
}

/// `WriteXLSX::Register`: the copy function "xlsx", COPY TO a new workbook and COPY FROM with `read_xlsx`.
pub fn copy_function() -> UserCopyFunction {
    UserCopyFunction {
        name: "xlsx".to_string(),
        copy_to: Some(Arc::new(copy::WriteXlsx)),
        copy_from: read_xlsx_function().functions.into_iter().next(),
    }
}

/// `ReadXLSX::Register` and `WriteXLSX::Register`: the table function and the copy function, on the functions of
/// a database.
pub fn register(functions: &UserFunctions) -> Result<()> {
    functions.register_table(read_xlsx_function())?;
    functions.register_copy(copy_function());
    for set in text::functions() {
        functions.register_scalar(set)?;
    }
    Ok(())
}

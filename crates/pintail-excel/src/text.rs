// Ported from pintaildb-excel src/excel/excel_extension.cpp (`NumberFormatFunction`, `LoadInternal`) @ 253b166:
// the scalar functions `text` and `excel_text`, a number formatted by an Excel number format.

use std::sync::Arc;

use pintail_common::types::LogicalType;
use pintail_common::vector::{DataChunk, Vector};
use pintail_common::{Error, ErrorKind, Result};
use pintail_core::function::udf::{ScalarUdf, ScalarUdfBindInput, ScalarUdfExecutor, ScalarUdfOverload, ScalarUdfSet};

/// `NumberFormatFunction`
struct NumberFormat;

impl ScalarUdf for NumberFormat {
    fn bind(&self, _: &ScalarUdfBindInput<'_>) -> Result<Arc<dyn ScalarUdfExecutor>> {
        Ok(Arc::new(NumberFormat))
    }
}

impl ScalarUdfExecutor for NumberFormat {
    /// `BinaryExecutor::Execute<double, string_t, string_t>`: NULL in, NULL out.
    fn execute(&self, arguments: &DataChunk, result: &mut Vector) -> Result<()> {
        let count = arguments.len();
        let numbers = arguments.column(0).to_unified(count);
        let formats = arguments.column(1).to_unified(count);
        let values = numbers.data::<f64>();
        result.prepare_flat(count.max(1));
        let mut failed = false;
        result.write_strs(count, |row, out| {
            if failed || !numbers.is_valid(row) || !formats.is_valid(row) {
                return false;
            }
            let format = String::from_utf8_lossy(formats.str_at(row));
            let number = values[numbers.sel.get(row)];
            match crate::numformat::try_format_number(number, &format) {
                Some(text) => out.extend_from_slice(text.as_bytes()),
                // `NumberFormatScalarFunction`: whatever the formatter throws becomes an InternalException
                None => failed = true,
            }
            !failed
        });
        if failed {
            return Err(Error::new(ErrorKind::Internal, "Unexpected result for number format"));
        }
        Ok(())
    }
}

/// `text(DOUBLE, VARCHAR)` and its alias `excel_text`.
pub fn functions() -> Vec<ScalarUdfSet> {
    ["text", "excel_text"]
        .into_iter()
        .map(|name| ScalarUdfSet {
            name: name.to_string(),
            functions: vec![ScalarUdfOverload {
                name: name.to_string(),
                arguments: vec![LogicalType::DOUBLE, LogicalType::VARCHAR],
                varargs: None,
                return_type: LogicalType::VARCHAR,
                special_handling: false,
                volatile: false,
                function: Arc::new(NumberFormat),
            }],
        })
        .collect()
}

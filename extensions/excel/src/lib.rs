//! The excel extension as a library that `LOAD` takes: `pintail-excel`, which PintailDB also links in, behind the
//! extension's entry point.

pintail_extension::export_extension!(name: "excel", version: env!("CARGO_PKG_VERSION"), init: pintail_excel::init);

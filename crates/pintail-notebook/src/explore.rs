//! What the page needs around a cell's result: the catalog for the schema tree and autocomplete, a cell's plan, and
//! its whole result written to a file to download.
//!
//! The catalog is read on a connection of its own, so reading it never closes the result a cell has open; it shows
//! what every connection sees (not the kernel's temporary tables). The plan and the export run on the kernel, in the
//! notebook's session, and take the cell's last statement: the cell has run, so the statements before it have done
//! their work.

use crate::kernel::{Failure, Kernel};
use pintail::arrow::array::{Array, RecordBatch, StringArray};
use pintail::{Database, Error, ErrorKind};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Serialize, Debug)]
pub struct Schema {
    pub tables: Vec<Table>,
    /// the names of the functions, for autocomplete
    pub functions: Vec<String>,
}

#[derive(Serialize, Debug)]
pub struct Table {
    pub database: String,
    pub schema: String,
    pub name: String,
    pub view: bool,
    pub columns: Vec<Column>,
}

#[derive(Serialize, Debug)]
pub struct Column {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
}

/// The tables and views of every attached database, with their columns, and the function names.
pub fn schema(database: &Database) -> pintail::Result<Schema> {
    let mut connection = database.connect()?;
    let text = |result: &pintail::QueryResult, column: usize, row: usize| {
        result.value(column, row).try_to_string().unwrap_or_default()
    };
    let views =
        connection.query("SELECT database_name, schema_name, view_name FROM pintaildb_views() WHERE NOT internal")?;
    let view_names: std::collections::HashSet<(String, String, String)> = (0..views.row_count())
        .map(|r| (text(&views, 0, r), text(&views, 1, r), text(&views, 2, r)))
        .collect();
    let columns = connection.query(
        "SELECT database_name, schema_name, table_name, column_name, data_type FROM pintaildb_columns() \
         WHERE NOT internal ORDER BY database_name, schema_name, table_name, column_index",
    )?;
    let mut tables: Vec<Table> = Vec::new();
    for r in 0..columns.row_count() {
        let (database, schema, name) = (text(&columns, 0, r), text(&columns, 1, r), text(&columns, 2, r));
        let column = Column {
            name: text(&columns, 3, r),
            ty: text(&columns, 4, r),
        };
        match tables.last_mut() {
            Some(t) if t.database == database && t.schema == schema && t.name == name => t.columns.push(column),
            _ => {
                let view = view_names.contains(&(database.clone(), schema.clone(), name.clone()));
                tables.push(Table {
                    database,
                    schema,
                    name,
                    view,
                    columns: vec![column],
                });
            }
        }
    }
    let functions = connection.query("SELECT DISTINCT function_name FROM pintaildb_functions() ORDER BY 1")?;
    let functions = (0..functions.row_count())
        .map(|r| text(&functions, 0, r))
        // operators (+, ~~) and the hidden helpers (__internal) are no names to complete
        .filter(|f| !f.starts_with("__") && f.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_'))
        .collect();
    Ok(Schema { tables, functions })
}

/// The last statement of `sql`, which the plan and the export are of, without the `;` that ends it.
pub fn last_statement(database: &Database, sql: &str) -> pintail::Result<String> {
    let mut connection = database.connect()?;
    let statement = connection
        .extract_statements(sql)?
        .pop()
        .ok_or_else(|| Error::new(ErrorKind::Parser, "there is no statement in the cell"))?;
    let mut text = statement.as_str();
    loop {
        let trimmed = text.trim_end().trim_end_matches(';');
        if trimmed.len() == text.len() {
            break;
        }
        text = trimmed;
    }
    Ok(text.to_string())
}

/// The first word of `statement`, upper-cased, after any comments and opening parentheses: `SELECT`, `INSERT`, ...
pub fn first_keyword(statement: &str) -> String {
    let mut rest = statement;
    loop {
        rest = rest.trim_start().trim_start_matches('(');
        if let Some(after) = rest.strip_prefix("--") {
            rest = after.split_once('\n').map_or("", |(_, next)| next);
        } else if let Some(after) = rest.strip_prefix("/*") {
            rest = after.split_once("*/").map_or("", |(_, next)| next);
        } else if rest.starts_with(|c: char| c.is_whitespace() || c == '(') {
            continue;
        } else {
            break;
        }
    }
    rest.chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect::<String>()
        .to_uppercase()
}

/// Whether `statement` is a query: one whose rows can be exported, and which `EXPLAIN ANALYZE` can run again without
/// changing anything. Statements that change data or the catalog (INSERT, CREATE, SET, ...) are not.
pub fn is_query(statement: &str) -> bool {
    matches!(
        first_keyword(statement).as_str(),
        "SELECT"
            | "WITH"
            | "FROM"
            | "VALUES"
            | "TABLE"
            | "DESCRIBE"
            | "DESC"
            | "SUMMARIZE"
            | "SHOW"
            | "PIVOT"
            | "UNPIVOT"
    )
}

/// The refusal of `what` (an export, or a plan that runs) for a statement that isn't a query.
fn not_a_query(what: &str, statement: &str) -> Failure {
    let keyword = first_keyword(statement);
    let named = if keyword.is_empty() {
        "this statement".to_string()
    } else {
        format!("a {keyword} statement")
    };
    Failure::Sql(Error::new(
        ErrorKind::InvalidInput,
        format!("{what} works on a query (SELECT, WITH, FROM, ...); the cell's last statement is {named}"),
    ))
}

/// Runs `sql` on the kernel and reads its whole result.
pub fn run_to_end(kernel: &Kernel, sql: &str) -> Result<Vec<RecordBatch>, Failure> {
    let mut page = kernel.run(sql, crate::kernel::MAX_PAGE_ROWS)?;
    let mut batches = std::mem::take(&mut page.batches);
    while !page.done {
        page = kernel.page(page.id, crate::kernel::MAX_PAGE_ROWS)?;
        batches.append(&mut page.batches);
    }
    Ok(batches)
}

/// The plan of `statement` (`EXPLAIN`, or `EXPLAIN ANALYZE`, which runs it) as the text tree the shell prints.
pub fn explain(kernel: &Kernel, statement: &str, analyze: bool) -> Result<String, Failure> {
    // EXPLAIN ANALYZE runs the statement: an INSERT would insert again
    if analyze && !is_query(statement) {
        return Err(not_a_query("Explain analyze", statement));
    }
    let sql = format!("EXPLAIN {}\n{statement}\n", if analyze { "ANALYZE " } else { "" });
    let batches = run_to_end(kernel, &sql)?;
    let mut text = String::new();
    for batch in &batches {
        // explain_key, explain_value: the trees are in the values
        let Some(values) = batch
            .columns()
            .get(1)
            .and_then(|c| c.as_any().downcast_ref::<StringArray>())
        else {
            continue;
        };
        for i in 0..values.len() {
            if !values.is_null(i) {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(values.value(i));
            }
        }
    }
    Ok(text)
}

/// A file format a result can be exported to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Csv,
    Parquet,
    Json,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Format::Csv => "csv",
            Format::Parquet => "parquet",
            Format::Json => "jsonl",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Format::Csv => "text/csv; charset=utf-8",
            Format::Parquet => "application/vnd.apache.parquet",
            Format::Json => "application/x-ndjson; charset=utf-8",
        }
    }

    fn options(self) -> &'static str {
        match self {
            Format::Csv => "FORMAT csv, HEADER",
            Format::Parquet => "FORMAT parquet",
            Format::Json => "FORMAT json",
        }
    }
}

/// A written export, waiting for the browser to fetch it once with its ticket.
pub struct Download {
    pub path: PathBuf,
    pub filename: String,
    pub format: Format,
    made: Instant,
}

/// How long an export waits to be fetched.
const DOWNLOAD_TTL: Duration = Duration::from_secs(120);

/// Exports written and not fetched yet, in a folder of this process's own.
pub struct Exports {
    dir: PathBuf,
    waiting: Mutex<HashMap<String, Download>>,
}

impl Exports {
    pub fn new() -> std::io::Result<Self> {
        sweep_old_folders();
        let dir = std::env::temp_dir().join(format!(
            "{FOLDER_PREFIX}{}-{}",
            std::process::id(),
            crate::new_token().unwrap_or_default()
        ));
        make_private_folder(&dir)?;
        Ok(Exports {
            dir,
            waiting: Mutex::new(HashMap::new()),
        })
    }

    /// Writes the result of `statement` to a file with `COPY`, in the kernel's session; answers with the ticket to
    /// fetch it with and its size.
    pub fn export(
        &self,
        kernel: &Kernel,
        statement: &str,
        format: Format,
        name: &str,
    ) -> Result<(String, u64), Failure> {
        self.forget_old();
        if !is_query(statement) {
            return Err(not_a_query("Export", statement));
        }
        let ticket = crate::new_token().ok_or(Failure::Stopped)?;
        // another server's sweep may have taken the folder of one that was idle a day
        make_private_folder(&self.dir)
            .map_err(|e| Failure::Sql(Error::new(ErrorKind::Io, format!("no folder for the export: {e}"))))?;
        let path = self.dir.join(format!("{ticket}.{}", format.extension()));
        let shown = path.display().to_string();
        let quoted = shown.replace('\'', "''");
        // on lines of its own, so a comment at the statement's end doesn't swallow the closing parenthesis
        let sql = format!("COPY (\n{statement}\n) TO '{quoted}' ({})", format.options());
        if let Err(failure) = run_to_end(kernel, &sql) {
            // a COPY that failed or was stopped may have written part of the file
            let _ = std::fs::remove_file(&path);
            return Err(match failure {
                // the file's place is this process's business, not the cell's
                Failure::Sql(mut e) => {
                    e.message = e.message.replace(&shown, "the export file");
                    Failure::Sql(e)
                }
                other => other,
            });
        }
        let bytes = std::fs::metadata(&path)
            .map_err(|e| Failure::Sql(Error::new(ErrorKind::Io, format!("the export wrote no file: {e}"))))?
            .len();
        let filename = format!("{}.{}", file_stem(name), format.extension());
        self.waiting.lock().unwrap_or_else(|p| p.into_inner()).insert(
            ticket.clone(),
            Download {
                path,
                filename,
                format,
                made: Instant::now(),
            },
        );
        Ok((ticket, bytes))
    }

    /// The export of `ticket`, once: a second fetch finds nothing.
    pub fn take(&self, ticket: &str) -> Option<Download> {
        self.forget_old();
        self.waiting.lock().unwrap_or_else(|p| p.into_inner()).remove(ticket)
    }

    /// Deletes the exports nobody fetched in time.
    fn forget_old(&self) {
        let mut waiting = self.waiting.lock().unwrap_or_else(|p| p.into_inner());
        waiting.retain(|_, d| {
            let keep = d.made.elapsed() < DOWNLOAD_TTL;
            if !keep {
                let _ = std::fs::remove_file(&d.path);
            }
            keep
        });
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

impl Drop for Exports {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The start of the names of the export folders, in the system's temporary folder.
const FOLDER_PREFIX: &str = "pintail-notebook-";

/// How old an export folder nothing has changed in is when a server starting removes it: one left by a server that
/// was killed (a server stopped by a signal removes its own).
const OLD_FOLDER: Duration = Duration::from_secs(24 * 60 * 60);

fn make_private_folder(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Removes the export folders of earlier servers that nothing has changed in for a day.
fn sweep_old_folders() {
    let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !name.to_string_lossy().starts_with(FOLDER_PREFIX) {
            continue;
        }
        let old = entry
            .metadata()
            .ok()
            .filter(|m| m.is_dir())
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > OLD_FOLDER);
        if old {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// A name safe as a download's file name: letters, digits, `-`, `_` and `.`, at most 80 of them.
fn file_stem(name: &str) -> String {
    let stem: String = name
        .trim_end_matches(".pnb")
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    let stem = stem.trim_matches(['.', '_']);
    if stem.is_empty() {
        "result".into()
    } else {
        stem.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::file_stem;

    #[test]
    fn download_names_are_plain() {
        assert_eq!(file_stem("reports/q1.pnb-cell 2"), "reports_q1.pnb-cell_2");
        assert_eq!(file_stem("../../etc/passwd"), "etc_passwd");
        assert_eq!(file_stem("\"; rm -rf"), "rm_-rf");
        assert_eq!(file_stem(""), "result");
    }
}

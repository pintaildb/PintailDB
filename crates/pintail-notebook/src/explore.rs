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
    pub keywords: Keywords,
}

/// The SQL keywords, for autocomplete and for quoting a name the page puts in a cell.
#[derive(Serialize, Debug, Default)]
pub struct Keywords {
    pub all: Vec<String>,
    /// those a table or column name has to be quoted to be (every category but `unreserved`)
    pub reserved: Vec<String>,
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
    let keywords = connection.query("SELECT keyword_name, keyword_category FROM pintaildb_keywords() ORDER BY 1")?;
    let mut words = Keywords::default();
    for r in 0..keywords.row_count() {
        let name = text(&keywords, 0, r);
        if text(&keywords, 1, r) != "unreserved" {
            words.reserved.push(name.clone());
        }
        words.all.push(name);
    }
    Ok(Schema {
        tables,
        functions,
        keywords: words,
    })
}

/// The first rows of a table or view, for the page to show without a cell; its row count when it is a table (a view
/// would run its query once more to count).
#[derive(Serialize, Debug)]
pub struct Peek {
    pub columns: Vec<Column>,
    /// the values as text, NULL as null
    pub rows: Vec<Vec<Option<String>>>,
    pub count: Option<u64>,
}

/// The most rows a peek shows.
pub const PEEK_ROWS: usize = 10;

/// The first [`PEEK_ROWS`] rows of `database.schema.name`, read on a connection of its own, so the result a cell has
/// open stays open. Values are shown as text (a cold path: ten rows).
pub fn peek(db: &Database, database: &str, schema: &str, name: &str, view: bool) -> pintail::Result<Peek> {
    let quote = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let table = format!("{}.{}.{}", quote(database), quote(schema), quote(name));
    let mut connection = db.connect()?;
    let result = connection.query(&format!("SELECT * FROM {table} LIMIT {PEEK_ROWS}"))?;
    let columns = result
        .names
        .iter()
        .zip(&result.types)
        .map(|(name, ty)| Column {
            name: name.clone(),
            ty: ty.to_string(),
        })
        .collect();
    let rows = (0..result.row_count())
        .map(|r| {
            (0..result.column_count())
                .map(|c| {
                    let value = result.value(c, r);
                    (!value.is_null()).then(|| value.try_to_string().unwrap_or_default())
                })
                .collect()
        })
        .collect();
    let count = if view {
        None
    } else {
        let counted = connection.query(&format!("SELECT count(*) FROM {table}"))?;
        counted.value(0, 0).try_to_string().ok().and_then(|n| n.parse().ok())
    };
    Ok(Peek { columns, rows, count })
}

/// The most values [`choices`] gives.
pub const MAX_CHOICES: usize = 1000;

/// The values of an input's choice: those of the first column of `sql`'s last statement, first seen first, without
/// NULLs or repeats, at most [`MAX_CHOICES`]; and that column's type.
#[derive(Serialize, Debug)]
pub struct Choices {
    pub values: Vec<String>,
    #[serde(rename = "type")]
    pub ty: String,
    /// there were more values than are given
    pub more: bool,
}

/// [`Choices`] of `sql`, run on a connection of its own, so the result a cell has open stays open. (`sql` has its
/// inputs written in: a `SET` on another connection waits while a result is open.) Values are shown as text (a cold
/// path: the values of a picker).
pub fn choices(db: &Database, sql: &str) -> pintail::Result<Choices> {
    let mut connection = db.connect()?;
    let result = connection.query(sql)?;
    let ty = result
        .types
        .first()
        .map(|t| t.to_string())
        .ok_or_else(|| Error::new(ErrorKind::Invalid, "the query gives no column to pick from"))?;
    let mut seen = std::collections::HashSet::new();
    let mut values = Vec::new();
    let mut more = false;
    for r in 0..result.row_count() {
        let value = result.value(0, r);
        if value.is_null() {
            continue;
        }
        let text = value.try_to_string().unwrap_or_default();
        if seen.contains(&text) {
            continue;
        }
        if values.len() == MAX_CHOICES {
            more = true;
            break;
        }
        seen.insert(text.clone());
        values.push(text);
    }
    Ok(Choices { values, ty, more })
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
        let trimmed = text[..significant_end(text)].trim_end_matches(';');
        if trimmed.len() == text.len() {
            break;
        }
        text = trimmed;
    }
    Ok(text.to_string())
}

/// Where `sql` ends once the whitespace and comments after its last token are left out (`SELECT 1; -- done`).
fn significant_end(sql: &str) -> usize {
    let bytes = sql.as_bytes();
    let mut end = 0;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'-' if bytes.get(at + 1) == Some(&b'-') => {
                at = sql[at..].find('\n').map_or(bytes.len(), |n| at + n);
            }
            b'/' if bytes.get(at + 1) == Some(&b'*') => {
                at = sql[at + 2..].find("*/").map_or(bytes.len(), |n| at + 2 + n + 2);
            }
            quote @ (b'\'' | b'"') => {
                // to the closing quote; a doubled quote inside is part of the text
                at += 1;
                while at < bytes.len() {
                    if bytes[at] == quote {
                        if bytes.get(at + 1) == Some(&quote) {
                            at += 1;
                        } else {
                            break;
                        }
                    }
                    at += 1;
                }
                at = (at + 1).min(bytes.len());
                end = at;
            }
            c if c.is_ascii_whitespace() => at += 1,
            _ => {
                at += 1;
                end = at;
            }
        }
    }
    // a multi-byte character ends past its first byte; `end` stays on a boundary as it follows a whole one
    while !sql.is_char_boundary(end) {
        end += 1;
    }
    end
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
    use super::{file_stem, significant_end};

    #[test]
    fn comments_after_the_statement_are_left_out() {
        let cut = |sql: &str| sql[..significant_end(sql)].to_string();
        assert_eq!(cut("SELECT 1;\n-- done\n"), "SELECT 1;");
        assert_eq!(cut("SELECT 1 /* a */ ; /* b */"), "SELECT 1 /* a */ ;");
        assert_eq!(cut("SELECT '--x' AS s -- y"), "SELECT '--x' AS s");
        assert_eq!(cut("SELECT 'it''s'"), "SELECT 'it''s'");
        assert_eq!(cut("SELECT 'é' -- ü"), "SELECT 'é'");
    }

    #[test]
    fn download_names_are_plain() {
        assert_eq!(file_stem("reports/q1.pnb-cell 2"), "reports_q1.pnb-cell_2");
        assert_eq!(file_stem("../../etc/passwd"), "etc_passwd");
        assert_eq!(file_stem("\"; rm -rf"), "rm_-rf");
        assert_eq!(file_stem(""), "result");
    }
}

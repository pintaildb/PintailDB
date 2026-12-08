//! The C++ baseline's tests call its functions and expect its messages by the baseline's own names
//! (its system functions, its C API, its product name); PintailDB has renamed them. The map is
//! `third_party/cpp-baseline/names.tsv`: before a test runs on pintail, the names it lists are
//! replaced by PintailDB's in the test's SQL, its expected errors and its expected results.
//!
//! What stays as it is:
//! - a word inside a path (a run of name characters, `.`, `-` and `/` that has a `/` in it): it
//!   names a file of the checkout or one the test writes itself;
//! - the product name on its own, written as a value: in a string literal of the SQL, or in an
//!   expected result (`SELECT 'name'`, the `created_by` of a Parquet file the baseline wrote). Only
//!   names made with it (`<name>_tables`) are values that come from the engine.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

const NAMES: &str = include_str!("../../../third_party/cpp-baseline/names.tsv");

fn names() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        NAMES
            .lines()
            .skip(1)
            .filter_map(|line| {
                let mut fields = line.split('\t');
                Some((fields.next()?, fields.next()?))
            })
            .filter(|(from, to)| !from.is_empty() && from != to)
            .collect()
    })
}

/// Which of the map's names a text has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Words {
    /// every name, the product name on its own too (SQL outside literals, error messages)
    All,
    /// only names made with the product name (values: string literals, results)
    Compound,
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn in_path(bytes: &[u8], start: usize, end: usize) -> bool {
    let part = |b: u8| is_word(b) || matches!(b, b'.' | b'-' | b'/');
    let mut s = start;
    while s > 0 && part(bytes[s - 1]) {
        s -= 1;
    }
    let mut e = end;
    while e < bytes.len() && part(bytes[e]) {
        e += 1;
    }
    bytes[s..e].contains(&b'/')
}

/// The start of a compound name the map lists (`<name>_ty` of `<name>_types`), as the input of
/// `sql_auto_complete` has it: the product prefix replaced as in the full name.
fn compound_prefix(word: &str) -> Option<String> {
    static PREFIX: OnceLock<Option<(&'static str, &'static str)>> = OnceLock::new();
    let (from_product, to_product) = (*PREFIX.get_or_init(|| {
        names().iter().find(|(_, to)| **to == "pintaildb").map(|(from, to)| (*from, *to))
    }))?;
    let rest = word.strip_prefix(from_product)?.strip_prefix('_')?;
    let full = names().iter().find(|(from, to)| {
        from.len() > word.len()
            && from.starts_with(word)
            && to.strip_prefix(to_product).and_then(|t| t.strip_prefix('_')) == Some(&from[word.len() - rest.len()..])
    });
    full.map(|_| format!("{to_product}_{rest}"))
}

fn translate_into(text: &str, words: Words, out: &mut String) -> bool {
    let names = names();
    let bytes = text.as_bytes();
    let mut changed = false;
    let mut copied = 0;
    let mut i = 0;
    while i < bytes.len() {
        if !is_word(bytes[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && is_word(bytes[i]) {
            i += 1;
        }
        let word = &text[start..i];
        // a name written in capitals, as EXPLAIN prints a function, is the map's name in capitals
        let to = match names.get(word) {
            Some(to) => Cow::Borrowed(*to),
            None if word.bytes().any(|b| b.is_ascii_uppercase()) && !word.bytes().any(|b| b.is_ascii_lowercase()) => {
                match names.get(word.to_ascii_lowercase().as_str()) {
                    Some(to) => Cow::Owned(to.to_ascii_uppercase()),
                    None => continue,
                }
            }
            None => match compound_prefix(word) {
                Some(to) => Cow::Owned(to),
                None => continue,
            },
        };
        if (words == Words::Compound && to.eq_ignore_ascii_case("pintaildb")) || in_path(bytes, start, i) {
            continue;
        }
        out.push_str(&text[copied..start]);
        out.push_str(&to);
        copied = i;
        changed = true;
    }
    out.push_str(&text[copied..]);
    changed
}

/// `text` with the baseline's names replaced by PintailDB's.
pub fn translate(text: &str, words: Words) -> Cow<'_, str> {
    let mut out = String::with_capacity(text.len());
    if translate_into(text, words, &mut out) {
        Cow::Owned(out)
    } else {
        Cow::Borrowed(text)
    }
}

/// SQL text with the baseline's names replaced: all of them outside string literals, only
/// [`Words::Compound`] inside them.
pub fn translate_sql(sql: &str) -> Cow<'_, str> {
    let mut out = String::with_capacity(sql.len());
    let mut changed = false;
    let mut rest = sql;
    let mut quoted = false;
    while !rest.is_empty() {
        // a literal ends at the next quote; `''` inside it is two literals back to back, the same here
        let end = rest.find('\'').map_or(rest.len(), |p| p + 1);
        let (part, tail) = rest.split_at(end);
        changed |= translate_into(part, if quoted { Words::Compound } else { Words::All }, &mut out);
        if part.ends_with('\'') {
            quoted = !quoted;
        }
        rest = tail;
    }
    if changed { Cow::Owned(out) } else { Cow::Borrowed(sql) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The baseline's spelling of a PintailDB name, from the map itself, so this file names none.
    fn baseline(pintail: &str) -> &'static str {
        names().iter().find(|(_, to)| **to == pintail).map(|(from, _)| *from).unwrap()
    }

    #[test]
    fn sql_renames_names_but_not_paths_or_values() {
        let tables = baseline("pintaildb_tables");
        let product = baseline("pintaildb");
        let sql = format!(
            "SELECT {tables}.table_name, '{product}', '{tables}' FROM temp.{tables}() -- {product}\n\
             FROM 'data/{tables}.csv', '__TEST_DIR__/x.{product}'"
        );
        assert_eq!(
            translate_sql(&sql),
            format!(
                "SELECT pintaildb_tables.table_name, '{product}', 'pintaildb_tables' FROM temp.pintaildb_tables() -- pintaildb\n\
                 FROM 'data/{tables}.csv', '__TEST_DIR__/x.{product}'"
            )
        );
        assert!(matches!(translate_sql("SELECT 'it''s'"), Cow::Borrowed(_)));
    }

    #[test]
    fn values_keep_the_product_name() {
        let tables = baseline("pintaildb_tables");
        let product = baseline("PintailDB");
        let text = format!("{product} version 1\t{tables}");
        assert_eq!(translate(&text, Words::Compound), format!("{product} version 1\tpintaildb_tables"));
        assert_eq!(translate(&text, Words::All), "PintailDB version 1\tpintaildb_tables");
    }

    #[test]
    fn starts_of_compound_names() {
        let types = baseline("pintaildb_types");
        let start = &types[..types.len() - 3];
        assert_eq!(translate_sql(&format!("SELECT * FROM f('call {start}')")), "SELECT * FROM f('call pintaildb_ty')");
        // a word that starts no listed name stays as it is
        let product = baseline("pintaildb");
        let other = format!("{product}_zzz");
        assert_eq!(translate(&other, Words::Compound), other);
    }

    #[test]
    fn names_in_capitals() {
        let types = baseline("pintaildb_types").to_ascii_uppercase();
        assert_eq!(translate(&format!("Function: {types}"), Words::Compound), "Function: PINTAILDB_TYPES");
    }
}

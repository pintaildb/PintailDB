//! `pintaildb notebook NOTEBOOK.pnb --run`: the cells run with no browser, the exit code says whether one failed, and
//! `--report` writes what they show, as HTML or Markdown.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "pintail-notebook-headless-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

fn write(dir: &Path, name: &str, cells: Value) -> PathBuf {
    let path = dir.join(name);
    let notebook = json!({ "format": "pintaildb-notebook/1", "database": ":memory:", "cells": cells });
    std::fs::write(&path, notebook.to_string()).unwrap();
    path
}

fn run(args: &[&str]) -> i32 {
    pintaildb_notebook::main(
        std::iter::once("pintaildb-notebook")
            .chain(args.iter().copied())
            .map(String::from),
    )
}

fn sales(dir: &Path) -> PathBuf {
    write(
        dir,
        "prep.pnb",
        json!([
            { "kind": "input", "name": "year", "source": "2023", "input": { "type": "number" } },
            { "kind": "sql", "name": "sales", "source": "SELECT * FROM (VALUES ('north', 2024, 120.5), ('south', 2024, 80.25), ('north', 2023, 99.0)) t(region, year, amount) WHERE year = $year" },
        ]),
    );
    write(
        dir,
        "sales.pnb",
        json!([
            { "kind": "markdown", "source": "# Sales\n\nBy <b>region</b>." },
            { "kind": "input", "name": "region", "source": "south", "input": { "type": "text" } },
            { "kind": "run", "source": "prep.pnb", "args": { "year": "2024" } },
            { "kind": "sql", "name": "picked", "source": "SELECT region, amount FROM sales WHERE region = $region" },
            { "kind": "sql", "source": "CREATE TABLE t AS SELECT range AS i FROM range(120)" },
            { "kind": "sql", "source": "SELECT i, i * 2 AS twice FROM t ORDER BY i", "view": { "hidden": ["twice"] } },
        ]),
    )
}

#[test]
fn runs_and_writes_an_html_report() {
    let dir = temp_dir();
    let notebook = sales(&dir);
    let report = dir.join("out.html");
    let code = run(&[
        notebook.to_str().unwrap(),
        "--run",
        "--report",
        report.to_str().unwrap(),
        "--rows",
        "5",
    ]);
    assert_eq!(code, 0);
    let html = std::fs::read_to_string(&report).unwrap();
    assert!(html.contains("<title>sales</title>"), "{html}");
    assert!(html.contains("default-src 'none'"), "{html}");
    assert!(!html.contains("<script"), "{html}");
    // the Markdown rendered, its HTML shown as text
    assert!(html.contains("<h1>Sales</h1>"), "{html}");
    assert!(html.contains("&lt;b&gt;region&lt;/b&gt;"), "{html}");
    assert!(html.contains("with $region = south"), "{html}");
    assert!(
        html.contains("<em>Runs the notebook</em> <code>prep.pnb</code>"),
        "{html}"
    );
    // the input the run cell gave the notebook it ran: 2024, not the 2023 saved there
    assert!(html.contains("<td>south</td><td class=\"num\">80.25</td>"), "{html}");
    assert!(html.contains("Done · 120 rows changed"), "{html}");
    assert!(html.contains("the first 5 of 120 rows"), "{html}");
    // a column the cell hides is left out
    assert!(!html.contains(">twice<"), "{html}");
}

#[test]
fn set_gives_an_input_and_markdown_reports() {
    let dir = temp_dir();
    let notebook = sales(&dir);
    let report = dir.join("out.md");
    let code = run(&[
        notebook.to_str().unwrap(),
        "--run",
        "--set",
        "region=north",
        "--report",
        report.to_str().unwrap(),
        "--no-sql",
    ]);
    assert_eq!(code, 0);
    let md = std::fs::read_to_string(&report).unwrap();
    assert!(md.starts_with("# sales\n\n# Sales"), "{md}");
    assert!(md.contains("**$region** = `north`"), "{md}");
    assert!(md.contains("| north | 120.50 |"), "{md}");
    assert!(!md.contains("```sql"), "{md}");
}

#[test]
fn a_failing_cell_stops_the_run() {
    let dir = temp_dir();
    let notebook = write(
        &dir,
        "bad.pnb",
        json!([
            { "kind": "sql", "source": "SELECT 1 AS one" },
            { "kind": "sql", "source": "SELECT nope" },
            { "kind": "sql", "source": "SELECT 2" },
        ]),
    );
    let report = dir.join("bad.md");
    let code = run(&[
        notebook.to_str().unwrap(),
        "--run",
        "--report",
        report.to_str().unwrap(),
    ]);
    assert_eq!(code, 1);
    let md = std::fs::read_to_string(&report).unwrap();
    assert!(md.contains("> Referenced column \"nope\" was not found"), "{md}");
    assert!(md.contains("(line 1, column 8)"), "{md}");
    assert!(md.ends_with("```sql\nSELECT 2\n```\n\n*Not run.*\n"), "{md}");
}

#[test]
fn refuses_what_it_cannot_run() {
    let dir = temp_dir();
    let notebook = sales(&dir);
    let path = notebook.to_str().unwrap();
    // an input the notebook doesn't have
    assert_eq!(run(&[path, "--run", "--set", "nope=1"]), 1);
    // a report of no format it writes
    assert_eq!(
        run(&[path, "--run", "--report", dir.join("out.txt").to_str().unwrap()]),
        1
    );
    // --run with no notebook, and --set without --run
    assert_eq!(run(&["--run"]), 1);
    assert_ne!(run(&[path, "--set", "region=north"]), 0);
    // nothing was written
    assert!(!dir.join("out.txt").exists());
}

//! A materialized result past the memory limit keeps its first rows in memory and writes the others to a temporary
//! file, as C++'s buffer-managed `ColumnDataCollection` does: the rows are those of the result without a limit, in
//! their order, read through chunks and single values, on one thread and on several, with strings and lists. The
//! file goes away with the result.

use pintail::{Connection, Database};

fn run(connection: &mut Connection, sql: &str) {
    connection.query(sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
}

const QUERY: &str = "SELECT i, 'a string that is not inlined, number ' || i AS s, [i % 7, i % 3] AS l, i * 2.5 AS d \
                     FROM range(600000) r(i) ORDER BY i";
const UNORDERED: &str = "SELECT i, 'a string that is not inlined, number ' || i AS s FROM t";

/// The values of every row, read a chunk at a time.
fn rows(result: &pintail::QueryResult) -> Vec<Vec<pintail::Value>> {
    let mut rows = Vec::new();
    for chunk in result.collection.chunks() {
        let chunk = chunk.unwrap();
        for i in 0..chunk.len() {
            rows.push((0..chunk.column_count()).map(|c| chunk.get_value(c, i)).collect());
        }
    }
    rows
}

fn spill_files(directory: &std::path::Path) -> usize {
    std::fs::read_dir(directory).map_or(0, |entries| entries.count())
}

#[test]
fn rows_past_the_memory_limit_are_those_without_one() {
    let directory = std::env::temp_dir().join(format!("pintail-result-spill-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let db = Database::open_in_memory().unwrap();
    let mut c = db.connect().unwrap();
    run(&mut c, &format!("SET temp_directory = '{}'", directory.display()));
    run(
        &mut c,
        "CREATE TABLE t AS SELECT i, 'a string that is not inlined, number ' || i AS s FROM range(600000) r(i)",
    );
    for threads in [1, 8] {
        run(&mut c, &format!("SET threads = {threads}"));
        for query in [QUERY, UNORDERED] {
            run(&mut c, "RESET memory_limit");
            let unlimited = c.query(query).unwrap();
            assert!(!unlimited.collection.is_offloaded(), "{query}");
            run(&mut c, "SET memory_limit = '20MB'");
            let limited = c.query(query).unwrap();
            assert!(
                limited.collection.is_offloaded(),
                "{query} on {threads} threads kept every row in memory"
            );
            assert!(spill_files(&directory) > 0);
            assert_eq!(limited.row_count(), 600000);
            // every row, chunk by chunk: the chunks in a file are those the query gave, which need not be full
            assert_eq!(rows(&limited), rows(&unlimited), "{query} on {threads} threads");
            // single values, in memory and in the file, in any order
            for row in [599999, 0, 300001, 2047, 2048, 599998, 1] {
                assert_eq!(
                    limited.collection.row(row).unwrap(),
                    unlimited.collection.row(row).unwrap()
                );
            }
            drop(limited);
            assert_eq!(spill_files(&directory), 0, "the file goes away with the result");
        }
    }
    run(&mut c, "RESET memory_limit");
    let _ = std::fs::remove_dir_all(&directory);
}

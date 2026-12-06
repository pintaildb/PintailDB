//! `http://` files read with SQL (docs/OBJECT_STORAGE_DESIGN.md, 4c): Parquet with range requests, CSV and JSON
//! whole, from a server of the test's own (`pintail_httpfs::test_server`); the `http_*` settings, which load httpfs as C++ autoloads it;
//! C++'s errors for a missing file and for a `*` in a URL.

use pintail::Database;
use pintail_httpfs::test_server::TestServer;
use std::sync::atomic::Ordering;

fn text(connection: &mut pintail::Connection, sql: &str) -> String {
    let result = connection.query(sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
    result.value(0, 0).try_to_string().unwrap()
}

#[test]
fn reads_parquet_csv_and_json_over_http() {
    let dir = std::env::temp_dir().join(format!("pintail-httpfs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let local = dir.to_str().unwrap();
    let database = Database::open_in_memory().unwrap();
    let mut connection = database.connect().unwrap();
    connection
        .query(&format!(
            "SET threads = 4; \
             COPY (SELECT range AS i, range % 7 AS g, repeat('x', 50) AS pad FROM range(200000)) \
                 TO '{local}/t.parquet' (ROW_GROUP_SIZE 20000); \
             COPY (SELECT range AS i FROM range(1000)) TO '{local}/t.csv'; \
             COPY (SELECT range AS i FROM range(1000)) TO '{local}/t.json'"
        ))
        .unwrap();
    let server = TestServer::start();
    for name in ["t.parquet", "t.csv", "t.json"] {
        server.put(name, std::fs::read(dir.join(name)).unwrap());
    }
    let parquet = server.url("t.parquet");
    let size = std::fs::metadata(dir.join("t.parquet")).unwrap().len() as usize;

    assert_eq!(
        text(&mut connection, &format!("SELECT sum(i) FROM '{parquet}'")),
        "19999900000"
    );
    // the parts of the file a query needs, not all of it: the footer (read ahead up to 256 KiB, as C++ does) and the
    // columns of the one row group the filter keeps
    server.behaviour.body_bytes.store(0, Ordering::SeqCst);
    assert_eq!(
        text(
            &mut connection,
            &format!("SELECT max(g) FROM read_parquet('{parquet}') WHERE i < 100")
        ),
        "6"
    );
    let read = server.behaviour.body_bytes.load(Ordering::SeqCst);
    assert!(read < size / 3, "read {read} bytes of {size}");
    assert_eq!(
        text(
            &mut connection,
            &format!("SELECT count(*) FROM parquet_metadata('{parquet}')")
        ),
        "30"
    );
    assert_eq!(
        text(
            &mut connection,
            &format!("SELECT sum(i) FROM '{}'", server.url("t.csv"))
        ),
        "499500"
    );
    assert_eq!(
        text(
            &mut connection,
            &format!("SELECT sum(i) FROM read_json('{}')", server.url("t.json"))
        ),
        "499500"
    );

    // C++'s errors
    let missing = server.url("missing.parquet");
    let error = connection
        .query(&format!("SELECT * FROM read_parquet('{missing}')"))
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains(&format!("HTTP HEAD error on '{missing}' (HTTP 404 Not Found)")),
        "{error}"
    );
    let error = connection
        .query(&format!("SELECT * FROM read_parquet('{}')", server.url("*.parquet")))
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("Globs (`*`) for generic HTTP file is are not supported"),
        "{error}"
    );

    // the settings, once the extension is loaded, reach the requests: a failing server is tried http_retries times
    connection
        .query("LOAD httpfs; SET http_retries = 0; SET http_retry_wait_ms = 1")
        .unwrap();
    assert_eq!(text(&mut connection, "SELECT current_setting('http_retries')"), "0");
    // without retries, a few failures (the size probe, the HEAD and the ranged GET it falls back to) fail the query
    server.behaviour.fail_next.store(4, Ordering::SeqCst);
    let error = connection
        .query(&format!("SELECT count(*) FROM '{}'", server.url("t.csv")))
        .err()
        .unwrap();
    assert!(error.to_string().contains("HTTP 503 Service Unavailable"), "{error}");
    server.behaviour.fail_next.store(0, Ordering::SeqCst);
    connection.query("SET http_retries = 3").unwrap();
    server.behaviour.fail_next.store(2, Ordering::SeqCst);
    assert_eq!(
        text(
            &mut connection,
            &format!("SELECT count(*) FROM '{}'", server.url("t.csv"))
        ),
        "1000"
    );

    // a disabled HTTP file system reads nothing
    connection.query("SET disabled_filesystems = 'HTTPFileSystem'").unwrap();
    let error = connection
        .query(&format!("SELECT count(*) FROM '{parquet}'"))
        .err()
        .unwrap();
    assert!(
        error
            .to_string()
            .contains("File system HTTPFileSystem has been disabled by configuration"),
        "{error}"
    );
    drop((connection, database));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_http_setting_loads_httpfs() {
    let database = Database::open_in_memory().unwrap();
    let mut connection = database.connect().unwrap();
    connection.query("SET http_timeout = 5").unwrap();
    assert_eq!(text(&mut connection, "SELECT current_setting('http_timeout')"), "5");
    connection.query("RESET http_retries").unwrap();
    assert_eq!(text(&mut connection, "SELECT current_setting('http_retries')"), "3");
}

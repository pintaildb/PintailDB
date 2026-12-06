//! `s3://` files read with SQL (docs/OBJECT_STORAGE_DESIGN.md, 4d), from the S3 of the test's own server
//! (`pintail_httpfs::test_server`), which checks every request's signature: credentials from a secret and from the
//! `s3_*` settings, a secret's scope, globs by listing (a page at a time), a region S3 corrects, and C++'s errors.

use pintail::Database;
use pintail_httpfs::test_server::{S3Credentials, TestServer};
use std::sync::atomic::Ordering;

fn text(connection: &mut pintail::Connection, sql: &str) -> String {
    let result = connection.query(sql).unwrap_or_else(|error| panic!("{sql}: {error}"));
    result.value(0, 0).try_to_string().unwrap()
}

fn error(connection: &mut pintail::Connection, sql: &str) -> String {
    connection
        .query(sql)
        .err()
        .unwrap_or_else(|| panic!("{sql} ran"))
        .to_string()
}

#[test]
fn reads_s3_files_with_signed_requests() {
    let dir = std::env::temp_dir().join(format!("pintail-s3-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let local = dir.to_str().unwrap().to_string();
    let database = Database::open_in_memory().unwrap();
    let mut connection = database.connect().unwrap();
    connection
        .query(&format!(
            "COPY (SELECT range AS i, range::VARCHAR AS s FROM range(200000)) TO '{local}/t.parquet' \
             (ROW_GROUP_SIZE 10000); \
             COPY (SELECT range AS i FROM range(1000)) TO '{local}/a.csv'; \
             COPY (SELECT range AS i FROM range(10)) TO '{local}/b.csv'"
        ))
        .unwrap();
    let server = TestServer::start();
    for (key, file) in [
        ("bucket/dir/t.parquet", "t.parquet"),
        ("bucket/dir/a.csv", "a.csv"),
        ("bucket/dir/sub/b.csv", "b.csv"),
        ("bucket/other/a b.csv", "a.csv"),
    ] {
        server.put(key, std::fs::read(format!("{local}/{file}")).unwrap());
    }
    *server.behaviour.credentials.lock().unwrap() = Some(S3Credentials {
        key_id: "key".into(),
        secret: "secret".into(),
        region: "eu-west-1".into(),
    });
    let port = server.port;
    let secret = |name: &str, secret: &str, region: &str, scope: &str| {
        format!(
            "CREATE OR REPLACE SECRET {name} (TYPE s3, KEY_ID 'key', SECRET '{secret}', REGION '{region}', \
             ENDPOINT '127.0.0.1:{port}', USE_SSL false, URL_STYLE 'path'{scope})"
        )
    };
    connection.query(&secret("s", "secret", "eu-west-1", "")).unwrap();

    // Parquet with range requests, and the secret's keys redacted
    assert_eq!(
        text(&mut connection, "SELECT sum(i) FROM 's3://bucket/dir/t.parquet'"),
        "19999900000"
    );
    assert_eq!(
        text(
            &mut connection,
            "SELECT secret_string FROM pintaildb_secrets() WHERE name = 's'"
        ),
        format!(
            "name=s;type=s3;provider=config;serializable=true;scope=s3://,s3n://,s3a://;endpoint=127.0.0.1:{port};\
             key_id=key;region=eu-west-1;secret=redacted;url_style=path;use_ssl=false"
        )
    );
    assert_eq!(
        text(&mut connection, "SELECT name FROM which_secret('s3://bucket/x', 's3')"),
        "s"
    );

    // globs list the bucket, a page at a time, and match a segment at a time
    server.behaviour.list_page_size.store(1, Ordering::SeqCst);
    assert_eq!(
        text(&mut connection, "SELECT sum(i) FROM read_csv('s3://bucket/dir/*.csv')"),
        "499500"
    );
    assert!(server.behaviour.lists.load(Ordering::SeqCst) >= 3);
    assert_eq!(
        text(
            &mut connection,
            "SELECT sum(i) FROM read_csv('s3://bucket/dir/**/*.csv')"
        ),
        "499545"
    );
    assert_eq!(
        text(
            &mut connection,
            "SELECT count(*) FROM read_csv('s3://bucket/other/a b.csv')"
        ),
        "1000"
    );
    assert_eq!(
        text(&mut connection, "SELECT count(*) FROM glob('s3://bucket/**')"),
        "4"
    );

    // a missing object is HEAD's 404
    assert_eq!(
        error(&mut connection, "SELECT * FROM 's3://bucket/none.parquet'"),
        "HTTP Error: HTTP HEAD error checking 's3://bucket/none.parquet' (HTTP 404 Not Found)"
    );

    // a secret signed for another region: S3 names the bucket's, and the request is sent again there
    connection.query(&secret("s", "secret", "us-east-1", "")).unwrap();
    assert_eq!(
        text(&mut connection, "SELECT count(*) FROM 's3://bucket/dir/a.csv'"),
        "1000"
    );

    // wrong keys: HEAD's 403, then the ranged GET's, with what S3 said
    connection.query(&secret("s", "wrong", "eu-west-1", "")).unwrap();
    assert_eq!(
        error(&mut connection, "SELECT count(*) FROM 's3://bucket/dir/a.csv'"),
        "HTTP Error: HTTP GET error reading 's3://bucket/dir/a.csv' (HTTP 403 Forbidden)\n\nSignatureDoesNotMatch: \
         SignatureDoesNotMatch & more\n\nAuthentication Failure - this is usually caused by invalid or missing \
         credentials.\n* Credentials are provided, but they did not work.\n* See \
         https://duckdb.org/docs/stable/extensions/httpfs/s3api.html"
    );

    // a secret whose scope is another bucket's is not used: the settings are
    connection
        .query(&secret("s", "secret", "eu-west-1", ", SCOPE 's3://elsewhere'"))
        .unwrap();
    assert!(
        error(&mut connection, "SELECT count(*) FROM 's3://bucket/dir/a.csv'").contains(
            "Authentication Failure - this is usually caused by invalid or missing credentials.\n* No \
                       credentials are provided."
        )
    );
    connection
        .query(&format!(
            "SET s3_access_key_id = 'key'; SET s3_secret_access_key = 'secret'; SET s3_region = 'eu-west-1'; \
             SET s3_endpoint = 'http://127.0.0.1:{port}'; SET s3_url_style = 'path'"
        ))
        .unwrap();
    assert_eq!(
        text(&mut connection, "SELECT count(*) FROM 's3://bucket/dir/a.csv'"),
        "1000"
    );
    assert!(
        error(&mut connection, "SET s3_url_style = 'sideways'")
            .contains("Invalid S3 URL style 'sideways': expected 'vhost', 'virtual', 'path', or an empty string")
    );
    assert!(
        error(&mut connection, "CREATE SECRET bad (TYPE s3, URL_STYLE 'sideways')").contains("Invalid S3 URL style")
    );
    // an R2 secret's account names its endpoint, path-style
    connection
        .query("CREATE SECRET r (TYPE r2, ACCOUNT_ID 'acct', KEY_ID 'k', SECRET 'x')")
        .unwrap();
    let r2 = text(
        &mut connection,
        "SELECT secret_string FROM pintaildb_secrets() WHERE name = 'r'",
    );
    assert!(
        r2.contains("endpoint=acct.r2.cloudflarestorage.com") && r2.contains("url_style=path"),
        "{r2}"
    );
    drop((connection, database));
    let _ = std::fs::remove_dir_all(&dir);
}

//! PintailDB's own Parquet page decoder (`parquet_native_decoder`) reads what the Arrow reader reads: files of every
//! type it decodes, with and without NULLs, dictionary and plain pages (and chunks that change from one to the
//! other), pages of both versions, several codecs and row group sizes, give the same rows and aggregates whether it
//! is on or off.

use pintaildb::{Connection, Database};

fn rows(conn: &mut Connection, sql: &str) -> Vec<String> {
    let result = conn.query(sql).unwrap_or_else(|e| panic!("{sql}: {e:?}"));
    (0..result.row_count())
        .map(|row| {
            (0..result.column_count())
                .map(|column| {
                    result
                        .value(column, row)
                        .try_to_string()
                        .unwrap_or_else(|_| "NULL".into())
                })
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect()
}

#[test]
fn native_decoder_reads_what_arrow_reads() {
    let mut conn = Database::open_in_memory().unwrap().connect().unwrap();
    conn.query(
        "CREATE TABLE t AS SELECT i AS id, \
         (i % 100)::TINYINT AS ti, (i % 30000)::SMALLINT AS si, (i * 7919 % 1000003)::INTEGER AS ii, \
         i * 1000000007 AS bi, (i % 200)::UTINYINT AS uti, (i % 60000)::USMALLINT AS usi, \
         (i * 3)::UINTEGER AS ui, (i * 5)::UBIGINT AS ubi, \
         CASE WHEN i % 9 = 0 THEN NULL ELSE (i % 50)::DECIMAL(4, 1) END AS d4, \
         (i * 13 % 100000)::DECIMAL(9, 2) AS d9, (i * 17)::DECIMAL(18, 3) AS d18, \
         CASE WHEN i % 4 = 0 THEN NULL ELSE i::DECIMAL(30, 2) END AS d30, \
         (i % 17)::FLOAT / 4 AS f, CASE WHEN i % 6 = 0 THEN NULL ELSE i::DOUBLE / 3 END AS x, \
         DATE '1992-01-01' + (i % 2500)::INTEGER AS dt, \
         CASE WHEN i % 5 = 0 THEN NULL ELSE i % 3 = 0 END AS b, i % 2 = 1 AS bb, \
         'mode ' || (i % 7) AS s, CASE WHEN i % 8 = 0 THEN NULL ELSE 'kind ' || (i % 3) END AS sn, \
         'unique comment ' || i || CASE WHEN i % 10 = 0 THEN ' ünïcødé ✓' ELSE '' END AS u, \
         CASE WHEN i % 3 = 0 THEN NULL ELSE 'v' || (i % 1500) END AS mixed, \
         CASE WHEN i % 1000 = 999 THEN 'rare' ELSE NULL END AS sparse \
         FROM range(30000) r(i)",
    )
    .unwrap();
    let writes = [
        "",
        ", COMPRESSION uncompressed",
        ", COMPRESSION snappy, ROW_GROUP_SIZE 2500",
        ", COMPRESSION zstd, ROW_GROUP_SIZE 7000",
        // dictionaries that fill up partway through a column chunk, whose later pages are plain
        ", DICTIONARY_SIZE_LIMIT 600, ROW_GROUP_SIZE 10000",
        ", PARQUET_VERSION 'V2'",
        ", PARQUET_VERSION 'V2', COMPRESSION uncompressed, ROW_GROUP_SIZE 3000",
    ];
    let queries = [
        "SELECT * FROM {} ORDER BY id",
        "SELECT count(*), sum(ti), sum(si), sum(ii), sum(bi), sum(uti), sum(usi), sum(ui), sum(ubi), sum(d4), \
         sum(d9), sum(d18), sum(d30), sum(f), sum(x), min(dt), max(dt), count(b), count(*) FILTER (WHERE b), \
         count(*) FILTER (WHERE bb) FROM {}",
        "SELECT s, sn, count(*), sum(d9), min(u), max(mixed) FROM {} GROUP BY s, sn ORDER BY s, sn NULLS FIRST",
        "SELECT mixed, count(*) FROM {} GROUP BY mixed ORDER BY mixed NULLS FIRST LIMIT 50",
        "SELECT sparse, count(*), min(id) FROM {} GROUP BY sparse ORDER BY sparse NULLS FIRST",
        "SELECT id, u, x, b FROM {} WHERE id % 997 = 5 ORDER BY id",
        "SELECT sn, avg(d4), count(x) FROM {} WHERE ii > 400000 GROUP BY sn ORDER BY sn NULLS FIRST",
        "SELECT count(*) FROM {} WHERE u LIKE '%✓'",
        "SELECT id, s FROM {} ORDER BY id LIMIT 3 OFFSET 29990",
    ];
    for (at, write) in writes.iter().enumerate() {
        let path = std::env::temp_dir().join(format!("pintaildb_native_{}_{at}.parquet", std::process::id()));
        conn.query(&format!("COPY t TO '{}' (FORMAT parquet{write})", path.display()))
            .unwrap_or_else(|e| panic!("{write}: {e:?}"));
        let scan = format!("read_parquet('{}')", path.display());
        for threads in [1, 4] {
            conn.query(&format!("SET threads = {threads}")).unwrap();
            for query in queries {
                let query = query.replace("{}", &scan);
                conn.query("SET parquet_native_decoder = false").unwrap();
                let arrow = rows(&mut conn, &query);
                conn.query("SET parquet_native_decoder = true").unwrap();
                let native = rows(&mut conn, &query);
                assert_eq!(native, arrow, "{write}, {threads} threads: {query}");
            }
        }
        // and what the table holds
        let of_file = rows(&mut conn, &format!("SELECT * FROM {scan} ORDER BY id"));
        let of_table = rows(&mut conn, "SELECT * FROM t ORDER BY id");
        assert_eq!(of_file, of_table, "{write}");
        std::fs::remove_file(&path).ok();
    }
}

/// A file whose columns are not all ones the decoder reads (a list, a timestamp) is read by the Arrow reader, and
/// so is every file once the setting is off; a scan of some of its columns reads those natively.
#[test]
fn other_columns_fall_back() {
    let mut conn = Database::open_in_memory().unwrap().connect().unwrap();
    let path = std::env::temp_dir().join(format!("pintaildb_native_fallback_{}.parquet", std::process::id()));
    conn.query(&format!(
        "COPY (SELECT i AS id, [i, i + 1] AS l, TIMESTAMP '2000-01-01' + INTERVAL (i) SECOND AS ts, \
         'name ' || (i % 4) AS s FROM range(5000) r(i)) TO '{}' (FORMAT parquet)",
        path.display()
    ))
    .unwrap();
    let scan = format!("read_parquet('{}')", path.display());
    for query in [
        format!("SELECT * FROM {scan} ORDER BY id LIMIT 4"),
        format!("SELECT sum(id), count(DISTINCT s) FROM {scan}"),
        format!("SELECT s, sum(len(l)), max(ts) FROM {scan} GROUP BY s ORDER BY s"),
    ] {
        conn.query("SET parquet_native_decoder = false").unwrap();
        let arrow = rows(&mut conn, &query);
        conn.query("SET parquet_native_decoder = true").unwrap();
        assert_eq!(rows(&mut conn, &query), arrow, "{query}");
    }
    std::fs::remove_file(&path).ok();
}

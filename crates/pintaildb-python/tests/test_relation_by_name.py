"""A relation named in SQL is read as its query, on a connection to its database."""

import pytest

import pintaildb


def test_relation_of_the_same_connection(con):
    rel1 = con.sql("SELECT 1 AS col1, 2 AS col2")  # noqa: F841
    rel2 = con.sql("SELECT 1 AS col1, 3 AS col3")  # noqa: F841
    assert con.sql("SELECT * FROM rel1 JOIN rel2 USING (col1)").fetchall() == [(1, 2, 3)]
    assert con.execute("SELECT col2 FROM rel1").fetchall() == [(2,)]


def test_alias_and_column_names(con):
    numbers = con.sql("SELECT * FROM range(4) t(i)")  # noqa: F841
    assert con.sql("SELECT n.i FROM numbers n WHERE n.i > 1 ORDER BY 1").fetchall() == [(2,), (3,)]
    assert con.sql("SELECT x FROM numbers AS n(x) ORDER BY x LIMIT 1").fetchall() == [(0,)]


def test_relation_reads_the_objects_it_was_made_with(con):
    pa = pytest.importorskip("pyarrow")

    def make():
        keys = pa.table({"k": [1, 2, 3]})  # noqa: F841
        return con.sql("SELECT k FROM keys")

    base = make()  # noqa: F841
    # `keys` is gone from every frame: the relation kept it
    assert con.sql("SELECT sum(k) FROM base").fetchone() == (6,)
    outer = con.sql("SELECT k * 2 AS d FROM base")
    assert sorted(outer.fetchall()) == [(2,), (4,), (6,)]
    # a relation over it runs again later, with what both read
    assert outer.aggregate("max(d)").fetchall() == [(6,)]


def test_relation_from_a_table_sees_new_rows(con):
    con.execute("CREATE TABLE t AS SELECT 1 AS i")
    rel = con.table("t")  # noqa: F841
    con.execute("INSERT INTO t VALUES (2)")
    assert con.execute("SELECT count(*) FROM rel").fetchone() == (2,)


def test_registered_relation(con):
    con.register("v", con.sql("SELECT 42 AS answer"))
    assert con.execute("SELECT answer FROM v").fetchone() == (42,)


def test_relation_of_a_cursor(con):
    con.execute("CREATE TABLE t AS SELECT 7 AS i")
    cursor = con.cursor()
    rel = cursor.table("t")  # noqa: F841
    assert con.execute("SELECT i FROM rel").fetchone() == (7,)


def test_relation_of_another_database(con):
    other = pintaildb.connect()
    rel = other.sql("SELECT 1 AS x")  # noqa: F841
    with pytest.raises(pintaildb.InvalidInputException, match="cannot be read on a connection to another database"):
        con.execute("SELECT * FROM rel")


def test_relation_of_a_closed_connection():
    first = pintaildb.connect()
    rel = first.sql("SELECT 1 AS x")  # noqa: F841
    second = first.cursor()
    first.close()
    with pytest.raises(pintaildb.InvalidInputException, match="is closed"):
        second.execute("SELECT * FROM rel")


def test_name_reused_for_a_relation_over_the_old_one(con):
    rel = con.sql("SELECT 42 AS a, 21 AS b")
    # `rel` in this query is the relation above, which it keeps, whatever `rel` is later
    rel = con.sql("SELECT a + a AS a, b + b AS b FROM rel")  # noqa: F841
    assert con.sql("SELECT a FROM rel").fetchall() == [(84,)]
    assert con.execute("SELECT b FROM rel").fetchall() == [(42,)]


def test_objects_of_a_relation_are_seen_only_in_its_query(con):
    pa = pytest.importorskip("pyarrow")

    def make():
        t = pa.table({"x": [1]})  # noqa: F841
        return con.sql("SELECT x FROM t")

    base = make()  # noqa: F841
    t = pa.table({"x": [10, 20]})  # noqa: F841
    # `t` here is this frame's; inside `base` it is the one `make` had
    assert con.sql("SELECT (SELECT sum(x) FROM t), (SELECT sum(x) FROM base)").fetchall() == [(30, 1)]

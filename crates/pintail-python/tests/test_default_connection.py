"""The module's default connection, and the module-level functions that run on it or on `connection=`."""

import pathlib
import threading

import pyarrow as pa
import pytest

import pintail


@pytest.fixture(autouse=True)
def fresh_default():
    """Each test starts with a default connection of its own."""
    pintail.set_default_connection(pintail.connect())
    yield
    pintail.default_connection().close()


def test_module_functions_share_the_default_connection():
    pintail.execute("CREATE TABLE t AS SELECT range AS i FROM range(5)")
    assert pintail.sql("SELECT sum(i) FROM t").fetchall() == [(10,)]
    assert pintail.execute("SELECT count(*) FROM t").fetchone() == (5,)
    assert pintail.table("t").aggregate("max(i)").fetchall() == [(4,)]
    assert pintail.default_connection().execute("SELECT count(*) FROM t").fetchall() == [(5,)]


def test_default_connection_is_one_connection():
    assert pintail.default_connection() is pintail.default_connection()
    assert pintail.connect(":default:") is pintail.default_connection()
    assert pintail.connect(":DEFAULT:") is pintail.default_connection()


def test_default_connection_takes_no_options():
    with pytest.raises(pintail.InvalidInputException, match="without additional options"):
        pintail.connect(":default:", read_only=True)
    with pytest.raises(pintail.InvalidInputException, match="without additional options"):
        pintail.connect(":default:", config={"threads": 1})


def test_fetch_functions_read_the_default_result():
    pintail.execute("SELECT * FROM range(4)")
    assert pintail.description()[0][0] == "range"
    assert pintail.rowcount() == -1
    assert pintail.fetchone() == (0,)
    assert pintail.fetchmany(2) == [(1,), (2,)]
    assert pintail.fetchall() == [(3,)]
    pintail.execute("SELECT 1 AS a")
    assert pintail.fetchdf()["a"].tolist() == [1]
    pintail.execute("SELECT 2 AS b")
    assert pintail.to_arrow_table().column("b").to_pylist() == [2]


def test_connection_keyword_picks_the_connection():
    con = pintail.connect()
    con.execute("CREATE TABLE only_here (x INTEGER)")
    assert pintail.sql("SELECT count(*) FROM only_here", connection=con).fetchall() == [(0,)]
    with pytest.raises(pintail.CatalogException):
        pintail.sql("SELECT count(*) FROM only_here")
    pintail.execute("INSERT INTO only_here VALUES (1), (2)", connection=con)
    assert pintail.execute("SELECT sum(x) FROM only_here", connection=con).fetchone() == (3,)
    con.close()


def test_set_default_connection():
    other = pintail.connect()
    other.execute("CREATE TABLE marker (x INTEGER)")
    pintail.set_default_connection(other)
    assert pintail.default_connection() is other
    assert pintail.sql("SELECT count(*) FROM marker").fetchall() == [(0,)]
    with pytest.raises(TypeError):
        pintail.set_default_connection("not a connection")


def test_a_closed_default_connection_is_replaced():
    pintail.execute("CREATE TABLE gone (x INTEGER)")
    first = pintail.default_connection()
    pintail.close()
    second = pintail.default_connection()
    assert second is not first
    # a new database in memory: what the closed one held is gone
    with pytest.raises(pintail.CatalogException):
        pintail.sql("SELECT * FROM gone")


def test_abort_drops_the_result_and_keeps_the_connection():
    con = pintail.default_connection()
    con.execute("SELECT * FROM range(10000000)")
    assert con.fetchone() == (0,)
    pintail.abort()
    with pytest.raises(pintail.Error, match="No open result set"):
        con.fetchall()
    assert pintail.execute("SELECT 42").fetchone() == (42,)


def test_transactions():
    pintail.execute("CREATE TABLE t (x INTEGER)")
    assert pintail.begin() is pintail.default_connection()
    pintail.execute("INSERT INTO t VALUES (1)")
    pintail.rollback()
    pintail.begin()
    pintail.execute("INSERT INTO t VALUES (2)")
    pintail.commit()
    pintail.checkpoint()
    assert pintail.sql("SELECT * FROM t").fetchall() == [(2,)]


def test_python_objects():
    frame = pa.table({"k": [1, 2, 2, 3], "v": ["a", "b", "c", "d"]})
    pintail.register("frame_view", frame)
    assert pintail.sql("SELECT count(*) FROM frame_view").fetchall() == [(4,)]
    pintail.unregister("frame_view")
    assert pintail.from_arrow(frame).aggregate("count(*)").fetchall() == [(4,)]
    assert pintail.arrow(frame).filter("k = 2").fetchall() == [(2, "b"), (2, "c")]
    pintail.execute("CREATE TABLE target (k BIGINT, v VARCHAR)")
    pintail.append("target", frame.to_pandas())
    assert pintail.sql("SELECT count(*) FROM target").fetchall() == [(4,)]


def test_relations_over_data_frames():
    pd = pytest.importorskip("pandas")
    frame = pd.DataFrame({"k": [1, 2, 2, 3], "v": [10, 20, 30, 40]})
    assert pintail.from_df(frame).fetchall() == [(1, 10), (2, 20), (2, 30), (3, 40)]
    assert pintail.df(frame).limit(1).fetchall() == [(1, 10)]
    assert pintail.filter(frame, "k = 2").fetchall() == [(2, 20), (2, 30)]
    assert pintail.filter(df=frame, filter_expr="k = 3").fetchall() == [(3, 40)]
    assert pintail.project(frame, "v * 2").order("1").fetchall() == [(20,), (40,), (60,), (80,)]
    assert pintail.aggregate(frame, "sum(v)").fetchall() == [(100,)]
    assert pintail.aggregate(frame, "k, sum(v)", "k").order("k").fetchall() == [(1, 10), (2, 50), (3, 40)]
    assert pintail.limit(frame, 2, 1).fetchall() == [(2, 20), (2, 30)]
    assert pintail.order(frame, "v DESC").limit(1).fetchall() == [(3, 40)]
    assert pintail.distinct(pd.DataFrame({"k": [1, 1, 2]})).order("k").fetchall() == [(1,), (2,)]
    assert pintail.alias(frame, "named").alias == "named"
    # with no DataFrame, df() is the result of the default connection
    pintail.execute("SELECT 7 AS seven")
    assert pintail.df()["seven"].tolist() == [7]


def test_files(tmp_path: pathlib.Path):
    path = tmp_path / "data.csv"
    path.write_text("a,b\n1,x\n2,y\n")
    assert pintail.read_csv(str(path)).fetchall() == [(1, "x"), (2, "y")]
    assert pintail.from_csv_auto(str(path)).fetchall() == [(1, "x"), (2, "y")]


def test_create_function():
    pintail.create_function("plus_one", lambda x: x + 1, [int], int)
    assert pintail.sql("SELECT plus_one(41)").fetchall() == [(42,)]


def test_connect_takes_a_path(tmp_path: pathlib.Path):
    con = pintail.connect(tmp_path / "file.db")
    con.execute("CREATE TABLE t AS SELECT 1 AS x")
    con.close()
    con = pintail.connect(str(tmp_path / "file.db"), read_only=True)
    assert con.execute("SELECT x FROM t").fetchall() == [(1,)]
    con.close()


def test_threads_get_one_default_connection():
    seen = []

    def take():
        seen.append(pintail.default_connection())

    pintail.default_connection().close()
    threads = [threading.Thread(target=take) for _ in range(8)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    assert all(con is seen[0] for con in seen)

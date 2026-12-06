"""Engine errors raise the exception of their kind."""

import pytest

import pintail


@pytest.mark.parametrize(
    "sql, exception",
    [
        ("SELECT * FROM no_such_table", pintail.CatalogException),
        ("SELECT no_such_column", pintail.BinderException),
        ("SELEC 1", pintail.ParserException),
        ("SELECT 'abc'::INTEGER", pintail.ConversionException),
        ("SELECT 300::TINYINT", pintail.ConversionException),
    ],
)
def test_error_kinds(con, sql, exception):
    with pytest.raises(exception):
        con.execute(sql)


def test_constraint(con):
    con.execute("CREATE TABLE t (i INT PRIMARY KEY)")
    con.execute("INSERT INTO t VALUES (1)")
    with pytest.raises(pintail.ConstraintException) as info:
        con.execute("INSERT INTO t VALUES (1)")
    assert isinstance(info.value, pintail.IntegrityError)


def test_message_points_at_query(con):
    with pytest.raises(pintail.CatalogException) as info:
        con.execute("SELECT * FROM no_such_table")
    message = str(info.value)
    assert "no_such_table" in message
    assert "LINE 1" in message


def test_error_clears_result(con):
    con.execute("SELECT 1")
    with pytest.raises(pintail.Error):
        con.execute("SELECT * FROM no_such_table")
    with pytest.raises(pintail.ProgrammingError):
        con.fetchall()


def test_unsupported_parameter(con):
    with pytest.raises(pintail.NotSupportedError):
        con.execute("SELECT ?", [object()])


def test_connection_usable_after_error(con):
    with pytest.raises(pintail.Error):
        con.execute("SELECT * FROM no_such_table")
    assert con.execute("SELECT 1").fetchone() == (1,)


def test_exceptions_exported():
    import pintail.exceptions

    for name in pintail.exceptions.__all__:
        assert name in pintail.__all__
        assert getattr(pintail, name) is getattr(pintail.exceptions, name)
    classes = {n for n, v in vars(pintail.exceptions).items() if isinstance(v, type) and issubclass(v, Exception)}
    assert classes == set(pintail.exceptions.__all__)

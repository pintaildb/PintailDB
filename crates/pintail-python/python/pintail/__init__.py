"""PintailDB: an in-process analytical SQL database.

    import pintail

    con = pintail.connect("analytics.db")      # pintail.connect() for a database in memory
    con.execute("SELECT 42 AS answer").fetchall()

The connection follows the Python DB API 2.0 (PEP 249) and is its own cursor.
"""

from __future__ import annotations

from importlib.metadata import PackageNotFoundError, version as _version

from pintail._pintail import Connection, Relation, connect
from pintail.exceptions import (
    Warning as Warning,
    Error as Error,
    InterfaceError as InterfaceError,
    DatabaseError as DatabaseError,
    DataError as DataError,
    OperationalError as OperationalError,
    IntegrityError as IntegrityError,
    InternalError as InternalError,
    ProgrammingError as ProgrammingError,
    NotSupportedError as NotSupportedError,
    CatalogException as CatalogException,
    BinderException as BinderException,
    ParserException as ParserException,
    InvalidInputException as InvalidInputException,
    PermissionException as PermissionException,
    DependencyException as DependencyException,
    ConstraintException as ConstraintException,
    ConversionException as ConversionException,
    OutOfRangeException as OutOfRangeException,
    DivideByZeroException as DivideByZeroException,
    SequenceException as SequenceException,
    TransactionException as TransactionException,
    IOException as IOException,
    InterruptException as InterruptException,
    OutOfMemoryException as OutOfMemoryException,
    SerializationException as SerializationException,
    NotImplementedException as NotImplementedException,
    InternalException as InternalException,
)

try:
    __version__ = _version("pintaildb")
except PackageNotFoundError:  # running from a source tree without installing
    __version__ = "0+unknown"

# PEP 249 module globals
apilevel = "2.0"
threadsafety = 1  # threads may share the module, not connections: use cursor() for a connection per thread
paramstyle = "qmark"  # `?`; `$1` and `$name` (with a dict) work too

__all__ = [
    "Connection",
    "Relation",
    "connect",
    "apilevel",
    "threadsafety",
    "paramstyle",
    "__version__",
    "Warning",
    "Error",
    "InterfaceError",
    "DatabaseError",
    "DataError",
    "OperationalError",
    "IntegrityError",
    "InternalError",
    "ProgrammingError",
    "NotSupportedError",
    "CatalogException",
    "BinderException",
    "ParserException",
    "InvalidInputException",
    "PermissionException",
    "DependencyException",
    "ConstraintException",
    "ConversionException",
    "OutOfRangeException",
    "DivideByZeroException",
    "SequenceException",
    "TransactionException",
    "IOException",
    "InterruptException",
    "OutOfMemoryException",
    "SerializationException",
    "NotImplementedException",
    "InternalException",
]

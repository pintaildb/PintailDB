//! `pintail._pintail`: the native part of the `pintail` Python package (`docs/PYTHON_PACKAGE_DESIGN.md`).
//! A DB-API 2.0 connection over the public `pintail` API. The package's Python layer (`python/pintail`) defines
//! the exceptions and `connect`'s documentation, and re-exports what is here.

mod arrow_io;
mod convert;
mod error;
mod params;
mod pytypes;
mod relation;
mod scan;
mod udf;

use arrow_io::ScanState;
use pintail::arrow::datatypes::SchemaRef;
use pintail::arrow::record_batch::RecordBatch;
use pintail::{Database, ErrorKind, LogicalType, QueryResult, Value};
use pyo3::prelude::*;
use pyo3::types::{PyCapsule, PyDict, PyList, PyTuple};
use pyo3_arrow::{PyRecordBatchReader, PyTable};
use pytypes::PyTypes;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// Python objects a query reads, by lowercase name.
pub(crate) type Objects = HashMap<String, Py<PyAny>>;

/// Rows per record batch of a fetched result.
const BATCH_ROWS: usize = 2048;

/// The rows of the last statement a connection ran, and how far fetching has got.
struct ResultSet {
    names: Vec<String>,
    types: Vec<LogicalType>,
    batches: Vec<RecordBatch>,
    /// the batch and the row in it that the next fetch starts at
    batch: usize,
    row: usize,
}

impl ResultSet {
    fn new(result: &QueryResult) -> pintail::Result<Self> {
        Ok(Self {
            names: result.names.clone(),
            types: result.types.clone(),
            batches: pintail::record_batches(result, BATCH_ROWS)?,
            batch: 0,
            row: 0,
        })
    }

    /// Up to `limit` more rows as tuples, a column of a batch at a time.
    fn fetch(&mut self, t: &PyTypes<'_>, limit: usize) -> PyResult<Vec<Py<PyAny>>> {
        let mut rows = Vec::new();
        while rows.len() < limit && self.batch < self.batches.len() {
            let batch = &self.batches[self.batch];
            let take = (batch.num_rows() - self.row).min(limit - rows.len());
            let part = batch.slice(self.row, take);
            let columns = part
                .columns()
                .iter()
                .zip(&self.types)
                .map(|(array, ty)| convert::column(t, ty, array.as_ref()))
                .collect::<PyResult<Vec<_>>>()?;
            let mut columns: Vec<_> = columns.into_iter().map(Vec::into_iter).collect();
            for _ in 0..take {
                let row = columns.iter_mut().map(|c| c.next().expect("a value per row"));
                rows.push(PyTuple::new(t.py, row)?.into_any().unbind());
            }
            self.row += take;
            if self.row == batch.num_rows() {
                self.batch += 1;
                self.row = 0;
            }
        }
        Ok(rows)
    }

    /// The rows not fetched yet, as record batches of their schema; fetching then has nothing left.
    fn take_remaining(&mut self) -> (SchemaRef, Vec<RecordBatch>) {
        let schema = self.batches[0].schema();
        let mut remaining = Vec::new();
        for (i, batch) in self.batches.iter().enumerate().skip(self.batch) {
            let start = if i == self.batch { self.row } else { 0 };
            remaining.push(batch.slice(start, batch.num_rows() - start));
        }
        self.batch = self.batches.len();
        self.row = 0;
        (schema, remaining)
    }
}

/// Rows per record batch of `fetch_record_batch` and the Arrow stream, by default (as in the C++ baseline).
pub(crate) const ARROW_BATCH_ROWS: usize = 1_000_000;

/// A connection to a PintailDB database, which is also its own DB-API cursor: `execute` runs a statement on it, and
/// `fetchone` / `fetchmany` / `fetchall` give the rows of the last one.
#[pyclass(frozen, module = "pintail", name = "Connection")]
pub struct PyConnection {
    database: Arc<Database>,
    /// `None` once closed
    connection: Mutex<Option<pintail::Connection>>,
    result: Mutex<Option<ResultSet>>,
    arraysize: AtomicUsize,
    /// what the connection's replacement scan reads Python objects from
    scans: Arc<ScanState>,
    /// stops the query running on the connection (Ctrl-C, `interrupt()`)
    interrupt: pintail::InterruptHandle,
}

/// How often a thread waiting for a query looks for Ctrl-C.
const SIGNAL_POLL: std::time::Duration = std::time::Duration::from_millis(50);

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// What a statement is run with: no parameters, parameters in order, or by name.
enum Parameters {
    None,
    Positional(Vec<Value>),
    Named(HashMap<String, Value>),
}

impl Parameters {
    fn from_py(t: &PyTypes<'_>, parameters: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let Some(parameters) = parameters.filter(|p| !p.is_none()) else {
            return Ok(Self::None);
        };
        if let Ok(dict) = parameters.cast::<PyDict>() {
            let mut named = HashMap::with_capacity(dict.len());
            for (key, value) in dict.iter() {
                let name: String = key.extract()?;
                named.insert(name.to_lowercase(), params::to_value(t, &value)?);
            }
            return Ok(Self::Named(named));
        }
        if parameters.is_instance_of::<pyo3::types::PyString>() {
            return Err(error::programming(
                t.py,
                "parameters must be a sequence or a dict, not a string",
            ));
        }
        let values = parameters
            .try_iter()?
            .map(|item| params::to_value(t, &item?))
            .collect::<PyResult<Vec<_>>>()?;
        Ok(Self::Positional(values))
    }
}

impl PyConnection {
    fn new(database: Arc<Database>, mut connection: pintail::Connection) -> Self {
        let scans = Arc::new(ScanState::default());
        let scan = scans.clone();
        connection.add_replacement(move |name| scan.scan(name));
        let interrupt = connection.interrupt_handle();
        Self {
            interrupt,
            database,
            connection: Mutex::new(Some(connection)),
            result: Mutex::new(None),
            arraysize: AtomicUsize::new(1),
            scans,
        }
    }

    /// Runs `work` on the engine's connection without the GIL. While it runs, the replacement scan can read
    /// `objects` (a relation's), then the variables of the Python code that called into the connection. Gives
    /// back, with the outcome, the objects the scan found in those variables.
    pub(crate) fn engine<T: Send>(
        &self,
        py: Python<'_>,
        objects: Option<&HashMap<String, Py<PyAny>>>,
        work: impl FnOnce(&mut pintail::Connection) -> pintail::Result<T> + Send,
    ) -> PyResult<(pintail::Result<T>, Objects)> {
        // a call from Rust code pushes no frame: frame 0 is the caller's
        let frame = py
            .import("sys")
            .and_then(|sys| sys.call_method1("_getframe", (0,)))
            .ok()
            .map(Bound::unbind);
        *lock(&self.scans.frame) = frame;
        *lock(&self.scans.scoped) = objects
            .map(|objects| objects.iter().map(|(k, v)| (k.clone(), v.clone_ref(py))).collect())
            .unwrap_or_default();
        *lock(&self.scans.captured) = Some(HashMap::new());
        let (outcome, signal) = self.run_interruptibly(py, work);
        let frame = lock(&self.scans.frame).take();
        let scoped = std::mem::take(&mut *lock(&self.scans.scoped));
        let captured = lock(&self.scans.captured).take().unwrap_or_default();
        scan::release(std::mem::take(&mut *lock(&self.scans.issued)));
        drop((frame, scoped));
        if let Some(signal) = signal {
            return Err(signal);
        }
        match outcome {
            Some(outcome) => Ok((outcome, captured)),
            None => Err(error::programming(py, "Connection already closed")),
        }
    }

    /// Runs `work` on a thread of its own while this one, without the GIL, waits for it, looking for Python
    /// signals (Ctrl-C) every [`SIGNAL_POLL`]. A signal's handler raising (`KeyboardInterrupt`) interrupts the
    /// query; once it has stopped, that exception is given back with the outcome.
    fn run_interruptibly<T: Send>(
        &self,
        py: Python<'_>,
        work: impl FnOnce(&mut pintail::Connection) -> pintail::Result<T> + Send,
    ) -> (Option<pintail::Result<T>>, Option<PyErr>) {
        let (done, finished) = std::sync::mpsc::channel::<()>();
        // a receiver can't be shared, so the waits borrow it through a lock
        let finished = Mutex::new(finished);
        let mut signal = None;
        let outcome = std::thread::scope(|scope| {
            let worker = scope.spawn(move || {
                let mut guard = lock(&self.connection);
                let outcome = guard.as_mut().map(work);
                drop(guard);
                let _ = done.send(());
                outcome
            });
            loop {
                let ended = py.detach(|| lock(&finished).recv_timeout(SIGNAL_POLL).is_ok());
                if ended || worker.is_finished() {
                    break;
                }
                if signal.is_none()
                    && let Err(e) = py.check_signals()
                {
                    self.interrupt.interrupt();
                    signal = Some(e);
                }
            }
            match worker.join() {
                Ok(outcome) => outcome,
                Err(panic) => std::panic::resume_unwind(panic),
            }
        });
        if signal.is_some() {
            self.interrupt.clear();
        }
        (outcome, signal)
    }

    /// Runs `sql` with `parameters`, and keeps its result for fetching.
    fn run(&self, py: Python<'_>, sql: &str, parameters: Parameters) -> PyResult<()> {
        self.run_many(py, sql, vec![parameters])
    }

    /// Runs `sql` with each of `parameters` in turn (prepared once), and keeps the last result for fetching.
    fn run_many(&self, py: Python<'_>, sql: &str, parameters: Vec<Parameters>) -> PyResult<()> {
        let (outcome, _) = self.engine(py, None, |connection| {
            let mut statement = None;
            let mut last = None;
            for parameters in parameters {
                let result = match parameters {
                    Parameters::None => connection.query(sql)?,
                    Parameters::Positional(values) => {
                        let statement = match &statement {
                            Some(statement) => statement,
                            None => statement.insert(connection.prepare(sql)?),
                        };
                        connection.execute(statement, &values)?
                    }
                    Parameters::Named(values) => {
                        let statement = match &statement {
                            Some(statement) => statement,
                            None => statement.insert(connection.prepare(sql)?),
                        };
                        connection.execute_named(statement, values)?
                    }
                };
                last = Some(result);
            }
            last.map(|result| ResultSet::new(&result)).transpose()
        })?;
        match outcome {
            Err(e) => {
                *lock(&self.result) = None;
                Err(error::engine(py, &e, Some(sql)))
            }
            Ok(result) => {
                *lock(&self.result) = result;
                Ok(())
            }
        }
    }

    /// Runs `sql`, which takes no parameters, and drops its result; an error of kind `quiet` is not one.
    fn run_ignoring(&self, py: Python<'_>, sql: &str, quiet: Option<ErrorKind>) -> PyResult<()> {
        let (outcome, _) = self.engine(py, None, |connection| connection.query(sql).map(drop))?;
        match outcome {
            Err(e) if Some(e.kind) == quiet => Ok(()),
            Err(e) => Err(error::engine(py, &e, Some(sql))),
            Ok(()) => Ok(()),
        }
    }

    /// The rows the last statement left to fetch, as Arrow record batches of `rows` rows.
    fn take_arrow(&self, py: Python<'_>, rows: usize) -> PyResult<(SchemaRef, Vec<RecordBatch>)> {
        if lock(&self.connection).is_none() {
            return Err(error::programming(py, "Connection already closed"));
        }
        let mut result = lock(&self.result);
        let result = result
            .as_mut()
            .ok_or_else(|| error::programming(py, "No open result set: run a statement with execute() first"))?;
        let (schema, batches) = result.take_remaining();
        let batches = py
            .detach(|| arrow_io::rechunk(&schema, batches, rows))
            .map_err(|e| error::raise(py, "InvalidInputException", e.to_string()))?;
        Ok((schema, batches))
    }

    fn fetch(&self, py: Python<'_>, limit: usize) -> PyResult<Vec<Py<PyAny>>> {
        if lock(&self.connection).is_none() {
            return Err(error::programming(py, "Connection already closed"));
        }
        let mut result = lock(&self.result);
        let result = result
            .as_mut()
            .ok_or_else(|| error::programming(py, "No open result set: run a statement with execute() first"))?;
        result.fetch(&PyTypes::new(py)?, limit)
    }
}

impl PyConnection {
    /// A relation of the table function `function` over `paths` with `options` (`name := value`).
    fn read_file(
        slf: &Bound<'_, Self>,
        function: &str,
        paths: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<relation::PyRelation> {
        let mut arguments = vec![sql_literal(paths)?];
        if let Some(options) = options {
            for (name, value) in options.iter() {
                let name: String = name.extract()?;
                arguments.push(format!("{} := {}", name, sql_literal(&value)?));
            }
        }
        let relation = pintail::Relation::from_sql(format!("SELECT * FROM {function}({})", arguments.join(", ")));
        relation::bind(slf.py(), slf, relation, relation::unnamed(), HashMap::new())
    }
}

/// A Python value as a SQL literal: a string, number, boolean or `None`, or a list or dict of them.
fn sql_literal(value: &Bound<'_, PyAny>) -> PyResult<String> {
    use pyo3::types::{PyBool, PyFloat, PyInt, PyString};
    if value.is_none() {
        return Ok("NULL".to_owned());
    }
    if value.is_instance_of::<PyBool>() {
        return Ok(value.extract::<bool>()?.to_string());
    }
    if value.is_instance_of::<PyInt>() || value.is_instance_of::<PyFloat>() {
        return value.str()?.extract();
    }
    if value.is_instance_of::<PyString>() {
        let text: String = value.extract()?;
        return Ok(format!("'{}'", text.replace('\'', "''")));
    }
    if let Ok(dict) = value.cast::<PyDict>() {
        let fields = dict
            .iter()
            .map(|(k, v)| {
                let key: String = k.str()?.extract()?;
                Ok(format!("'{}': {}", key.replace('\'', "''"), sql_literal(&v)?))
            })
            .collect::<PyResult<Vec<_>>>()?;
        return Ok(format!("{{{}}}", fields.join(", ")));
    }
    if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        let items = value
            .try_iter()?
            .map(|item| sql_literal(&item?))
            .collect::<PyResult<Vec<_>>>()?;
        return Ok(format!("[{}]", items.join(", ")));
    }
    // a path such as pathlib.Path, by its text
    let text: String = value.str()?.extract()?;
    Ok(format!("'{}'", text.replace('\'', "''")))
}

#[pymethods]
impl PyConnection {
    /// Runs one statement, or several separated by `;` (without parameters), and keeps the result of the last
    /// for `fetchone` / `fetchmany` / `fetchall`. `parameters` is a sequence for `?` and `$1`, or a dict for
    /// `$name`. Returns the connection.
    #[pyo3(signature = (query, parameters = None))]
    fn execute<'py>(
        slf: &Bound<'py, Self>,
        query: &str,
        parameters: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, Self>> {
        let py = slf.py();
        let parameters = Parameters::from_py(&PyTypes::new(py)?, parameters)?;
        slf.get().run(py, query, parameters)?;
        Ok(slf.clone())
    }

    /// Runs `query` once for each item of `parameters`. Returns the connection.
    fn executemany<'py>(
        slf: &Bound<'py, Self>,
        query: &str,
        parameters: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let py = slf.py();
        let t = PyTypes::new(py)?;
        let parameters = parameters
            .try_iter()?
            .map(|item| Parameters::from_py(&t, Some(&item?)))
            .collect::<PyResult<Vec<_>>>()?;
        if !parameters.is_empty() {
            slf.get().run_many(py, query, parameters)?;
        }
        Ok(slf.clone())
    }

    /// The next row as a tuple, or `None` after the last.
    fn fetchone(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        Ok(self.fetch(py, 1)?.pop().unwrap_or_else(|| py.None()))
    }

    /// Up to `size` more rows (`arraysize` when not given) as a list of tuples.
    #[pyo3(signature = (size = None))]
    fn fetchmany<'py>(&self, py: Python<'py>, size: Option<usize>) -> PyResult<Bound<'py, PyList>> {
        let size = size.unwrap_or_else(|| self.arraysize.load(Ordering::Relaxed));
        PyList::new(py, self.fetch(py, size)?)
    }

    /// The rows not fetched yet, as a list of tuples.
    fn fetchall<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyList>> {
        PyList::new(py, self.fetch(py, usize::MAX)?)
    }

    /// The columns of the last result, as 7-tuples `(name, type, None, None, None, None, None)`, the type as its
    /// SQL name; `None` before any statement.
    #[getter]
    fn description<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyList>>> {
        let result = lock(&self.result);
        let Some(result) = result.as_ref() else {
            return Ok(None);
        };
        let columns = result.names.iter().zip(&result.types).map(|(name, ty)| {
            (
                name.as_str(),
                ty.to_string(),
                py.None(),
                py.None(),
                py.None(),
                py.None(),
                py.None(),
            )
        });
        Ok(Some(PyList::new(py, columns)?))
    }

    /// Always -1, as in the C++ baseline: a result's row count is known only once it is fetched.
    #[getter]
    fn rowcount(&self) -> i64 {
        -1
    }

    /// How many rows `fetchmany` fetches by default.
    #[getter]
    fn get_arraysize(&self) -> usize {
        self.arraysize.load(Ordering::Relaxed)
    }

    #[setter]
    fn set_arraysize(&self, size: usize) {
        self.arraysize.store(size.max(1), Ordering::Relaxed);
    }

    /// A new connection to the same database, with its own transaction and result.
    fn cursor(&self, py: Python<'_>) -> PyResult<PyConnection> {
        if lock(&self.connection).is_none() {
            return Err(error::programming(py, "Connection already closed"));
        }
        let connection = self.database.connect().map_err(|e| error::engine(py, &e, None))?;
        Ok(PyConnection::new(self.database.clone(), connection))
    }

    /// Starts a transaction; until `commit` or `rollback`, statements are not committed one at a time.
    fn begin(&self, py: Python<'_>) -> PyResult<()> {
        self.run_ignoring(py, "BEGIN TRANSACTION", None)
    }

    /// Commits the transaction `begin` started; without one, does nothing.
    fn commit(&self, py: Python<'_>) -> PyResult<()> {
        self.run_ignoring(py, "COMMIT", Some(ErrorKind::Transaction))
    }

    /// Rolls back the transaction `begin` started; without one, does nothing.
    fn rollback(&self, py: Python<'_>) -> PyResult<()> {
        self.run_ignoring(py, "ROLLBACK", Some(ErrorKind::Transaction))
    }

    /// Closes the connection. The database closes with its last connection. Closing twice does nothing.
    fn close(&self, py: Python<'_>) {
        let connection = lock(&self.connection).take();
        *lock(&self.result) = None;
        lock(&self.scans.registered).clear();
        py.detach(|| drop(connection));
    }

    /// The rows not fetched yet as a `pyarrow.RecordBatchReader` of batches of `rows_per_batch` rows.
    #[pyo3(signature = (rows_per_batch = 1000000))] // ARROW_BATCH_ROWS, as a literal so the signature Python sees shows it
    fn fetch_record_batch<'py>(&self, py: Python<'py>, rows_per_batch: usize) -> PyResult<Bound<'py, PyAny>> {
        let (schema, batches) = self.take_arrow(py, rows_per_batch)?;
        PyRecordBatchReader::new(arrow_io::reader(schema, batches)).into_pyarrow(py)
    }

    /// The rows not fetched yet as a `pyarrow.Table`.
    #[pyo3(signature = (rows_per_batch = 1000000))] // ARROW_BATCH_ROWS, as a literal so the signature Python sees shows it
    fn arrow<'py>(&self, py: Python<'py>, rows_per_batch: usize) -> PyResult<Bound<'py, PyAny>> {
        let (schema, batches) = self.take_arrow(py, rows_per_batch)?;
        PyTable::try_new(batches, schema)?.into_pyarrow(py)
    }

    /// The same as `arrow`.
    #[pyo3(signature = (rows_per_batch = 1000000))] // ARROW_BATCH_ROWS, as a literal so the signature Python sees shows it
    fn fetch_arrow_table<'py>(&self, py: Python<'py>, rows_per_batch: usize) -> PyResult<Bound<'py, PyAny>> {
        self.arrow(py, rows_per_batch)
    }

    /// The rows not fetched yet as a `pandas.DataFrame` (through pyarrow).
    fn df<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.arrow(py, ARROW_BATCH_ROWS)?.call_method0("to_pandas")
    }

    /// The same as `df`.
    fn fetchdf<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.df(py)
    }

    /// The rows not fetched yet as a `polars.DataFrame`, read from the Arrow stream (no pyarrow needed).
    fn pl<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let polars = py.import("polars")?;
        let (schema, batches) = self.take_arrow(py, ARROW_BATCH_ROWS)?;
        let stream = Bound::new(py, PyRecordBatchReader::new(arrow_io::reader(schema, batches)))?;
        polars.getattr("DataFrame")?.call1((stream,))
    }

    /// The Arrow PyCapsule stream interface: any library that reads Arrow streams (pyarrow, Polars, ...) reads the
    /// rows not fetched yet from the connection itself, as in `polars.DataFrame(con.execute(...))`.
    #[pyo3(signature = (requested_schema = None))]
    fn __arrow_c_stream__<'py>(
        &self,
        py: Python<'py>,
        requested_schema: Option<Bound<'py, PyCapsule>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let (schema, batches) = self.take_arrow(py, ARROW_BATCH_ROWS)?;
        let stream = Bound::new(py, PyRecordBatchReader::new(arrow_io::reader(schema, batches)))?;
        stream.call_method1("__arrow_c_stream__", (requested_schema,))
    }

    /// Runs `query`. A query that returns rows (the last statement, when there are several) becomes a
    /// `Relation`, bound now and run when its rows are asked for; any other statement runs now, and gives `None`.
    fn sql(slf: &Bound<'_, Self>, query: &str) -> PyResult<Option<relation::PyRelation>> {
        let py = slf.py();
        let this = slf.get();
        let (outcome, _) = this.engine(py, None, |c| c.extract_statements(query))?;
        let mut statements = outcome.map_err(|e| error::engine(py, &e, Some(query)))?;
        let Some(last) = statements.pop() else {
            return Ok(None);
        };
        for statement in &statements {
            this.run_ignoring(py, statement, None)?;
        }
        let (properties, _) = this.engine(py, None, |c| Ok(c.statement_properties(&last)))?;
        let returns_rows = matches!(
            properties.ok().flatten(),
            Some(pintail::StatementProperties {
                return_type: pintail::StatementReturnType::QueryResult,
                ..
            })
        );
        if !returns_rows {
            this.run_ignoring(py, &last, None)?;
            return Ok(None);
        }
        let relation = pintail::Relation::from_sql(last);
        relation::bind(py, slf, relation, relation::unnamed(), HashMap::new()).map(Some)
    }

    /// The same as `sql`.
    fn query(slf: &Bound<'_, Self>, query: &str) -> PyResult<Option<relation::PyRelation>> {
        Self::sql(slf, query)
    }

    /// The same as `sql`.
    fn from_query(slf: &Bound<'_, Self>, query: &str) -> PyResult<Option<relation::PyRelation>> {
        Self::sql(slf, query)
    }

    /// The table or view `table_name` (`schema.name` for one in another schema) as a relation.
    fn table(slf: &Bound<'_, Self>, table_name: &str) -> PyResult<relation::PyRelation> {
        let (relation, alias) = match table_name.split_once('.') {
            Some((schema, name)) => (pintail::Relation::table_in(schema, name), name),
            None => (pintail::Relation::table(table_name), table_name),
        };
        relation::bind(slf.py(), slf, relation, alias.to_owned(), HashMap::new())
    }

    /// The same as `table`.
    fn view(slf: &Bound<'_, Self>, view_name: &str) -> PyResult<relation::PyRelation> {
        Self::table(slf, view_name)
    }

    /// A Python object that can be read as Arrow (pyarrow, pandas, Polars, ...) as a relation.
    fn from_arrow(slf: &Bound<'_, Self>, arrow_object: Bound<'_, PyAny>) -> PyResult<relation::PyRelation> {
        let py = slf.py();
        if !arrow_io::readable(&arrow_object) {
            let type_name = arrow_object.get_type().name()?;
            return Err(error::not_supported(
                py,
                format!("A {type_name} can not be read as Arrow"),
            ));
        }
        let alias = relation::unnamed();
        let objects = HashMap::from([(alias.clone(), arrow_object.unbind())]);
        relation::bind(py, slf, pintail::Relation::table(&alias), alias, objects)
    }

    /// The same as `from_arrow`, for a pandas DataFrame.
    fn from_df(slf: &Bound<'_, Self>, df: Bound<'_, PyAny>) -> PyResult<relation::PyRelation> {
        Self::from_arrow(slf, df)
    }

    /// The rows of the CSV file(s) `path_or_paths` as a relation; keyword arguments are `read_csv`'s options
    /// (`header=True`, `delim="|"`, `columns={"a": "INTEGER"}`, ...).
    #[pyo3(signature = (path_or_paths, **options))]
    fn read_csv(
        slf: &Bound<'_, Self>,
        path_or_paths: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<relation::PyRelation> {
        Self::read_file(slf, "read_csv", path_or_paths, options)
    }

    /// The rows of the Parquet file(s) `path_or_paths` as a relation; keyword arguments are `read_parquet`'s
    /// options.
    #[pyo3(signature = (path_or_paths, **options))]
    fn read_parquet(
        slf: &Bound<'_, Self>,
        path_or_paths: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<relation::PyRelation> {
        Self::read_file(slf, "read_parquet", path_or_paths, options)
    }

    /// The rows of the JSON file(s) `path_or_paths` as a relation; keyword arguments are `read_json`'s options.
    #[pyo3(signature = (path_or_paths, **options))]
    fn read_json(
        slf: &Bound<'_, Self>,
        path_or_paths: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<relation::PyRelation> {
        Self::read_file(slf, "read_json", path_or_paths, options)
    }

    /// Adds the rows of `data` to the table `table_name`: an object that can be read as Arrow (pyarrow, pandas,
    /// Polars, ...), whose columns go in order, or by name with `by_name`; or a list of row tuples. Returns the
    /// connection.
    #[pyo3(signature = (table_name, data, by_name = false))]
    fn append<'py>(
        slf: &Bound<'py, Self>,
        table_name: &str,
        data: &Bound<'py, PyAny>,
        by_name: bool,
    ) -> PyResult<Bound<'py, Self>> {
        let py = slf.py();
        let this = slf.get();
        if arrow_io::readable(data) {
            let (schema, batches) = arrow_io::read(py, data)?;
            let (names, types, chunks) = arrow_io::rows(&schema, &batches).map_err(|e| error::engine(py, &e, None))?;
            let by_name = if by_name { "BY NAME " } else { "" };
            let sql = format!("INSERT INTO {table_name} {by_name}SELECT * FROM appended_data");
            let chunks = Arc::try_unwrap(chunks).unwrap_or_else(|shared| (*shared).clone());
            let (outcome, _) = this.engine(py, None, |c| {
                c.append_query(&sql, "appended_data", names, types, chunks)
            })?;
            outcome.map_err(|e| error::engine(py, &e, Some(&sql)))?;
            return Ok(slf.clone());
        }
        if by_name {
            return Err(error::not_supported(
                py,
                "by_name needs data that can be read as Arrow, not rows",
            ));
        }
        let t = PyTypes::new(py)?;
        let rows = data
            .try_iter()?
            .map(|row| {
                row?.try_iter()?
                    .map(|value| params::to_value(&t, &value?))
                    .collect::<PyResult<Vec<_>>>()
            })
            .collect::<PyResult<Vec<_>>>()?;
        let (outcome, _) = this.engine(py, None, |c| {
            let mut appender = match table_name.split_once('.') {
                Some((schema, table)) => c.appender_in(Some(schema), table)?,
                None => c.appender(table_name)?,
            };
            for row in rows {
                appender.append_row(row)?;
            }
            appender.close()
        })?;
        outcome.map_err(|e| error::engine(py, &e, None))?;
        Ok(slf.clone())
    }

    /// Makes the Python callable `function` the SQL scalar function `name`. `parameters` (a list) and
    /// `return_type` are SQL types, as strings ("INTEGER") or Python types (`int`, `str`, `list[int]`, ...); left
    /// out, they come from the function's annotations. `type="native"` calls it once per row with Python values,
    /// `type="arrow"` once per chunk with a `pyarrow.Array` per argument. With `null_handling="default"` a row
    /// with a NULL argument is NULL without a call (native functions); `"special"` calls the function anyway.
    /// `exception_handling="return_null"` makes a row whose call raises NULL instead of failing the query.
    /// `side_effects=True` makes it volatile: it is called for every row, never folded or cached. Results go
    /// back through pyarrow, which must be installed. Returns the connection.
    #[pyo3(signature = (
        name, function, parameters = None, return_type = None, *, r#type = "native",
        null_handling = "default", exception_handling = "default", side_effects = false
    ))]
    #[allow(clippy::too_many_arguments)]
    fn create_function<'py>(
        slf: &Bound<'py, Self>,
        name: &str,
        function: Bound<'py, PyAny>,
        parameters: Option<Bound<'py, PyAny>>,
        return_type: Option<Bound<'py, PyAny>>,
        r#type: &str,
        null_handling: &str,
        exception_handling: &str,
        side_effects: bool,
    ) -> PyResult<Bound<'py, Self>> {
        let py = slf.py();
        let this = slf.get();
        if !function.is_callable() {
            return Err(pyo3::exceptions::PyTypeError::new_err("function must be callable"));
        }
        let kind = match r#type.to_lowercase().as_str() {
            "native" => udf::Kind::Native,
            "arrow" => udf::Kind::Arrow,
            other => {
                return Err(error::raise(
                    py,
                    "InvalidInputException",
                    format!("Unknown UDF type \"{other}\": use \"native\" or \"arrow\""),
                ));
            }
        };
        let special_handling = match null_handling.to_lowercase().as_str() {
            "default" => false,
            "special" => true,
            other => {
                return Err(error::raise(
                    py,
                    "InvalidInputException",
                    format!("Unknown null_handling \"{other}\": use \"default\" or \"special\""),
                ));
            }
        };
        let return_null_on_error = match exception_handling.to_lowercase().as_str() {
            "default" => false,
            "return_null" => true,
            other => {
                return Err(error::raise(
                    py,
                    "InvalidInputException",
                    format!("Unknown exception_handling \"{other}\": use \"default\" or \"return_null\""),
                ));
            }
        };
        // types left out come from the annotations
        let hints = if parameters.is_none() || return_type.is_none() {
            Some(py.import("typing")?.call_method1("get_type_hints", (&function,))?)
        } else {
            None
        };
        let parameter_specs: Vec<Bound<'py, PyAny>> = match parameters {
            Some(parameters) => parameters.try_iter()?.collect::<PyResult<_>>()?,
            None => {
                let signature = py.import("inspect")?.call_method1("signature", (&function,))?;
                let hints = hints.as_ref().expect("hints were read");
                let mut specs = Vec::new();
                for name in signature.getattr("parameters")?.try_iter()? {
                    let name = name?;
                    let hint = hints.get_item(&name).map_err(|_| {
                        pyo3::exceptions::PyTypeError::new_err(format!(
                            "parameter {name} has no annotation: give the parameters' types"
                        ))
                    })?;
                    specs.push(hint);
                }
                specs
            }
        };
        let return_spec = match return_type {
            Some(spec) => spec,
            None => hints
                .as_ref()
                .expect("hints were read")
                .get_item("return")
                .map_err(|_| {
                    pyo3::exceptions::PyTypeError::new_err("the function has no return annotation: give return_type")
                })?,
        };
        let mut texts = parameter_specs
            .iter()
            .map(udf::type_text)
            .collect::<PyResult<Vec<_>>>()?;
        texts.push(udf::type_text(&return_spec)?);
        // the engine reads the type names, as a CAST does
        let sql = format!(
            "SELECT {}",
            texts
                .iter()
                .map(|t| format!("NULL::{t}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let (outcome, _) = this.engine(py, None, |c| {
            let statement = c.prepare(&sql)?;
            Ok(statement
                .result_columns()
                .map(|(_, types)| types.to_vec())
                .unwrap_or_default())
        })?;
        let mut types = outcome.map_err(|e| error::engine(py, &e, Some(&sql)))?;
        let return_type = types.pop().expect("the return type was read");
        let function = Arc::new(udf::PythonFunction {
            name: name.to_owned(),
            function: function.unbind(),
            kind,
            return_type: return_type.clone(),
            special_handling,
            return_null_on_error,
        });
        let set = pintail::udf::ScalarUdfSet {
            name: name.to_owned(),
            functions: vec![pintail::udf::ScalarUdfOverload {
                name: name.to_owned(),
                arguments: types,
                varargs: None,
                return_type,
                special_handling,
                volatile: side_effects,
                function: Arc::new(udf::Udf(function)),
            }],
        };
        let (outcome, _) = this.engine(py, None, |c| c.register_scalar_functions(set))?;
        outcome.map_err(|e| error::engine(py, &e, None))?;
        Ok(slf.clone())
    }

    /// Stops the query running on this connection, from another thread; it fails with `InterruptException`.
    fn interrupt(&self) {
        self.interrupt.interrupt();
    }

    /// Makes `name` stand for `python_object` (a pandas, Polars or pyarrow object, or anything with an Arrow
    /// PyCapsule method) in this connection's queries, where no table or view has that name. Returns the
    /// connection.
    fn register<'py>(slf: &Bound<'py, Self>, name: &str, python_object: Bound<'py, PyAny>) -> Bound<'py, Self> {
        lock(&slf.get().scans.registered).insert(name.to_lowercase(), python_object.unbind());
        slf.clone()
    }

    /// Undoes `register`. Returns the connection.
    fn unregister<'py>(slf: &Bound<'py, Self>, name: &str) -> Bound<'py, Self> {
        lock(&slf.get().scans.registered).remove(&name.to_lowercase());
        slf.clone()
    }

    fn __enter__(slf: Bound<'_, Self>) -> Bound<'_, Self> {
        slf
    }

    #[pyo3(signature = (*_args))]
    fn __exit__(&self, py: Python<'_>, _args: &Bound<'_, PyTuple>) -> bool {
        self.close(py);
        false
    }

    fn __iter__(slf: Bound<'_, Self>) -> Bound<'_, Self> {
        slf
    }

    fn __next__(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        Ok(self.fetch(py, 1)?.pop())
    }
}

/// Opens the database at `database` (`:memory:` or an empty string for one in memory) and connects to it.
/// `config` holds settings to `SET` on the connection.
#[pyfunction]
#[pyo3(signature = (database = ":memory:", read_only = false, config = None))]
fn connect(
    py: Python<'_>,
    database: &str,
    read_only: bool,
    config: Option<&Bound<'_, PyDict>>,
) -> PyResult<PyConnection> {
    let opened = py.detach(|| -> pintail::Result<(Database, pintail::Connection)> {
        let database = if database.is_empty() || database == ":memory:" {
            Database::open_in_memory()?
        } else {
            Database::open(database, read_only)?
        };
        let mut connection = database.connect()?;
        // the table function the replacement scan reads Python objects with, for every connection of the database
        scan::register(&mut connection)?;
        Ok((database, connection))
    });
    let (database, connection) = opened.map_err(|e| error::engine(py, &e, None))?;
    let connection = PyConnection::new(Arc::new(database), connection);
    if let Some(config) = config {
        for (name, value) in config.iter() {
            let name: String = name.extract()?;
            let sql = format!("SET \"{}\" = {}", name.replace('"', "\"\""), setting_literal(&value)?);
            connection.run(py, &sql, Parameters::None)?;
        }
        *lock(&connection.result) = None;
    }
    Ok(connection)
}

/// A setting's value as a SQL literal.
fn setting_literal(value: &Bound<'_, PyAny>) -> PyResult<String> {
    if value.is_instance_of::<pyo3::types::PyBool>() {
        return Ok(value.extract::<bool>()?.to_string());
    }
    if value.is_instance_of::<pyo3::types::PyInt>() || value.is_instance_of::<pyo3::types::PyFloat>() {
        return value.str()?.extract();
    }
    let text: String = value.str()?.extract()?;
    Ok(format!("'{}'", text.replace('\'', "''")))
}

#[pymodule]
mod _pintail {
    #[pymodule_export]
    use super::relation::PyRelation;
    #[pymodule_export]
    use super::{PyConnection, connect};
}

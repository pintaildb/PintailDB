//! `pintaildb.Frame` and `pintaildb.Expr`: queries as method chains over typed expressions (`pintaildb::frame`),
//! as Polars writes them. A frame turns into SQL on its connection when its rows are asked for, and runs as a
//! `Relation` of that SQL, so every way a relation gives its rows works for a frame too.

use crate::error;
use crate::params::to_value;
use crate::pytypes::PyTypes;
use crate::relation::{self, PyRelation};
use crate::{PyConnection, sql_literal};
use pintaildb::frame::{self, ConcatHow, Expr, Frame, JoinHow, SortExpr};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use std::collections::HashMap;

/// An expression over the columns of a frame (`pintaildb.Expr`).
#[pyclass(frozen, module = "pintaildb", name = "Expr")]
#[derive(Clone)]
pub struct PyExpr(pub Expr);

/// A Python value as an expression: an `Expr` as it is, a string or any other value as a constant (`col("a") ==
/// "x"` compares with the text `x`).
fn operand(value: &Bound<'_, PyAny>) -> PyResult<Expr> {
    if let Ok(expr) = value.cast::<PyExpr>() {
        return Ok(expr.get().0.clone());
    }
    Ok(frame::lit(to_value(&PyTypes::new(value.py())?, value)?))
}

/// A Python value as an expression where a string names a column (`select("a", col("b"))`).
fn column_or_expr(value: &Bound<'_, PyAny>) -> PyResult<Expr> {
    if let Ok(name) = value.extract::<String>() {
        return Ok(frame::col(&name));
    }
    if let Ok(expr) = value.cast::<PyExpr>() {
        return Ok(expr.get().0.clone());
    }
    Err(pyo3::exceptions::PyTypeError::new_err(format!(
        "expected a column name or an Expr, got {}",
        value.get_type().name()?
    )))
}

/// Positional arguments, each one a value or a list of them, flattened.
fn flattened<'py>(args: &Bound<'py, PyTuple>) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let mut out = Vec::new();
    for arg in args.iter() {
        if arg.cast::<PyList>().is_ok() || arg.cast::<PyTuple>().is_ok() {
            out.extend(arg.try_iter()?.collect::<PyResult<Vec<_>>>()?);
        } else {
            out.push(arg);
        }
    }
    Ok(out)
}

fn exprs(args: &Bound<'_, PyTuple>, named: Option<&Bound<'_, PyDict>>) -> PyResult<Vec<Expr>> {
    let mut out: Vec<Expr> = flattened(args)?.iter().map(column_or_expr).collect::<PyResult<_>>()?;
    if let Some(named) = named {
        for (name, value) in named.iter() {
            let name: String = name.extract()?;
            out.push(operand(&value)?.alias(&name));
        }
    }
    Ok(out)
}

fn engine_error(py: Python<'_>, e: &pintaildb::Error) -> PyErr {
    error::engine(py, e, None)
}

#[pymethods]
impl PyExpr {
    fn __add__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone() + operand(other)?))
    }
    fn __radd__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(operand(other)? + self.0.clone()))
    }
    fn __sub__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone() - operand(other)?))
    }
    fn __rsub__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(operand(other)? - self.0.clone()))
    }
    fn __mul__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone() * operand(other)?))
    }
    fn __rmul__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(operand(other)? * self.0.clone()))
    }
    fn __truediv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone() / operand(other)?))
    }
    fn __rtruediv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(operand(other)? / self.0.clone()))
    }
    fn __floordiv__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(frame::call("//", [self.0.clone(), operand(other)?])))
    }
    fn __mod__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone() % operand(other)?))
    }
    fn __neg__(&self) -> Self {
        Self(-self.0.clone())
    }
    fn __invert__(&self) -> Self {
        Self(!self.0.clone())
    }
    fn __and__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone() & operand(other)?))
    }
    fn __rand__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(operand(other)? & self.0.clone()))
    }
    fn __or__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone() | operand(other)?))
    }
    fn __ror__(&self, other: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(operand(other)? | self.0.clone()))
    }

    fn __richcmp__(&self, other: &Bound<'_, PyAny>, op: pyo3::basic::CompareOp) -> PyResult<Self> {
        use pyo3::basic::CompareOp as Op;
        let (left, right) = (self.0.clone(), operand(other)?);
        Ok(Self(match op {
            Op::Eq => left.eq(right),
            Op::Ne => left.neq(right),
            Op::Lt => left.lt(right),
            Op::Le => left.lt_eq(right),
            Op::Gt => left.gt(right),
            Op::Ge => left.gt_eq(right),
        }))
    }

    /// An expression has no truth value: `a == b and c` would silently use one side. Use `&`, `|` and `~`.
    fn __bool__(&self) -> PyResult<bool> {
        Err(pyo3::exceptions::PyTypeError::new_err(
            "the truth value of an Expr is ambiguous: use & (and), | (or) and ~ (not) to combine expressions",
        ))
    }

    fn __repr__(&self) -> String {
        format!("<Expr {}>", self.0)
    }

    /// The expression as SQL.
    fn __str__(&self) -> String {
        self.0.to_string()
    }

    /// The same expression under another name.
    fn alias(&self, name: &str) -> Self {
        Self(self.0.clone().alias(name))
    }
    /// `CAST(self AS type)`, the type as SQL (`"BIGINT"`, `"DECIMAL(10, 2)"`).
    fn cast(&self, py: Python<'_>, dtype: &str) -> PyResult<Self> {
        Ok(Self(self.0.clone().cast_to(dtype).map_err(|e| engine_error(py, &e))?))
    }
    fn is_null(&self) -> Self {
        Self(self.0.clone().is_null())
    }
    fn is_not_null(&self) -> Self {
        Self(self.0.clone().is_not_null())
    }
    /// `self IN (values)`.
    fn is_in(&self, values: &Bound<'_, PyAny>) -> PyResult<Self> {
        let values: Vec<Expr> = values.try_iter()?.map(|v| operand(&v?)).collect::<PyResult<_>>()?;
        Ok(Self(self.0.clone().is_in(values)))
    }
    /// `self BETWEEN lower AND upper`.
    fn is_between(&self, lower: &Bound<'_, PyAny>, upper: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone().is_between(operand(lower)?, operand(upper)?)))
    }
    /// `other` where this is NULL.
    fn fill_null(&self, value: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self(self.0.clone().fill_null(operand(value)?)))
    }
    fn abs(&self) -> Self {
        Self(self.0.clone().abs())
    }
    #[pyo3(signature = (decimals = 0))]
    fn round(&self, decimals: i32) -> Self {
        Self(self.0.clone().round(decimals))
    }
    fn sum(&self) -> Self {
        Self(self.0.clone().sum())
    }
    fn mean(&self) -> Self {
        Self(self.0.clone().mean())
    }
    fn median(&self) -> Self {
        Self(self.0.clone().median())
    }
    fn min(&self) -> Self {
        Self(self.0.clone().min())
    }
    fn max(&self) -> Self {
        Self(self.0.clone().max())
    }
    /// The values that aren't NULL.
    fn count(&self) -> Self {
        Self(self.0.clone().count())
    }
    fn n_unique(&self) -> Self {
        Self(self.0.clone().n_unique())
    }
    fn first(&self) -> Self {
        Self(self.0.clone().first())
    }
    fn last(&self) -> Self {
        Self(self.0.clone().last())
    }
    fn std(&self) -> Self {
        Self(self.0.clone().std())
    }
    fn var(&self) -> Self {
        Self(self.0.clone().var())
    }
    /// The values as a list.
    fn implode(&self) -> Self {
        Self(self.0.clone().implode())
    }
}

/// A column by name.
#[pyfunction]
pub fn col(name: &str) -> PyExpr {
    PyExpr(frame::col(name))
}

/// A constant.
#[pyfunction]
pub fn lit(value: &Bound<'_, PyAny>) -> PyResult<PyExpr> {
    Ok(PyExpr(frame::lit(to_value(&PyTypes::new(value.py())?, value)?)))
}

/// The number of rows, named `len`.
#[pyfunction]
pub fn len() -> PyExpr {
    PyExpr(frame::len())
}

/// Every column (`*`).
#[pyfunction]
pub fn all() -> PyExpr {
    PyExpr(frame::all())
}

/// Every column but these.
#[pyfunction]
#[pyo3(signature = (*names))]
pub fn exclude(names: Vec<String>) -> PyExpr {
    PyExpr(frame::exclude(names.iter().map(String::as_str)))
}

/// A call of any function by name: an engine function, an extension's, or one made with `create_function`.
#[pyfunction]
#[pyo3(signature = (name, *args))]
pub fn call(name: &str, args: &Bound<'_, PyTuple>) -> PyResult<PyExpr> {
    let args: Vec<Expr> = args.iter().map(|a| operand(&a)).collect::<PyResult<_>>()?;
    Ok(PyExpr(frame::call(name, args)))
}

/// An expression written as SQL (`"price * qty"`).
#[pyfunction]
pub fn sql_expr(py: Python<'_>, text: &str) -> PyResult<PyExpr> {
    Ok(PyExpr(frame::sql_expr(text).map_err(|e| engine_error(py, &e))?))
}

/// `when(cond).then(value)`, more `.when(...).then(...)`, then `.otherwise(value)`.
#[pyfunction]
pub fn when(condition: &Bound<'_, PyAny>) -> PyResult<PyWhen> {
    Ok(PyWhen {
        checks: Vec::new(),
        pending: operand(condition)?,
    })
}

/// A `CASE` waiting for the value of its last condition.
#[pyclass(frozen, module = "pintaildb", name = "When")]
pub struct PyWhen {
    checks: Vec<(Expr, Expr)>,
    pending: Expr,
}

#[pymethods]
impl PyWhen {
    fn then(&self, value: &Bound<'_, PyAny>) -> PyResult<PyThen> {
        let mut checks = self.checks.clone();
        checks.push((self.pending.clone(), operand(value)?));
        Ok(PyThen { checks })
    }
}

/// A `CASE` whose conditions all have values: `.when(...)` adds one, `.otherwise(value)` ends it.
#[pyclass(frozen, module = "pintaildb", name = "Then")]
pub struct PyThen {
    checks: Vec<(Expr, Expr)>,
}

impl PyThen {
    fn build(&self, otherwise: Option<Expr>) -> Expr {
        let mut checks = self.checks.iter().cloned();
        let (condition, value) = checks.next().expect("a CASE has one condition at least");
        let mut then = frame::when(condition).then(value);
        for (condition, value) in checks {
            then = then.when(condition).then(value);
        }
        match otherwise {
            Some(value) => then.otherwise(value),
            None => then.end(),
        }
    }
}

#[pymethods]
impl PyThen {
    fn when(&self, condition: &Bound<'_, PyAny>) -> PyResult<PyWhen> {
        Ok(PyWhen {
            checks: self.checks.clone(),
            pending: operand(condition)?,
        })
    }
    fn otherwise(&self, value: &Bound<'_, PyAny>) -> PyResult<PyExpr> {
        Ok(PyExpr(self.build(Some(operand(value)?))))
    }
    /// The `CASE` with NULL where no condition holds.
    fn end(&self) -> PyExpr {
        PyExpr(self.build(None))
    }
    fn alias(&self, name: &str) -> PyExpr {
        PyExpr(self.build(None).alias(name))
    }
}

/// A query built a step at a time (`pintaildb.Frame`). Building one reads nothing; asking for its rows turns it
/// into SQL on its connection and runs it.
#[pyclass(frozen, module = "pintaildb", name = "Frame")]
pub struct PyFrame {
    connection: Py<PyConnection>,
    frame: Frame,
    /// the Python objects (dataframes, ...) the query reads, by name
    objects: HashMap<String, Py<PyAny>>,
}

impl PyFrame {
    pub fn new(connection: Py<PyConnection>, frame: Frame, objects: HashMap<String, Py<PyAny>>) -> Self {
        Self {
            connection,
            frame,
            objects,
        }
    }

    fn derive(&self, py: Python<'_>, frame: Frame, other: Option<&PyFrame>) -> PyResult<Self> {
        let mut objects: HashMap<String, Py<PyAny>> =
            self.objects.iter().map(|(k, v)| (k.clone(), v.clone_ref(py))).collect();
        if let Some(other) = other {
            if !other.connection.is(&self.connection) {
                return Err(error::raise(
                    py,
                    "InvalidInputException",
                    "Frames of two connections can't be combined",
                ));
            }
            objects.extend(other.objects.iter().map(|(k, v)| (k.clone(), v.clone_ref(py))));
        }
        Ok(Self::new(self.connection.clone_ref(py), frame, objects))
    }

    /// The frame's SQL, made on its connection, and the objects that binding it read.
    fn lower(&self, py: Python<'_>) -> PyResult<(String, HashMap<String, Py<PyAny>>)> {
        let frame = self.frame.clone();
        let (outcome, captured) = self
            .connection
            .get()
            .engine(py, Some(&self.objects), move |c| frame.to_sql(c))?;
        let sql = outcome.map_err(|e| engine_error(py, &e))?;
        let mut objects: HashMap<String, Py<PyAny>> =
            self.objects.iter().map(|(k, v)| (k.clone(), v.clone_ref(py))).collect();
        objects.extend(captured);
        Ok((sql, objects))
    }

    fn to_relation(&self, py: Python<'_>) -> PyResult<PyRelation> {
        let (sql, objects) = self.lower(py)?;
        relation::bind(
            py,
            self.connection.bind(py),
            pintaildb::Relation::from_sql(sql),
            relation::unnamed(),
            objects,
            Default::default(),
        )
    }

    /// Calls `method` of the frame's relation.
    fn relation_call<'py>(
        &self,
        py: Python<'py>,
        method: &str,
        args: impl pyo3::call::PyCallArgs<'py>,
        kwargs: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let relation = Bound::new(py, self.to_relation(py)?)?;
        relation.call_method(method, args, kwargs)
    }
}

fn sort_keys(
    by: &Bound<'_, PyTuple>,
    descending: Option<&Bound<'_, PyAny>>,
    nulls_last: bool,
) -> PyResult<Vec<SortExpr>> {
    let keys: Vec<Expr> = flattened(by)?.iter().map(column_or_expr).collect::<PyResult<_>>()?;
    let descending: Vec<bool> = match descending {
        None => vec![false; keys.len()],
        Some(flag) => match flag.extract::<bool>() {
            Ok(one) => vec![one; keys.len()],
            Err(_) => flag.extract()?,
        },
    };
    if descending.len() != keys.len() {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "descending has {} entries for {} sort keys",
            descending.len(),
            keys.len()
        )));
    }
    Ok(keys
        .into_iter()
        .zip(descending)
        .map(|(key, descending)| {
            let key = if descending { key.desc() } else { key.asc() };
            if nulls_last { key.nulls_last() } else { key }
        })
        .collect())
}

fn names(value: Option<&Bound<'_, PyAny>>) -> PyResult<Vec<String>> {
    match value {
        None => Ok(Vec::new()),
        Some(value) => match value.extract::<String>() {
            Ok(name) => Ok(vec![name]),
            Err(_) => value.extract(),
        },
    }
}

#[pymethods]
impl PyFrame {
    /// The rows where every predicate holds.
    #[pyo3(signature = (*predicates))]
    fn filter(&self, py: Python<'_>, predicates: &Bound<'_, PyTuple>) -> PyResult<Self> {
        let predicate = flattened(predicates)?
            .iter()
            .map(operand)
            .collect::<PyResult<Vec<_>>>()?
            .into_iter()
            .reduce(|a, b| a & b)
            .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("filter() needs a predicate"))?;
        self.derive(py, self.frame.filter(predicate), None)
    }

    /// These columns or expressions, in this order; `name=expr` names one.
    #[pyo3(signature = (*exprs, **named))]
    fn select(&self, py: Python<'_>, exprs: &Bound<'_, PyTuple>, named: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        let exprs = self::exprs(exprs, named)?;
        self.derive(py, self.frame.select(exprs), None)
    }

    /// Adds columns, or replaces those of the same name in place; `name=expr` names one.
    #[pyo3(signature = (*exprs, **named))]
    fn with_columns(
        &self,
        py: Python<'_>,
        exprs: &Bound<'_, PyTuple>,
        named: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Self> {
        let exprs = self::exprs(exprs, named)?;
        self.derive(py, self.frame.with_columns(exprs), None)
    }

    /// Every column but these.
    #[pyo3(signature = (*columns))]
    fn drop(&self, py: Python<'_>, columns: &Bound<'_, PyTuple>) -> PyResult<Self> {
        let names: Vec<String> = flattened(columns)?
            .iter()
            .map(|c| c.extract())
            .collect::<PyResult<_>>()?;
        self.derive(py, self.frame.drop(names.iter().map(String::as_str)), None)
    }

    /// Renames columns, `{old: new}`, keeping their place.
    fn rename(&self, py: Python<'_>, mapping: HashMap<String, String>) -> PyResult<Self> {
        let pairs: Vec<(&str, &str)> = mapping.iter().map(|(o, n)| (o.as_str(), n.as_str())).collect();
        self.derive(py, self.frame.rename(pairs), None)
    }

    /// Groups the rows by these keys; `.agg(...)` gives one row per group.
    #[pyo3(signature = (*keys))]
    fn group_by(&self, py: Python<'_>, keys: &Bound<'_, PyTuple>) -> PyResult<PyGroupBy> {
        let keys = self::exprs(keys, None)?;
        Ok(PyGroupBy {
            frame: self.derive(py, self.frame.clone(), None)?,
            keys,
        })
    }

    /// Sorts by these keys; `descending` is one flag or one per key, NULLs come first unless `nulls_last`.
    #[pyo3(signature = (*by, descending = None, nulls_last = false))]
    fn sort(
        &self,
        py: Python<'_>,
        by: &Bound<'_, PyTuple>,
        descending: Option<&Bound<'_, PyAny>>,
        nulls_last: bool,
    ) -> PyResult<Self> {
        let keys = sort_keys(by, descending, nulls_last)?;
        self.derive(py, self.frame.sort(keys), None)
    }

    /// The first `n` rows.
    fn limit(&self, py: Python<'_>, n: u64) -> PyResult<Self> {
        self.derive(py, self.frame.limit(n), None)
    }

    /// The first `n` rows.
    #[pyo3(signature = (n = 5))]
    fn head(&self, py: Python<'_>, n: u64) -> PyResult<Self> {
        self.derive(py, self.frame.head(n), None)
    }

    /// `length` rows (or all) after the first `offset`.
    #[pyo3(signature = (offset, length = None))]
    fn slice(&self, py: Python<'_>, offset: u64, length: Option<u64>) -> PyResult<Self> {
        self.derive(py, self.frame.slice(offset, length), None)
    }

    /// The distinct rows, or one row per distinct value of `subset`.
    #[pyo3(signature = (subset = None))]
    fn unique(&self, py: Python<'_>, subset: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let subset = subset.map(|s| names(Some(s))).transpose()?;
        let refs: Option<Vec<&str>> = subset.as_ref().map(|s| s.iter().map(String::as_str).collect());
        self.derive(py, self.frame.unique(refs.as_deref()), None)
    }

    /// Joins `other` where `on` (or `left_on` and `right_on`) are equal. `how` is `inner`, `left`, `right`, `full`,
    /// `semi`, `anti` or `cross`; a right column whose name the left has gets `suffix`.
    #[pyo3(signature = (other, on = None, how = "inner", *, left_on = None, right_on = None, suffix = "_right"))]
    #[allow(clippy::too_many_arguments)]
    fn join(
        &self,
        py: Python<'_>,
        other: &PyFrame,
        on: Option<&Bound<'_, PyAny>>,
        how: &str,
        left_on: Option<&Bound<'_, PyAny>>,
        right_on: Option<&Bound<'_, PyAny>>,
        suffix: &str,
    ) -> PyResult<Self> {
        let refuse = |message: String| error::raise(py, "InvalidInputException", message);
        let how = match how.to_lowercase().as_str() {
            "inner" => JoinHow::Inner,
            "left" => JoinHow::Left,
            "right" => JoinHow::Right,
            "full" | "outer" => JoinHow::Full,
            "semi" => JoinHow::Semi,
            "anti" => JoinHow::Anti,
            "cross" => {
                if on.is_some() || left_on.is_some() || right_on.is_some() {
                    return Err(refuse("a cross join takes no keys".into()));
                }
                return self.derive(py, self.frame.cross_join(&other.frame), Some(other));
            }
            other => {
                return Err(refuse(format!(
                    "Unsupported join type \"{other}\": use inner, left, right, full, semi, anti or cross"
                )));
            }
        };
        let (left, right) = match (on, left_on, right_on) {
            (Some(on), None, None) => {
                let on = names(Some(on))?;
                (on.clone(), on)
            }
            (None, Some(l), Some(r)) => (names(Some(l))?, names(Some(r))?),
            _ => return Err(refuse("join needs on=, or left_on= and right_on=".into())),
        };
        let left: Vec<&str> = left.iter().map(String::as_str).collect();
        let right: Vec<&str> = right.iter().map(String::as_str).collect();
        let joined = self.frame.join_with_suffix(&other.frame, &left, &right, how, suffix);
        self.derive(py, joined, Some(other))
    }

    /// The SQL the frame stands for.
    fn sql(&self, py: Python<'_>) -> PyResult<String> {
        Ok(self.lower(py)?.0)
    }

    /// The optimized plan.
    fn explain(&self, py: Python<'_>) -> PyResult<String> {
        let frame = self.frame.clone();
        let (outcome, _) = self
            .connection
            .get()
            .engine(py, Some(&self.objects), move |c| frame.explain(c))?;
        outcome.map_err(|e| engine_error(py, &e))
    }

    /// The names of the columns, found by binding the query, not running it.
    #[getter]
    fn columns(&self, py: Python<'_>) -> PyResult<Vec<String>> {
        Ok(self.to_relation(py)?.names().to_vec())
    }

    /// The SQL types of the columns, by name.
    #[getter]
    fn schema<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let relation = self.to_relation(py)?;
        let schema = PyDict::new(py);
        for (name, ty) in relation.names().iter().zip(relation.logical_types()) {
            schema.set_item(name, ty.to_string())?;
        }
        Ok(schema)
    }

    /// A `Relation` of the frame's query, for everything a relation does (`write_parquet`, `create`, ...).
    fn relation(&self, py: Python<'_>) -> PyResult<PyRelation> {
        self.to_relation(py)
    }

    /// Runs the query: its rows as a pyarrow Table.
    fn collect<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.relation_call(py, "to_arrow_table", (), None)
    }

    /// The rows as a pyarrow Table.
    fn to_arrow<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.relation_call(py, "to_arrow_table", (), None)
    }

    /// The rows as a pandas DataFrame.
    fn to_pandas<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.relation_call(py, "df", (), None)
    }

    /// The rows as a Polars DataFrame.
    fn to_polars<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.relation_call(py, "pl", (), None)
    }

    /// The rows as tuples.
    fn fetchall<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.relation_call(py, "fetchall", (), None)
    }

    /// Prints the first rows as a table.
    #[pyo3(signature = (max_rows = 20))]
    fn show(&self, py: Python<'_>, max_rows: usize) -> PyResult<()> {
        self.relation_call(py, "show", (max_rows,), None).map(drop)
    }

    /// Writes the rows to a Parquet file; keyword arguments are `Relation.write_parquet`'s.
    #[pyo3(signature = (file_name, **options))]
    fn write_parquet(
        &self,
        py: Python<'_>,
        file_name: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<()> {
        self.relation_call(py, "write_parquet", (file_name,), options).map(drop)
    }

    /// Writes the rows to a CSV file; keyword arguments are `Relation.write_csv`'s.
    #[pyo3(signature = (file_name, **options))]
    fn write_csv(
        &self,
        py: Python<'_>,
        file_name: &Bound<'_, PyAny>,
        options: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<()> {
        self.relation_call(py, "write_csv", (file_name,), options).map(drop)
    }

    /// The Arrow PyCapsule stream of the rows, so pyarrow, Polars and pandas read a frame directly.
    #[pyo3(signature = (requested_schema = None))]
    fn __arrow_c_stream__<'py>(
        &self,
        py: Python<'py>,
        requested_schema: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.relation_call(py, "__arrow_c_stream__", (requested_schema,), None)
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        match self.lower(py) {
            Ok((sql, _)) => format!("<Frame {sql}>"),
            Err(_) => "<Frame>".into(),
        }
    }
}

/// A `group_by` waiting for its aggregates.
#[pyclass(frozen, module = "pintaildb", name = "GroupBy")]
pub struct PyGroupBy {
    frame: PyFrame,
    keys: Vec<Expr>,
}

#[pymethods]
impl PyGroupBy {
    /// One row per group: the keys, then these aggregates; `name=expr` names one.
    #[pyo3(signature = (*aggregates, **named))]
    fn agg(
        &self,
        py: Python<'_>,
        aggregates: &Bound<'_, PyTuple>,
        named: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<PyFrame> {
        let aggregates = exprs(aggregates, named)?;
        let frame = self.frame.frame.group_by(self.keys.clone()).agg(aggregates);
        self.frame.derive(py, frame, None)
    }
}

/// These frames' rows one after the other: `how="vertical"` matches columns by position, `"diagonal"` by name.
#[pyfunction]
#[pyo3(signature = (frames, how = "vertical"))]
pub fn concat(py: Python<'_>, frames: Vec<Bound<'_, PyFrame>>, how: &str) -> PyResult<PyFrame> {
    let how = match how {
        "vertical" => ConcatHow::Vertical,
        "diagonal" => ConcatHow::Diagonal,
        other => {
            return Err(error::raise(
                py,
                "InvalidInputException",
                format!("Unsupported concat \"{other}\": use vertical or diagonal"),
            ));
        }
    };
    let Some((first, rest)) = frames.split_first() else {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "concat() needs one frame at least",
        ));
    };
    let first = first.get();
    let mut objects: HashMap<String, Py<PyAny>> = first
        .objects
        .iter()
        .map(|(k, v)| (k.clone(), v.clone_ref(py)))
        .collect();
    for frame in rest {
        let frame = frame.get();
        if !frame.connection.is(&first.connection) {
            return Err(error::raise(
                py,
                "InvalidInputException",
                "Frames of two connections can't be combined",
            ));
        }
        objects.extend(frame.objects.iter().map(|(k, v)| (k.clone(), v.clone_ref(py))));
    }
    let combined = Frame::concat(frames.iter().map(|f| f.get().frame.clone()), how);
    Ok(PyFrame::new(first.connection.clone_ref(py), combined, objects))
}

/// A frame over the source of a connection: a table or view by name (`"schema.name"` too), a `Relation`, or an
/// object that can be read as Arrow (pyarrow, pandas, Polars, ...).
pub fn frame_of(connection: &Bound<'_, PyConnection>, source: &Bound<'_, PyAny>) -> PyResult<PyFrame> {
    let py = connection.py();
    let unbound = connection.clone().unbind();
    if let Ok(name) = source.extract::<String>() {
        let frame = match name.split_once('.') {
            Some((schema, table)) => Frame::table_in(&[schema], table),
            None => Frame::table(&name),
        };
        return Ok(PyFrame::new(unbound, frame, HashMap::new()));
    }
    if let Ok(relation) = source.cast::<PyRelation>() {
        let (_, sql, objects, has_values) = relation.get().source();
        if has_values {
            return Err(error::not_supported(
                py,
                "A relation made with params= can't become a frame: run it, or give the values in the SQL",
            ));
        }
        let frame = Frame::sql(sql).map_err(|e| engine_error(py, &e))?;
        let objects = objects.iter().map(|(k, v)| (k.clone(), v.clone_ref(py))).collect();
        return Ok(PyFrame::new(unbound, frame, objects));
    }
    if crate::arrow_io::readable(source) {
        let alias = relation::unnamed();
        let objects = HashMap::from([(alias.clone(), source.clone().unbind())]);
        return Ok(PyFrame::new(unbound, Frame::table(&alias), objects));
    }
    Err(pyo3::exceptions::PyTypeError::new_err(format!(
        "a frame reads a table name, a Relation or an Arrow-readable object, not a {}",
        source.get_type().name()?
    )))
}

/// A frame of the table function `function` over `paths`, with `options` (`name := value`).
pub fn scan_of(
    connection: &Bound<'_, PyConnection>,
    function: &str,
    paths: &Bound<'_, PyAny>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<PyFrame> {
    let py = connection.py();
    let mut arguments = vec![sql_literal(paths)?];
    if let Some(options) = options {
        for (name, value) in options.iter() {
            let name: String = name.extract()?;
            arguments.push(format!("{} := {}", name, sql_literal(&value)?));
        }
    }
    let frame =
        Frame::sql(&format!("SELECT * FROM {function}({})", arguments.join(", "))).map_err(|e| engine_error(py, &e))?;
    Ok(PyFrame::new(connection.clone().unbind(), frame, HashMap::new()))
}

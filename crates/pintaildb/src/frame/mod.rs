//! Frames ([`Frame`]): queries written as method chains over typed expressions ([`Expr`]), as Polars and Spark write
//! them, instead of SQL text.
//!
//! A frame is a description of a query: building one reads no data and needs no connection. Asking for its rows
//! ([`Frame::collect`], [`Frame::to_arrow`], ...) turns it into the parser's own statement ([`ast::SelectStatement`])
//! and runs that as SQL with the same text would run, so the optimizer and executor treat both alike.
//!
//! ```no_run
//! # fn main() -> pintaildb::Result<()> {
//! use pintaildb::frame::{col, lit, Frame};
//! let db = pintaildb::Database::open_in_memory()?;
//! let mut conn = db.connect()?;
//! let revenue = Frame::scan_parquet("orders.parquet")
//!     .filter(col("status").eq(lit("shipped")))
//!     .with_columns([(col("price") * col("qty")).alias("total")])
//!     .group_by(["region"])
//!     .agg([col("total").sum().alias("revenue"), col("id").count().alias("orders")])
//!     .sort([col("revenue").desc()])
//!     .collect(&mut conn)?;
//! # Ok(()) }
//! ```
//!
//! The design is in `docs/DATAFRAME_DESIGN.md`.

mod expr;

pub use expr::{Expr, Literalish, SortExpr, Then, When, all, call, col, exclude, len, lit, sql_expr, when};

use crate::ast::{
    self, ExprKind, QueryNode, QueryNodeKind, SelectNode, SelectStatement, Statement, TableRef, TableRefKind,
};
use crate::{ArrowStreamItem, Connection, Error, ErrorKind, LogicalType, QueryResult, Result};
use std::sync::Arc;

impl From<&str> for Expr {
    /// A column by name.
    fn from(name: &str) -> Self {
        col(name)
    }
}

impl From<String> for Expr {
    fn from(name: String) -> Self {
        col(&name)
    }
}

/// How [`Frame::join`] matches rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinHow {
    /// Rows with a match on both sides.
    Inner,
    /// Every left row, with its matches or NULLs.
    Left,
    /// Every right row, with its matches or NULLs.
    Right,
    /// Every row of both sides. Both sides' key columns are kept (the right one with the suffix).
    Full,
    /// Left rows that have a match, once each, with only the left columns.
    Semi,
    /// Left rows that have no match, with only the left columns.
    Anti,
}

/// How [`Frame::concat`] puts frames together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcatHow {
    /// One after the other, columns matched by position (`UNION ALL`).
    Vertical,
    /// Columns matched by name; a column one frame lacks is NULL in its rows (`UNION ALL BY NAME`).
    Diagonal,
}

/// A query built a step at a time. Cheap to clone; it holds no connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    node: Arc<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    /// A query as the parser gives it: a table, a table function, a SELECT written as SQL.
    Query(QueryNode),
    Filter(Frame, Expr),
    Select(Frame, Vec<Expr>),
    WithColumns(Frame, Vec<Expr>),
    Drop(Frame, Vec<String>),
    Rename(Frame, Vec<(String, String)>),
    Aggregate {
        input: Frame,
        keys: Vec<Expr>,
        aggregates: Vec<Expr>,
    },
    Sort(Frame, Vec<SortExpr>),
    Slice {
        input: Frame,
        offset: u64,
        length: Option<u64>,
    },
    Unique(Frame, Option<Vec<String>>),
    Join {
        left: Frame,
        right: Frame,
        left_on: Vec<String>,
        right_on: Vec<String>,
        how: JoinHow,
        suffix: String,
    },
    CrossJoin {
        left: Frame,
        right: Frame,
        suffix: String,
    },
    Concat(Vec<Frame>, ConcatHow),
}

/// A `group_by` waiting for its aggregates.
#[derive(Debug, Clone)]
pub struct GroupBy {
    frame: Frame,
    keys: Vec<Expr>,
}

impl GroupBy {
    /// One row per group: the keys, then the aggregates.
    pub fn agg<E: Into<Expr>>(self, aggregates: impl IntoIterator<Item = E>) -> Frame {
        self.frame.wrap(Node::Aggregate {
            input: self.frame.clone(),
            keys: self.keys,
            aggregates: aggregates.into_iter().map(Into::into).collect(),
        })
    }
}

fn star_select(from_table: TableRef) -> QueryNode {
    SelectNode {
        select_list: vec![ast::Expr::star()],
        from_table,
        ..SelectNode::default()
    }
    .into()
}

impl Frame {
    fn new(node: Node) -> Self {
        Self { node: Arc::new(node) }
    }

    fn wrap(&self, node: Node) -> Self {
        Self::new(node)
    }

    /// The rows of a table or view.
    pub fn table(name: &str) -> Self {
        Self::table_in(&[], name)
    }

    /// The rows of a table or view in a schema (`["main"]`) or a catalog and schema (`["db", "main"]`).
    pub fn table_in(qualification: &[&str], name: &str) -> Self {
        let name = ast::QualifiedName {
            qualification: qualification.iter().map(|q| q.to_string()).collect(),
            name: name.to_string(),
        };
        let table = TableRefKind::BaseTable { name, at_clause: None };
        Self::new(Node::Query(star_select(table.into())))
    }

    /// The rows of a SELECT written as SQL, parsed now with the default parser settings.
    pub fn sql(query: &str) -> Result<Self> {
        let mut statements = pintaildb_parser::parse_ast(query)?;
        match (statements.pop(), statements.is_empty()) {
            (Some(Statement::Select(select)), true) => Ok(Self::from_statement(select)),
            _ => Err(Error::new(
                ErrorKind::InvalidInput,
                format!("Frame::sql takes one SELECT, got \"{query}\""),
            )),
        }
    }

    /// The rows of a parsed SELECT.
    pub fn from_statement(statement: SelectStatement) -> Self {
        Self::new(Node::Query(statement.node))
    }

    /// The rows of a table function: `scan("read_csv", [lit("a.csv")], [("header", lit(true))])`.
    pub fn scan<'a>(
        function: &str,
        args: impl IntoIterator<Item = Expr>,
        options: impl IntoIterator<Item = (&'a str, Expr)>,
    ) -> Self {
        let mut call = ast::FunctionExpr::new(function, args.into_iter().map(|a| a.to_ast()).collect());
        call.args
            .extend(options.into_iter().map(|(name, value)| ast::FunctionArgument {
                name: name.to_string(),
                expr: value.to_ast(),
            }));
        let table = TableRefKind::TableFunction {
            function: Box::new(call.into()),
            with_ordinality: false,
        };
        Self::new(Node::Query(star_select(table.into())))
    }

    /// The rows of Parquet files: a path, a glob (`data/*.parquet`) or a URL.
    pub fn scan_parquet(path: &str) -> Self {
        Self::scan("read_parquet", [lit(path)], [])
    }

    /// The rows of CSV files, with the dialect sniffed.
    pub fn scan_csv(path: &str) -> Self {
        Self::scan("read_csv", [lit(path)], [])
    }

    /// The rows of JSON files.
    pub fn scan_json(path: &str) -> Self {
        Self::scan("read_json", [lit(path)], [])
    }

    /// Rows of constants, with the names of their columns (`VALUES`).
    pub fn values(rows: impl IntoIterator<Item = Vec<Expr>>, names: &[&str]) -> Self {
        let rows = rows
            .into_iter()
            .map(|row| row.into_iter().map(|e| e.to_ast()).collect())
            .collect();
        let mut table: TableRef = TableRefKind::ExpressionList(rows).into();
        table.alias = "values".into();
        table.column_name_alias = names.iter().map(|n| n.to_string()).collect();
        Self::new(Node::Query(star_select(table)))
    }

    /// The rows where `predicate` is true (`WHERE`).
    pub fn filter(&self, predicate: Expr) -> Self {
        self.wrap(Node::Filter(self.clone(), predicate))
    }

    /// These expressions as the columns, in this order (`SELECT`). A string is a column by name.
    pub fn select<E: Into<Expr>>(&self, exprs: impl IntoIterator<Item = E>) -> Self {
        self.wrap(Node::Select(self.clone(), exprs.into_iter().map(Into::into).collect()))
    }

    /// Adds columns, or replaces those of the same name where they are. Each expression needs a name (a column it
    /// starts from, or an alias).
    pub fn with_columns(&self, exprs: impl IntoIterator<Item = Expr>) -> Self {
        self.wrap(Node::WithColumns(self.clone(), exprs.into_iter().collect()))
    }

    /// Every column but these (`* EXCLUDE`).
    pub fn drop<'a>(&self, names: impl IntoIterator<Item = &'a str>) -> Self {
        self.wrap(Node::Drop(
            self.clone(),
            names.into_iter().map(str::to_string).collect(),
        ))
    }

    /// Renames columns, `(old, new)`, keeping their place (`* RENAME`).
    pub fn rename<'a>(&self, pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let pairs = pairs
            .into_iter()
            .map(|(old, new)| (old.to_string(), new.to_string()))
            .collect();
        self.wrap(Node::Rename(self.clone(), pairs))
    }

    /// Groups the rows by these keys; [`GroupBy::agg`] gives a row per group.
    pub fn group_by<E: Into<Expr>>(&self, keys: impl IntoIterator<Item = E>) -> GroupBy {
        GroupBy {
            frame: self.clone(),
            keys: keys.into_iter().map(Into::into).collect(),
        }
    }

    /// Sorts by these keys, the first one first (`ORDER BY`). A string or an [`Expr`] sorts ascending;
    /// [`Expr::desc`] descending.
    pub fn sort<S: Into<SortExpr>>(&self, by: impl IntoIterator<Item = S>) -> Self {
        self.wrap(Node::Sort(self.clone(), by.into_iter().map(Into::into).collect()))
    }

    /// The first `n` rows (`LIMIT`).
    pub fn limit(&self, n: u64) -> Self {
        self.slice(0, Some(n))
    }

    /// The first `n` rows (`LIMIT`).
    pub fn head(&self, n: u64) -> Self {
        self.limit(n)
    }

    /// `length` rows (or all) after the first `offset` (`LIMIT ... OFFSET ...`).
    pub fn slice(&self, offset: u64, length: Option<u64>) -> Self {
        self.wrap(Node::Slice {
            input: self.clone(),
            offset,
            length,
        })
    }

    /// The distinct rows (`DISTINCT`), or one row for each distinct value of `subset` (`DISTINCT ON`).
    pub fn unique(&self, subset: Option<&[&str]>) -> Self {
        let subset = subset.map(|names| names.iter().map(|n| n.to_string()).collect());
        self.wrap(Node::Unique(self.clone(), subset))
    }

    /// Joins `other` where `left_on` equals `right_on`, column by column. The right side's key columns are left
    /// out (but for [`JoinHow::Full`]), and a right column whose name the left has gets the suffix `_right`.
    pub fn join(&self, other: &Frame, left_on: &[&str], right_on: &[&str], how: JoinHow) -> Self {
        self.join_with_suffix(other, left_on, right_on, how, "_right")
    }

    /// [`Frame::join`] with another suffix for clashing right columns.
    pub fn join_with_suffix(
        &self,
        other: &Frame,
        left_on: &[&str],
        right_on: &[&str],
        how: JoinHow,
        suffix: &str,
    ) -> Self {
        self.wrap(Node::Join {
            left: self.clone(),
            right: other.clone(),
            left_on: left_on.iter().map(|n| n.to_string()).collect(),
            right_on: right_on.iter().map(|n| n.to_string()).collect(),
            how,
            suffix: suffix.to_string(),
        })
    }

    /// Every row of this frame with every row of `other`.
    pub fn cross_join(&self, other: &Frame) -> Self {
        self.wrap(Node::CrossJoin {
            left: self.clone(),
            right: other.clone(),
            suffix: "_right".into(),
        })
    }

    /// These frames' rows one after the other.
    pub fn concat(frames: impl IntoIterator<Item = Frame>, how: ConcatHow) -> Self {
        Self::new(Node::Concat(frames.into_iter().collect(), how))
    }

    /// The statement this frame stands for. Steps that need the columns of their input (`with_columns`, `join`)
    /// bind it on `conn` to find them.
    pub fn to_statement(&self, conn: &mut Connection) -> Result<SelectStatement> {
        let mut lowering = Lowering { conn, next_alias: 0 };
        Ok(SelectStatement {
            node: lowering.query(self)?,
        })
    }

    /// The SQL this frame stands for.
    pub fn to_sql(&self, conn: &mut Connection) -> Result<String> {
        Ok(self.to_statement(conn)?.to_string())
    }

    /// Runs the query.
    pub fn collect(&self, conn: &mut Connection) -> Result<QueryResult> {
        let statement = self.to_statement(conn)?;
        conn.query_statement(Statement::Select(statement))
    }

    /// Runs the query and gives its rows as Arrow record batches of up to `batch_rows` rows.
    pub fn to_arrow(&self, conn: &mut Connection, batch_rows: usize) -> Result<Vec<arrow::record_batch::RecordBatch>> {
        let statement = self.to_statement(conn)?;
        conn.query_statement_arrow(Statement::Select(statement), batch_rows)
    }

    /// Runs the query and gives `on_item` its schema, then a record batch at a time while it runs.
    pub fn stream_arrow(
        &self,
        conn: &mut Connection,
        on_item: impl FnMut(ArrowStreamItem) -> Result<()>,
    ) -> Result<()> {
        let statement = self.to_statement(conn)?;
        conn.query_statement_arrow_stream(Statement::Select(statement), on_item)
    }

    /// The names and types of the columns, found by binding the query, not running it.
    pub fn schema(&self, conn: &mut Connection) -> Result<Vec<(String, LogicalType)>> {
        let statement = self.to_statement(conn)?;
        schema_of(conn, statement)
    }

    /// The names of the columns, found by binding the query.
    pub fn columns(&self, conn: &mut Connection) -> Result<Vec<String>> {
        Ok(self.schema(conn)?.into_iter().map(|(name, _)| name).collect())
    }

    /// The optimized plan, as `EXPLAIN` shows it.
    pub fn explain(&self, conn: &mut Connection) -> Result<String> {
        let statement = Statement::Explain {
            statement: Box::new(Statement::Select(self.to_statement(conn)?)),
            explain_type: ast::ExplainType::Standard,
            format: "default".into(),
        };
        let result = conn.query_statement(statement)?;
        let column = result.column_count().saturating_sub(1);
        let mut out = String::new();
        for row in 0..result.row_count() {
            out += &result.value(column, row).try_to_string()?;
        }
        Ok(out)
    }
}

fn schema_of(conn: &mut Connection, statement: SelectStatement) -> Result<Vec<(String, LogicalType)>> {
    let prepared = conn.prepare_parsed(Statement::Select(statement))?;
    let (names, types) = prepared
        .result_columns()
        .ok_or_else(|| Error::new(ErrorKind::Internal, "a SELECT has result columns"))?;
    Ok(names.iter().cloned().zip(types.iter().cloned()).collect())
}

/// Turning a frame into a statement.
struct Lowering<'c> {
    conn: &'c mut Connection,
    next_alias: usize,
}

/// A query that is a `SELECT *` of a table, a table function or a subquery, with at most a WHERE: a step over it
/// can change its select list, or add to its WHERE, instead of selecting from it.
fn is_open(query: &QueryNode) -> bool {
    let QueryNodeKind::Select(select) = &query.kind else {
        return false;
    };
    query.modifiers.is_empty()
        && query.cte_map.0.is_empty()
        && select.select_list.len() == 1
        && select.select_list[0].is_empty_star()
        && select.groups.group_expressions.is_empty()
        && select.groups.grouping_sets.is_empty()
        && select.having.is_none()
        && select.qualify.is_none()
        && select.sample.is_none()
        && !select.force_aggregates
}

/// A SELECT whose select list and WHERE a step may set: `query`'s own when it is open, else a new one over it.
fn over(query: QueryNode) -> SelectNode {
    if is_open(&query)
        && let QueryNodeKind::Select(select) = query.kind
    {
        return *select;
    }
    SelectNode {
        select_list: vec![ast::Expr::star()],
        from_table: TableRef::subquery(SelectStatement { node: query }),
        ..SelectNode::default()
    }
}

fn and(left: Option<Box<ast::Expr>>, right: ast::Expr) -> Box<ast::Expr> {
    Box::new(match left {
        None => right,
        Some(left) => ExprKind::Conjunction {
            and: true,
            children: vec![*left, right],
        }
        .into(),
    })
}

fn integer(n: u64) -> Box<ast::Expr> {
    Box::new(ast::Expr::constant(ast::Literal::number(n.to_string())))
}

fn column(qualifier: &str, name: &str) -> ast::Expr {
    ast::Expr::column(vec![qualifier.to_string(), name.to_string()])
}

fn has_name(names: &[String], name: &str) -> bool {
    names.iter().any(|n| n.eq_ignore_ascii_case(name))
}

fn star_columns(names: &[String]) -> Vec<ast::QualifiedColumnName> {
    names
        .iter()
        .map(|name| ast::QualifiedColumnName {
            qualification: Vec::new(),
            column: name.clone(),
        })
        .collect()
}

impl Lowering<'_> {
    fn alias(&mut self) -> String {
        let alias = format!("_f{}", self.next_alias);
        self.next_alias += 1;
        alias
    }

    /// The names of `query`'s columns.
    fn names(&mut self, query: &QueryNode) -> Result<Vec<String>> {
        let schema = schema_of(self.conn, SelectStatement { node: query.clone() })?;
        Ok(schema.into_iter().map(|(name, _)| name).collect())
    }

    /// `query` as an entry of a FROM clause, named `alias`: its table or table function when it is a plain scan.
    fn table_ref(query: QueryNode, alias: &str) -> TableRef {
        let plain = is_open(&query)
            && matches!(&query.kind, QueryNodeKind::Select(s) if s.where_clause.is_none()
                && s.from_table.alias.is_empty()
                && matches!(s.from_table.kind, TableRefKind::BaseTable { .. } | TableRefKind::TableFunction { .. }));
        let mut table = match query.kind {
            QueryNodeKind::Select(select) if plain => select.from_table,
            kind => TableRef::subquery(SelectStatement {
                node: QueryNode { kind, ..query },
            }),
        };
        table.alias = alias.to_string();
        table
    }

    fn query(&mut self, frame: &Frame) -> Result<QueryNode> {
        Ok(match &*frame.node {
            Node::Query(query) => query.clone(),
            Node::Filter(input, predicate) => {
                let mut select = over(self.query(input)?);
                select.where_clause = Some(and(select.where_clause.take(), predicate.to_ast()));
                select.into()
            }
            Node::Select(input, exprs) => {
                let mut select = over(self.query(input)?);
                select.select_list = exprs.iter().map(Expr::select_item).collect();
                select.into()
            }
            Node::WithColumns(input, exprs) => {
                let query = self.query(input)?;
                let names = self.names(&query)?;
                let mut star = ast::StarExpr::default();
                let mut added = Vec::new();
                for expr in exprs {
                    let Some(name) = expr.output_name() else {
                        return Err(Error::new(
                            ErrorKind::InvalidInput,
                            format!("with_columns: \"{expr}\" has no name; give it one with alias()"),
                        ));
                    };
                    match names.iter().find(|n| n.eq_ignore_ascii_case(name)) {
                        Some(existing) => star.replace_list.push((existing.clone(), expr.to_ast())),
                        None => added.push(expr.select_item()),
                    }
                }
                let mut select = over(query);
                select.select_list = std::iter::once(ExprKind::Star(star).into()).chain(added).collect();
                select.into()
            }
            Node::Drop(input, names) => {
                let mut select = over(self.query(input)?);
                let star = ast::StarExpr {
                    exclude_list: star_columns(names),
                    ..ast::StarExpr::default()
                };
                select.select_list = vec![ExprKind::Star(star).into()];
                select.into()
            }
            Node::Rename(input, pairs) => {
                let mut select = over(self.query(input)?);
                let star = ast::StarExpr {
                    rename_list: pairs
                        .iter()
                        .map(|(old, new)| {
                            let old = ast::QualifiedColumnName {
                                qualification: Vec::new(),
                                column: old.clone(),
                            };
                            (old, new.clone())
                        })
                        .collect(),
                    ..ast::StarExpr::default()
                };
                select.select_list = vec![ExprKind::Star(star).into()];
                select.into()
            }
            Node::Aggregate {
                input,
                keys,
                aggregates,
            } => {
                let mut select = over(self.query(input)?);
                select.select_list = keys.iter().chain(aggregates).map(Expr::select_item).collect();
                select.groups.group_expressions = keys.iter().map(Expr::to_ast).collect();
                // one grouping set of every key, as the parser gives `GROUP BY a, b`
                if !keys.is_empty() {
                    select.groups.grouping_sets = vec![(0..keys.len()).collect()];
                }
                select.into()
            }
            Node::Sort(input, by) => {
                let query = self.query(input)?;
                // ORDER BY binds a bare name to an output column; an expression of output columns needs them as the
                // columns of a FROM, so it sorts a SELECT over the query
                let bare = by
                    .iter()
                    .all(|key| matches!(key.expr.to_ast().kind, ExprKind::ColumnRef(_)));
                let mut query = if query.modifiers.is_empty() && (bare || is_open(&query)) {
                    query
                } else {
                    over(query).into()
                };
                query
                    .modifiers
                    .push(ast::ResultModifier::Order(by.iter().map(SortExpr::to_ast).collect()));
                query
            }
            Node::Slice { input, offset, length } => {
                let query = self.query(input)?;
                let limited = query
                    .modifiers
                    .iter()
                    .any(|m| matches!(m, ast::ResultModifier::Limit { .. }));
                let mut query = if limited { over(query).into() } else { query };
                query.modifiers.push(ast::ResultModifier::Limit {
                    limit: length.map(integer),
                    offset: (*offset > 0).then(|| integer(*offset)),
                    percent: false,
                });
                query
            }
            Node::Unique(input, subset) => {
                let query = self.query(input)?;
                let mut query = if query.modifiers.is_empty() {
                    query
                } else {
                    over(query).into()
                };
                let on = subset
                    .iter()
                    .flatten()
                    .map(|name| ast::Expr::column(vec![name.clone()]))
                    .collect();
                query.modifiers.push(ast::ResultModifier::Distinct(on));
                query
            }
            Node::Join {
                left,
                right,
                left_on,
                right_on,
                how,
                suffix,
            } => self.join(left, right, left_on, right_on, *how, suffix)?,
            Node::CrossJoin { left, right, suffix } => self.cross_join(left, right, suffix)?,
            Node::Concat(frames, how) => {
                let Some((first, rest)) = frames.split_first() else {
                    return Err(Error::new(ErrorKind::InvalidInput, "concat of no frames"));
                };
                if rest.is_empty() {
                    return self.query(first);
                }
                let children = frames.iter().map(|f| self.query(f)).collect::<Result<_>>()?;
                let setop_type = match how {
                    ConcatHow::Vertical => ast::SetOpType::Union,
                    ConcatHow::Diagonal => ast::SetOpType::UnionByName,
                };
                QueryNodeKind::SetOperation(ast::SetOperationNode {
                    setop_type,
                    setop_all: true,
                    children,
                })
                .into()
            }
        })
    }

    /// The two sides of a join, with their names and aliases.
    #[allow(clippy::type_complexity)]
    fn sides(
        &mut self,
        left: &Frame,
        right: &Frame,
    ) -> Result<((TableRef, Vec<String>, String), (TableRef, Vec<String>, String))> {
        let (left, right) = (self.query(left)?, self.query(right)?);
        let (left_names, right_names) = (self.names(&left)?, self.names(&right)?);
        let (left_alias, right_alias) = (self.alias(), self.alias());
        Ok((
            (Self::table_ref(left, &left_alias), left_names, left_alias),
            (Self::table_ref(right, &right_alias), right_names, right_alias),
        ))
    }

    /// The right side's columns but `skip`, with `suffix` on those whose names the left has.
    fn right_columns(
        alias: &str,
        names: &[String],
        skip: &[String],
        left_names: &[String],
        suffix: &str,
    ) -> Vec<ast::Expr> {
        names
            .iter()
            .filter(|name| !has_name(skip, name))
            .map(|name| {
                let column = column(alias, name);
                if has_name(left_names, name) {
                    column.with_alias(format!("{name}{suffix}"))
                } else {
                    column
                }
            })
            .collect()
    }

    fn join(
        &mut self,
        left: &Frame,
        right: &Frame,
        left_on: &[String],
        right_on: &[String],
        how: JoinHow,
        suffix: &str,
    ) -> Result<QueryNode> {
        if left_on.len() != right_on.len() || left_on.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "join needs as many left keys as right keys, and one at least: got {} and {}",
                    left_on.len(),
                    right_on.len()
                ),
            ));
        }
        let ((left_ref, left_names, la), (right_ref, right_names, ra)) = self.sides(left, right)?;
        let condition = left_on
            .iter()
            .zip(right_on)
            .map(|(l, r)| ast::Expr::comparison(ast::ComparisonOp::Equal, column(&la, l), column(&ra, r)))
            .reduce(|a, b| *and(Some(Box::new(a)), b))
            .expect("one key at least");
        let (join_type, coalesce_keys) = match how {
            JoinHow::Inner => (ast::JoinType::Inner, true),
            JoinHow::Left => (ast::JoinType::Left, true),
            JoinHow::Right => (ast::JoinType::Right, true),
            JoinHow::Full => (ast::JoinType::Outer, false),
            JoinHow::Semi => (ast::JoinType::Semi, true),
            JoinHow::Anti => (ast::JoinType::Anti, true),
        };
        let mut select_list: Vec<ast::Expr> = left_names
            .iter()
            .map(|name| {
                // a right join's key comes from the right, where every row has it
                let key = left_on.iter().position(|k| k.eq_ignore_ascii_case(name));
                match key {
                    Some(i) if how == JoinHow::Right => column(&ra, &right_on[i]).with_alias(name.clone()),
                    _ => column(&la, name),
                }
            })
            .collect();
        if !matches!(how, JoinHow::Semi | JoinHow::Anti) {
            let skip: &[String] = if coalesce_keys { right_on } else { &[] };
            select_list.extend(Self::right_columns(&ra, &right_names, skip, &left_names, suffix));
        }
        let join = ast::JoinRef {
            left: Box::new(left_ref),
            right: Box::new(right_ref),
            condition: Some(Box::new(condition)),
            using_columns: Vec::new(),
            join_type,
            ref_type: ast::JoinRefType::Regular,
            is_implicit: false,
            nearest_count: 0,
            nearest_descending: false,
            nearest_approx: false,
            ranking_expression: None,
        };
        Ok(SelectNode {
            select_list,
            from_table: TableRefKind::Join(join).into(),
            ..SelectNode::default()
        }
        .into())
    }

    fn cross_join(&mut self, left: &Frame, right: &Frame, suffix: &str) -> Result<QueryNode> {
        let ((left_ref, left_names, la), (right_ref, right_names, ra)) = self.sides(left, right)?;
        let mut select_list: Vec<ast::Expr> = left_names.iter().map(|name| column(&la, name)).collect();
        select_list.extend(Self::right_columns(&ra, &right_names, &[], &left_names, suffix));
        let join = ast::JoinRef {
            left: Box::new(left_ref),
            right: Box::new(right_ref),
            condition: None,
            using_columns: Vec::new(),
            join_type: ast::JoinType::Inner,
            ref_type: ast::JoinRefType::Cross,
            is_implicit: false,
            nearest_count: 0,
            nearest_descending: false,
            nearest_approx: false,
            ranking_expression: None,
        };
        Ok(SelectNode {
            select_list,
            from_table: TableRefKind::Join(join).into(),
            ..SelectNode::default()
        }
        .into())
    }
}

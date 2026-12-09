# pintail-notebook

PintailDB Notebook: write SQL in cells in the browser and see each result under its cell. The user's guide is
[docs/NOTEBOOK.md](../../docs/NOTEBOOK.md); this file is about how it works and how to build and test it.

```bash
pintail notebook tpch-sf1.pintail              # a database; notebooks from the current folder
pintail notebook checks.pnb                    # a notebook, with the database it was saved with
pintail notebook tpch-sf1.pintail checks.pnb   # both
pintail notebook                               # an in-memory database
```

It opens the database, serves the web app on `127.0.0.1` (port 8765, or a free one if that is taken) and opens the
browser at a URL with a one-time token. Ctrl+C stops it. To open a database file that is itself named `notebook`,
write `pintail ./notebook`.

| Option | |
|---|---|
| `--port N` | listen on port N |
| `--no-browser` | print the URL only |
| `--read-only` | open the database read-only |
| `--dir DIR` | the folder of notebooks the page lists and saves to (default: the notebook's folder, else the database file's, else the current one) |

## Notebooks

A notebook is a `.pnb` file: JSON with its cells (SQL, Markdown, inputs, and run cells, which run another notebook
of the folder on this connection) and the database it was saved with, as a path
from the notebook's folder when the database is under it, else absolute. Results are not saved.

```json
{
  "format": "pintail-notebook/1",
  "database": "data/tpch-sf1.pintail",
  "cells": [
    { "id": "k3f0a9", "kind": "markdown", "source": "## Pricing summary" },
    { "id": "p2x7c1", "kind": "sql", "source": "SELECT ..." }
  ]
}
```

The page saves a second after each edit. A save says which version of the file it was made from (its SHA-256), and
the server refuses it if the file has changed since, for example in an editor: the page then offers to reload the
file or keep its own cells. A notebook not saved to a file yet (Untitled) is kept by the server until Save as (see
below).
Saves from one page go one at a time; the server also checks and replaces a file under one lock, so two saves from
the same version can't both win.

Keys: Shift+Enter runs a cell and goes to the next, Ctrl/⌘+Enter runs it and stays, Alt+Enter runs it and adds a
cell below, Ctrl/⌘+Shift+Enter runs all cells, Ctrl/⌘+S saves; `?` in the header lists them. Run all stops at the
first cell that fails. The sidebar lists the folder's notebooks and the open one's outline; the tables are in a panel on the right. Queries run
aren't kept: a notebook's cells are its record. (`history.json` in the data folder, from an earlier version, is not
read, and the page removes the list an earlier version kept in localStorage.)

The Untitled notebook is the user's, not the browser's: localStorage is kept per origin, so a notebook on another
port (or on a free one, when 8765 is taken) saw none of it. The server keeps it in the user's data folder (`src/state.rs`: `PINTAIL_NOTEBOOK_DATA`, else the platform's data folder, mode 700, files 600), shared
by every notebook running, each write replacing a whole file. The page sends the Untitled cells half a second after a
change; one it can't send waits in localStorage, and the newer of the two wins at the next start. What an earlier
version kept in localStorage is moved to the server once. A server with no data folder (`keeps_state: false` in
`/api/info`) leaves it to localStorage, as before.

## Exploring a result

The **Tables** panel, on the right (a drawer under 1100 px), lists the tables and views of every attached database
with their columns (`pintaildb_columns()`, read on a connection of its own, so it never closes a cell's result; temporary
tables of the notebook's session don't show), with each column's key (`pintaildb_constraints()`), NOT NULL, default and
comment, and each table's row count (`pintaildb_tables().estimated_size`, no scan) and comment. A column's profile
(`GET /api/profile`) is a few aggregates over that column on a connection of its own: `count`, `approx_count_distinct`,
`min`, `max`, `avg`, then a 20-bar histogram of numbers with many values or the 8 commonest values. A table of more
than 10 million rows is profiled from a reservoir sample of a million, kept in a temporary table of that connection
so each aggregate sees the same rows. `ColumnProfile.svelte` draws it as it draws a result column's. The filter finds tables and columns by name. A click puts the name in the SQL cell
being edited, and **Query** adds a cell that selects from the table. The list is read again after each run. The
editor completes table and column names (after `t.` the columns of `t`) and function names from the same catalog:
the names of `pintaildb_functions()`, which lists every function the binder knows (those it binds by name too, from
`planner/binder/listed_functions.tsv`).

A result has three tabs:

- **Table**: the rows, under one bar: the tabs (`SqlCell` passes them to `ResultGrid` as the `lead` snippet, and
  Export as `trail`), then **Filter rows**, **Columns**, **Copy** and **Export** (`.tool` buttons, `app.css`). On
  Chart and Plan the tabs and Export are a row of their own in `SqlCell`. **Filter rows** keeps the loaded rows whose text has what is typed, in any column or one;
  a header sorts them. Both work on the rows in the page, not by running SQL again.
- **Chart**: a FacetViz chart of the rows the cell has loaded. Pick the x column, one or more number columns, a
  column to split into one series per value, an aggregate over equal x values (sum, avg, count, min, max, or none),
  and the kind (column, bar, line, area, scatter, pie; auto picks a line for dates, columns for text). A series is
  evenly sampled down to 5,000 points, and a text axis shows its first 200 values. **Load all rows** reads the rest
  of the result first (up to 1,000,000 rows). FacetViz is loaded the first time a chart is shown.
- **Plan**: `EXPLAIN` of the cell's last statement, or `EXPLAIN ANALYZE`, which runs it again and shows the time and
  rows of each operator.

A named cell (`name` in the notebook file) sends its name with each run (`view`). When the last statement is a
query, the server runs the cell as one script: the statements before the last, `CREATE OR REPLACE TEMPORARY VIEW
"name" AS` the last, then the last again for the rows (so a cell's own result is never read through its view). An
error's place in that script is moved back to its place in the cell's SQL. `forget` names a view an earlier name made,
dropped first. The answer's `x-view` header names the view made; the page adds it to the catalog the editors complete
from, as `/api/schema` reads on a connection of its own and can't see the notebook's temporary views.

**Format SQL** is done by the server (`src/format.rs`) with PintailDB's own tokenizer (`pintail-parser`, comments
kept): it changes only the space between tokens and the case of a fixed list of keywords, and checks that the
formatted SQL has the same tokens before it answers. Find and replace, and the Outline, are the page's own.

The grid's column profile, its range copy and **Copy** work on the rows in the page.

The tab open and the chart picked are kept in the notebook file as the cell's `view` (opaque to the server, checked
by the page when it reads it).

A data file dragged onto the page (CSV, TSV, Parquet, JSON) is sent to `PUT /api/files/{name}`, which writes it
into the notebook folder (under a hidden name first, then linked to its own name, or `name-2.csv` when that is
taken by other bytes, so nothing is written over); a new cell then runs `SELECT * FROM 'name' LIMIT 100`. The
browser gives a dropped file's bytes, never its path, so a copy is the only way the server can read it.

**Export** writes the whole result of the cell's last statement to CSV (with a header), Parquet or JSON lines with
`COPY`, in a folder of the server's own under the system's temporary folder (mode 700). The browser fetches the file
once from `/download/{ticket}`, within two minutes. The plan and an export run on the notebook's connection, in its
session, so they close a result that hasn't been read to its end.

Markdown cells are rendered with markdown-it with HTML turned off, so HTML in a notebook from someone else shows as
text and never runs.

## Security

The server listens on the loopback address only. Every `/api` request needs the token from the printed URL, sent as
`Authorization: Bearer` (the page keeps it in sessionStorage), and requests whose `Host` isn't `127.0.0.1`,
`localhost` or `[::1]` on the server's port are refused, so other web sites can't reach the API. An export's
download link carries a random 48-digit ticket instead of the token; it works once and for two minutes.

## Building the web app

The web app (Vite, Svelte 5, TypeScript) is in `web/`. `build.rs` puts every file of `web/dist` into the binary;
without `web/dist` the binary serves a page that says how to build it, so `cargo build` and CI need no Node.

The charts use FacetViz, taken from a local checkout next to this repository (`"facetviz": "file:../../../../../facetviz"`
in `web/package.json`, which is `langs/facetviz` from either worktree): npm has an older FacetViz (0.1.37) only. Its
`dist/` must be built (`npm run build` there) before `npm install` here.

```bash
cd crates/pintail-notebook/web
npm install
npm run build     # writes web/dist; rebuild the Rust binary afterwards
npm run check     # type-check the Svelte and TypeScript code
```

While working on the web app, run the server and Vite's dev server side by side; Vite reloads on every save and passes
`/api` to the server:

```bash
cargo run -p pintail-notebook -- --no-browser
```

```bash
cd crates/pintail-notebook/web && npm run dev
```

Open `http://localhost:5173/?token=…` with the token the server printed. Set `PINTAIL_NOTEBOOK_PORT` for Vite when the
server is on another port.

## Tests

- `cargo test -p pintail-notebook`: the server through its HTTP API (`tests/`). That covers paging a result of
  millions of rows to its end, Stop during a run, a page, an export or a plan, closing an endless result, the token
  and `Host` checks, notebook files and conflicts, the schema, plans and exports.
- `npm run e2e` in `web/`: the page in Chromium (Playwright), against the real server binary
  (`target/debug/pintail-notebook`, or `PINTAIL_NOTEBOOK_BIN`) on an in-memory database, a temporary notebook
  folder and a temporary data folder (`PINTAIL_NOTEBOOK_DATA`), emptied before each test. Build the page and the binary first:

  ```bash
  cd crates/pintail-notebook/web
  npm run build && cargo build -p pintail-notebook && npm run e2e
  npx playwright install chromium   # once, for the browser
  ```

  The tests run a query and an error, scroll a million rows to the last, stop a query, save and reopen a notebook,
  find a column and chart, plan and export it, complete names from the catalog, edit Markdown, move through the
  result tabs by keyboard and switch the theme. `e2e/a11y.spec.ts` runs axe (WCAG 2.1 A and AA) on each view in
  light and dark.

CI runs both (the `test` and `notebook-e2e` jobs). The e2e job builds FacetViz from its repository at a pinned
commit (`FACETVIZ_REF`), as `web/package.json` takes it from a checkout next to this repository's folder.

## Accessibility and themes

The colours are `light-dark()` pairs in `web/src/app.css`; the header's theme button sets `color-scheme` on the
page (system, light or dark, kept in localStorage), and the charts follow it. The CSS build target keeps
`light-dark()` as it is (`cssTarget` in `vite.config.ts`): Vite's older-browser rewrite would follow only the
system's setting.

The result is a `role="table"` with `aria-rowcount` and each drawn row's `aria-rowindex`, so a screen reader
knows where it is among millions of rows; it takes focus to scroll by keyboard. The result tabs follow the ARIA
tabs pattern (arrow keys, Home, End). The schema list is a list of buttons, the Export menu a disclosure.

## How a cell runs

All cells run on one connection (the kernel, `src/kernel.rs`), on a thread of its own, so what one cell sets up
(`SET`, `USE`, temporary tables, a transaction) the next one sees. The rows of a result stream from the engine as they
are made, through a channel a few chunks deep: the page gets the first 2,000 rows at once and asks for more as it
scrolls (5,000, then twice as many each time, up to 100,000), so a result of millions of rows is never all in the
server's memory. While a result is open the connection is still inside its query, so one result is open at a time:
running a cell closes the one before (asking it for more rows then answers 410).

The page keeps the rows it has read, as Arrow; scrolling to the end of all 6,001,215 rows of four columns of TPC-H
SF1 `lineitem` takes about 2 s and 280 MB of browser memory. The grid draws only the rows in view.

`--run` (`src/headless.rs`) runs a notebook's cells on the same kernel with no server: SQL cells through `run_cell`, as
`/api/run` runs them, and run cells through `chain`, as `/api/run-notebook` runs them. Its report is made in Rust, the
same HTML and Markdown as the page's (`web/src/report.ts`, whose style it copies): values are written by Arrow's
formatter, Markdown cells by the `markdown` crate (GitHub's Markdown, raw HTML as text). It draws no charts.

## Routes

| Route | |
|---|---|
| `GET /api/info` | the open database, whether it is read-only, the engine's `version()`, the notebook folder and the notebook to show first |
| `GET /api/notebooks` | the notebooks in the folder, newest first |
| `GET /api/notebooks/{path}` | a notebook, its version, and `other_database` when it was saved with another database than the open one |
| `PUT /api/notebooks/{path}` `{"notebook", "base_version"}` | saves it if the file is at `base_version` (`null`: a new file); 409 with the file's version if not. A `database` set in the notebook is kept; `null` records the open one |
| `DELETE /api/notebooks/{path}?version=v` | deletes it if the file is at `v`; 409 with its version if not |
| `POST /api/rename` `{"from", "to", "base_version", "copy"}` | moves (with `copy`, copies) a notebook at `base_version` to a name not taken; the new version |
| `POST /api/run` `{"sql", "rows", "run", "view", "forget", "params"}` | runs the SQL when the connection is free (runs wait in turn); the first `rows` rows of the last statement's result. `run` names it for `/api/cancel`; the `x-query` header says whether the rows are a query's. `view` makes the last statement, a query, a temporary view of that name too (`x-view` says it did); `forget` drops a view first. `params` (`[{"name", "type", "value"}]`, `type` one of `text`, `number`, `date`, `boolean`) are the notebook's inputs: each is set with `SET VARIABLE` first, from a literal the server writes and checks, and `$name` in the SQL reads it (`getvariable`); a value not of its kind is a 400 |
| `POST /api/run-notebook` `{"path", "args", "params", "from", "run"}` | runs notebook `path` of the folder ([`chain`](src/chain.rs)): its SQL cells in order on the notebook's connection, named cells making their views, with its inputs as saved or as `args` gives them by name (`"$name"`: the value of input `name` of `params`, the running notebook's inputs); its run cells run their notebooks in turn, at most 8 deep, and a loop back to a notebook running (`from` included) is refused. Answers `{"steps": [{"path", "cell", "depth", "kind", "view", "ms"}], "error": {"path", "cell", "message", "kind", "line", "column"}}`, `error` only when it stopped; `run` names it for `/api/cancel` |
| `GET /api/results/{id}?rows=n` | the next `n` rows of the open result |
| `DELETE /api/results/{id}` | closes the result; its query stops |
| `POST /api/cancel` `{"run"}` | stops run `run`, running or waiting; a run not asked for yet (the stop came first, or between two cells of a run cell's run) is refused when it asks for its turn; with no body, the running query |
| `GET /api/schema` | the tables and views with their columns, and the function names; a table's `rows` and `comment`, a column's `not_null`, `key` (`primary key` or `unique`), `default` and `comment` when it has them |
| `GET /api/profile?database=&schema=&name=&column=` | a column's profile (`{"type", "rows", "nulls", "distinct", "min", "max", "mean", "histogram", "top", "other", "sampled_from"}`), read on a connection of its own |
| `POST /api/values` `{"sql", "params"}` | the values of an input's choice: the first column of the SQL, first seen first, without NULLs or repeats, at most 1000 (`{"values", "type", "more"}`), read on a connection of its own with the inputs written in as literals (a `SET VARIABLE` there would wait while a result is open on the notebook's connection) |
| `GET /api/peek?database=&schema=&name=&view=` | a table's or view's first 10 rows as text (`{"columns", "rows", "count"}`; `count`, the rows of a table, is `null` for a view), read on a connection of its own |
| `POST /api/explain` `{"sql", "analyze", "params"}` | the plan of the SQL's last statement as text (`{"plan"}`) |
| `POST /api/refine` `{"sql", "params", "filter": {"text", "columns"}, "sort": {"column", "descending"}, "rows", "run"}` | the SQL's last statement, a query, run again as `SELECT * FROM (...) WHERE <text in a column> ORDER BY <column> NULLS LAST` (`src/explore.rs`, `refined`): the grid's filter and sort for a result the page hasn't read all of. Answers as `/api/run` does, and its result is the open one |
| `POST /api/export` `{"sql", "format", "name", "params"}` | writes the last statement's whole result as `csv`, `parquet` or `json`; `{"url", "bytes"}` |
| `POST /api/format` `{"sql"}` | the SQL laid out (`{"sql"}`); 422 when it can't be without changing its tokens |
| `GET /api/untitled` | the Untitled notebook as last kept (`{"untitled": {"cells", "at"}}`, or `null`) |
| `PUT /api/untitled` `{"untitled"}` | keeps it; `null` forgets it |
| `PUT /api/files/{name}` | the body, a CSV, TSV, Parquet or JSON file, kept in the notebook folder (at most 4 GiB); `{"name"}`, the name it has there |
| `GET /download/{ticket}` | an export, as an attachment, once; the ticket is the secret, as a link can't send the token |
| anything else | a file of the web app; a path without an extension gets `index.html` |

Rows come as an Arrow IPC stream (`application/vnd.apache.arrow.stream`), each field carrying its PintailDB type in
the metadata key `pintail.type`, with headers `x-result-id`, `x-done`, `x-rows` and `x-elapsed-ms`. A TIME WITH TIME
ZONE column comes as its 64 bits (UInt64: micros of the day above 24 bits of offset), as Arrow's TIME would drop the
offset; BIT comes as its bytes (the first counts the padding bits). The page decodes both. An error of the
SQL is JSON with `x-sql-error: true`: `error`, `kind`, `message`, and where the engine placed it, `line`, `column`,
`position` and `length` (the last two in UTF-16 units, as the editor counts). A cancelled query is such an error, of
kind `INTERRUPT`, with status 200.

# PintailDB Notebook

A notebook in your browser for PintailDB: write SQL in cells, see each result as a table, a chart or a plan, and
save the cells to a file. It runs on your machine. The `pintail` binary serves it, and nothing leaves the computer.

```bash
pintail notebook                  # an in-memory database
pintail notebook sales.db         # a database file
pintail notebook report.pnb       # a notebook, with the database it was saved with
pintail notebook sales.db q.pnb   # both
pintail notebook trips.parquet    # a data file: in memory, with views over the file
```

Given a data file (CSV, Parquet, JSON) instead of a database, the notebook opens an in-memory database with views
over it (`file`, and one named after the file); the header says "in memory · views over trips.parquet". Tables you
make there go when the notebook stops.

A database file is locked while the notebook has it open, as it is in C++ baseline: another process can't open it to
write, nor at all while the notebook writes to it, and is told "Could not set lock on file". Open it read-only
(`--read-only`) in both to share it. Relative paths in the SQL (`FROM 'data.csv'`) are read from the notebook
folder, so a notebook finds its files wherever it was started from.

The command prints a link with a token and opens it in your browser. Keep the terminal open while you work; Ctrl+C
stops the notebook. Started again, it prints a new link with a new token: a page still open from before says so, and
takes the new link pasted into it, keeping the edits it has not saved yet. Options:

| Option | |
|---|---|
| `--dir DIR` | the folder of notebooks to list and save to (default: the notebook's folder, else the database file's, else the current one) |
| `--port N` | the port, on 127.0.0.1 (default 8765; a free one when it is taken) |
| `--no-browser` | print the link, don't open it |
| `--read-only` | open the database read-only |
| `--run` | run the notebook's cells here, with no browser, and stop (see [Running from the shell](#running-from-the-shell)) |

## Cells

A notebook is a list of cells: **SQL** cells, which run, **Markdown** cells, for notes, and **Input** cells, values
the SQL reads (see Inputs). `+ SQL`, `+ Markdown` and `+ Input` add one. A cell's toolbar moves it up or down and runs the cells above it; its **⋯** menu changes its
kind, duplicates it, runs it and the cells below it (**Run this and below**), clears its output, or deletes it (with
undo). **SQL** and **Result** in a SQL cell's header fold
its SQL (to its first line) or its result (to the line of rows and time); the notebook file keeps the folds.

Every cell runs on the same connection, so what one cell sets up the next one sees: `SET`, `USE`, temporary tables,
an open transaction. A cell may hold several statements; the result shown is the last one's.

| Keys | |
|---|---|
| Shift+Enter | run the cell and go to the next (a new one at the end) |
| Ctrl/⌘+Enter | run the cell and stay |
| Alt+Enter | run the cell and add one below |
| Ctrl/⌘+Shift+Enter | run all cells (stops at the first that fails) |
| Ctrl/⌘+S | save |
| Ctrl/⌘+K | commands: run any action by name, open a notebook, go to a heading or named cell |
| Ctrl/⌘+Shift+F | find and replace in every cell |
| Shift+Alt+F in a SQL cell | format its SQL |
| ↑ / ↓ at the first or last line | go to the cell above or below |
| Ctrl/⌘+Z outside a cell | undo deleting a cell (again for the one before) |
| Escape | show a Markdown cell you are editing |
| Enter on a Markdown cell | edit it |
| ? | list these keys |

`?` in the header lists them too. While a query runs, its cell's border pulses blue and the cell shows the time;
**Stop** (■) ends it. A Markdown cell that is shown, not being edited, has no border or tint, so it reads as part of the page; it gets
them back while it is the cell picked or being edited.

The cells of a page run one at a time, in the order you ran them. A cell that waits for another shows **Queued**;
its Stop takes it out of the line without touching the query that runs. Run all during a run waits its turn. When
Run all stops at a cell that fails, it says which and moves to that cell. Closing or reloading the page stops its
queries.

**+ name** in a SQL cell's header names its result: later cells read its rows with `FROM name`, as a table, and
the editor completes the name and its columns. The cell's last statement, a query, becomes a temporary view of that
name when the cell runs, after the statements before it (so it may read a table they made). A view runs its query
again each time it is read, so `random()` or `now()` give new values there. Run the named cell before the cells that
read it (Run all runs them in order). Renaming the cell, or taking its name away (empty), drops the old view at its
next run. Names are letters, digits and `_`, not starting with a digit, and one cell each. The Tables list shows the
views under `temp.main`. The notebook file keeps the names.

After a named cell has run, its header offers **Run the N cells that read it**: the cells whose SQL reads the name
(`FROM name`, `JOIN name`), and the cells that read those, in notebook order. A cell that reads a named cell not run
yet (since the page opened) fails with "does not exist"; it then says which cell that is, with **Run it, then this
cell**.

A result older than what it reads says so on its line, **Out of date**, with why and **Run again**; the rows under it
are dimmed. That is when its SQL was edited since it ran, when a named cell it reads (or one that cell reads) ran with
other SQL since, or when an input it reads (itself or through a named cell) changed since. Changing an input runs its
cells again, so they are out of date only when that run stopped before them. A named cell run again with the same SQL
leaves its readers as they are: its view reads the tables when it is read. Changes to tables (an `INSERT` in another
cell) aren't followed. **Run the N cells that are out of date** in Commands (Ctrl/⌘+K) runs them all, in order.

### Inputs

An **Input** cell holds a value that SQL cells read as `$name`: `WHERE region = $region`. Its header has its name
(a new one is `input1`, selected to type over) and its kind:
- **Text**, **Number**, **Date** or **True or false**;
- **Choice from a query**: the values of the first column of a query you write (`SELECT DISTINCT region FROM sales
  ORDER BY 1`), at most 1000, read again with **Read**. The value takes the kind of that column. The values are read
  on a connection of their own, so a cell's result still loading stays open; a query of the notebook's temporary
  tables or views, which only its connection sees, runs there instead.

Changing the value (Enter, or leaving the field; picking a choice or a date) runs again the cells that read `$name`,
and the cells that read their names in turn; the header says how many. An empty number, date or choice is NULL.
A value changed while Run all (or another list of cells) runs waits for it to end, then its cells run with the new
value. **Run the cells that read inputs** in Commands runs every cell that reads one.

In a SQL cell, `$` offers the inputs' names, each with its kind and value, and the pointer over `$name` shows its
value (or that no input has that name).

Each run sets every input as a variable of the connection (`SET VARIABLE "name" = value`) and reads `$name` as
`getvariable('name')`. The value goes in as a literal of its kind, checked by the server, never as SQL text you wrote.
A named cell that reads an input makes a view that reads it too, so the cells that read the view follow the input.
`$name` in a string, a quoted name or a comment is left as it is. A cell that reads `$name` with no input of that
name says so, with **Add an input $name**. A plan and an export read the inputs as a run does. The notebook file
keeps each input's name, kind and value.

### Running another notebook

A **run cell** (**+ Run notebook**, or **Add a cell that runs another notebook** in Commands) runs another notebook
of the folder here: its SQL cells in order, on this notebook's connection. What they make stays for the cells below:
the tables they create, and the views their named cells make, so a notebook that prepares data can be shared by
several that read it. Pick the notebook in the cell; **Open** opens it in place of this one.

The cell lists the inputs of the notebook it runs. An input left empty keeps the value saved in that notebook; one
given a value runs with it, and `$name` gives it the value of this notebook's input `name` (changing that input then
runs the run cell again). Its Run button, Shift+Enter or Ctrl/⌘+Enter runs it, and **Run all** runs it in its turn.
It then says how many cells ran and which views the cells below can read; **The cells it ran** lists each with its
time. The first cell that fails stops the run: the cell says which cell of which notebook, and where in it, with a
button to open that notebook; Run all stops there too. **Stop** ends the cell that runs, and the run with it. A run cell in the notebook it runs runs its notebook in turn,
at most 8 deep. A notebook that runs itself, or the notebook running it, is refused before anything runs.

The notebook runs on the database open now, whichever it was saved with. Its inputs are variables of the connection,
as this notebook's are: an input of the same name in both is one variable, set by whichever ran last.

**Commands** (Ctrl/⌘+K, or the notebook's **⋯** menu) lists what the page does by name, with its keys: run all, save,
find, a new or renamed notebook, add a cell, run or format the cell you are in, the sidebar, the theme, the keys.
It lists the other notebooks too, to open one, and the outline's headings and named cells, to go to one. Type words
of the name to narrow it; ↑ ↓ pick, Enter runs, Escape closes.

**Format SQL** (Shift+Alt+F, or the cell's **⋯** menu) lays a cell's SQL out: keywords in capitals, each clause
(`SELECT`, `FROM`, `WHERE`, `GROUP BY`, a join, …) on a line of its own, a long select list one item a line, long
conditions one `AND` or `OR` a line, subqueries and CTEs indented, a blank line between statements. Strings, quoted
names, comments and the names you wrote are left as they are: a keyword used as a name or a function (`range`,
`left(s, 2)`) keeps its case. Ctrl/⌘+Z undoes it. SQL it can't lay out without changing it is left alone, and the
header says so.

**Find and replace** (Ctrl/⌘+Shift+F, or the notebook's **⋯** menu) looks through the text of every cell, SQL and
Markdown, and says how many matches there are in how many cells. Enter goes to the next (opening a folded SQL or a
Markdown cell to show it), Shift+Enter to the one before; **Aa** matches case. The chevron shows **Replace**, for
the match shown, and **Replace all**. Each cell's Ctrl/⌘+Z undoes the replacements in it. Escape closes the bar.

An error underlines its place in the cell and says the line and column. When it names what you may have meant
("Candidate bindings", "Did you mean"), a **Use** button puts that name in place of the one it didn't know. A cell
edited since it ran is **Out of date** (see Cells).

## Results

The **Table** tab shows the rows, ten at a time to start: drag the handle under the table to make it taller (or
focus it and use the arrow keys), double-click it to fit the rows. The cell keeps that height when it runs again.
When columns are out of view, a shadow marks that edge and the line above says "(scroll →)".

On the Table tab one bar sits over the table: the tabs, then **Filter rows**, then **Columns**, **Copy** and
**Export** on the right (on a narrow page they move to a second line, still on the right). On Chart and Plan, the tabs
and **Export** have a row of their own.

**Filter rows** keeps the rows that have what you type (upper and lower case alike), in any column or the one picked
at the end of the box (**in any column**, **in region**); NULL never matches. Escape clears it. When the page has
all the rows of the result, it looks through them there, at once. When the result has more rows than the page has
read, the query runs again on the server, filtered, so it finds every row of the result that matches, and those are
the rows shown (they load as you scroll); the line under the table says so. A value is matched as text as the engine
writes it (`CAST(x AS VARCHAR)`), which can differ from the grid's for a few types (the digits of a DOUBLE, say). A
statement's result (not a query's) filters in the page only.

The small bars beside a column's name open its **profile** under the table: how many rows, NULLs and distinct values,
the smallest and largest, the mean of numbers, and how the values spread: a histogram of 20 bars for numbers with many
values, else the commonest values with their counts. It is of the rows loaded (or those the filter keeps).

Click a column's name to sort by it, again to reverse, a third time for the result's order. NULL is last either way.
When the page has all the rows, they sort there and the row numbers stay the result's; when it hasn't, the query runs
again on the server, sorted (and filtered, with a filter), and the row numbers are of the sorted rows. A result made
so stays the server's until the filter and the sort are cleared, which runs the query once more as it was. The query
that runs again is the cell's last statement: the statements before it don't run again. Drag the right edge of a column's header to make it wider or narrower, double-click
it to fit the values. Click a value to pick it: the arrows move, Ctrl/⌘+C copies the value in full, Enter (or a
double-click) opens it under the table, with JSON pretty-printed; Escape closes it. Shift+click, or Shift and the
arrows, pick a range of cells, which Ctrl/⌘+C copies as tab-separated text (it pastes into a spreadsheet as cells;
a value with a tab, a line break or a quote is quoted, NULL is empty). **Copy** above the table copies every row shown,
with the column names, as tab-separated text or as a Markdown table (at most 100,000 rows). **Columns** hides
columns you don't need to see: a hidden column isn't drawn, copied, filtered on or put in a report, and a blue badge
on the button says how many are hidden. With more than five columns, the menu has **Find a column**; **Show all**
brings them back. The notebook file keeps which, by name, over a run again.

Only the rows and columns in view are drawn, and more rows are fetched as you
scroll, up to 200,000; past that, **Load more** fetches the next ones, so dragging the scrollbar to the end doesn't
load millions of rows into the browser. Each column shows its type; NULL is shown in italics. A DOUBLE or REAL
column shows the same number of decimals on every row, as many as its values need once rounded to 12 significant
digits, with thousands grouped (`3,151,307.81`); DECIMAL is grouped too. The full value shows on hover. Other values
show as the shell shows them: timestamps to their unit, `infinity` dates, BIT as bits and TIME WITH TIME ZONE with
its offset. A small result's table is only as wide as its columns.

After a run, the cell's header says when it ran.

One result is open at a time. Running another cell (or its plan, or an export) closes the one before. Rows it
had loaded stay, and scrolling past them then says to run it again.

The **Chart** tab draws the rows the cell has loaded:

- **X**: the column across. Dates and times make a time axis, text makes categories.
- **Y**: one or more number columns. The first number column that isn't a key (`id`, `…_id`) is picked to start.
- **Split by**: a text column; each of its values gets a series of its own.
- **Aggregate**: what to do with rows that share an x: sum, avg, count, min, max, or none (every row a point). It
  starts as sum when x repeats.
- **Chart**: column, bar, line, area, scatter or pie; auto picks a line for dates and columns for text. A pie is
  one Y column, not split.
- **Stack**: for column, bar and area charts with two series or more (more Y columns, or a split): side by side,
  stacked, or 100% stacked, where each x is split into its shares of the total.

A series shows at most 5,000 points, evenly sampled, and a category axis its first 200 values; the line under the
chart says when. When the result isn't all loaded, sums and counts are of the rows loaded so far, and a note above
the chart says so. **Load all rows** fetches the rest of the result first (up to 1,000,000 rows). For more than
that, aggregate in SQL and chart the result. Series keep their colours when the theme changes.

The notebook file keeps the tab a cell has open (Chart or Plan) and the chart you picked, so the cell shows them
again when it runs after the notebook is opened. A chart picked for other columns than the result has now is left
for the one suggested.

The **Plan** tab shows the plan of the cell's last statement. **Explain** plans it, and **Explain analyze** runs it
again and shows the time and rows of each step.

**Export** saves the whole result of the cell's last statement as CSV (with a header), Parquet or JSON lines
(`.jsonl`). It runs the statement again with `COPY`, so it isn't limited to the rows on screen. Only a query
(SELECT, FROM, VALUES, WITH, SHOW, DESCRIBE, SUMMARIZE, PIVOT) has rows to export, chart or explain analyze; a
statement such as INSERT shows its row count.

## Data files

Drag a CSV, TSV, Parquet or JSON file from your desktop onto the page: it is copied into the notebook folder, and a
new cell after the one you are in queries it, `SELECT * FROM 'sales.csv' LIMIT 100`, and runs. The browser hands the
page a file's contents, not where it is on disk, which is why the notebook keeps a copy beside it: the notebook
then reads it wherever it is opened. Dropping the same file again uses the copy there; another file of that name is
kept as `sales-2.csv`. A file in the folder is never written over. The most taken is 4 GiB; for larger files, or to
read a file where it is, write its path in a cell.

## Tables and completion

**Tables**, the panel on the right, lists the tables and views with their columns. The table-grid button in the
header (or **Show the tables** in Commands) shows and hides it; the browser keeps which. In a window narrower than
1100 pixels it is a drawer over the cells, which Escape or a click beside it closes. Type in **Find a table or
column** to filter by name.

A table shows its row count as the catalog keeps it (`1.2K rows`; hover for the exact count) and, opened, its comment.
Each column shows its type, **PK** when it is part of the primary key and **UQ** when it is part of a unique one, and
under it, when it has them, `not null`, its default and its comment. The bars beside a column profile it: the rows,
NULLs, about how many values differ, the smallest and largest, the mean of numbers, and a histogram of numbers or the
commonest values, worked out on a connection of its own (so a cell's open result stays open). A table of more than
10 million rows is profiled from a sample of a million of them, and says so.
 Tables are sorted by name, upper and lower case alike; with more than one schema, each has a heading of
its own. Click a name to put it in the cell you are editing, or **Query** to add a cell that selects from the table
(its first 100 rows) and runs it. The eye beside a table or view shows its first 10 rows (a table's with its row
count) in a box beside the list, read on a connection of its own, without adding a cell; Escape or a click elsewhere
closes it. The list is read again after each run (or with **Refresh**). Temporary tables don't show.

Each section of the sidebar (Notebooks, Outline) folds by its heading; the browser keeps which are folded.

While you type, the editor offers table names, column names (after `t.`, the columns of `t`), the SQL keywords
(in capitals) and every function `pintaildb_functions()` lists: scalar, aggregate and window functions, macros, table
functions such as `read_csv` and `range`, and pragmas.

## Reports

**Export as a report…** in the notebook's **⋯** menu (or Commands) saves the notebook as one file to read elsewhere:

- **HTML**: one file that opens offline in any browser and prints well. It has:
  - the Markdown, rendered;
  - each SQL cell's code;
  - the first rows of its result, with the column types;
  - its chart, when its Chart tab is open, drawn in the light theme;
  - each input's value, also listed under the title.

  It holds no script and loads nothing: a content policy in the file says so.
- **Markdown**: the Markdown cells as written, SQL in fenced blocks, results as Markdown tables; no charts.

The report is of what the cells show now. A cell not run says so, and one that failed shows its error. **Run all cells
first** runs them before the report is made. The options are the SQL of each cell (on, or off for readers who only
want the results) and how many rows of each result (10 to 1000; the line above the table says of how many). The file
is made in the page and downloaded as the notebook's name with `.html` or `.md`; nothing is sent to the server.


### Running from the shell

`--run` runs a notebook's cells in order with no browser, and stops: for a report made on a schedule, or a check in
CI. It runs them as **Run all** does: the inputs set first, a named cell's view made for the cells after it, a run
cell's notebook run in its place. It prints a line a cell (its rows, or what a statement did, and how long it took).
The first cell that fails stops the run, and the exit code is then 1; otherwise it is 0.

```
pintail notebook sales.pnb --run --set region=south --report sales.html
```

| Option | |
|---|---|
| `--set NAME=VALUE` | the value of input `$NAME`, in place of the one saved in the notebook; once an input |
| `--report FILE` | write what the cells show, as **Export as a report…** does: HTML (`.html`) or Markdown (`.md`) |
| `--rows N` | the most rows of each result in the report, 1 to 1000 (default 50) |
| `--no-sql` | leave each cell's SQL out of the report |

The report is written when a cell failed too: it shows the error, and the cells after it as not run. A result's line
says how many rows it had, since the run reads each to its end. Charts are drawn in the page, so a report made here has
none. The database is the one the notebook was saved with, or the one given, as when the notebook opens in the page.

## Notebook files

New saves a notebook to a `.pnb` file in the notebook folder; a name like `reports/q1` makes the folder too (the
`.pnb` is added).
Edits are saved a second after you stop typing, so the header has a **Save** button only when a save failed (Ctrl/⌘+S
saves at any time). Click the title to rename the notebook in place (Enter renames, Escape leaves it as it was), or
to give Untitled a file. The **⋯** menu has **Save as…** (a copy under a new name, which stays open), **Rename…** and
**Delete…**. When the notebook has inputs, Save as lists them, to give the copy other values (a "north" and a "south"
of one notebook); the copy then runs the cells that read the inputs it changed. The sidebar lists the folder's notebooks, newest first: each by its name, then its folder (cut first
when space is short) and how long ago it changed; the full path shows on hover. It reads the folder again when you
come back to the page, every half minute, and with ↻, so notebooks made elsewhere show.

A `.pnb` file is JSON:

```json
{
  "format": "pintail-notebook/1",
  "database": "sales.db",
  "cells": [
    { "id": "a1", "kind": "sql", "source": "SELECT 42", "collapsed": { "output": true } },
    { "id": "b2", "kind": "sql", "source": "SELECT day, sales FROM t", "name": "daily",
      "view": { "tab": "chart", "chart": { "x": 0, "y": [1], "aggregate": "sum", "kind": "line", "of": "day\u0000sales" } } },
    { "id": "c3", "kind": "input", "source": "north", "name": "region",
      "input": { "type": "choice", "sql": "SELECT DISTINCT region FROM t", "of": "text" } }
  ]
}
```

The `database` is the one the notebook was saved with: a path relative to the notebook's folder, an absolute path,
or `:memory:`. Opening the notebook alone opens that database. Saving keeps it, even when the session has another
database open; a banner says so, and **Use this database** changes it to the open one. Results are not saved, unless
**Save results in the file** in the **⋯** menu (or Commands) is on: then the file keeps each SQL cell's result as it
shows, its first rows (at most 1,000, fewer when they are wide: 512 KB a cell, 8 MB a notebook) or its error, and the
notebook opens with them shown, each saying when it ran ("saved Dec 9, 2026, 6:50 AM: the first 1,000 of 1,500 rows")
until the cell runs again. A run is then a change to save, as an edit is. A result filtered or sorted on the server
isn't kept. The rows are in the file as they are, so turn it off for a notebook you share and whose results you
shouldn't. Otherwise run the notebook again (Run all) to see them. The file says `"results": true`, and a SQL cell's
`output` holds the rows as an Arrow IPC stream in base64 (`arrow`), how many rows the result had (`rows`, `done`),
whether it is a query's, how long it took (`ms`) and when it ran (`ran`); or the `error`. A cell's `collapsed` says what is folded (`source`, `output`); it is left out when nothing
is, and older files without it open unfolded. A cell's `view` is the tab and chart it shows (see Results): columns by
their place in the result, and `of` the column names they were picked for, and `hidden`, the names of the columns
hidden in the table. It is left out when the cell shows its table as it does at first. A cell's `name` is the name later cells read its result by. An input cell's `source` is
its value, its `name` the `$name` SQL reads it as, and its `input` its kind (`type`: `text`, `number`, `date`,
`boolean` or `choice`; a choice's `sql` and the kind `of` its values). A run cell (`"kind": "run"`) has the path of
the notebook it runs, in the folder, as its `source`, and in `args` the values it gives that notebook's inputs, by
name (`{"region": "south"}`, or `{"region": "$where"}` for this notebook's `$where`); `args` is left out when it
gives none.

If the file changes on disk while it is open (in an editor, say), the next save is refused, and the save state in the
header turns to **Changed on disk**, with the choices under it: **Reload it** (the file's cells), **Keep mine** (your
cells replace the file's) or **Save mine as…** (your cells to a new file, leaving that one as it is). It says how many
cells differ. If the file was deleted, the choices are to save it again or close it. The cells don't move meanwhile. A save that fails (the server stopped) is
tried again, with a banner, and the edits are kept in the browser meanwhile; the page asks before you leave a
notebook, or close the tab, with edits that aren't saved.

A notebook not saved to a file yet (Untitled) is kept until you save it (**Save as…** in the header); the sidebar
lists it as **Untitled (unsaved)**.

The sidebar's **Outline** lists the headings of the Markdown cells (`#` to `###`, not those in code blocks) and the
named cells, in order; click one to go to its cell. The one at the top of the view is marked as you scroll.

The notebook doesn't keep a list of the queries you run: a notebook's cells are its record. (A `history.json` that an
earlier version left in the data folder is not read; you can delete it.)

The Untitled notebook is kept on your computer, in your data folder: `~/Library/Application
Support/pintail/notebook` on macOS, `~/.local/share/pintail/notebook` on Linux (or under `$XDG_DATA_HOME`),
`%APPDATA%\pintail\notebook` on Windows; `PINTAIL_NOTEBOOK_DATA` names another. So every notebook you start sees
it, whatever its port, and a restart doesn't lose it. Only you can read the folder: the cells may hold what others
shouldn't see. A page that kept it in the browser, as earlier versions did, moves it there the first time it opens.
Without a home folder it stays in the browser.

## Appearance

The header's theme button (◐ / ☀ / ☾) opens a menu: System, Light or Dark, and under Colours, the colour set: Pintail,
Paper or Slate (also in Commands, as Colours: …). Both choices are kept in the browser. Charts follow them. Paper is a
warm off-white page with blue ink, soft charcoal at night; Slate is cool blue-gray with indigo, deep navy at night. Each
set's accent is its charts' first series colour. By default both sides use the Pintail colours: graphite text, cells on a warm gray page (a deep green-gray at night), and the teal-green of
the bird's wing for what is picked, run or followed (the run button, the selected cell, keywords, links, a chart's first
series). Amber marks what needs a look (a result out of date, a link to renew) and red what failed. Every text colour,
in each set, reads at 4.5:1 or more on the backgrounds it is shown on.

## Security

- The notebook listens on 127.0.0.1 only: other computers can't reach it.
- Every request needs the token from the printed link; the page keeps it for the browser tab and takes it out of
  the address bar.
- Requests from other web sites are refused, including through DNS rebinding (the `Host` must be this machine).
- Markdown is shown with HTML turned off, so HTML in a notebook someone sent you is shown as text and never runs.
- An export is fetched once, within two minutes, from a one-time link, then deleted.

The notebook can read and write whatever the database and SQL can (`COPY`, `ATTACH`, files you query). Open only
notebooks you trust, as you would run only SQL scripts you trust.

## Limits

- One result is open at a time (see Results).
- The browser keeps the rows it has loaded: a few million rows of a few columns take a few hundred MB.
- Charts are drawn from rows in the browser, at most 1,000,000 rows.
- A notebook is for one person at a time; two browser tabs on one notebook see each other's saves as a change on
  disk.

## For developers

How the server and the page work, the routes, and how to build and test them:
[`crates/pintail-notebook/README.md`](../crates/pintail-notebook/README.md).

# pintail-notebook

PintailDB Notebook: a local web app in which SQL is written in cells and each cell's result is shown under it.
`pintail notebook [FILE]` opens the database, serves the page (built into the binary) on 127.0.0.1 behind a random
token, and opens the browser; notebooks are saved as `.pnb` JSON files in one folder. The same code runs a notebook
with no browser (`--run`) for scheduled reports and CI checks. It uses `pintail`, `pintail-parser` and
`pintail-common`; `pintail-cli` uses it for its `notebook` subcommand. The user's guide is [the notebook page of the manual](https://pintaildb.github.io/pintaildb/interfaces/notebook.html).

## Files

### Rust (`src/`, `build.rs`)

| File | What it does |
|---|---|
| `build.rs` | Embeds every file of `web/dist` (the output of `npm run build`) as the `ASSETS` table in `$OUT_DIR/assets.rs`; falls back to `src/fallback.html` when `web/dist` is missing, and warns when the web sources are newer than `web/dist`. |
| `src/lib.rs` | The server: `main` parses the options (`Options`, `Startup`), `App` holds the database, kernel, notebook folder and token, `serve` and `router` answer the `/api` routes (`/run`, `/results/{id}`, `/notebooks`, `/schema`, `/explain`, `/format`, `/export`, ...) and check the bearer token and `Host`; `run_cell` runs one cell. |
| `src/main.rs` | The `pintail-notebook` binary: calls `pintail_notebook::main`, the same as `pintail notebook`. |
| `src/kernel.rs` | `Kernel`: one connection on a thread of its own that runs every cell, streams result rows in `Page`s (`run`, `page`), and closes or cancels results (`close`, `cancel`). |
| `src/explore.rs` | What the page needs around a result: the catalog for the schema tree and completion (`schema`), a table's first rows (`peek`), a column's profile (`column_profile`), a cell's plan and its result written to a file to download. |
| `src/notebooks.rs` | Notebook files: `Notebook` and `Cell` (the `.pnb` JSON format), and `Folder`, which lists, reads, writes, renames and deletes them, refusing paths outside the folder and saves based on an older version. |
| `src/chain.rs` | Run cells: `run` runs another notebook's SQL cells on the same connection with the inputs given (`inputs_given`), at most `MAX_DEPTH` deep, refusing cycles. |
| `src/named.rs` | Named cells: `Script` runs the cell with its last query also kept as a temporary view of that name (`check_name` checks the name), and maps an error's place back to the cell. |
| `src/params.rs` | Inputs: `setup` sets each input as a connection variable from a checked `literal`, and `rewrite` / `inline` turn `$name` in a cell into `getvariable('name')`. |
| `src/location.rs` | `locate`: reads the `LINE n:` and caret lines of an engine error back into a line and column of the cell's SQL for the editor to mark. |
| `src/format.rs` | `format`: formats SQL (keywords in capitals, a clause a line, long lists and conditions one item a line), changing only whitespace and keyword case. |
| `src/headless.rs` | `pintail notebook FILE --run`: `main` runs the cells in order without a browser, exits 1 on the first failure, and writes a report with `report_html` or `report_markdown`. |
| `src/state.rs` | `Store`: keeps the cells of the Untitled notebook in the user's data folder (`default_dir`, or `PINTAIL_NOTEBOOK_DATA`). |
| `src/upload.rs` | A data file dropped on the page: `check_name` and `place` save a copy in the notebook folder under a free name, never writing over a file. |
| `src/fallback.html` | The page served when the binary was built without `web/dist`; it says how to build the web app. |

### Web app (`web/src/`)

| File | What it does |
|---|---|
| `web/src/main.ts` | Mounts `App.svelte` on the page. |
| `web/src/App.svelte` | The notebook: its cells, the file it is saved in, Run all, the header and the sidebar and tables panels. |
| `web/src/SqlCell.svelte` | A SQL cell: the editor, Run / Stop, and the result grid or error under it. |
| `web/src/MarkdownCell.svelte` | A Markdown cell, shown rendered and edited on double-click or Enter. |
| `web/src/InputCell.svelte` | An input cell: a value SQL cells read as `$name`; changing it runs the cells that read it. |
| `web/src/RunCell.svelte` | A run cell: picks another notebook of the folder and its inputs, and runs it on this connection. |
| `web/src/Editor.svelte` | The CodeMirror 6 editor of a SQL or Markdown cell, with the run keys and error marks. |
| `web/src/ResultGrid.svelte` | The rows of a result, drawn only where in view, fetching more pages as it scrolls. |
| `web/src/ChartView.svelte` | The Chart tab of a result: columns, aggregate and kind of chart, drawn with FacetViz. |
| `web/src/ColumnProfile.svelte` | A column's profile: NULLs, distinct values, min, max, mean and a histogram or the commonest values. |
| `web/src/TableColumnProfile.svelte` | The profile of a table's column in the tables panel, read by the server. |
| `web/src/TablePeek.svelte` | The first rows of a table or view, shown beside the tables panel. |
| `web/src/SchemaTree.svelte` | The tables panel: tables and views with their columns, a filter, and "Query" to add a cell. |
| `web/src/Sidebar.svelte` | The notebooks of the folder and the outline of the open one. |
| `web/src/CommandPalette.svelte` | The command palette: finds an action by its words and runs it. |
| `web/src/FindBar.svelte` | Find and replace in the text of every cell. |
| `web/src/api.svelte.ts` | The client of the server's API: keeps the token, sends it on each request, and wraps the routes (`info`, runs, pages, notebooks, ...). |
| `web/src/catalog.svelte.ts` | `catalog`: the schema the page knows, refreshed after a cell runs (`refreshCatalog`), with named cells' views (`setCellView`). |
| `web/src/completion.ts` | SQL completion from the catalog: `completionNamespace`, `looseCompletions`, `ranked`, and `quoter` for names that need quotes. |
| `web/src/notebook.ts` | The notebook in the page: `newCell`, `toFile`, and helpers for inputs and named cells (`paramsOf`, `usersOf`, `reads`). |
| `web/src/format.ts` | Text of result cells read from the Arrow buffers (`columnOf`), with timestamps, decimals and large integers in full. |
| `web/src/chart.ts` | A chart of a result's rows: `ChartSpec`, the aggregate over x and the sampled points FacetViz draws. |
| `web/src/chartOptions.ts` | `chartOptions` and `chartSvg`: the FacetViz options of a result's chart, for the page and as an SVG. |
| `web/src/profile.ts` | `profile`: a column's profile worked out from the rows the page holds. |
| `web/src/report.ts` | `reportHtml` and `reportMarkdown`: the notebook as one offline HTML file or Markdown, from what the cells show. |
| `web/src/markdown.ts` | `renderMarkdown`: Markdown to HTML with raw HTML and script links refused. |
| `web/src/copy.ts` | `tsv` and `markdownTable`: a result's values as text to paste. |
| `web/src/theme.svelte.ts` | `theme`, `chooseTheme` and `choosePalette`: light, dark or the system's, and the colour set (Pintail, Paper, Slate). |
| `web/src/turns.ts` | `inTurn` and `busy`: runs, plans and downloads go to the connection one at a time, in order. |
| `web/src/untitled.ts` | `loadUntitled` and `keepUntitled`: the cells of the Untitled notebook, kept by the server or the browser. |
| `web/src/app.css` | The page's styles, and the colours as `light-dark()` pairs: Pintail on `:root`, Paper and Slate under `data-palette` (the chart's own are in `chartOptions.ts`). |

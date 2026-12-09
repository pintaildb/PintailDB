# pintail-cli

`pintail-cli` builds the `pintail` binary, the interactive SQL shell of PintailDB. It opens a database file (or one
in memory), reads SQL and dot commands from the terminal, a pipe or the command line, and prints each result in the
chosen output mode: the default box table, CSV, JSON, Markdown, HTML and others. `pintail notebook` starts the
notebook web app from `pintail-notebook`. It runs SQL through the public API of `pintail` and uses `pintail-parser`,
`pintail-common` and `pintail-core` for helpers; no other crate depends on it.

## Files

### `src/`

| File | What it does |
|---|---|
| `src/main.rs` | The shell: `run()` parses the options and runs the init file and input loop; `Shell` holds the connection and the output settings, runs statements (`execute_statement`) and renders their results (`render_result`); `RenderMode` lists the output modes; `Interactive` and `ReaderInput` read lines from the line editor or a pipe; `format_error` prints errors. |
| `src/commands.rs` | The dot commands (`.mode`, `.headers`, `.read`, `.import`, `.tables`, ...): the `COMMANDS` table, `do_meta_command` that parses and runs one, and `metadata_completions` for Tab. |
| `src/completion.rs` | Tab completion: `completions` takes dot commands from the command table and SQL from `sql_auto_complete` on the shell's connection; `offered` and `replaced_end` decide what Tab inserts or lists. |
| `src/highlight.rs` | Colours: `Highlighter` keeps the per-element colours and dark/light/mixed modes, highlights SQL (`tokenize_sql`), dot commands (`tokenize_dot_command`) and errors (`tokenize_error`), and serves `.highlight*` and `.display_colors`. Pure: it returns text and never writes. |
| `src/renderers.rs` | The output modes other than the box table (`csv`, `json`, `jsonlines`, `markdown`, `html`, `insert`, `line`, `list`, `latex`, ...): `convert` casts a result's values to text and `render` draws it for a `RenderMode`. |
| `src/box_renderer.rs` | The default box table: `render` lays out a result with box characters, `BoxRendererConfig` holds the row and width limits, columns and rows that don't fit are elided, and `try_format_large_number` writes a large number in words ("1.23 million"). |
| `src/box_renderer/json.rs` | `format_value`: pretty-prints a nested or JSON value over several lines when its column is too narrow for it. |
| `src/box_renderer/tests.rs` | Tests of the box renderer's output for many result shapes and width limits. |
| `src/shortcuts.rs` | Keyboard shortcuts: `SHELL_SHORTCUTS` is the table `.help shortcuts` prints, and `bind_shortcuts` binds the same keys in rustyline. |
| `src/table_metadata.rs` | `render_table_metadata`: draws a box per table (columns, types, constraints, estimated rows) grouped by database and schema, packed side by side, from `TableInfo`s and a `MetadataConfig`; used by `.tables`, `.databases` and `DESCRIBE`. |
| `src/table_metadata/tests.rs` | Tests of the table-metadata renderer against the expected outputs in the `.txt` files beside it. |
| `src/highlight/tests.rs` | Tests of error and SQL highlighting, colour commands and `.display_colors` against the expected outputs in the `.txt` files beside it. |
| `src/highlight/*.txt` | Expected `.display_colors` outputs (plain, bold-underline, underline). |
| `src/table_metadata/*.txt` | Expected `.tables` / `DESCRIBE` drawings (TPC-H tables, long names, several databases, width limits, ...). |

### `tests/`

| File | What it does |
|---|---|
| `tests/command_help.rs` | Runs the binary and checks `.help` and the help a dot command prints after a bad option. |
| `tests/excel_output.rs` | Runs the binary and checks that `.excel` and `.once -e` write the next result to a temporary file and open it. |

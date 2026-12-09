# pintail-parser

The SQL parser of PintailDB. It tokenizes SQL text, matches the tokens against a PEG grammar to build a parse
tree, and transforms that tree into the unbound AST that the binder works on. It also provides SQL
autocompletion, the SQL formatter and keyword lists. It uses `pintail-common`; `pintail-core`, `pintail-main`
and the shell and notebook crates use it.

## Files

| File | What it does |
|---|---|
| `src/lib.rs` | The entry points: `parse` (one `ParsedStatement` parse tree per statement), `parse_ast` / `parse_ast_with` / `parse_ast_with_text` (AST statements, with `ParserOptions`), `recognize`, `completion_suggestions`, `highlight_tokens` and the syntax error messages. |
| `src/ast.rs` | The unbound AST (`Statement`, `SelectStatement`, `QueryNode`, `Expr`, `Literal`, `QualifiedName`, ...) and its `Display`, which renders SQL that parses back to the same tree; `sql_identifier` and `sql_string` quoting helpers. |
| `src/autocomplete.rs` | `auto_complete`: suggests what may follow the input, using the grammar and a `CatalogProvider` for names, ranked against the unfinished last word (`Suggestion`, `Candidate`). |
| `src/grammar.rs` | `Grammar`: compiles the PEG grammar text into rules (`Rule`, `Node`, `Terminal`); `Grammar::pintaildb` returns the built-in grammar. |
| `src/keywords.rs` | Keyword categories from the keyword lists: `categories`, `is_keyword`, `is_reserved` and `keyword_list` (what `pintaildb_keywords()` returns). |
| `src/matcher.rs` | `Matcher`: matches tokens against grammar rules and builds the parse tree (`ParseNode`, `TerminalValue`); also gathers autocomplete suggestions (`MatcherSuggestion`, `SuggestionState`). |
| `src/pool.rs` | A pool of parser threads with large stacks, kept for reuse because parsing recurses deeply. |
| `src/sql_formatter.rs` | `format_sql` with `FormatterConfig` and `KeywordCase`: the SQL pretty-printer behind `pintaildb_format_sql` and `EXPLAIN (SQL)`. |
| `src/tokenizer.rs` | `tokenize` into `Token`s, plus `tokenize_for_highlight` (keeps comments) and `tokenize_for_completion` (finds the word being completed). |
| `src/transformer.rs` | `Transformer`: turns parse trees into the AST, handling SELECT and expressions; `visit_expr_mut` and the query-node visitors. |
| `src/transformer/statements.rs` | Transformers for the statements other than SELECT: CREATE, INSERT, UPDATE, DELETE, DROP, SET, PRAGMA, PREPARE/EXECUTE, transactions and more. |
| `src/transformer/statements/alter.rs` | ALTER, COMMENT ON and SHOW / DESCRIBE / SUMMARIZE. |
| `src/transformer/statements/match_recognize.rs` | MATCH_RECOGNIZE: row pattern recognition over a table. |
| `src/transformer/statements/pivot.rs` | PIVOT / UNPIVOT statements and table operators, MERGE INTO and NEAREST joins. |
| `src/transformer/statements/utility.rs` | COPY, EXPORT / IMPORT, ATTACH, VACUUM / ANALYZE and LOAD / INSTALL, with their shared option lists. |
| `src/unicode.rs` | `strip_unicode_spaces`: replaces Unicode spaces outside quotes and comments with ASCII spaces, keeping byte offsets. |
| `grammar/` | The PEG grammar (`inlined_grammar.gram`) and the keyword lists by category (`keywords/*.list`), compiled into the crate with `include_str!`. |

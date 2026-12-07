# Tasks

Standing rules: CLAUDE.md. As with `ENUM`, a module program has no `qb64pe.exe` output: it is judged by a
reviewed output of our own and, where one can be written, by a twin in plain QB64 that QB64pe records.

## 1. Before modules

- [x] 1.1 Fix `v83_c4` (design D13): in `Checker::call` and where a `NameRef` is resolved
  (`crates\sema\src\check\expr.rs`), a dotted name whose head is a record variable of the procedure's own
  scope is read as a member access before a procedure is looked up. Remove the bug from `STATUS.md`'s known
  bugs and say which program shows it. Verify: `verification\v83_c4` passes against QB64pe's recording;
  `v83_c1` and `v83_c2` are unchanged; `cargo test -p qb64rust-sema`.
- [x] 1.2 Record in `DECISIONS.md` that modules are built as this change, with the user's answers to the
  seven points of `design.md`, "Context" (written 2026-12-06, before the change was applied). Verify: the
  row is there and names this change.
- [x] 1.3 Start the family `v84`. Measure with `qb64pe.exe`, one program each, that it rejects
  `$EXTENSIONS:MODULES`, a `MODULE` line, an `EXPORT` line and an `IMPORT` line, each alone, and record at
  which line. Add the family's line to `verification\README.md`. Verify: the four recordings exist; write
  what each shows into `design.md` under D2.

## 2. The statements and the module's file

- [x] 2.1 Add `Feature::Modules` (design D1). Verify: the unit tests of `extensions.rs` name it; the CLI test
  of "Listing the extensions" prints three lines; `cargo test -p qb64rust-base`.
- [x] 2.2 Parse `MODULE`, `EXPORT` and `IMPORT` (design D2): the kinds, `parser\module.rs`, the AST types, the
  head-of-file flag, the error for `IMPORT` in an included file, the reserved words in both spellings, and
  the refusal of `IMPORT PYTHON "…"`. Verify: frontend snapshots `tests\frontend\module_*.bas` for the error
  scenarios of "The MODULE statement", "The EXPORT list" ("Below a statement"), "The IMPORT statement",
  "Where IMPORT stands" and "An import of another kind is refused"; unit tests in `crates\syntax` for each
  form of `IMPORT`; the parser's fuzz target runs 60 s without a panic.
- [x] 2.3 Give the error for the three words with the feature off (design D2). Verify: frontend snapshots for
  "MODULE, EXPORT and IMPORT where they are no words", and the program of "A variable named import" prints
  ` 2`.
- [x] 2.4 Load module trees (design D3): `Loader::load_module`, its `FileLoader` implementation, the
  `ModuleTree`s of `ParsedProgram`, `module_order`, the cycle check, the precompiler's starting state of a
  module, and the error for a module file built as the main file. Verify: CLI tests in
  `crates\driver\tests\it` with temporary folders for each scenario of "Finding the module's file" (the
  scenario of two matching files on Linux only), "No import cycle" and "A module file is not a program";
  unit tests of the order in `crates\syntax`.
- [x] 2.5 Write the documents of the statements: the page `meta-extensions.md` (the list of features), the
  row of `MODULES` in the chapter `extensions.md`, the `$EXTENSIONS` section of `docs\MANUAL.md`, and the
  rows of `docs\LAYOUT.md` for the new source files. The chapter `modules.md` and the pages of `MODULE`,
  `EXPORT` and `IMPORT` moved to task 3.9: `reference.py --check` checks a page's sources against the
  merged specs only, so they are written after the spec `language/modules` is synced. Verify:
  `reference.py render` and `reference.py --check` pass.

## 3. Names in `sema`

- [x] 3.1 Enter each module's names under their qualified names and route every lookup through
  `crates\sema\src\check\modules.rs` (design D4), naming each changed call site in the commit. Run pass 1 over
  the module trees (design D5). Verify: no existing snapshot changes; frontend snapshots for "A module sees
  only its own names" and "Variables are declared in a module"; the twin of "A module and a program" in
  plain QB64 (`FUNCTION Words.Hello`) prints what the module program prints.
- [x] 3.2 Check the `EXPORT` lists and the exports' types (design D6), and the hiding of names that are not
  exported. Verify: frontend snapshots for the error scenarios of "The EXPORT list", "What a module hides"
  and "An export's types are exported too"; a verification program for "Used inside its module".
- [x] 3.3 Resolve names from other files (design D4, D8): qualified names, aliases, bare imports, an export
  followed by an enum's member or a record's field, exported variables read, set and passed by reference.
  Verify: verification programs with reviewed outputs for "A module's names from another file", "Names
  imported bare", "An exported variable" and "An alias", each with its twin in plain QB64 where the
  scenario has no hidden state; frontend snapshots for their error scenarios.
- [x] 3.4 Add the clash rule (design D7). Verify: frontend snapshots for each scenario of "A module's name
  clashes with no other name"; the scenario "A file without the feature" passes against a QB64pe recording.
- [x] 3.5 Run a module's top level before the main program (design D5): pass 2 in `module_order`, the
  statements appended to `Program::stmts`, the module's `DIM SHARED` variables seen by its procedures and
  its plain `DIM` ones only through `SHARED`, the defaults and the explicit flag per module. Verify:
  verification programs for "A module's statements run before the main program", "A module's own
  variables" and "A module starts with the defaults", with a twin in plain QB64 of the order of statements;
  a frontend snapshot for "A plain DIM in a procedure", whose message names the top-level declaration.
- [x] 3.6 Refuse what a module file does not hold yet (design D9), with the list of program-wide
  metacommands built from `Checker::meta`. Write the list into `design.md` D9. Verify: a frontend snapshot
  for each statement and metacommand of the list, and the program of "A label in a procedure" builds.
- [x] 3.7 Allow `DECLARE LIBRARY` in a module (design D14): the procedure's key through `qualify` in
  `declare_external` (`crates\sema\src\check\library.rs`), its C name unchanged, its path read from the
  module's folder, and the export check of its parameters' types. Verify: verification programs with
  reviewed outputs for "An exported C function" and "Used inside its module" of "A C library in a module",
  with a header in `verification\v84_mod\`, and a twin in plain QB64 for the first; a frontend snapshot for
  "A hidden C function"; one program where two modules declare the same C function, whose C++ compiles.
- [x] 3.8 Show that the other builds take modules (design D4, "How a name is shown", and D12): one module
  program built with `--coverage`, with the value trace and with the call trace, stepped in a debugger test,
  and built for wasm; a runtime error in a module's procedure names `Words.` and the procedure. Verify: a CLI
  test for each of the first four and for the error message; the program named in one browser run of
  `tools\wasm\browser.mjs`.
- [x] 3.9 Sync the spec `language/modules` into `openspec\specs\`, then write the pages these tasks make
  wrong or need: a new chapter `docs\reference\chapters\modules.md` with the rules of sections 3.1 to 3.7,
  which also says what runs before the main program and what a module file does not hold yet; new pages
  for `MODULE`, `EXPORT` and `IMPORT` in `docs\reference\entries\` from `reference.py skeleton`; the row of
  `MODULES` in `extensions.md`, which says it is being built; the pages `dim.md`, `shared.md`, `declare-library.md`, `option-_explicit.md`,
  `on-error.md`, `data.md` and `type.md`
  where they say what holds in a module (check each file's name first). Add the row of
  `DIVERGENCES-QB64PE.md` only if a program with `MODULES` off now differs from QB64pe; the fix of `v83_c4`
  makes it agree. Verify: `reference.py render` and `reference.py --check` pass.

## 4. The formatter and the editor

- [x] 4.1 Format the statements (design D11). Verify: format tests for each scenario of "Layout of MODULE,
  EXPORT and IMPORT lines" and "Module names spelled as declared"; a formatted module program compiles to
  the same C++ as before formatting.
- [x] 4.2 Add modules to the language server (design D10): `SymbolKind::Module` with its arms in every
  match, the two references of `Words.Tidy$`, a bare import's reference, a module file as its own program,
  completion, hover, definition, references and rename across files, and the refusal to rename a module.
  Verify: tests in `crates\lsp\tests\it` and `crates\driver\tests\it\language_features.rs` for each scenario
  of the delta of spec `editor/language-server`.
- [x] 4.3 Add the patterns to `vscode\syntaxes\qb64rust.tmLanguage.json`, and a line to `vscode\CHANGELOG.md`.
  Verify: the grammar's tests in `vscode` pass with a case for each scenario of "Highlighting of extension
  words".
- [x] 4.4 Show the build cache and the switch end to end: a CLI test for "Imported module files in the build
  cache" and for "The group turns modules on". Verify: both tests pass.

## 5. Close

- [x] 5.1 Add the `SOMEDAY.md` rows: each item of design D9 as a row of its own; the block form with
  several modules in one file; read-only exported variables; the
  dependencies of a project as a place `IMPORT` searches (point to the dependencies change). Edit the row
  "The first language extensions behind the switch" to say modules are built. Verify: each row names this
  change.
- [x] 5.2 Run `just quick` in the background and read its log. Verify: every step passes, and no snapshot of
  a program without `MODULES` changed (`git status --short` shows only new snapshot files).
- [x] 5.3 Update `STATUS.md`'s "Next": modules built, lists and maps next. Verify: it names this change as
  built, not archived.

## Workflow follow-up

- `check full` in the suites VM, at the merge into `main`.
- Archive the change after the user has reviewed it.

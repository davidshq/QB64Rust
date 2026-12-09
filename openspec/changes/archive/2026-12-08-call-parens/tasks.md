# Tasks

Standing rules: CLAUDE.md. What this change does differently:

- A program with `CALLPARENS` on cannot be recorded with `qb64pe.exe`. Its output is reviewed and kept in
  `tests\verification\diverged\`, and a twin written with `CALL` is recorded with `qb64pe.exe` beside it
  (design 11).
- No program of `tests\guide\recipes\` or `tests\guide\tutorial\` is edited (design 10).

## 1. Decisions and the feature

- [x] 1.1 Put design decisions 2, 3, 4 and 9 to the user, one at a time, each with the panel's view. Write a
      `DECISIONS.md` row with the answers and with `CALLPARENS` joining `next`. If an answer differs from the
      recommendation, change the specs and the design of this change before any code. Done when the row is
      written and `openspec validate call-parens --strict` passes.
- [x] 1.2 Add `Feature::CallParens` to `crates\base\src\extensions.rs` (`FEATURES`, group `QB64RUST`, no
      underscore spelling). Verify with unit tests there, and with tests in
      `crates\driver\tests\it\language_features.rs` for `--list-extensions` (five lines), `$EXTENSIONS:_CALLPARENS`
      (unknown name) and `$EXTENSIONS:QB64RUST, !CALLPARENS`.
- [x] 1.3 Edit `docs\reference\chapters\extensions.md`, `docs\reference\entries\meta-extensions.md` and
      `docs\reference\chapters\editions.md` to name the feature and say that `next` turns it on. Add the
      `CHANGELOG.md` entry, marked **BREAKING** for `next`, with the note of design Risks 1. Verify with
      `reference.py render` and `reference.py --check`.

## 2. Reading and checking the call

- [x] 2.1 Parser: the new branch of `call_stmt` in `crates\syntax\src\parser\call.rs`, and the accessor on
      `ast::CallStmt` (design 5). Verify with tests in `crates\syntax\tests\it\parser.rs`: `Show(3, 4)`,
      `Show (3, 4)`, `Refresh()`, `Show (3), 4`, `Bump (n) + 1`, `_PUTIMAGE (0, 0)` and `Show(3, 4): x = 1`, each
      with the feature on and off, and the off trees equal to today's.
- [x] 2.2 Sema: the three cases of design 6 in `crates\sema\src\check\proc.rs`, and the built-in statement
      with one argument in parentheses. Verify with `cargo test -p qb64rust-sema` and with programs in
      `tests\frontend\`, one for each error of spec `language/procedures` and one for `Show(3, 4)` with the
      feature off.
- [x] 2.3 Sema: the same cases in `coll_op_stmt` (`crates\sema\src\check\collections.rs`). Check a module's
      SUB and a `DECLARE LIBRARY` SUB. Verify with `tests\frontend\` programs for `names.Add "Ann"` with the
      feature on and off, and with tests in `crates\driver\tests\it\modules.rs`.
- [x] 2.4 Add the verification family (the next free number after `v85`): calls with one, two and no
      arguments, `Bump(n)` and `Bump((n))`, a module's SUB, a `DECLARE LIBRARY` SUB, a list's and a map's
      operations, a call in a one-line `IF` and after `:`. Write each program's twin with `CALL`, record the
      twins with `qb64pe.exe`, read each `qb64rust` output against its twin's, and keep it in
      `tests\verification\diverged\`. Add the family's line to `tests\verification\README.md` and the programs to
      `pass.list`. Verify by running the family's programs on the host, named one by one.
- [x] 2.5 Edit the merged specs' pages of the reference: `docs\reference\chapters\procedures.md` (the two
      forms, and the table of `Bump(n)` with the feature on and off), `chapters\collections.md`, and the
      entries `call.md` and `sub.md`. Verify with `reference.py render` and `reference.py --check`.
- [x] 2.6 The editor: signature help and go-to-definition on `Show(3, 4)` with the feature on. Verify with
      tests in `crates\lsp\tests\it\server.rs`; fix `crates\lsp` only where a test fails.

## 3. The formatter

- [x] 3.1 Layout: no blank before `(` of a call in a file with the feature on (design 8). Verify with tests
      in `crates\format\tests\it\rules.rs`, and that `format-oracle` (`cargo test -p qb64rust-driver
      format_oracle`) is unchanged.
- [x] 3.2 The rewrite `CallParens`: the setting in `crates\base\src\layout.rs`, `-f:CallParens=`, the
      `[format]` key `call-parens` in `crates\driver\src\settings.rs`, the rewrite and its notice in
      `crates\format\src\walk.rs` (design 7). Verify with a test in `rules.rs` for each row of design 7's table,
      and tests in `crates\driver\tests\it\cli.rs` for the key and the notice.
- [x] 3.3 Add `CallParens` to `check`'s step `format-rewrites`, compiling the output with `CALLPARENS` on.
      Verify on the host with five programs named one by one that call SUBs in each old form.
- [x] 3.4 Say how long the step takes, then run `check format-rewrites` (a host step, alone). Record the result and the
      added time in `STATUS.md`. Done when no program's C++ differs, or each difference is a bug fixed here.
- [x] 3.5 Document the setting in `docs\MANUAL.md` (format settings) and the move of a project in
      `docs\reference\chapters\editions.md`. Verify by running the documented command on a scratch program.

## 4. Moving the repository's own programs

- [x] 4.1 `qbtest.bm` and `qbtest.bi`: calls inside them use `CALL`. Move the test files of
      `crates\driver\tests\it\unit_tests.rs` and the unit-test examples of `docs\MANUAL.md` that are in `next`.
      Verify with `cargo test -p qb64rust-driver unit_tests`.
- [x] 4.2 `crates\driver\src\init.rs` and `vscode\src\newProject.ts`: the programs they write. Verify with
      their tests, and by building the program `qb64rust init` writes.
- [x] 4.3 Run the rewrite over the programs of the extension families and `tests\frontend\coll_*.bas` that
      have the group on, and over the BASIC text inside `crates\driver\tests\it\editions.rs`, `modules.rs`,
      `language_features.rs` and `cli.rs`. Verify that no recording changes and that `cargo test -p
      qb64rust-driver` passes.
- [x] 4.4 `guide_programs_compile_in_the_next_edition`: turn `CALLPARENS` off for the recipes and the tutorial
      (design 10). Verify that the test passes and that it fails when the line that turns it off is removed.

## 5. Records and the whole

- [x] 5.1 Edit `SOMEDAY.md`: remove the `call-parens` row this change builds, keep the lint's row and reword
      its open question to what is true now. Add rows for what the proposal leaves out (the editor's quick
      fix, a FUNCTION called as a statement).
- [x] 5.2 Update `STATUS.md` "Next", and the OpenSpec change `guide-topics`: its tasks' header no longer waits.
- [x] 5.3 List the game repos whose `qb64rust.toml` has `edition = "next"`, and tell the user which need the
      rewrite. Nothing is edited there.
- [x] 5.4 Run `just quick` in the background and read its log. Say what ran and what stood.

## Workflow follow-up

- `check full` in the suites VM before the merge, as for any change.
- Archive the change after the user's review.

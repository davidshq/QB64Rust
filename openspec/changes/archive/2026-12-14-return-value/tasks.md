# Tasks

Standing rules: AGENTS.md. What this change does differently:

- A program with `RETURNVALUE` on cannot be recorded with `qb64pe.exe`. Its output is reviewed and kept in
  `tests\verification\diverged\` (design 9).
- The `DECISIONS.md` rows of 2026-12-13 and 2026-12-14 hold the user's design. Nothing is open.

## 1. Decisions and the feature

- [x] 1.1 Add `RETURNVALUE` joining `next` as a breaking setting to `DECISIONS.md`. The design's questions
      are answered (`studies\64` §1). Done when the row is written and
      `openspec validate return-value --strict` passes.
- [x] 1.2 Add `Feature::ReturnValue` to `crates\base\src\extensions.rs` (`FEATURES`, group `QB64RUST`, no
      underscore spelling). If another new feature merged since this change was written, bring the delta of
      `compiler/extensions` up to the list as it now is. Verify with unit tests there, with
      `cli::extensions_list` for `--list-extensions`, and with `tests\frontend\` programs for
      `$EXTENSIONS:_RETURNVALUE` (unknown name) and `$EXTENSIONS:QB64RUST` with a FUNCTION that holds
      `RETURN 2`.
- [x] 1.3 Edit `docs\reference\chapters\extensions.md`, `docs\reference\entries\meta-extensions.md` and
      `docs\reference\chapters\editions.md` to name the feature and say that `next` turns it on. Add the
      `CHANGELOG.md` entry under what `next` gained, marked breaking, naming `GOSUB` and the forms that go
      with it. Verify with `reference.py render` and `reference.py --check`.

## 2. RETURN in a procedure, and GOSUB off

- [x] 2.1 Parser: the field for the kind of body in `crates\syntax\src\parser\proc.rs`, the node kind
      `ProcReturnStmt` in `crates\syntax\src\kind.rs`, read by `jump_stmt` (`parser\flow.rs`) when the
      feature is on, and `ProcReturnStmt::values()` in `ast.rs` (design 6). Verify with tests in
      `crates\syntax\tests\it\parser.rs`: `RETURN`, `RETURN 5`, `RETURN row`, `RETURN a + b`, `RETURN a, b`
      and `IF x THEN RETURN 1 ELSE RETURN 2` in a FUNCTION and in a SUB, `RETURN 100` and `RETURN lab` in
      the main module, each with the feature on and off, and the off trees equal to today's.
- [x] 2.2 Sema: `proc_return` in `crates\sema\src\check\flow.rs` for one value and for a SUB (design 7).
      Verify with `cargo test -p qb64rust-sema` and with programs in `tests\frontend\` or the corpus slice
      for each scenario of spec `language/procedures`, "RETURN with a value in a FUNCTION" and "RETURN
      leaves a SUB".
- [x] 2.3 Sema: the refusals of design decision 3 in `check\flow.rs` and where the event statements are
      checked. Verify with programs in `tests\frontend\` for each scenario of "GOSUB is off where
      RETURNVALUE is on", and with `cargo test -p qb64rust-sema`.
- [x] 2.4 Edit the reference: `docs\reference\entries\function.md` and `sub.md` (the forms); `gosub.md`,
      `on.md`, `timer.md`, `key.md` and `strig.md` (what is refused where the feature is on, and the SUB
      form to write); and the chapters `procedures.md` and `control-flow.md`. Verify with
      `reference.py render` and `reference.py --check`.

## 3. Several results

- [x] 3.1 Parser: the node kinds `ResultList` (`RETURNS` in the header) and `MultiAssignStmt` (the list of
      targets), in `parser\proc.rs`, `parser\assign.rs` and the statement dispatch of `parser\mod.rs`
      (design 6). Verify with tests in `crates\syntax\tests\it\parser.rs`: `FUNCTION f RETURNS LONG`,
      `FUNCTION f (a) RETURNS STRING`, a header with two and three named results; `q, r = f(1)`,
      `p.x, v(1) = f(1)`, `v(1), r = f(1)` (a call of a SUB, as today), a SUB call `Show a, b`, `PRINT , x`
      and `LOCATE , 5`, each with the feature on and off, and the off trees equal to today's.
- [x] 3.2 Sema: a procedure's results in `crates\sema\src\lib.rs`, the hidden parameters and `proc_return`
      for several values, the check of a `MultiAssignStmt` in `crates\sema\src\check\mod.rs`, and the errors
      in `check\expr.rs` and `assign` (design 7). Read first whether hidden reference parameters and hidden
      locals carry each type a result may have (a string, a record, a list); if one does not, say what is
      missing before adding it. Verify with `cargo test -p qb64rust-sema` and with programs in
      `tests\frontend\` for each error of "A FUNCTION header with RETURNS", "The results of a FUNCTION are
      its variables", "RETURN with several values" and "Where a call with several results may stand".
- [x] 3.3 Modules: an exported FUNCTION carries its results (`crates\sema\src\check\modules.rs`). Verify
      with a test in `crates\driver\tests\it\` where a file imports a module and takes two results.
- [x] 3.4 Edit the reference: `RETURNS` and several results in `function.md`, the list of targets in
      `let.md`, and the chapter `procedures.md`. Verify with `reference.py render` and
      `reference.py --check`.
- [x] 3.5 The formatter (`crates\format\`, design 8) and the editor (`crates\lsp\`: hover and signature
      help show the results with their names). Verify with tests in `crates\format\tests\it\rules.rs` and
      `crates\driver\tests\it\language_features.rs`, and that `format-oracle`
      (`cargo test -p qb64rust-driver format_oracle`) is unchanged.
- [x] 3.6 Add the verification family (the next free number): one result of each type with its conversion;
      a `RETURN` in a loop, in a `SELECT CASE` and in a one-line `IF`; a FUNCTION that calls itself; a
      FUNCTION that uses its name and `EXIT FUNCTION` beside `RETURN`; a bare `RETURN` in a SUB; two and
      three results of mixed types, among them a string, a record and a list; targets that are elements
      and members; `m, n = Swap(m, n)`; the order of the values and of the targets; a run-time error in a
      value and in a target's index, with `ERL`; a timer, a key and a joystick button handled by a SUB.
      Read each `qb64rust` output, and keep it in `tests\verification\diverged\`. Add the family's line to
      `tests\verification\README.md` and the programs to `pass.list`. Verify by running the family's
      programs on the host, named one by one.
- [x] 3.7 A test in `crates\driver\tests\it\editions.rs`: a program in the edition `next`, with no
      `$EXTENSIONS` line, with one result and with two, and one with a `GOSUB` that fails to compile. Then
      find the programs of the documentation and of `tests\` that are written for `next` and use `GOSUB`,
      and change them to SUBs. Verify with `cargo test -p qb64rust-driver editions` and the documentation's
      own check.
- [x] 3.8 `RETURNS` in place of the header's `AS type` (design decision 4): `RETURNS type` read where
      `COLLECTIONS` is on, and the error for `AS type` in `crates\sema\src\check\proc.rs`. Then change every
      file of this repo that holds the old form, about 90 on 2026-12-14: the programs under `tests\`, the
      reference's pages (`function.md`, `list.md`, `map.md`, the chapters `procedures.md` and
      `collections.md`), the guide, and the standard modules. Record the changed verification programs'
      outputs again where the source is part of the output. Update the row "A FUNCTION that returns a user
      type" of `docs\todo\someday\qb64pe-features.md`, which names the old form as built. Verify with
      programs in `tests\frontend\` for each scenario of spec `language/collections`, "A FUNCTION's result
      written with RETURNS", with `cargo test -p qb64rust-driver` for the tests that hold such programs,
      and with `reference.py render` and `reference.py --check`.

## 4. Records and the whole

- [x] 4.1 Add rows to `docs\todo\someday\language.md` for what the proposal leaves out: targets declared in
      the same line; leaving a result out; a group of values as a value of its own; and a `TRY` block
      for run-time errors (`studies\64` §5).
- [x] 4.2 Rewrite rows 3 and 4 of `studies\63` §3, and `studies\64` §1 and §6, to say what was built. Update
      `STATUS.md` "Next" and its "Waiting on the user" line for `studies\63`.
- [x] 4.3 Run `just quick` in the background and read its log. Say what ran and what stood. Then say how
      long `check full` in the suites VM takes and start it when the user agrees: the change reaches every
      program written for `next`, which the fast checks cannot show (AGENTS.md working rule 6, case 2).

## Workflow follow-up

- Civil War Strategy turns `RETURNVALUE` on in its own `qb64rust.toml` when it chooses to; that is the game's
  decision, in its repo.
- Archive the change after the user's review.

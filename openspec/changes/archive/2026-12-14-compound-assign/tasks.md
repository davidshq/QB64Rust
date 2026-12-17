# Tasks

Standing rules: AGENTS.md. What this change does differently:

- A program with `OPASSIGN` on cannot be recorded with `qb64pe.exe`. Its output is reviewed and kept in
  `tests\verification\diverged\`, and a twin written in the long form is recorded with `qb64pe.exe` beside it
  (design 8).

## 1. Decisions and the feature

- [x] 1.1 Put design decisions 1, 2, 4 and 5 to the user, one at a time, each with the panel's view. Write a
      `DECISIONS.md` row with the answers and with `OPASSIGN` joining `next`. If an answer differs from the
      recommendation, change the specs and the design of this change before any code. Done when the row is
      written and `openspec validate compound-assign --strict` passes.
- [x] 1.2 Add `Feature::OpAssign` to `crates\base\src\extensions.rs` (`FEATURES`, group `QB64RUST`, no
      underscore spelling). If another new feature merged since this change was written, bring the delta of
      `compiler/extensions` up to the list as it now is. Verify with unit tests there, with
      `cli::extensions_list` for `--list-extensions`, and with `tests\frontend\` programs for
      `$EXTENSIONS:_OPASSIGN` (unknown name) and `$EXTENSIONS:QB64RUST` with `n += 1`.
- [x] 1.3 Edit `docs\reference\chapters\extensions.md`, `docs\reference\entries\meta-extensions.md` and
      `docs\reference\chapters\editions.md` to name the feature and say that `next` turns it on. Add the
      `CHANGELOG.md` entry under what `next` gained (not breaking). Verify with `reference.py render` and
      `reference.py --check`.

## 2. The statements

- [x] 2.1 Parser: the operator in `assign_stmt` (`crates\syntax\src\parser\assign.rs`) and in the statement
      dispatch of `parser\mod.rs`, when the feature is on, and `AssignStmt::op()` in `ast.rs` (design 3).
      Verify with tests in `crates\syntax\tests\it\parser.rs`: `n += 1`, `a(i) -= 2`, `r.count *= 3`,
      `names[0] += 1`, `LET n += 1` and `n + = 1`, each with the feature on and off, and the off trees equal
      to today's.
- [x] 2.2 Sema: in `assign` (`crates\sema\src\check\mod.rs`), build the operation on a read of the target's
      place and store it through `assign_place`; add `pinned_place` for indexes that must be kept (design 4),
      after reading how `SWAP` handles its places; refuse a FUNCTION's own name (design 6). Verify with
      `cargo test -p qb64rust-sema` and with programs in `tests\frontend\` for each scenario of spec
      `language/compound-assignment`, "Where a compound assignment is refused", and one with the feature off.
- [x] 2.3 Write the reference: a new chapter `docs\reference\chapters\compound-assignment.md` (the three
      statements, the long form they stand for, that the target is evaluated once, the refusals), a pointer
      to it in `docs\reference\entries\let.md`, and the chapter's row in `docs\LAYOUT.md` if chapters are
      listed there. Verify with `reference.py render` and `reference.py --check`.

## 3. The formatter and the recorded programs

- [x] 3.1 Layout of an `AssignStmt` with an operator in `crates\format\src\stmt\` (design 7). Verify with
      tests in `crates\format\tests\it\rules.rs`, and that `format-oracle`
      (`cargo test -p qb64rust-driver format_oracle`) is unchanged.
- [x] 3.2 Add the verification family (the next free number): each operator on each numeric type and on
      strings; the conversion to the target's type; targets that are an array element, a member, a member
      array's element, a list's item and a map's item; a FUNCTION in an index, called once; the order of
      index and value; a run-time error in the value with `ERL`. Write each program's twin in the long form,
      record the twins with `qb64pe.exe`, read each `qb64rust` output against its twin's, and keep it in
      `tests\verification\diverged\`. Add the family's line to `tests\verification\README.md` and the
      programs to `pass.list`. Verify by running the family's programs on the host, named one by one.
- [x] 3.3 A test in `crates\driver\tests\it\editions.rs`: a program in the edition `next`, with no
      `$EXTENSIONS` line, that uses the three operators. Verify with `cargo test -p qb64rust-driver editions`.

## 4. Records and the whole

- [x] 4.1 Add rows to `docs\todo\someday\language.md` for what the proposal leaves out: the other operators
      (`/=`, `\=`, `^=`, `MOD=`), and a formatter rewrite that turns `x = x + 1` into `x += 1`.
- [x] 4.2 Mark row 2 of `studies\63` §3 as built, in the study's text. Update `STATUS.md` "Next" and its
      "Waiting on the user" line for `studies\63`.
- [x] 4.3 Run `just quick` in the background and read its log. Say what ran and what stood.

## Workflow follow-up

- `check full` in the suites VM before the merge, as for any change.
- Civil War Strategy may turn `OPASSIGN` on in its own `qb64rust.toml`; that is the game's decision, in its
  repo.
- Archive the change after the user's review.

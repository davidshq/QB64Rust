# Tasks

Standing rules: AGENTS.md. What this change does differently:

- A program with `DIMINIT` on cannot be recorded with `qb64pe.exe`. Its output is reviewed and kept in
  `tests\verification\diverged\`, and a twin written with a separate `DIM` and assignment is recorded with
  `qb64pe.exe` beside it (design 10).

## 1. Decisions and the feature

- [x] 1.1 Put design decisions 2, 3, 4 and 5 to the user, one at a time, each with the panel's view. Write a
      `DECISIONS.md` row with the answers and with `DIMINIT` joining `next`. If an answer differs from the
      recommendation, change the specs and the design of this change before any code. Done when the row is
      written and `openspec validate declare-with-value --strict` passes.
- [x] 1.2 Add `Feature::DimInit` to `crates\base\src\extensions.rs` (`FEATURES`, group `QB64RUST`, no
      underscore spelling). Verify with unit tests there, with `cli::extensions_list` for `--list-extensions`
      (six lines), and with `tests\frontend\` programs for `$EXTENSIONS:_DIMINIT` (unknown name) and
      `$EXTENSIONS:QB64RUST` with `DIM n AS LONG = 5`.
- [x] 1.3 Edit `docs\reference\chapters\extensions.md`, `docs\reference\entries\meta-extensions.md` and
      `docs\reference\chapters\editions.md` to name the feature and say that `next` turns it on. Add the
      `CHANGELOG.md` entry under what `next` gained (not breaking). Verify with `reference.py render` and
      `reference.py --check`.

## 2. A DIM with a value

- [x] 2.1 Parser: the node kind `DimValue` in `crates\syntax\src\kind.rs`, read by `dim_item`
      (`crates\syntax\src\parser\decl.rs`) when the feature is on, and `DimItem::value()` in `ast.rs` (design
      6). Verify with tests in `crates\syntax\tests\it\parser.rs`: `DIM n AS LONG = 5`, `DIM n% = 5`,
      `DIM AS LONG a = 1, b = 2`, `DIM s AS STRING * 4 = "ab"`, `DIM SHARED t AS LONG = 1`, `STATIC c AS LONG = 0`,
      each with the feature on and off, and the off trees equal to today's.
- [x] 2.2 Sema: in `declare_items` (`crates\sema\src\check\decl.rs`), check the value as an assignment and push
      it, taking the common part of `assign` (`check\mod.rs`) into a function both call; refuse the cases of
      spec `language/arrays-and-types`, "Where a DIM value is refused" (design 7). Verify with
      `cargo test -p qb64rust-sema` and with programs in `tests\frontend\`, one for each refusal and one with the
      feature off.
- [x] 2.3 Edit the reference: `docs\reference\entries\dim.md` (the form, that the value is assigned each time
      the line runs, the refusals). `docs\reference\chapters\arrays-and-types.md` covers arrays and records
      only, and nothing in it becomes wrong. Merge the delta of `language/arrays-and-types` into the main spec.
      Verify with `reference.py render` and `reference.py --check`.

## 3. A FOR line that declares its counter

- [x] 3.1 Parser: the `AsClause` in `for_header_parts` (`crates\syntax\src\parser\blocks.rs`) when the
      feature is on, and `ForHeader::as_clause()` in `ast.rs` (design 6). Verify with tests in
      `crates\syntax\tests\it\parser.rs`: `FOR i AS INTEGER = 1 TO 3` and with `STEP`, with the feature on
      and off. `FOR i% AS …`, `FOR r.m AS …` and `FOR q(1) AS …` parse, and `sema` refuses them
      (`tests\frontend\diminit_for_errors.bas`).
- [x] 3.2 Sema: the loop scopes of design 8 in `check\blocks.rs` (`for_block`, `for_header`) and
      `variable` and `declare_each` in `check\decl.rs`. Each run of `check_once` builds the program anew, so
      the counter's variable needs nothing across runs. Verify with `cargo test -p qb64rust-sema`
      and with programs in `tests\frontend\` for each error of spec `language/control-flow`, "The scope of a
      declared FOR counter", and one with the feature off.
- [x] 3.3 The editor: go-to-definition and hover on a declared counter, and on a variable declared with a
      value. Verify with `declared_counters_kept_apart` in `crates\driver\tests\it\language_features.rs`,
      which runs the server over the driver's real index (the tests of `crates\lsp` use a stand-in index);
      fix `crates\lsp` only where a test fails.
- [x] 3.4 Edit the reference: `docs\reference\entries\for.md` (the form, the loop scope and its errors, and
      that a counter read after `EXIT FOR` keeps the old form) and `docs\reference\chapters\control-flow.md`.
      Verify with `reference.py render` and `reference.py --check`.

## 4. The formatter and the recorded programs

- [x] 4.1 Layout of `DimValue` and of a `ForHeader`'s `AS` clause in `crates\format\src\walk.rs` (design 9).
      Verify with tests in `crates\format\tests\it\rules.rs`, and that `format-oracle`
      (`cargo test -p qb64rust-driver format_oracle`) is unchanged.
- [x] 4.2 Add the verification family (the next free number after `v90`): values of each kind (a number with
      a conversion, a string, a fixed-length string, a record, an enum, a list), several items, `DIM SHARED`,
      a value in a loop, a run-time error in a value with `ERL`; counters of several types, with `STEP`, two
      loops of one name, nested loops, loops at module level and in a SUB, under `OPTION _EXPLICIT`. Write each
      program's twin in plain QB64, record the twins with `qb64pe.exe`, read each `qb64rust` output against
      its twin's, and keep it in `tests\verification\diverged\`. Add the family's line to
      `tests\verification\README.md` and the programs to `pass.list`. Verify by running the family's programs
      on the host, named one by one.
- [x] 4.3 A test in `crates\driver\tests\it\editions.rs`: a program in the edition `next`, with no
      `$EXTENSIONS` line, that uses both forms and no other `DIM`. Verify with
      `cargo test -p qb64rust-driver editions`.

## 5. Records and the whole

- [x] 5.1 Add rows to `docs\todo\someday\language.md` for what the proposal leaves out: a declared counter in
      `FOR EACH`, a type taken from the value, values written as lists, and a formatter rewrite that joins a
      `DIM` and its first assignment. Add to the row "`FOR EACH` in a recursive `STATIC` SUB" that a declared
      counter has the same fault.
- [x] 5.2 Mark row 1 of `studies\63` §3 as built, and its open point as answered by design decision 4, in the
      study's text (not a note beside it). Update `STATUS.md` "Next" and its "Waiting on the user" line for
      `studies\63`.
- [x] 5.3 Run `just quick` in the background and read its log. Say what ran and what stood.

## Workflow follow-up

- `check full` in the suites VM before the merge, as for any change.
- Civil War Strategy may turn `DIMINIT` on in its own `qb64rust.toml`; that is the game's decision, in its
  repo.
- Archive the change after the user's review.

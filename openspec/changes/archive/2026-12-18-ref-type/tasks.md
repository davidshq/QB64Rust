# Tasks

Standing rules: AGENTS.md. What this change does differently:

- Group 1 is a gate. Groups 2 to 7 start only when its numbers meet design D1, or when the user says to go
  on with the numbers it found (user, 2026-12-16: "nothing is released before the collector works").
- A program with `REFTYPES` on cannot be recorded with `qb64pe.exe`. Its output is reviewed and kept in
  `tests\verification\diverged\` (design D12).

## 1. The prototype: counts and the collector

- [x] 1.1 Add the `DECISIONS.md` row: `REFTYPES` joins `next` (spec `compiler/editions`), with error 91
      for a use of `NOTHING` (design D8; the user confirmed it on 2026-12-17). The words are
      the user's row of 2026-12-17. Done when the row is written and `openspec validate ref-type` shows no
      error.
- [x] 1.2 Write `crates\codegen-cpp\src\ref_rt.h`: the record header, `qbr_rkind`, counting, freeing through
      a list, the tracked list, the collector, its trigger, `qbr_live_refs` and `qbr_collect` (design D6).
      It calls libqb's `error` only through one function, which the test replaces. Add its row to
      `docs\LAYOUT.md`.
- [x] 1.3 Write `tests\libqb\ref_rt.cpp`, built by `tools\libqb\unit_tests.py`, with records made by hand:
      a record freed when its count reaches 0; a city and an army that refer to each other, freed by a
      collection; a tree of windows through a list's items (a `qbr_kind` with `visit`); a circle through a
      map's values and through a plain record; a record held only by a temporary survives a collection
      (design D7); a chain of 1,000,000 records freed without a deep stack; the trigger keeps the live count
      bounded over 1,000,000 circles made and dropped. Add its row to `tests\libqb\README.md`. Verify with
      `check libqb-unit` on the host.
- [x] 1.4 Measure on the host, in a release build, the pause of one collection over 100,000 tracked records,
      and 10,000,000 stores of a reference into a field against the same stores of a `LONG` (design D1).
      Write the numbers, the machine's CPU model and the date into design D1. If either misses the gate,
      stop here and put the numbers to the user with the panel's view.

## 2. The feature, the syntax and the types

- [x] 2.1 Add `Feature::RefTypes` to `crates\base\src\extensions.rs` (`FEATURES`, group `QB64RUST`, adds
      words). If another feature merged since this change was written, bring the delta of
      `compiler/extensions` up to the list as it now is. Verify with unit tests there, with
      `cli::extensions_list`, and with `tests\frontend\` programs for "A variable named nothing" and "With the
      feature off" of spec `language/shared-records`. The scenarios "The group turns shared records on" and
      "The underscore spelling of REFTYPES" end in "the file compiles", so their programs come with task 2.4.
- [x] 2.2 Parser: `REF TYPE` as a `TypeBlock` with a `RefMarker`, `OR NOTHING` in an `AS` clause, `NewExpr`
      with `NamedArg`s, `NothingExpr` (design D4). Verify with tests in `crates\syntax\tests\it\parser.rs`, each
      with the feature on and off, and the off trees equal to today's.
- [x] 2.3 Sema: `RefId`, `Program::refs`, `Ty::Ref { id, nothing }` and `Ty::Nothing`, every `match` over
      `Ty`, `owns_heap`, the circle of required fields, and where a shared type may stand (design D3).
      Verify with `cargo test -p qb64rust-sema` and with `tests\frontend\` programs for every compile error
      of the requirements "The REF TYPE block", "A field that must refer to a record", "A reference that
      may be NOTHING" and "Where a shared record type may stand".
- [x] 2.4 Sema: `NEW` with named fields, `Place::Field` and dotted names through a reference, `=` and `<>`
      between references, passing (design D5; spec "Passing a shared record" with `PARAMS` on and off).
      Verify with `cargo test -p qb64rust-sema` and `tests\frontend\` programs for each compile error of
      "Making a record with NEW", "Comparing references" and "Passing a shared record", and `check-ok`
      programs for the scenarios "The group turns shared records on" and "The underscore spelling of
      REFTYPES" of spec `compiler/extensions`.
- [x] 2.5 A `REF TYPE` exported and imported by a module (design D3). Verify with a test in
      `crates\driver\tests\it\` and the scenario of spec `language/shared-records`, "Shared records with
      the feature off", for a file that uses a module's type with the feature off.

## 3. Code: records, counts and temporaries

The compiler flags a `match` over `Ty` that lacks a reference, not an `if let` or a `matches!`. So groups 3 and 5
go through each of these too: `grep -rn "collection_types!() = \|matches!(.*collection_types\|Ty::List(_) |
Ty::Map(_)" crates` (about 35 places, among them `comparable` in `collections.rs`, and `owner.rs`, `arrays.rs` and
`procs.rs` of the code generator). Until then a program that checks but uses a reference at run time meets the
internal error `refs::PENDING` of `codegen-cpp`; both it and its uses go with group 5.

- [x] 3.1 IR: the type, `NEW`, `Place::Field` with its check, and the validator's rules
      (`crates\ir\src\lower.rs`, `validate.rs`). Verify with `cargo test -p qb64rust-ir`.
- [x] 3.2 Code generator: a kind per `REF TYPE` with `visit` and `drop`; `ref_rt.h` written into a program
      only when it uses a shared type; stores that count; variables released where strings are freed;
      parameters counted for the call; temporaries released after the statement (design D6, D7). Verify
      with `cargo test -p qb64rust-codegen-cpp`, and with programs on the host, named one by one, for the
      scenarios of "Making a record with NEW", "Assignment shares the record", "Comparing references" and
      "Passing a shared record".
- [x] 3.3 Show that a program with no shared type writes the same C++ as before: build the corpus slice and
      compare its C++ with `tools\libqb\same.py` or the pass keys. Verify that the pass keys of programs
      without `REFTYPES` did not change.

## 4. NOTHING, the test and error 91

- [x] 4.1 Error 91 and its message "Object variable not set" in
      `libqb\internal\c\libqb\src\error_handle.cpp`; `qbr_ref_at` and the scratch record (design D8). Find
      the reference page that lists the error numbers and add 91 there. Verify with a program on the host for
      the scenarios of "The check at run time".
- [x] 4.2 Sema: the pass of design D9, with its errors and the message that names `_ANDALSO`. Verify with
      `cargo test -p qb64rust-sema` and `tests\frontend\` programs for every scenario of "A dot on a value
      that may be NOTHING needs a test", and for a `GOTO` into a block and a `BYREF` argument that end a
      test.
- [x] 4.3 A failed read gives the null reference, and a FUNCTION that gives no record raises 91 at the call
      (design D8). Verify with programs on the host for the scenarios of "A failed read of a reference".

## 5. Lists, maps, plain records, arrays, and the refusals

- [x] 5.1 The item kind of a reference, `visit` in `qbr_kind`, and `Find` and `Has` on a list of shared
      records (design D10). Verify with programs for the scenarios of spec `language/collections`, "Asking a
      list", and with `check libqb-unit` for `ref_rt.cpp`.
- [x] 5.2 A plain `TYPE` with a reference member as an owner type, and arrays of references (design D10).
      Verify with programs that copy such a record, `REDIM` and `ERASE` such an array, and read the live
      count after each.
- [x] 5.3 The refusals of spec "What a reference is refused for", through `owns_heap` and the messages for
      `PRINT`, `WRITE` and `INPUT`. Verify with a `tests\frontend\` program for each statement named there.

## 6. The formatter, the editor and the reference

- [x] 6.1 The formatter (design D11). Verify with tests in `crates\format\tests\it\rules.rs`, and that
      `format-oracle` (`cargo test -p qb64rust-driver format_oracle`) is unchanged.
- [x] 6.2 The editor: hover of a type and a variable, completion of fields inside `NEW` (design D11). Verify
      with tests in `crates\driver\tests\it\language_features.rs`.
- [x] 6.3 The debugger shows a reference's type and whether it is `NOTHING` (design, Non-Goals). Verify
      with a test in `crates\dap\`.
- [x] 6.4 The reference: new entries from `reference.py skeleton` for `REF TYPE`, `NEW` and `NOTHING`, the
      `REF TYPE` page holding the table of `studies\65` §3.2; the entries `type.md`, `dim.md`, `and.md`
      (that it is no test, and `_ANDALSO`) and `meta-extensions.md`; the chapters `arrays-and-types.md`,
      `collections.md`, `procedures.md`, `extensions.md` and `editions.md`. Merge nothing into the main
      specs here. Verify with `reference.py render` and `reference.py --check`.
- [x] 6.5 `CHANGELOG.md`: what `next` gained, and that it reserves `REF`, `NEW` and `NOTHING`.
- [x] 6.6 The forms of design D4 in `docs\specification\grammar.md`, and its test. That file came in commit
      `5dfcf0fc`, after this branch's base, so this is done once the work is on a branch that has it (the
      handover, rule 18).

## 7. The recorded programs and the close

- [x] 7.1 Add the verification family (the next free number), judged by `diverged\` (design D12): every
      scenario of spec `language/shared-records` that runs; circles through a field, a list, a map and a
      plain record, with the live count read after a collection; error 91 handled and not; a failed read
      under `RESUME NEXT`; a game-shaped program of sides, cities and armies as in `studies\65` §3.1, played
      for several turns and cleared. Read each output, keep it in `tests\verification\diverged\`, add the
      family's line to `tests\verification\README.md` and its programs to `pass.list`. Verify by running
      the family's programs on the host, named one by one.
- [x] 7.2 Build the family once with AddressSanitizer on the host and run it (design, Risks). Verify that
      it reports nothing.
- [x] 7.3 Build one program of the family for the wasm target and run it (design D11). It is `v98_i1_game`, a console
      program, so Node runs it on the host and no browser is needed; it is in `tests\wasm\slice.list`.
- [x] 7.4 A test in `crates\driver\tests\it\editions.rs`: a program in the edition `next`, with no
      `$EXTENSIONS` line, that declares and uses a `REF TYPE`. Verify with
      `cargo test -p qb64rust-driver editions`.
- [x] 7.5 Records: rewrite `studies\65`'s status line and §5's "Not yet worked out" to say what was built,
      and move the study to `studies\archive\` with `git mv` once nothing in it is open. Add rows to
      `docs\todo\someday\language.md` for what the proposal leaves out (methods, `OR NOTHING` for other
      types, a test that names its value, weak fields, naming the field in error 91's message). Update
      `STATUS.md` "Next" and the line of `studies\63` §6.
- [x] 7.6 Run `just quick` in the background and read its log. Say what ran and what stood. The large run
      is the next merge's `just merge`, not one of this change's own.

## Workflow follow-up

- Whether Civil War Strategy moves to `REF TYPE` is the game's decision, in its repo (`studies\65` §7).
- Archive the change after the user's review.

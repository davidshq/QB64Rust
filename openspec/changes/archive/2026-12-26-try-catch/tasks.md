# Tasks

Standing rules: AGENTS.md. What this change does differently:

- QB64pe cannot record a program with `TRYCATCH` on. Each output is reviewed and kept in `tests\verification\diverged\`.
- Group 2 can stop the change: its cost is measured before anything is built on it (design D6).

## 1. The feature

- [x] 1.1 Add a row to `docs\DECISIONS.md`: `TRYCATCH` joins `next` as a breaking setting, its two words are plain and
      reserved, and why (design D1). Add the row "The editor shows which calls can fail" to
      `docs\todo\someday\language.md`, from `studies\76` §5. Verify that `openspec validate try-catch --strict` passes.
- [x] 1.2 Add `Feature::TryCatch` to `crates\base\src\extensions.rs` (`FEATURES`, group `QB64RUST`, with the underscore
      spelling). Verify with the unit tests there, and with `cli::extensions_list`.

## 2. A failing statement stores nothing, and what it costs

- [x] 2.1 Carry "this file has `TRYCATCH` on" to `ir::Stmt`, and write the guarded store in `Op::Assign`,
      `store_result`, `store_block`, `coll_assign` and a shared record's store (design D6). Verify with
      `cargo test -p qb64rust-ir -p qb64rust-codegen-cpp`, and that the snapshots of programs without the extension are
      unchanged.
- [x] 2.2 Measure the two loops of design D6, before and after, three runs each, about a minute in all. Write the numbers
      into design D6. If either loop is more than 5% slower, stop and put the numbers to the user. Done when the numbers
      stand there.
- [x] 2.3 The several targets of one assignment (design D6). Verify with a CLI test for the scenario "Several targets".
- [x] 2.4 Add the first programs of the new verification family, `v105`: a failing store into a variable, an element, a
      field and a list item, of a number, a string, a fixed string, a record, a list and a shared record; the same
      program with the extension off. Read each output. Verify by running them on the host, named one by one.
- [x] 2.5 Edit the reference: the chapters `error-handling.md` and `editions.md`, and the entry `on-error.md`, say what a
      failed statement leaves behind. Bring rules `error.stmt.1` and `error.stmt.2` of
      `docs\specification\14-run-time-errors.md` up to date. Verify with `reference.py render` and `reference.py --check`.

## 3. The TRY block

- [x] 3.1 Parser: `TryBlock`, `TryPart` and `CatchPart` in `crates\syntax\src\kind.rs` and `parser\blocks.rs`, with both
      spellings. Verify with tests in `crates\syntax\tests\it\parser.rs`: nested blocks, one written on a single line with
      colons, empty parts, and `try = 1: catch = 2` with the extension off, where the trees equal today's.
- [x] 3.2 Sema: `StmtKind::Try` in `check\blocks.rs`, the compile errors of the spec, and the rule on jumps into a part in
      `check\flow.rs` (design D9). The error for `ON ERROR` in a module names `TRY` (`check\modules.rs`). Verify with a
      program in `tests\frontend\` for each error, and with `cargo test -p qb64rust-sema`.
- [x] 3.3 IR and code: `Stmt::catch` and its check in `validate.rs`, the lowering, `try_rt.h`, the two tests in
      `Emitter::body`, the flag `qbr_try_open`, and the start of a `CATCH` part (design D3, D4 and D5). Verify with
      snapshots, and with CLI tests for each scenario of "The TRY block", "Which part of a TRY block runs", "Which errors
      CATCH takes", "An error rises to the nearest TRY", "An error in the CATCH part" and "Leaving a TRY block".
- [x] 3.4 Block headers (design D7), and the built-in statements that act on a placeholder value: list those that do not
      look for a pending error, and give each the test in files with the extension on. Verify with CLI tests for "An error
      in a block's header", and with `v105` programs where a failing FUNCTION stands in every place an expression can.
- [x] 3.5 The SUB of a timer, key or joystick event (`crates\codegen-cpp\src\events.rs`), and statements below
      `$CHECKING:OFF`. Verify with CLI tests for those two requirements.
- [x] 3.6 Leaving a procedure in the middle: `v105` programs in which the procedure holds a string, a fixed string, an
      array of strings, a record with strings, a list, a map, a shared record and a `BYREF` argument, each left by an error
      two calls deep, in a loop. Build each with `--sanitize address` too. Verify that every output is as reviewed, that no
      report is given, and that memory does not grow over 100,000 rounds.
- [x] 3.7 The other builds: a call trace, `--coverage`, `--trace-values`, `--debug` and `--target wasm`, each with one
      program that catches an error two calls deep. Verify with tests in `crates\driver\tests\it\` beside those of each
      build, and that the call stack of a later error does not name the procedures that were left.
- [x] 3.8 A module with a `TRY` block. Verify with a test in `crates\driver\tests\it\tries.rs`.
- [x] 3.9 Edit the reference: new entries `try.md` and `catch.md` (`reference.py skeleton`), `err.md`, `on-error.md` and
      `meta-extensions.md`, and the chapters `error-handling.md`, `extensions.md`, `editions.md` and `modules.md`. `catch.md`
      lists the errors taken, says to print `_ERRORMESSAGE$`, and shows `CLOSE` after `END TRY`. Add the block and its rules
      to `docs\specification\14-run-time-errors.md` and the grammar. Verify with `reference.py render` and
      `reference.py --check`.

## 4. ERROR with a message

- [x] 4.1 The second part of `ERROR` in the parser and sema, and the text in libqb's new file
      `qb64rust-error-message.cpp`, read by `_ERRORMESSAGE$` and by `error_handle.cpp`'s report (design D8). Add checks to
      `tests\libqb\whole\error_handle.bas`: a text of 1,024 bytes, a longer one, and one cut inside a UTF-8 character.
      Verify with that test program and with CLI tests for each scenario of the three requirements the spec
      `language/error-handling` adds.
- [x] 4.2 Edit the reference: `error.md` and `_errormessage-str.md`. Verify with `reference.py render` and
      `reference.py --check`.

## 5. The tools and the guide

- [x] 5.1 The formatter (`crates\format\src\stmt\control.rs`). Verify with tests in `crates\format\tests\it\tries.rs`.
- [x] 5.2 The lints: each part as a list of its own, for `unreachable` and for names set in one part and read in the
      other. Verify with a program in `tests\frontend\`.
- [x] 5.3 The language server's hover and folding, and the keywords of the VS Code grammar. Verify with
      `crates\driver\tests\it\language_features.rs` and the extension's own tests.
- [x] 5.4 The guide: rewrite `docs\guide\cookbook\catch-a-missing-file.md` with a `TRY` block, and add the rule for
      choosing between a returned value and an error, with `ok, text = ReadAll(f$)` as its example. Verify with the
      guide's check.

## 6. The whole

- [x] 6.1 Add the family's line to `verification\README.md` and its programs to `pass.list`. Add the entry to
      `CHANGELOG.md` under what `next` gained, marked breaking, naming the two words and the store that is no longer made.
      Verify with `just check lists`.
- [x] 6.2 Build Civil War Strategy with the new compiler and run its unit tests, as it is and in a scratch copy with
      `trycatch = true`, since it is the largest program at hand. Run its played scripts on the copy too. Verify that they
      pass. Change nothing in its repo.
- [x] 6.3 Update `STATUS.md` "Next", the state of Q36 in `studies\67` §7, and `studies\76`. Remove what is built from the
      rows of `docs\todo\someday\language.md`.
- [x] 6.4 Say that `error_handle.cpp` changed, which the IDE uses, and ask whether to run `just check self-build-ide`,
      about 5 minutes in a VM. Then run `just quick` in the background and read its log. The large run is the next merge
      into `main`.

## Workflow follow-up

- Archive the change after the user's review.

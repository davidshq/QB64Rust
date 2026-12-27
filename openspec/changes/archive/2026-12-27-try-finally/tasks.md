# Tasks

Standing rules: AGENTS.md. What this change does differently:

- QB64pe cannot record a program with `TRYCATCH` on. Each output is reviewed and kept in `tests\verification\diverged\`.
- libqb changes in group 2 only, so that its objects are rebuilt once.

## 1. The word and the checks

- [x] 1.1 Add a row to `docs\DECISIONS.md` for Claude's choices beside the rulings of 2026-12-26 and 2026-12-27: `FINALLY` is a
      reserved word of `TRYCATCH`, nothing may leave the part, and an error in it takes the place of the one that waits (design
      D1, D4 and D6). Verify that `openspec validate try-finally --strict` passes.
- [x] 1.2 Parser: `FinallyPart` in `crates\syntax\src\kind.rs` and `parser\blocks.rs`, with both spellings, the compile
      errors of the spec, and the old error on `FINALLY` removed. Bring the feature's text in
      `crates\base\src\extensions.rs` up to date. Verify with tests in `crates\syntax\tests\it\parser.rs`: a block with each
      set of parts, one on a single line, empty parts, each error, and `finally = 4` with the extension off and with
      `_TRYCATCH`.
- [x] 1.3 Sema: the part in `StmtKind::Try`, `check\blocks.rs`, `check\tested.rs`, `lints.rs`, `target.rs` and `dump.rs`, and
      the errors on leaving the part, on jumps into it and on `RESUME` in `check\flow.rs` (design D6 and D8). Verify with
      programs in `tests\frontend\` for each error, one for a `REF TYPE` variable tested before the block and used in the
      part, one for the lints, and `cargo test -p qb64rust-sema`.

## 2. libqb and `next`: no question, and the message that waits

- [x] 2.1 `qb64rust-error-message.cpp`: keep a message and put it back, and the variable `qb64rust_errors_end`.
      `error_handle.cpp`: the report where it is set (design D7). Verify with checks added to
      `tests\libqb\whole\error_handle`, and that every existing check there still passes.
- [x] 2.2 The flag on `ir::Program` and the line that sets the variable. Verify with CLI tests for each scenario of "An error
      that nothing takes in the next edition" and "The number in the next edition's report", and that the C++ of a program of
      the edition `qb64pe` does not change.
- [x] 2.3 Find the recorded outputs of `next` programs that hold the report of an error (the guide's topics and recipes, and
      the CLI tests). Verify by running those programs, named one by one, and reviewing each changed line.
- [x] 2.4 The dialog itself: start one `next` program and one `qb64pe` program that fail, without `QB64PE_NOPROMPT`, on the
      hidden desktop of the tests or in the VM. Done when a screenshot of each shows "OK" and "Yes / No", and the exit code
      of the first is 1.
- [x] 2.5 Documents: rule `error.trap.5` of the specification, the chapters `error-handling.md`, `editions.md` and
      `wasm-target.md`, and in `docs\MANUAL.md` the call stack's example and the paragraph on the exit code. Verify with
      `reference.py --check`.

## 3. The part runs

- [x] 3.1 IR: the target of an error as an enum on `ir::Stmt`, the three values in `Op::TryState`, `Op::Leave` and
      `Op::FinallyEnd`, the lowering in `try_block` and `jump_out`, and the checks in `validate.rs` (design D2, D3 and D5).
      Verify with IR snapshots of a block with each way out and of two nested blocks, in both editions, and with
      `cargo test -p qb64rust-ir`. The snapshots of `try_catch_ir.bas` change only in how `TryState` is written.
- [x] 3.2 Code: the way out, the error that waits and its message in `try_rt.h` and `tries.rs` (design D2 and D4). Verify with
      C++ snapshots, that `try_catch_cpp` does not change, and with CLI tests in `crates\driver\tests\it\tries.rs` for each
      scenario of "When the FINALLY part runs", "Where the program goes after the FINALLY part", "When the FINALLY part does
      not run", "The error that waits" and "Leaving a TRY block".
- [x] 3.3 An error that nothing takes: the report at the end of the last part, and in a call-trace build the kept call stack
      (design D3 and D4). Verify with CLI tests for each scenario of "FINALLY and an error that nothing takes", in both
      editions, and in `crates\driver\tests\it\call_trace.rs` for "After a FINALLY part".
- [x] 3.4 A new verification family, `v107`: the table of design D9, every way out by every place, with one line printed at
      each step. Read the output line by line. Add the family's line to `verification\README.md`. Verify by running it on
      the host, named alone.
- [x] 3.5 Leaving procedures in the middle: a `v107` program in which procedures that hold a string, a list and a shared
      record are left through `FINALLY` parts, three calls deep and in a recursive SUB. Build it with `--sanitize address`
      too. Verify that the output is as reviewed and that no report is given.
- [x] 3.6 Parts below `$CHECKING:OFF`. Verify with CLI tests for the scenario "An unchecked part before FINALLY", and for the
      same part in `next` with no `CATCH` anywhere.
- [x] 3.7 The other builds: `--coverage`, `--trace-values`, `--debug` and `--target wasm`, each with one program whose error
      goes through a `FINALLY` part. Verify with tests beside those that `try-catch` added for each build, and that the
      coverage counts each line of the part once per run.
- [x] 3.8 Reference and specification for the block: the new page `finally.md` (`reference.py skeleton FINALLY`), which says
      near its top that `END` skips the part, and what the edition `qb64pe` does; `try.md` and `catch.md`; the chapters
      `error-handling.md`, `extensions.md` and `editions.md`; `meta-extensions.md`; and rules `error.try.*` with the grammar
      in `docs\specification\14-run-time-errors.md`. Verify with `reference.py render` and `reference.py --check`.

## 4. The tools

- [x] 4.1 Formatter and language server: layout, folding, hover and completion (`crates\format\src\walk.rs`,
      `crates\lsp\src\folding.rs`). Verify with tests for the scenarios of specs `compiler/format` and
      `editor/language-server`.
- [x] 4.2 The grammar in `vscode\syntaxes\qb64rust.tmLanguage.json`. Verify with the extension's grammar tests, for the
      scenarios "A TRY block" and "A variable named finally".

## 5. Closing

- [x] 5.1 `CHANGELOG.md` and `vscode\CHANGELOG.md`: a section for the next version with both breaking changes. Remove the
      `FINALLY` line from "Next" in `docs\todo\STATUS.md`. Verify with `check repo-check`.
- [x] 5.2 `just quick`. Done when it passes. The large run is the one of the next merge into `main`.

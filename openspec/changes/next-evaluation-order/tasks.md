# Tasks

Standing rules: AGENTS.md. What this change does differently:

- The order belongs to the edition, so its programs are CLI tests built in `next`, not verification programs (design D7).
- libqb does not change.

## 1. The setting, and strings

- [x] 1.1 Add a row to `docs\DECISIONS.md` for Claude's choices beside the rulings: `SWAP`, `FIELD` and several targets
      follow the rule (design D5), and `SELECT EVERYCASE` and each recursive call read the selector once (D6). Verify that
      `openspec validate next-evaluation-order --strict` gives no error that the main specs do not give already.
- [x] 1.2 The setting `source_order` in `sema`, `ir`, its dump and the emitter (design D1). Read each arm of `expr_parts`,
      `call_parts`, `op_parts` and `builtin_stmt_parts` in `order.rs` against the rule, and add any form that breaks it to
      design D5. Verify with `cargo test -p qb64rust-ir -p qb64rust-codegen-cpp`, with every existing C++ snapshot unchanged.
- [x] 1.3 Strings held as copies (design D2). Verify with CLI tests in the new `crates\driver\tests\it\source_order.rs` for
      each scenario of "A variable is read where it stands", and a C++ snapshot (`cpp-next`) in which `t + INKEY$` makes no
      copy.

## 2. Arguments and stores

- [x] 2.1 The early copy of a string, a list, a map and a record argument (design D3). Verify with CLI tests for the two new
      scenarios of "The copy is made at every call", and one with a parameter of a file that has `PARAMS` off.
- [x] 2.2 The early copy of an array argument: `array_copy_rt.h`, for numbers, strings, records and a member array. Verify with
      the same scenario for each, and that a program without such a call does not get the header.
- [x] 2.3 Stores through a member, of a FUNCTION's record and into a plain element (design D4), and `copy_whole`. Verify with
      CLI tests for each scenario of "The store comes last", with a dynamic member array and a `_BIT` among the targets, and
      for "Indexes evaluated once in next".
- [x] 2.4 `SWAP`, `FIELD`, a list's operation and the targets of a call with several results (design D5). Verify with CLI
      tests for each scenario of "The order in the edition next" and the two new ones of "Taking several results".
- [x] 2.5 The table of design D7. Read its output line by line. Run it with `--sanitize address`, with an error raised in a
      later argument too, and on Linux in WSL. Verify that all three outputs are equal and that no report is given.
- [x] 2.6 Reference: the chapters `evaluation-order.md`, `procedures.md` and `editions.md`, and the pages `swap.md` and
      `field.md`. Specification: rules `expr.order.3`, `assign.order.1`, `assign.order.2` (retired), `assign.many.2`,
      `proc.call.5` and `array.whole.5`, their open marks removed, and rows in `appendix-qb64pe.md`. Verify with
      `reference.py render`, `reference.py --check` and `check specification`.

## 3. SELECT CASE

- [x] 3.1 The selector copied, one per call (design D6). Verify with CLI tests for each scenario of "The selector of SELECT
      CASE in the edition next", with a string selector and an enum too, and that `select_ir` and `select_typed` do not
      change.
- [x] 3.2 The comparisons (design D6). Verify with CLI tests for each scenario of "The comparisons of a CASE in the edition
      next", and with the program that compares `CASE` with `IF` for each pair of numeric types.
- [x] 3.3 Reference: `select-case.md` and the chapter `editions.md`. Specification: rules `flow.select.3` and
      `flow.select.4`, and `appendix-qb64pe.md`. Verify as in 2.6.
- [x] 3.4 Measure a loop of `SELECT CASE` on an `INTEGER`, on a string of 10 characters and on one of 10,000, before and after.
      Write the numbers into design D6. If the limit under "Risks" is passed, build what it says.

## 4. Closing

- [x] 4.1 `CHANGELOG.md`: the new order, and its three breaking points, `SELECT EVERYCASE` among them. `studies\67` §7: Q6,
      Q21, Q23, Q24 and Q34 as built. `docs\todo\STATUS.md`: "Next" names the 19 rulings left. Verify with
      `check repo-check`.
- [x] 4.2 The guide's programs: compare the C++ of each program built in `next` before and after, and read each
      statement that changed other than a `SELECT CASE`. Done when each is shown to give the same result, or is listed.
- [ ] 4.3 `just quick`. Done when it passes. The large run is the one of the next merge into `main`.

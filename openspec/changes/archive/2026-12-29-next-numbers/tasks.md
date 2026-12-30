# Tasks

Standing rules: AGENTS.md. What this change does differently:

- Group 1 may end the work: above a limit of design D1, stop and ask the user.
- The rules belong to the edition, so their programs are CLI tests built in `next`, not verification programs (design D9).
- libqb does not change.
- Groups 2 to 5 each leave a working compiler. A guide program that a group's rules break is
  corrected in that group, and the edit goes on the list of task 3.5.

## 1. The cost

- [x] 1.1 The prototype of design D1 in a scratch worktree, never handed over. Verify with a program whose checks fail a known
      number of times, and that this checkout is unchanged.
- [x] 1.2 Measure the four loops and the game, native and on wasm, against the unchanged compiler, in the sizes of design D1.
      Verify that both compilers end each game in the same way, and give each median with its spread.
- [x] 1.3 Count with the prototype the lines that the rules refuse in the guide's programs and in the game: fractions, written
      numbers and colors, each on its own (design D1). Verify by hand ten of the lines, or all when there are fewer.
- [x] 1.4 Write the numbers into the design's Context and `studies\69` §5, with how often the game relied on wrapping. Remove the worktree.
      Verify each number against the limits: above one, stop and put it to the user with the panel's view. Show the user
      the counts of 1.3 in either case, before group 2 starts.

## 2. Whole numbers

- [x] 2.1 Add a row to `docs\DECISIONS.md` for Claude's choices beside the rulings (design D10). Verify with `check repo-check`.
- [x] 2.2 `numbers.rs` with `next_typing`, `Checker::next_numbers`, and one type for each value (design D2). Verify with unit
      tests of the table for every pair of types, and with every existing snapshot of the edition `qb64pe` unchanged.
- [x] 2.3 `num_rt.h`, the IR's checked operators and `Fit`, and where a check is left out (design D4). Verify with CLI tests
      in the new `crates\driver\tests\it\numbers.rs` for the scenarios of "Whole numbers compute in 64 bits", "Storing a whole
      number" and "Whole numbers compare by value", and with a C++ snapshot in which `a(i + 1)` has no check.
      The line of `Bytes$` in `crates\builtins\src\text.bas` gets its `_CAST` (design D2). Verify with a CLI test of the
      scenario "A standard module" in `next`, with characters of one to four bytes, and that the tests of `Text` in the
      edition `qb64pe` print what they did.
- [x] 2.4 Written numbers (design D3) and the error for a color in a `LONG`. Verify with a frontend snapshot or a CLI test
      for each scenario of the four requirements on written numbers and colors, and the `CASE` of a `SINGLE` against 2.1.
- [x] 2.5 The generator of design D9 and its three programs. Verify with its unit tests, that a second run writes the same
      files, and that the three programs pass with constant folding and without it.
- [x] 2.6 Reference: the chapters `numeric-semantics.md` and `editions.md`, and the pages of the number types: `integer.md`, `long.md`,
      `_integer64.md`, `_byte.md`, `_bit.md`, `_offset.md`, `_unsigned.md`, `single.md`, `double.md`, `_float.md`, `mod.md`, `let.md` and
      `_cast.md`. Specification: rules `type.lit.1` to `.3`, `conv.num.3`, `expr.type.2` to `.11`, `expr.val.1` and `.9`, their open marks
      removed, and `appendix-qb64pe.md`. Verify with `reference.py render`, `reference.py --check` and `check specification`.

## 3. Fractions

- [x] 3.1 The compile error of design D5 in stores, arguments, results, indexes, bounds, `\`, `MOD` and `ON … GOTO`. Verify
      with a frontend snapshot for each of these places and each row of D5's table.
- [x] 3.2 The built-in functions and statements (design D6). Verify with CLI tests for each scenario of the delta
      `language/builtin-functions`, and a unit test that lists the type every supported function gives in `next`. A second
      unit test lists every slot of 32 bits with whether it takes a color; compare it with the syntax lines of
      `tools\builtins\builtins.json`.
      Two stores that group 2 left: `ASC(s, 1) = 70000` keeps the low byte, and a `READ` that raises error 6 sets its
      variable to 0. Both raise error 6 and store nothing. Verify with a CLI test, and that the edition `qb64pe` keeps both.
- [x] 3.3 `FOR` (design D7). Verify with CLI tests for each scenario of the delta `language/control-flow`, with a counter of
      each integer type at both ends of its range, `_UNSIGNED _INTEGER64` among them, and with a limit beyond each end.
- [x] 3.4 `/` by 0 and results that are not finite. Verify with CLI tests for the scenarios of both requirements, for
      `SINGLE`, `DOUBLE` and `_FLOAT`, in a store, a `PRINT`, an `IF`, an argument and an interpolated string.
- [x] 3.5 Correct the guide's programs of `next` and their pages, and list each edit, those of the other groups too: the file,
      the line and the rule that asked for it. Verify that `guide_transcripts` and the programs of
      `tests\guide\topics\pass.list` pass. Show the user the count beside that of 1.3.
- [x] 3.6 Reference: `cint.md`, `clng.md`, `csng.md`, `cdbl.md`, `int.md`, `fix.md`, `_ceil.md`, `_round.md`, `abs.md`, `val.md`, `timer.md`, `rnd.md`,
      `sqr.md`, `exp.md`, `log.md`, `sin.md`, `point.md`, `_mousex.md`, `erl.md`, `_iif.md`, `_min.md`, `_clamp.md`, `hex-str.md`, `oct-str.md`, `_bin-str.md`, `locate.md`,
      `_shl.md`, `_shr.md` and `for.md`, and the chapters `builtin-functions.md` and `control-flow.md`. Specification: rules `conv.where.2` and `.3`, `conv.num.1`, `.2`, `.4` and
      `.5`, `expr.val.3` and `.11`, `flow.for.3` and `.5` to `.7`, and `appendix-qb64pe.md`. Verify as in 2.6.

## 4. Bits and signs

- [x] 4.1 The six bit operators, `_ANDALSO`, `_ORELSE` and `_NEGATE`. Verify with CLI tests and snapshots for each scenario of the
      three requirements on them, and `NOT`, `EQV` and `IMP` for each unsigned type.
- [x] 4.2 The prefix `+`, and signs before a string: `crates\syntax\src\parser\expr.rs`, the checker and the formatter. Verify with a parser
      test, a format test, the scenarios of "Signs before a value", and that the edition `qb64pe` keeps its errors.
- [x] 4.3 `_SETBIT`, `_RESETBIT` and `_TOGGLEBIT` give an `_INTEGER64` for a value of a signed type, as `_SHL` does (design D6;
      user, 2026-12-28). Verify with CLI tests for the scenarios of "Setting a bit in the edition next", the snapshot of the type
      of every function, and that the edition `qb64pe` keeps its results. Reference: `_setbit.md`.
- [x] 4.4 The exit code of `SYSTEM` and `END` is stored in a `LONG`, so 4294967299 raises error 6 and does not end the program with 3
      (user, 2026-12-28). Verify with a CLI test for the scenario "An exit code that is out of range", and that the edition
      `qb64pe` keeps its exit code. Reference: `system.md` and `end.md`.
- [x] 4.5 Reference: `and.md`, `or.md`, `xor.md`, `not.md`, `eqv.md`, `imp.md`, `_andalso.md`, `_orelse.md` and `_negate.md`. Specification: rules
      `expr.form.1` and `.2`, `conv.cond.1`, `expr.order.4`, `expr.val.5` and `.6`, the grammar of an operand, and `appendix-qb64pe.md`. Verify as in 2.6.

## 5. Constants and lints

- [x] 5.1 Constants (design D8), with `STATIC` values and typed constants. Verify with tests for each scenario of the delta
      `language/constants`, and the comparison with a statement of D8.
- [x] 5.2 The lints `power-chain` and `computed-equality` in `crates\sema\src\lints.rs`. Verify with a test for each scenario of the
      delta `compiler/lints`, and that the guide's programs get neither.
- [x] 5.3 Reference: `const.md`, `static.md` and the chapters `constants.md` and `lints.md`. Specification: rules `const.form.3` and `.5`, `const.val.1`
      to `.4`, `const.type.1` and `.2`, `expr.prec.2`, and `appendix-qb64pe.md`. Verify as in 2.6, and that no rule is marked open.

## 6. Closing

- [x] 6.1 `CHANGELOG.md`, `docs\LAYOUT.md` for the new files, and the 14 questions as built in `studies\67` §7 and `studies\69`.
      `docs\todo\STATUS.md`: "Next" no longer names rulings to build. Verify with `check repo-check`.
- [x] 6.2 Run the programs of `numbers\` on Linux in WSL, and the generator's three on wasm under node, where the generator's `_OFFSET`
      is an `_INTEGER64`, since an `_OFFSET` has 4 bytes there. Verify that the outputs are equal.
- [x] 6.3 `just quick`. Done when it passes. The large run is the one of the next merge into `main`.

# Tasks

Standing rules: AGENTS.md. What this change does differently:

- The rules belong to the edition, so their programs are CLI tests built in `next`, not verification programs (design D9).
- libqb does not change.
- Groups 1 to 3 each leave a working compiler, and each can be a commit of its own.

## 1. Blocks

- [x] 1.1 Add a row to `docs\DECISIONS.md` for Claude's choices beside the rulings (design D8). Correct the Purpose of
      `openspec\specs\language\evaluation-order\spec.md`, which says that the Windows build's order holds everywhere: it
      holds in the edition `qb64pe`. Verify with `check repo-check`.
- [x] 1.2 Scopes for blocks in the checker (design D1), and the errors for `DIM SHARED` and `COMMON` in a block. Verify with
      frontend snapshots for each scenario of "A variable belongs to its block in the edition next" and "What a block is
      for a declaration", one block of each kind among them, and with every existing snapshot unchanged.
- [x] 1.3 `FOR EACH name AS type IN source`: parser, checker and formatter, and the value after a loop over an enum (design
      D3). Verify with a parser test, a format test, and CLI tests in the new
      `crates\driver\tests\it\declarations.rs` for each scenario of "A FOR EACH line that declares its variable", and for
      the new one of "How a FOR EACH loop is closed and left".
- [x] 1.4 Completion (design D7). Verify with `cargo test -p qb64rust-lsp` and a test for each scenario of "A block's
      variables in completion", and that rename, definition and references keep two variables of one name apart.
- [x] 1.5 Reference: the pages `dim.md`, `static.md` and `for.md`, and the chapter `editions.md`.
      Specification: rules `decl.scope.1` and `flow.each.4`, their open marks removed, the grammar of `FOR EACH`, and
      `appendix-qb64pe.md`. Verify with `reference.py render`, `reference.py --check` and `check specification`.

## 2. A DIM that runs again

- [x] 2.1 `StmtKind::Reset`, its IR and its C++, and where a `DIM` gets it (design D2). Verify with CLI tests for the
      scenarios of "A DIM that runs again in the edition next" that hold no resizable array, with a record, a map, an enum,
      a `REF TYPE` and a `STRING * 5` too, and a C++ snapshot in which a `DIM` that runs once adds nothing.
- [x] 2.2 Arrays: `Clear` and `Allocate` in place of error 10. Verify with the scenario "Arrays in a loop", in the main
      module and in a SUB, with arrays of strings and of records that hold strings.
- [x] 2.3 Reference: `dim.md` and `editions.md`. Specification: rule `decl.var.7` and `appendix-qb64pe.md`. Verify as in 1.5.
- [x] 2.4 Measure a loop with `DIM a(1000) AS LONG`, and one with a `LONG` and a `STRING`, before and after. Write the
      numbers into the design's "Risks".

## 3. Fixed and resizable arrays

- [x] 3.1 `Var::sizing`, `DIM name()`, `REDIM` and the forms left out (design D4). Verify with frontend snapshots for each
      compile error, and CLI tests for the other scenarios of "Fixed and resizable arrays in the edition next" and "REDIM
      in the edition next", with a resizable array in a recursive FUNCTION, in a `STATIC`, in a block, exported by a module,
      and with `_PRESERVE` and `_RETAIN`.
- [x] 3.2 `ERASE` and `ToArray` (design D4). Verify with CLI tests for each scenario of "ERASE in the edition next" and the
      new one of "A list and an array".
- [x] 3.3 `BYREF REDIM` in a header, and the element type of an array argument (design D5): parser, checker, formatter and
      signature help. Verify with a test for each scenario of the two new requirements of `language/procedures`, and with
      `$COLOR:32` in a program of `next`, whose file is QB64pe's.
- [x] 3.4 A resize while an element is lent: `lent_rt.h` (design D6). Verify with CLI tests for each scenario of "Resizing an
      array whose element is passed BYREF" and each way out of the call named under "Risks", and that a program without
      such a call does not get the header.
- [x] 3.5 Run the programs of `declarations\` with `--sanitize address`, and on Linux in WSL. Verify that the outputs are equal
      and that no report is given.
- [x] 3.6 Reference: the pages `redim.md`, `erase.md`, `common.md`, `byref.md`, `list.md`, `meta-dynamic.md` and
      `meta-static.md`, and the chapters `arrays-and-types.md`, `procedures.md` and `editions.md`. Specification: rules
      `array.make.1`, `.2`, `.6`, `.8` and `.9` and `proc.copy.5`, the metacommands of chapter 3, the grammar of a
      parameter, and `appendix-qb64pe.md`. Verify as in 1.5.

## 4. Closing

- [x] 4.1 `CHANGELOG.md`, `docs\LAYOUT.md` for the new files, and `studies\67` §7: Q13, Q15, Q26, Q32 and Q35 as built.
      `docs\todo\STATUS.md`: "Next" names the 14 rulings on numbers left. Verify with `check repo-check`.
- [x] 4.2 Build the guide's programs in `next` before and after, and compare the C++. Done when each statement that changed is
      shown to give the same result, or is listed.
- [x] 4.3 `just quick`. Done when it passes. The large run is the one of the next merge into `main`.

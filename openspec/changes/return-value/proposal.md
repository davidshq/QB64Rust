# Proposal: return-value

## Why

A FUNCTION gives its result by assigning to its own name, and leaves early with a separate `EXIT FUNCTION`.
In Civil War Strategy there are 293 such assignments in 173 FUNCTIONs, and 27 are followed at once by
`EXIT FUNCTION` (`studies\63` §3 row 3, measured on 2026-12-12).

A procedure with more than one result has no way to return them. It gives them through parameters: 80 of
the game's SUBs do, 30 of them two or more, and `battle_fight` gives `winner`, `loser` and `rounds`
(`studies\63` §3 row 4). The call does not show which arguments are results.

The user decided the design for the edition `next` (`DECISIONS.md`, 2026-12-13 and 2026-12-14): a FUNCTION
returns one or more values with `RETURN`, a SUB returns none and a bare `RETURN` leaves it, `EXIT SUB` and
`EXIT FUNCTION` stay, and `GOSUB` is off. What other languages do is in `studies\64`.

## What Changes

- A new language extension, `RETURNVALUE`. Where it is on:
  - **`RETURN value` in a FUNCTION** gives the value as the result and leaves the FUNCTION.
  - **A FUNCTION may have several results.** Its header names them after the word `RETURNS`, and `RETURN`
    gives them in that order:
    ```basic
    FUNCTION DivMod (a AS LONG, b AS LONG) RETURNS (quotient AS LONG, remainder AS LONG)
        RETURN a \ b, a MOD b
    END FUNCTION

    q, r = DivMod(17, 5)
    ```
    One result is written `RETURNS type`. Each result's name is a variable of the FUNCTION, so the body may
    also assign to `quotient` and `remainder`.
  - **A call takes several results into a list of targets**: `q, r = DivMod(17, 5)`.
  - **A bare `RETURN` leaves a SUB.**
  - **`GOSUB` is off**, so `RETURN` has one meaning. `GOSUB`, `ON n GOSUB`, `RETURN` in the main module, and
    the `GOSUB label` form of `ON TIMER`, `ON KEY` and `ON STRIG` are compile errors. The three event
    statements take a SUB's name.
- `EXIT SUB`, `EXIT FUNCTION` and the assignment to a FUNCTION's name work as before.
- Compile errors for the new forms used wrongly: `RETURN` with a value in a SUB; a bare `RETURN` in a
  FUNCTION; a count of values in `RETURN`, or of targets at the call, that differs from the header's; a
  FUNCTION with several results used inside an expression.
- **`RETURNS type` takes the place of `AS type` after a FUNCTION's parameter list**, the form `COLLECTIONS`
  added. Where `COLLECTIONS` or `RETURNVALUE` is on, `FUNCTION Twice (n AS LONG) AS LONG` is a compile error
  that says to write `RETURNS LONG`.
- **BREAKING** for a file that turns `RETURNVALUE` on: `GOSUB` no longer compiles there. **BREAKING** for a
  file with `COLLECTIONS` on: the header's `AS type` no longer compiles. `CHANGELOG.md` says so.
- `RETURNVALUE` joins the group `QB64RUST`, so the edition `next` turns it on. A program with no
  `$EXTENSIONS` line and no `edition` key compiles as before, to the same C++.
- The formatter lays out the new forms, and the editor shows a FUNCTION's results in its signature.

Not in this change:

- `GOTO`: it stays in `next`. The lint for it that a project may turn on is a row of
  `docs\todo\someday\tools.md`.
- Declaring the targets in the same line, and leaving a result out.
- A group of values as a value of its own, to store or pass on.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/procedures`: where `RETURNVALUE` is on, `RETURN` in a FUNCTION and in a SUB, several results and
  the statement that takes them, and `GOSUB` refused.
- `language/events` and `language/control-flow`: each points to the `GOSUB` forms that `language/procedures`
  refuses where `RETURNVALUE` is on.
- `language/collections`: a FUNCTION's result is written with `RETURNS`, and the header's `AS type` is
  refused.
- `compiler/extensions`: the feature `RETURNVALUE`, in the group `QB64RUST`, with no underscore spelling.

## Impact

- `crates\base\src\extensions.rs` (the feature); `crates\syntax\src\parser\flow.rs` (`jump_stmt`),
  `parser\proc.rs` (the header's results), `parser\assign.rs` and the statement dispatch in `parser\mod.rs`
  (a list of targets), with new node kinds; `crates\syntax\src\ast.rs` (accessors);
  `crates\sema\src\check\flow.rs`, `check\proc.rs`, `check\mod.rs` and `check\modules.rs`, and the check of
  the event statements; `crates\format\`; `crates\lsp\`.
- No new IR statement is planned: `RETURN value` is the store into the result and the exit that
  `EXIT FUNCTION` gives today, and further results are hidden places the caller passes (design 7).
- `tests\verification\`: a new family, judged by reviewed outputs in `diverged\`. `tests\frontend\`: a
  program for each error.
- The reference: the entries `function.md`, `sub.md`, `gosub.md`, `on.md`, `timer.md`, `key.md`,
  `strig.md`, `let.md` and `meta-extensions.md`, and the chapters `procedures.md`,
  `control-flow.md`, `extensions.md` and `editions.md`.
- The programs of the documentation and of `tests\` that are written for `next` and use `GOSUB` change.
- `CHANGELOG.md` names what `next` gained, and that it is breaking, as spec `compiler/editions` asks.

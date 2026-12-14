# Proposal: parameter-passing

## Why

Today a call may change the caller's variables, and nothing at the call says so. A plain variable of exactly
the parameter's type is shared with the procedure; a variable of another type, a variable in parentheses or
an expression is copied, and a result given through it is lost without a message (spec `language/procedures`,
"Argument passing"). Arrays, records, lists and maps are always shared.

The game Civil War Strategy records the cost: a reader "must consult the procedure to learn which arguments
change" (`docs\qb64-friction.md`, section 5, in the game's repo).

The user decided the design for the edition `next` on 2026-12-13 (`DECISIONS.md`): an argument is a copy, a
call says `BYREF` where a procedure changes the caller's variable, and there is no `BYVAL`. What other
languages do is in `studies\64`.

## What Changes

- A new language extension, `PARAMS`. Where it is on:
  - **Every argument is a copy.** A SUB or FUNCTION may assign to its parameter, and the caller's variable
    keeps its value. This holds for every type: a number, a string, an array, a record, a list and a map.
  - **`BYREF` lets a procedure change the caller's variable.** It is written before the parameter in the
    header and before the argument at the call: `SUB Fill (BYREF cities() AS LONG)` and
    `Fill BYREF cities()`. A SUB and a FUNCTION may both have such parameters.
  - A `BYREF` argument is a variable, an array element, a record's member or a whole array, of the
    parameter's type. `BYREF` in only one of the two places is a compile error.
- **Files with `PARAMS` on and off may call each other.** The file that defines a procedure decides how it
  takes its arguments. A file with `PARAMS` off calls a `BYREF` parameter with a plain variable.
- **BREAKING** for a file that turns `PARAMS` on: a procedure there that changed its caller's variable
  through an unmarked parameter no longer does. `CHANGELOG.md` says so.
- `PARAMS` joins the group `QB64RUST`, so the edition `next` turns it on. A program with no `$EXTENSIONS`
  line and no `edition` key compiles as before, to the same C++.
- The formatter lays out the marker, and the editor shows it in a procedure's signature.

Not in this change:

- `BYVAL` for a BASIC procedure. With copies as the rule it has no use. `BYVAL` in `DECLARE LIBRARY` keeps
  its meaning.
- Default values of parameters, and arguments given by name.
- A warning for a SUB that changes a parameter and forgets `BYREF`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/procedures`: where `PARAMS` is on, arguments are copies, and `BYREF` in the header and at the
  call shares a variable.
- `compiler/extensions`: the feature `PARAMS`, in the group `QB64RUST`, with no underscore spelling.

## Impact

- `crates\base\src\extensions.rs` (the feature); `crates\syntax\src\parser\proc.rs` (`param`),
  `parser\expr.rs` and `parser\call.rs` (the marker before an argument); `crates\syntax\src\ast.rs`
  (accessors); `crates\sema\src\lib.rs` (a parameter's marker), `crates\sema\src\check\proc.rs` (the header,
  `args`, `one_arg`) and `check\modules.rs` (an exported procedure's parameters); `crates\format\`;
  `crates\lsp\` (hover and signature help).
- `tests\verification\`: a new family, judged by reviewed outputs in `diverged\`. `tests\frontend\`: a
  program for each refusal.
- The reference: a new entry `byref.md`, the entries `sub.md`, `function.md`, `call.md` and
  `meta-extensions.md`, and the chapters `procedures.md`, `collections.md`, `arrays-and-types.md`,
  `extensions.md` and `editions.md`.
- `CHANGELOG.md` names what `next` gained, and that it is breaking, as spec `compiler/editions` asks.

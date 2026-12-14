# Design

## Context

The user decided the shape on 2026-12-13 (`DECISIONS.md`): every argument is a copy, `BYREF` in the header
and at the call shares a variable, there is no `BYVAL`, and SUB and FUNCTION have the same rules. The
research behind it is in `studies\64`. This document says only how it is built.

What the code does today, read on 2026-12-13:

- `crates\syntax\src\parser\proc.rs`, `param(p, byval)`, reads `[BYVAL] name[suffix][()] [AS type]`. `BYVAL`
  is read only in a `DECLARE LIBRARY` block and on a `DECLARE` line.
- `crates\sema\src\check\proc.rs`: `args` checks the count of a call's arguments, and `one_arg` passes each.
  A plain variable of exactly the parameter's type is passed by reference (`Arg::Ref`), and anything else as
  a converted temporary copy.
- An array parameter, a parameter of a user type, and a list or a map are always shared (specs
  `language/procedures` and `language/collections`).
- An assignment already copies each of these: a list or a map item by item, a record whole (`Op::CopyWhole`
  in `crates\ir\src\lib.rs`), and an array with `target() = source()`.
- `crates\sema\src\check\modules.rs` carries an exported procedure to the files that import it.

## Goals / Non-Goals

**Goals:**

- One rule for a procedure defined where `PARAMS` is on: a call cannot change your variables unless the
  call says `BYREF`. The same for every type, and for SUB and FUNCTION.
- A file with the extension off is read and compiled exactly as before.
- No new IR statement.

**Non-Goals:**

- `BYVAL`, default values and arguments by name.
- Easing the move of a program written for shared parameters (`AGENTS.md` working rule 20).

## Decisions

### 1. Every argument is a copy (user, 2026-12-13)

For a number, a string, an array, a record, a list and a map. The procedure may assign to its parameter. A
call then does what `=` already does for each of these types.

The copy is made at every call, also where the procedure only reads the parameter (user, 2026-12-14: "keep
it simple for now and just copy everything"). Sharing with a procedure that only reads is left for later
(`studies\64` §6).

### 2. BYREF in the header and at the call (user, 2026-12-13)

`SUB Fill (BYREF cities() AS LONG)` and `Fill BYREF cities()`, in a SUB or a FUNCTION.

Two details follow from sharing a variable, and are not choices:

- The argument must be something that can be changed: a variable, an element, a member or a whole array.
- It must have the parameter's type, since one place in memory cannot be a `LONG` and an `INTEGER`.

### 3. The feature

`Feature::Params` in `FEATURES` of `crates\base\src\extensions.rs`, with `adds_words` false, in the group
`QB64RUST`. `BYREF` is read by its place and not reserved, so the feature has no underscore spelling and
`byref` stays free as a name. Joining `next` needs a `CHANGELOG.md` entry that calls it breaking (spec
`compiler/editions`, "What may join the next edition").

### 4. The syntax tree

- In `param` (`crates\syntax\src\parser\proc.rs`), for the header of a SUB or FUNCTION where the feature is
  on: `BYREF` followed by a name is the marker. `Param::byref()` in `crates\syntax\src\ast.rs` gives its
  token.
- In an argument list, with or without parentheses (`crates\syntax\src\parser\call.rs` and `arg_list` in
  `parser\expr.rs`), where the feature is on: `BYREF` followed by a name starts a new node kind `ByRefArg`
  (`crates\syntax\src\kind.rs`) that holds the word and the argument's expression. Two names side by side
  are no expression, so `BYREF n` was never one.

With the feature off nothing new is read, so the old errors come out unchanged.

### 5. Checking: sema

- A procedure's parameter record in `crates\sema\src\lib.rs` gains whether it is `BYREF`, and the procedure
  whether its file has `PARAMS` on.
- `one_arg` (`crates\sema\src\check\proc.rs`), for a procedure of a file with `PARAMS` on:
  - a parameter without `BYREF`, a number or a string: the converted temporary copy that an expression gets
    today;
  - a parameter without `BYREF`, an array, a record, a list or a map: the caller's value is passed as it is
    today, and the procedure copies it on entry (below);
  - a `BYREF` parameter: the argument is checked to be a place of the parameter's type and passed as
    `Arg::Ref`. The errors of the spec come from here.
- **The copy on entry.** A new function `copied_params` in `check\proc.rs`: for each parameter without
  `BYREF` that is an array, a record, a list or a map, the procedure begins with a hidden local of the
  parameter's type and a copy into it, by the copies the IR has for assignment. The body's uses of the
  parameter are uses of the local.
- `crates\sema\src\check\modules.rs`: an exported procedure carries its markers.
- Nothing changes below `sema`. Task 2.3 confirms that a hidden local array with the caller's bounds can be
  made on entry with what the IR has; if not, that is the one addition.

### 6. The formatter and the editor

- `crates\format\`: `BYREF` in the keyword style (`crates\format\src\words.rs`), one blank after it.
- `crates\lsp\`: hover and signature help show the marker. Completion of an argument offers `BYREF` where
  the parameter has it.

### 7. Tests

- **A verification family** (the next free number): programs with the extension on, judged by reviewed
  outputs in `tests\verification\diverged\`.
- **`tests\frontend\`**: one program for each refusal, and one for each form with the extension off.
- **`crates\driver\tests\it\`**: `--list-extensions`, and a program in the edition `next`.

### 8. Files with different settings (user, 2026-12-14)

A file with `PARAMS` off may call a procedure of a file with it on, and the other way round. The file that
defines a procedure decides how it takes its arguments, so its meaning does not depend on who calls it.

- A file with `PARAMS` on writes `BYREF` at a call exactly where the header has it, also for a procedure of
  another file. A procedure of a file with `PARAMS` off has no such parameter, and takes its arguments as
  it always did.
- A file with `PARAMS` off cannot write the marker. It calls a `BYREF` parameter with a plain variable, an
  element, a member or a whole array of the parameter's type. Any other argument is the error a file with
  `PARAMS` on gets: a silent copy would let the procedure believe it changed the caller's variable.
- `check\modules.rs` carries each exported procedure's markers and its file's setting, and `one_arg` reads
  them.

## Risks / Trade-offs

- **A SUB that changes its parameter and forgets `BYREF` compiles, and its change is lost.** → A warning is
  a row of `docs\todo\someday\tools.md` (task 5.1).
- **A procedure of a file with `PARAMS` off still changes its caller's variable with no `BYREF` at the call,
  also when the call is in a file with `PARAMS` on.** → It follows from the defining file deciding (user,
  2026-12-14). A lint for such a call is a row of `docs\todo\someday\tools.md` (task 5.1).
- **A procedure that takes a large array copies it at every call.** → `BYREF` works in place, and the
  reference says so beside the rule. Sharing with a procedure that only reads can be added later without
  changing what a correct program does, except in the one case `studies\64` §6 names.

## Open Questions

None. The user answered them all (`studies\64` §1).

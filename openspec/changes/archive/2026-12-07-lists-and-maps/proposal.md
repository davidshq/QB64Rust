# Proposal

## Why

A QB64 program holds many values in an array, which has a fixed element count until a `REDIM`, cannot be
assigned as a whole, and cannot be a FUNCTION's result. It has nothing that finds a value by a name. So a
module cannot export `Split`, which takes a string and gives back several (`studies\62` §3 point 1), and
every program that counts words or keeps a table of settings writes its own search loop.

The user answered the questions of `studies\62` on 2026-12-06 (`DECISIONS.md`): a list and a map are values,
their operations are written with a dot, a list's first index is 0, and lists and maps are built after
modules. Modules are built (OpenSpec change `modules`, archived 2026-12-06), so this is the next step of
that study's order (§7 step 2). The Unicode string stages and the standard library's modules need it: a
`Text` module returns lists.

## What Changes

- **Two built-in types with a declared item type**, behind the new extension `COLLECTIONS`:

  ```basic
  $EXTENSIONS:COLLECTIONS
  DIM names AS LIST OF STRING
  DIM ages AS MAP OF STRING TO LONG
  DIM n AS STRING

  names = ["Ann", "Bob"]
  names.Insert 0, "Zoe"
  ages["Ann"] = 30
  ages["Bob"] = 41

  FOR EACH n IN names
      IF ages.Has(n) THEN PRINT n; ages[n] ELSE PRINT n; " ?"
  NEXT
  PRINT names.Count; names[0]
  ```

- **The item type is checked.** `names.Add 3` is a compile error. An item may be a number, a `STRING`, a
  `TYPE`, an `ENUM`, or another list or map. A map's key is a `STRING`, an integer type or an `ENUM`.
- **A list and a map are values** (user, 2026-12-06). `b = a` gives `b` its own copy. A new variable is
  empty, and nothing is ever null. A list is freed when its variable goes away.
- **An item is written in square brackets** (user, 2026-12-07): `names[0]`, `ages["Ann"]`, `grid[0][1]`,
  `people[2].name`, `rows(1)[0]` for an item of an array's element. No QB64pe program holds a bracket, so
  a list may share its name with an array or a FUNCTION, by QB64's own rule for names (user, 2026-12-07).
  A list's first index is 0 (user, 2026-12-06). An index outside the list, and a key the map does not
  hold, raise error 9, "Subscript out of range" (user, 2026-12-07).
- **A list literal** (user, 2026-12-07): `names = ["Ann", "Bob"]`, `grid = [[1, 2], [3]]`, `[]`. Its type
  comes from where it stands.
- **The operations are written with a dot** (user, 2026-12-06), and reserve no word.
  - A list: `Add`, `Insert`, `Remove`, `Clear`, `Count`, `Find`, `Has`, `Sort`, `Reverse`, `ToArray`,
    `FromArray`.
  - A map: `Has`, `Remove`, `Clear`, `Count`, `Keys`, `Values`. `ages["Ann"] = 30` adds the key or replaces
    its value.
- **A map keeps the order its keys were added in** (`studies\62` §5.3, accepted 2026-12-06), so a program
  prints the same on every run.
- **`FOR EACH` loops over a list's items and a map's keys**, with the statement `ENUM` already has.
- **A FUNCTION's result may be written with `AS`**, with the extension on:
  `FUNCTION Split (s AS STRING, sep AS STRING) AS LIST OF STRING`. The clause takes any type a variable may
  have, so a FUNCTION can also return a record (`studies\62` §5.5, accepted 2026-12-06).
- **A `TYPE` member and an array's elements may be a list or a map.** A record that holds one cannot be
  written with `PUT`, read with `GET` or reached through `_MEM`: each is a compile error (`studies\62` §5.3).
- **Arrays stay.** `names.ToArray a$()` and `names.FromArray a$()` copy between a list and an array.
- **No word is reserved** (user, 2026-12-07). `LIST`, `MAP` and `OF` are words
  only after `AS`. A program may keep a variable or an array named `map` or `list` in a file with the
  extension on; about 15 source files of the four game ports have one.
- **The switch.** The feature is `COLLECTIONS`. The group `QB64RUST` holds it, so a new project has it on.
  It needs neither `ENUM` nor `MODULES`.
- **A module may export them.** An exported FUNCTION may return a list, and an exported variable may be
  one. The rule "An export's types are exported too" covers a list of a hidden `TYPE`.
- **The formatter and the editor** know the types: the spelling of `List Of` and of each operation,
  completion after `names.`, and hover.
- **Not in this change** (user, 2026-12-07, for the first four). Each becomes a `SOMEDAY.md` row:
  - a map literal (`["Ann": 30]`), and a literal where no list type is known (`PRINT [1, 2]`);
  - comparing two lists or maps with `=`, and `PRINT` of one;
  - an operation on a FUNCTION's result without a variable (`Split(s$, ",").Count`);
  - an item as the target of `INPUT`, `READ`, `LINE INPUT`, `GET`, `SWAP`, `LSET`, `RSET` or `MID$ =`;
  - a sort by a rule the program gives, and a sort of records;
  - sharing a copy's storage until one side changes it (`studies\62` §5.1: can be added later without
    changing what a program means);
  - the items of a list in the debugger's variables view;
  - `FOR EACH` over a string's characters (Unicode strings, stage 1);
  - generic types that a program defines (`studies\48` §4.4 advises against them).

## Capabilities

### New Capabilities
- `language/collections`: the types `LIST OF` and `MAP OF … TO`, what may be an item and a key, how they are
  copied and passed, their items and operations, their errors at run time, `FOR EACH` over them, a
  FUNCTION's result written with `AS`, and what they are refused for.

### Modified Capabilities
- `compiler/extensions`: the feature `COLLECTIONS` joins `ENUM` and `MODULES`, and the group `QB64RUST`
  holds all three.
- `compiler/format`: new requirements for the spelling of the type words and of the operations.
- `editor/language-server`: new requirements for collections in completion and hover.
- `editor/language-support`: the grammar colors `LIST OF` and `MAP OF` after `AS`.
- `editor/debug-adapter`: a new requirement for what the variables view shows for a list or a map.
- `language/modules`: a new requirement that an export's list or map type is covered by the export rule.

## Impact

- `crates\base`: `Feature::Collections` in `extensions.rs`.
- `crates\syntax`: the type clause after `AS`, the tokens `[` and `]`, an item after any operand
  (`grid[0][1]`, `rows(1)[0]`), the list literal, a statement that starts with an item (`grid[0].Add 5`,
  `ages["Ann"] = 30`), the result clause of a
  FUNCTION header, and an expression after `IN` of `FOR EACH`.
- `crates\sema`: `Ty::List` and `Ty::Map` with their tables in `Program`, a new `Place::Item`, the
  operations, the type checks, `FOR EACH`, the result clause, and the refusals. Every `match` over `Ty` and
  `Place` gets its arms.
- `crates\ir`: the two types, the item place and the operations are carried to the code generator. Unlike
  an enum, a list is not lowered to an existing type.
- `crates\codegen-cpp`: a new helper header `collections_rt.h`, the per-type functions that make, free and
  copy an item, and the life of a list variable beside a string's.
- `crates\driver`, `crates\format`, `crates\lsp`, `crates\dap`, `vscode\syntaxes`: the types in each.
- Documents: `DECISIONS.md`, `docs\MANUAL.md`, a new reference chapter `collections.md`, pages for `LIST`,
  `MAP` and `FOR EACH`, the pages of `FUNCTION`, `TYPE`, `DIM` and `$EXTENSIONS`, `STATUS.md` and
  `SOMEDAY.md` rows.
- Tests: no `qb64pe.exe` recording exists for a program with collections. Each is judged by a reviewed
  output of our own, shown to fail with the switch off, and where one can be written matched against a twin
  in plain QB64 that does the same with an array (`studies\62` §6).

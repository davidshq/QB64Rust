# Proposal

## Why

A BASIC program names a set of related values with a run of `CONST` lines. The values are plain integers, so
a value of the wrong set looks valid. Civil War Strategy has 211 `CONST` lines in `cws.bi`, in groups such as
`REDRAW_*` and `VICTORY_*`. Its `docs\qb64-friction.md` (section 4, and the review of 2026-11-28) asks for a
checked enum type: "Constants with a scope alone would not" catch a `REDRAW_*` value passed where a
`VICTORY_*` one belongs.

QB64pe 4.7.0 has no `ENUM` (no such word in `qb64pe.bas` at `16f629784e`). So `ENUM` is a language extension,
and an extension is accepted only behind a switch (`DECISIONS.md` 2026-11-11). The user decided the switch's
shape on 2026-11-18, but nothing of it is built. This change builds the switch and its first extension
together, because the switch cannot be tested without a feature behind it (user, 2026-11-29).

## What Changes

- **The extensions switch.** A file turns a language extension on with a metacommand line:
  `$EXTENSIONS:ENUM`.
  - A line names one item or several, separated by commas. A file may have several lines.
  - The lines stand before the file's first statement and cover the whole file. Only comments, blank lines
    and other metacommand lines may stand above them. GHC, Python and VB.NET place their per-file switches
    the same way (`design.md`, "Context").
  - An item is a feature (`ENUM`) or a group. This change has one group, `QB64RUST`: every extension that
    QB64pe does not have.
  - `!` before a name turns it off for the file: `$EXTENSIONS:QB64RUST, !ENUM`.
  - `[extensions]` in `qb64rust.toml` sets the default for every file in the project's folder. A file's lines
    go over it for each feature they name.
  - The switch is per file. An included file does not get the settings of the file that includes it.
  - `qb64rust --list-extensions` prints the features and groups.
  - With no line and no table, nothing changes: every program compiles as today.
  - **A new project has the group `QB64RUST` on.** `qb64rust init` and "QB64: New Project" write it into
    the new `qb64rust.toml`, as they write the fixes on. `init` gets `--extensions on|off`. A folder that
    already has a program gets nothing turned on (user, 2026-11-29).
- **`ENUM`, a checked type**, the first extension:

  ```basic
  $EXTENSIONS:ENUM
  ENUM Hue
      Red            ' 0
      Green          ' 1
      Blue = 10
  END ENUM

  DIM c AS Hue
  c = Hue.Green
  SELECT CASE c
      CASE Hue.Red: PRINT "stop"
      CASE Hue.Green: PRINT "go"
      CASE Hue.Blue: PRINT "sky"
  END SELECT
  FOR EACH c IN Hue
      PRINT ENUMNAME$(c); CLNG(c)
  NEXT
  c = Hue(n)            ' error 5 when no member has the value n
  ```

  - `Hue` is a type of its own. A value of another enum, or a plain number, where a `Hue` is expected is
    a compile error. So is a `Hue` where a number is expected.
  - Members are named with the enum's name: `Hue.Red`. A bare `Red` stays free for the program.
  - A value is stored as a `LONG`: 0 for the first member, then 1 more each, or the value after `=`. A
    record file keeps its numbers.
  - A `SELECT CASE` over an enum with no `CASE ELSE` must name every member, or it is a compile error.
    Adding a member then points at each `SELECT CASE` that must handle it.
  - The conversions are explicit: `CLNG(c)` to a number; `Hue(n)` from a number, which raises error 5
    when no member has that value; `ENUMVALID(Hue, n)` to ask first.
  - `ENUMNAME$(c)` gives a member's name and `Hue("green")` the member of a name. `PRINT c` prints the
    name, for a quick look at a value; every other use of a value as a number or a string is explicit.
  - A conversion takes an integer only (`Hue(1.5)` is a compile error that names `CLNG`), compares
    exactly, and on failure behaves as a built-in function's error 5 does under `RESUME` and `RESUME NEXT`.
  - An array parameter may be declared by an enum, `SUB Total (a(Side) AS LONG)`, so code moved into a SUB
    keeps its check. A dimension of numbers beside it is written `LONG`: `l(Side, LONG)`. A parameter
    written `a()` takes any array and indexes it by numbers.
  - `FOR EACH c IN Hue` runs once for each member.
  - A `FUNCTION` may return an enum: `FUNCTION Mix (a AS Hue) AS Hue`.
  - An array may be declared by an enum, `DIM cash(Side) AS LONG`, and is then indexed only by a value of
    that enum: `cash(Side.Union)`. Civil War Strategy uses its `SIDE_*` and `VICTORY_*` constants as an
    array index about 2,000 times (counted 2026-11-29), so without this the type would cost a `CLNG` at
    each one. Ada has the same form.
  - Every enum has a member with the value 0, which a new variable holds. A beginner's enum has one by
    itself, since members count from 0.
  - In a file with `ENUM` on, `ENUM`, `ENUMNAME$` and `ENUMVALID` are reserved words. A file that already
    uses one as a name writes `$EXTENSIONS:_ENUM`: the feature is then on with its words spelled with an
    underscore, and the plain words are free. This works the same in a project that has the group on.
  - In a file with `ENUM` off, `ENUM Hue` gets an error that names the `$EXTENSIONS:ENUM` line.
- **The formatter and the editor** know the type: indentation, keyword case, folding, the outline, hover,
  completion of members after `Hue.`, go to definition, rename, and syntax coloring.
- **Not in this change:**
  - Members that carry data (`Shape.Circle(radius)`), as Rust and Swift have. `studies\48` §4.4 leaves out
    the pattern matching they need; that is Claude's recommendation of 2026-11-11, not a ruling.
  - Any other extension (`BYVAL`, default parameters, string interpolation), and the groups for PDS 7.1 and
    strict QuickBASIC 4.5.
  - An underlying type other than `LONG`; several members on one line; a `CONST` name in a member's value;
    members that are bit flags; the debugger showing a member's name; a command-line option that turns an
    extension on; a quick fix that adds the `$EXTENSIONS` line;
    an enum that names its own default member. Each is a `SOMEDAY.md` row.
  - Converting Civil War Strategy's constants. That is a decision of the game's repo: once it uses an
    enum, it no longer builds with QB64pe.

## Capabilities

### New Capabilities
- `compiler/extensions`: the extensions switch. The `$EXTENSIONS` line, the `[extensions]` table, features and
  groups, what a file's setting covers, the errors, and `--list-extensions`.
- `language/enums`: the `ENUM` block, the type and what may be done with its values, the conversions, the
  names, the loop over members, and the rule for `SELECT CASE`.

### Modified Capabilities
- `compiler/format`: new requirements for the layout of an `ENUM` block and of `FOR EACH`.
- `editor/language-server`: new requirements for a document's extensions and for enums in the outline,
  folding, hover, definition, references, rename and completion.
- `editor/language-support`: the grammar colors `ENUM`, `END ENUM` and `$EXTENSIONS`.
- `compiler/project-init`: a new requirement for `--extensions` and the new project's default.
- `editor/new-project`: the new project's `qb64rust.toml` holds `qb64rust = true` under `[extensions]`.

## Impact

- `crates\base`: a new module for the features, the groups and a set of them, beside `fixes.rs`. Each
  `SourceFile` gets the project's default set.
- `crates\syntax`: the `$EXTENSIONS` line, the `ENUM` block, `FOR EACH`, a `FUNCTION`'s result after `AS`,
  and the feature's words reserved only in a file that has it on.
- `crates\sema`: a new type, `Ty::Enum`, with the checks of every place a value is used; the conversions
  and the name functions; the rule for `SELECT CASE`; and the symbols for the editor.
- `crates\ir`: the lowering turns an enum value into a 32-bit integer, and one new expression carries a
  lookup in an enum's members.
- `crates\driver`: `settings.rs` (`[extensions]`), the loaders (a file's default), `main.rs`
  (`--list-extensions`), the build cache's key, `init.rs` (`--extensions`) and `hover.rs`.
- `crates\format`, `crates\lsp`, `vscode\syntaxes`: the block in each. `vscode\src\newProject.ts`: the
  new project's settings file.
- `crates\codegen-cpp`: about 80 `match` arms that name the new variant, each beside the arm of `LONG`; a
  table of values and names per enum in the generated C++; and a small header of our own, `enum_rt.h`,
  with the lookups, as the two traces have theirs. A program with no enum gets the same C++ as before.
  libqb is not edited, and the wasm target compiles the same C++.
- Documents: `DECISIONS.md` (the answers of 2026-11-29), `DIVERGENCES-QB64PE.md` (a file with an extension
  on is not a QB64pe program), `docs\MANUAL.md`, new reference pages for `ENUM`, `ENUMNAME$`, `ENUMVALID`
  and `$EXTENSIONS`, the pages of `FOR`, `SELECT CASE`, `CLNG` and `FUNCTION`, a new reference chapter for
  the switch and one for enums, and eight `SOMEDAY.md` rows.
- Tests: no `qb64pe.exe` recording exists for an extension. The programs are judged by reviewed outputs of
  our own, and each is also shown to fail with the switch off.

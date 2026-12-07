# Proposal

## Why

A QB64 program has one space of names. `$INCLUDE` pastes a library's text in, so every SUB, FUNCTION,
`CONST`, `TYPE` and shared variable of the library becomes the program's. Libraries put a prefix on each
name (`INI_`, `GJ_`) and a `__` prefix on names meant to be private (`studies\50` §6.1). Nothing is hidden,
and two libraries can clash. So no code can be shared as a library that a reader, a reviewer or an agent
can trust by its interface alone. `..\language-history\LESSONS.md` names this as the first problem of
adoption.

The user ruled on 2026-12-04 that modules are real syntax behind the extensions switch, and answered the
ten questions of `studies\62` on 2026-12-06 (`DECISIONS.md`). Modules come first in that study's build
order: lists and maps, the `Text` module for Unicode strings, the standard library and dependencies per
project all need a place to put their functions.

## What Changes

- **A module is a file.** It starts with `MODULE Words` and states what it offers in an `EXPORT` list.
  Everything it does not list is hidden from other files.

  ```basic
  $EXTENSIONS:MODULES
  MODULE Words
  EXPORT Tidy, Pad, Rec, calls

  TYPE Rec
      text AS STRING
  END TYPE

  DIM SHARED calls AS LONG           ' exported: other files can read and set Words.calls
  DIM SHARED spaces AS STRING        ' not exported: hidden
  spaces = SPACE$(80)                ' runs once, before the main program

  FUNCTION Tidy$ (s AS STRING)
      calls = calls + 1
      Tidy$ = Strip$(s)
  END FUNCTION

  FUNCTION Pad$ (s AS STRING, n AS LONG)
      Pad$ = LEFT$(s + spaces, n)
  END FUNCTION

  FUNCTION Strip$ (s AS STRING)      ' not exported: hidden
      Strip$ = LTRIM$(RTRIM$(s))
  END FUNCTION
  ```

  ```basic
  $EXTENSIONS:MODULES
  IMPORT Words
  IMPORT Pad FROM Words
  DIM r AS Words.Rec
  r.text = Words.Tidy$("  a  ")
  PRINT Pad$(r.text, 5); "|"; Words.calls
  ```

- **What a module may export:** a SUB, a FUNCTION, a `CONST`, a `TYPE`, an `ENUM`, a `DIM SHARED` variable
  of its top level, and a procedure of its `DECLARE LIBRARY` block. An exported variable can be read and set
  from other files (user, 2026-12-06).
- **A module's top-level statements run once, before the main program**, imported modules first (user,
  2026-12-06). Its variables follow the main module's rule: its procedures see a `DIM SHARED` variable, and
  a plain `DIM` one only through their own `SHARED` statement (user, 2026-12-06).
- **A module can wrap a C library** with `DECLARE LIBRARY` (user, 2026-12-06). Its procedures are hidden
  unless exported, and keep their C names.
- **Names from a module** are written with the module's name, `Words.Tidy$`, or bare when the import line
  names them, `IMPORT Pad FROM Words` (user, 2026-12-06). No form imports every name. `IMPORT Words AS W`
  gives a shorter name for the module (`studies\62` §5.4 point 7, accepted on 2026-12-06).
- **Finding the module's file.** `IMPORT Words` looks for `words.bas` beside the importing file, then in the
  project's folder. `IMPORT Words FROM "lib/words.bas"` names the file. The project's dependencies join the
  search when they are built, in a later change.
- **Rules a module keeps:**
  - Two modules that import each other, directly or through others, are a compile error (user, 2026-12-06).
  - A module sees only its own names, its imports and the built-ins, never the main program's names.
  - Its variables must be declared (user, 2026-12-04), as under `OPTION _EXPLICIT`.
  - A module's name may not be the name of a variable, a procedure, a type, an enum or a constant where
    both are visible (`studies\62` §5.4 point 14). `verification\v83` shows the unclear errors QB64pe gives
    for the same clash in dotted names.
- **The switch.** The feature is `MODULES`, with the words `MODULE`, `EXPORT` and `IMPORT`, and the
  underscore spelling `_MODULE`, `_EXPORT` and `_IMPORT`. The group `QB64RUST` holds it, so a new project
  has it on. A module file has its own `$EXTENSIONS` set, as every file has.
- **The program is still compiled whole.** A module is not compiled apart from the program.
- **The formatter and the editor** know modules: the layout of the three statements, completion after
  `Words.`, hover, go to definition into the module's file, find references and rename across files, and
  a module file checked on its own.
- **Before modules, the known bug `v83_c4` is fixed** (`DECISIONS.md` 2026-12-06, question 10). In a SUB
  with a local record `Words` that has a field `Tidy`, `Words.Tidy` calls `FUNCTION Words.Tidy`, where
  QB64pe reads the field. The fix is in the code that reads a dotted name, which this change then changes.
- **Not in this change.** Each is a `SOMEDAY.md` row or an existing one:
  - a block form with several modules in one file (question 6 of `studies\62`, answered "no block form");
  - a module that `$INCLUDE`s an old library, and whether its names are then hidden (question 7: decided
    after a prototype). In this change a module file may not hold `$INCLUDE`;
  - separate compilation of each module;
  - writing a module out as plain QB64 (row of 2026-12-04);
  - dependencies per project in `qb64rust.toml` (its own change, after this one);
  - the standard library's modules, such as `Text` (their own changes);
  - `IMPORT PYTHON "pandas" AS pd` (`studies\53`): the form stays free and is refused;
  - labels, jumps, `DATA`, error handlers and program-wide metacommands, `$USELIBRARY` among them, in a
    module (`design.md` D9).

## Capabilities

### New Capabilities
- `language/modules`: the `MODULE`, `EXPORT` and `IMPORT` statements, what a module hides and offers, how
  its file is found, its names from other files, the order its statements run in, and the rules a module
  file keeps.

### Modified Capabilities
- `compiler/extensions`: the feature `MODULES` joins `ENUM`, and the group `QB64RUST` holds both.
- `compiler/format`: new requirements for the layout of `MODULE`, `EXPORT` and `IMPORT` lines and the case
  of their words.
- `editor/language-server`: new requirements for modules in completion, hover, definition, references and
  rename, and for the program of a module file.
- `editor/language-support`: the grammar colors `MODULE`, `EXPORT` and `IMPORT`.

## Impact

- `crates\base`: `Feature::Modules` in `extensions.rs`.
- `crates\syntax`: the three statements; the module's file found through a new `Loader` method and parsed
  as a tree of its own; the import graph and its order; the feature's words reserved in a file that has it
  on.
- `crates\sema`: each module's names entered under the module's qualified name (`WORDS.TIDY`), looked up
  through a module context; the export check; the clash check; a module's top-level statements put ahead
  of the main program's; `OPTION _EXPLICIT` in a module file; the refusals of design D9; `DECLARE LIBRARY`
  in a module (`library.rs`); the symbols.
- `crates\ir` and `crates\codegen-cpp`: nothing new is expected. A module's procedures, types and
  variables reach them as dotted names, which they already write (`c_ident` in `names.rs`).
- `crates\driver`: the module search in `FileLoader`; an error for building a module file as a program;
  `hover.rs`.
- `crates\format`, `crates\lsp`, `vscode\syntaxes`: the statements in each.
- Documents: `DECISIONS.md`, `DIVERGENCES-QB64PE.md` (the fix of `v83_c4` is QB64pe's behavior, so it
  removes nothing; a module program is not a QB64pe program, the row of `extensions-switch-enum` covers
  it), `docs\MANUAL.md`, a new reference chapter for modules, pages for `MODULE`, `EXPORT` and `IMPORT`,
  the page of `$EXTENSIONS`, `STATUS.md` (the bug), and `SOMEDAY.md` rows.
- Tests: no `qb64pe.exe` recording exists for a module program. Each is judged by a reviewed output of our
  own, shown to fail with the switch off, and where possible matched against a twin in plain QB64 that
  writes the module's names as dotted names (`FUNCTION Words.Tidy$`), which QB64pe records.

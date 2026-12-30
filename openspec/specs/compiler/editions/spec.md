# compiler/editions Specification

## Purpose

The `edition` setting of `qb64rust.toml`, which names the language a project is written in: QB64pe 4.7.0's
(`qb64pe`) or the modern language (`next`). It covers what each edition turns on, how it combines with the
project's other settings, the command-line options, and the rule for what joins `next`.

## Requirements

### Requirement: The edition key
The `[project]` table of `qb64rust.toml` SHALL accept `edition = "next"` or `edition = "qb64pe"`. A project with
no `edition` key, or with no settings file, SHALL be built as with `edition = "qb64pe"`. Another value SHALL be an
error that names the file, the line and the known editions, and the program SHALL NOT be built.

#### Scenario: No edition
- **WHEN** `qb64rust.toml` beside `p.bas` holds no `edition` key
- **THEN** `p.bas` is built with every fix off, every extension off, code page 437 and no declared-variables rule

#### Scenario: An edition this compiler does not know
- **WHEN** `qb64rust.toml` holds `[project]` and, on line 2, `edition = "2027"`
- **THEN** the compile fails with an error naming `qb64rust.toml`, line 2, `"next"` and `"qb64pe"`, and exit
  status 1

### Requirement: What the next edition turns on
`edition = "next"` SHALL set these defaults: every fix of spec `compiler/fixes` on, the extensions group
`QB64RUST` on, the encoding `"utf-8"`, UTF-8 strings (spec `language/unicode-strings`), and declared variables
on. With declared variables on, the whole program SHALL be checked as if its main file began with
`OPTION _EXPLICIT`, as `qb64pe -e` checks it.

A refused `CONST` item SHALL give no error of its own where its name is used: not "not declared" where variables
must be declared, and no error or mark at a later `CONST` that names it, also where a use made the name an
implicit variable. This SHALL hold for the items after it that the refused statement skips, in the scope the
constant would have had. A variable of the name declared after it keeps its errors. The refusal already rejects
the program.

In the edition `next`, each label that the lint `unused-label` reports (spec `compiler/lints`, "Unused
label") SHALL be an error, in every file of the program, and the program SHALL NOT be built. The error SHALL
be the lint's text followed by ``; the edition `next` takes no unused label``. No key of the settings file
and no option SHALL turn it off.

#### Scenario: A fix and an extension
- **WHEN** `qb64rust.toml` holds only `[project]` and `edition = "next"`, and `p.bas` uses an `ENUM` with no
  `$EXTENSIONS` line
- **THEN** `p.bas` builds, with every fix on

#### Scenario: An undeclared variable
- **WHEN** the project's edition is `"next"` and `p.bas` holds `x = 1` with no `DIM x`
- **THEN** the compile fails with the error `OPTION _EXPLICIT` gives for `x`, at that line

#### Scenario: A refused CONST in the next edition
- **WHEN** the project's edition is `"next"` and `p.bas` holds `CONST k = "a" + 1, m = 3`, then `PRINT k; m`,
  `k = 5` and `CONST j = k * 2`
- **THEN** the compile fails with one error, "cannot mix strings and numbers" at the first line

#### Scenario: A refused CONST in the edition qb64pe
- **WHEN** the same `p.bas` is checked in the edition `qb64pe`, where `PRINT k` makes `k` an implicit variable
- **THEN** the compile fails with that one error too, and not "`k` is a variable, not a constant"

#### Scenario: An undeclared variable in an included file
- **WHEN** the project's edition is `"next"` and `p.bas` includes `lib.bm`, which holds `y = 2` with no `DIM y`
- **THEN** the compile fails at that line of `lib.bm`

#### Scenario: An unused label
- **WHEN** the project's edition is `"next"` and line 2 of `p.bas` is `again:`, which nothing names
- **THEN** the compile fails at line 2 with ``label `again` is never used; the edition `next` takes no unused
  label``

#### Scenario: An unused label with the lint off
- **WHEN** `qb64rust.toml` also holds `[lints]` with `unused-label = false`
- **THEN** the compile still fails

#### Scenario: UTF-8 strings
- **WHEN** `qb64rust --edition next p.bas` runs with no settings file, and the UTF-8 `p.bas` holds
  `DIM s AS STRING: s = "é": PRINT LEN(s)`
- **THEN** the program prints ` 2`

### Requirement: Forms the next edition leaves out
In the edition `next`, each of these SHALL be a compile error at the form, in every file of the program, whose
message ends with ``(the edition `next`)``. No key of the settings file and no option SHALL turn them off. QB64pe's own
files that the compiler adds to a program SHALL NOT be held to them.

- A compiled `$IF` or `$ELSEIF` condition with a parenthesis, or with a name that has no value there. A name in
  `name = DEFINED`, `name = UNDEFINED` and `name <> UNDEFINED`, the word after a comparison, and `WASM` SHALL need
  no value.
- A variable, array, parameter or FUNCTION declared without a type: with neither an `AS` clause (`RETURNS` for a
  FUNCTION) nor a suffix on its name. `REDIM` of an array that a declaration above typed SHALL be
  accepted, and so SHALL `COMMON` of a name typed with `AS`.
- `DEFINT`, `DEFLNG`, `DEFSNG`, `DEFDBL`, `DEFSTR` and `_DEFINE`.
- A `GOTO`, an `ON … GOTO` or a line number after `THEN` or `ELSE` whose target stands in a block that the jump is not
  in. Each part of an `IF` and each `CASE` is a block. A jump out of a block SHALL be accepted. `RUN label` whose
  label stands in any block SHALL be an error: `RUN` starts the program again.
- `ON ERROR` and `RESUME`, in every form and place (user, 2026-12-26). The `TRY` block (spec `language/try-blocks`)
  takes their place. Each such statement SHALL give this one error, also where another rule would refuse it.
- `DECLARE SUB` and `DECLARE FUNCTION`. `DECLARE LIBRARY` SHALL be accepted.
- `END SUB` closing a FUNCTION and `END FUNCTION` closing a SUB, at the `END` line, which QB64pe accepts
  (`verification\v100_a1`).
- A SUB and a FUNCTION of one name, a library's procedures among them.
- The argument of an event's SUB without parentheses, `ON TIMER(1) Tick 3`.
- `'$DYNAMIC` and `'$STATIC`, `REDIM SHARED`, and a `REDIM` that declares an array or a scalar (spec
  `language/arrays-and-types`, "REDIM in the edition next"): the `DIM` says what an array is.
- `DIM SHARED` and `COMMON` in a block (spec `language/control-flow`, "What a block is for a declaration"): the
  procedures below would see a variable that the main module does not.
- A value that may be a fraction where a whole number is needed, a fraction as an operand of `AND`, `OR`, `XOR`, `NOT`, `EQV`
  or `IMP`, a written number that does not fit, and a 32-bit color in a `LONG` (spec `language/numeric-semantics`).
- A `-` before a string, which `"a" + - -"b"` has (the same spec).

After such an error the check SHALL go on as if the form were accepted, so that one line gives no errors further
down.

#### Scenario: A name with no value in $IF
- **WHEN** `p.bas` holds `$IF DEBUG THEN` with no `$LET DEBUG` above it
- **THEN** the compile fails at that line, and the error says to write `$LET DEBUG = 0` or `DEBUG = DEFINED`

#### Scenario: A guarded name
- **WHEN** a `$IF LEVEL = DEFINED THEN` with no `$LET LEVEL` above it holds a `$IF LEVEL > 3 THEN`
- **THEN** the program compiles

#### Scenario: The END of the other kind
- **WHEN** a `FUNCTION F&` ends with `END SUB`
- **THEN** the compile fails at that line, and the error says to write `END FUNCTION`

#### Scenario: One type for two names
- **WHEN** a line is `DIM a, b AS LONG`
- **THEN** the compile fails at `a` only

#### Scenario: A jump into a loop
- **WHEN** a `GOTO inside` stands above a `FOR` whose body holds the label `inside`
- **THEN** the compile fails at `inside` with an error that names the `FOR` and its line

#### Scenario: A jump out of a loop
- **WHEN** a `GOTO done` stands in a `FOR` and the label `done` below its `NEXT`
- **THEN** the program compiles

#### Scenario: An error handler
- **WHEN** `ON ERROR GOTO handler` stands at the top of `p.bas` and `RESUME NEXT` below the label `handler`
- **THEN** the compile fails at both lines, and each error says to use a `TRY` block

#### Scenario: RESUME in a procedure
- **WHEN** a FUNCTION holds `RESUME NEXT`
- **THEN** the line gives this error only, not the one of the fix `resume-in-procedure`

#### Scenario: RUN to a label of its own loop
- **WHEN** a `DO` holds the label `again` and `RUN again`
- **THEN** the compile fails at `again` in the `RUN` line

#### Scenario: A file of QB64pe's
- **WHEN** a program of the edition `next` holds `$COLOR:32`, whose file QB64pe wrote
- **THEN** it compiles

#### Scenario: The edition qb64pe
- **WHEN** a program with each of these forms is built in the edition `qb64pe`
- **THEN** none of these errors is given

#### Scenario: A metacommand for arrays
- **WHEN** a program of `next` holds the comment `'$DYNAMIC`
- **THEN** the compile fails at that line, and the error says to declare a resizable array with `DIM name() AS` and a
  type

#### Scenario: DIM SHARED in a block
- **WHEN** an `IF` of the main module holds `DIM SHARED total AS LONG`
- **THEN** the compile fails at that `DIM`

#### Scenario: A fraction for a LONG
- **WHEN** `n` is a `LONG` and a line of `next` is `n = 7 / 2`
- **THEN** the compile fails at `7 / 2`

### Requirement: Forms only the next edition allows
In the edition `next`, three forms that QB64pe refuses and no language extension covers SHALL be accepted (Q1, Q20
and Q31 of the language specification; user, 2026-12-18). No key of the settings file and no option SHALL turn them on in
the edition `qb64pe`, where each SHALL keep its error.

- A parameter whose `TYPE` block stands below its SUB or FUNCTION, in the file or in another procedure. The
  parameter of a `DECLARE LIBRARY` block SHALL keep its rule.
- `_ANDALSO`, `_ORELSE` and `_NEGATE` in a `CONST`. Each SHALL give -1 or 0, as in a statement: an operand is true when
  it is not 0, a fraction too. Both operands SHALL be evaluated.
- A `+` before any operand that is a number (spec `language/numeric-semantics`, "Signs before a value in the edition
  next").

The other forms of these rulings come with the extensions that `next` turns on: a value in a `STATIC` and a type
after a `CONST`'s name with `DIMINIT` (spec `language/arrays-and-types`, `language/constants`), an enum's value in
braces with `INTERPOLATION` (spec `language/string-interpolation`), and an element or an item as the first of several
targets with `RETURNVALUE` and `CALLPARENS` (spec `language/procedures`).

#### Scenario: A parameter's TYPE below its procedure
- **WHEN** a program of the edition `next` holds `SUB Place (q AS Pt)` and, below it, `TYPE Pt`
- **THEN** it compiles; in the edition `qb64pe` it fails at `q AS Pt` with the error that the `TYPE` must be defined
  above

#### Scenario: The logical words in a CONST
- **WHEN** a program of the edition `next` holds `CONST a = 1 _ANDALSO 2, b = 0 _ORELSE 0, c = _NEGATE 0.4`
- **THEN** `a` is -1, `b` 0 and `c` 0; in the edition `qb64pe` the line is an error marked "not supported yet"

#### Scenario: A plus sign
- **WHEN** a program of the edition `next` holds `PRINT +5`
- **THEN** it compiles; in the edition `qb64pe` the line is an error

### Requirement: An error that nothing takes in the next edition
In the edition `next`, an error that no `TRY` block takes SHALL end the program with the exit code 1, after the open `FINALLY`
parts have run (spec `language/try-blocks`). The program SHALL show its report and SHALL NOT ask whether to go on (user,
2026-12-26): a message box SHALL have only an "OK", and `QB64PE_NOPROMPT=continue` SHALL work as `QB64PE_NOPROMPT=y`. No setting
SHALL change this. The edition `qb64pe` SHALL keep the question.

#### Scenario: The setting that goes on
- **WHEN** a program of `next` stores into `a(9)` of an array of 3 on line 5, a `PRINT` stands on line 6, and it runs with
  `QB64PE_NOPROMPT=continue`
- **THEN** the `PRINT` does not run, and the exit code is 1

#### Scenario: The message box
- **WHEN** the same program has a window and runs without `QB64PE_NOPROMPT`
- **THEN** its message box has an "OK" and no "Continue?", and the program ends after it

#### Scenario: The edition qb64pe goes on
- **WHEN** the program of the first scenario is built in the edition `qb64pe` and runs with `QB64PE_NOPROMPT=continue`
- **THEN** the `PRINT` runs

### Requirement: The number in the next edition's report
In the edition `next`, the report of an error that nothing takes SHALL give the error's text followed by its number, as
`Subscript out of range (error 9)`. A program of the edition `qb64pe` SHALL keep QB64pe's text.

#### Scenario: The text on stderr
- **WHEN** a program of `next` stores into `a(9)` of an array of 3 on line 5, with `QB64PE_NOPROMPT=y`
- **THEN** stderr holds `Runtime error: Line: 5 (in main module)` and `Subscript out of range (error 9)`, and the exit code
  is 1

#### Scenario: A message of the program's own
- **WHEN** a program of `next` runs `ERROR 100, "No level file"` with no `TRY`
- **THEN** its report shows `No level file (error 100)`

#### Scenario: The edition qb64pe
- **WHEN** the program of "The text on stderr" is built in the edition `qb64pe`
- **THEN** its report shows `Subscript out of range` with no number

### Requirement: The qb64pe edition
`edition = "qb64pe"` SHALL set every fix off, every extension off, the encoding code page 437 and declared
variables off, and an unused label SHALL stay a lint warning. A program built so SHALL compile to the same C++ as with no settings file.

#### Scenario: Named explicitly
- **WHEN** `qb64rust.toml` holds `[project]` and `edition = "qb64pe"`, and `p.bas` holds `x = 1`
- **THEN** `p.bas` builds, and its C++ is the same as with `--no-settings`

### Requirement: Settings go over the edition
The edition SHALL only set defaults. A key of `[fixes]`, `[extensions]`, `encoding` or `strings` in the same
file SHALL go over the edition for what it names, as each one's own spec says, and so SHALL a file's
`$EXTENSIONS` and `'$ENCODING` lines and the main file's `$STRINGS` line. `explicit = true|false` under
`[project]` SHALL set declared variables on or off.

#### Scenario: The next edition without one fix
- **WHEN** the file holds `edition = "next"` under `[project]`, and `[fixes]` with `resume-after-block = false`
- **THEN** the program is built with every fix on except `resume-after-block`

#### Scenario: The next edition without declared variables
- **WHEN** the file holds `edition = "next"` and `explicit = false` under `[project]`, and `p.bas` holds `x = 1`
- **THEN** `p.bas` builds

#### Scenario: Declared variables without the next edition
- **WHEN** the file holds only `explicit = true` under `[project]`, and `p.bas` holds `x = 1`
- **THEN** the compile fails with the error `OPTION _EXPLICIT` gives for `x`

#### Scenario: A file of an old encoding in a next project
- **WHEN** the project's edition is `"next"` and `old.bi` holds the line `'$ENCODING:CP437`
- **THEN** `old.bi` is read as code page 437

#### Scenario: The next edition with code page 437 strings
- **WHEN** the file holds `edition = "next"` and `strings = "cp437"` under `[project]`
- **THEN** the program's strings are code page 437

### Requirement: A bad explicit key
A value of `explicit` that is not `true` or `false` SHALL be an error that names the file and the line, and the
program SHALL NOT be built.

#### Scenario: A string for explicit
- **WHEN** `qb64rust.toml` holds `[project]` and, on line 2, `explicit = "yes"`
- **THEN** the compile fails with an error naming `qb64rust.toml` and line 2

### Requirement: Edition option
A compile, `-z` and `--dump` SHALL take `--edition next|qb64pe`, which SHALL replace the file's `edition` key.
The file's other keys SHALL still go over it. `--fixes`, `--fix`, `-e` and `--no-settings` SHALL keep their
meaning. With `--no-settings` and no `--edition`, the edition SHALL be `qb64pe`. Another value SHALL be an error.

#### Scenario: The next edition from the command line
- **WHEN** `p.bas` has no settings file, holds `x = 1`, and `qb64rust --edition next p.bas` runs
- **THEN** the compile fails with the error `OPTION _EXPLICIT` gives for `x`

#### Scenario: The test runner's options
- **WHEN** `qb64rust.toml` holds `edition = "next"` and `qb64rust --no-settings p.bas` runs
- **THEN** `p.bas` is built as with `edition = "qb64pe"`

#### Scenario: A bad value
- **WHEN** `qb64rust --edition modern p.bas` runs
- **THEN** the exit status is 1, and the message names `next` and `qb64pe`

### Requirement: Listing the editions
`qb64rust --list-editions` SHALL print one line per edition, its name first, followed by what it turns on, and
exit with status 0.

#### Scenario: The list
- **WHEN** `qb64rust --list-editions` runs
- **THEN** it prints two lines, beginning `next` and `qb64pe`, and the `next` line names the fixes, `QB64RUST`,
  UTF-8 source, UTF-8 strings, declared variables, a type for every declaration and no unused labels

### Requirement: The language server uses the edition
The language server SHALL check a document with the defaults of its project's edition, the same as a build of
that project, so that an error a build reports from the edition is a diagnostic in the editor too.

#### Scenario: An undeclared variable in the editor
- **WHEN** a document in a folder whose `qb64rust.toml` holds `edition = "next"` holds `x = 1` with no `DIM x`
- **THEN** the language server reports the error at `x`

### Requirement: The edition and the build cache
A build reused from the build cache SHALL have been made with the same edition and the same resolved settings.

#### Scenario: The edition changed
- **WHEN** a program is built, then `edition = "next"` is added to its settings file, and it is built again with
  the build cache set
- **THEN** the second build is not the first one's executable

### Requirement: What may join the next edition
The `next` edition SHALL hold only settings that are off by default, so that a program with no `edition` key
never changes when `next` grows. A setting SHALL join `next` only when the change that adds it says so and a
`DECISIONS.md` row records why. Each release's `CHANGELOG.md` SHALL list what `next` gained in it.

#### Scenario: A new fix
- **WHEN** a release adds a fix and its change says it joins `next`
- **THEN** a project with `edition = "next"` gets it on without editing its file, a project with no `edition` key
  gets it off, and `CHANGELOG.md` names it under that release

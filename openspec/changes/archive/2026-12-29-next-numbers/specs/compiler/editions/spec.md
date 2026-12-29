## MODIFIED Requirements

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

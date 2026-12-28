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

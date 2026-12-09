# Spec Delta: compiler/format

## ADDED Requirements

### Requirement: A call's layout where CALLPARENS is on
In a file where the language extension `CALLPARENS` is on, `-y` SHALL write a SUB call, and an operation of a
list or a map written as a statement, with no blank between the name and the opening parenthesis, and SHALL
keep the parentheses. In a file where it is off, a call SHALL be laid out as before.

#### Scenario: A blank is removed
- **WHEN** a file with `CALLPARENS` on holds `show (3,4)` and `SUB Show` is declared with that spelling
- **THEN** `-y` writes `Show(3, 4)`

#### Scenario: The extension off
- **WHEN** a file with `CALLPARENS` off holds `bump(n)`
- **THEN** `-y` writes `Bump (n)`, as `qb64pe -y` does

### Requirement: Calls rewritten with parentheses
`-y` SHALL take the setting `CallParens`, a boolean read as the other settings are, false by default. With it
true, `-y` SHALL write each SUB call, and each operation statement of a list or a map, in the form `CALLPARENS`
asks for, so that the output, compiled with `CALLPARENS` on, does what the input does. An argument that was a
copy because it stood in parentheses SHALL get a second pair, and `-y` SHALL print one line for each such call,
with its file and line.

#### Scenario: A file of old calls
- **WHEN** `p.bas` holds `Show 3, 4`, `Bump n` and `CALL Show(1, 2)`, and is formatted with `-f:CallParens=true`
- **THEN** the output holds `Show(3, 4)`, `Bump(n)` and `Show(1, 2)`

#### Scenario: A copy stays a copy
- **WHEN** `p.bas` holds `Bump (n)` and is formatted with `-f:CallParens=true`
- **THEN** the output holds `Bump((n))`, and `-y` prints a line that names `p.bas` and the call's line

#### Scenario: The output does what the input does
- **WHEN** a program with no `$EXTENSIONS` line is formatted with `-f:CallParens=true`
- **THEN** the C++ of the output, compiled with `CALLPARENS` on, equals the C++ of the input

### Requirement: What the CallParens rewrite leaves as it is
The rewrite SHALL NOT change a built-in statement or a call with no argument. It SHALL read each call as the
file's own setting reads it: in a file where `CALLPARENS` is on, a call that already has its arguments in one
pair of parentheses is in the new form and SHALL be left as it is.

#### Scenario: A project already in the next edition
- **WHEN** a project's edition is `next`, its `p.bas` holds `Show 3, 4`, its `[extensions]` table holds
  `callparens = false` so that the file compiles, and `p.bas` is formatted with `-f:CallParens=true`
- **THEN** the output holds `Show(3, 4)`, and compiles once that key is removed

#### Scenario: A file already rewritten
- **WHEN** a file with `CALLPARENS` on holds `Bump(n)` and `Bump (n)`, and is formatted with
  `-f:CallParens=true`
- **THEN** the output holds `Bump(n)` twice

#### Scenario: A built-in statement
- **WHEN** `p.bas` holds `LOCATE 1, 2` and `KILL f$` and is formatted with `-f:CallParens=true`
- **THEN** both lines are written as without the setting

## MODIFIED Requirements

### Requirement: Format table of the settings file
`-y` SHALL read the `[format]` table of the first `qb64rust.toml` found in the folder of the file it formats or a
folder above it. The table SHALL hold `auto-indent`, `indent-subs`, `auto-layout`, `one-statement-per-line`,
`block-if` and `call-parens` (each `true` or `false`), `indent-size` (an integer from 1 to 64) and
`keyword-case` (`"camel"`, `"upper"` or `"lower"`). A key that is absent SHALL leave its setting as it was given
otherwise.

#### Scenario: Capitals for the project
- **WHEN** `qb64rust.toml` beside `p.bas` holds `[format]` and `keyword-case = "upper"`, and `p.bas` is `print 1`
- **THEN** `qb64rust -y p.bas -o out.bas` writes `PRINT 1`

#### Scenario: Only one key
- **WHEN** the table holds only `indent-size = 2`
- **THEN** blocks are indented two spaces a level and keywords are in CamelCase

#### Scenario: No table
- **WHEN** `qb64rust.toml` holds only a `[fixes]` table
- **THEN** the output is the same as with no `qb64rust.toml`

#### Scenario: Rewrites for the project
- **WHEN** the table holds `one-statement-per-line = true` and `block-if = true`, and `p.bas` is
  `IF a THEN x = 1: y = 2`
- **THEN** `qb64rust -y p.bas -o out.bas` writes `If a Then`, `    x = 1`, `    y = 2` and `End If`

#### Scenario: The command line turns a rewrite off
- **WHEN** the table holds `one-statement-per-line = true` and `-f:OneStatementPerLine=false` is given
- **THEN** `x = 0: y = 0` stays one line

#### Scenario: Calls rewritten for the project
- **WHEN** the table holds `call-parens = true` and `p.bas` holds `Show 3, 4`
- **THEN** `qb64rust -y p.bas -o out.bas` writes `Show(3, 4)`

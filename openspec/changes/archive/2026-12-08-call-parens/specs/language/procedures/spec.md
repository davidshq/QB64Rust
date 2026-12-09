# Spec Delta: language/procedures

## ADDED Requirements

### Requirement: A SUB call with parentheses
In a file where the language extension `CALLPARENS` is on, a SUB SHALL be called as `name(args)`: its name, then
its arguments in parentheses, separated by commas. A SUB with no parameters SHALL be called as `name()` or as
`name` alone. `CALL name(args)` SHALL compile there too and mean the same. This SHALL hold for a SUB of the
program, a SUB of an imported module written with the module's name and a dot, and a SUB of a
`DECLARE LIBRARY` block.

#### Scenario: Two arguments
- **WHEN** a file with `CALLPARENS` on holds `SUB Show (a AS LONG, b AS LONG)`, which prints `a + b`, and the
  line `Show(3, 4)`
- **THEN** it compiles and prints ` 7`

#### Scenario: A module's SUB
- **WHEN** a file with `CALLPARENS` on imports the module `Words`, which exports `SUB Show`, and holds
  `Words.Show(3, 4)`
- **THEN** it compiles and calls the module's SUB with 3 and 4

#### Scenario: No arguments
- **WHEN** a file with `CALLPARENS` on holds `SUB Refresh`, then `Refresh()` and, on the next line, `Refresh`
- **THEN** both lines compile, and each calls the SUB once

#### Scenario: With CALL
- **WHEN** a file with `CALLPARENS` on holds `CALL Show(3, 4)`
- **THEN** it compiles and does what `Show(3, 4)` does

#### Scenario: A blank before the parenthesis
- **WHEN** a file with `CALLPARENS` on holds `Show (3, 4)`
- **THEN** it compiles and does what `Show(3, 4)` does

### Requirement: The parentheses of a call are not part of its argument
In a file where `CALLPARENS` is on, each argument of `name(args)` SHALL be passed as the same argument of
`CALL name(args)` is: a variable written plainly with the parameter's type is passed by reference, and any other
expression as a copy. An argument written in parentheses of its own SHALL be a copy, as it is after `CALL`.

#### Scenario: A variable is passed by reference
- **WHEN** a file with `CALLPARENS` on holds `SUB Bump (x AS LONG)`, which does `x = x + 1`, sets `n` to 1 and
  calls `Bump(n)`
- **THEN** `n` is 2 afterwards

#### Scenario: A copy is asked for
- **WHEN** the same file sets `n` to 1 and calls `Bump((n))`
- **THEN** `n` is 1 afterwards

#### Scenario: The same line with the extension off
- **WHEN** a file with `CALLPARENS` off sets `n` to 1 and calls `Bump(n)`
- **THEN** `n` is 1 afterwards, as in QB64pe

### Requirement: A call without parentheses where they are required
In a file where `CALLPARENS` is on, a call of a SUB whose arguments are not all inside one pair of parentheses
SHALL be a compile error at that call. The error SHALL say that a call takes its arguments in parentheses, and
SHALL show the call as it is to be written when the arguments could be read.

#### Scenario: The old form
- **WHEN** a file with `CALLPARENS` on holds `Show 3, 4`
- **THEN** the compile fails at that line with an error that shows `Show(3, 4)`

#### Scenario: Parentheses around the first argument only
- **WHEN** a file with `CALLPARENS` on holds `Show (3), 4`
- **THEN** the compile fails at that line with an error that shows `Show((3), 4)`

#### Scenario: An expression that starts with a parenthesis
- **WHEN** a file with `CALLPARENS` on holds `Bump (n) + 1`
- **THEN** the compile fails at that line with an error that shows `Bump((n) + 1)`

### Requirement: Built-in statements keep their forms
`CALLPARENS` SHALL change no built-in statement. A statement of the language SHALL be written, and SHALL mean,
the same in a file where the extension is on as in one where it is off.

#### Scenario: Statements with their own forms
- **WHEN** a file with `CALLPARENS` on holds `LOCATE 1, 2`, `PRINT (3) + 4`, `KILL f$` and `_DELAY (1)`
- **THEN** each compiles to what it compiles to with the extension off

### Requirement: CALLPARENS where it is off
In a file where `CALLPARENS` is off, a SUB call SHALL be read as before this change: `name [args]` and
`CALL name[(args)]`, with a parenthesis after the name starting the first argument.

#### Scenario: A program with no switch
- **WHEN** a program of the corpus or the verification suite that has no `$EXTENSIONS` line is built with no
  `[extensions]` table and no edition
- **THEN** the C++ written is the same as before this change

#### Scenario: Two arguments in parentheses, extension off
- **WHEN** a file with `CALLPARENS` off holds `Show(3, 4)`
- **THEN** the compile fails at that line, as before this change

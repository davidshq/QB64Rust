# Spec Delta: language/modules

## MODIFIED Requirements

### Requirement: What a module file does not hold yet
A module file SHALL NOT hold, in this release: `$INCLUDE`; at its top level, a label, a line number, `GOTO`,
`GOSUB`, `RETURN`, `ON … GOTO`, `ON … GOSUB`, `END`, `SYSTEM` or `STOP`; anywhere, `ON ERROR`, `RESUME`,
`DATA`, `READ`, `RESTORE`, `COMMON`, `CHAIN` or a metacommand that sets something for the whole program,
`$USELIBRARY` among them. Each SHALL be an error that says modules do not support it yet. The error for `ON ERROR` and
`RESUME` SHALL also say to use a `TRY` block (spec `language/try-blocks`), which a module may hold.

#### Scenario: An include
- **WHEN** a module file holds `'$INCLUDE: 'old.bi'`
- **THEN** the compile fails at that line with an error that says a module cannot include a file yet

#### Scenario: A label at the top level
- **WHEN** a module holds `start:` at its top level
- **THEN** the compile fails at that label with the error of this requirement

#### Scenario: A label in a procedure
- **WHEN** a module's SUB holds a label and a `GOTO` to it
- **THEN** the module compiles

#### Scenario: An error handler
- **WHEN** a module's SUB holds `ON ERROR GOTO handler`
- **THEN** the compile fails at that statement with the error of this requirement, which names `TRY`

#### Scenario: A console metacommand
- **WHEN** a module file holds `$CONSOLE:ONLY`
- **THEN** the compile fails at that line with an error that says the main file sets the program's console

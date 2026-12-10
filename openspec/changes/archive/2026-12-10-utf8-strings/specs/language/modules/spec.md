# Spec Delta

## MODIFIED Requirements

### Requirement: Finding the module's file
`IMPORT Words` with no file named SHALL look for a file named `words.bas`, letter case ignored, first in the
importing file's folder, then in the folder of the project's settings file, then among the standard modules.
A path after `FROM` SHALL be read from the importing file's folder. The file found SHALL start with `MODULE`
and the imported name, letter case ignored.

#### Scenario: Beside the importing file
- **WHEN** `main.bas` holds `IMPORT Words`, and `Words.BAS` stands beside it
- **THEN** the program imports that file

#### Scenario: In the project's folder
- **WHEN** `src\main.bas` holds `IMPORT Words`, no `words.bas` stands in `src\`, and the project's
  `qb64rust.toml` has a `words.bas` beside it
- **THEN** the program imports the project's file

#### Scenario: A named file
- **WHEN** `main.bas` holds `IMPORT Words FROM "lib/words.bas"`
- **THEN** the program imports `lib\words.bas` from `main.bas`'s folder

#### Scenario: Not found
- **WHEN** `main.bas` holds `IMPORT Words` and no folder searched has the file
- **THEN** the compile fails at the `IMPORT` line with an error that names `words.bas` and each folder
  searched, and says that `Words` is no standard module

#### Scenario: Another module's name
- **WHEN** `main.bas` holds `IMPORT Words FROM "text.bas"`, and `text.bas` starts with `MODULE Text`
- **THEN** the compile fails at the `IMPORT` line with an error that says the file is module `Text`

#### Scenario: Not a module
- **WHEN** `main.bas` holds `IMPORT Words`, and `words.bas` has no `MODULE` line
- **THEN** the compile fails at the `IMPORT` line with an error that says `words.bas` is not a module

#### Scenario: Two files that match
- **WHEN** on a file system that tells letter case apart, `words.bas` and `Words.bas` both stand beside
  `main.bas`, which holds `IMPORT Words`
- **THEN** the compile fails at the `IMPORT` line with an error that names both files

#### Scenario: A standard module
- **WHEN** `main.bas` holds `IMPORT Text`, and no `text.bas` stands beside it or in the project's folder
- **THEN** the program imports the standard module `Text`

#### Scenario: The project's own file wins
- **WHEN** `main.bas` holds `IMPORT Text`, and a `text.bas` that starts with `MODULE Text` stands beside it
- **THEN** the program imports that file, not the standard module

## ADDED Requirements

### Requirement: A standard module
A standard module SHALL be a module that ships inside the compiler and needs no file or folder on the
user's machine. It SHALL be a module file as any other: the rules of this spec hold for it, and it turns
on the extensions it uses in its own lines. A message that names it SHALL show it as
`internal\support\modules\` and its file name. The standard modules in this release SHALL be `Text`.

#### Scenario: Imported by a module
- **WHEN** module `Words` holds `IMPORT Text` and exports a FUNCTION that calls `Text.Count`, and a program
  imports `Words`
- **THEN** the program builds, and `Text` is not a name of the program's main file

#### Scenario: Under an alias
- **WHEN** a program holds `IMPORT Text AS T` and `PRINT T.Count("ab")`
- **THEN** it prints ` 2`

#### Scenario: In a project with every extension off
- **WHEN** a main file holds only `$EXTENSIONS:MODULES`, `IMPORT Text` and `PRINT Text.Count("ab")`, with no
  settings file
- **THEN** it prints ` 2`: the standard module's own lines turn on what it uses

#### Scenario: Without a compiler folder
- **WHEN** a program that imports `Text` is checked with `qb64rust -z` from a folder that holds only the
  program
- **THEN** the check passes

### Requirement: An error in a standard module
An error that a standard module's statement raises SHALL be raised at the statement that called it, with
that statement's line, as a built-in's error is. A module of the program SHALL keep its own lines.

#### Scenario: An error at the caller's line
- **WHEN** a program has `ON ERROR GOTO handler`, its line 9 holds `PRINT Text.Char$(-1)`, and the
  handler prints `ERR` and `_ERRORLINE` and does `RESUME NEXT`
- **THEN** it prints ` 5  9`, and goes on with line 10

### Requirement: A standard module in the other builds
A standard module's code SHALL be the compiler's in the other builds, as a built-in's is. A coverage build
SHALL count none of its statements, a value-trace build SHALL record none of its values, and a call-trace
build SHALL push no frame for its procedures. No record SHALL name its file. A debug build's symbol file SHALL
list none of its procedures, so the debug adapter steps over a call of one.

#### Scenario: Coverage of a program that imports Text
- **WHEN** a program that calls `Text.Count` is built with `--coverage` and run
- **THEN** its record names only the program's own files, and `tools\coverage\coverage.py` reports it

#### Scenario: The symbol file
- **WHEN** a program with one FUNCTION of its own that calls `Text.Left$` is built with `--debug`
- **THEN** the procedures of its symbol file are that FUNCTION alone

### Requirement: A module's procedure with a built-in's name
A SUB or FUNCTION that a module exports MAY have the name of a built-in whose name does not start with `_`,
as `FUNCTION Left$`. Another file SHALL call it only with the module's name or alias and a dot, as
`Text.Left$`. In the module itself the name alone SHALL stay the built-in. Naming it in an
`IMPORT … FROM` list SHALL be a compile error that says to call it with the module's name. A procedure
the module does not export SHALL NOT have such a name, as in any other file.

#### Scenario: Called with the module's name
- **WHEN** module `Words` exports `FUNCTION Left$ (s AS STRING, n AS LONG)`, whose body is
  `Left$ = "<" + LEFT$(s, n) + ">"`, and a program holds `PRINT Words.Left$("abc", 2); LEFT$("abc", 1)`
- **THEN** it prints `<ab>a`: the module's own `LEFT$` and the program's are the built-in

#### Scenario: Imported bare
- **WHEN** a program holds `IMPORT Left FROM Words`, with `Words` as above
- **THEN** the compile fails at `Left` with an error that says it is called only as `Words.Left`

#### Scenario: Not exported
- **WHEN** module `Words` defines `FUNCTION Mid$ (s AS STRING)` and does not export `Mid`
- **THEN** the compile fails at the FUNCTION line with the error of a procedure named like a built-in

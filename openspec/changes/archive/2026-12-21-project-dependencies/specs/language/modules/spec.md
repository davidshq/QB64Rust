## MODIFIED Requirements

### Requirement: Finding the module's file
`IMPORT Words` with no file named SHALL look for a file named `words.bas`, letter case ignored, first in the
importing file's folder, then in the folder of the project's settings file, then at the top of each of the
project's dependencies' folders (spec `compiler/dependencies`), then among the standard modules. Two dependencies
that both hold the file SHALL be an error. A path after `FROM` SHALL be read from the importing file's folder;
when no file is there and its first part names a dependency, the rest SHALL be read from that dependency's folder.
The file found SHALL start with `MODULE` and the imported name, letter case ignored.

#### Scenario: Beside the importing file
- **WHEN** `main.bas` holds `IMPORT Words`, and `Words.BAS` stands beside it
- **THEN** the program imports that file

#### Scenario: In the project's folder
- **WHEN** `src\main.bas` holds `IMPORT Words`, no `words.bas` stands in `src\`, and the project's
  `qb64rust.toml` has a `words.bas` beside it
- **THEN** the program imports the project's file

#### Scenario: In a dependency
- **WHEN** `main.bas` holds `IMPORT Words`, neither its folder nor the project's holds `words.bas`, and the
  project's dependency `wordlib` holds `words.bas` at the top of its folder
- **THEN** the program imports the dependency's file

#### Scenario: Two dependencies hold the module
- **WHEN** `main.bas` holds `IMPORT Words`, and both dependencies `a` and `b` hold `words.bas` at the top of
  their folders
- **THEN** the compile fails at the `IMPORT` line with an error that names both files

#### Scenario: A named file in a dependency
- **WHEN** `main.bas` holds `IMPORT Words FROM "wordlib/src/words.bas"`, no `wordlib` folder stands beside
  `main.bas`, and the project names the dependency `wordlib`
- **THEN** the program imports `src\words.bas` of the dependency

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

#### Scenario: A newer standard module from a dependency
- **WHEN** `main.bas` holds `IMPORT Text`, and the project's dependency `text` holds `text.bas`, which starts
  with `MODULE Text`, at the top of its folder
- **THEN** the program imports the dependency's file, not the standard module

## MODIFIED Requirements

### Requirement: Included files
When the parser meets `$INCLUDE`, the server SHALL look the file up as the compiler does (the including file's
folder, then the project's dependency the name starts with, then the include root from the initialization
options, never the workspace folder) and SHALL use the open
document's current text when the file is open in the editor, the file on disk otherwise. The client SHALL give as
the include root `qb64rust.includeRoot` when it is set, else the folder of QB64pe when it is found, else the
folder of the `qb64rust` binary, the same root a build with `qb64rust` is given. `$USELIBRARY` and `IMPORT` SHALL
look in the project's dependencies as the compiler does (spec `compiler/dependencies`), and the server SHALL NOT
fetch a dependency.

#### Scenario: Unsaved include
- **WHEN** `lib.bi` is open with an unsaved syntax error and the main file that includes it is edited
- **THEN** the main program's parse reports the error under `lib.bi`'s uri

#### Scenario: Include edited reparses the includer
- **WHEN** `lib.bi` is edited while `main.bas`, which includes it, is also open
- **THEN** `main.bas`'s program is parsed again and its diagnostics updated

#### Scenario: Include from QB64pe's folder
- **WHEN** `qb64rust.includeRoot` is empty, QB64pe is found in folder `Q`, and a program includes a file that
  is not next to it but exists under `Q`
- **THEN** the server reads the file under `Q`, as a build with `qb64rust` would

#### Scenario: Include from a dependency
- **WHEN** the project's dependency `toolbox64` is fetched, and `main.bas` includes
  `'$INCLUDE:'toolbox64/DS/HashTable.bi'`
- **THEN** the server parses the dependency's file and reports no error at the include

#### Scenario: A dependency not fetched
- **WHEN** the project's git dependency `toolbox64` is not fetched, and `main.bas` includes
  `'$INCLUDE:'toolbox64/DS/HashTable.bi'`
- **THEN** the server reports the compiler's error at the include, which says to run `qb64rust fetch`

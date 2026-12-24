## MODIFIED Requirements

### Requirement: A file that hides a standard module
An `IMPORT` with no file named that finds a file of the user's with the name of a standard module SHALL get
the warning `hides-standard-module` at the imported name. It SHALL name the file found and say that the
standard module of that name is not used. A file found in one of the project's dependencies SHALL get no such
warning: a dependency that holds a standard module's name is a version of it that the project chose.

#### Scenario: A project's own text.bas
- **WHEN** `main.bas` holds `IMPORT Text`, and `text.bas` stands beside it
- **THEN** `qb64rust -w main.bas` gives one `hides-standard-module` warning at `Text`, which names `text.bas`

#### Scenario: In a module
- **WHEN** `main.bas` holds `IMPORT Words`, `words.bas` holds `IMPORT Text`, and `text.bas` stands beside them
- **THEN** `qb64rust -w main.bas` gives one `hides-standard-module` warning, at `Text` in `words.bas`

#### Scenario: A named file
- **WHEN** `main.bas` holds `IMPORT Text FROM "lib/text.bas"`
- **THEN** no `hides-standard-module` warning is given

#### Scenario: A module from a dependency
- **WHEN** `main.bas` holds `IMPORT Text`, and the file found is `text.bas` at the top of the project's
  dependency `text`
- **THEN** no `hides-standard-module` warning is given

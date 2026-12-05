## ADDED Requirements

### Requirement: Edition of a new project
`init` SHALL take `--edition next|qb64pe`, an option only and never a question. Its default SHALL be `next` for a
new project and `qb64pe` in a folder with a `.bas` file. With `next`, the file SHALL hold `edition = "next"` under
`[project]` (spec `compiler/editions`). With `qb64pe`, the file SHALL hold that line as a comment that names the
editions. Another value SHALL be an error with status 1, and nothing SHALL be written.

#### Scenario: An empty folder
- **WHEN** `qb64rust init --yes` runs in an empty folder
- **THEN** `qb64rust.toml` has `edition = "next"` under `[project]`, and no `[fixes]` or `[extensions]` table that
  is not a comment

#### Scenario: An existing program
- **WHEN** `qb64rust init --yes` runs in a folder with `game.bas`
- **THEN** the file has the `edition` line only as a comment, and `game.bas` builds to the same program as before

#### Scenario: The next edition for an existing program
- **WHEN** `qb64rust init --yes --edition next` runs in a folder with `game.bas`
- **THEN** the file has `edition = "next"` under `[project]`

#### Scenario: A bad value
- **WHEN** `qb64rust init --yes --edition 2027` runs
- **THEN** the exit status is 1, the message names `next` and `qb64pe`, and no file is written

## MODIFIED Requirements

### Requirement: Questions
When its input and output are both a terminal and `--yes` is not given, `init` SHALL ask about the main file, the
output folder, the data files and, for a new project, VS Code, each only when no option gave it and it applies to
the folder. An empty line or the end of the input SHALL take the default, and an answer that is not a choice SHALL
be asked again. The keyword case, the edition, the fixes and the extensions SHALL be options only. With `--yes`, or without a terminal, it SHALL ask nothing.

#### Scenario: Every default
- **WHEN** the user presses Enter at each question
- **THEN** the file written is the one `qb64rust init --yes` writes

#### Scenario: Not a terminal
- **WHEN** `qb64rust init` runs with its input redirected from a file, without `--yes`
- **THEN** it asks nothing, reads nothing from its input, and writes the file of the defaults

#### Scenario: An option answers a question
- **WHEN** `qb64rust init --output build` runs in a terminal
- **THEN** it does not ask where the program goes

### Requirement: A program that exists and a new project
In a folder with a `.bas` file the edition SHALL default to `qb64pe`, the fixes to off and no encoding SHALL be
set, so that the program behaves as before. In a folder with none, `init` SHALL start a new project: it SHALL also
write `main.bas` (one `PRINT` line, UTF-8) and, unless `--vscode off` is given or the question is answered no,
`.vscode/settings.json` (which sets `files.encoding` to `utf8` for the `qb64rust` language). The edition SHALL
default to `next`, which sets the fixes on and the encoding UTF-8, so the file SHALL set neither by itself. If
either of those two files would be written and exists, nothing SHALL be written.

#### Scenario: An existing program
- **WHEN** `qb64rust init --yes` runs in a folder with `game.bas`
- **THEN** the file sets no edition, no fix and no `encoding`, and `game.bas` builds to the same program as before

#### Scenario: An empty folder
- **WHEN** `qb64rust init --yes` runs in an empty folder
- **THEN** the folder holds `main.bas`, `.vscode/settings.json` and a `qb64rust.toml` with `edition = "next"`
  under `[project]`, the same settings "QB64: New Project" writes

#### Scenario: A new project for another editor
- **WHEN** `qb64rust init --yes --vscode off` runs in an empty folder
- **THEN** the folder holds `main.bas` and `qb64rust.toml`, and no `.vscode` folder

#### Scenario: VS Code for a program that exists
- **WHEN** `qb64rust init --yes --vscode on` runs in a folder with `game.bas`
- **THEN** the exit status is 1, the message says `--vscode on` is only for a new project, and no file is written

#### Scenario: The fixes turned on for an existing program
- **WHEN** `qb64rust init --yes --fixes on` runs in a folder with `game.bas`
- **THEN** the file has `all = true` under `[fixes]`

#### Scenario: The fixes turned off for a new project
- **WHEN** `qb64rust init --yes --fixes off` runs in an empty folder
- **THEN** the file has `edition = "next"` under `[project]` and `all = false` under `[fixes]`

### Requirement: Extensions of a new project
`init` SHALL take `--extensions on|off`, an option only and never a question. Its default SHALL be the one the
edition gives: on for the edition `next`, off for `qb64pe`. When the option matches the edition, the file SHALL
hold the line `qb64rust = true` under `[extensions]` only as a comment and say that `qb64rust --list-extensions`
names the extensions. When it differs, the file SHALL set `qb64rust` to the option's value (spec
`compiler/extensions`). The line of `--plan` SHALL hold `extensions`, the default of the option.

#### Scenario: An empty folder
- **WHEN** `qb64rust init --yes` runs in an empty folder
- **THEN** `qb64rust.toml` has the `[extensions]` line only as a comment, and an `ENUM` block typed into
  `main.bas` compiles with no `$EXTENSIONS` line

#### Scenario: An existing program
- **WHEN** `qb64rust init --yes` runs in a folder with `game.bas`, which holds `enum = 3`
- **THEN** the file turns no extension on, and `game.bas` builds to the same program as before

#### Scenario: Turned off for a new project
- **WHEN** `qb64rust init --yes --extensions off` runs in an empty folder
- **THEN** the file has `qb64rust = false` under `[extensions]`

#### Scenario: A bad value
- **WHEN** `qb64rust init --yes --extensions yes` runs
- **THEN** the exit status is 1, the message says the value is `on` or `off`, and no file is written

### Requirement: The plan of a folder
`qb64rust init [<folder>] --plan` SHALL print one line of JSON and write nothing: `folder`, `settings` (the
folder's settings file, or null), `above` (a settings file above, or null), `new_project`, `programs` (its `.bas`
files), `data_files` (the data files offered), `git`, `main` (the default main file, or null), `edition` (the
default edition), and `fixes` (the default of the fixes). It SHALL take `--output`, since the data files offered
depend on it. It is how the extension learns what to ask.

#### Scenario: A folder with a program
- **WHEN** `qb64rust init --plan` runs in a folder with `game.bas` and `GAME.CFG`
- **THEN** the line names `game.bas` as the only program, `GAME.CFG` as a data file and `qb64pe` as the edition,
  and no file is written

#### Scenario: An empty folder
- **WHEN** `qb64rust init --plan` runs in an empty folder
- **THEN** the line holds `"edition":"next"`

#### Scenario: A settings file is there
- **WHEN** the folder holds a `qb64rust.toml`
- **THEN** the line says so, and the exit status is 0

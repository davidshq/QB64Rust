# editor/build-run Specification

## Purpose
Lets the user compile and run the current QB64 program from VS Code with the installed QB64pe compiler, as F5 /
F11 did in the old IDE.

## Requirements

### Requirement: Compiler discovery
The extension SHALL locate QB64pe from the setting `qb64rust.compilerPath` if set, otherwise from `qb64pe` on
`PATH`, the `qb64rust` binary as spec `editor/packaging` says, and the C++ toolchain as spec `editor/packaging`
("Toolchain offer") says. It SHALL show a language status item for `qb64rust` files (in the status bar's language
indicator) that says which compiler builds and whether its needs are met: for `qb64rust`, the binary and the
toolchain; for QB64pe, QB64pe. QB64pe is needed only for a build by QB64pe and for its fallbacks.

#### Scenario: Setting wins
- **WHEN** `qb64rust.compilerPath` points to an existing `qb64pe.exe` and another `qb64pe` is on `PATH`
- **THEN** the configured path is used

#### Scenario: Not found
- **WHEN** `qb64rust.buildWith` is `qb64pe`, no setting is configured and `qb64pe` is not on `PATH`
- **THEN** the language status shows the compiler as missing (error severity), and build and run commands show an
  error message with a button that opens the `qb64rust.compilerPath` setting

#### Scenario: No QB64pe, qb64rust builds
- **WHEN** QB64pe is not found, the `qb64rust` binary is found, `qb64rust.buildWith` is `auto`, and the toolchain
  is found
- **THEN** the language status says that `qb64rust` builds, at information severity, and Build works

#### Scenario: No toolchain yet
- **WHEN** QB64pe is not found, the `qb64rust` binary is found, and no toolchain is found
- **THEN** the language status says the C++ toolchain is not installed, with an action that offers it

#### Scenario: Setting changed
- **WHEN** the user changes `qb64rust.compilerPath` or `qb64rust.toolchainPath`
- **THEN** discovery runs again without reloading the window

#### Scenario: Status names the building compiler
- **WHEN** QB64pe and the `qb64rust` binary are both found and `qb64rust.buildWith` is `auto`
- **THEN** the language status says that `qb64rust` builds

### Requirement: Build command
The command `qb64rust.build` SHALL save the active document and compile it to an executable (same base name),
showing compiler output in an output channel named "QB64". A build with `qb64rust` SHALL pass no `-o`, so the
program goes into the output folder (spec `compiler/cli`, "The output folder"); a build with QB64pe SHALL write
it next to the source. It SHALL build with `qb64rust`
when `qb64rust.buildWith` is `qb64rust`, or `auto` and the binary is found, with the toolchain found (or offered,
when there is none), QB64pe's folder as the include root when QB64pe is found, and SHALL build with QB64pe
otherwise.

#### Scenario: Successful build
- **WHEN** the user runs Build with `qb64rust` on a saved `hello.bas` without errors
- **THEN** `build/hello.exe` (Windows) or `build/hello` (other platforms) exists in `hello.bas`'s folder and a
  success message is shown

#### Scenario: Build with a copy list
- **WHEN** `qb64rust.toml` beside `game.bas` has `[build]` and `copy = ["GAME.CFG"]`, and the user runs Build
  on `game.bas` with `qb64rust`
- **THEN** `build/game.exe` and `build/GAME.CFG` exist

#### Scenario: Built by QB64pe
- **WHEN** the user builds `game.bas` with QB64pe
- **THEN** `game.exe` is written next to `game.bas`, since QB64pe does not read the settings file

#### Scenario: Built by qb64rust
- **WHEN** `qb64rust.buildWith` is `auto`, the `qb64rust` binary and a toolchain are found, and the user runs
  Build on a correct program
- **THEN** the output channel shows the `qb64rust` command line, and the executable is produced by it

#### Scenario: Built by qb64rust without QB64pe
- **WHEN** QB64pe is not found, the toolchain is installed, and the user runs Build on a correct program
- **THEN** the executable is produced by `qb64rust` with the installed toolchain

#### Scenario: Build offers the toolchain
- **WHEN** a build by `qb64rust` finds no toolchain
- **THEN** the toolchain is offered (spec `editor/packaging`, "Toolchain offer"); the build goes on only after it
  is installed, and is cancelled with a message when the user declines

#### Scenario: Failed build
- **WHEN** the program has a BASIC-level error
- **THEN** no run happens, the error appears in Problems at the reported file and line, and the output channel
  holds the full compiler output

#### Scenario: Failed build with qb64rust
- **WHEN** a build with `qb64rust` fails because line 3, column 5 of an included `lib.bi` has an error
- **THEN** Problems shows the error under `lib.bi` at line 3, column 5, with source `qb64rust`, and it is removed
  when that document is edited

#### Scenario: Only unsupported forms
- **WHEN** a build with `qb64rust` under `auto` fails, every error is marked "not supported yet", and QB64pe is
  found
- **THEN** the failure message offers "Build with QB64pe", which builds that program once with QB64pe without
  changing `qb64rust.buildWith`

#### Scenario: qb64pe chosen
- **WHEN** `qb64rust.buildWith` is `qb64pe`
- **THEN** Build calls QB64pe as before, whether or not the `qb64rust` binary is found

#### Scenario: qb64rust chosen but missing
- **WHEN** `qb64rust.buildWith` is `qb64rust` and no `qb64rust` binary is found
- **THEN** Build shows an error that names `qb64rust.path` and does not fall back to QB64pe

#### Scenario: Untitled document
- **WHEN** the active document has never been saved
- **THEN** the user is asked to save it first and the build does not start until it has a file path

### Requirement: Run commands
The command `qb64rust.run` SHALL run the existing executable for the active document in an integrated terminal.
With `qb64rust` the executable and the working directory SHALL be `exe` and `run_in` of `qb64rust --print-paths`
(spec `compiler/cli`, "The paths of a program"), unless the executable next to the source is newer, as after
"Build with QB64pe"; then it SHALL run that one in the source folder. With QB64pe they SHALL be the executable next
to the source and the source folder. `qb64rust.buildAndRun` SHALL build and, only if the build succeeds, run.

#### Scenario: Build and run
- **WHEN** the user runs Build and Run on a correct program
- **THEN** the program starts in a terminal named "QB64" after the build finishes

#### Scenario: Run in the source folder
- **WHEN** `game.bas` has no settings file, `game.exe` exists beside it, and the user runs Run on `game.bas`
- **THEN** `game.exe` starts with `game.bas`'s folder as its working folder, so it finds the data files beside
  `game.bas`

#### Scenario: Run in the output folder
- **WHEN** the settings file has `copy = ["GAME.CFG"]`, `build/game.exe` exists, and the user runs Run on
  `game.bas`
- **THEN** `build/game.exe` starts with `build` as its working folder, so a file it writes by name alone stays in
  `build`

#### Scenario: Run after a build with QB64pe
- **WHEN** the settings file has `copy = ["GAME.CFG"]`, `build/game.exe` exists from a build with `qb64rust`, the
  user then accepts "Build with QB64pe", and runs Run on `game.bas`
- **THEN** the newer `game.exe` next to the source starts, in the source folder

#### Scenario: Run without executable
- **WHEN** the user runs Run and no executable exists for the document
- **THEN** an error message offers to build first

#### Scenario: Program arguments
- **WHEN** `qb64rust.runArguments` is set to `a b`
- **THEN** the program is started with arguments `a b` (visible to it as `COMMAND$`)

#### Scenario: A console window of its own
- **WHEN** `qb64rust.run.terminal` is `external` and the user runs Run
- **THEN** the program starts in a window of its own: on Windows through `cmd /c start`, on Linux in the terminal
  `terminal.external.linuxExec` names (`x-terminal-emulator` when it is empty), with `-e`

#### Scenario: The runtime's log
- **WHEN** `qb64rust.run.logLevel` is `information`, `qb64rust.run.logHandlers` is `["file"]`, and the user runs Run
  or the run task
- **THEN** the program starts with `QB64PE_LOG_LEVEL=information`, `QB64PE_LOG_SCOPES=qb64`,
  `QB64PE_LOG_HANDLERS=file` and `QB64PE_LOG_FILE_PATH=qb64pe-log.txt`, as the QB64pe IDE sets them; with the level
  `none` the extension adds none of the four

### Requirement: Build settings
The settings `qb64rust.build.optimize`, `qb64rust.build.licenseFile` and `qb64rust.build.extraLinkerFlags` SHALL be
passed to a build by either compiler as `-f:OptimizeCppProgram=true`, `-f:GenerateLicenseFile=true` and
`-f:ExtraLinkerFlags=<value>`; a setting at its default SHALL pass nothing. A build task SHALL pass the same.
`qb64rust test` and Run in Browser SHALL pass none of them. With `qb64rust.build.outputFolder` set to `source`, a build with
`qb64rust` SHALL pass `-o` with the executable next to the source, and Run SHALL run that one in the source folder.

#### Scenario: License file
- **WHEN** `qb64rust.build.licenseFile` is on and the user builds `game.bas`
- **THEN** the build's command line has `-f:GenerateLicenseFile=true` and `game.exe.license.txt` is written beside
  the executable

#### Scenario: Next to the source
- **WHEN** `qb64rust.build.outputFolder` is `source` and the user builds `game.bas` with `qb64rust`
- **THEN** `game.exe` is written beside `game.bas`, not in `build`

### Requirement: Tasks
The extension SHALL provide tasks of type `qb64rust` with actions `build` and `run` for the active or a given file,
so that users can bind them in `tasks.json`. The `build` task SHALL use the compiler and the command line that
the Build command would use for that file.

#### Scenario: Build task
- **WHEN** the user runs the task "qb64rust: build" from the task list
- **THEN** the active file is compiled as by the Build command

#### Scenario: Build task with qb64rust
- **WHEN** Build would use `qb64rust` and the user runs the task "qb64rust: build"
- **THEN** the task's terminal runs `qb64rust` with the same arguments as the Build command

### Requirement: Included file
When the language server names another file as the program of the document that Build, Run, Build and Run, Debug
or a task without `file` acts on (spec `editor/language-server`, "Program notification"), the action SHALL act on
that program's main file instead. Build SHALL save the document first, then the main file. When the server names
no program, or does not run, the action SHALL act on the document itself.

#### Scenario: Build from an include file
- **WHEN** `turn.bm` is the active editor and the server names `CWSTRAT.BAS` as its program
- **THEN** Build saves `turn.bm`, then builds `CWSTRAT.BAS` to `build/CWSTRAT.exe` with `qb64rust` (to
  `CWSTRAT.exe` beside it with QB64pe), and the build task does the same

#### Scenario: Debug from an include file
- **WHEN** `turn.bm` is the active editor, its program is `CWSTRAT.BAS`, and the user presses F5 with no
  `launch.json`
- **THEN** `CWSTRAT.BAS` is built with `--debug` and debugged, with `CWSTRAT.BAS`'s folder as `cwd` (its program has no `copy` list)

#### Scenario: No program found
- **WHEN** `lib.bm` is the active editor and the server names no program for it
- **THEN** Build builds `lib.bm` itself, as before

### Requirement: Workspace trust
Build, run and their tasks SHALL be unavailable in untrusted workspaces. Checking and formatting run the
compiler only in `-z`/`-y` modes, which generate files but do not execute the program; they SHALL also be
unavailable in untrusted workspaces because the compiler path itself comes from workspace settings.

#### Scenario: Untrusted folder
- **WHEN** the workspace is not trusted and the user runs Build
- **THEN** a message explains that building requires a trusted workspace and nothing is executed

### Requirement: Run in browser
The command "QB64: Run in Browser" (`qb64rust.runInBrowser`) SHALL build the active document with `qb64rust`
for the wasm target and, only if the build succeeds and wrote a page, serve the page's folder with `qb64rust
serve` in a terminal named "QB64 Web" and open the address it prints in the user's browser. The build's
errors SHALL be shown as a build's are. The command SHALL be unavailable in untrusted workspaces, as builds
are.

#### Scenario: A window program
- **WHEN** the user runs the command on a correct window program with the Emscripten SDK found
- **THEN** the browser opens the page and the program runs in it

#### Scenario: A second run
- **WHEN** the user changes the program and runs the command again while the first server still runs
- **THEN** the game is built again, the old server is stopped, and the browser opens the same address, so the
  saved games of the first run are found

#### Scenario: A console program
- **WHEN** the user runs the command on a `$CONSOLE:ONLY` program
- **THEN** nothing is served, and a message says that such a program has no page and runs under Node

#### Scenario: A build error
- **WHEN** the program uses `SHELL`, which the wasm target does not have
- **THEN** the error is in the Problems view at its line, and nothing is served

#### Scenario: Built with QB64pe
- **WHEN** `qb64rust.compiler` is `qb64pe`
- **THEN** the command says that the browser build needs `qb64rust`, and nothing runs

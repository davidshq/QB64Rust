# compiler/cli Specification

## Purpose
The `qb64rust` command line: compatible with the parts of qb64pe's command line that the corpus runner and the
M1 extension use, plus options for inspecting each compiler stage.

## Requirements

### Requirement: qb64pe-compatible compile
`qb64rust [-x] [-q] [-m] [-w] [-f:<setting>=<value>]... <file.bas> [-o <exe>]` SHALL compile the file to the
executable (default: the source name with `.exe` on Windows and with no extension on Linux, as `qb64pe` names it
on each, in the output folder: requirement "The output folder"). `-x`, `-q`, `-m` and `-w` SHALL be accepted; `-c` SHALL be accepted as another
name for `-x`, since there is no IDE window to build in. `-s` and `-s:<setting>[=<value>]`, `qb64pe`'s stored
settings, SHALL be an error that names `-f:<setting>=<value>`. `-e` SHALL check the program as if it began with
`OPTION _EXPLICIT`, as `qb64pe -e` does: its included files too, `_EXPLICIT_` and `_EXPLICITARRAY_` set from the
first round, an `OPTION _EXPLICIT` of the program's own no error, and the same with `-z` and `-y`. `-p` SHALL first
remove the copy of libqb's `build` folder, with every folder of objects in it, and the objects that an earlier
version of the compiler wrote under the copy's `internal/c`, holding each folder's lock alone while it removes
that folder, as `qb64pe -p` runs libqb's `make clean`; then the rest of the command line SHALL run, and `-p` with
no input file SHALL end there with exit status 0. `-p` SHALL refuse a QB64pe folder (one with
`source/qb64pe.bas`, such as the reference clone), removing nothing;
`-q` SHALL suppress progress output. `-f:OptimizeCppProgram=true|false` SHALL build the C++ with or without
optimisation as `qb64pe` does; `-f:ExtraLinkerFlags=<value>` SHALL add the value to the end of the link command as
`qb64pe` does; `-f:StripDebugSymbols=true|false` SHALL strip or not strip the executable's symbols as `qb64pe`
does (true, the default, strips; any other value is an error as for the other boolean settings);
`-f:GenerateLicenseFile=true|false` SHALL, when true, write the licence file `<exe>.license.txt` beside the
executable as `qb64pe` does, naming the licences of the parts of libqb the program links; the layout settings of
spec `compiler/format` SHALL be checked as `-y` checks them and SHALL NOT change the build, as with `qb64pe`; any
other setting SHALL be an error "setting not supported yet". Exit status SHALL be 0 when the executable was built
and 1 otherwise; on failure of a build no executable SHALL be left at the output path.

#### Scenario: Runner's compile line
- **WHEN** the corpus runner runs `qb64rust -q -m -x <prog>.bas -o <prog>.exe` on a slice program
- **THEN** `<prog>.exe` exists and the exit status is 0

#### Scenario: qb64pe's -c and -s
- **WHEN** `qb64rust -c p.bas` runs on a program that compiles
- **THEN** it builds `p.exe` as `qb64rust -x p.bas` does
- **WHEN** `qb64rust -s:debuginfo=true p.bas` runs
- **THEN** the exit status is 1, nothing is built, and the message names `-f:<setting>=<value>`

#### Scenario: qb64pe's -e
- **WHEN** `qb64rust -e -z p.bas` runs on a program whose line 1 is `x = 1`, with no `DIM`
- **THEN** the exit status is 1 and the error at `p.bas:1:1` is that `x` is not declared, with the note
  "QB64pe: Variable 'x' (SINGLE) not defined"
- **WHEN** the same program is compiled without `-e`
- **THEN** the exit status is 0

#### Scenario: qb64pe's -p
- **WHEN** `qb64rust -p --libqb-root <copy>` runs on a copy with two folders of objects in its `build` folder,
  and `.o`, `.a` and `.tmp` files under `internal/c` from an earlier version
- **THEN** the copy's `build` folder and those files are gone, its sources stay, and the exit status is 0
- **WHEN** `qb64rust -p -z p.bas` runs
- **THEN** the objects are removed and then `p.bas` is compiled as without `-p`
- **WHEN** `qb64rust -p --libqb-root <qb64pe>` runs on a folder with `source/qb64pe.bas`
- **THEN** the exit status is 1, the message says it is a QB64pe folder, and nothing is removed

#### Scenario: Program with an error
- **WHEN** the source has an error
- **THEN** the exit status is 1, the diagnostics are printed, and `<prog>.exe` does not exist

#### Scenario: Compile suite's settings
- **WHEN** the upstream compile suite runs `qb64rust -f:OptimizeCppProgram=true -f:StripDebugSymbols=false -q -m -x
  <prog>.bas -o <exe>` on a program in `tests/upstream/pass.list`
- **THEN** the executable is built unstripped, prints what it printed before, and the exit status is 0

#### Scenario: Unstripped on request
- **WHEN** a program is built with `-f:StripDebugSymbols=false` and once without the setting
- **THEN** the first executable keeps its local symbols (`nm` lists symbols of type `t`) and the second has none;
  both keep their global ones, as the `Makefile`'s `objcopy --strip-unneeded` leaves them (measured at task 1.3)

#### Scenario: Unknown setting
- **WHEN** `-f:MaxCompilerProcesses=2` is given
- **THEN** the exit status is 1 with the message that the setting is not supported yet, and no executable exists

#### Scenario: A layout setting in a build
- **WHEN** a program is built with `-f:AutoIndent=false`
- **THEN** the executable is built as without the setting, and the exit status is 0

#### Scenario: The licence file
- **WHEN** `-f:GenerateLicenseFile=true` is given for a program that names `_INFLATE$`
- **THEN** `<exe>.license.txt` exists and equals, but for line ends, the file the old compiler writes for it

#### Scenario: No licence file unless asked
- **WHEN** a program is built without the setting, or with `-f:GenerateLicenseFile=false`
- **THEN** no `<exe>.license.txt` is written, and one an earlier build left at that path stays, as with the old
  compiler

#### Scenario: An extra source file on the link line
- **WHEN** `-f:ExtraLinkerFlags=<path>/screen_state.cpp` is given and the program runs with `QB64_SCREEN_STATE`
  naming a file
- **THEN** the executable is built with that file linked in, and the run writes the state file

#### Scenario: The extra file changes
- **WHEN** a build cache is in use and the file named by `-f:ExtraLinkerFlags` has changed since the cached build
- **THEN** the program is built again

#### Scenario: Default name on Linux
- **WHEN** `qb64rust -x game.bas` runs on Linux with no `-o`
- **THEN** the executable is `build/game`, with its execute permission set

### Requirement: Diagnostics output
Each diagnostic SHALL be printed to stdout as `<file>:<line>:<column>: error: <message>`, with the file as given
on the command line and a 1-based byte column; a diagnostic marked "not supported yet" SHALL be printed as
`<file>:<line>:<column>: error: not supported yet: <message>`. An error not so marked whose wording by the old
compiler is in the table made from recorded output SHALL be followed by `<file>:<line>:<column>: note: QB64pe:
<that wording>`, the names and numbers of this error filled in. A summary line with the error count SHALL follow,
saying how many of the errors are marked. A warning SHALL be printed as `<file>:<line>:<column>: warning:
<message>` only when `-w` is given, as `qb64pe` prints its warnings; warnings SHALL NOT be counted in the summary
and SHALL NOT change the exit status or stop the executable from being built.

#### Scenario: Unknown statement
- **WHEN** line 3 of `p.bas` begins at column 1 with an unsupported keyword
- **THEN** the output contains a line starting `p.bas:3:1: error: not supported yet:`

#### Scenario: The old compiler's wording
- **WHEN** line 9 of `p.bas` is `m = _MEM()`
- **THEN** the error `p.bas:9:5: error: `_MEM` with empty parentheses` is followed by `p.bas:9:5: note: QB64pe:
  Expected (...)`

#### Scenario: A name in the old wording
- **WHEN** `OPTION _EXPLICIT` is set and line 2 is `count = 1`
- **THEN** the note reads `QB64pe: Variable 'count' (SINGLE) not defined`, with the name the error gives

#### Scenario: A form no recording shows
- **WHEN** line 3 is `count& = 1`, and every recorded pair of that message had a name without a type suffix
- **THEN** the error has no note (the old compiler drops the suffix there, which no recording showed)

#### Scenario: Summary
- **WHEN** a program has three errors, two of them marked
- **THEN** the last line says `3 errors (2 not supported yet)`

#### Scenario: Warning shown with -w
- **WHEN** `qb64rust -w -x p.bas` compiles a program whose line 2 is `CONST c = 2 ^ 3 ^ 2`
- **THEN** the output contains a line starting `p.bas:2:` with `warning:`, the exit status is 0, and the
  executable exists

#### Scenario: Warning hidden without -w
- **WHEN** the same program is compiled with `qb64rust -q -m -x p.bas`
- **THEN** no warning is printed and the executable exists

### Requirement: Generate C++ only
`-z` SHALL stop after writing the C++ fragments to the build folder and print the folder's path. An executable that
is there already SHALL stay as it is, also when the program has errors.

#### Scenario: -z on a slice program
- **WHEN** `qb64rust -z p.bas` is run
- **THEN** the build folder holds `main0.txt` and the other fragments, and no executable is produced

#### Scenario: -z on a program with an error, beside an earlier build
- **WHEN** `p.exe` is beside `p.bas`, line 1 of `p.bas` is `PRINT 1 +`, and `qb64rust -z p.bas` is run
- **THEN** the exit status is 1, and `p.exe` is still there

### Requirement: Check only
`--check` SHALL report every error `-z` reports, and with `-w` every warning, and SHALL write no file: no executable,
no build folder, and nothing `[build]` `copy` names. An executable that is there already SHALL stay as it is. The
exit status SHALL be 0 when the program has no errors and 1 otherwise. A program without errors prints nothing. With
`-o`, `-p`, `-y`, `-z`, `--dump`, `--report`, `--print-paths` or `--print-build-inputs` it SHALL be a usage error.

#### Scenario: A program without errors
- **WHEN** `qb64rust --check p.bas` is run on a valid program
- **THEN** nothing is printed, the exit status is 0, and the folder holds the files it held before

#### Scenario: A program with an error
- **WHEN** line 2 of `p.bas` is `PRINT 1 +`, an older `p.exe` is beside it, and `qb64rust --check p.bas` is run
- **THEN** the error at line 2 is printed, the exit status is 1, and `p.exe` is still there

### Requirement: Stage dumps
`--dump tokens|tree|typed|ir|cpp|debug-info` SHALL print the named stage's output for the file to stdout and exit
without building, with status 0 if there were no errors and 1 otherwise. `debug-info` prints the debug symbol file
(spec `compiler/debug-info`).

#### Scenario: Typed dump
- **WHEN** `qb64rust --dump typed p.bas` is run on a valid program
- **THEN** each expression node is printed with its type, and the exit status is 0

#### Scenario: Debug-info dump
- **WHEN** `qb64rust --dump debug-info p.bas` is run on a valid program
- **THEN** the debug symbol file's JSON is printed, and the exit status is 0

### Requirement: Locating the reference runtime
The QB64pe folder, relative to which `DECLARE LIBRARY` looks for files and the extra link flags name files, SHALL
be taken from `--qb64pe-root`, else from the environment variable `QB64RUST_QB64PE_ROOT`, else from `..\QB64pe`
next to the repository the binary was built from; when none of these exists, the include root takes its place,
and the build goes on. A `DECLARE LIBRARY` name that the QB64pe folder does not find SHALL be looked for again
with the include root in its place, as QB64GuiTools' and QB64Library's names are written. The C++ toolchain is
found as spec `compiler/toolchain` says. The copy of libqb SHALL be
taken from `--libqb-root`, else from the environment variable `QB64RUST_LIBQB_ROOT`, else from `libqb` in the
folder of the `qb64rust` executable, else from `libqb` in the repository the binary was built from; it is needed
only to build an executable. If the copy is needed and not found, the compiler SHALL fail with a message naming
its option and its variable. If libqb's objects must be built and the copy's folder cannot be written to, the
compiler SHALL fail with a message naming that folder and `--libqb-root`.

#### Scenario: No clone found
- **WHEN** no QB64pe folder exists at any of the three places, a toolchain is found, and a program without
  `DECLARE LIBRARY` is compiled to an executable
- **THEN** the executable is built

#### Scenario: A library without a clone
- **WHEN** no QB64pe folder exists, and a program at `p\prog.bas` compiled with `--include-root r` declares
  `DECLARE LIBRARY "lib/x"` with `r\lib\x.h` present
- **THEN** the header is found under the include root, as it would be under QB64pe's folder

#### Scenario: A library under the include root beside a clone
- **WHEN** a QB64pe folder `q` is found, and a program compiled with `--include-root r` declares
  `DECLARE LIBRARY "lib/x"` with only `r\lib\x.h` present, and `DECLARE LIBRARY "both/y"` with `q\both\y.h` and
  `r\both\y.h` present
- **THEN** `lib/x` is found under `r`, and `both/y` under `q`

#### Scenario: No copy of libqb found
- **WHEN** a program is compiled to an executable, a toolchain is found, and no copy of libqb exists at any of
  the four places
- **THEN** compilation fails with exit status 1 and a message naming `--libqb-root` and `QB64RUST_LIBQB_ROOT`

#### Scenario: libqb beside the executable
- **WHEN** `qb64rust.exe` is in a folder that also holds `libqb\internal\c\qbx.cpp`, and neither `--libqb-root`
  nor `QB64RUST_LIBQB_ROOT` is given
- **THEN** a build uses that `libqb` folder, not the repository's

#### Scenario: The option still wins
- **WHEN** `qb64rust.exe` has a `libqb` folder beside it and `--libqb-root other` names another copy
- **THEN** the build uses `other`

#### Scenario: A copy that cannot be written to
- **WHEN** a build must build libqb's objects and writing into the copy's folder fails
- **THEN** compilation fails with exit status 1 and a message naming the folder, saying libqb's objects are built
  there, and naming `--libqb-root` for a copy in a folder that can be written to

### Requirement: Internal compiler error
When the compiler panics, it SHALL print `qb64rust: internal compiler error:` with the panic message, its source
location and the input file, and SHALL exit with code 3, which no other failure uses. It SHALL NOT leave an
executable behind.

#### Scenario: Forced panic
- **WHEN** `qb64rust` runs with `QB64RUST_TEST_PANIC=1`
- **THEN** it prints a line starting with `qb64rust: internal compiler error:` and exits with code 3

### Requirement: Compiler root for included files
The compiler root, against which an included file is looked up when it is not in the including file's folder,
SHALL be the folder holding the `qb64rust` executable, unless `--include-root <dir>` names another; a relative
`<dir>` is resolved once, against the working directory at start. Included files SHALL NOT be looked up relative
to the working directory itself (the old compiler changes to its own folder at start). The same root SHALL serve
the relative names of `$EXEICON` and `$EMBED` that do not start with `./` or `.\`.

#### Scenario: Default root
- **WHEN** `qb64rust` runs without `--include-root`
- **THEN** included files not found next to the including file are looked up relative to the executable's folder

#### Scenario: An icon under the root
- **WHEN** `qb64rust --include-root r prog.bas` compiles `$EXEICON:'icons/a.ico'` and `r/icons/a.ico` is an icon
  file
- **THEN** there is no diagnostic and the executable carries that icon, whatever the working directory is

### Requirement: Language server subcommand
`qb64rust lsp` SHALL run the language server (spec `editor/language-server`) over stdin and stdout; no other
option applies to it. Every other invocation is unchanged.

#### Scenario: Subcommand
- **WHEN** `qb64rust lsp` is started with a client on its pipes
- **THEN** it answers `initialize` and exits with code 0 after `shutdown` and `exit`

#### Scenario: Not a file name
- **WHEN** `qb64rust lsp.bas` is run
- **THEN** `lsp.bas` is compiled as a file; only the exact word `lsp` as the first argument starts the server

### Requirement: Demand report
`qb64rust --report unsupported <file or folder>... [--include-root <dir>]` SHALL run the front end over every
program given (a file as given; of a folder every `.bas` file below it, in any letter case) and print what the set
still needs: a summary line with the number of programs, of those without errors, of those with only "not
supported yet" errors and of those with other errors; then one line per distinct "not supported yet" message with
the number of programs it occurs in, the number of programs in which it is the only message and no other error
occurs, and the number of times it occurs, ordered by those three numbers, largest first. The error cap of a
compile run SHALL NOT apply. A program with an `.err` file beside it SHALL be left out and counted in a line of its
own. A program with an error that is not marked SHALL be named after the table. Nothing SHALL be built. The exit
status SHALL be 0 when every input was read, whatever errors the programs hold, and 1 for an input that is neither
a file nor a folder or for any word after `--report` other than `unsupported` and `warnings`. A program whose
settings file cannot be used SHALL stop the report with that file's error and status 1, as a build reports it; it
SHALL NOT be counted without its settings. Without `--report`,
more than one input file SHALL stay an error. A program the inputs reach more than once, under whatever spelling of
its path, SHALL be counted once.

#### Scenario: A folder of programs
- **WHEN** a folder holds a program without errors, a program with one `LPRINT`, a program in a subfolder with 105
  of them, and a program with an `.err` file beside it, and `LPRINT` is not compiled yet
- **THEN** the report says 3 programs, 1 without errors, 2 with only "not supported yet" errors, 1 left out, and
  one row for `LPRINT` with 2 programs, 2 alone and 106 uses

#### Scenario: A program with another error
- **WHEN** the one program given has an error that is not marked
- **THEN** the summary counts it under "other errors", it is named after the summary, and the exit status is 0

#### Scenario: A settings file that cannot be used
- **WHEN** the `qb64rust.toml` beside `p.bas` turns `ENUM` on and has an unknown key on line 3
- **THEN** `qb64rust --report unsupported p.bas` prints `qb64rust.toml:3: unknown extension ...` and the exit
  status is 1

#### Scenario: Unknown report
- **WHEN** `qb64rust --report typed p.bas` is run
- **THEN** the exit status is 1 with the message that the report is unknown

### Requirement: Coverage build
`qb64rust --coverage` with a compile line SHALL build a program that counts each statement it runs. When it exits
(`SYSTEM`, `END`, off the end, a runtime error, the window closed) with `QB64RUST_COVERAGE` naming a file, it SHALL
append one record to that file. The record names each source file with a hash of its text, then lists each statement
as file, line, column and count, unrun statements included. Without the option the C++ written SHALL be the same as
before.

#### Scenario: A run's counts
- **WHEN** a program of three statements, the second inside an `IF` that is false, is built with `--coverage` and
  run with `QB64RUST_COVERAGE=c.txt`
- **THEN** `c.txt` holds one record listing the three statements with counts 1, 0 and 1

#### Scenario: No variable, no file
- **WHEN** the same program runs without `QB64RUST_COVERAGE`
- **THEN** it writes no counts and behaves as the build without `--coverage`

#### Scenario: The build without the option
- **WHEN** a program is compiled without `--coverage`
- **THEN** its C++ is byte for byte the C++ written before this change

#### Scenario: Two runs into one file
- **WHEN** two runs of a coverage build name the same file
- **THEN** the file holds two records, the second after the first

#### Scenario: Statements in an included file
- **WHEN** a statement of a `$INCLUDE`d file runs
- **THEN** its record names the included file and the statement's line in that file

### Requirement: Value-trace build
`qb64rust --trace-values` with a compile line SHALL build a program that records the values stored into its
variables (spec `compiler/value-trace`). When it exits (`SYSTEM`, `END`, off the end, a runtime error, the window
closed) with `QB64RUST_TRACE` naming a file, it SHALL append one record to that file. Without the option the C++
written SHALL be the same as before this change. The option SHALL combine with `--coverage` and `--debug`.

#### Scenario: A run's record
- **WHEN** a program that sets `a = 1`, then `a = 2`, then `a = 2` is built with `--trace-values` and run with
  `QB64RUST_TRACE=t.txt`
- **THEN** `t.txt` holds one record in which `a` has 3 stores and the distinct values 1 (once) and 2 (twice)

#### Scenario: No variable, no file
- **WHEN** the same program runs without `QB64RUST_TRACE`
- **THEN** it writes no record and behaves as the build without `--trace-values`

#### Scenario: The build without the option
- **WHEN** a program is compiled without `--trace-values`
- **THEN** its C++ is byte for byte the C++ written before this change

#### Scenario: Two runs into one file
- **WHEN** two runs of a value-trace build name the same file
- **THEN** the file holds two records, the second after the first

#### Scenario: With coverage
- **WHEN** a program is built with `--trace-values --coverage` and run with both `QB64RUST_TRACE` and
  `QB64RUST_COVERAGE` set
- **THEN** each file holds its own record, and the counts record is the one the build with `--coverage` alone
  writes

### Requirement: Sanitizer build
`qb64rust --sanitize address` with a compile line SHALL build a program whose own C++ runs under AddressSanitizer:
the code the compiler writes, the run-time headers it writes into the program, and the headers of
`DECLARE LIBRARY`. Those objects SHALL be compiled with `-fsanitize=address`, `-g` and frame pointers, the link
SHALL bring the sanitizer's runtime, and the executable SHALL be left unstripped. libqb's objects SHALL be the
ones every build shares, built without the sanitizer. Such a build SHALL have a key in the build cache and a
precompiled header of its own. Without the option the C++ written, the make command and the build's key SHALL be
as before. `address` SHALL be the only sanitizer taken. On Windows the program loads the sanitizer's runtime from
the toolchain's `bin` folder, which must then be on `PATH` when it runs. The option is taken on Linux and macOS
too, where no test has built a program with it.

#### Scenario: Freed memory is read
- **WHEN** a program whose library header reads memory after freeing it is built with `--sanitize address` and run
- **THEN** it stops at that read with AddressSanitizer's report, which names the header's line, and its exit
  status is not 0

#### Scenario: The build without the option
- **WHEN** the same program is built without `--sanitize`
- **THEN** it runs to its end, and its build has the key it had before this option

#### Scenario: Another sanitizer
- **WHEN** `--sanitize thread` is given
- **THEN** the compiler refuses it and says that `--sanitize` takes `address`

### Requirement: Debug build
`qb64rust --debug` with a compile line SHALL build a program for a debugger: its own objects compiled with debug
information (`-g`) and without optimisation, the executable left unstripped, and the debug symbol file written
beside it (spec `compiler/debug-info`). `OptimizeCppProgram=true` given with it SHALL be overridden, with a line
on the console unless `-q`.

#### Scenario: Optimisation overridden
- **WHEN** `--debug -f:OptimizeCppProgram=true` is given
- **THEN** the program's objects are compiled without `-O2`, and the console says the optimisation was left out

#### Scenario: The build cache
- **WHEN** a build cache is in use and a program built without `--debug` is built with it
- **THEN** the program is built again, and both builds are kept apart in the cache

### Requirement: A debug build is the same program
A program built with `--debug` SHALL behave as the build without it, apart from the call trace (requirement
"Call-trace build"): its output and its screen are the same, and with `--no-call-trace` the C++ written SHALL be
the same. A debugger reading the executable's debug information SHALL find each statement at its BASIC file and
line.

#### Scenario: Same program
- **WHEN** a slice program is built with `--debug` and run
- **THEN** its output equals the `.output` recorded from `qb64pe.exe`, except that a runtime error's message
  also holds its `Call stack:` block

#### Scenario: The same C++ without the call trace
- **WHEN** a program is compiled with `--debug --no-call-trace` and with no option
- **THEN** both write the same C++

#### Scenario: Line information
- **WHEN** a program is built with `--debug` and the toolchain's `lldb` sets a breakpoint at `p.bas` line 11
- **THEN** the breakpoint resolves to an address in the program's code, the program stops there when run, and the
  frame's source location is `p.bas:11`

### Requirement: Debug adapter subcommand
`qb64rust dap` SHALL run the debug adapter (spec `editor/debug-adapter`) over stdin and stdout. The options it
takes SHALL be `--toolchain-root <dir>` and `--qb64pe-root <dir>`, which choose the toolchain whose `lldb-dap` it
starts as a build chooses it (spec `compiler/toolchain`). Every other invocation is unchanged.

#### Scenario: Subcommand
- **WHEN** `qb64rust dap` is started with a client on its pipes and a toolchain is found
- **THEN** it answers `initialize`, and exits with code 0 after `disconnect`

#### Scenario: Another option
- **WHEN** `qb64rust dap -x p.bas` is run
- **THEN** it prints that `dap` takes only `--toolchain-root` and `--qb64pe-root` and exits with status 1

#### Scenario: Not a file name
- **WHEN** `qb64rust dap.bas` is run
- **THEN** `dap.bas` is compiled as a file; only the exact word `dap` as the first argument starts the adapter

### Requirement: Toolchain subcommand
`qb64rust toolchain install` and `qb64rust toolchain path` SHALL behave as spec `compiler/toolchain` says. Only the
exact word `toolchain` as the first argument starts the subcommand; any other word after it SHALL print the two
forms and exit with status 1.

#### Scenario: Unknown action
- **WHEN** `qb64rust toolchain remove` is run
- **THEN** it prints the usage of `toolchain install` and `toolchain path` and exits with status 1

#### Scenario: A file named toolchain
- **WHEN** `qb64rust toolchain.bas` is run
- **THEN** `toolchain.bas` is compiled as a file

### Requirement: Version and help
`qb64rust --version` SHALL print `qb64rust <version>`, where `<version>` is the release's version (the one in the
names of its `.vsix` and its download), and exit with status 0. `qb64rust --help` and `qb64rust -h` SHALL print
the usage text and exit with status 0. Each SHALL be the only argument; given with others, it is a usage error with
status 1.

#### Scenario: Version
- **WHEN** `qb64rust --version` is run by the binary of release 0.2.0
- **THEN** it prints `qb64rust 0.2.0` on one line and exits with status 0

#### Scenario: Help
- **WHEN** `qb64rust --help` is run
- **THEN** it prints the usage text, which names `toolchain install`, and exits with status 0

#### Scenario: With other arguments
- **WHEN** `qb64rust --version p.bas` is run
- **THEN** it prints that `--version` takes no other argument, with the usage, and exits with status 1

### Requirement: Fixes options
A compile, `-z` and `--dump` SHALL take `--fixes on|off` and `--fix <name>=on|off` as spec `compiler/fixes` says,
and SHALL read `qb64rust.toml` unless `--no-settings` is given. `qb64rust --list-fixes` SHALL be the only
argument, as `--version` is. The usage text SHALL name the three options.

#### Scenario: A dump with a fix
- **WHEN** `qb64rust --fix whole-array-value=on --dump typed p.bas` is run on a program that prints `a()`
- **THEN** it fails with the compile error of `whole-array-value` and exit status 1

#### Scenario: List with another argument
- **WHEN** `qb64rust --list-fixes p.bas` is run
- **THEN** it is a usage error with exit status 1

### Requirement: Old-wording table tooling
`qb64rust --old-wording-words` and `qb64rust --old-wording-keys` SHALL each be the only argument, as `--version`
is. They serve `tools\diagnostics\old_wording.py` and are not in the usage text. `--old-wording-words` SHALL print
the parser's reserved words and the built-in table's names, in capitals, sorted, one per line.
`--old-wording-keys` SHALL read one message per line from stdin and print one JSON line per message: the key that
the note's lookup (requirement "Diagnostics output") makes from it with that word list, and for each placeholder
its text in every form the table can name, as `[code, text]` pairs.

#### Scenario: A message's key
- **WHEN** the line ``variable `count` (LONG) is not declared (`OPTION _EXPLICIT`)`` is given to
  `qb64rust --old-wording-keys`
- **THEN** the key printed is ``variable `{}` (LONG) is not declared (`OPTION _EXPLICIT`)``, with one placeholder
  whose `=` form is `count` and whose `U` form is `COUNT`

### Requirement: Warning report
`qb64rust --report warnings <file or folder>... [--include-root <dir>]` SHALL take its programs as the demand
report does and run the front end over each, building nothing. It SHALL print a summary line with the number of
programs and of those with errors, then one line per lint code with the number of programs it occurs in and the
number of times. After the table it SHALL print every lint warning as `-w` prints it. The exit status SHALL be as
for the demand report.

#### Scenario: Counts by code
- **WHEN** a folder holds one program with two unused labels and another with one unused label and one unused SUB
- **THEN** the `unused-label` line says 2 programs and 3 warnings, the `unused-procedure` line 1 and 1, and the
  four warnings follow

#### Scenario: A program with errors
- **WHEN** one of the programs has an error
- **THEN** it is counted among those with errors and gives no lint warnings

### Requirement: Lints and format options
A compile, `-y`, `-z` and `--dump` SHALL take `--lints on|off` and `--lint <code>=on|off` as spec
`compiler/lints` says. `-y` SHALL take `--format-default <setting>=<value>` and `--program <file>` as spec
`compiler/format` says; in any other mode each SHALL be a usage error. The usage text SHALL name the four
options.

#### Scenario: A lint off in a format run
- **WHEN** `qb64rust -y -w --lint unused-label=off p.bas -o out.bas` is run on a program with an unused label
- **THEN** no `unused-label` warning is printed and `out.bas` is written

#### Scenario: A format default in a build
- **WHEN** `qb64rust --format-default KeywordCapitals=true p.bas` is run
- **THEN** it is a usage error with exit status 1

#### Scenario: A program option in a build
- **WHEN** `qb64rust --program main.bas main.bas` is run
- **THEN** it is a usage error with exit status 1

### Requirement: No settings file
With `--no-settings`, no `qb64rust.toml` SHALL be looked for or read, in any mode that would read it: the fixes,
the lints and the layout settings SHALL come from the command line and the defaults alone. The usage text SHALL
name the option.

#### Scenario: A file that would change the layout
- **WHEN** `qb64rust.toml` beside `p.bas` holds `[format]` and `keyword-case = "upper"`, and `qb64rust -y
  --no-settings p.bas -o out.bas` is run on `print 1`
- **THEN** `out.bas` reads `Print 1`

#### Scenario: A file with an error
- **WHEN** `qb64rust.toml` beside `p.bas` is not valid TOML and `qb64rust --no-settings p.bas` is run
- **THEN** `p.bas` is built, and no error names `qb64rust.toml`

### Requirement: The target option
`--target <name>` SHALL choose what a build, a check (`-z`) and a dump are made for. The names are `wasm` and
`host`. Without the option the target is the host: the platform `qb64rust` runs on. Any other name SHALL be a
usage error with status 1 that lists the names. The usage text SHALL name the option and say that `wasm` is
experimental.

#### Scenario: An unknown name
- **WHEN** `qb64rust -x --target dos p.bas` runs
- **THEN** the exit status is 1, nothing is built, and the message lists `wasm` and `host`

#### Scenario: The default
- **WHEN** `qb64rust -x p.bas` and `qb64rust -x --target host p.bas` run on Windows
- **THEN** both write the same `p.exe`

### Requirement: The output of a wasm build
With `--target wasm` the default output of a `$CONSOLE:ONLY` program SHALL be the source's name with `.js`, in
the output folder (requirement "The output folder"), and the `.wasm` file SHALL have the same name beside it.
The default output of a window program SHALL be the web folder, `web` in the output folder (spec
`compiler/wasm-target`, "A window program runs in a page"), and the build SHALL print the path of its
`index.html`. `-o <file>` SHALL
name the `.js` file and SHALL end in `.js`; another ending is an error with status 1. On failure neither file SHALL be left at the output path.

#### Scenario: A named output
- **WHEN** `qb64rust -x --target wasm p.bas -o out/app.js` builds
- **THEN** `out/app.js` and `out/app.wasm` exist

#### Scenario: A window program
- **WHEN** `qb64rust -x --target wasm game.bas` builds a program without `$CONSOLE:ONLY`
- **THEN** the last line it prints is the path of `build/web/index.html`, and `build/game.js` is not written

#### Scenario: A wrong ending
- **WHEN** `qb64rust -x --target wasm p.bas -o p.exe` runs
- **THEN** the exit status is 1 and the message says the output of a wasm build ends in `.js`

#### Scenario: A failed build
- **WHEN** the C++ build of a wasm program fails and `p.js` and `p.wasm` of an earlier build exist
- **THEN** both are gone after the command, as an executable is after a failed build

### Requirement: Options that a wasm build does not take
With `--target wasm`, the debug build, the coverage build, the value-trace build, the sanitizer build, the
unit-test run and
`qb64rust dap` SHALL be refused with status 1 and a message that names the option and the target. `$EXEICON`
and `$VERSIONINFO` SHALL be treated as on Linux.

#### Scenario: A debug build
- **WHEN** a debug build is asked for with `--target wasm`
- **THEN** the exit status is 1, nothing is built, and the message says debug builds are not available on the
  wasm target

### Requirement: The output folder
When `-x` (or `-c`) has no `-o`, the program SHALL be written under its default name into the output folder. The
output folder SHALL be `[build]` `output` of the program's settings file when it is set. Otherwise it SHALL be
`build` when the settings file has a `copy` list or the target is wasm, and the source's folder in every other
case. `output` and `build` SHALL be relative to the settings file's folder, or to the source's folder when there is
no settings file or `--no-settings` is given. The folder SHALL be created when missing. `-o` SHALL win over the
output folder. When the program's path is a folder, the build SHALL stop before the compile with status 1 and a
message that names the folder and says how to choose another path.

#### Scenario: The default
- **WHEN** `game.bas` has no settings file and `qb64rust -x game.bas` runs on Windows
- **THEN** `game.exe` exists beside `game.bas`, and no `build` folder is made

#### Scenario: A settings file one folder up
- **WHEN** `proj/qb64rust.toml` has no `[build]` table and `qb64rust -x proj/src/game.bas` runs
- **THEN** the program is `proj/src/game.exe`

#### Scenario: A build table without an output folder
- **WHEN** `proj/qb64rust.toml` has `[build]` and `call_trace = true` only, and `qb64rust -x proj/src/game.bas` runs
- **THEN** the program is `proj/src/game.exe`

#### Scenario: Another folder
- **WHEN** `proj/qb64rust.toml` has `[build]` and `output = "out"`, and `qb64rust -x proj/src/game.bas` runs
- **THEN** the program is `proj/out/game.exe`

#### Scenario: A copy list without an output folder
- **WHEN** `proj/qb64rust.toml` has `copy = ["GAME.CFG"]` and no `output`, and `qb64rust -x proj/game.bas` runs
- **THEN** the program is `proj/build/game.exe`

#### Scenario: Next to the settings file
- **WHEN** `proj/qb64rust.toml` has `output = "."`, and `qb64rust -x proj/src/game.bas` runs
- **THEN** the program is `proj/game.exe`

#### Scenario: -o wins
- **WHEN** `qb64rust -x game.bas -o other/g.exe` runs
- **THEN** the program is `other/g.exe`, and no `game.exe` is written beside `game.bas`

#### Scenario: A wasm build
- **WHEN** `qb64rust -x --target wasm p.bas` builds with no settings file
- **THEN** `build/p.js` and `build/p.wasm` exist, and neither is written beside `p.bas`

#### Scenario: A folder of the program's name
- **WHEN** on Linux `maps.bas` has a folder `maps` beside it and `qb64rust -x maps.bas` runs
- **THEN** the status is 1, the message names the folder `maps` and says to use `-o` or `[build]` `output`, and
  nothing in `maps` changes

### Requirement: Files copied into the output folder
`[build]` `copy` SHALL list files and folders, relative to the settings file's folder, that a build without `-o`
copies into the output folder before it compiles. A file SHALL be copied when the output folder has none of that
name, or when the source's is newer; a folder SHALL be copied file by file by the same rule. Nothing in the output
folder SHALL be deleted. A build with `-o` SHALL copy nothing.

#### Scenario: The first build
- **WHEN** the settings file has `copy = ["GAME.CFG", "maps"]`, and `qb64rust -x game.bas` runs for the first
  time
- **THEN** `build/GAME.CFG` and every file of `maps`, in its own folders, are in `build`

#### Scenario: A file the program rewrote
- **WHEN** the program, run in `build`, has rewritten `build/GAME.CFG`, and the program is built again with
  `GAME.CFG` unchanged
- **THEN** `build/GAME.CFG` is the program's, not the source folder's

#### Scenario: A data file edited in the source folder
- **WHEN** `maps/one.map` is edited after a build, and the program is built again
- **THEN** `build/maps/one.map` is the edited file

#### Scenario: A file removed from the source folder
- **WHEN** `maps/old.map` is deleted after a build, and the program is built again
- **THEN** `build/maps/old.map` is still there

#### Scenario: A missing entry
- **WHEN** `copy` names `GAME.CFG` and there is no such file or folder
- **THEN** the exit status is 1, the message names the settings file, its line and `GAME.CFG`, and nothing is
  built

### Requirement: The folder a program runs in
The folder a program runs in SHALL be the folder the program is in: libqb makes the program's own folder the
current one when it starts, however it was started. The compiler SHALL report that folder through `--print-paths`;
the extension's Run and Debug start the program there (specs `editor/build-run` and `editor/debug-launch`). A build
SHALL add no code that changes the folder, and no environment variable SHALL change it.

#### Scenario: Started from the extension
- **WHEN** `game.exe` was built beside `game.bas` without a settings file and the extension's Run starts it
- **THEN** a file it writes by name alone goes beside `game.bas`

#### Scenario: Started any other way
- **WHEN** the same `game.exe` is started by a double click, or from a shell in another folder
- **THEN** it runs in `game.bas`'s folder too, as a QB64pe program runs in its own folder

#### Scenario: No copy list
- **WHEN** `game.bas` has no settings file
- **THEN** the folder it runs in is `game.bas`'s folder, so it opens its data files where they are

#### Scenario: A copy list
- **WHEN** the settings file has `copy = ["GAME.CFG"]`
- **THEN** the folder it runs in is `build`, so a file it writes by name alone stays in `build`

#### Scenario: An output folder without a copy list
- **WHEN** the settings file has `output = "out"` and no `copy` list
- **THEN** the folder it runs in is `out`, and a data file beside the source is not found by name alone

### Requirement: A bad build table
A `[build]` table SHALL be an error that stops the build, as a mistake in any other table does, when it has a
key other than `output`, `copy` and `call_trace`, when `output` is not a string or is empty, when `copy` is not
a list of strings, when `call_trace` is not `true` or `false`, or when a path has a `\`. A `copy` entry SHALL
NOT be or hold the output folder, so `copy` SHALL be an
error with `output = "."`. A `copy` entry SHALL be a path inside the settings file's folder: an absolute path or
one that goes above the folder with `..` is an error, since its copy would be outside the output folder.

#### Scenario: An unknown key
- **WHEN** `[build]` has `out = "build"`
- **THEN** the exit status is 1, and the message names the line and says the keys are `output`, `copy` and
  `call_trace`

#### Scenario: A call_trace that is not a switch
- **WHEN** `[build]` has `call_trace = "yes"`
- **THEN** the exit status is 1, and the message names the line and says the value is `true` or `false`

#### Scenario: The output folder inside a copied folder
- **WHEN** `output = "data/build"` and `copy = ["data"]`
- **THEN** the exit status is 1, and the message says that `data` holds the output folder

#### Scenario: The output folder reached another way
- **WHEN** `proj/qb64rust.toml` has `output = "../proj/data/out"`, or the same folder as an absolute path, and
  `copy = ["data"]`
- **THEN** the exit status is 1, and the message says that `data` holds the output folder: the paths are compared
  once joined to the settings file's folder

#### Scenario: A copy list with the settings file's folder as the output
- **WHEN** `output = "."` and `copy = ["GAME.CFG"]`
- **THEN** the exit status is 1, and the message says that the files are already in the output folder

### Requirement: The paths of a program
`qb64rust --print-paths <file.bas>` SHALL print one line of JSON with `exe`, the absolute path that `-x` with no
`-o` would write, and `run_in`, the absolute folder the program runs in, which is the folder of `exe`, after reading
the settings file. With `--target wasm` the line SHALL also have `page`, the absolute path of the `index.html` a
window program's build would write; `exe` is then the script of a `$CONSOLE:ONLY` program. It SHALL take `--target` and `--no-settings` as a build does, build and copy nothing, and exit
with status 0. A settings file that cannot be used SHALL be reported as a build reports it, with status 1.

#### Scenario: Without a settings file
- **WHEN** `<dir>/game.bas` has no settings file and `qb64rust --print-paths <dir>/game.bas` runs on Windows
- **THEN** it prints `{"exe":"<dir>\\game.exe","run_in":"<dir>"}` and nothing is built

#### Scenario: With a copy list
- **WHEN** the settings file beside `<dir>/game.bas` has `copy = ["GAME.CFG"]`
- **THEN** it prints `{"exe":"<dir>\\build\\game.exe","run_in":"<dir>\\build"}`

#### Scenario: With an output folder
- **WHEN** the settings file beside `<dir>/game.bas` has `output = "out"` and no `copy` list
- **THEN** it prints `{"exe":"<dir>\\out\\game.exe","run_in":"<dir>\\out"}`

#### Scenario: For the wasm target
- **WHEN** `qb64rust --print-paths <dir>/game.bas --target wasm` runs on Windows, with no settings file
- **THEN** the line has `"exe":"<dir>\\build\\game.js"` and `"page":"<dir>\\build\\web\\index.html"`, since a
  wasm build keeps the folder `build`

### Requirement: Call-trace build
`qb64rust --call-trace` with a compile line SHALL build a program that adds a call stack to a runtime error's
message (spec `compiler/call-trace`). Without the call trace the C++ written SHALL be the same as before this
change. The option SHALL combine with `--coverage`, `--trace-values`, `--debug` and `--target wasm`.

#### Scenario: The option
- **WHEN** a program whose `SUB fail` runs `ERROR 5` is built with `--call-trace` and run with
  `QB64PE_NOPROMPT=y`
- **THEN** stderr holds a `Call stack:` block that names `SUB fail`

#### Scenario: The build without the option
- **WHEN** the same program is compiled with no option and no settings file
- **THEN** its C++ is byte for byte the C++ written before this change, and stderr holds no `Call stack:`

#### Scenario: With the other builds
- **WHEN** a program is built with `--call-trace --coverage --trace-values`
- **THEN** the coverage record and the value-trace record are those of the build without `--call-trace`

#### Scenario: A wasm build
- **WHEN** a `$CONSOLE:ONLY` program is built with `--target wasm --call-trace` and run under Node
- **THEN** its error message holds the same `Call stack:` block as the desktop build's

### Requirement: When a build has the call trace
`call_trace = true` in the `[build]` table of `qb64rust.toml` SHALL turn the call trace on for the project's
builds, `qb64rust test` among them. A `--debug` build SHALL have it unless it is turned off. `--no-call-trace`
SHALL turn it off. The command line SHALL go over the settings file, and the settings file over `--debug`.

#### Scenario: The settings file
- **WHEN** `qb64rust.toml` has `[build]` with `call_trace = true` and the program is built with no option
- **THEN** the program's error message holds the `Call stack:` block

#### Scenario: The command line over the settings file
- **WHEN** the same project is built with `--no-call-trace`
- **THEN** the program's error message holds no `Call stack:`

#### Scenario: A debug build
- **WHEN** the program is built with `--debug` and nothing else
- **THEN** its error message holds the `Call stack:` block; with `--debug --no-call-trace`, or with
  `call_trace = false` in the settings file, it does not

### Requirement: Serve subcommand
`qb64rust serve` SHALL serve a web folder as spec `compiler/web-serve` says. The usage text SHALL name it with
its options `--port`, `--open` and `--no-headers`. An option it does not have SHALL be an error with status 1
that prints the usage.

#### Scenario: Usage
- **WHEN** `qb64rust --help` runs
- **THEN** the text has a line for `qb64rust serve`

#### Scenario: An unknown option
- **WHEN** `qb64rust serve build/web --lan` runs
- **THEN** the exit status is 1 and nothing is served

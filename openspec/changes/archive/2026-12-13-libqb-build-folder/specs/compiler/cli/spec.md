## MODIFIED Requirements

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
and 1 otherwise; on failure no executable SHALL be left at the output path.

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

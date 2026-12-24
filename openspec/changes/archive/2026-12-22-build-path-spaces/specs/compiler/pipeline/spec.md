# Spec Delta

## ADDED Requirements

### Requirement: A program in any folder
A program SHALL build whatever characters the path of its folder or of its output folder holds. The finished files
SHALL be the same and in the same place whatever those characters are, also when libqb's copy is on another drive.
This holds while the paths of libqb's copy, of the C++ toolchain and of the library files of `DECLARE LIBRARY` hold
no `$`, no `&` and no letter outside the Windows code page. On Windows a finished file SHALL have the permissions a
new file in its folder has.

#### Scenario: A space in the folder
- **WHEN** `qb64rust -x p.bas` runs on a console program in a folder named `my game`
- **THEN** `my game` holds `p.exe`, which prints the program's output, and no build folder is left

#### Scenario: Characters make and the shell read
- **WHEN** a program is built in a folder whose name holds `$`, `'`, `&`, `;`, `%` or a letter outside the Windows
  code page
- **THEN** the program builds and runs

#### Scenario: Another drive
- **WHEN** a program in a folder named `my game` is on another drive than libqb's copy
- **THEN** the finished executable is in `my game`, and no build folder is left

#### Scenario: The permissions of the folder
- **WHEN** a program is built on Windows in a folder named `my game` whose permissions differ from those of libqb's
  copy
- **THEN** `p.exe` has the permissions of a new file in `my game`

### Requirement: Where the build folder is
The build folder SHALL be beside the executable when its path there holds only ASCII letters and digits, `.`, `_`,
`-`, `~`, `+`, `@`, path separators and, on Windows, `:`, and otherwise inside the `build` folder of libqb's copy.
`-z` SHALL write its files beside the executable in every case.

#### Scenario: An ordinary folder
- **WHEN** a program in a folder of letters and digits is built with `--keep-build`
- **THEN** its build folder is beside the executable, as before

#### Scenario: -z in a folder with a space
- **WHEN** `qb64rust -z p.bas` runs in a folder named `my game`
- **THEN** the C++ files are in a build folder in `my game`, and its path is printed

#### Scenario: A libqb that cannot be written to
- **WHEN** libqb's copy cannot be written to and a program in a folder named `my game` is built
- **THEN** the build fails with a message that names the folder it could not write and says why it needs it

### Requirement: A build folder that is kept
A build folder inside libqb's copy SHALL be removed after a build that worked, unless `--keep-build` was given. When
it is kept, for that option or because the C++ build failed, the driver SHALL print its path (for the option, not
with `-q`). A kept one SHALL be removed once no build has used it for more than 30 days, and by `-p`.

#### Scenario: A failed C++ build
- **WHEN** a program in a folder named `my game` includes a header with a C++ error
- **THEN** the message names the build folder that was kept, that folder exists, and no executable is left

#### Scenario: An old one
- **WHEN** a build folder inside libqb's copy was last used 31 days ago, and another program in a folder named
  `my game` is built
- **THEN** the old folder is removed

## MODIFIED Requirements

### Requirement: C++ output and build
The C++ emitter SHALL write every fragment that `qbx.cpp` includes into a build folder of the program's own: beside
the executable, or in the git-ignored `build` folder of this repo's copy of libqb (requirement "Where the
build folder is"), and never in the QB64pe reference clone. The driver SHALL build the executable with the copy's
`Makefile`, `qbx.cpp` and libqb sources and the clone's toolchain, compiling generated code with `-fwrapv`. The
driver's flags (`-fwrapv`, `-O2` for `OptimizeCppProgram`, `-g` for a debug build) SHALL reach the program's own
objects only; libqb's objects SHALL be built with none of them, whatever build makes them. The executable SHALL be
stripped of its symbols unless the build is a debug build or `StripDebugSymbols=false` was given, as `qb64pe`
strips. The libqb objects and archives a build needs SHALL be written into a folder of the copy's git-ignored
`build` folder, one folder for each way of building them: the target platform, the driver's flags for libqb's
objects, and the toolchain. A build SHALL write nothing under the copy's `internal` folder, and nothing into the
clone. Objects built by another toolchain or with other flags of the driver SHALL be in another folder, and SHALL
stay there for a build that uses that toolchain and those flags again. A build SHALL NOT change any tracked file
of the reference clone or of the copy.

#### Scenario: Reference clone unchanged
- **WHEN** a slice program is built
- **THEN** `git status --porcelain` in the reference clone prints the same as before the build

#### Scenario: The copy unchanged
- **WHEN** a slice program is built for the first time after the copy is checked out, so that libqb's objects
  are built
- **THEN** `git status --porcelain libqb` in this repo prints nothing

#### Scenario: Nothing written among the sources
- **WHEN** a copy with no objects builds a console program and a window program
- **THEN** every file the builds wrote in the copy is under its `build` folder, and its `internal` folder holds the
  same files as before

#### Scenario: Same output as the old compiler
- **WHEN** a program in `tests/corpus/slice.list` is compiled by `qb64rust` and run by the corpus runner
- **THEN** its output equals the `.output` recorded from `qb64pe.exe`

#### Scenario: An optimised build first
- **WHEN** the copy has no libqb objects and a program with `OptimizeCppProgram` is built first
- **THEN** `qbx.cpp` is compiled with `-O2 -fwrapv` and libqb's sources without either

#### Scenario: A debug build first
- **WHEN** the copy has no libqb objects and a program is built with `--debug` first
- **THEN** `qbx.cpp` is compiled with `-g -fwrapv` and libqb's sources without either, and a later plain build
  reuses those objects

#### Scenario: Other flags and back
- **WHEN** a program is built, then built with `--libqb-coverage`, then built again as the first time
- **THEN** the second build builds libqb's objects in a folder of their own, and the third build compiles none of
  libqb's sources

#### Scenario: Objects of an earlier build
- **WHEN** the copy holds libqb objects built by another toolchain, and a program is built
- **THEN** libqb's objects are built in another folder, and the other toolchain's folder is left as it was

#### Scenario: Objects left among the sources by an earlier version
- **WHEN** the copy's `internal/c` holds `.o`, `.a` or `.tmp` files that an earlier version of the compiler built
  there, and a program is built
- **THEN** those files are removed, the copy's sources stay, and the program's objects are in the `build` folder

#### Scenario: A folder not used for a long time
- **WHEN** a build makes a new folder of objects, and another folder was last used by a build more than 30 days
  before and no build is using it
- **THEN** the other folder is removed

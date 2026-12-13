## MODIFIED Requirements

### Requirement: C++ output and build
The C++ emitter SHALL write every fragment that `qbx.cpp` includes into a build folder that is inside neither the
QB64pe reference clone nor this repo's copy of libqb, and the driver SHALL build the executable with the copy's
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

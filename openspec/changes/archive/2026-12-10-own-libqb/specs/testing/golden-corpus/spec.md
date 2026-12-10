## MODIFIED Requirements

### Requirement: The pass cache of the corpus suite
With `--pass-cache`, a corpus program that passed before SHALL not be built or run again while the C++ the
compiler writes for it, the compiled libqb it links, the C++ toolchain, the runner, its source, its expected files,
its sidecars and its `.files` folder are all unchanged; the executable's bytes SHALL NOT be part of the key.

#### Scenario: Unchanged C++
- **WHEN** a slice program passed with `--pass-cache` and the compiler is rebuilt without changing its C++
- **THEN** the program is reported as passed before, neither built nor run

#### Scenario: A libqb change that compiles to the same objects
- **WHEN** a slice program passed with `--pass-cache`, then a comment in `libqb.cpp` changes and the list runs
  again
- **THEN** libqb's objects are built again, are the same bytes, and the program is reported as passed before

### Requirement: The pass cache in the compile suite
`--pass-cache` SHALL work with the compile suite as with the corpus suite: a program that passed with the same
C++ written by the compiler, the same compiled libqb, the C++ toolchain, the runner, source, expected output,
divergence sidecar and files of its folder SHALL be neither built nor run again; the executable's bytes SHALL NOT
be part of the key.

#### Scenario: Nothing changed
- **WHEN** an upstream program passed with `--pass-cache` and is run again with the same C++ written for it
- **THEN** it passes with "not run: passed before" and is neither built nor run

#### Scenario: A file of its folder changed
- **WHEN** a file is added to the program's category folder
- **THEN** the next run with `--pass-cache` runs it again

## ADDED Requirements

### Requirement: The compiled libqb of a pass key
The compiled libqb of a program's pass key SHALL be the bytes of the libqb objects and archives its link takes,
built for its features with the run's toolchain, together with the content of `qbx.cpp`, every libqb header that
`qbx.cpp` includes for those features, and libqb's makefiles. libqb's source files SHALL NOT be part of the key
otherwise.

#### Scenario: Code moved within libqb.cpp
- **WHEN** an array is moved from `libqb.cpp` into a new header that only `libqb.cpp` includes, and no line of a
  logging call or `assert` moves
- **THEN** libqb's objects are the same bytes, and every program that passed before is served from the cache

#### Scenario: A header that qbx.cpp includes
- **WHEN** a comment changes in a libqb header that `qbx.cpp` includes
- **THEN** every program whose features include that header runs again

#### Scenario: A change of behavior
- **WHEN** a constant in `libqb.cpp` changes
- **THEN** libqb's object differs, and every program runs again

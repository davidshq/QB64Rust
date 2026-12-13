## ADDED Requirements

### Requirement: libqb.cpp is one object for every program
`libqb.cpp`, with the files it includes, SHALL be compiled into one object that every program links. None of
its code SHALL depend on a program's flags: such code SHALL be an object linked by its flag, one of a pair the
flag chooses, or code compiled for each program. A program SHALL behave as it did when `libqb.cpp` was compiled
for its flags.

#### Scenario: Two programs with different features
- **WHEN** a program with `$CONSOLE:ONLY` and `PRINT "hi"` is built, and then a window program with `SUB _GL`,
  `LPRINT`, `_ICON`, `_SCREENIMAGE` and `_DEVICES` is built
- **THEN** both links take the same object of `libqb.cpp`, and it is compiled only once

#### Scenario: A flag tested again
- **WHEN** a line testing a `DEPENDENCY_` macro is added to `libqb.cpp`
- **THEN** a check of the build reports it, naming the file and line

#### Scenario: SUB _GL still runs
- **WHEN** a window program with a `SUB _GL` that counts its calls runs for a second, and a window program
  without one runs beside it
- **THEN** the first program's `SUB _GL` is called, and the second program renders its screen as before

#### Scenario: LPRINT without a printer part
- **WHEN** a program without `LPRINT` or `_PRINTIMAGE` is built
- **THEN** it links the printer's stub and not the printer code, and it builds and runs as before

#### Scenario: Parts reached only from a program's own words
- **WHEN** a program without `_SCREENIMAGE` and without `_ICON` is built
- **THEN** its link takes neither the screen image object nor the icon object

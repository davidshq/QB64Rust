## ADDED Requirements

### Requirement: A precompiled header of qbx.cpp's headers
A build for Windows, Linux or macOS SHALL compile `qbx.cpp` with a precompiled header of `qb64rust-qbx.h`, made
once per folder of libqb objects, program flags and set of macro-adding make flags, and reused by every build with
the same ones. The program's object SHALL be the same with it as without it. A wasm build SHALL use none.

#### Scenario: Made once, then reused
- **WHEN** a window program is built twice
- **THEN** the first build makes the precompiled header, and the second compiles `qbx.cpp` with it and makes none

#### Scenario: Other macros, another header
- **WHEN** a window program and a `$CONSOLE:ONLY` program are built
- **THEN** each build uses a precompiled header of its own

#### Scenario: A changed header
- **WHEN** a header the precompiled header was made from is changed, and a program is built
- **THEN** the precompiled header is made again

#### Scenario: Same object
- **WHEN** `qbx.cpp` is compiled with make's own command, once with the precompiled header and once without
- **THEN** the two objects are the same bytes

#### Scenario: A new macro flag
- **WHEN** the `Makefile` or a `build.mk` adds compiler flags under a `DEP_*` flag that is not in the key's list
- **THEN** `cargo test -p qb64rust-driver` fails, naming the flag

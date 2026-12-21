## ADDED Requirements

### Requirement: libqb reads no local variable before setting it
Each of libqb's own sources (`libqb\internal\c\libqb\src\` and `libqb.cpp`) SHALL compile with clang's
`-Wuninitialized`, `-Wsometimes-uninitialized` and `-Wconditional-uninitialized` and give none of those
warnings. A check of the repository SHALL compile them so, with the flags each has in a build, and report each
warning with its file and line.

#### Scenario: A local read before it is set
- **WHEN** a libqb function declares `int32 n;` and returns `n + 1` without setting it
- **THEN** the check fails, naming the file and the line of the read

#### Scenario: libqb as it is
- **WHEN** the check runs on the repository's libqb
- **THEN** it passes, and the build of every program uses the same compile flags as without it

## REMOVED Requirements

### Requirement: The copy of libqb equals the reference commit
**Reason**: libqb is this project's code since the user chose option C on 2026-12-09 (`DECISIONS.md`). Its
files are edited directly, so nothing holds them to QB64pe's bytes, and the edit files that recorded each
change are gone.
**Migration**: Edit the files under `libqb\` directly. Why a file differs from QB64pe's is in a comment at the
place, a `DIVERGENCES-QB64PE.md` row, a `DECISIONS.md` row or an `UPSTREAM.md` entry. `git diff` against the
reference clone at `16f629784e` shows every difference.

## ADDED Requirements

### Requirement: libqb is this project's code, derived from QB64pe
This repo SHALL hold the runtime libqb under `libqb\`: a `Makefile`, `internal\c` (without the toolchain),
`licenses` and `COPYING.txt`, derived from QB64pe at commit `16f629784e`. Its files SHALL be edited in
place. `libqb\SOURCE.md` SHALL name that commit and QB64pe's MIT license. The functions and data that the
generated C++ and `qbx.cpp` use SHALL keep their names and signatures unless the compiler changes with them.

#### Scenario: A change to libqb
- **WHEN** a file under `libqb\` is edited and the build and suites pass
- **THEN** no tool reports the file as differing from QB64pe

#### Scenario: Where libqb came from
- **WHEN** `libqb\SOURCE.md` is read
- **THEN** it names QB64pe's commit `16f629784e` and QB64pe's MIT license (`COPYING.txt`)

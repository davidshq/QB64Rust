# Spec Delta

## ADDED Requirements

### Requirement: The runner on macOS
`run_legacy_tests.py` SHALL run its corpus, compile, upstream and verification suites on macOS with the new
compiler, as on Linux. A program that cannot pass there SHALL be skipped or counted as a known failure with
its reason, from the suite's `known.macos.list`, which has the format of `known.linux.list`.

#### Scenario: The slice list on macOS
- **WHEN** `run_legacy_tests.py --suite corpus --list tests/corpus/slice.list` runs on macOS with the new
  compiler
- **THEN** each program is built and judged, and the summary counts pass, fail, known failure and skipped

#### Scenario: A Windows-only program
- **WHEN** a program of the corpus calls `kernel32` and is listed in its suite's `known.macos.list` as `windows`
- **THEN** it is skipped on macOS with the reason `windows` and counted as skipped, not as a failure

### Requirement: macOS recordings
A test MAY have `<name>.macos.output` or `<name>.macos.err` (in the verification suite,
`<name>.macos.out.txt`). On macOS the runner SHALL judge a program against its macOS file when there is one,
else its Linux file, else the shared recording. On Windows and Linux it SHALL never read a macOS file. A macOS
file SHALL exist only where QB64pe's macOS build gives another result than the file that would be read
without it.

#### Scenario: Linux's result holds on macOS
- **WHEN** a `$CONSOLE:ONLY` program prints with commas, has a `.linux.output` and no `.macos.output`
- **THEN** the run on macOS passes against `.linux.output`

#### Scenario: A result of macOS alone
- **WHEN** a program prints `_OS$` and has a `.macos.output` holding `[MACOSX][LINUX][64BIT][ARM]`
- **THEN** the run on macOS passes against it, and the run on Linux never reads it

#### Scenario: A macOS file that adds nothing
- **WHEN** a `.macos.output` equals the program's `.linux.output` byte for byte, or with no Linux file its
  `.output`
- **THEN** the runner's check of the recordings fails, naming the file to delete

### Requirement: Recording on macOS
`--record --platform macos` SHALL record with `qb64pe` built on macOS arm64 from the reference commit, in a
scratch folder made by a script. It SHALL write a macOS file only when both runs agree and the result differs
from the file that would be read without it, and remove a macOS file the result no longer needs. Recorded
files SHALL hold no path or name of the machine that recorded them.

#### Scenario: Same result as Linux
- **WHEN** a program recorded on macOS prints what its `.linux.output` holds
- **THEN** no `.macos.output` is written, and one left by an earlier recording is removed

#### Scenario: Recorded on a hosted runner
- **WHEN** a recording made on a GitHub macOS runner is added to the repository
- **THEN** no file of it holds the runner's home folder or host name

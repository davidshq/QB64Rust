# testing/compiler-tests Specification

## Purpose
How the new compiler is tested below the golden corpus: our own front-end tests with mode lines, snapshot tests
of the typed tree, IR and C++, and the tier-1 and tier-2 runs over the corpus (`studies\archive\19`).

## Requirements

### Requirement: Mode lines
Every `.bas` file under `tests/frontend/` SHALL start with a line `' TEST: <mode>`, where mode is one of
`parse-ok`, `check-ok`, `check-fail`, `typed`, `ir`, `cpp`, `coverage`, `debug-info`, `warnings`. The test harness
SHALL run each file according to its mode, and SHALL fail a file that has no valid mode line. `debug-info` SHALL
require no errors and snapshot the debug symbol file the program would get (spec `compiler/debug-info`), with the
files' paths relative to the test folder. `warnings` SHALL require no errors and snapshot the warnings as `-w`
prints them (spec `compiler/lints`).

#### Scenario: check-fail test
- **WHEN** a file with `' TEST: check-fail` produces no diagnostics
- **THEN** the test fails

#### Scenario: Missing mode line
- **WHEN** a file under `tests/frontend/` does not start with a mode line
- **THEN** the harness reports that file as an error

#### Scenario: debug-info test
- **WHEN** a file with `' TEST: debug-info` declares a variable of each storage, a static and a dynamic array and a
  user type
- **THEN** the snapshot holds the JSON with each of them, and a change to a C name or a layout fails the test

#### Scenario: A warnings test
- **WHEN** a file with `' TEST: warnings` has a label nothing names
- **THEN** its snapshot holds the `unused-label` warning, as `-w` prints it

### Requirement: Snapshot tests
Diagnostics (`check-fail`), typed-tree dumps (`typed`), IR (`ir`) and emitted fragments (`cpp`) SHALL be compared
with `insta` snapshot files committed in the repository. A changed output SHALL fail the test until the snapshot
is reviewed and accepted.

#### Scenario: Lowering changes
- **WHEN** a change alters the IR of a `ir` test
- **THEN** `cargo test` fails and shows the difference

### Requirement: Tier 1 corpus checks
`cargo test` SHALL, without compiling C++, parse and check every `.bas` file under `tests/corpus`, require no
panic and an exact round trip of the syntax tree for each, require no diagnostics for every program named in
`tests/corpus/slice.list` (however many it names), and apply the "No false errors" and "Rejected programs stay
rejected" checks of `testing/upstream-tests` to the corpus programs. Every input of tier 1 that the front end
accepts (corpus, upstream, snippets, and the clone's sets when the clone is present) SHALL also be lowered to the
IR, validated, and emitted as C++ fragments, without panicking and without a validation problem.

#### Scenario: Unsupported program
- **WHEN** a corpus program uses features the compiler does not support yet
- **THEN** tier 1 passes for it as long as the front end reports only marked diagnostics without panicking and
  round-trips the tree

#### Scenario: Rejected program stays rejected
- **WHEN** support for a new construct makes the front end accept a corpus program that has an `.err` file
- **THEN** `cargo test` fails and names that program

#### Scenario: Lowering bug in an accepted program
- **WHEN** the lowering of an accepted upstream program produces a jump to a label of another body
- **THEN** `cargo test` fails, naming the program and the jump, before any C++ is compiled

#### Scenario: Emitter panic
- **WHEN** the emitter panics on an accepted corpus program
- **THEN** `cargo test` fails and names that program and the panic message

### Requirement: Clean programs are listed
`cargo test` SHALL fail when a corpus or upstream program that the old compiler accepts compiles without an error
and is named in none of `tests/corpus/slice.list`, `tests/upstream/pass.list` and
`tests/known_clean_not_passing.list`, so that every program the new compiler builds an executable for is run in
tier 2 or has a recorded reason why not (`studies\archive\26` §3). `tests/known_clean_not_passing.list` SHALL be shrink-only
and kept by hand, one entry per program with its reason; `cargo test` SHALL fail for an entry that no longer
compiles cleanly or that a pass list names.

#### Scenario: Newly clean program
- **WHEN** a change makes an upstream program compile without an error and it is on no list
- **THEN** `cargo test` fails and names the program, until it is run in tier 2 and added to `pass.list` or, with
  the reason, to `tests/known_clean_not_passing.list`

#### Scenario: Known failure fixed
- **WHEN** a program of `tests/known_clean_not_passing.list` is added to a pass list
- **THEN** `cargo test` fails until its entry is removed

### Requirement: One test binary per crate
Each crate's integration tests SHALL be linked into one test binary (`tests/it/main.rs` with one module per
former file), so that a change to a crate links one binary and not one per test file. No test SHALL change its
name or what it checks by the move.

#### Scenario: The driver's tests
- **WHEN** the driver crate's tests build
- **THEN** one integration-test binary is linked, and every test of the former twelve files runs in it

### Requirement: The Rust tests run under nextest
The workspace's tests SHALL run under `cargo nextest` with the repository's configuration: each test in its own
process, a slow test ended after its timeout, a test that passes only on a retry reported as flaky and counted as
a failure, and a JUnit report written. The doc tests SHALL run under `cargo test --doc` beside it.

#### Scenario: A hanging test
- **WHEN** a test does not end within the configured timeout
- **THEN** it is ended, reported as timed out, and the other tests go on

#### Scenario: A flaky test
- **WHEN** a test fails once and passes on its retry
- **THEN** the run reports it as flaky and fails

### Requirement: Tier 2 slice run
The corpus runner SHALL accept `--list <file>` to run only the programs named in it (one `<group>/<name>` per
line, `#` comments allowed). Running it with `--qb64 <qb64rust.exe> --list tests/corpus/slice.list` SHALL pass
every listed program. The slice list is the program run of `check quick` (spec `testing/check-workflow`).

#### Scenario: Slice list run
- **WHEN** `run_legacy_tests.py --suite corpus --qb64 target/release/qb64rust.exe --list tests/corpus/slice.list`
  is run
- **THEN** every listed program passes

#### Scenario: Run by the quick layer
- **WHEN** `check quick` runs after a change under `crates/`
- **THEN** the slice list runs with the pass cache and its result is one step of the quick layer's report

### Requirement: Slice corpus group
`tests/corpus/slice/` SHALL hold programs written for this project, with a `SOURCE.md`, and expected output
recorded with `qb64pe.exe` using the corpus runner's `--record`, under the golden-corpus layout rules.

#### Scenario: Recorded by the old compiler
- **WHEN** the old compiler is checked against the corpus including the `slice` group
- **THEN** every slice program passes

### Requirement: Seeded mutation test
`cargo test` SHALL run a deterministic mutation test: from a fixed seed, apply byte-level edits (deletions,
insertions of arbitrary bytes, duplicated and swapped ranges) and line-level edits (a line deleted, copied, swapped,
or taken from another corpus program) to corpus programs and run each result through the front end, requiring no
panic and an exact round trip. A result the front end accepts without errors SHALL also be lowered and emitted as
C++ for a debug build with coverage counters, requiring no panic; the largest programs may be left out of this step
for time. The plain build's emission is not run separately: it is taken to be a part of the debug build's, which
costs the same to emit. The test SHALL fail if fewer than a quarter of the mutants reach C++ generation. A failure SHALL print the
seed and the mutated input's location so it can be reproduced.

#### Scenario: Parser panic found
- **WHEN** a mutated program makes the parser panic
- **THEN** the test fails and prints the program, the mutation number and the seed

#### Scenario: Code generator panic found
- **WHEN** a mutated program that the front end accepts makes lowering or C++ generation panic
- **THEN** the test fails and prints the program, the mutation number and the seed

#### Scenario: Same run twice
- **WHEN** the test is run twice on the same tree
- **THEN** it checks the same mutated inputs

### Requirement: Built-in coverage
Every built-in function and every built-in statement that `sema` compiles SHALL be used in at least one program of
`tests/corpus/slice.list` (so its output is compared with the old compiler's in tier 2) and in at least one
front-end test that pins it in tier 1: a `typed` test for a function (its result type and argument conversions),
an `ir` test for a statement (its slots, places and items). `cargo test` SHALL fail and name the built-in when
either is missing. For a built-in that no test runs, the slice program SHALL hold it as code that is compiled and
not reached, and the built-in SHALL also have a call-site program for each of its forms; the list of such
built-ins SHALL be `tests/never_run.list` (`testing/coverage`, "The list of built-ins no test runs"), and
`cargo test` SHALL fail when one of them has no call-site program or is no built-in that `sema` compiles.

#### Scenario: Built-in added without a slice program
- **WHEN** `sema` starts compiling a built-in that no slice program calls
- **THEN** `cargo test` fails and names that built-in

#### Scenario: Built-in added without a typed test
- **WHEN** `sema` starts compiling a built-in that no `typed` front-end test calls
- **THEN** `cargo test` fails and names that built-in

#### Scenario: Statement added without an ir test
- **WHEN** `sema` starts compiling a built-in statement that no `ir` front-end test uses
- **THEN** `cargo test` fails and names that statement

#### Scenario: Window built-in without a call-site program
- **WHEN** `sema` starts compiling a window built-in that no program of `tests/callsite/` uses
- **THEN** `cargo test` fails and names that built-in

#### Scenario: LPRINT without a call-site program
- **WHEN** the call-site programs of `LPRINT` are taken out of `tests/callsite/`
- **THEN** `cargo test` fails and names `LPRINT`

#### Scenario: A desktop image without a call-site program
- **WHEN** the call-site programs of `_SCREENIMAGE` are taken out of `tests/callsite/`
- **THEN** `cargo test` fails and names `_SCREENIMAGE`

#### Scenario: A listed name that is no built-in
- **WHEN** `tests/never_run.list` names `_NOSUCH`
- **THEN** `cargo test` fails and names `_NOSUCH` as listed and no built-in that `sema` compiles

### Requirement: Real programs compile
`cargo test` SHALL require of every program under `tests/programs` that the front end reports no diagnostic
for it other than a lint warning (spec `compiler/lints`), and that it is lowered, validated and emitted as C++
fragments. A test that needs the reference clone SHALL build the executable of each such program and SHALL NOT run
it.

#### Scenario: The game compiles
- **WHEN** `cargo test` runs
- **THEN** Civil War Strategy has no diagnostic other than lint warnings, marked or not, and its C++ fragments are
  written

#### Scenario: A built-in is taken out
- **WHEN** a change makes the front end report "not supported yet" for a line of Civil War Strategy
- **THEN** `cargo test` fails and names the program and the line

#### Scenario: The game builds
- **WHEN** the test that needs the clone is run
- **THEN** the game's executable is built, with its icon, and the test does not start it

### Requirement: Coverage of the OpenGL table
The OpenGL routines and constants (`language/opengl`) SHALL be held apart from the built-in coverage rule: tier 1
SHALL check that the compiler's OpenGL table equals what is read from `libqb\`'s `gl.h` and that each routine's
call matches its helper in `gl_helper_code.h`, and every routine SHALL have a program in `tests/callsite/`.
`cargo test` SHALL fail and name the routine or constant when one of these is missing or differs.

#### Scenario: The table no longer equals gl.h
- **WHEN** a routine or a constant is added to, dropped from or changed in the compiler's OpenGL table by hand
- **THEN** `cargo test` fails and names it

#### Scenario: A routine without a call-site program
- **WHEN** the call-site program of `_glViewport` is taken out of `tests/callsite/`
- **THEN** `cargo test` fails and names `_glViewport`

#### Scenario: OpenGL is run
- **WHEN** tier 2 runs the verification pass list
- **THEN** the `v59` programs that draw in `SUB _GL` and read the result back run, and their output is compared
  with the old compiler's

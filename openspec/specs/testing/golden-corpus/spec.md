# testing/golden-corpus Specification

## Purpose
A fixed record of what the old compiler (QB64pe 4.7.0) does with a set of small headless programs, and a runner
that checks any compiler with qb64pe's command line against it. It is the first conformance target for the new
compiler.

## Requirements

### Requirement: Corpus layout
The corpus SHALL live in `tests/corpus/<group>/`. Each test SHALL be a `<name>.bas` with exactly one of
`<name>.output` (the program must compile, run, and print this), `<name>.err` (the program must fail to compile
with this compiler output) or `<name>.norun` (compile only; holds the reason it must not run), and MAY have a
`<name>.normalize` sidecar. A test with an `.output` MAY also have a `<name>.screen` (the state of the screen the
program must leave, spec `testing/screen-state`) and with it a `<name>.keys` (the keys it is given). Each group
SHALL have a `SOURCE.md` naming where its programs came from, the source commit and the licence.

#### Scenario: Program from QB64Fresh
- **WHEN** a reader opens `tests/corpus/runtime_comparison/SOURCE.md`
- **THEN** it names QB64Fresh's `tests/runtime_comparison/` at commit `85e6df8`, the MIT licence, `AGENTS.md`
  working rule 3, and the files that were not copied

#### Scenario: Programs are unchanged copies
- **WHEN** a corpus `.bas` from `runtime_comparison` is compared with the QB64Fresh file at `85e6df8`
- **THEN** the bytes are identical

#### Scenario: A screen program
- **WHEN** a reader opens `tests/corpus/screen/`
- **THEN** each program there has an `.output` and a `.screen`, and those that read the keyboard a `.keys`

### Requirement: Running a compiler against the corpus
`run_legacy_tests.py --suite corpus` SHALL, for each program, compile it with `-q -m -x` and no other build flags
in a fresh empty folder under the git-ignored results folder (never in the corpus folder), run the executable there with no arguments, `QB64PE_NOPROMPT=y` and a 60 s timeout, with stdin from the null
device, except on Windows, where the program SHALL run in a console of its own, with no window, whose input
receives key presses so that `END` ("Press any key to continue") returns, and compare the merged stdout and stderr with `<name>.output`
after applying `<name>.normalize`, treating CRLF as LF and ignoring trailing newlines. For a `.err` test it SHALL
require a failed compile, no executable, and compiler output equal to `<name>.err` ignoring CR characters.

#### Scenario: Matching output
- **WHEN** the old compiler is checked against a freshly recorded corpus
- **THEN** every program passes or is listed in `known_failures.txt` as `corpus:<group>/<name>` (reported KFAIL)

#### Scenario: Program writes files
- **WHEN** a program creates `rt_52_out.txt` in its working directory
- **THEN** the file is created in that program's own scratch folder, and the repo's working tree is unchanged
  after the run

#### Scenario: Program with an outside side effect
- **WHEN** `239_lprint` (which would send a page to the default printer) is checked or recorded
- **THEN** its `.norun` sidecar makes the runner compile it and require an executable, and the executable is never
  started

#### Scenario: Known failure that cannot be recorded
- **WHEN** a program is listed in `known_failures.txt` and has no `.output`, `.err` or `.norun` (it hangs, so
  nothing could be recorded)
- **THEN** the runner compiles it, does not run it, and reports it as KFAIL

#### Scenario: Hung program
- **WHEN** a program does not finish within 60 s
- **THEN** its process tree is killed and the test fails at stage `run` with detail `timeout`

### Requirement: Recording expected results
`run_legacy_tests.py --suite corpus --record` SHALL compile each selected program once with the given compiler,
run the executable twice, and write `<name>.output` or `<name>.err` only if both runs give the same normalised result. It SHALL
report programs whose two runs differ and SHALL NOT write files for them.

#### Scenario: Reproducible recording
- **WHEN** `--record` is run twice on the same compiler build
- **THEN** the second run changes no file (`git status` shows nothing new under `tests/corpus/`)

#### Scenario: Non-deterministic program
- **WHEN** a program prints `TIMER` and has no `.normalize` sidecar
- **THEN** recording reports it as non-deterministic and writes no expected file for it

### Requirement: Normalisation sidecar
A `<name>.normalize` file SHALL hold rules, one per line, as a regular expression, a tab, and a replacement;
lines starting with `#` are comments. The runner SHALL apply the rules in order to each output line before
comparing and before recording.

#### Scenario: Clock value
- **WHEN** `234_timer_value` prints `timer: 51234.56 ` (with the trailing space `PRINT` adds after a number) and
  its sidecar maps `^timer: *[0-9.]+ *$` to `timer: <TIMER>`
- **THEN** the recorded and compared line is `timer: <TIMER>`

### Requirement: Recorded files hold no local data
Recorded `.output` and `.err` files SHALL contain no absolute local paths, user names or host names
(`AGENTS.md` rule 2), and SHALL be stored byte-exact by git (`-text` in `.gitattributes`).

#### Scenario: Machine-dependent value
- **WHEN** `212_environ_dollar` prints the length of `PATH`, which differs between machines
- **THEN** its sidecar replaces the number, and the recorded file is the same on any machine

#### Scenario: Local path in output
- **WHEN** a recorded output contains a drive-letter path or the user's name
- **THEN** it is masked by a `.normalize` rule before the file is staged

### Requirement: Optimiser-dependence report
`run_legacy_tests.py --suite corpus --cpp-opt` SHALL build with `-f:OptimizeCppProgram=true` and compare against
the same expected files. `tests/corpus/README.md` SHALL list the programs that fail in this mode, one line each with
the differing behaviour.

#### Scenario: LONG overflow
- **WHEN** the corpus is checked with `--cpp-opt` against the old compiler
- **THEN** `verification/v11_wrap_o2` fails (its LONG overflow result differs from the default build) and is
  listed in `tests/corpus/README.md`

### Requirement: Standard input sidecar
A corpus program MAY have `<name>.stdin`. `run_legacy_tests.py --suite corpus` SHALL then run the executable with
its standard input read from a copy of that file, byte for byte, when checking and when recording, for the old and
the new compiler alike; every other rule of the run (the scratch folder, the timeout, the comparison) SHALL stay
as it is. A program without the sidecar SHALL run exactly as before. A program with the sidecar SHALL end with
`SYSTEM`, and its `.stdin` SHALL hold an answer for every input statement it runs: the old compiler's program
waits for ever at `END`'s "Press any key to continue" and when its input has run out.

#### Scenario: Program that reads a line
- **WHEN** a program does `LINE INPUT s$: PRINT "["; s$; "]"` and its `.stdin` holds the line `abc`
- **THEN** the run prints `[abc]`, with either compiler

#### Scenario: Input runs out
- **WHEN** a program asks for more input than its `.stdin` holds
- **THEN** the run fails with a timeout, with either compiler (the program waits for more input), and nothing is
  recorded for it

#### Scenario: No sidecar
- **WHEN** the corpus is run after this change with no `.stdin` file present
- **THEN** every program's result is the same as before the change

### Requirement: The runner's rules are tested
The rules by which `run_legacy_tests.py` decides that a corpus program passes, and what `--record` writes, SHALL be
covered by tests of the runner itself (`tools\legacy_tests\test_run_legacy_tests.py`) that need no compiler, no
reference clone and no C++ build, and that run in CI with tier 1: the normalisation of program output and of
`.err` text, the rule for a rejection by a compiler other than `qb64pe`, `.normalize` files, the `--list` and
known-failures files, and for one corpus program every outcome (equal and different output, each kind of `.err`
result, `.norun`, `.stdin`, a known failure without an expected file, a failed or timed-out run, and `--record`
with equal runs, with differing runs and with a rejection). A change to one of these rules SHALL come with a
change to its test.

#### Scenario: A broken comparison is noticed
- **WHEN** the runner is changed so that a bare CR in a program's output no longer counts, or so that the two runs
  of `--record` need not be equal
- **THEN** `python -m unittest discover -s tools/legacy_tests -p "test_*.py"` fails

#### Scenario: Runs without a compiler
- **WHEN** the tests run on a machine with Python and neither `qb64pe` nor `qb64rust`
- **THEN** they pass

### Requirement: Data files beside a program
A folder `<name>.files` beside a corpus program SHALL be copied, with everything in it, into the folder the
program is compiled and run in, before it is compiled, for a run and for a recording and with either compiler.
The files SHALL be part of what the pass cache compares: a program whose data file changed is run again. The
folder beside a program that does not run (one with an `.err` or `.norun` file) SHALL be an error in the test.
Git SHALL store the files byte for byte.

#### Scenario: A program that loads a file
- **WHEN** `g07_mountains.bas` runs `BLOAD "mtn.vga", VARPTR(mtn(1))` and `g07_mountains.files\MTN.VGA` exists
- **THEN** the program finds the file with either compiler and passes by the state of its screen

#### Scenario: A changed data file
- **WHEN** a program passed with `--pass-cache`, then a file of its `.files` folder changes
- **THEN** the next run with `--pass-cache` runs the program again

#### Scenario: Data files beside a program that does not run
- **WHEN** a program has an `.err` file and a `.files` folder
- **THEN** the runner reports a failure of the test that names the two

### Requirement: The run-time trace of divergences
A program built by the new compiler SHALL, when the environment variable `QB64RUST_DIVERGENCES` names a file,
append the line `D-0nn` to it the first time in a run that it takes the path of row D-nn of `DIVERGENCES-QB64PE.md`, for
every row with a run-time path, and SHALL write nothing without the variable. The runner SHALL set the variable for
every run of the corpus and compile suites, and SHALL fail a program whose trace names a row its
`<name>.divergences` file (one `D-0nn` per line, `#` comments) does not list.

#### Scenario: A row the program does not list
- **WHEN** a corpus program stores into `a(9).m` for `DIM a(3)` of a user type and has no `.divergences` file
- **THEN** its output may equal the recording, and the runner still fails it with the stage "divergences", naming
  `D-004`

#### Scenario: A listed row
- **WHEN** the same program has a `.divergences` file that lists `D-004`
- **THEN** it passes

#### Scenario: Once per row
- **WHEN** a program takes the path of D-006 in a loop of a thousand passes
- **THEN** the trace holds one line `D-006`

#### Scenario: Without the variable
- **WHEN** the program runs without `QB64RUST_DIVERGENCES`
- **THEN** it writes no trace file and its output is the same

### Requirement: Runs of the new compiler share the reference clone
The runner, `callsite.py` and the CLI tests that build SHALL take the lock of the reference clone alone for a run
that uses `qb64pe.exe` in the clone (`callsite.py` among them). A run that builds with the new compiler only
SHALL take no lock of the clone (it reads only the clone's toolchain and the files `DECLARE LIBRARY` names, which
no compile writes), unless it runs programs in the clone's own test folders: then it SHALL take it shared. A run
that needs the clone's lock SHALL stop with exit code 3, or wait with `--wait`, while another holds it. A run of
the new compiler SHALL name the objects' lock in `QB64RUST_OBJECTS_LOCK` for every compile, and the driver SHALL
then take that lock around each `make`: shared when the copy's libqb objects for the build's flags are up to
date, alone otherwise. A run started in a git worktree of this repo SHALL take the lock files of the main
checkout.

#### Scenario: Two runs of the new compiler
- **WHEN** the CLI tests that build are running and a corpus run of `qb64rust` starts
- **THEN** the corpus run goes ahead without waiting

#### Scenario: A run of the old compiler
- **WHEN** the CLI tests that build are running and a corpus run of `qb64pe` starts without `--wait`
- **THEN** the corpus run of `qb64pe` goes ahead without waiting

#### Scenario: Programs in the clone's folders
- **WHEN** a compile-suite run of `qb64rust` on the clone's `tests\compile_tests` is running and a corpus run of
  `qb64pe` starts without `--wait`
- **THEN** the run of `qb64pe` stops with exit code 3

#### Scenario: Two runs of the old compiler
- **WHEN** a corpus run of `qb64pe` is running and a verification run of `qb64pe` starts without `--wait`
- **THEN** it stops with exit code 3

#### Scenario: A missing object
- **WHEN** a build's flags need a libqb object the copy does not have
- **THEN** the driver builds it holding the objects' lock alone, and a build that holds it shared waits until
  then

#### Scenario: A run in a worktree
- **WHEN** a corpus run of `qb64pe` is running in the main checkout and a run of `qb64pe` starts in a worktree
  without `--wait`
- **THEN** it stops with exit code 3

### Requirement: A failure beside other builds runs again alone
With the new compiler and `--jobs` above 1, the runner SHALL run each program that failed once more after the
others and report both outcomes. A program that passes then SHALL count as passed; the run SHALL fail unless the
program is timing-sensitive (a screen program, or one whose source names a statement that waits in real time,
reads the clock, plays sound, or reads the keyboard or the mouse while it runs).

#### Scenario: A timing-sensitive program
- **WHEN** a program that plays a sound fails with `--jobs 8` and passes alone
- **THEN** it counts as passed, a note names it, and the run does not fail on its account

#### Scenario: Another program
- **WHEN** a program that only prints fails with `--jobs 8` and passes alone
- **THEN** it counts as passed, a note names it, and the run fails

### Requirement: A program marked to run alone
With `--jobs` above 1, a program with an `.alone` sidecar beside its `.bas` (one line: why it must not run beside
others, such as the gigabytes of memory it needs) SHALL run after all the other programs of the run, one at a
time. With one job the order SHALL NOT change.

#### Scenario: Two programs that need much memory
- **WHEN** `verification\v63_g2_reassign_large_string` and `v63_g3_concat_over_2gb`, each with an `.alone`
  sidecar, run in a verification run with `--jobs 8`
- **THEN** they start after every other program of the run has finished, and the second starts after the first
  has finished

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

### Requirement: Programs the pass cache never serves
A program with an `.external` sidecar beside its `.bas` (one line: why its result depends on the clock, a
device, the network, sound or the desktop) SHALL run on every run that reaches it. A failed program SHALL never
be remembered as passed.

#### Scenario: A failure is not remembered
- **WHEN** a program fails with `--pass-cache` and the list runs again with nothing changed
- **THEN** the program runs again

#### Scenario: A screen program
- **WHEN** a screen program with an `.external` sidecar passed and the list runs again with nothing changed
- **THEN** it is built and run again

### Requirement: Network programs stay off a Windows host
A program whose `.external` sidecar starts with `network:` SHALL NOT be built or run on a Windows host. A program
that opens a port makes Windows Defender Firewall ask the user, and each new build asks again. The runner SHALL
report such a program as SKIP, naming why. It SHALL run it when `QB64RUST_ALLOW_NETWORK=1` (set by `check` in the
suites VM), when `CI=true`, and on Linux. `--check-list` and `--rejudge` SHALL count such a SKIP as neither a pass
nor a failure. Every program of the corpus, `verification\` and the upstream copy that calls `_OPENHOST` or
`_OPENCLIENT` SHALL have such a sidecar (`AGENTS.md` working rule 6, 2026-11-05).

#### Scenario: The slice list on the host
- **WHEN** `just quick` runs the slice list on Windows
- **THEN** `s139_net_errors`, `s140_url` and `s141_tcp_loopback` are reported SKIP, and the run does not fail

#### Scenario: The same list in the suites VM
- **WHEN** `check full` runs the slice list in the suites VM
- **THEN** the three programs are built, run and judged

#### Scenario: A network program without its sidecar
- **WHEN** a corpus program calls `_OPENHOST` and has no `network:` sidecar
- **THEN** `inputs::network_programs_are_marked` fails, naming it

### Requirement: Clipboard programs stay off a Windows host
A program whose `.external` sidecar starts with `clipboard:` SHALL NOT be built or run on a Windows host. It would
overwrite the user's clipboard, and Windows' clipboard history can hold the clipboard open just after a write, so
that the program reads its own copy back and fails now and then. The runner SHALL report such a program as SKIP,
naming why. It SHALL run it when `QB64RUST_ALLOW_CLIPBOARD=1` (set by `check` in the suites VM), when `CI=true`,
and on Linux. `--check-list` and `--rejudge` SHALL count such a SKIP as neither a pass nor a failure, as for a
network program (`DECISIONS.md` 2026-11-07).

#### Scenario: The verification list on the host
- **WHEN** the verification list runs on a Windows host
- **THEN** `v49_d_clipboard` and `v31_x01_accepted` are reported SKIP, and the run does not fail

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

### Requirement: The build cache keys on what make reads
With `QB64RUST_BUILD_CACHE` set, the driver SHALL key a build on its fragments, the copy's `qbx.cpp` and
`Makefile`, its settings, the clone's toolchain executables, and the size and time of each file under the copy's
`internal\c` that no build writes. The files a build writes there (libqb objects and archives, `.tmp` files)
SHALL NOT be part of the key, and nothing a compile with `qb64pe.exe` writes in the clone SHALL be.

#### Scenario: A compile with the old compiler
- **WHEN** a program was built with the build cache, `qb64pe.exe` then compiled a program in the clone, and the
  program is built again
- **THEN** the build is answered from the cache

#### Scenario: A libqb source changed
- **WHEN** a source or header of libqb under the copy's `internal\c` changes
- **THEN** the key changes and the program is built with `make`

### Requirement: A run tests a copy of the compiler
A run of the runner with the new compiler, and `callsite.py`, SHALL compile with a copy of the executable made at
the run's start under `target\test-bin`, named by the executable's SHA-256, and SHALL print a line naming that
hash and the time the run started. A `check` step's result SHALL rest on the fingerprint of its inputs as the
plan read them, not on the commit or on when its log was written (spec `testing/check-workflow`).

#### Scenario: A build during a run
- **WHEN** the release build is replaced while a run of the slice list goes on
- **THEN** the run's later programs are compiled by the same compiler as its first, and the next `check` plans the
  step again when the build's inputs differ

#### Scenario: The same bytes built again
- **WHEN** the release build is built again from the same inputs after a run ended
- **THEN** the step's result stands

### Requirement: The runner on Linux
`run_legacy_tests.py` SHALL run its corpus, compile, upstream and verification suites on Linux with the new
compiler, as on Windows. Executables have no extension, a program's standard input comes from the null device or its
`.stdin` file, and `QB64PE_NOPROMPT=y` is set. A suite whose programs need Windows (`DECLARE LIBRARY` of a
DLL, the Windows console) SHALL skip each with the reason, from the suite's Linux list.

#### Scenario: The slice list on Linux
- **WHEN** `run_legacy_tests.py --suite corpus --list tests/corpus/slice.list` runs on Linux with the new compiler
- **THEN** each program is built and judged, and the summary counts pass, fail, known failure and skipped

#### Scenario: A Windows-only program
- **WHEN** a program of the corpus calls `kernel32` and is listed in its suite's `known.linux.list` as `windows`
- **THEN** it is skipped on Linux with the reason `windows` and counted as skipped, not as a failure

### Requirement: Recordings per platform
A test MAY have `<name>.linux.output` or `<name>.linux.err` beside its `<name>.output` or `<name>.err` (in the
verification suite, `<name>.linux.out.txt` beside `<name>.out.txt`). On Linux the
runner SHALL judge the program against the Linux file when there is one, else against the recording shared by both
platforms. On Windows it SHALL never read the Linux files. A Linux file SHALL exist only where QB64pe's Linux build
gives another result than the recording.

#### Scenario: A comma on the console
- **WHEN** a `$CONSOLE:ONLY` program prints with commas, its `.output` holds the Windows zones and its
  `.linux.output` the Linux spacing
- **THEN** the run on Linux passes against `.linux.output`, and the run on Windows against `.output`

#### Scenario: A Linux file equal to the shared one
- **WHEN** a `.linux.output` equals the program's `.output` byte for byte
- **THEN** the runner's check of the recordings fails, naming the file to delete

### Requirement: Recording on Linux
`--record --platform linux` SHALL record with `qb64pe` built on Linux from the reference commit (its folder given by
`--qb-root`). It SHALL write `<name>.linux.output` or `.linux.err` only when both runs agree and the result differs
from the shared recording, and remove a Linux file the result no longer needs. The Linux
build of `qb64pe` SHALL be made by a script in a scratch folder, never in the reference clone.

#### Scenario: Same result as Windows
- **WHEN** a program recorded on Linux prints what its `.output` holds
- **THEN** no `.linux.output` is written, and one left by an earlier recording is removed

#### Scenario: The clone stays read-only
- **WHEN** the Linux `qb64pe` is built for recording
- **THEN** no file under the reference clone is written

### Requirement: The exit code of D-012
In every suite that compares exit codes, the runner SHALL expect exit code 1 where the recording, the `.exitcode`
sidecar or the default says 0, for a run of the new compiler's program whose trace names `D-012`. Such a run needs no
`.divergences` sidecar for `D-012`. A run whose trace does not name `D-012` SHALL be held to the recorded code as
before, and a run with `qb64pe.exe` SHALL be recorded as it exits.

#### Scenario: A recording of an untrapped error
- **WHEN** a verification program's recording ends in `Runtime error` and `exit=0`, and the new compiler's program
  prints the same, traces `D-012` and exits with 1
- **THEN** it passes, with no `.divergences` sidecar

#### Scenario: Exit code 1 without the trace
- **WHEN** a corpus program with no `.exitcode` exits with 1 and its trace does not name `D-012`
- **THEN** it fails at the exit code, as before

#### Scenario: The trace with exit code 0
- **WHEN** a program's trace names `D-012` but it exits with 0
- **THEN** it fails at the exit code

#### Scenario: Recording with the old compiler
- **WHEN** the verification suite records with `qb64pe.exe` a program that ends on an untrapped error
- **THEN** the recording holds `exit=0`, as before

### Requirement: The runner for the wasm target
`run_legacy_tests.py --platform wasm` SHALL build each program with `--target wasm` and run it with the Node
of the Emscripten SDK, on a Windows host and in the suites VM, for the corpus and verification suites.
Standard input and `QB64PE_NOPROMPT=y` SHALL be as on Linux. `--record` with this platform SHALL be refused:
there is no QB64pe build to record from.

#### Scenario: One program by name
- **WHEN** a `$CONSOLE:ONLY` verification program is run with `--platform wasm` on Windows
- **THEN** it is built to `.js` and `.wasm` in its work folder, run under Node, and judged

#### Scenario: Several at a time from a list
- **WHEN** the suite runs with `--platform wasm --jobs 4 --list <file>`
- **THEN** the programs of the list are built and run four at a time, as for the other platforms

#### Scenario: Recording
- **WHEN** `--record --platform wasm` is given
- **THEN** the runner exits with a usage error that says the wasm target has no recordings of its own

### Requirement: What a wasm run is judged by
With `--platform wasm` a program SHALL be judged against its Linux file (`<name>.linux.output`,
`.linux.err`, `.linux.out.txt`) when there is one, else against the shared recording, with the rules a Linux
run is judged by: Linux's words for libqb's own messages, and the exit status by its low 8 bits. No file
named for the wasm platform SHALL be read or written.

#### Scenario: A program with a Linux recording
- **WHEN** a console program whose `.linux.output` holds the Linux console's comma spacing runs with
  `--platform wasm`
- **THEN** it is judged against `.linux.output`

### Requirement: The wasm known list
Each suite MAY have `known.wasm.list`, in the format of `known.list`, read beside the shared `known.list` and
the suite's `known.linux.list`. Every line's reason SHALL start with one of: `target`, `float`, `clib`, `width`,
`node`, `varies`, `open`. A program listed as `target` SHALL be skipped, not run.

#### Scenario: What the reasons mean
- **WHEN** a program is put on the list
- **THEN** its reason is `target` if the compiler rejects it for this target, `float` for a float result or
  conversion that depends on the machine (a `_FLOAT` value, a float converted to an integer outside its range),
  `clib` for text or a value from the C library, `width` for what this target is, a 32-bit one that is not Linux
  (`$IF LINUX`, `$IF 32BIT`, `_OS$`, an index or a size past 32 bits, a size or a value that comes from a
  pointer's 4 bytes), `node` for what Node presents differently (the console, the environment, the file system),
  `varies` as in the other lists, and `open` if it is not explained yet

#### Scenario: A window program
- **WHEN** a program without `$CONSOLE:ONLY` is not on the list and the suite runs with `--platform wasm`
- **THEN** it is built with a page and run in headless Chrome, and judged by its recordings as a console program
  is

#### Scenario: No Chrome
- **WHEN** a window program is built for `--platform wasm` where `tools\wasm\browser.mjs --find-chrome` finds no
  Chrome or Edge
- **THEN** it is built, then counted as SKIP with the runner's `BROWSER_SKIP` detail, not run and not a failure

#### Scenario: A reason outside the set
- **WHEN** a line of `known.wasm.list` gives the reason `later`, `offset` or `window`
- **THEN** the runner's check of the lists fails and names the line

#### Scenario: A listed program that passes
- **WHEN** a program listed as `float` gives its recorded output
- **THEN** the run reports it as a new pass, as for the other known lists

### Requirement: The wasm slice list
`tests\wasm\slice.list` SHALL name a few programs for each kind, of the corpus and verification suites, that together
cover: printing numbers of each type, strings, a file read and written, standard input, `ON ERROR`, a run-time
error's exit status, `TIMER` or `_LIMIT`, `ON TIMER`, and window programs run in a page: graphics, images,
fonts and keys. Every program on it SHALL pass with `--platform wasm`.

#### Scenario: The list on the host
- **WHEN** the list is run with `--platform wasm` on a Windows host with the SDK
- **THEN** every program passes, each window program in a headless browser; no window opens on the screen and
  no network port is opened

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

### Requirement: Coverage records in the pass cache
`--coverage` SHALL combine with `--pass-cache` in the corpus, compile and verification suites. A pass SHALL then
be remembered with the coverage record of its run. A program served from the cache SHALL add that record to the
`--coverage` file. A coverage build and an ordinary build of one program SHALL never share a pass.
`--libqb-coverage`, `--trace-values`, `--call-trace` and `--sanitize` SHALL still not combine with `--pass-cache`.

#### Scenario: A served program's record
- **WHEN** the corpus suite passes with `--coverage` and `--pass-cache`, and runs again with nothing changed and a
  new `--coverage` file
- **THEN** the new file holds the same set of records as the first

#### Scenario: A pass without coverage
- **WHEN** a program passed with `--pass-cache` alone and then runs with `--coverage` too
- **THEN** it is built and run

### Requirement: The pass cache refreshed
With `--pass-cache-refresh`, a run SHALL build and run every program, serving none from the pass cache. It SHALL
remember each pass as a usual run does, and SHALL remove the remembered pass of a program that fails.

#### Scenario: A stale pass
- **WHEN** the cache holds a pass of a program, the program fails in a run with `--pass-cache-refresh`, and the
  list then runs with `--pass-cache` alone
- **THEN** the program is built and run in the second run too

#### Scenario: The cache after a refresh
- **WHEN** every program passes in a run with `--pass-cache-refresh` and the list runs again with `--pass-cache`
- **THEN** no program but the `.external` ones is built or run

### Requirement: A pass list judged from a run with the pass cache
`--check-list` and the count blocks SHALL accept a whole run that used the pass cache, and SHALL count a program
served from it as passed. The count block SHALL say how many programs were not run.

#### Scenario: A served program on the pass list
- **WHEN** a whole verification run served `v01_numeric` from the pass cache and `--check-list` judges
  `pass.list` from its results
- **THEN** `v01_numeric` counts as passed

### Requirement: The system toolchain in a pass key
Where the toolchain is the system's, as on Linux, the toolchain part of a pass key SHALL change when the C++
compiler, `make` or the C library is upgraded.

#### Scenario: g++ upgraded in WSL
- **WHEN** the Linux slice passed with `--pass-cache` and `g++` is then upgraded to another version
- **THEN** the next run builds and runs every program of the list

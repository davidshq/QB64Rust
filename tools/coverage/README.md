# Coverage of a program's runs

`coverage.py` reports which lines of a program its runs executed, from the counts a coverage build of the new
compiler writes, and checks Civil War Strategy's against the list of the lines its scripts do not reach (OpenSpec
change `cws-whole-game`, design D1 and D2; spec `testing/coverage`).

`builtin_runs.py` reports which built-ins the test runs reach, from the names in the same counts, and holds them
to `tests\never_run.list` (OpenSpec change `m4-coverage-review`; below, "The built-ins reached").

`libqb_coverage.py` reports which of libqb's own lines, branches and functions the test suites run, from clang's
source-based coverage of libqb (OpenSpec change `libqb-coverage`; below, "libqb's coverage"). `libqb_lcov.py`
holds its parts that the test runner shares.

```
python tools/coverage/coverage.py --check                  # run every script of g12_game with coverage, then check
python tools/coverage/coverage.py --check <counts>...      # check counts made earlier
python tools/coverage/coverage.py <counts>...              # merge and report, no check
python tools/coverage/builtin_runs.py [--check] <counts>... # the built-ins run and not run; with the list's check
python tools/coverage/libqb_coverage.py --run [--list <file>] # run the suites with libqb's coverage, then report
python tools/coverage/libqb_coverage.py <records>...        # report on records made earlier
python tools/coverage/libqb_coverage.py --unit              # run libqb's unit tests with coverage, then report
python -m unittest discover -s tools/coverage -p "test_*.py"   # their own tests
```

## The counts

`qb64rust --coverage` builds a program with a counter before each source statement (`crates\codegen-cpp\src\
coverage.rs`, `crates\README.md`). When the program exits with `QB64RUST_COVERAGE` naming a file, it appends one
record:

```
coverage 2
file	0	<FNV-1a 64 of the file's bytes, 16 hex digits>	g12_game.bas
<file>	<line>	<column>	<count>	<names>        one line per statement, unrun ones included
end
```

`<names>` are the built-ins the statement calls, space-separated, empty for none (`builtin_runs.py`, below;
design D1 of `m4-coverage-review`). A name is the statement's that holds it innermost, so a name in an `IF`
block's body is its body statement's, not the `IF`'s. A record of version 1 (`coverage 1`, before that change)
has no fifth field; both are read.

A statement's column is where it starts; 0 for a statement the lowering made on another line than its span (a
`CASE`'s test). A loop's bottom (a `FOR`'s step, the test or jump of `LOOP` or `WEND`) starts at its `NEXT`, `LOOP`
or `WEND`, so a one-line loop counts its top and bottom apart. Statements at one position share a line. The jumps the lowering adds for an `IF` or a `CASE` have
none, so a line counts as run only when its own statements ran.

## The report

The records are merged (any number of files, any number of records in each). Each file a record names is read
from the main file's folder (`--program`, default `tests\corpus\screen\g12_game.bas`) and its hash compared: a
record of another text stops the tool with a message naming the file, and nothing is reported. Each line with a
statement is then **run** (every statement that starts on it ran), **partly run** (the columns that did not run
are named), or **not run**. The report gives the totals per file, the lines not run as ranges, and the partly run
lines.

## The check

`--check` holds the main file to `tests\programs\civil-war-strategy.unreached` (`--unreached`), beside the game's
folder, which is a byte-for-byte copy and takes no file of ours. The copy `g12_game.bas` keeps the game's line
numbers, so its lines are `CWSTRAT.BAS`'s. One entry per line:

```
<line>[:<column>,<column>...]<TAB><reason>[ <more>]
```

with the columns of the statements that do not run for a partly run line. `#` starts a comment line. The reasons:

| Reason | Meaning |
|---|---|
| `edit` | removed by an edit of the copy (`tools\screen\cut_game.py`); may hold no statement in the copy |
| `file` | a file the game does not ship |
| `dead` | no path reaches it; say why after the reason |
| `input` | input the screen-state check cannot give |
| `bug` | a bug of the game that ends or hangs it |
| `rare` | reachable, but only in a state of the game no script creates; name the state after the reason (`DECISIONS.md` 2026-10-19). Write a script first where a branch is large |

It fails on a line with a statement that is not run in full and not listed; on a listed line that ran in full,
or whose listed columns are not the ones that did not run (so the list only shrinks); on a line of another reason
than `edit` that holds no statement; and on a reason outside the table.

Without counts files, `--check` makes them first: it runs the corpus runner on every test of the program
(`--category screen --glob "g12_game.*" --coverage <file>`, `tools\legacy_tests\README.md`): its own keys file
and each script `g12_game.<script>.keys`, built once with `--coverage` and the screen-state file, with the build
cache, into `target\coverage\`. The counts go to `target\coverage\g12_game.txt`. A script that fails fails the
check too: its states differ from the old compiler's, and its counts may stop short. Nothing of the old compiler is
needed: which lines run is the same for both builds while their states agree, and the scripts compare the states.

## The built-ins reached

`builtin_runs.py` merges the records of any number of runs of any programs, of the suites' runs with
`--coverage` (`tools\legacy_tests\README.md`; corpus, verification and compile). No source is read, so no hash is
checked. Each built-in a record names is **run** when a statement that names it ran at least once, else **not
run**; the report gives the totals and each built-in not run with the programs that hold it. It is a measure by
name: a name in a statement that ran counts as run though its own call was skipped (the other side of `_IIF`).
The OpenGL routines are no rows of the built-in tables, and no record names them.

`--check` holds the counts to `tests\never_run.list` (`--list`), one built-in per line:

```
<name><TAB><reason>[ <note>]
```

`#` starts a comment line. The reasons:

| Reason | Meaning |
|---|---|
| `desktop` | the desktop, a window not the program's, the clipboard, or the console the program shares |
| `printer` | a page printed on the default printer |
| `keyboard` | the machine's keyboard state, or its bell |
| `person` | a dialog waits for a person's answer |
| `compiler` | another compiler is started (`CHAIN`) |
| `sandbox` | run only in the sandbox family, `tests\sandbox\`, in Windows Sandbox (`tools\sandbox\README.md`; OpenSpec change `desktop-sandbox`, design D6) |

A `sandbox` row is, for the suites run on the host, like any other: the check fails if one runs there. The sandbox
family's runner holds the other side: it fails when a `sandbox` row ran in none of its programs.

It fails on a built-in not run and not listed; on a listed one that ran (so the list only shrinks); on a listed one
that no record names (the counts are of a part of the suites, or no program holds it any more); on a line of
the list that is not of that form (only an empty line is skipped); and on a built-in of `sema`'s tables that no
record names, listed or not, as one held only where no statement is counted (a `CONST`). The tables are read from
the text of `crates\sema\src\builtins.rs` (`--table`), one row per line, a form tier 1 holds. Tier 1 holds the same list to the built-ins `sema` compiles and wants a
call-site program for each (`crates\driver\tests\it\inputs.rs`). It runs at a merge into `main`, on the counts of the
three full suites (`AGENTS.md` working rule 6).

## libqb's coverage

This measures libqb, the C++ runtime, not the BASIC program. Windows only: it needs the llvm-mingw toolchain's
`llvm-profdata`, `llvm-cov` and `llvm-cxxfilt`.

- **The build.** `qb64rust --libqb-coverage` builds a program against libqb compiled with clang's
  `-fprofile-instr-generate -fcoverage-mapping` (`crates\README.md`). Those objects go in a folder of their
  own, `libqb\build\windows-coverage-<key>\`, beside the ordinary build's. An ordinary build never uses
  them, and its build keys stay as they were. Only libqb is counted, not the program's own code.
- **The runs.** The test runner's `--libqb-coverage <file>` (`tools\legacy_tests\README.md`; corpus, compile and
  verification) builds every program that way and runs it with `LLVM_PROFILE_FILE` set. After each run it turns
  the counts into lcov (`llvm-profdata merge`, `llvm-cov export`) and appends one record to the file: the lines,
  branches and functions of libqb that ran, by file under `internal/c/`. The format is in `libqb_lcov.py`'s
  docstring. A run that wrote no counts (killed by its timeout, or a crash) gives a record that says so.
- **What is counted.** libqb's own code, and QB64pe's code under `parts\` (such as `parts\video\font\font.cpp`).
  The libraries of other projects are left out: the folders and files of `libqb_lcov.THIRD_PARTY`, taken from
  `libqb\licenses\README.md`. A test checks that each of them exists.
- **The report.** `libqb_coverage.py` merges the records. A line, branch or function counts as run when any
  record has it run. `target\coverage\libqb\report.txt` gives each file's totals, its functions no run reached
  (demangled), and its lines not run as ranges.
- **The summary.** A whole run (`--run` without `--list`) also writes `tests\libqb\coverage.md`, which is
  committed: the commit, the runs, and one row per file of lines, branches and functions run. How much ran never
  fails the tool. It fails when a suite's run failed or a record cannot be read; the summary then names the suites
  that failed, since their counts may be partial (`--failed <suite>` when it is written again from the records).
- **The `check` steps.** `libqb-coverage` runs the corpus, compile and verification suites whole, the merge's
  three, in the suites VM: `just check libqb-coverage --where vm`. `libqb-coverage-rerun` runs only the programs
  of `tests\libqb\coverage-rerun.list`, one `<suite> <program>` per line, and writes no summary. Both run only
  when named (`tools\check\README.md`).
- **The unit tests.** `libqb_coverage.py --unit` (the `check` step `libqb-unit-coverage`) measures libqb's unit
  tests alone. It runs `tools\libqb\unit_tests.py --libqb-coverage`, which builds each test program to count
  libqb's code and writes one record per program, named `unit/<name>`. The report is
  `target\coverage\libqb-unit\report.txt`. The summary `tests\libqb\unit-coverage.md`, which is committed, has
  one row for each libqb file a test program is written for (`WHOLE_PROGRAMS` and `PROGRAMS` in
  `unit_tests.py`): its test programs and what they run of it. A file gets no row for code the tests only pass
  through, and the suites' counts are not in it. The step fails when a file with a row has no line counts, since
  the build then lost them; `qbx.cpp` is left out, as it is compiled from a copy outside libqb and never
  counted. libqb's cleanup reads it: a file moves only when its row shows
  that its tests cover it (`docs\LIBQB.md`).

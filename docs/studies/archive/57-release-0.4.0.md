# 57 — The release of QB64Rust 0.4.0

**Status:** open until `vscode-v0.4.0` is released. Written 2026-11-30. The user answered §6 on 2026-11-30.

**Question:** what must be checked before the next release, so that it ships no bugs and nothing half-built?
The user asked for a plan from a release engineer and the panel (2026-11-30).

## 1. Where the release stood on 2026-11-30

- The last release is the tag `vscode-v0.3.0`, of 2026-11-07. There are 73 commits since. `Cargo.toml` and
  `vscode\package.json` say 0.3.0, and `vscode\CHANGELOG.md` has an "Unreleased" section.
- Branch `after-pr-29` is 7 commits ahead of `main`. It has 9 edited spec files that are not committed.
- The OpenSpec change `extensions-switch-enum` is a proposal only: 0 of its 25 tasks are done, and its folder is
  untracked.
- The numbers in `STATUS.md` are from pull request 30, of 2026-11-14. Later work: the wasm target,
  `qb64rust serve`, `qb64rust init`, the call stack in runtime errors, UTF-8 source files, the five libqb fixes.
- The release has never been checked on a machine with no QB64pe (`SOMEDAY.md`, P2 "release"; postponed by the
  user on 2026-10-28).
- Known failures: `tests\verification\known.list` has 56 entries, `known.wasm.list` 238,
  `known.linux.list` 33, `tests\corpus\known.linux.list` 26 and `tests\known_clean_not_passing.list` 10.
  `STATUS.md` names two known bugs.
- The crates have no `todo!`, `unimplemented!`, `TODO` or `FIXME`.

## 2. What blocks the release

A finding blocks the release if it is one of these:

1. The compiler panics or hangs.
2. A built program crashes where QB64pe's does not.
3. A program gives a wrong result that has no row in `DIVERGENCES-QB64PE.md`.
4. A feature that `README.md`, `MANUAL.md`, `QUICKSTART.md`, `vscode\README.md` or the changelog names does not
   work.
5. An install fails.
6. A package holds a private path (`CLAUDE.md` rule 2) or lacks a license notice.

A known failure with a record does not block, and neither does a feature labeled experimental. Both go into the
release notes.

## 3. Steps

| # | Step | What it catches | Run |
|---|---|---|---|
| 1 | **Freeze scope.** The 9 spec edits are committed or set aside. `extensions-switch-enum` stays out (§6). | Half-built work in the release | None |
| 2 | **Audit the known lists.** Each entry of `tests\verification\known.list`, `tests\known_clean_not_passing.list` and the three Linux lists is sorted: a recorded divergence, harmless, or a blocker of §2. | A bug behind a "known" label | None |
| 3 | **Audit what is new since 0.3.0.** Each of the 73 commits that a user can see has a changelog entry, a page of the manual or the reference, and a recorded test. | A feature without documents or tests | None |
| 4 | **Audit the documents' claims.** Each feature that the four documents of §2 item 4 name is traced to a test. | A claim the release does not keep | None |
| 5 | **Fuzz the front end** with the targets of `just fuzz`. | A compiler panic on bad input | Host; the length is named before the run |
| 6 | **Fix the blockers** of steps 2 to 5, each with its usual records. | | By finding |
| 7 | **Merge into `main`**: `just merge` in the suites VM, and the review of QB64pe's commits since `35f943174`. | A regression on Windows or Linux | Suites VM |
| 8 | **Build a release candidate.** The version is already 0.4.0: it is asked about and set when the merge of step 7 starts (`CLAUDE.md` working rule 7). Then `release-vsix.yml` is started by hand. Started so, it publishes nothing and keeps the four files. | A packaging fault | CI |
| 9 | **Check the four files.** Each is scanned for private paths and checked by `tools\licenses\check.py`. The games are built with the candidate's `qb64rust` and played by their `tests\play.py`, except Civil War Strategy, which uses `ENUM` since its commit `5915138` (user, 2026-11-30); the original game is `tests\programs\civil-war-strategy`, which the suites run. | Private data, a missing notice, a regression in a real program | Host |
| 10 | **The clean-machine check.** On a Windows VM and a Linux VM with no QB64pe and no toolchain: install the `.vsix` and the compiler download, fetch the toolchain, then build, run and debug a program. Also an upgrade from 0.3.0, with a project that has a `build` folder. | An install fault that no suite sees | VMs; the user for the VS Code part |
| 11 | **Tag.** The user pushes `vscode-v0.4.0`. Then the release's four assets are checked, and `..\qb64rust-website` is built at the tag. | | CI |

The tag must be on the commit that passed step 7, because `release-vsix.yml` does not repeat the integration
tests on a tag. A fix after step 7 means its tests again, sized to what it touches.

## 4. Findings

Filled in as the steps are done. A finding names its step, its program or file, and whether it blocks.

### Step 2, the known lists (2026-11-30): no blocker

- **`tests\verification\known.list`, 56 entries.**
  - 10 name a `DIVERGENCES-QB64PE.md` row (D-004, D-016, D-019, D-020, D-031, D-037, D-050 twice, D-061, D-063).
  - 5 vary with the sound device or with time (`v29_b`, `v39_a`, `v39_b`, `v46_a`), in QB64pe's build too.
  - 4 are `$VERSIONINFO` programs whose executable does not start with QB64pe (`v40_g2`, `g3`, `g4`, `g6`). Here
    they are compile errors, which `DIVERGENCES-QB64PE.md` records under D-023.
  - 34 are "not supported yet": a compile error with that message, for a form QB64pe accepts. Each has a row in
    `SOMEDAY.md`, "Deferred QB64pe features". Most are `VARPTR`, `VARSEG`, `_OFFSET` and `_MEM` of rare places.
    One was met by a real program: `CALL INTERRUPT` and `CALL INTERRUPTX` (`v66_c25`, `c26`; World War 2's
    `MouseDriver`).
  - 2 are the known bugs of `STATUS.md` (`v45_x48`, `v66_c22`). Both are about compile errors: one program that
    QB64pe rejects compiles, and one error is reported in another file.
  - `v37_x70` says "recorded elsewhere". It was not traced.
- **`tests\known_clean_not_passing.list`, 10 entries.**
  - 4 are D-052 (a division by zero is trapped), 1 is D-031 (`_COTH`), and 1 downloads a page that changed.
  - 4 never end when the program's output goes to a file: `80_print_semicolon`, `126_print_comma`,
    `187_print_comma_zones` and `251_print_chain`. `PRINT` with a comma asks the console for the cursor's
    column, which never moves, so the program prints spaces without end
    (`tools\legacy_tests\known_failures.txt`). QB64pe's programs do the same, so §2 does not make it a blocker.
    It is the one entry a user is likely to meet, with `program > out.txt`. **Fixed on 2026-11-30** (user: "fix
    it"): D-011, decided on 2026-10-08, is built as the libqb edits `d011-a` to `d011-c`, and held by the CLI
    test `print_comma_ends_when_the_output_is_no_console`. The four programs stay known failures, since QB64pe's
    programs give no recording.
- **The three Linux lists, 60 entries.** Each needs Windows, or varies or fails the same way with QB64pe's Linux
  build. Five were not measured with that build: `screen/u01_mouse_queue`, `v70_i3`, `v72_m_line_start`,
  `v72_m_line_start_r` and `v76_b1`. With no sound device, sound programs crash now and then, as QB64pe's do.
- **`tests\verification\known.wasm.list`, 238 entries.** 190 use a word the target does not have, 33 depend on
  `$IF` or a pointer's width, 6 on floating point (D-069, D-071), 3 on Node's file system, 1 on the C library
  (D-070). 5 are open: a deep recursion ends in Node's `RangeError`, not in error 256 (`v58_e01`–`e04`, `e19`).
  All are release notes (§6, answer 2).
- **The community programs** (`target\community\results.json` of 2026-11-29, before that day's last fixes):
  4,143 programs, 967 failing, no panic.
  - 66 stop at "not supported yet". 23 more stop at "name already in use", where QB64pe compiles the program
    (InForm-PE's `InFormPropertyGrid.bm`, Lance Haffner Football's `TINPUT.BAS`). `SOMEDAY.md` has their rows.
  - 1 timed out at 120 s: `qb64-pe-museum/mnrvovrfc/Demos/forceq-graph.bas`, 30,102 lines. Alone, `-z` of the
    release build takes 23 s. It is slow, not hung.
  - `README.md` says "The compiler accepts the QB64pe 4.7.0 dialect". These programs show that it does not
    accept all of it. The release notes need a "Known limits" list, or the sentence a qualifier. **Both done on
    2026-11-30** (user: "both"): the sentence in `README.md`, and "Known limits of this release" in
    `CHANGELOG.md`.

### Step 3, what is new since 0.3.0 (2026-11-30): the changelog has gaps

`vscode\CHANGELOG.md`'s "Unreleased" section is the release's notes (`vscode\scripts\check_vsix.py`). Later on
2026-11-30 the compiler's entries of every version moved to a new `CHANGELOG.md` at the root, and the notes became
both files' sections (`DECISIONS-SMALL.md`). It has 11
entries. It does not name these changes, which a user can see:

- the wasm target: "QB64: Run in Browser", web folders, `qb64rust serve`, the Emscripten SDK's install;
- the call stack in a runtime error's message;
- a source file declared UTF-8 read as code page 437;
- the crashes of strings past 2 GB and 4 GB, fixed;
- `[project] exclude` in `qb64rust.toml`;
- the lints `never-set` and `single-fraction`, the lint for PDS 7.1 functions, and the hint at `_ANDALSO`;
- the formatter's statement-line rewrites;
- QB64pe's rejections reported as errors, not as "not supported yet" marks;
- the five libqb fixes taken from QB64pe, and the fix `quickbasic-argument-errors`;
- `$USELIBRARY` headers, a library SUB and FUNCTION of one name, and the `DECLARE` rulings of 2026-11-29;
- the window's size at any display scale on Windows (D-079);
- the language reference.

Each of these is named in `MANUAL.md`, `vscode\README.md` or the reference. That was checked by searching for
the feature's name, not by reading the pages. Whether each has a recorded test was not traced commit by commit.

### Step 5, the fuzz run (2026-11-30): first run cut short, no finding

`just fuzz all 20 --jobs 4` stopped in `parse` after 7.8 minutes and 1,377 inputs with one "timeout". It was not
a slow input. libFuzzer's log says "working on the last Unit for -1 seconds" and gives 0 s as its slowest
unit: the clock of WSL stepped back. The input, 10,668 bytes, goes through `qb64rust -z` on Windows in under a
second, with ordinary syntax errors. The targets `compile` and `server` did not run, so the run is to be made
again.

The second run: `parse` 20.2 minutes, 298,198 inputs, no failure; `compile` 20.8 minutes, 215,072 inputs, no
failure. `server` stopped after 7.5 minutes and 172 inputs with the same false timeout ("-1 seconds", slowest
unit 0 s). Both timeout inputs were put through all three probes on Windows by the test
`fuzz_regression_inputs_pass_every_probe`, from a copy in `tests\fuzz\regressions\` that was then removed: they
passed in 0.04 s. `server` ran again: 20.2 minutes, 114,498 inputs, no failure. **Step 5 is done: no finding
in the three targets.**

This false timeout stopped two runs in one day. So `tools\fuzz\fuzz.py` now runs a timeout's input once more by
itself, and goes on fuzzing when it passes (user: "yes fix fuzz.py"; `DECISIONS-SMALL.md` 2026-11-30). Its
replay command, run in WSL on the two inputs, passed them in 22 ms and 66 ms.

### For step 7: four steps whose last run in the main checkout failed

`check status` on 2026-11-30 shows these. The merges of pull requests 32 and 33 ran in worktrees, so these
records may be older than a pass there. Step 7 must show each one passing, or explain it.

- `verification`, 2026-11-18: `v63_g2_reassign_large_string` printed nothing at `--jobs` and passed alone. The
  log says "find out why". Commit `067b19a8` of the same day gave it an `.alone` sidecar, since it needs about
  4.5 GB, so it now runs by itself.
- `cli`, 2026-11-22: `unit_tests::a_timeout` failed on its expected text, at "TIMEOUT loop/loop_test.bas:TestLoop
  (2.10 s)".
- `community-partial`, 2026-11-29: `QB64GuiTools`' `MultiWinDemo.bas`, which is on `pass.list`, timed out. The
  run also found 129 passes that the list does not have. A run of `qb64-pe-museum` alone on 2026-11-30 passed:
  519 programs, 0 regressions, 32 passes that the list does not have.
- `sandbox`, 2026-11-03: `notifypopup_err` ended at the per-program limit.

### Step 7, `just merge` at `a3f127a9` (2026-11-30): one stale file

The run started at 14:05 in the worktree `..\QB64Rust-full`.

- `verification-whole`, 55 minutes: 4,457 pass, 56 known, 1 failing. The failure is
  `v80_a2_quickbasic_screen_errors [fixes on]`. Commit `38d4e185` gave it the file
  `tests\verification\fixed\v80_a2_quickbasic_screen_errors.out.txt`, which expects error 5 for `COLOR 1` in
  `SCREEN 2` and for `WIDTH 60` with the fixes on. On 2026-11-29 the user ruled that QB 4.5's `COLOR` and `WIDTH`
  limits are not a fix but a `SOMEDAY.md` row (`DECISIONS.md`). So with every fix on the program prints QB64pe's
  recording, as it should. **Fixed:** the file now holds that recording, and both halves pass. A file equal to the
  recording still holds that no fix changes these statements.
- Three programs timed out at 60 s when run 8 at a time, one after another, and passed alone in 3 to 8 s:
  `v26_x07_screenshow_after_hide`, `v59_f1_viewport_handled` and `v73_c_string_members`. The runner counts them as
  passes. It asks to "find out why" for `v26_x07` and `v73_c`, which are not on `STATUS.md`'s list of flaky tests.
  Not a blocker; to watch at the next whole run.
- `verification-list` failed on the same `v80_a2`: it holds `pass.list` to the whole suite's results.
- `linux-tier1`: the unit test `the_include_root_is_looked_in_after_the_qb64pe_folder` of `library.rs`, added by
  `38d4e185`, failed on Linux. The code is right; the test was not. It builds Windows's lookup, which joins the
  written folder with `\`, and on Linux that is no separator. The file's other tests of Windows's lookup are
  `#[cfg(windows)]`. **Fixed:** the test is `#[cfg(windows)]` too, and a new test runs the same order through
  Linux's lookup, on every host. Both pass on Windows; on Linux, in a clean copy of `a3f127a9` with only this file
  changed, the file's 8 tests pass.
- `linux-verification`, 20 minutes: 4,424 pass, 67 known, 21 skipped, 2 failing. One is `v80_a2 [fixes on]`
  again. The other is `v80_a1_quickbasic_argument_errors`, new in `38d4e185`, which had only Windows's recording.
  At `ERROR 256` the program prints `ERROR 256: ` and then the runtime's "Out of stack space" message. On Windows
  the message comes first, on Linux the text, because the two streams are flushed in another order, as for
  `v55_x56` and `v58_e23`. **Fixed:** `v80_a1_quickbasic_argument_errors.linux.out.txt`, recorded with QB64pe's
  Linux build (`~/qb64pe-lnx`, from `tools\linux\build_qb64pe.sh`), which gives our Linux output. Still to do with
  it: name `v80_a1` in the bullet of `verification\README.md`'s "Linux recordings" that lists `v55_x56` and
  `v58_e23`.
- The same run notes that `tests\verification\lines.list`'s row for `v16_m6_one_header` is no longer needed on
  Linux. It is a note, not a failure.
- `linux-upstream`, 10 minutes: 401 pass, 0 failing, 3 known, and still a failed step. `image/curico_test` timed out
  at 129 s when run beside others and passed alone in 12.3 s. A program that passes only alone fails the run unless
  it is timing-sensitive (`run_legacy_tests.py`, `timing_sensitive`). So the two load timeouts of
  `verification-whole` failed that step as well, beside `v80_a2`. Part of the load was this study's own: a build in
  WSL and a recording with QB64pe's Linux build ran beside `linux-verification` and the start of `linux-upstream`.
  The run also notes that `audio_sound_test/sound_test` passed while it is listed as varying.
- `cli` in the suites VM, 13 minutes: 155 pass, 2 failing. In `debug_step_into_an_included_function` and
  `dap_step_in_on_lines_without_a_call`, `lldb-server` lost the connection ("exited with status = -1 … lost
  connection"), the flaky test on `STATUS.md`'s list. Both passed alone on the host, in 4 s each.
- The run ended at about 17:20: 35 steps passed, 6 failed, 1 stood. `community` and `sandbox`, which had failed in the
  main checkout, pass. Next: `just merge` again at the commit with the three fixes.

### Step 4, the documents' claims (2026-11-30): one claim too wide

The features `README.md` lists each have a suite. The claim about the dialect is the finding above.
`vscode\README.md` and `QUICKSTART.md` were not traced sentence by sentence; step 10 walks through
`QUICKSTART.md` on a clean machine.

### Step 8, the release candidate (2026-11-30): two stale tests, both blockers

`release-vsix.yml` on `main` at `feb7de2d` failed on Windows and Linux, and so did `vscode-extension.yml`,
which had not run since 2026-11-13. Neither failure is in the compiler or the extension:

- `test_manual_names_only_usage_options` (`vscode\scripts\test_package_download.py`) checked the options that
  `MANUAL.md` names against `qb64rust --help` only. The options of `qb64rust init` that commit `d16ee31f`
  added to the manual, such as `--keyword-case`, are in `qb64rust init --help`. The test now reads every
  `*_USAGE` text, and takes `qb64rust init game` as `init` with a folder.
- `newProject.test.ts` expected the fix list of a new project to end with `bit-number-check`. Since the ninth
  fix, `quickbasic-argument-errors` (2026-11-29), it ends with that one.

No `check` step runs either test, so `just merge` could not find them.

The fixes are commit `fb2d1490`, merged as pull request 37 into `main` at `1a732ef7`. Both trees are the
same. On `fb2d1490`, `release-vsix.yml` (run 46546841329) and `vscode-extension.yml` passed, so that run's four
files are the candidate.

### Step 9, the four files (2026-12-01): no finding

`tools\licenses\check.py` passes for each of the four files. A scan of every file inside them found no path,
user name or host name of the machines here. It matched 14 places, all in third-party text: a comment of
libqb's `filesystem.cpp` that names the Windows temp folder under `%USERPROFILE%`, a URL in `tinyfiledialogs.h`, and a
sample path in the readme of the npm package `safer-buffer`. The games were not played with the candidate.

### Step 10, the clean-machine check (2026-12-01): passes, without interactive debugging

In the WSL distro `qb64rust-clean`, an Ubuntu 24.04.5 with no compiler, the steps of `QUICKSTART.md` "Install it
on Linux" were followed with the candidate's `qb64rust-linux-x64-0.4.0.tar.gz`:

- Before the packages, `qb64rust toolchain install` exits with 1 and names the `apt-get` line to run.
- After `apt-get install` of that line and `lldb-20`, it says "the system toolchain is used, nothing to
  install: /usr/bin" and exits with 0.
- A `$CONSOLE:ONLY` program builds in 11 seconds, is written next to its source, and prints its three lines.
  `QUICKSTART.md`'s windowed `hello.bas` was not built, since WSL would open its window on the user's desktop.
- `PRINT (2 + 3` gives the error "expected `)`" at `bad.bas:1:13`, and exit status 1.

An earlier try, on 2026-11-30, stopped when `apt-get` could not fetch its packages.

On Windows, in Windows Sandbox (a clean Windows with a network, thrown away after), a script ran these steps:

- VS Code 1.148.0, from its zip, installs `qb64rust-win32-x64-0.3.0.vsix` and then the candidate's 0.4.0 over
  it. Both installs succeed, and the extension lists as `qb64rust.qb64rust@0.4.0`.
- The extension's compiler runs `toolchain install`. It downloads llvm-mingw `20260922`, checks and unpacks it
  in 19 seconds.
- `qb64rust-win-x64-0.4.0.zip` unpacked: `toolchain install` says "installed already". The console program builds in
  24 seconds, is written next to its source as `hello.exe`, and prints its three lines. `PRINT (2 + 3` gives the
  same error as on Linux, with exit status 1.

On Linux, VS Code 1.148.0's tarball in the same distro installs the 0.3.0 `.vsix` and then 0.4.0 over it. The
installed compiler keeps its execute bits (`-rwxr-xr-x`), and with the extension's copy of `bundle/libqb` given
as `--libqb-root`, it builds and runs the program.

In each `.vsix`, `bundle\bin\qb64rust` and `bundle\libqb` are the same bytes as in that platform's download.
Run alone, without `--libqb-root`, the bundled compiler finds no `libqb`, since it looks in `bundle\bin\libqb`.
That is not a fault: the extension always passes its prepared copy (`vscode\src\buildPlan.ts`).

Not covered: debugging in VS Code's window, which a script cannot click through. The extension's own tests start
no debug session. The debug adapter is tested only by `crates\dap\tests\it` (`session.rs` and `proxy.rs`, 32
tests in the suites), not from VS Code on a clean machine.

### Step 11, the tag (2026-12-01): released

The user pushed `vscode-v0.4.0` on `1a732ef7`. `release-vsix.yml` (run 46707756580) passed on Windows and Linux
and published the release with its four files. Its notes have the sections "The compiler" and "The VS Code
extension". The four released files pass `tools\licenses\check.py`, and the scan finds the same 14 third-party
matches as in the candidate. The Linux compiler is the same bytes as the candidate's. The Windows `qb64rust.exe`
has the same size and differs in 28 bytes, as each MSVC build stamps its own time and debug ID. Its `libqb` is the
same, and it builds and runs a program. The website was published at the tag (`pages.yml`, run 46708892059), and
its pages say "Documentation for version 0.4.0."

## 5. The panel's view

- **Pragmatic engineer:** steps 2 and 10 find what the suites cannot. No gate beyond these eleven.
- **QB64 engineer:** a user meets a difference from QB64pe with no word of it. The page "Differences from
  QB64pe" (`SOMEDAY.md`, P3 "release") would fit this release; it is not in the plan until the user asks.
- **Compiler and languages engineer:** where a built program goes changed twice since 2026-11-21. Step 10's
  upgrade from 0.3.0 tests it.
- **Rust engineer:** release builds keep `overflow-checks`, so an arithmetic bug in the compiler is a panic. That
  is why step 5 is in.
- **Test engineer:** the suites prove parity with QB64pe, not that an install works. Steps 9 and 10 use the four
  packaged files, never a local build.
- **Release engineer** (added, since this is a release): the tagged commit is the one that passed step 7.

## 6. The user's answers (2026-11-30)

1. `extensions-switch-enum` is out of 0.4.0.
2. The wasm target ships as experimental. Its known failures are release notes, not blockers.
3. The clean-machine check is done for this release.
4. The version is 0.4.0.
5. This plan is saved as this study.

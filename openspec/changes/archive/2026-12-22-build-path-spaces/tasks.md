# Tasks

Standing rules: AGENTS.md.

## 1. The build folder and its paths

- [x] 1.1 Add `make_takes` and `program_dir` to `crates\driver\src\build.rs` (design D1, D2); verify by unit tests
  that each character of the proposal's "Fails" row and each character outside D2's list sends the build to
  `libqb\build\programs`, that an ordinary path stays beside the program, and that two executables get two folders
- [x] 1.2 Add `make_path` and use it for every path of design D4; verify by a unit test of `make_command` that no
  argument holds the program's folder when the build folder is D1's, and that the arguments for a program in an
  ordinary folder are the ones of today
- [x] 1.3 Choose the folder in `crates\driver\src\compile.rs` once libqb is found (design D3), print where it is
  with `--keep-build` (D6), and raise the cache's version to 11 (D8); verify that `-z` still prints the folder
  beside the program, and that the message for a libqb that cannot be written to names the folder and the reason
- [x] 1.4 Add `move_file` and use it for the executable, the license file and the `.wasm` (design D5); verify by a
  unit test that a failed move leaves nothing at the target, and by a CLI test that the executable has the
  permissions of its folder
- [x] 1.5 Clean `build\programs` (design D7) in `remove_unused_folders` and `purge_objects`; verify by unit tests
  that a folder older than 30 days goes, a newer one stays, `-p` removes them all, and no lock or stamp file is
  written into `programs`

## 2. Programs that build

- [x] 2.1 Add a CLI test to `crates\driver\tests\it\cli.rs` that builds and runs a console program in folders
  named with a space, `$`, `'`, `&`, `;`, `%` and `日` (on Unix those its file system takes); verify that each
  prints its line, that nothing but the executable is new in the program's folder, and that the program's folder in
  `build\programs` is gone afterwards (not that `build\programs` is empty: other tests build at the same
  time). Then check by hand that the test fails on the code before group 1
- [x] 2.2 In the folder with a space, build a program with `$EXEICON` and `$VERSIONINFO`, one with `$EMBED`, one
  with a `DECLARE LIBRARY` header and one with a library file, one with `-f:GenerateLicenseFile=true`, one with a
  C++ error that keeps its folder, and one with `--print-build-inputs`; verify each by a CLI test, the C++ error
  by the message's path
- [x] 2.3 Build a program with `--debug` in the folder with a space and stop at a breakpoint in it through the debug
  adapter; verify with a test in `crates\driver\tests\it\cli.rs`, where the tests that debug a real build are
  (those of `crates\dap\tests\it` run against a scripted backend)
- [x] 2.4 Build a wasm console program and a window program in the folder with a space, if the SDK is on the
  machine; verify that the page's files are beside the program, and that neither the `.js` nor the `.wasm` holds a
  local path

## 3. Records

- [x] 3.1 `STATUS.md`: remove the known bug on a program's folder and add the toolchain's and libqb's own paths with
  `$`, `&` or a letter outside the code page. `CHANGELOG.md`: change the Unreleased entry on spaces, whose last
  sentence names the bug. `DECISIONS.md`: a row for the folder inside `libqb\build`; verify with
  `python tools\repo_check\check_repo.py`
- [x] 3.2 Run `just quick` before the files are handed over; verify that it passes, or name what failed. The suites
  run at the next merge into `main`, on Linux and macOS too
  - `just quick` ran on 2026-12-22 before the review's fixes: 12 steps passed, and `citations` failed on moved line
    numbers, since fixed. It did not run again after the fixes (finished files copied, not renamed;
    `--print-build-inputs` removes its folder), as the user decided. Those were checked by `clippy`, the 67 unit
    tests of `build.rs`, 10 CLI tests and the reference checks. The next merge runs the suites on the final code

## Workflow follow-up

- After the commit: `/opsx:archive build-path-spaces`.
- In `qb64rust-ide`, once a release has this: the installer takes that release, and a run in Windows Sandbox
  builds a program under a folder with a space.

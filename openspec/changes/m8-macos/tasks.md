# Tasks

Standing rules: CLAUDE.md. What this change does differently: macOS runs happen on GitHub's hosted runners,
through `macos-suites.yml` (design D9). A file that comes back from a runner is scanned for the runner's home
folder and host name before it is put into the repository. The user answered the four questions of `design.md` on
2026-12-04 (`DECISIONS.md`). Who has the Mac for group 9 is still open.

## 1. Measure on a runner before building

- [x] 1.1 Find what this repository's GitHub plan charges for `macos-15` minutes, and tell the user before any
      run of more than a few minutes. Done when the answer and its source are in `design.md`, "Context".
- [x] 1.2 Add `tools\macos\build_qb64pe.sh` (builds QB64pe at the reference commit in a scratch folder, as
      `tools\linux\build_qb64pe.sh` does) and `.github\workflows\macos-suites.yml` (started by hand; inputs
      `suite`, `list`, `mode`). Done when a run builds `qb64pe` on `macos-15` and its artifact holds the build
      log. Add both to `LAYOUT.md`.
- [x] 1.3 On the runner, build and run with QB64pe a console program, a `SCREEN 13` program that saves its
      screen with `_SAVEIMAGE`, and a `PLAY` program. Done when `design.md`, "Context", says for each whether
      it ran, and whether a window opens there. If no window opens, stop and report to the user.
- [x] 1.4 On the runner, record with QB64pe the `_FLOAT` verification families and the differential programs,
      once with and once without `-ffp-contract=off`. Done when `design.md` says how many differ from the
      Windows recordings and why. If `_FLOAT` differs, stop and report to the user (design, "Risks").
- [x] 1.5 On the runner, check that `xcrun -f lldb-dap` and `xcrun -f dsymutil` find a program, and note the
      Xcode and macOS versions. Whether VS Code's `.vsix` install leaves a quarantine attribute cannot be
      measured there: put it on the checklist of 9.1. Done when the facts are in `design.md`, "Context".

## 2. The platform value

- [x] 2.1 Add `Platform::MacOs` and `Platform::is_unix()` in `crates\base\src\platform.rs`, with `host`,
      `host_is_supported` (macOS arm64), `exe_extension`, `pointer_bytes`, `host_path`, `name` and `toolchain`.
      Visit every `match` on `Platform` in the workspace. Done when `cargo test -p qb64rust-base` passes with
      the new cases in `executable_names`, `names`, `pointer_sizes` and `the_toolchain`, and the workspace
      builds.
- [x] 2.2 Set the `$IF` names for macOS in `crates\syntax\src\pp.rs` (`MAC`, `MACOSX`, `LINUX` and `_ARM_`
      true). Done when the table test beside `(Platform::Linux, …)` has a macOS row and passes. Edit the
      reference page of `$IF` (`docs\reference\entries\`), then `reference.py render` and `--check`.
- [x] 2.3 Change the "not supported" message to name three platforms, and its CLI test. Done when the test
      passes on Windows.

## 3. The toolchain and the build

- [x] 3.1 The macOS lookup in `crates\driver\src\toolchain.rs`: the option, the variable, then `xcrun`
      (design D3); `macos_missing_message`; `toolchain path` and `toolchain install`. Done when unit tests
      beside `linux_lookup_order` and `linux_no_toolchain` cover the order, the message and both exits of
      `install`, with `xcrun`'s answers given as values so that they run on Windows.
- [ ] 3.2 `build_with_make` for macOS in `crates\driver\src\build.rs`: `OS=osx`, no `OBJCOPY`,
      `-ffp-contract=off` (design D7), the stamps and the build key from the tools `xcrun` named. Done when
      the make line's unit test has a macOS case, and `qb64rust -x hello.bas` builds and runs on the runner.
- [ ] 3.3 Teach `crates\driver\src\cpp_errors.rs` Apple clang's and `ld`'s messages. Done when the `v37`
      programs that fail in C++ (`x04`, `x17`, `x23`, `x30`, `x31`) give an error with a summary on the
      runner, and the reader's unit tests hold a sample of each message form.
- [ ] 3.4 Check each edit under `tools\libqb\edits\` whose text has a platform branch against libqb's macOS
      path. Done when libqb builds on the runner with every dependency flag the suites use, and
      each edit that needed a macOS branch says so in its header.
- [ ] 3.5 Update `MANUAL.md`, `QUICKSTART.md` and `crates\README.md` (build instructions on macOS). Done when
      each names `xcode-select --install` and the commands in them ran on the runner as written.

## 4. Libraries

- [x] 4.1 The macOS lookup in `crates\driver\src\library.rs` (`.dylib` before `.so` at each place; design D4).
      Done when unit tests cover the three scenarios of the delta spec `language/external-libraries`,
      "Finding a library on macOS", on a temporary folder on Windows.
- [ ] 4.2 `nm` on macOS: plain output, the name with a leading `_`, no demangling. Done when the linkage
      reader's unit test has a macOS sample taken from the runner.
- [ ] 4.3 Build the `v37` family's libraries as `.dylib` on macOS, beside how its `.so` files are made, and
      write the Linux forms in `codegen-cpp\src\library.rs` for `MacOs`. Done when the `v37` family is judged
      on the runner, and its `-z` library lines equal QB64pe's for the programs both compilers take. Edit the
      reference page of `DECLARE LIBRARY`, then `reference.py render` and `--check`.

## 5. The debugger

- [x] 5.1 `qb64rust dap` on macOS: the backend from `xcrun -f lldb-dap`, the error when there is none, and
      `FIRST_ARG` by platform and architecture (`$w0`) in `crates\dap\src\lib.rs`. Done when the unit tests
      beside `linux_lldb_dap` cover both, on Windows.
- [ ] 5.2 Run `dsymutil` after the link of a debug build (design D5). Done when a CLI test on the runner
      builds for debugging, removes the build folder and stops at a breakpoint, and a plain build writes no
      `.dSYM`.
- [ ] 5.3 Run the debugger CLI tests on the runner. Done when they pass, or each that cannot is in the list
      of tests skipped on macOS with its reason, and `vscode\README.md`'s debugger section names what differs.

## 6. The test runner and the recordings

- [x] 6.1 `--platform macos` in `tools\legacy_tests\run_legacy_tests.py`: the sidecar chain macOS, Linux,
      shared (design D6); `known.macos.list`; the check for a macOS file that adds nothing; `--record
      --platform macos`. Done when the runner's own tests cover each scenario of the delta spec
      `testing/golden-corpus`, on Windows.
- [ ] 6.2 Record the corpus on the runner and judge the new compiler against it. Done when the run ends with
      no failure outside `tests\corpus\known.macos.list`, each line of which has a reason. A difference that
      is the new compiler's is fixed; one that is QB64pe's on arm64 gets a `DIVERGENCES-QB64PE.md` row.
- [ ] 6.3 The same for the verification suite. Done when its run ends with no failure outside
      `tests\verification\known.macos.list`, and `verification\README.md` has a "macOS recordings" part that
      says what each family's macOS files show.
- [ ] 6.4 The same for the upstream compile suite and the qbasic suite. Done when both end with no failure
      outside `tests\upstream\known.macos.list`.
- [ ] 6.5 Run the three suites three times in all, and the slice list once under ThreadSanitizer (design D8).
      Done when no program fails in one run and passes in another without a line in a known list, and each
      race reported is fixed by an edit or listed in `SOMEDAY.md` with its report.

## 7. CI

- [ ] 7.1 A `macos` job on `macos-15` in `rust.yml`: tier 1, the CLI tests that build, and the slice list.
      Done when it passes on the branch.
- [ ] 7.2 A `macos` job in `vscode-extension.yml`: the extension's unit and integration tests. Done when it
      passes on the branch, and `vscode\DEVELOPMENT.md` no longer says macOS is not in CI.

## 8. Packaging and release

- [ ] 8.1 `npm run package:macos` (`stage_bundle.py`, `check_vsix.py`, `package.json`) and
      `package_download.py --platform macos-arm64`. Done when both checks pass on the runner and the `.vsix`
      and the tar hold the same `qb64rust`.
- [x] 8.2 The extension's toolchain message on macOS in `vscode\src\compiler\toolchain.ts`. Done when a unit
      test covers the message and its button.
- [ ] 8.3 A `macos` job in `release-vsix.yml`, needed by the publishing job. Done when a run started by hand
      on the branch keeps six files as artifacts, each passes `tools\licenses\check.py`, and none holds a
      private path.
- [ ] 8.4 Try the wasm target on macOS with an Emscripten SDK the runner installs. Done when it builds a
      console program, or the manual lists `--target wasm` as not supported on macOS.
- [ ] 8.5 Documents: `README.md`, `vscode\README.md`, `QUICKSTART.md`, `MANUAL.md` (the macOS install, the
      quarantine command, the oldest macOS version), both `CHANGELOG.md` files, `docs\rules\release.md` (six
      files, the macOS line of the clean-machine check), and the reference page of `_OS$`. Done when
      `reference.py --check` passes and no document says macOS is postponed.

## 9. A person's session on a Mac

- [ ] 9.1 Write the checklist `docs\todo\TODO-HUMAN.md` gets in place of "Add Mac compatability": install the
      `.vsix` from a release candidate, note whether macOS asks anything, build and run a window program,
      hear a `PLAY`, type with the Command and Option keys, set a breakpoint, step, read a variable, and
      unpack the download from a browser. Done when the list is there and each line says what to report.
- [ ] 9.2 Take the person's answers in. Done when each fault is fixed or has a `SOMEDAY.md` row, and
      `DECISIONS.md` has the row that macOS is supported, with who checked it and when.

## 10. Closing

- [ ] 10.1 Records: remove the `SOMEDAY.md` row "macOS, as a third platform"; add rows for Intel Macs and
      for signing and notarization; correct the row "Redesign the runtime ABI" with what 6.5 found; update
      `STATUS.md`'s "Next" and its flaky tests if the runner showed new ones. Done when `check_repo.py`
      passes.
- [ ] 10.2 Run `just quick` on the host and the three macOS jobs on the branch. Done when all pass and the
      reply to the user says what ran, what stood and why.

## Workflow follow-up

- At archive, edit the Purpose of `openspec\specs\compiler\platforms\spec.md`: it names "Windows x64, Linux
  x64".
- The release that carries this change follows `docs\rules\release.md` with six files.

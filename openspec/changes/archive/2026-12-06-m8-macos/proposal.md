# Proposal

## Why

`qb64rust` builds programs on Windows x64 and Linux x64 only. On a Mac, a build stops with a message naming
those two platforms. macOS was milestone M8 and was postponed on 2026-11-07 (`DECISIONS.md`; the `SOMEDAY.md`
row "macOS, as a third platform"). Teachers and hobbyists use Macs in large numbers, and QB64pe itself runs
there, so a QB64 "for anyone" is missing a third of its audience. The groundwork is now in place: `m7-linux`
made the platform a value (`Platform`), gave the test runner recordings per platform, and `wasm-pointer-width`
replaced libqb's cross-thread flags with `std::atomic` on every platform, which was the known obstacle on ARM.

The user decided four points on 2026-12-04: Apple silicon only, GitHub's runners for building and testing,
Apple's toolchain with nothing downloaded, and unsigned packages. They are marked "(user, 2026-12-04)" below;
`design.md`, "Questions the user answered", has the panel's view of each.

## What Changes

- **A third platform: macOS on Apple silicon (arm64)** (user, 2026-12-04; Intel Macs are not in this change). The
  compiler builds, checks, formats, serves the editor and debugs there. `Platform` gets a `MacOs` value.
- **The C++ toolchain on macOS is Apple's** (user, 2026-12-04, as the system toolchain on Linux): `clang++`, `make` and
  `nm` from the Xcode Command Line Tools, and `lldb-dap` found with `xcrun`. Nothing is downloaded.
  `qb64rust toolchain install` prints `xcode-select --install` and exits 1. `toolchain path` reports `system`.
- **The driver builds and links on macOS**: `make OS=osx` against the same copy of libqb, whose `osx` branch
  (Cocoa GLFW, CoreAudio, the system's libcurl) is QB64pe's own. The executable has no extension. No `objcopy`
  is needed: the `Makefile` strips with `-s` there.
- **The C++ written for the platform**: macOS is `os$ = "LNX"` with `MacOSX = 1` in `qb64pe.bas`. So it takes
  the Linux forms (`dlopen`, `dlsym`) and adds `.dylib` to the library lookup, before `.so`. `$IF MAC`,
  `MACOSX` and `LINUX` are all true, because `_OS$` is `[MACOSX][LINUX][64BIT][ARM]` there.
- **The debugger on macOS**: `qb64rust dap` starts the `lldb-dap` that `xcrun -f lldb-dap` names. A debug build
  keeps its debug information where `lldb` finds it (a `.dSYM` bundle beside the executable).
- **Floating-point results equal on all three platforms**: programs are compiled without fused multiply-add
  (`-ffp-contract=off`) on arm64, so that `a * b + c` gives the value it gives on x86 (working rule 8; a
  `DIVERGENCES-QB64PE.md` row if QB64pe's own arm64 build differs).
- **The test runner runs on macOS**, with recordings per platform. A `<name>.macos.output` holds the macOS
  result where it differs. Where there is none, the Linux sidecar is read, then the shared recording, because
  macOS follows Linux in most of what differs from Windows. A `known.macos.list` per suite holds what cannot
  pass. Recordings come from `qb64pe` built from the reference commit on a GitHub macOS runner.
- **The extension and the download packaged for macOS**: `qb64rust-darwin-arm64-<version>.vsix` and
  `qb64rust-macos-arm64-<version>.tar.gz`. A tag releases six files. They are not signed with an Apple
  Developer ID and not notarized (user, 2026-12-04); the manual says how to run a downloaded compiler.
- **CI on macOS**: a job on `macos-15` (arm64) in `rust.yml` and `vscode-extension.yml`, and a job in
  `release-vsix.yml`. A workflow started by hand runs a whole suite there, or records.
- **All macOS work is built and measured on GitHub's macOS runners** (user, 2026-12-04), since the project has no Mac.
  A person with a Mac checks the window, the sound and the VS Code debugger when one can; neither the change nor
  a release waits for it (user, 2026-12-05).

Not in this change: Intel Macs (`darwin-x64`); a universal binary; an Apple Developer ID, signing and
notarization; `.app` bundles for the programs a user builds; QB64pe's `<name>_start.command` file beside each
executable; the wasm target's SDK install on macOS beyond finding an SDK the user installed; the Marketplace.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `compiler/platforms`: "Supported platforms" names macOS arm64. New requirements for the C++ on macOS, whose
  behavior a program has there, the `$IF` names, and floating-point results on arm64.
- `compiler/toolchain`: new requirements for the lookup, the missing-toolchain message and `toolchain install`
  on macOS.
- `compiler/download`: a new requirement for the macOS archive and how it is run after a download.
- `editor/packaging`: a new requirement for the `darwin-arm64` package; "Release from a tag" releases six
  files.
- `editor/debug-adapter`: a new requirement for the adapter's backend and debug information on macOS.
- `language/external-libraries`: a new requirement for finding `.dylib` libraries.
- `testing/golden-corpus`: new requirements for the runner on macOS, macOS recordings and recording on a runner.

## Impact

- `crates/base` (`platform.rs`: `MacOs`, `host`, `host_is_supported`); `crates/syntax` (`pp.rs`: the `$IF`
  names); `crates/sema` and `crates/codegen-cpp` wherever they match on `Platform` (`library.rs`).
- `crates/driver`: `toolchain.rs` (lookup through `xcrun`, the message, `install`), `build.rs` (`OS=osx`, no
  `OBJCOPY`, `-ffp-contract=off`, `dsymutil` in a debug build), `library.rs` (`.dylib`, `nm` without
  `--demangle`), `cpp_errors.rs` (clang's messages), `main.rs`.
- `crates/dap`: the first-argument register on arm64 (`FIRST_ARG`), the `lldb-dap` name.
- `libqb\`: no new edit is expected; each existing edit's macOS branch is checked (`tools\libqb\edits\`).
- `tools\legacy_tests\run_legacy_tests.py` (`--platform macos`, sidecars, lists), `tools\check\`, a new
  `tools\macos\` (the script that builds QB64pe on a runner).
- `vscode\`: `scripts\stage_bundle.py`, `scripts\package_download.py`, `scripts\check_vsix.py`,
  `src\compiler\toolchain.ts`, `package.json` (`package:macos`).
- `.github\workflows\`: `rust.yml`, `vscode-extension.yml`, `release-vsix.yml`, and a new `macos-suites.yml`.
- Recorded outputs: new `*.macos.output` sidecars and `known.macos.list` files.
- Documents: `DECISIONS.md`, `DIVERGENCES-QB64PE.md`, `SOMEDAY.md` (the macOS row goes; rows for Intel Macs
  and signing come), `README.md`, `QUICKSTART.md`, `MANUAL.md`, `vscode\README.md`, `LAYOUT.md`,
  `docs\rules\release.md` (six files, the clean-machine check), the reference pages of `_OS$`, `$IF` and
  `DECLARE LIBRARY`.
- Cost that stays: one more CI job per push (macOS runners are slower to start than Linux ones), two more
  release files, and a third set of sidecars to keep.

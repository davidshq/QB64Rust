# QB64Rust

A new compiler, editor support and debugger for programs written for
[QB64 Phoenix Edition](https://github.com/QB64-Phoenix-Edition/QB64pe) 4.7.0, written in Rust. You can edit,
check, build, run and debug QB64 programs in VS Code, or compile them from a command prompt.

The goal: a QB64 programmer installs one thing on Windows, Linux or a Mac and gets an editor, a compiler and a
debugger.

## Features

- **Compiler** for the QB64pe 4.7.0 dialect, with QB64pe's command-line options
  ([MANUAL.md](docs/MANUAL.md#options)).
- **VS Code extension** that checks, builds and runs programs ([vscode/README.md](vscode/README.md)).
- **Language server**: errors as you type, outline, go to definition, rename and completion
  ([vscode/README.md](vscode/README.md#language-server-qb64rust)).
- **Formatter** that lays code out as QB64pe's IDE does, in VS Code or with `qb64rust -y`
  ([vscode/README.md](vscode/README.md#formatting)).
- **Debugger** by BASIC line: breakpoints, stepping, variables and the call stack
  ([vscode/README.md](vscode/README.md#debugging)).
- **Unit tests written in BASIC**, run by `qb64rust test` or VS Code's Test Explorer
  ([MANUAL.md](docs/MANUAL.md#testing-your-code), [vscode/README.md](vscode/README.md#tests)).
- **Coverage builds** with `qb64rust --coverage`, which count how often each statement runs
  ([MANUAL.md](docs/MANUAL.md#measuring-which-lines-run)).
- **Language extensions** that QB64pe does not have, each turned on by name or by the edition `next`: `ENUM`,
  modules (`MODULES`), lists and maps (`COLLECTIONS`), SUB calls with parentheses (`CALLPARENS`), a variable
  declared with its value (`DIMINIT`), `+=` (`OPASSIGN`), interpolated strings (`INTERPOLATION`), `RETURN` with
  values (`RETURNVALUE`), copied arguments with `BYREF` (`PARAMS`), and `TRY … CATCH … FINALLY` for run-time errors (`TRYCATCH`)
  ([extensions](docs/reference/chapters/extensions.md), [editions](docs/reference/chapters/editions.md)).
- **Unicode strings**: UTF-8 source files and strings, turned on by a program or by the edition `next`
  ([MANUAL.md](docs/MANUAL.md#unicode-strings)).
- **Warnings about likely mistakes**, each of which can be turned off
  ([MANUAL.md](docs/MANUAL.md#warnings-about-likely-mistakes)).
- **Value tracing** with `qb64rust --trace-values`, which records the values each variable takes
  ([MANUAL.md](docs/MANUAL.md#recording-the-values-of-variables)).
- **Games in a browser**, experimental: `qb64rust -x --target wasm` builds a window program for a web page, and
  `qb64rust serve` shows it
  ([MANUAL.md](docs/MANUAL.md#a-game-in-a-browser)).
- **C++ toolchain download** on the first build, or with `qb64rust toolchain install`.
- **Lists of every deliberate difference** from QB64pe ([DIVERGENCES-QB64PE.md](docs/divergences/DIVERGENCES-QB64PE.md)) and
  from QuickBASIC 4.5 ([DIVERGENCES-QB45.md](docs/divergences/DIVERGENCES-QB45.md)).

## Status

- **Windows x64, Linux x64 and macOS on Apple silicon are released, as the VS Code extension and a compiler
  download** (Windows and Linux from 0.3.0). An Intel Mac is not supported.
- The compiler accepts the QB64pe 4.7.0 dialect, apart from a few rare forms that give the error "not supported
  yet" (the "Known limits" of each release in [CHANGELOG.md](CHANGELOG.md)). Its output is checked against the old compiler's on thousands of
  programs: the test corpus, QB64pe's own tests and the measured behavior of each feature. Real programs such as
  Civil War Strategy, about 5,000 lines, compile and run the same as with QB64pe.
- Where this compiler deliberately differs from QB64pe, the difference is listed in
  [DIVERGENCES-QB64PE.md](docs/divergences/DIVERGENCES-QB64PE.md). Differences from QuickBASIC 4.5 are in
  [DIVERGENCES-QB45.md](docs/divergences/DIVERGENCES-QB45.md).
- The [language reference](docs/reference/README.md) has a page for every statement, function, keyword and
  metacommand, each rule naming its source and each example a recorded test program. The
  [guide](docs/guide/README.md) beside it has a tutorial and a cookbook.
- Current state and next steps: [STATUS.md](docs/todo/STATUS.md).

## Install

All downloads are on the [releases](https://github.com/davidshq/QB64Rust/releases) page. For a walk through
installing and a first program, see [QUICKSTART.md](docs/QUICKSTART.md).

- **VS Code extension:** `qb64rust-win32-x64-<version>.vsix` for Windows, `qb64rust-linux-x64-<version>.vsix`
  for Linux, `qb64rust-darwin-arm64-<version>.vsix` for a Mac. It includes the compiler, a language server (errors
  as you type, outline, go to definition, rename, completion), the formatter and the debugger. See
  [vscode/README.md](vscode/README.md).
- **Compiler on its own:** `qb64rust-win-x64-<version>.zip` for Windows, `qb64rust-linux-x64-<version>.tar.gz`
  for Linux, `qb64rust-macos-arm64-<version>.tar.gz` for a Mac. Use it from a command prompt, a build script or
  another editor. See [MANUAL.md](docs/MANUAL.md).
  The extension already carries the compiler, so you don't need both.

Building a program needs a C++ toolchain:

- **On Windows** it is llvm-mingw, a download of about 190 MB. The extension asks before downloading it on the
  first build, and `qb64rust toolchain install` fetches it from a command prompt.
- **On Linux** nothing is downloaded. Builds use the system's `g++` and the development packages libqb needs, and
  the debugger needs `lldb-dap` 20 or later. `qb64rust toolchain install` says what is missing. The install
  commands for Ubuntu, Debian, Fedora and Arch are in [MANUAL.md](docs/MANUAL.md#on-linux).
- **On macOS** nothing is downloaded. Builds use Apple's `clang++` from the Xcode Command Line Tools, which
  `xcode-select --install` installs, and the debugger uses their `lldb-dap`. The compiler is not signed by Apple,
  so the download needs one command after unpacking ([MANUAL.md](docs/MANUAL.md#on-macos)).

## How it works

`qb64rust` parses and checks the BASIC program itself, lowers it to its own intermediate form, and generates C++
that is linked against a copy of QB64pe's runtime library (`libqb/`). The compiler is one Rust crate per stage;
[crates/README.md](crates/README.md) describes them, how to build from source (`cargo build --release`) and how
the tests are run.

## Documents

| File | What it holds |
|---|---|
| [ROADMAP-COMPLETED.md](docs/archived/ROADMAP-COMPLETED.md) | The project's purpose and its closed milestones. M8, macOS, was built by the OpenSpec change `m8-macos` and released in 0.5.0 |
| [STATUS.md](docs/todo/STATUS.md) | Where the project is now and what comes next |
| [DECISIONS.md](docs/DECISIONS.md) | Every project decision, dated |
| [GLOSSARY.md](docs/GLOSSARY.md) | Plain-language definitions of the compiler terms used here |
| [LAYOUT.md](docs/LAYOUT.md) | Where everything is in the repository |
| [UPSTREAM.md](docs/todo/UPSTREAM.md) | Bugs in QB64pe found by this project, with their fixes |

## License

MIT ([LICENSE](LICENSE)). The folders `libqb/` and `tests/upstream/` hold copies of QB64 Phoenix Edition files under
their own licenses (`libqb/COPYING.txt`, `libqb/licenses/`, `tests/upstream/SOURCE.md`).

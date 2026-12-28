# The QB64Rust compiler crates

The new compiler, `qb64rust`. One crate per pipeline stage, so the layering is enforced by the dependency graph
(design of the OpenSpec change `m2-workspace-and-slice`, D1). Dependencies point only downward.

| Crate | Package | What it holds |
|---|---|---|
| `base` | `qb64rust-base` | `FileId`, byte `Span`, `SourceMap` with the line index (CR LF, LF, lone CR), `Diagnostic`, the 100-error cap; the names and sets of the fixes (`fixes.rs`), the language extensions (`extensions.rs`) and the editions (`edition.rs`); code page 437 (`cp437.rs`) |
| `syntax` | `qb64rust-syntax` | Byte lexer, lossless tree (green nodes + cursor; printing it gives back the file byte for byte), parser with one module per statement family (`parser\keywords.rs`: the reserved words; `parser\template.rs`: built-in statements read by their `specialformat` template; `parser\meta.rs`: metacommands, the preprocessor and included files), typed accessors over the tree (`ast.rs`: one wrapper per node kind, every child an `Option` or an iterator), the old compiler's rule for metacommands in comments (`meta.rs`), the preprocessor (`pp.rs`: `$IF`/`$LET` evaluated as the old compiler does); the program's trees (`program.rs`: one `Tree` per file per inclusion, `ParsedProgram`, the `Loader` for included files; a node's `key()` is its tree and offset); a file's `$EXTENSIONS` lines (`extensions.rs`) and encoding (`encoding.rs`); the module files a program imports (`modules.rs`, with `parser\module.rs` for `MODULE`, `EXPORT` and `IMPORT`) |
| `builtins` | `qb64rust-builtins` | The built-in table, generated at build time from `tools\builtins\builtins.json`; the grammar of the `specialformat` templates (`template.rs`, checked for every template by `build.rs`); the names of QB64pe's auto-included files |
| `sema` | `qb64rust-sema` | Procedure table, scopes (main, procedure, `STATIC`, `SHARED`), variables (a name plus a type), arrays, user types, places (variable, element, member), labels, constants (`CONST`, `consteval.rs`), literal typing, computation types, explicit conversions, by-reference or by-value arguments, integer constant folding; the typed tree; the symbol table (`symbols.rs`: definition and references of every variable, procedure, label and constant, `Symbols::at` for a position, `dump_symbols`); the checks of the language extensions in `check\` (`enums.rs`, `modules.rs`: each module's names, `collections.rs`: a list's or a map's operations) |
| `ir` | `qb64rust-ir` | The ABI-neutral IR (no libqb names, no C types: procedures, storage classes, places and their store rules, handlers and `RESUME` as statement-level rules; values, places and arguments are `sema`'s typed tree) and its lowering from the typed tree; `validate` checks its structure |
| `codegen-cpp` | `qb64rust-codegen-cpp` | IR to the fragments `qbx.cpp` includes (`global.txt`, `main0.txt`, ...): `lib.rs` the entry points and the fragment set, one module per concern adding the emitter's methods (`names.rs`: C types, identifiers, labels, literals, `#line`; `coverage.rs`: the counters of `--coverage`; `trace.rs` and `trace_rt.h`: the record calls of `--trace-values` and their run-time part; `call_trace.rs` and `call_trace_rt.h`: the call stack of a call-trace build; `enums.rs` and `enum_rt.h`: an enum's lookup tables; `collections.rs` and `collections_rt.h`: lists and maps; `debug.rs`: the debug symbol file of `--debug`; `decl.rs`: sizes, declarations, allocation, temporaries; `procs.rs`: procedures, bodies, labels, `retK.txt`; `stmt.rs`: operations and stores; `place.rs`: places; `value.rs`: values and procedure arguments; `builtins.rs`: built-in calls; `owner.rs`: values that own dynamic member arrays; `order.rs`: the order of the parts of one expression or call, the same on every platform, OpenSpec change `eval-order-left-to-right`) |
| `format` | `qb64rust-format` | The layout of a parsed and checked program, `qb64rust -y` (OpenSpec change `m5b-formatter`; spec `compiler/format`): the line pass with the indent level, labels, `:` and comments (`walk.rs`), the statements by family (`stmt\`: control flow, declarations, I/O, metacommands, SUB calls and built-in statements by their templates), expressions (`expr.rs`, `fixoperationorder$`'s layout and its sign rules), the spelling of keywords (`words.rs`, written by `tools\format\layout_words.py`), built-ins and names as the symbol table's definitions spell them (`fmt.rs`), and the last step, a port of `apply_layout_indent$` (`apply.rs`); the layout settings are `base`'s (`layout.rs`) |
| `lsp` | `qb64rust-lsp` | The language server (`qb64rust lsp`, OpenSpec change `m2-language-server`): the message loop with debounce, a parse worker and cancellation (`server.rs`), one program's parse with included files from open documents first (`analysis.rs`), the encoding boundary (`encoding.rs`: tables generated from `iconv-lite` by `tools\encodings\gen_tables.js`, UTF-16 columns), `file:` URIs (`uri.rs`), the check (`qb64rust/check`: the whole front end, a function the driver passes to `serve`), formatting of a document or a range (the driver's formatter, passed beside the check as `Hooks`; settings from `initializationOptions.format` and `workspace/didChangeConfiguration`), and the features from the trees alone: diagnostics, document symbols (`symbols.rs`), folding ranges (`folding.rs`), go to definition for procedures and labels (`definition.rs`), include links (`links.rs`), and signature help from the text before the cursor (`signature.rs`) |
| `dap` | `qb64rust-dap` | The debug adapter (`qb64rust dap`, OpenSpec change `m5-dap-proxy`): a proxy in front of the toolchain's `lldb-dap` that reads the debug symbol file and speaks BASIC; the framing (`wire.rs`), the loop with its `seq` maps and blocking internal requests (`proxy.rs`), the symbol file (`symbols.rs`), `launch` and stop on entry (`launch.rs`), its own breakpoints and the error stop (`breakpoints.rs`, texts in `errors.rs`), BASIC frames and the one thread (`stack.rs`), stepping by BASIC line (`step.rs`), the line of a wait at a pause on Windows (`waits.rs`), variables read from memory (`vars.rs`, shown by `format.rs`), evaluate, set value, data breakpoints and set next line (`eval.rs`) |
| `driver` | `qb64rust-driver` | The `qb64rust` binary: command line, pipeline, the file loader for included files (`FileLoader`), build through the copy of libqb's `Makefile` (`libqb\`) with the C++ toolchain `toolchain.rs` finds, and `qb64rust toolchain install` that installs it; `qb64rust lsp` starts the language server, passing it `check_for_server` (the front end after the parse, `check_program`, the CLI's own); `qb64rust dap` the debug adapter, with the toolchain's `lldb-dap` |
| `difftest` | `qb64rust-difftest` | Not part of the compiler: the generator of the differential programs in `tests\differential` (binary `qb64rust-difftest`, `gen [--check]`; design D2 of `m2-numeric-types`, `tests\differential\README.md`): the numeric type list with each type's `AS` name, literal suffix and value slots (extremes, -1, 0, 1, two seeded random values from a fixed-seed xorshift), the operators and the exclusions; `for_sema` maps every `sema::Ty` exhaustively, so a new numeric type fails its build until the generator covers it |

```
driver -> codegen-cpp -> ir -> sema -> syntax -> base
   \                 \      \--> builtins <--/   /
    \--> lsp ------------------------------------/   (lsp -> syntax, base: never sema; the check's front end from driver)
     \--> dap -------------------------------------> base   (the symbol file, not the compiler's trees)
      \--> format -> sema, syntax, builtins, base   (the spelling of names is the symbol table's)
difftest -> sema (the type list only)
```

`format` comes after `sema` because the spelling of names is part of `-y`'s output (design D1 of `m5b-formatter`);
a crate of its own so that the layout tables do not grow the front end, and so that `lsp` keeps away from `sema`.

`syntax -> builtins` (data only) came with the template statements (design D6 of `m2-parser-breadth`). `lsp`
reads the parser's trees only, so the live parse cannot report anything `sema` decides (design D1 of
`m2-language-server`); a check runs the rest of the front end through the function the driver hands the server
(`qb64rust_lsp::Check`, design D2 of `extension-diagnostics`), so `lsp` still does not depend on `sema`.

Source is bytes throughout (`studies\archive\15` §1): files are never converted to `str`; positions are byte offsets;
columns in diagnostics are byte columns. A real error whose wording by the old compiler is known from recorded
output is followed by `note: QB64pe: <its wording>` (`base\src\old_wording.rs`, the table written by
`tools\diagnostics\old_wording.py`; `m3-old-wording-notes`). A program built here writes the rows of
`DIVERGENCES-QB64PE.md` whose paths it takes to the file `QB64RUST_DIVERGENCES` names (`m3-divergence-trace`).

## Lints

`cargo clippy --workspace --all-targets -- -D warnings` must be clean (CI runs it). Beyond the defaults
(`studies\archive\21`):

- `sema`, `ir`, `codegen-cpp`: no `_ =>` arm on an enum (`wildcard_enum_match_arm`). List the variants; where a
  default is right, say why in `#[expect(clippy::wildcard_enum_match_arm, reason = "...")]`. The lint sees only
  `match`: write a type predicate or a per-type choice as a `match`, not as `==` or `if … else`.
- `clippy.toml` disallows converting bytes to `str` (`from_utf8`, `from_utf8_lossy`) and reading text
  (`read_to_string`, `read_line`, `BufRead::lines`). Show source bytes with `show_bytes`.
- Casts that can lose or reinterpret bits are linted. Lengths, offsets and ids use `base::to_u32` (source files are
  at most `MAX_SOURCE_LEN`); a deliberate wrap keeps its `as` with `#[expect]` and the reason.
- Release builds keep overflow checks: arithmetic BASIC defines as wrapping is written `wrapping_*`.

## Building and running

```
cargo build --release
target\release\qb64rust.exe -x prog.bas -o prog.exe        # compile (needs ..\QB64pe, see below)
target\release\qb64rust.exe -z prog.bas                    # write the C++ fragments only, print their folder (kept)
target\release\qb64rust.exe --dump typed prog.bas          # tokens | tree | typed | ir | cpp | debug-info
target\release\qb64rust.exe -x --coverage prog.bas         # count each statement run (QB64RUST_COVERAGE=<file>)
target\release\qb64rust.exe -x --libqb-coverage prog.bas   # count libqb's code run (LLVM_PROFILE_FILE=<file>; Windows)
target\release\qb64rust.exe -x --trace-values prog.bas     # record each variable's values (QB64RUST_TRACE=<file>)
target\release\qb64rust.exe -x --debug prog.bas            # a build for a debugger, with prog.exe.debug.json
target\release\qb64rust.exe -y prog.bas -o out.bas         # lay the file out as qb64pe -y does (-f:AutoIndent=... etc.)
target\release\qb64rust.exe lsp                            # the language server, over stdin and stdout
target\release\qb64rust.exe dap                            # the debug adapter, over stdin and stdout
target\release\qb64rust.exe --report unsupported tests\corpus tests\programs   # what these programs still need
```

`--report unsupported <file or folder>... [--include-root <dir>]` (`driver\src\report.rs`) runs the front end over
every program given (of a folder every `.bas` file below it) and prints one line per "not supported yet" message:
the programs it occurs in, the programs it alone holds back (its only message, and no other error), and its uses,
the most wanted first. The 100-error cap does not apply; a program with an `.err` file beside it is left out (the
old compiler rejects it); a program with an error that is not marked is named after the table. For choosing what
comes in next, by hand; no test depends on its numbers. For the upstream copy add `--include-root
tests\upstream\root`; the ten programs of its `qb64pe\` folder include the old compiler's sources and show as
"other errors" unless the clone's `tests\compile_tests` is given instead.

`qb64rust lsp` (only that word, no other argument) speaks the Language Server Protocol to an editor; the VS Code
extension starts it when `qb64rust.path` names the binary (`vscode\README.md`). It parses each open program after
every change (100 ms debounce) and gives syntax errors, the outline, folding ranges and go to definition for
procedures and labels, and formats a document or a range as `-y` does, with the client's layout settings; positions are UTF-16 columns, the document's text is parsed as the bytes of its encoding
(CP437 unless the editor says otherwise). It exits with 0 after `shutdown` and `exit`, with 1 otherwise.

`qb64rust dap [--toolchain-root <dir>] [--qb64pe-root <dir>]` speaks the Debug Adapter Protocol (spec
`editor/debug-adapter`). It starts the toolchain's `bin\lldb-dap.exe` (the toolchain found as a build finds it) with
`LLDB_USE_LLDB_SERVER=1`,
so that `lldb` debugs through `lldb-server` (its own Windows plugin can lose a step's stop under load: `DECISIONS.md`
2026-10-25), and passes every message through but those it rewrites. `launch` takes a debug build's executable
(`program`; `args`, `cwd`, `env`, `noPrompt`, `stopOnEntry`, `console`) and refuses one without its
`<exe>.debug.json`. The program then shows as one thread, "Program", its stack as `SUB show`, `FUNCTION twice&` and
"Main module", stepping by BASIC line, its variables by BASIC name in "Locals" and "Main module", `evaluate` of a
name, element or member (`,h`, `,b`, `,o`), set value, data breakpoints of up to 8 bytes, set next line, and the
exception filter "BASIC runtime errors"; anything typed in the Debug Console that names no variable goes to `lldb`.
Without a toolchain it still answers, every request with the error. It exits with 0 when the client or the backend
ends.

Included files (`'$INCLUDE:'file'`) are looked up in the including file's folder, then relative to the compiler
root: the folder of `qb64rust.exe`, or `--include-root <dir>` (the old compiler's rule; never the working
directory). The tier-2 runner passes `--include-root tests\upstream\root`.

Building an executable uses this repo's libqb (`libqb\`: the `Makefile`, `qbx.cpp` and libqb, derived from
QB64pe's at the reference commit and edited here, `libqb\SOURCE.md`) with a C++ toolchain. The
libqb: `--libqb-root <dir>`, else the environment variable `QB64RUST_LIBQB_ROOT`, else `libqb\` beside the
executable (as the compiler download unpacks it, `MANUAL.md`), else `libqb\` of this repository.
The toolchain (`driver\src\toolchain.rs`, spec `compiler/toolchain`): `--toolchain-root <dir>`, else
`QB64RUST_TOOLCHAIN_ROOT`, else the `internal\c\c_compiler` of a QB64pe folder given by `--qb64pe-root` or
`QB64RUST_QB64PE_ROOT`, else the one `qb64rust toolchain install` put in `%LOCALAPPDATA%\qb64rust\toolchain`
(`QB64RUST_TOOLCHAIN_HOME` moves it), else the clone `..\QB64pe` next to this repository; `qb64rust toolchain path`
says which. With none the build fails naming `qb64rust toolchain install`, which downloads the pinned llvm-mingw
release (the clone's toolchain byte for byte) and is the only thing that downloads. The QB64pe folder (where
`DECLARE LIBRARY` names and relative words of the extra link flags are looked for): `--qb64pe-root <dir>`, else
`QB64RUST_QB64PE_ROOT` (empty: none), else the clone; without one, the include root. The fragments, the copy of `qbx.cpp`, `qbx.o` and the `.sym` file go into `<exe>.qb64rust\` next to the
executable (characters other than `A-Z a-z 0-9 . _ -` in that folder name become `_`, because `make` cannot take
them; the executable is linked there and moved into place; the folder is deleted after a successful build unless
`--keep-build`), or, when the path of the executable's folder has a space or another character `make` misreads, into
`build\programs\<key>\` of the copy of libqb; libqb objects are built into the copy's git-ignored places if missing (the first build after a
checkout builds those its flags need, about 40 s for a console program). Nothing is written into the clone, and no
tracked file of the copy changes. `-z` keeps that folder: run over many files (to collect diagnostics), it leaves a
`<name>.exe.qb64rust\temp\` next to every program without errors, so give `-o` a scratch folder outside the repo and
the clone, or use `--dump tree`. The QB64pe Windows release works as the root too (CI uses it). `-f:OptimizeCppProgram=true` builds
with `-O2` as `qb64pe` does; `-f:ExtraLinkerFlags=<value>` adds the value to the end of the link command as `qb64pe`
does (the test runner gives `tools\screen\screen_state.cpp` this way; the build cache's key takes the value and the
contents of a file it names; a relative name is the QB64pe folder's file, as `qb64pe` links in its own folder);
`-f:GenerateLicenseFile=true` has the `Makefile` write the licences of the
parts the program links, moved beside the executable as `<exe>.license.txt` (`build.rs`, `license_path`; the build
cache keeps the file with its executable, and an entry without it is no hit for a build that asks for it);
`-f:StripDebugSymbols=false` leaves the executable unstripped (`STRIP_SYMBOLS=n`, as `qb64pe` passes it; the
`Makefile`'s `objcopy --strip-unneeded` otherwise removes the local symbols and the debug information, and keeps
the global ones); other `-f:` settings are "not supported yet".

`--debug` (`m5-debug-build-symbols`) builds a program for a debugger: its own objects with `-g` and never `-O2`
(`OptimizeCppProgram=true` is left out, with a line on the console unless `-q`), the executable unstripped, libqb's
objects as for any build. The C++ is the same as without it; the `#line` directives the emitter writes before every
C++ line become the line table, so the toolchain's `lldb` stops at a `.bas` line. Beside the executable it writes
the debug symbol file `<exe>.debug.json` (`codegen-cpp\src\debug.rs`, spec `compiler/debug-info`): the files,
procedures, variables (C name and how the value is reached from it), user types (members at their offsets) and the
fixed layouts (the array descriptor's slots, `qbs`), version 1; every build removes one an earlier build left, with
the earlier executable, and a build without `--debug` writes none. `--dump debug-info` prints it without building. The build cache keeps debug, unstripped and
plain builds apart.

`--coverage` (`codegen-cpp\src\coverage.rs`, `cws-whole-game`) builds a program that counts each source statement
it runs; at exit, when `QB64RUST_COVERAGE` names a file, it appends one record to it: each source file with its path
relative to the main file's folder and the FNV-1a 64 hash of its text, then each statement as file, line, column
and count (unrun ones included). Statements at one position share an entry; the jumps the lowering adds for a
block (`Stmt::own`) have none. Without the option the C++ is unchanged; with it the fragments differ, so the build
cache keeps the two builds apart. `--dump cpp --coverage` shows that C++. The records are read by
`tools\coverage\coverage.py`.

`--libqb-coverage` (`build.rs`, OpenSpec change `libqb-coverage`) builds libqb, the program and the link with
clang's source-based coverage, Windows only. Its objects go in a build folder of their own, `libqb\build\windows-coverage-<key>\`, so
the ordinary build's objects are never rebuilt for it. At exit the program writes its counts to the file `LLVM_PROFILE_FILE` names (`%p` in
the name gives each process a file of its own). The build key differs from an ordinary build's.

`--trace-values` (`codegen-cpp\src\trace.rs`, OpenSpec change `value-trace`) builds a program that records the
value each store leaves in a variable. An entry is a scalar variable, an array (all its elements together) or a
member path of a user type (`P.POS.X`). At exit, when `QB64RUST_TRACE` names a file, the program appends one
record to it: each entry's stores, its distinct values with their counts and first lines, and its range. The
record call stands where the store is made and reads through the address the store used, so the program
evaluates nothing twice. A statement that fills an array with new values (`b() = a()`, `GET #` into a whole
array) is recorded element by element. Stores that are not recorded by value are counted by statement: those
that write zeros (`REDIM`, `ERASE`), stores at an address (`POKE`, `_MEMPUT`), and arrays passed by reference.
`Op::stores` in the `ir`
crate says which group each operation is in. Without the option the C++ is unchanged. `--dump cpp
--trace-values` shows the traced C++. The records are read by `tools\trace\value_trace.py`, and their format is in
`tools\trace\README.md`.

## Building on Linux

On Linux x64 (glibc) the compiler builds and runs as on Windows (OpenSpec change `m7-linux`, spec
`compiler/platforms`); what differs is the C++ toolchain, which is the system's (`DECISIONS.md` 2026-10-28):
`g++`, `make` and `objcopy` from `PATH` (or a folder with `bin/g++` and `bin/make` given by `--toolchain-root` or
`QB64RUST_TOOLCHAIN_ROOT`), the distribution's development packages for OpenGL, GLU, X11 and ALSA, and `lldb-dap`
for the debugger. Nothing is downloaded: `qb64rust toolchain install` checks them and prints the packages to
install for the distribution it detects. On Ubuntu 24.04:

```
sudo apt-get install build-essential libglu1-mesa-dev libasound2-dev libx11-dev libxrandr-dev lldb
cargo build --release
target/release/qb64rust -x prog.bas            # writes prog, no extension, as qb64pe does on Linux
```

Rust comes from `rustup`; `rust-toolchain.toml` pins the version, which `rustup` installs at the first `cargo` in
the folder.

**From this Windows machine, in WSL.** Development stays on Windows; the Linux runs happen in WSL's Ubuntu 24.04,
in a copy of the working tree, never in `/mnt/c` (a Linux build would overwrite libqb's Windows objects, which are
built inside `libqb\`, and `/mnt/c` is slow for twenty thousand files; design D7 of `m7-linux`).
`tools/linux/sync.sh [--checksum] [dest]`, run from WSL in the Windows tree, copies the files of `git ls-files -co
--exclude-standard` into the tree's own Linux copy (uncommitted edits included, nothing staged) and deletes there
the files that are gone on Windows; what a Linux build writes there is ignored by git and kept. **One copy per
source tree**, named from the tree's folder in lower case (`tools/linux/copy.sh`): `~/qb64rust` for the checkout
`QB64Rust`, `~/qb64rust-full` for the worktree `QB64Rust-full`. Each copy follows one tree, and rsync is given only the
files git reports changed since the last sync (the commits since, `git status` now and at the last sync), so an
unchanged tree is synced in seconds; `--checksum` gives it every file, compared by content (about three minutes
through `/mnt/c`), the exact form `--force` and a tree's first `just merge` use (a later merge syncs from git's
list once an earlier merge's sync passed). `tools/linux/run.sh <command>` runs a command in
the copy of the tree it is run from.

`run.sh` keeps every window and sound off the host's desktop and speakers. Without it, WSLg would show them there.
The command runs on a display of its own from `xvfb-run` (1280 × 1024, as in CI), with `WAYLAND_DISPLAY` cleared.
`XDG_RUNTIME_DIR` points to an empty folder of the run, so that libpulse cannot find WSLg's PulseAudio socket. A
program then plays its sound through ALSA, which the runner points at its null device. A command typed in WSL
without `run.sh` still uses WSLg. Set-up, once:

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal
sudo apt-get install ... xvfb                  # the packages above and Xvfb (by the user: sudo)
```

then each time:

```
cd /mnt/c/<the repository> && bash tools/linux/sync.sh
cd ~/qb64rust && cargo build --release           # ~/qb64rust-full from the worktree QB64Rust-full
```

## Building on macOS

On macOS with Apple silicon the compiler builds and runs as on Linux (OpenSpec change `m8-macos`). The C++
toolchain is Apple's (design D3 of `m8-macos`): `clang++`, `make` and `nm` as `xcrun` finds them, from the Xcode
Command Line Tools or Xcode. `objcopy` is not needed. libqb's `Makefile` builds with `OS=osx` and takes the system's
frameworks (OpenGL, Cocoa, CoreAudio), so there are no packages to install. The debugger takes the `lldb-dap` that
`xcrun -f lldb-dap` names (Xcode 16 or later). On a Mac with neither:

```
xcode-select --install
cargo build --release
target/release/qb64rust -x prog.bas            # writes prog, no extension, as qb64pe does on macOS
```

Rust comes from `rustup`, as on Linux. An Intel Mac is not supported: a build there stops with the "not supported"
message.

**There is no Mac in the project** (design D9 of `m8-macos`). What only a Mac can show runs on GitHub's `macos-15`
runner, through `.github/workflows/macos-suites.yml`, started by hand on a pushed branch:
`gh workflow run macos-suites.yml --ref <branch> -f mode=run -f suite=corpus -f "list=--list tests/corpus/slice.list"`.
Its modes are described at the top of the file. Files a run records come back in its artifact (`gh run download`),
and are scanned for the runner's home folder and host name before they go into the repository.

## What the compiler supports

What a program may use, and how it behaves, is in the merged specs under `openspec\specs\` (one home per
behaviour, `studies\archive\31` item 2). How and where a change built it is in that change's `design.md` and `tasks.md`
(`openspec\changes\archive\`); what it left "not supported yet" on purpose is in `SOMEDAY.md` ("Deferred
QB64pe features"); what the corpus and upstream programs still need is the demand report (`--report unsupported`, above). The
catalogue this section held until 2026-10-16, with the code each feature lives in, is
[`studies\archive\support-record.md`](../docs/studies/archive/support-record.md) (closed: a new change adds nothing to it or here).

| Area | Spec (`openspec\specs\…\spec.md`) |
|---|---|
| Stages, preprocessor (`$IF`, `$LET`), included files, the build, the build cache | `compiler/pipeline` |
| Command line, `-f:` settings, warnings, the demand report | `compiler/cli` |
| The fixes switch: `qb64rust.toml`, `--fixes`, `--fix`, `--list-fixes` | `compiler/fixes` |
| The extensions switch: `$EXTENSIONS`, the `[extensions]` table, `--list-extensions` | `compiler/extensions` |
| The editions `qb64pe` and `next`: `[project]` `edition`, `--edition`, `--list-editions` | `compiler/editions` |
| `qb64rust init`, which writes a folder's `qb64rust.toml` | `compiler/project-init` |
| UTF-8 source files: `'$ENCODING`, the byte order mark, `qb64rust convert` | `compiler/source-encoding` |
| Lint warnings and the `[lints]` table | `compiler/lints` |
| `--debug` builds, the debug symbol file `<exe>.debug.json` | `compiler/debug-info` |
| Call-trace and value-trace builds | `compiler/call-trace`, `compiler/value-trace` |
| `--target wasm`, and `qb64rust serve` | `compiler/wasm-target`, `compiler/web-serve` |
| `-y`, the layout settings, the format oracle | `compiler/format`, `testing/format-oracle` |
| Console and window, `$CONSOLE`, `$SCREENHIDE`, `$EXEICON`, window built-ins | `language/console-and-window` |
| Procedures, parameters, `SHARED`, `STATIC`, `COMMON` | `language/procedures` |
| `ON ERROR`, `RESUME`, `ERROR`, `ERR`, `ERL` | `language/error-handling` |
| Control flow, `SELECT CASE`, `ON … GOTO`/`GOSUB` | `language/control-flow` |
| `CONST`, `OPTION _EXPLICIT`, the auto-included constants | `language/constants` |
| `ENUM` (extension `ENUM`) | `language/enums` |
| `MODULE`, `EXPORT`, `IMPORT` (extension `MODULES`) | `language/modules` |
| `LIST OF`, `MAP OF`, `FOR EACH` (extension `COLLECTIONS`) | `language/collections` |
| Numeric types, operators, literals, conversions | `language/numeric-semantics` |
| The order in which the parts of an expression, call or statement are evaluated | `language/evaluation-order` |
| `$CHECKING:OFF` and `$CHECKING:ON` | `language/run-time-checks` |
| `DEFINT` … `DEFSTR`, `_DEFINE` | `language/default-types` |
| Arrays, `TYPE`, member arrays, `_DYNAMIC` members, whole-array assignment | `language/arrays-and-types`, `language/unstable-features` |
| `STRING * n` | `language/fixed-length-strings` |
| Built-in functions and statements in general | `language/builtin-functions`, `language/builtin-statements` |
| Files by number; `GET`/`PUT`, `FIELD`; `PRINT USING`; `DATA`/`READ` | `language/file-io`, `language/record-files`, `language/print-using`, `language/data-read` |
| Screen, images, fonts, mouse | `language/screen-output`, `language/images`, `language/fonts`, `language/mouse` |
| `_KEYHIT`, `_KEYDOWN`, `_KEYCLEAR`; devices, `STICK`, `STRIG` | `language/keyboard`, `language/device-input` |
| `_LOGTRACE` … `_LOGERROR`, `_LOGMINLEVEL` | `language/logging` |
| `SOUND`, `PLAY`, `BEEP`, the sound handles | `language/sound` |
| `_MEM`; `DEF SEG`, `VARPTR`, `PEEK`/`POKE` | `language/mem-blocks`, `language/conventional-memory` |
| `$ASSERTS`, `$DEBUG`; checksums, compression, base64 | `language/asserts-and-debug`, `language/data-processing` |
| `DECLARE LIBRARY` | `language/external-libraries` |
| `ON TIMER`, `ON KEY`, the event switches, `KEY ON`/`OFF`/`LIST` | `language/events` |
| The network functions, `_SOCKETS_`, `_ENCODEURL$`/`_DECODEURL$` | `language/network` |
| `$EMBED`, `_EMBEDDED$` | `language/embedded-files` |
| `SUB _GL`, the OpenGL constants and routines | `language/opengl` |
| The language server | `editor/language-server` |

Not listed, as they are not about what the compiler accepts: the VS Code extension's other specs
(`editor/build-run`, `editor/compiler-diagnostics`, `editor/debug-launch`, `editor/formatting`,
`editor/language-support`, `editor/new-project`, `editor/packaging`, `editor/project-setup`,
`editor/test-explorer`), the compiler download (`compiler/download`) and the test
sets' (`testing/…`).

Anything else gets a "not supported yet" error, never wrong code. **Every form the old compiler accepts parses**
(`m2-parser-breadth`: `tests\known_parse_gaps.list` is empty): parsed into typed nodes but still marked by `sema`
are line numbers and jumps to them (also as `ON … GOTO` and `RESTORE` targets), the other built-in functions, event handlers and switches, `STOP`, `RUN`,
`READ`, `INPUT`, `INPUT #` or `SWAP` with a whole array, every other
built-in statement read by its template (`TIME$ =`, ...), the declaration
forms (arrays named `name$n`,
`_MEMPUT`/`_MEMFILL … AS type`), `CHAIN`, type names as arguments, the
constants of QB64pe's auto-included file that are not computed yet and the names of its other auto-included
files; of arrays and `TYPE`:
whole arrays (`x()`) where neither an array parameter nor a whole-array assignment takes them (`PRINT a()`),
whole-array assignment of names with a type suffix (`a%() = b%()`), member arrays not marked `_DYNAMIC` with a bound that
names a `CONST`;
`DEF FN` is an error, as in QB64pe. After a declaration
marked "not supported yet", later real errors are dropped (the follow-on rule, design D10 of `m2-parser-breadth`):
the program is rejected by the mark, and no error is reported that the declaration might have prevented.

A panic is reported as `qb64rust: internal compiler error: <message> at <source location>`, with the input file;
the executable is removed and the exit code is 3 (every other failure exits with 1). `QB64RUST_TEST_PANIC=1`
panics on purpose, for the CLI test only.

## Tests

| Tier (`studies\archive\19`) | Command | What |
|---|---|---|
| 1 | `cargo test` | Unit tests; lexer and parser snapshots; symbol-table snapshots; `tests\frontend\` by mode line (included files under `tests\frontend\inc\`); every input set through the front end with its included files (`inputs.rs`: corpus, `tests\upstream`, snippets, `tests\differential`, the real programs of `tests\programs`, and from the clone `qbasic_testcases` and the old compiler's sources, `qb64pe.bas` through all its includes; no panic, exact round trip of every tree, the copy equals the clone, the three lists of `tests\upstream\README.md`); the programs of `tests\corpus\slice.list` without diagnostics; every program with an `.err` file rejected; reserved names of variables and procedures against the measured lists (`names.rs`); the seeded mutation test (`mutate.rs`); the command line; the differential programs equal to what the generator writes, each with its recording (`difftest\tests\fresh.rs`) |
| 1 | `cargo test -p qb64rust-format`, `cargo test -p qb64rust-driver --test it format_oracle::` | The formatter: `apply_layout_indent$`'s steps (unit), each layout rule with `qb64pe -y`'s output for its input (`format\tests\rules.rs`); every recording of the format oracle (`tests\format\README.md`) formatted in process, equal to the recording, the same typed tree, and the same again when formatted twice (`format_oracle.rs`, about 1 s; `QB64RUST_FORMAT_DIFFS=<file>` writes every line that differs); it prints the statement forms no recording reaches |
| 1 | `cargo test -p qb64rust-driver --test it fuzz_regressions::` | Every input of `tests\fuzz\regressions\` through `qb64rust_driver::probe` for all three fuzz targets, without a panic or a broken round trip; the fuzz dictionary has its words (`fuzz_regressions.rs`) |
| By hand | `just fuzz <parse\|compile\|server\|all> <minutes>` | Coverage-guided fuzzing of the front end with `cargo-fuzz`, in WSL; not part of `quick`, `full` or `merge` (`tools\fuzz\README.md`) |
| 2 | `python tools\legacy_tests\run_legacy_tests.py --suite format --qb64 target\release\qb64rust.exe`, `--suite format-corpus --qb64 target\release\qb64rust.exe --jobs 8` | QB64pe's own `format_tests` (24 variants, every setting) and the format oracle through the command line |
| 1 | `cargo test -p qb64rust-lsp` | The language server: encoding tables against `iconv-lite`'s bytes, positions, URIs (unit); symbols and folding snapshots and every go-to-definition form on `lsp\tests\fixtures\outline.bas` (`features.rs`); the protocol scenarios of spec `editor/language-server` through an in-process connection (`server.rs`, the check with a stand-in front end; with the driver's, `driver\tests\check.rs`: every `check-fail` program of `tests\frontend` published as the CLI reports it); the walks over every corpus and upstream program (`walk.rs`) |
| 1, by hand | `cargo test -p qb64rust-driver --test it cli:: -- --ignored` | The command-line scenarios that build an executable; about 30 s with the copy's libqb objects built. Unattended (`driver\tests\support`): every child has a deadline, a compiler or toolchain run 900 s (room for a first build of the libqb objects), a built program 60 s, after which its process tree is killed and the test fails naming the phase; programs run with `QB64PE_NOPROMPT=y`, so no runtime-error dialog waits for a person; no lock of the clone is taken (they run nothing there), and every compiler they start is given the objects' lock (`tools\legacy_tests\README.md`, "Locks"). `--nocapture` shows a `cli-time <test> <phase> <seconds>` line per child. The `debug_*` tests build with `--debug` and drive the clone's `lldb.exe -b` (`support::lldb`, 120 s): a breakpoint by `.bas` line, `next`, `step` and `finish`, a `RESUME` retry, each storage read through the symbol file's names, a stop at libqb's `error`; `--nocapture` also shows each run's `lldb stops: [...]` (what they measured: `openspec\changes\archive\2026-10-25-m5-debug-build-symbols\design.md`, "Measured"); with `QB64RUST_LLDB_LOG=<file>` `lldb` writes its log of stepping, threads and the process there. The `dap_*` tests drive `qb64rust dap` and the real `lldb-dap` through a small client (`support::dap`, 60 s a wait), one per requirement of spec `editor/debug-adapter` that runs a program, `dap_run_in_terminal` the extension's default console (the client answers `runInTerminal` and types the program's input; `openspec\changes\archive\2026-10-25-m5-debug-launch\design.md`, "Measured") and `dap_args` the arguments as `lldb-dap` passes them; `lldb_dap_measured_*` drive the clone's `lldb-dap` alone, for the facts the proxy rests on (`openspec\changes\archive\2026-10-25-m5-dap-proxy\design.md`, "Measured") |
| 1 | `cargo test -p qb64rust-driver --test it unit_tests::`; by hand `-- --ignored` | `qb64rust test`, the unit tests of BASIC code (spec `compiler/unit-tests`; `driver\src\unit_tests\`): one test per scenario on the fixtures of `tests\unit_tests\` (its `README.md`). Listing and the usage errors always run; the scenarios that build a test file, and the check that `qb64pe.exe` builds the same entry point and library and writes the same result lines (`the_old_compiler_builds_the_same_protocol`, the clone's lock taken alone), are `#[ignore]`d. Each run gets a temp folder of its own, so nothing a failing fixture keeps is left behind. Unit tests of discovery, the entry point, the loader, the judge and the output: `cargo test -p qb64rust-driver --lib unit_tests` |
| 1 | `cargo test -p qb64rust-dap` | The debug adapter: framing, the symbol file read from every `debug_info_*` snapshot of the driver's tests, the value formats, the parser of `evaluate`, the error texts held to libqb's `error_handle.cpp` (unit and `symbols.rs`); the passthrough and `seq` maps (`proxy.rs`); and every rewrite against a scripted stand-in for `lldb-dap` on the fixture `tests\fixtures\kinds.bas` with the symbol file the compiler writes for it (`session.rs`: launch, its own breakpoints, the stack, stepping, the error stop; `values.rs`: variables, evaluate, set value, data breakpoints, set next line) |
| 1 | `python -m unittest discover -s tools/legacy_tests -p "test_*.py"` | The test runner's own rules (`tools\legacy_tests\README.md`, "Tests of the runner"): what "pass" means and what gets recorded, without a compiler; also in CI (`rust.yml`, job `test`) |
| 2 | `python tools\legacy_tests\run_legacy_tests.py --suite corpus --qb64 target\release\qb64rust.exe --list tests\corpus\slice.list` | The listed corpus programs end to end against the output recorded from `qb64pe.exe` |
| 2 | `python tools\legacy_tests\run_legacy_tests.py --suite compile --qb64 target\release\qb64rust.exe --list tests\upstream\pass.list` | The upstream programs of the pass list end to end (`tests\upstream\README.md`); also in CI (`rust.yml`, job `tier2`) |
| 2 | `python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\differential --qb64 target\release\qb64rust.exe --list tests\differential\pass.list` | The differential programs of the pass list end to end against their recordings (`tests\differential\README.md`); also in CI |
| 2 | `python tools\callsite\callsite.py --jobs 8` | The call-site check (`tools\callsite\README.md`): for each program of `tests\callsite`, the libqb call the new compiler writes for one built-in statement or function equals the old compiler's (`-z`, nothing built or run). The old compiler's C++ is kept per program in `target\callsite-cache`: with it filled the 2,650 programs take 32 to 42 s with `--jobs 8` (138 s with one job, 2026-10-31), and the old side of a program it lacks is written one at a time. Needs `qb64pe.exe` in the clone; also in CI. A new plain built-in comes in with a program here |
| 2 | `python tools\self_build\self_build.py` | The self-build check (`tools\self_build\README.md`): the new compiler builds QB64pe's own compiler, and the result translates QB64pe's source to the same C++ as `qb64pe.exe`, byte for byte. Needs `qb64pe.exe` in the clone |
| 2, after a change to libqb's window or input code | `python tools\self_build\ide.py` | The IDE check (`tools\self_build\README.md`): QB64pe's IDE, built by the new compiler, driven in the test VM and held to pictures of the original |
| 2, at a merge into `main` | `python tools\diagnostics\old_wording.py`, then after a release build `--check` | The table of the old compiler's wording from recorded rejections, and every note on them equal to the recorded message (`tools\diagnostics\README.md`) |

**When to run what** (`AGENTS.md` working rule 6): `cargo test -p <crate>` while working; `just quick` before
handing over files to stage; `just full` in a worktree of the commit, and `just merge` there before a merge into `main`; `just check
<target>` for one crate, suite, list or program (`tools\check\README.md`: the layers, what stands, the narrowing).
A step's result stands while its inputs are unchanged, so a run repeats nothing a change did not reach; inside a
suite the pass cache (`--pass-cache target\pass-cache-2`) serves the programs whose build inputs and recordings
are unchanged (`tools\legacy_tests\README.md`). The workspace's tests run under `cargo nextest`
(`.config\nextest.toml`), each crate's integration tests one binary (`crates\<c>\tests\it\`): a module's tests
alone are `cargo nextest run -p <crate> -E 'test(/^<module>::/)'`, or `cargo test -p <crate> --test it
<module>::`. Runs of the new compiler may run side by side (`tools\legacy_tests\README.md`, "Locks"). CI runs
only when started by hand, its `tier2` job only when its box is ticked.

The tools: `cargo install just --locked` and `cargo install cargo-nextest --locked` (without nextest `check` runs
`cargo test` and says so). `bacon` is optional: `cargo install bacon --locked`, then `bacon nextest -- -E 'not test(/^inputs::/)'` in
a terminal of its own reruns the workspace's tests but inputs.rs's on every save, with the build warm (its
built-in `nextest` job; no `bacon.toml`).

Tier 2 locally: add `--jobs 8 --build-cache target\build-cache` to each command. `--jobs` runs programs in
parallel; `--build-cache` (environment variable `QB64RUST_BUILD_CACHE`, `driver\src\build.rs`) skips `make` for a
program whose C++ build has the same inputs as an earlier one's (the fragments, the copy's `qbx.cpp`, `Makefile`
and every file of its `internal\c` that no build writes, by size and time, the clone's toolchain, the options), so
after an edit only the programs whose C++ changed are rebuilt, and a compile with `qb64pe.exe` in the clone throws
nothing away; every program is still compiled by `qb64rust`, run and compared. CI uses neither. At a run's end the
runner removes the cache entries used longest ago until the folder holds at most `--build-cache-limit` GB (default
10; a reused entry gets a new modification time), and any `.part` file a stopped build left a day ago or more.
A run of the runner or of `callsite.py` compiles with a copy of `qb64rust.exe` made at its start
(`target\test-bin\<hash>`), so the compiler may be built again, and tier 1 run, while a tier 2 run goes on
(`tools\legacy_tests\README.md`, "The compiler a run tests").
The slice list holds screen programs (`screen/<name>`, checked by the state of the screen they leave,
`tools\screen\README.md`): each shows its window on the desktop for about 0.3 s, several at a time with `--jobs`,
and a key typed just then can reach one (`SOMEDAY.md`: a desktop of their own).
The full corpus with the old compiler also takes `--jobs 8` (private copies of `qb64pe`,
`tools\legacy_tests\README.md`): about 4 minutes instead of 12.

**"Not supported yet."** A diagnostic either reports an error in the program or is marked "not supported yet"
(`Diagnostic::unsupported`, printed `error: not supported yet: <message>`; the summary says how many). `sema` and
the parser mark every construct they do not handle; the parser also marks a generic syntax error ("expected ...")
at a BASIC word or operator (`syntax_error`). The three lists in `tests\` hold the programs where this does not
yet match the old compiler's verdict (since `m2-parser-breadth`, `known_false_errors.list` and
`known_parse_gaps.list` are empty); after a change, regenerate them with `QB64RUST_UPDATE_LISTS=1 cargo test -p
qb64rust-driver --test it inputs::` and review the diff (entries may only go away).

**Mutation test.** `QB64RUST_MUTATE_SEED` and `QB64RUST_MUTATE_COUNT` (mutants of each kind, byte-level and
line-level, per corpus program, default 10) change the run; a mutant the front end accepts also goes through lowering
and C++ generation; a failure prints the seed to rerun with and writes the mutant to `target\mutate-failure.bas`.

Time of tier 1, measured 2026-10-07 after `m2-parser-breadth` groups 7 and 8 (debug build already built, 16
threads, clone present): `cargo test` takes 9.5–9.9 s over three runs, `inputs.rs` 6.1 s of it, most of it
`qb64pe.bas` parsed through all its included files (after `m2-control-flow-slice`: 4.9–5.4 s, `inputs.rs` 2.4 s). The budget is a minute (design of `m2-upstream-tests`); past
it, the clone sets would run in release only.

`tests\frontend\*.bas` start with a mode line, `' TEST: <mode>`:

| Mode | Checks |
|---|---|
| `parse-ok` | no syntax errors; the tree prints back to the file |
| `check-ok` | no errors after `sema` |
| `check-fail` | at least one error; the diagnostics are a snapshot |
| `typed`, `ir`, `cpp` | no errors; the typed tree, the IR or the C++ fragments are a snapshot |
| `ir-next`, `cpp-next` | as `ir` and `cpp`, for a program held to the rules of the edition `next` |
| `coverage` | no errors; the C++ fragments of a `--coverage` build are a snapshot |
| `trace` | no errors; the C++ fragments of a `--trace-values` build are a snapshot |
| `debug-info` | no errors; the debug symbol file of a `--debug` build is a snapshot, the files' paths relative to the test folder |

The mode line is a comment, so `qb64pe.exe` ignores it.

### Snapshots

Snapshot tests use [`insta`](https://insta.rs). The `.snap` files are committed next to the tests
(`crates\syntax\tests\it\snapshots\`, `crates\sema\tests\it\snapshots\`, `crates\driver\tests\it\snapshots\`, the last named `<file>.<mode>.snap`). A
changed output fails `cargo test` and writes a `.snap.new` file. Review with `cargo insta review` (install with
`cargo install cargo-insta`) or read the `.snap.new` file and rename it over the `.snap` file to accept it. To
write all new snapshots in one run: `INSTA_FORCE_PASS=1 INSTA_UPDATE=new cargo test`, then review every
`.snap.new`.

`QB64RUST_NO_FOLD=1` turns integer constant folding off; it is for checking that folding changes no result (run
tier 2 with it set), not for normal use.

## Dependencies

The compiler itself has one: `sema` has `astro-float-num` (pure Rust, MIT; with `itertools` and `lazy_static`),
the high-precision reference behind the `CONST` evaluator's functions and its exact decimal conversions
(`consteval.rs`, `f80.rs`, `certify.rs`; `DECISIONS.md` 2026-10-17). The language server (`lsp`) has `lsp-server` (the transport and message loop,
synchronous) and `lsp-types` (the protocol types), with `serde_json` for their messages; they bring `serde`,
`crossbeam-channel`, `fluent-uri` and a few more. `serde_json` also reads the built-in table at build time, and
`insta` and `tempfile` serve the tests. `cargo deny check` (`deny.toml`; CI job `deny` in `rust.yml`; install with
`cargo install cargo-deny --locked`) keeps licences (MIT, Apache-2.0, Unicode-3.0), advisories and sources in view.
The policy (decided 2026-10-07):

- Take a crate for a protocol or for test infrastructure when the need arrives: `lsp-types` and `lsp-server` for
  the language server, their DAP equivalents for the debugger, `insta` for snapshots, `tempfile` for scratch
  folders that are deleted when a test fails.
- No crate that takes source as `str` (`rowan`, `logos`, `ariadne`, `codespan-reporting`): source is bytes
  (`studies\archive\15` §1). No crate that replaces a pipeline stage or the analysis model (`salsa`; `DECISIONS.md`,
  2026-10-04).
- Performance crates (`memchr`, `rustc-hash`, `indexmap`, `rayon`) only after a measurement shows the need.
- A numeric crate where exact or high-precision arithmetic cannot reasonably be written here, guarded so that a
  fault in it cannot become a wrong value in a program (`astro-float-num`, 2026-10-17: its results are checked at
  two precisions and against fixed values, and anything it cannot settle is "not supported yet").
- Not needed at this size: `clap` (the flags copy `qb64pe`'s `-x`, `-z`, `-f:name=value`, about 80 lines by hand),
  `thiserror`/`anyhow` (driver errors are messages), per-file test runners (`libtest-mimic`: the harnesses already
  name each failing file and share one run over all inputs).
- `cargo-deny` comes with the first dependency that is not build- or dev-only (`studies\archive\21` item 7; added with the
  language server, 2026-10-08); it also enforces working rule 3 of `AGENTS.md` (no GPL code by way of a crate).

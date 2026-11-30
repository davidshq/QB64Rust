# Changelog

## Unreleased

- **Run in Browser (experimental).** "QB64: Run in Browser" builds a window program for a web page and serves it on
  this machine; from a command prompt, `qb64rust -x --target wasm game.bas` and then `qb64rust serve game.bas
  --open`. The folder `build\web` is what a web host needs. It needs the Emscripten SDK, 815 MB, which the first run
  asks to download and `qb64rust toolchain install --target wasm` fetches. What a page has and does not have, such
  as `SHELL`, is in the reference's chapter "The wasm target" (README, "Features"; MANUAL, "A game in a
  browser").
- **The call stack of a runtime error.** A program built with `--call-trace`, with `call_trace = true` in
  `qb64rust.toml` or for the debugger lists, under the error's line, the SUBs and FUNCTIONs that were running and
  the line of each call (MANUAL, "The call stack of a runtime error").
- **UTF-8 source files.** A file that says it is UTF-8, by a line `'$ENCODING:UTF8` or by `encoding = "utf-8"` in
  `qb64rust.toml`, has each character of its strings stored as its code page 437 byte: `LEN("─")` is 1 and the
  screen shows `─`. `qb64rust convert --to utf8|cp437` rewrites files. A file that declares nothing is read as
  before, and the warning `undeclared-utf8` names one that looks like UTF-8 (MANUAL, "UTF-8 source files").
- **More lint warnings.** `never-set`: a variable of a SUB that is read and never set. `single-fraction`: a SINGLE
  set to a fraction such as `.3` and used in a product stored in an integer. `pds-function`: `CURDIR$`, `DIR$`,
  `STACK` or `SAVEPOINT` with no argument, which are BASIC PDS 7.1's functions and plain variables in QB64
  (MANUAL, "Warnings about likely mistakes").
- **`exclude` in `qb64rust.toml`.** `exclude` in `[project]` names files and folders the editor leaves alone: no
  errors, no warnings, no formatting (MANUAL, "The settings file").
- **Two rewrites in the formatter**, both off by default. `qb64rust.format.oneStatementPerLine` puts each
  statement of a line packed with colons on a line of its own, and `qb64rust.format.blockIf` writes a single-line
  `IF` as a block. Each is also a code action on a line.
- **A syntax error at `AndAlso` or `OrElse` asks "did you mean `_ANDALSO`?"**, as for any word that is QB64's with
  an underscore.
- **Eighteen forms that QB64pe rejects are plain errors now.** They were "not supported yet" here. Among them:
  `VARPTR` of a `TYPE` member and `_OFFSET` of a whole `STRING` array.
- **Libraries.** A `DECLARE LIBRARY` header beside a `$USELIBRARY` file is found from any working folder. A
  library SUB and FUNCTION of one name are accepted, as in QB64pe. A `DECLARE FUNCTION` may give its type after
  `AS`, a library's parameter may have a procedure's name, and an array may have a constant's name.
- **Strings past 2 GB.** A program whose strings pass 4 GB together no longer crashes. A concatenation longer than
  2,147,483,647 bytes and `_READFILE$` of a file of 2 GB or more are runtime errors (`DIVERGENCES-QB64PE.md` D-066,
  D-067).
- **Five fixes QB64pe made after 4.7.0.** `_TITLE$` and `_DROPPEDFILE$` no longer read freed memory, `_ICON` does
  not hang with `$SCREENHIDE`, `TIMER` with an accuracy finer than .001 reads microseconds, and `_SNDCLOSE` frees
  a `_MEMSOUND` block safely (D-080 to D-084).
- **A window of the screen's size at any display scale on Windows.** At 125% a 1280 x 960 screen got a window of
  1024 x 768 pixels (D-079).
- **The fix `quickbasic-argument-errors`.** With it on, the arguments QuickBASIC 4.5 rejects raise error 5: `0 ^
  -1`, `INSTR` and `MID$` with a start below 1, `SPACE$` and `STRING$` of a negative count. Off by default.
- **A language reference.** `docs/reference` has a page for every statement, function, keyword and metacommand,
  with examples that are recorded test programs.
- **`PRINT` with a comma ends when a console program's output goes to a file.** On Windows, `program > out.txt`
  with `PRINT "a", "b"` in a `$CONSOLE:ONLY` program wrote spaces for ever, as QB64pe's program does. It now
  writes the console's 10-column zones and ends (`DIVERGENCES-QB64PE.md` D-011).
- **Known limits of this release.**
  - A few forms that QB64pe accepts give the error "not supported yet", which names the form: `CALL INTERRUPT` and
    `CALL INTERRUPTX`; `VARPTR`, `VARSEG` and `VARPTR$` of a whole array of strings or of a `TYPE`; `_OFFSET`,
    `_MEMGET`, `_MEMPUT` and `_MEMFILL` of a variable-length string element or of a `_DYNAMIC` member array; a
    `STATIC` variable in a SUB beside a `DIM SHARED` one of the same name; a `TYPE` named like a keyword; a string
    element in parentheses as an argument, `f((a$(1)))`.
  - A few programs that QB64pe compiles stop at "name already in use", among them programs that include InForm-PE's
    `InFormPropertyGrid.bm`.
  - Run in Browser is experimental: a page has no `SHELL` and no window of the system, and a very deep recursion
    ends the page's program without error 256. The reference's chapter "The wasm target" lists the rest.
  - On Linux with no sound device, a program that plays sound can crash, as QB64pe's does.
  - There is no macOS release.
- **Set Up Project.** The new command "QB64: Set Up Project" asks where the program goes and which data files it
  reads, and has `qb64rust init` write the folder's `qb64rust.toml`. The file lists every other setting as a
  commented line (README, "Features").
- **A program built with `qb64rust` is next to its source again**, as with QB64pe, unless `qb64rust.toml` names an
  output folder or has a `copy` list. Builds from `main` since 2026-11-21 put it in a folder `build`. That folder
  is no longer used and can be deleted.
- **Signature help, include links and snippets.** Typing a call's arguments shows the built-in's form or the SUB's
  header, with the argument under the cursor marked. Ctrl+click on an `$INCLUDE`'s file name opens the file. Nine
  snippets write the blocks (`SUB`, `FUNCTION`, `SELECT CASE`, `TYPE`, `FOR`, `DO`, `IF`) (README, "Language
  features").
- **Tabs.** New indents in QB64 files are spaces, unless VS Code finds the file already indented with tabs. A file
  shown with tabs is told of once, with a button that turns them into spaces as the QB64pe IDE does;
  `qb64rust.tabsNotice` turns the notice off.
- **Build and run settings.** `qb64rust.build.optimize`, `qb64rust.build.licenseFile` and
  `qb64rust.build.extraLinkerFlags` are passed to either compiler; `qb64rust.build.outputFolder` puts the program
  next to the source; `qb64rust.run.terminal` runs it in a window of its own; `qb64rust.run.logLevel` and the
  other `qb64rust.run.log*` settings turn on the runtime's log, as the QB64pe IDE's logging options do (README,
  "Settings").
- **A hover that says what a word does.** A hover on a built-in now gives, after its arguments, the first sentence
  of its page in the language reference: `_CLAMP` "holds a value between two bounds". A keyword such as `FOR` or
  `CASE`, which had no hover, now gives that sentence alone (README, "Language features").
- **Layout and lints in `qb64rust.toml`.** A `[format]` table sets the keyword case, the indent and the layout for
  everyone who opens the project, over the `qb64rust.format.*` settings. A `[lints]` table turns lint warnings off,
  one by one or all at once. A mistake in the file now stops Format Document with a message naming the file and
  line (README, "Project settings"). With the language server off, formatting now needs a `qb64rust` of this
  release: a `qb64rust.path` that names an older one fails with "unknown option `--format-default`".
- **Include files belong to their program.** An open `.bi` or `.bm` file (or a `.bas` file that another includes)
  is checked, formatted and answered as a part of the program that includes it, even when that program is not
  open. The server takes the program from the `main` entry of the `[project]` table in `qb64rust.toml`, else an
  open `.bas` file that includes it, else one on disk. The language status shows the program chosen. A file with no
  program is checked for syntax errors only (README, "Include files").
- **Build, Run and Debug from an include file act on its program.** With `turn.bm` active, Build, Build and Run,
  Run, Debug (F5) and the build task use `CWSTRAT.BAS`, the program the language status shows. Before, they built
  `turn.bm` alone, and every SUB it called from another file was an error in Problems.
- **The debugger's stack names a SUB of a CRLF file without `\x0D`.** The Call Stack showed `SUB greet\x0D` for a
  source with Windows line endings.
- **Formatting a program with an error.** Only a syntax error stops Format Document and `qb64rust -y`; a SUB that
  is not defined or a type error no longer does. `qb64pe -y` writes nothing for such a program
  (`DIVERGENCES-QB64PE.md` D-064).

## 0.3.0

- **Linux x64.** The extension, the compiler and the debugger run on Linux (glibc): a `.vsix` for `linux-x64` and a
  `qb64rust-linux-x64-<version>.tar.gz` download. Programs build with the system's `g++` and the packages libqb
  needs; when they are missing, the first build says which and offers to copy the install command for your
  distribution. The debugger needs `lldb-dap` 20 or later (on Ubuntu, `sudo apt-get install lldb-20`).
  `DECLARE LIBRARY` finds `.so` files and `DECLARE DYNAMIC LIBRARY` loads them; `$IF LINUX` is true there.
- **The same results on Linux as on Windows.** QB64pe leaves the order of a call's arguments and an operator's
  operands to the C++ compiler, so a program whose parts change and read the same state printed other results on
  Linux. Such parts now run left to right, as on Windows, on every platform. `SWAP` with FUNCTION calls in its
  indexes is one case of this (`DIVERGENCES-QB64PE.md` D-054, D-060).
- **The compiler starts on a clean Windows.** `qb64rust.exe` no longer needs Microsoft's Visual C++ runtime
  (`VCRUNTIME140.dll`), which 0.2.0 needed and a fresh Windows 11 does not have.
- **Lint warnings.** In the editor and with `qb64rust -w`: a name used only once, a SUB, FUNCTION or label never
  used, a local variable that hides a `SHARED` one, and code that cannot be reached. Warnings never stop or change
  a build.
- **Unit tests of BASIC code in the Test Explorer.** The `SUB Test…` of each `*_test.bas` file are listed, run one,
  a file or all at a time through the new `qb64rust test`, and their results shown at the SUB (a failed `_ASSERT` at
  its line), with assertions such as `AssertEqualInt` and `AssertEqualStr`. Each test runs in a process of its own
  and passes only when its SUB returned. Tests are for console-only code (README, "Tests").
- **A program that ends on a runtime error exits with code 1.** An error no handler takes (with
  `QB64PE_NOPROMPT=y`, or "no" at "Continue?") or a critical error such as a failed `_ASSERT` now gives exit code 1,
  so scripts and CI can see the failure; QB64pe's program exits 0 (`DIVERGENCES-QB64PE.md` D-012). A program that
  goes on after the error is unchanged.
- **New command-line options.** `qb64rust test --coverage` records line coverage of a test run.
  `qb64rust toolchain install --from-zip <file>` installs the C++ toolchain from a zip already downloaded, with the
  same SHA-256 check. `qb64rust --trace-values` builds a program that records each value stored in a variable.
  QB64pe's switches `-c`, `-e`, `-s` and `-p` are accepted (`-p` removes the libqb objects that builds wrote;
  `DIVERGENCES-QB64PE.md` D-058).
- **Forms QB64pe accepts, now accepted too:** `_BIT` and `_BIT * n` parameters of a SUB or FUNCTION (QB64pe 4.7.0
  fails its own C++ build for them; D-057), and a bare `RETURN` before `ELSE` in a one-line `IF`
  (`IF a = 0 THEN RETURN ELSE CALL s`).
- **Errors QB64pe gives, now given too:** a name of more than 40 characters, and `ON LOCAL ERROR GOTO` (BASIC PDS
  7.1). The second error says to use `ON ERROR GOTO` with the handler in the main module.
- **Fixes of QB64pe's behaviours, behind a switch.** A `qb64rust.toml` beside a program (or in a folder above it)
  turns named fixes on: `[fixes]` with `all = true`, and `<name> = false` to leave one off. Eight fixes so far:
  `RESUME NEXT` after an error in a block's condition goes on after the block, a `DIM` with no element is error 5,
  `STATIC` beside a shared dynamic array is the SUB's own, and four that make QB64pe's odd forms compile errors (a
  whole array `a()` as a value, `RESUME` or `RUN` in a SUB or FUNCTION) or service an error under `$CHECKING:OFF`
  in time, and one that makes a bit number outside 0 to 63 in `_SETBIT` and its kin error 5.
  `qb64rust --list-fixes` lists them; `--fixes on|off` and `--fix <name>=on|off` set them for one build.
  A program with no `qb64rust.toml` builds as before. The language server reads the same file and checks the open
  programs again when it changes.
- **QB64: New Project** writes `main.bas` and a `qb64rust.toml` with every fix on into a folder you choose, and
  opens `main.bas`. It writes nothing into a folder that already holds either file.
- **Crashes and memory errors QB64pe has, fixed for every program**: a `DIM` with fewer than no elements, `STATIC`
  beside a shared array, a whole array used after `ERASE`, a `_MEM` block of an erased array, a `STRING * n`
  member passed to a C library, `RESUME` and `RUN` inside a SUB, and `_CAST` of a constant out of range
  (`DIVERGENCES-QB64PE.md`, D-040 to D-047).
- **Hangs and crashes in QB64pe's runtime, fixed for every program**: console `INPUT`, `LINE INPUT` and `INPUT$`
  at the end of a redirected input raise error 62 instead of waiting for ever, and `END` no longer waits for a key
  that cannot come; `BLOAD` and `BSAVE` past the block of conventional memory raise error 5; freeing a `_MEMNEW(0)`
  block no longer frees memory twice; `_STATUSCODE` of a handle never opened is error 52; a division by zero is
  trappable with `ON ERROR`, as in QuickBASIC; bit numbers of 64 or more give the same value as a constant and as a
  variable (`DIVERGENCES-QB64PE.md`, D-048 to D-053).
- **QB64pe is no longer needed to build or debug.** The first build or debug session without a C++ toolchain asks
  to download one: llvm-mingw 23.1.2 from github.com/mstorsjo/llvm-mingw (190 MB, about 460 MB on disk, checked
  against its SHA-256), the toolchain QB64pe ships byte for byte. Nothing is downloaded unless you choose
  **Download**. The command **QB64: Install the C++ Toolchain** does the same on demand; the setting
  `qb64rust.toolchainPath` names a toolchain folder of your own. With QB64pe found, its toolchain is used as
  before. The language status shows the toolchain, or an install link when there is none. **Build with QB64pe** is
  offered only when QB64pe is found.
- **Debugging.** F5 on a `.bas` file, or **QB64: Debug**, builds the program with `qb64rust --debug` and debugs it
  by BASIC line: breakpoints (also in `$INCLUDE` files), stepping, pause, the call stack and variables by BASIC
  name, watch and hover, set value, data breakpoints, set next statement, and a stop at a runtime error. A debugger
  of type `qb64rust` for `launch.json` (`program`, `args`, `cwd`, `stopOnEntry`, `console`, `noPrompt`). Needs a
  build by `qb64rust` and the C++ toolchain, which carries the debugger (`lldb-dap`).
- **Formatting by the new compiler.** Format Document goes through the language server while it runs (unsaved
  included files too, no temporary file), else through `qb64rust -y`; `qb64pe -y` only when `qb64rust.buildWith`
  is `qb64pe` or there is no `qb64rust` binary. The layout is the same as QB64pe's. New: **Format Selection**, and
  the settings `qb64rust.format.autoIndent`, `indentSize`, `indentSubs`, `autoLayout` and `keywordCase`, which
  replace QB64pe's `config.ini` (no longer read when formatting).
- **Hover, Find All References, Rename Symbol and Completion** from the language server, answered from the new
  compiler's whole front end; Go to Definition now covers variables, constants, types and members too. A rename
  keeps each use's type suffix and is checked against the renamed program before it is made. Code in a `$IF`
  branch that is not compiled is not reached.
- **The compiler as a download of its own.** The release page also has `qb64rust-win-x64-<version>.zip`: the
  same `qb64rust.exe` and copy of libqb as in the extension, for a command line, a build script or another
  editor. Unpack it into a folder you can write to, run `qb64rust toolchain install`, and read its `MANUAL.md`. The
  compiler finds the `libqb` folder beside it. `qb64rust --version` prints its version, which is the extension's,
  and `qb64rust --help` prints its options.

## 0.2.0

The first release with the new compiler, `qb64rust`, inside the extension (Windows x64).

- **The compiler comes with the extension.** Live syntax errors, the outline, folding, go to definition and the
  check on save come from the bundled `qb64rust` without any setting. `qb64rust.path` still chooses another
  binary.
- **Build, Build and Run and the build task use `qb64rust`.** The new setting `qb64rust.buildWith` (`auto`,
  `qb64rust`, `qb64pe`) chooses the compiler; `auto`, the default, uses `qb64rust` when it is found. A build that
  fails only on forms marked "not supported yet" offers to build that program once with QB64pe.
- **QB64pe is still needed**: its C++ toolchain builds the program (tested with QB64pe 4.7.0). Formatting still
  uses QB64pe.
- **The first build after installing takes longer** (about 40 seconds for a console program): it builds the
  QB64pe runtime library once, in the extension's storage.
- **Changed:** with `qb64rust.includeRoot` empty, included files not found next to the including file are looked
  up in the QB64pe folder, as a build does, no longer in the folder of the `qb64rust` binary. Set
  `qb64rust.includeRoot` to keep the old folder.

## 0.1.0

Highlighting, check on save, formatting, build and run with QB64pe; the optional language server.

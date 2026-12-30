# Changelog: the VS Code extension

What changed in the VS Code extension. Each release includes the compiler `qb64rust` of the same version, and
what changed in the compiler is in [its own changelog](https://github.com/davidshq/QB64Rust/blob/main/CHANGELOG.md).

## Unreleased

- **The editor knows the `FINALLY` part of a `TRY` block** (see the compiler's changelog): colors, hover, completion, folding
  and the formatter's layout.
- **Pause shows the line and the variables while the program waits** in `_LIMIT`, `_DELAY`, `SLEEP` or `INPUT`, on Windows.
  It stopped the program and showed nothing. A step from there goes on to the next line when the wait ends.
- **On Linux, a condition on a watched value works.** It was ignored with `lldb` 20, which Ubuntu has, so the program stopped
  at every change. That `lldb` does not say which value changed, so with several watched values the program may still
  stop where only another one's condition holds.
- **On Linux, a pause stops the program also at a breakpoint whose condition does not hold.** At times the editor showed the
  program as paused while it ran on.
- **On macOS, a pause shows the line also just after a breakpoint whose condition does not hold.** At times it showed no
  line, and the editor was told of a second stop.
- **"Stop on entry" works in programs with many variables.** It gave up with "the step was cut short after 200 steps" and
  stopped inside the program's setup, where there is no line to show.
- **The debugger shows the main module's variables faster**: 337 of them in about 0.1 s, where it took 0.8 s or more at
  each stop.
- **Folding is right straight after an edit.** The ranges could be those of the text before it, a line too high or low.
- **Renaming or moving a file in the Explorer changes the `$INCLUDE` lines that name it**, also in programs that are not
  open. VS Code leaves the changed files open and unsaved. The lines of a renamed module's `IMPORT` are not changed; a
  message says so.

## 0.11.0

- **The editor knows `TRY` blocks** (behind the new extension `TRYCATCH`; see the compiler's changelog): colors, hover,
  completion, folding, the formatter's layout, and the closing lines `CATCH` and `END TRY` after Enter.
- **Enter after a block's first line adds its closing line** (`NEXT`, `END SUB` and so on) when it is missing. VS Code
  asks for it only with its setting `editor.formatOnType` on, which is off by default.
- **The debugger shows `_BIT` variables and arrays**, and can change them. It said "not shown yet".
- **Conditions of line breakpoints work with BASIC variables**: `i = 500`, `s$ = "done"`. The debugger read them as C++, so
  the program stopped at the first pass with an error. A log message shows variables too: `total is {total}`. A
  condition that cannot be read is refused, with the reason.
- **"Break on Value Change" takes a condition**, such as `> 100`, and then stops only at such a value.
- **Your own SUBs, FUNCTIONs and `TYPE`s have a color**, in a theme that uses semantic colors: the language server now
  says what each word is.
- **"Expand Selection" (Shift+Alt+Right) goes by the program**: the word, the expression, the statement, the lines of
  the block, the whole block.
- **Hover and completion say where a word comes from**: QuickBASIC 4.5, QB64pe or QB64Rust.
- **A hint at `$DEBUG`** says that debugging needs no such line: F5 debugs any program. It was a warning that the
  line works only in QB64pe's IDE.

## 0.10.0

- **"Open the Reference Page of the Word at the Cursor"** names the word under the cursor right after an edit.
  It could give the page of the word that stood there before the edit.
- **The editor finds a project's dependencies** (`[dependencies]` in `qb64rust.toml`; see the compiler's changelog),
  and checks the open programs again when `qb64rust fetch` has run.

## 0.9.0

- **The editor knows shared records** (`REF TYPE`, `NEW` and `NOTHING`, behind the new extension `REFTYPES`;
  see the compiler's changelog). The formatter, hover, completion, rename and the debugger handle them.
- **Renaming a `TYPE`** also works when the type is used in a list or a map, as `LIST OF City`. It was
  refused.

## 0.8.0

- **The editor knows the five new extensions of the edition `next`** (`DIMINIT`, `OPASSIGN`, `INTERPOLATION`,
  `RETURNVALUE` and `PARAMS`; see the compiler's changelog). Interpolated strings `$"…{n}…"` are colored as
  strings with the code in braces colored as code, and go to definition and rename reach a name in the braces.
  A counter declared in `FOR i AS INTEGER = 1 TO 3` is a symbol of its own loop. Hover shows a FUNCTION's
  `RETURNS`, and hover, signature help and completion show `BYREF` on a parameter. `LIST OF` and `MAP OF`
  after `RETURNS` are colored as after `AS`.

## 0.7.0

- **Unicode strings and the standard module `Text`.** A program whose strings are UTF-8 (`$STRINGS:UTF8`, or
  `strings = "utf-8"` in `qb64rust.toml`) is checked as it is built, so `PRINT "日"` is no error there. After
  `Text.`, completion offers the module's functions, and hover and signature help show them. Signature help now
  works for a call of any module's procedure, as `Words.Tidy$(`. Go to definition into `Text` opens nothing,
  since the module ships inside the compiler, and its names cannot be renamed.

## 0.6.0

- **Modules.** In a file that turns the extension on with `$EXTENSIONS:MODULES`, `MODULE`, `EXPORT` and `IMPORT`
  lines get colors. Hover, go to definition, find references and rename work across a program and its modules.
  After a module's name and a dot, completion offers what the module exports; after `IMPORT` it offers the
  modules beside the file. A module file opened alone is checked on its own.
- **Lists and maps.** In a file with `$EXTENSIONS:COLLECTIONS`, `LIST OF` and `MAP OF` after `AS` get colors.
  After a list or a map and a dot, completion offers its operations, each with its form; hover on an operation
  shows its form with the item's type. Renaming a list renames each `names.Add` and `names[0]`; an operation
  cannot be renamed. Format Document writes the operations as the reference spells them (`names.Add`).

## 0.5.0

- **"QB64: New Project" writes `edition = "next"`**, the modern language: every fix, the language extensions,
  UTF-8 source files, and declared variables. In such a project the editor underlines a variable used without a
  `DIM`, as a build reports it. A project without `edition` behaves as before.
- **A package for macOS on Apple silicon**, `qb64rust-darwin-arm64-<version>.vsix`. Builds use Apple's `clang++`
  and the debugger its `lldb-dap`, both from the Xcode Command Line Tools. When they are missing, the extension
  says so and offers a button that copies `xcode-select --install`.
- **Enums, the first language extension.** In a file that turns the extension on with `$EXTENSIONS:ENUM` (or a
  project with `[extensions]` in `qb64rust.toml`), `ENUM` blocks get colors, the outline, folding, hover,
  rename and completion of their members after the enum's name and a dot. A new project has the extensions on.
- **Help from the project's website.** Shift+F1 or the right-click menu in a QB64 editor opens the reference page
  of the word at the cursor in the browser, and the hover of a built-in or keyword links to the same page.
- **Go to Symbol in Workspace** (Ctrl+T) finds the SUBs, FUNCTIONs, `TYPE`s and enums of the open programs.
- **A procedure's comments in its hover**: the comment lines just above a `SUB` or `FUNCTION` line show under its
  header.
- **Signature help after `THEN` and `ELSE`** of a single-line `IF`: `IF a THEN CLS 1,` now shows the form of `CLS`.
- **`qb64rust.checkWhileTyping`**: turned off, errors come only from a check, on save or by command, as in QB64pe's
  IDE with checking off.
- **A quick fix that adds the `$EXTENSIONS` line** for the error of an extension the file does not turn on.

## 0.4.0

From the compiler's changelog, the editor shows these too: the wasm target, UTF-8 source files, the call stack of
a runtime error, three new lint warnings, and `exclude`, `[format]` and `[lints]` in `qb64rust.toml`.

- **Run in Browser (experimental).** "QB64: Run in Browser" builds a window program for a web page and serves it on
  this machine. It needs the Emscripten SDK, 815 MB, which the first run asks to download (README, "Features").
- **Two rewrites in the formatter**, both off by default. `qb64rust.format.oneStatementPerLine` puts each
  statement of a line packed with colons on a line of its own, and `qb64rust.format.blockIf` writes a single-line
  `IF` as a block. Each is also a code action on a line.
- **Set Up Project.** The new command "QB64: Set Up Project" asks where the program goes and which data files it
  reads, and has `qb64rust init` write the folder's `qb64rust.toml`. The file lists every other setting as a
  commented line (README, "Features").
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
- **Formatting a program with an error.** Only a syntax error stops Format Document; a SUB that is not defined or
  a type error no longer does.

## 0.3.0

From the compiler's changelog, the editor shows these too: the fixes of QB64pe's behaviors that `qb64rust.toml`
turns on, the same results on Linux as on Windows, and the crashes and hangs of QB64pe's that are fixed.

- **Linux x64.** The extension and the debugger run on Linux (glibc): a `.vsix` for `linux-x64`. When the packages
  a build needs are missing, the first build says which and offers to copy the install command for your
  distribution. The debugger needs `lldb-dap` 20 or later (on Ubuntu, `sudo apt-get install lldb-20`).
- **Lint warnings.** In the editor: a name used only once, a SUB, FUNCTION or label never used, a local variable
  that hides a `SHARED` one, and code that cannot be reached.
- **Unit tests of BASIC code in the Test Explorer.** The `SUB Test…` of each `*_test.bas` file are listed, run one,
  a file or all at a time, and their results shown at the SUB (a failed `_ASSERT` at its line) (README, "Tests").
- **QB64: New Project** writes `main.bas` and a `qb64rust.toml` with every fix on into a folder you choose, and
  opens `main.bas`. It writes nothing into a folder that already holds either file.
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

# qb64rust: the compiler on its own

This download is the QB64Rust compiler without the VS Code extension. It compiles programs written for
QB64 Phoenix Edition 4.7.0 into executables from a command prompt, a build script or another editor:
`qb64rust-win-x64-<version>.zip` for Windows, `qb64rust-linux-x64-<version>.tar.gz` for Linux (see "On Linux"
below), `qb64rust-macos-arm64-<version>.tar.gz` for a Mac with Apple silicon (see "On macOS"). QB64pe does not need
to be installed. If you use VS Code, the extension (`qb64rust-win32-x64-<version>.vsix`,
`qb64rust-linux-x64-<version>.vsix` or `qb64rust-darwin-arm64-<version>.vsix` on the same release page) has this
compiler inside it, so you don't need this download as well.

What each statement, function and metacommand does is in the
[language reference](https://github.com/davidshq/QB64Rust/blob/main/docs/reference/README.md): a page per word,
a chapter per area of the language, and tables of the run-time errors and the reserved words.

## What you need

- Windows 10 version 1803 or later, 64-bit (x64); or Linux x64 with glibc (see "On Linux"); or macOS on Apple
  silicon (see "On macOS"). An Intel Mac is not supported.
- About 500 MB of disk space: 460 MB for the C++ toolchain, the rest for the compiler, its copy of libqb and the
  objects it builds there. On Linux and macOS the toolchain is the system's, and
  only the rest is needed.
- On Windows, a network connection once, to fetch the toolchain. Linux and macOS download nothing.

## Setting it up

1. Unpack the zip into a folder **you can write to**, such as a folder in your Documents or `C:\qb64rust`. The
   compiler builds libqb's objects inside its own `libqb\build` folder the first time you compile, so a folder under
   `Program Files` does not work. In such a folder the first build stops with a message that says so.
2. Open a command prompt in the unpacked folder and run:

   ```
   qb64rust toolchain install
   ```

   This downloads the C++ toolchain the compiler uses (llvm-mingw, a 190 MB download from
   `github.com/mstorsjo/llvm-mingw`, checked against a fixed checksum) and unpacks it into
   `%LOCALAPPDATA%\qb64rust\toolchain`. It is the only thing the compiler downloads, and it downloads it only when
   you run this command. Run it again at any time: when the toolchain is already there, it does nothing.
   `qb64rust toolchain path` shows the toolchain a build would use.

   If the download fails on this machine, download the same zip on another one and copy it over. Then run
   `qb64rust toolchain install --from-zip <zip>`, which checks it against the same checksum and unpacks it in the
   same way. The error message of a failed download names the zip's address.

If you already have a toolchain folder you want to use instead, give it to each build with
`--toolchain-root <dir>`, or set the environment variable `QB64RUST_TOOLCHAIN_ROOT`.

## Compiling and running a program

```
qb64rust -x hello.bas -o hello.exe
hello.exe
```

Without `-o`, the executable is named after the program and put beside it, as QB64pe does: `qb64rust -x hello.bas`
writes `hello.exe`. The settings file can name an output folder instead ([The settings file](#the-settings-file),
`[build]`). The first build takes longer, up to a minute, while libqb's objects are built. Later builds reuse them.

Errors and warnings are printed as `file:line:column: error: message`. The exit status is:

| Status | Meaning |
|---|---|
| 0 | The program compiled (and the executable was built) |
| 1 | The program has errors, or something the build needs is missing; no executable is left behind |
| 3 | An internal error of the compiler; please report it (see the end of this page) |

## On Linux

The Linux download works the same way, with three differences. The C++ toolchain is your system's: `g++`, `make`
and `objcopy` on `PATH`, and the development packages libqb is built with (OpenGL, GLU, X11, ALSA). Nothing is
downloaded: `qb64rust toolchain install` checks that they are there and, when they are not, prints the command that
installs them for your distribution. An executable has no extension, as with QB64pe on Linux. And the debugger needs
`lldb-dap` 20 or later, from the package `lldb` (on Debian and Ubuntu a versioned one, `sudo apt-get install
lldb-20`: Ubuntu 24.04's plain `lldb` is 18, which has no data breakpoints, and 19's `lldb-dap` cannot show
values).

Install the packages with the line for your distribution (Ubuntu is the one tested):

```
sudo apt-get install build-essential libglu1-mesa-dev libasound2-dev libpng-dev libcurl4-openssl-dev libx11-dev libxcursor-dev libxrandr-dev libxinerama-dev libxi-dev
sudo dnf install gcc-c++ make mesa-libGLU-devel alsa-lib-devel libpng-devel libcurl-devel libX11-devel libXcursor-devel libXrandr-devel libXinerama-devel libXi-devel
sudo pacman -S gcc make zlib curl glu alsa-lib libx11 libxcursor libxrandr libxinerama libxi
```

The first is for Debian and Ubuntu (and Linux Mint), the second for Fedora, the third for Arch. Then unpack the
download into your home folder and compile:

```
tar -xzf qb64rust-linux-x64-<version>.tar.gz
cd qb64rust-<version>
./qb64rust -x hello.bas
./hello
```

`./qb64rust toolchain path` shows the folder of the `g++` a build would use and `system`. A toolchain folder of your
own (one with `bin/g++` and `bin/make`) can be given with `--toolchain-root <dir>` or `QB64RUST_TOOLCHAIN_ROOT`, as
on Windows. A program behaves as QB64pe's Linux build of it does: the console prints a comma's spacing as Linux's
QB64pe does, for instance, and `_OS$` is `[LINUX][64BIT]`.

## On macOS

The macOS download is for a Mac with Apple silicon (M1 or later). It works as the Linux one does, with these
differences. The C++ toolchain is Apple's: `clang++`, `make` and `nm` from the Xcode Command Line Tools, or from
Xcode. Nothing is downloaded. Install the tools once with:

```
xcode-select --install
```

`qb64rust toolchain install` checks that they are there, and prints this command when they are not. It never opens
Apple's install dialog by itself. The debugger uses the `lldb-dap` of Xcode 16 or later, or of its Command Line
Tools, which need macOS 14.5 or later. So macOS 14.5 is the oldest supported, and macOS 15 is the version that is
tested.

The compiler is not signed with an Apple Developer ID. macOS marks a file downloaded with a web browser as
"quarantined", and then refuses to run a program from it that Apple has not checked. So after unpacking, lift the
mark from the folder with `xattr`:

```
tar -xzf qb64rust-macos-arm64-<version>.tar.gz
xattr -dr com.apple.quarantine qb64rust-<version>
cd qb64rust-<version>
./qb64rust -x hello.bas
./hello
```

A file fetched with `curl` is not marked, and the `xattr` line then does nothing. The programs you build are
linked on your Mac and run there without this step. A program you send to another Mac is marked there in the same
way, and needs the same command.

A program behaves as QB64pe's build of it on an Apple silicon Mac does. QB64pe treats macOS as a kind of Linux, so
`$IF LINUX` and `$IF MAC` are both true, and `_OS$` is `[MACOSX][LINUX][64BIT][ARM]`. A `_FLOAT` holds what a
`DOUBLE` holds, as in QB64pe's build there. `DECLARE LIBRARY` looks for `lib<name>.dylib` before
`lib<name>.so`.

## Options

`qb64rust --help` prints them all. The ones you are most likely to need:

| Option | What it does |
|---|---|
| `-o <file>` | The executable to write, instead of `<name>.exe` beside the source or in the output folder; nothing of `[build]` `copy` is copied |
| `--print-paths <file.bas>` | Print, as one line of JSON, the executable a build would write (`exe`) and the folder the program runs in (`run_in`); builds nothing. The editor uses it |
| `-x` | Accepted for QB64pe's command line; a build is always to an executable. `-c` is the same |
| `-e` | Build as if the program began with `OPTION _EXPLICIT`, its `$INCLUDE` files too |
| `-p` | Remove libqb's built objects first, so that the next build makes them again; alone, it does only that |
| `-w` | Print warnings too, the warnings about likely mistakes among them; see [Warnings about likely mistakes](#warnings-about-likely-mistakes) |
| `-q` | Print less while building |
| `--check` | Check the program and print its errors, with `-w` its warnings too; writes no file |
| `-z` | Check the program and write its C++ without building an executable |
| `-y` | Lay the file out as QB64pe's IDE does; give the result with `-o <out.bas>`. Only a syntax error stops it: a program with another error, such as a SUB that is not defined, is still laid out and the errors are printed. An include file can be laid out alone (`qb64rust -y lib.bm -o out.bm`); a variable it does not declare keeps the letter case it has |
| `--program <main.bas>` | With `-y` only: lay the input file out as a file of this program, as the editor does (`qb64rust -y lib/turn.bm --program game.bas -o out.bm`). Its names take the program's spelling, the settings file is the one found from the program, and the rewrites apply when the program has no error. Only the input file is laid out. It is an error when the program does not include the file |
| `-f:<setting>=<value>` | A QB64pe compiler setting, such as `-f:OptimizeCppProgram=true`, `-f:StripDebugSymbols=false`, `-f:ExtraLinkerFlags=<flags>` or `-f:GenerateLicenseFile=true`; with `-y`, a layout setting such as `-f:AutoIndentSize=2`, which wins over the settings file |
| `--format-default <setting>=<value>` | With `-y` only: a layout setting that the settings file's `[format]` table wins over, such as `--format-default KeywordCapitals=true` |
| `--edition next\|qb64pe` | The edition, in place of the settings file's `edition`; the file's other settings still go over it. `qb64rust --list-editions` lists the editions. See [The settings file](#the-settings-file) |
| `--fixes on\|off`, `--fix <name>=on\|off` | Every fix, or one fix, over the settings file's `[fixes]` |
| `--lints on\|off`, `--lint <code>=on\|off` | Every warning about a likely mistake, or one of them, over the settings file's `[lints]` |
| `--no-settings` | Read no `qb64rust.toml`; take every setting from the command line and the defaults |
| `--debug` | A build for a debugger: with debug information, never optimised, and with the call stack of `--call-trace` |
| `--call-trace`, `--no-call-trace` | A runtime error's message also lists the procedures that were running, with the line of each call; see [The call stack of a runtime error](#the-call-stack-of-a-runtime-error) |
| `--coverage` | A build that counts how often each statement runs; see [Measuring which lines run](#measuring-which-lines-run) |
| `--trace-values` | A build that records the values each variable takes; see [Recording the values of variables](#recording-the-values-of-variables) |
| `--sanitize address` | A build whose own C++ runs under AddressSanitizer, which stops the program at a use of freed memory or a write past a block, in the compiler's generated code or in a `DECLARE LIBRARY` header. libqb itself is not instrumented. On Windows the toolchain's `bin` folder must be on `PATH` when the program runs. Tested on Windows only. Not with `--target wasm` |
| `--include-root <dir>` | Where `$INCLUDE` files and `DECLARE LIBRARY` headers are looked for after the program's own folder (by default the folder of `qb64rust.exe`, as QB64pe looks in its own folder) |
| `--toolchain-root <dir>` | The C++ toolchain to use instead of the installed one |
| `--libqb-root <dir>` | Another copy of libqb, for example one in a folder you can write to |
| `--version` | Print the compiler's version |
| `convert --to utf8\|cp437 <file>...` | Rewrite source files from code page 437 to UTF-8, or back; builds nothing. See [UTF-8 source files](#utf-8-source-files) |
| `fetch [<folder>] [--update [<name>...]]` | Fetch the git dependencies of the project's `qb64rust.toml` and write `qb64rust.lock`; builds nothing. See [Dependencies](#dependencies) |

A program that uses `$INCLUDE` libraries meant to sit beside `qb64pe.exe` finds them beside `qb64rust.exe`.

## Setting up a project

A program needs no settings file: without one it builds beside its source and runs there. `qb64rust init` writes
a `qb64rust.toml` for a folder when you want more, so that you do not have to remember the settings' names. It
asks up to four questions, each with a default that Enter takes:

- which file is the program, when the folder has more than one `.bas` file;
- where the program goes: beside the source, or into a folder `build`;
- with `build`, which files the program reads. They are copied into `build` before each build. All of them is the
  default;
- in a new project, whether you will edit it in VS Code. Yes is the default.

```
cd game
qb64rust init
```

The file holds what you chose, and every other setting as a line that starts with `# `, with its default and a
few words on what it does. Remove the `# ` to set one. `init` never changes a `qb64rust.toml` that is there.

`--yes` asks nothing and takes every default, and so does a run whose input or output is not a terminal. An option
gives an answer without its question: `--main <file.bas>`, `--output <folder>` (`.` for beside the source),
`--copy <file or folder>` once for each, `--no-copy`, `--keyword-case camel|upper|lower`,
`--edition next|qb64pe`, `--fixes on|off`, `--extensions on|off` and `--vscode on|off`.
`qb64rust init game --yes --output build --copy GAME.CFG` sets up the folder `game` with no questions.

In a folder with no `.bas` file, `init` starts a new project, as the editor's "QB64: New Project" does: it writes
`main.bas`, `.vscode/settings.json` and a settings file that holds `edition = "next"`: every fix, QB64Rust's
language extensions, UTF-8 source and declared variables (see [The settings file](#the-settings-file)). In a folder
with a program, the edition stays `qb64pe`, so the program builds as before; `--edition next` changes that.
`--fixes off` or `--extensions off` in a new project writes `all = false` or `qb64rust = false` beside the edition.
A project set up before the edition existed has `[fixes]`, `[extensions]` and `encoding` set one by one; replace
them with `edition = "next"` to get the declared variables and what later releases add.
`.vscode/settings.json` makes VS Code save the files as UTF-8. If you answer no, or give `--vscode off`, it is not
written. If you open the project in VS Code later, it reads and saves the files as code page 437: a character
outside ASCII shows garbled, and one you type is saved as a code page 437 byte in a file declared UTF-8.

In a git repository, `init` prints the line to add to `.gitignore`, such as `/build/`, so that what a build writes
stays out of the repository. It does not change `.gitignore` itself.

## The settings file

A file named `qb64rust.toml` in the program's folder, or in a folder above it, holds settings for the program.
Only the nearest one is read.

`edition` in `[project]` names the language the program is written in, and sets the defaults of the tables below.
`"qb64pe"`, the default, is QB64pe 4.7.0's language: no fix, no extension, code page 437. `"next"` is the modern
language: every fix, the extensions of `QB64RUST`, UTF-8 source files, and declared variables, as if the program
began with `OPTION _EXPLICIT`. A label that nothing uses is an error there. What `next` turns on may grow with each release; the changelog says when. A table
or key of the file goes over the edition for what it names, and `explicit = true` or `false` turns declared
variables on or off by itself. A project made by an earlier `qb64rust init` or "QB64: New Project" has `[fixes]`,
`[extensions]` and `encoding` set one by one; `edition = "next"` may replace them. The language reference's chapter
"Editions" says more.

```toml
[project]
edition = "next"
explicit = false   # every variable need not be declared
```

Seven tables are read; any other is ignored. `[dependencies]` has a section of its own below,
[Dependencies](#dependencies).

- `[extensions]` turns on language extensions that QB64pe does not have, such as `ENUM` and `MODULES`, for every source file
  in the settings file's folder and below it. A file's own `$EXTENSIONS` line goes over the table for each
  extension it names. `qb64rust --list-extensions` lists them, and the language reference's chapter
  "Language extensions" says how they work:

```toml
[extensions]
qb64rust = true   # every extension of QB64Rust's own
enum = false      # but not ENUM; "underscore" turns it on with the words _ENUM, _ENUMNAME$ and _ENUMVALID
```

- `[fixes]` turns on fixes of behaviors kept from QB64pe. `qb64rust --list-fixes` lists them.
- `[format]` sets the layout of `-y` and of Format Document in VS Code:

```toml
[format]
keyword-case = "upper"   # "camel" (Print, the default), "upper" (PRINT) or "lower" (print)
indent-size = 2          # spaces a level, 1 to 64; the default is 4
auto-indent = true       # indent each block
indent-subs = true       # indent the body of a SUB or FUNCTION
auto-layout = true       # space each statement and spell its keywords; false changes only the indent
one-statement-per-line = false   # true: x = 0: y = 0 becomes two lines
block-if = false                 # true: IF a THEN x = 1 becomes a block IF with END IF
call-parens = false              # true: Show 3, 4 becomes Show(3, 4)
call-keyword = false             # true, with call-parens: Show 3, 4 becomes CALL Show(3, 4)
```

  The last four are not QB64pe's, and all are off by default. With `one-statement-per-line`, each statement of a
  line packed with colons goes on a line of its own. A statement after `CASE 1:`, after a block's `ELSE` or after
  `ELSEIF … THEN` moves to its own line too. A single-line `IF` stays whole. With `block-if`, a single-line `IF`
  becomes a block: `IF a THEN`, its statements one level in, `ELSE` if it has one, and `END IF`. `IF a THEN 100`
  and `IF a GOTO 100` get `GOTO 100` inside the block. A label or line number at the start of a line stays with
  the first statement, and a comment at the end of a rewritten line goes on a line of its own above it. Lines
  are left as they are when they are joined with `_`, lie between `'$FORMAT:OFF` and `'$FORMAT:ON`, hold a
  metacommand, or belong to a `$IF` branch that is not taken. Nothing is rewritten while `auto-indent` or
  `auto-layout` is off, or while the program has an error. An include file laid out alone counts as a program
  with an error; give its program with `--program` to rewrite it. A rewrite moves statements to new line numbers, so
  `_ERRORLINE` and an error message that names a line give the new number. `ERL` and line-number labels do not
  change.

  With `call-parens` (`-f:CallParens=true`), each call of a SUB, and each operation of a list or a map written as
  a statement, is written with its arguments in parentheses and no `CALL`: `Show 3, 4` and `CALL Show(3, 4)`
  become `Show(3, 4)`, and `Bump n` becomes `Bump(n)`. A call with no arguments gets empty parentheses, `Refresh()`,
  so that it reads as a call. This is the form the language extension `CALLPARENS` asks for, and the program does the
  same once it is on. `Bump (n)` passes a copy of `n`, so it becomes `Bump((n))`, and `-y` writes a note that names
  each such line. Built-in statements stay as they are, and so does a call on lines joined with `_`. The rewrite does
  not turn the extension on, and without it `Show(3, 4)` and `Refresh()` do not compile: add
  `$EXTENSIONS:CALLPARENS`, `callparens = true` under `[extensions]`, or the edition `next`. A project already in
  `next` turns the extension off with `callparens = false` under `[extensions]` while it runs the rewrite, since its
  old calls do not compile.

  With `call-keyword` as well (`-f:CallKeyword=true`), the calls are written with `CALL`: `CALL Show(3, 4)` and
  `CALL Refresh()`. They mean the same with and without `CALLPARENS`. An operation of a list or a map takes no
  `CALL`, so it stays `names.Add("Ann")`. `call-keyword` alone does nothing, and `-y` warns of it.

  A key that is not there keeps its default, or the VS Code setting. A `-f:` layout setting on the command line wins
  over the file, and the file wins over `--format-default` and over the VS Code settings. So
  `qb64rust -y -f:AutoIndentSize=8 p.bas -o out.bas` indents eight spaces a level whatever the file says.
- `[lints]` turns warnings about likely mistakes off, by the names of
  [Warnings about likely mistakes](#warnings-about-likely-mistakes). `all = false` turns them all off, and a name
  set to `true` after it turns that one back on:

```toml
[lints]
unused-label = false
```

  `--lints` and `--lint` on the command line win over the table, as `--fixes` and `--fix` win over `[fixes]`.
- `[project]` holds `edition` and `explicit` (above), and names the program's main file, for the editor:

```toml
[project]
main = "game.bas"
```

The path is relative to the folder of `qb64rust.toml`. When you open an include file such as `turn.bm` in VS Code,
the editor checks and formats it as a part of the program `main` names, if that program includes it. Without
`main`, it looks for an open `.bas` file that includes it, then for one on disk in the file's folder and the
folders above it. Set `main` when two programs include the same files, such as a game and its tests. The
compiler does not read `main`: name the file to build on the command line.

`exclude` in `[project]` tells the editor to leave some files alone: no errors, no warnings, no formatting, no code
actions, and no rename that would change them. Hover and go to definition still work. Use it for files in another
dialect, such as QBJS:

```toml
[project]
exclude = ["web", "tools/qb2js.bas", "**/*_qbjs.bas"]
```

Each pattern starts at the folder of `qb64rust.toml` and uses `/` between folders, on Windows too. A pattern that
names a folder covers everything in it. `*` matches any characters within one name, `?` one character, and `**`
any number of folders. `exclude = ["**"]` covers the whole folder. On Windows letter case does not matter. The
editor reads only the nearest `qb64rust.toml`, so a folder below with a file of its own is checked again unless
that file has its own `exclude`. The compiler does not use `exclude`, but a mistake in it stops a build, as a
mistake in any other table does.

`encoding` in `[project]` says how the source files in the folder of `qb64rust.toml`, and in the folders below
it, are saved: `"utf-8"` or `"cp437"`. See [UTF-8 source files](#utf-8-source-files).

```toml
[project]
encoding = "utf-8"
```

- `[build]` says where a build without `-o` puts the program, and which data files it copies there:

```toml
[build]
output = "build"                          # the default with a copy list; "." builds next to qb64rust.toml
copy = ["GAME.CFG", "HISCORE.CWS", "graphics"]
```

Without `output` and without `copy`, the program goes beside its source. With a `copy` list and no `output`, it goes
into `build`. `output` is relative to the folder of `qb64rust.toml`, and uses `/` between folders. With `output =
"."` the program goes next to the settings file.

**Where the program runs.** A program always runs in its own folder, however it is started: from the editor, from
a shell, or by a double click. As under QB64pe, it moves there when it starts. So a program beside its source finds
the data files beside it, and what it writes goes there too. A program in an output folder finds only the data
files that `copy` put there, and what it writes stays in that folder, out of the source folder and out of version
control. Use `copy` for a game that rewrites its settings or high scores beside itself. A program built beside its
source in a git repository needs a line in `.gitignore`: `*.exe` on Windows, or the program's name on Linux.

**In a browser.** A window program built with `--target wasm` packs the files of `copy` into `<name>.data` beside
its page, since a page cannot read the files beside it. The page keeps what the program writes there in the
browser's storage ([the wasm target](reference/chapters/wasm-target.md); "A game in a browser" below).

**What is copied.** Each entry of `copy` is a file or a folder, relative to the folder of `qb64rust.toml`. Before
each build, a file is copied into the output folder when the copy is missing there, or when the source's file is
newer than the copy. A folder is copied file by file by the same rule. So a data file you edit in the source folder
reaches the next build, and a file the program rewrote in `build` is kept. Nothing in `build` is ever deleted: a
file you delete from the source folder stays in `build` until you delete it there. Delete `build` for a clean
start. On a disk that keeps times to 2 seconds (FAT), an edit within 2 seconds of the last copy can be missed. An
entry that does not exist stops the build with the line of the entry. An entry cannot be or hold the output
folder, and `copy` needs an output folder other than `"."`. A build with `-o` copies nothing.

**The call stack.** `call_trace = true` in `[build]` gives every build of the project, its unit tests among them,
the call stack in a runtime error's message ([The call stack of a runtime error](#the-call-stack-of-a-runtime-error)).
`call_trace = false` turns it off in a debug build too.

`[build]` is read from 0.4.0 on. An older compiler ignores the table and builds next to the
program.

A mistake in the file, such as an unknown key or a value of the wrong kind, stops a build and `-y` with a message
that names the file, the line and the keys it knows, for instance
``qb64rust.toml:2: unknown format setting `indent`; the settings are auto-indent, indent-size, indent-subs,
auto-layout, keyword-case, one-statement-per-line, block-if, call-parens``. `--no-settings` builds or lays out the program without reading the file.

### Dependencies

`[dependencies]` names the libraries a project uses, each by a name you choose. A library comes from a git
repository, pinned to a commit (`rev`), a tag or a branch, or from a folder on disk (`path`):

```toml
[dependencies]
pack = { git = "https://github.com/QB64-Phoenix-Edition/QB64-PE-LibrariesPack", tag = "v1.5.0" }
toolbox64 = { git = "https://github.com/a740g/Toolbox64", rev = "32f2b70" }
gjlib = { git = "https://github.com/grymmjack/QB64_GJ_LIB", branch = "main" }
mylib = { path = "../shared/mylib" }
```

An entry has `git` with at most one of `rev`, `tag` and `branch`, or `path` alone. With no pin, a git dependency
follows the repository's default branch. A `path` is relative to the folder of `qb64rust.toml` and uses `/`
between folders. A git URL may not name a folder on disk: use `path` for that. A name holds letters, digits, `-`
and `_`.

**Fetching.** `qb64rust fetch` reads the `qb64rust.toml` of the current folder, or of the folder it is given, or of
the nearest folder above it. It resolves each git dependency to a commit and checks that commit out into a cache
in your profile: `%LOCALAPPDATA%\qb64rust\dependencies` on Windows, `~/.cache/qb64rust/dependencies` on Linux,
`~/Library/Caches/qb64rust/dependencies` on macOS. `QB64RUST_DEPENDENCIES_HOME` names another folder. Every
project shares the cache, so a commit is fetched once. The command prints one line per git dependency, with the
first digits of its commit and `fetched`, `cached` or `updated`. It needs git 2.45.1 or newer, and runs it with
hooks, symlinks, submodules and LFS files off.

**The lock file.** `qb64rust fetch` writes `qb64rust.lock` beside `qb64rust.toml`, with the exact commit of each git
dependency. Commit it with the project, so that every checkout builds the same code. While an entry's URL and pin
stay as they are, `fetch` keeps the lock file's commit, even when the branch has moved on.
`qb64rust fetch --update` resolves every pin again, and `qb64rust fetch --update toolbox64` only the one named. A
`path` dependency has no entry. When the file is damaged, as by a merge's conflict markers, `fetch` stops: repair it,
or run `qb64rust fetch --update` to write it anew with the newest commits.

**A build never fetches.** A build, `-y` and the editor use the cache only. A git dependency that is not fetched, or
whose entry in `qb64rust.toml` changed since the last fetch, is an error only where the program uses it, and the
error says to run `qb64rust fetch`.

**Where a program finds a dependency's files:**

- `'$INCLUDE:'toolbox64/DS/HashTable.bi'` finds the file in the dependency `toolbox64`, after the folder of the
  file that holds the `$INCLUDE` and before the compiler's folder. A file beside the program with that name comes
  first. A file inside a dependency includes its neighbors as before.
- `$USELIBRARY:'a740g/Catch'` looks for the descriptor in each dependency in the table's order, then in the
  compiler's folder. A clone of the Libraries Pack has the layout it needs.
- `IMPORT Words` looks for `words.bas` beside the importing file, in the folder of `qb64rust.toml`, then at the top
  of each dependency's folder, then among the standard modules. A module in a subfolder is named with
  `IMPORT Words FROM "wordlib/src/words.bas"`. A dependency's `text.bas` takes the place of the standard module
  `Text`, with no warning.

A dependency's files get the `encoding` and `[extensions]` of a `qb64rust.toml` at the top of its own folder, or
none when it has no such file; the project's own settings do not reach them. A library's own example, a project in
a folder of the library with `path = "../.."`, keeps its own settings. A dependency's own `[dependencies]`
are not read: list every library the project needs. Messages about a dependency's files name their path in the
cache. Old checkouts stay in the cache until you delete it.

## A game in a browser

A window program can be built for a web page and played in a browser. This is experimental. What the page has
and does not have is in [the wasm target](reference/chapters/wasm-target.md).

1. Install the Emscripten SDK once. On Windows:

   ```text
   qb64rust toolchain install --target wasm
   ```

   It downloads Emscripten 7.0.0 with its Node and Python from Emscripten's own storage
   (`storage.googleapis.com/webassembly`), 815 MB, checks each archive against its SHA-256, and unpacks them
   into `%LOCALAPPDATA%\qb64rust\toolchain\emsdk-7.0.0`. On Linux, install that release with Emscripten's
   `emsdk` and name its folder with `--emsdk-root <dir>` or `QB64RUST_EMSDK_ROOT`.

2. Build the game:

   ```text
   qb64rust -x --target wasm game.bas
   ```

   This writes the web folder `build\web`: `index.html`, `game.js`, `game.wasm`, `game.data` with the files of
   `[build]` `copy`, `_headers` and `qb64rust-sw.js`. The last line it prints is the page's path.

3. Try it on your own machine:

   ```text
   qb64rust serve game.bas --open
   ```

   `serve` serves the web folder at `http://127.0.0.1:8064/` until you press Ctrl+C, and `--open` opens the
   browser there. A page cannot be opened from the disk. `serve <folder>` serves any web folder, and `serve`
   alone serves `build\web` of the current folder. It listens on `127.0.0.1` only, so no other machine reaches
   it. `--port <n>` names another port. When 8064 is taken it uses the next free port up to 8083; a browser
   keeps saved games for each address, so games saved at one port are not found at another. `--no-headers`
   serves the folder as a web host that cannot send the two headers below.

4. Put the game on the web by uploading the web folder as it is. "Putting a game on the web" in
   [the wasm target](reference/chapters/wasm-target.md) says what each kind of host needs.

A page that runs a program needs two HTTP headers from its host, `Cross-Origin-Opener-Policy: same-origin` and
`Cross-Origin-Embedder-Policy: require-corp`. `serve` sends them. On a host that does not, the page gets them
from `qb64rust-sw.js` and reloads once at a player's first visit.

## UTF-8 source files

A program's screen shows each byte of a string as one character of code page 437, the character set of DOS. So a
file that holds `─` or `é` in a string must be saved as code page 437, as QB64pe's IDE saves it. Most editors
save UTF-8 instead, where `─` is three bytes, and the program then shows three wrong characters.

A file saved as UTF-8 can say so, in either of two ways:

- a line `'$ENCODING:UTF8` anywhere in the file, alone on its line. QB64pe reads it as a comment;
- `encoding = "utf-8"` under `[project]` in `qb64rust.toml`, for every file in its folder and below it. A file's
  own line wins: `'$ENCODING:CP437` keeps one file as code page 437. A file outside that folder, such as a
  library's, is code page 437 unless it has its own line.

In such a file each character of a string or a `DATA` item becomes its code page 437 byte. The program is the one
the same text saved as code page 437 gives: `LEN("─")` is 1, and the screen shows `─`. A string may also hold the
symbols the screen shows for the bytes 1 to 31 and 127, such as `♥` for byte 3. A comment may hold any
character. The text of `$VERSIONINFO` stays UTF-8, as the program's manifest needs, and file names are read as
before. A file may start with a byte order mark.

Two mistakes stop the build:

- a character that code page 437 does not have, in a string or a `DATA` item: ``p.bas:3:8: error: `日` (U+65E5)
  has no code page 437 byte: a string of a UTF-8 file holds code page 437 characters``;
- a file declared UTF-8 that is not, such as an old file saved as code page 437 in a UTF-8 project:
  ``map.bm:12:8: error: the byte 0xC4 is not UTF-8, and the file is declared UTF-8 by `encoding = "utf-8"` in
  `qb64rust.toml` ``.

A file that declares nothing is read as QB64pe reads it, byte for byte. When such a file looks like UTF-8 and has
a string with a character above 127, `-w` prints the warning `undeclared-utf8`, and the editor always shows it.
The column of an error counts bytes, so after an accent on the line it is one higher than the character you see;
the editor shows the right place.

`qb64rust convert --to utf8 <file>...` rewrites code page 437 files as UTF-8, in place, and `--to cp437` does the
reverse. Comments are converted too. It checks every file first and changes none when one cannot be converted:
with `--to utf8`, a file that is UTF-8 already, and with `--to cp437`, a character code page 437 does not have. A
file with no byte above 127 is left as it is. A small code page 437 file can happen to be valid UTF-8, when its
only bytes above 127 are pairs such as `┌┐` or `╔╗`; `--to utf8` then refuses it as UTF-8 already. It does not add the `'$ENCODING` line; set `encoding` in
`qb64rust.toml`, or add the line yourself.

```text
qb64rust convert --to utf8 game.bas lib\menu.bm
```

"QB64: New Project" in VS Code makes a UTF-8 project: its `qb64rust.toml` sets `encoding = "utf-8"`, and its
`.vscode\settings.json` makes VS Code save its files as UTF-8. VS Code opens other QB64 files as code page 437.
When a file declared UTF-8 is open as code page 437, the editor warns on its first line; use Reopen with Encoding,
then UTF-8.

A UTF-8 project builds correctly only with QB64Rust. QB64pe builds it, but its strings hold the UTF-8 bytes, and
it rejects a file that starts with a byte order mark.

## Unicode strings

A UTF-8 source file still gives code page 437 strings, so `日` is an error in one. To hold text in any language,
make the program's strings UTF-8: a line `$STRINGS:UTF8` at the top of the main file, before its first
statement, or `strings = "utf-8"` under `[project]` in `qb64rust.toml`. Every file of the program then gives
UTF-8 strings, and a source file in the project's folder that declares no encoding is read as UTF-8.

`LEN`, `MID$`, `LEFT$`, `ASC` and every other built-in still count bytes, so `LEN("é")` is 2. A screen reads
the string as characters, one cursor position each. A text screen such as `SCREEN 0`, and a graphics screen in
a built-in font, show code page 437's characters, and `?` for any other: `PRINT "é─"` shows `é─`, and
`PRINT "日本"` shows `??`. A font loaded with `_LOADFONT` draws every character it has:

```basic
$STRINGS:UTF8
SCREEN _NEWIMAGE(400, 100, 32)
_FONT _LOADFONT("arial.ttf", 20)
PRINT "Žluťoučký kůň"
```

On Windows a UTF-8 program sets its console to UTF-8 for the run, so `PRINT "é"` shows `é` there. Typed text
arrives as UTF-8: `INKEY$` gives a typed character's bytes in one call, and `INPUT` stores what was typed. Text
read from a file and written to one keeps its bytes, so a UTF-8 program reads and writes UTF-8 text files. The
edition `next` chooses UTF-8 strings; `strings = "cp437"` keeps code page 437.

The standard module `Text` works by characters. It ships inside the compiler: `IMPORT Text` needs no file. With
the language extension `COLLECTIONS`, `FOR EACH c IN s$` gives each character's code point:

```basic
$STRINGS:UTF8
$EXTENSIONS:MODULES, COLLECTIONS
$CONSOLE:ONLY
IMPORT Text
DIM c AS LONG
s$ = "Zü日"
PRINT LEN(s$); Text.Count(s$); Text.Right$(s$, 1) = "日"
FOR EACH c IN s$: PRINT c;: NEXT
PRINT
SYSTEM
```

It prints ` 6  3 -1` and ` 90  252  26085`. The functions of `Text` are listed in the language reference,
chapter "The Text module". In a UTF-8 program `CHR$(196)` is a lone byte, no character; `-w` warns of it
(`chr-above-127`) and names `Text.Char$(9472)`, the `─` that byte is in code page 437. A test file of
`qb64rust test` may have its own `$STRINGS` line.

QB64pe rejects a program with a `$STRINGS` line, and builds one made UTF-8 by `qb64rust.toml` with its strings
as bytes.

## Warnings about likely mistakes

Some code compiles but is probably a mistake. The compiler warns about it. With `-w` the warnings are printed
with the others, and in the editor they show as warnings, with the warning's name beside the message. They never
stop a build and never change the program.

| Name | What it warns about | Example |
|---|---|---|
| `used-once` | A variable that no `DIM` or other declaration made, and whose name occurs only once in the whole program. It is often a misspelling | `total = 5` then `PRINT totl`: `` `totl` is used only once: is it misspelled? `` |
| `unused-procedure` | A SUB or FUNCTION that nothing calls. A `DECLARE` line is not a call | ``SUB `Spare` is never called`` |
| `unused-label` | A named label that no `GOTO`, `GOSUB`, `RESTORE`, `RESUME`, `ON ERROR` or event names. Line numbers are never reported. In the edition `next` it is an error | ``label `again` is never used`` |
| `hides-shared` | A `DIM` or `REDIM` in a SUB or FUNCTION that makes a new local variable or array, which the name of a `DIM SHARED` one then means in that procedure: of its type, or of another type under the plain name (`DIM score` beside `DIM SHARED score AS LONG`) | ``this `score` is a new local variable, which hides the `DIM SHARED` one of the main module`` |
| `unreachable` | Statements after `GOTO`, `END`, `SYSTEM`, `STOP`, `EXIT`, `RETURN`, `RESUME` or `RUN`, with no label or line number before them. One warning for each such stretch | `this code is never run: no label follows the GOTO on line 8` |
| `undeclared-utf8` | A file saved as UTF-8 that does not say so, with a character above 127 in a string. Its strings then hold the UTF-8 bytes, so `"─"` is three characters (see "UTF-8 source files"). Given for an included file too. One warning per file | ``this file looks like UTF-8 but is read as code page 437, so `─` is 3 characters in the program: …`` |
| `pds-function` | `CURDIR$`, `DIR$`, `STACK` or `SAVEPOINT` with no argument. BASIC PDS 7.1 has these functions; QB64 does not, so each is a variable that is never set. QB64pe builds it with no message. Given at every use, in included files too. A variable the program sets itself is not reported | ``` `CURDIR$` is a BASIC PDS 7.1 function that QB64 does not have: here it is a variable that is never set, so it is always "" ``` |
| `never-set` | A variable of a SUB or FUNCTION that is read but never set, so it is always 0 or `""`. When a `DIM SHARED` array has its name, the warning asks whether the array was meant. Given in included files too. One warning per variable, at its first read | ``` `cash` is never set, so it is always 0: is the shared array `cash()` meant? ``` |
| `single-fraction` | A SINGLE variable set to a fraction that a SINGLE cannot hold exactly, such as `.3`, used in a product that is stored in an integer. `r% = .3 * 95` gives 28, since a number written out is a DOUBLE, but `s! = .3: r% = s! * 95` gives 29. Make the variable a DOUBLE to get the result the number gives. Given in included files too | ``` `s!` is a SINGLE set to .3 on line 4, which a SINGLE cannot hold exactly: … ``` |
| `sets-clock` | `DATE$ =` or `TIME$ =`. In QuickBASIC 4.5 they set the computer's clock; QB64 builds them to do nothing, and QB64pe gives no message. To time something, keep `TIMER` in a variable and subtract. Given in included files too | ``` `TIME$ =` does nothing in QB64: it does not change the computer's clock, … ``` |
| `chr-above-127` | `CHR$` of a number from 128 to 255 in a program whose strings are UTF-8. Such a byte is no character by itself there; `Text.Char$` gives the character code page 437 has at that byte. Given in included files too | ``` `CHR$(196)` is one byte, which is no character by itself in a UTF-8 string: … ``` |
| `hides-standard-module` | An `IMPORT Text` that finds a file `text.bas` of your own, so the standard module `Text` is not used. Write `IMPORT Text FROM "text.bas"` to say the file is meant | ``` `Text` is the file `text.bas`, so the standard module `Text` is not used: … ``` |
| `gosub-no-return` | A `GOSUB` routine in a SUB or FUNCTION that can leave the procedure without `RETURN`: by `EXIT SUB`, by `END SUB`, or by a `GOTO` that leads to one. The program has one stack of `GOSUB`s, so the caller's next `RETURN` can then stop the program. QuickBASIC 4.5 and PDS 7.1 dropped the entry, so old programs have this. Let the routine set a flag and `RETURN`, and make the jump after the `GOSUB`. Given in included files too | ``the GOSUB routine `crsr` can reach the END SUB on line 27, by the GOTO on line 23, without a RETURN: …`` |
| `power-chain` | Two or more `^` in a row without parentheses, in the edition `next`. BASIC computes them from the left, Python and mathematics from the right. Given in included files too | ``BASIC computes a chain of `^` from the left, unlike Python and mathematics: write `(2 ^ 3) ^ 2` to say so, or `2 ^ (3 ^ 2)` `` |
| `computed-equality` | `=` or `<>` on a fraction that the program computes, in the edition `next`: with .1 and .2 in two `DOUBLE`s, `x + y = .3` is false. Given in included files too | ``a computed fraction is seldom exactly equal to another number: … write `ABS((x + y) - .3) < .000001` `` |

Some cases are left out on purpose:
- `used-once`: a `FOR` counter, and a variable that `INPUT`, `LINE INPUT` or `READ` reads into, such as
  `INPUT "Press Enter", dummy$`. With `OPTION _EXPLICIT` (or `-e`) every variable is declared, so there is none.
- `unused-procedure`: `SUB _GL`, a routine of a `DECLARE LIBRARY` block, and a test SUB of a `_test.bas` file. A
  SUB named by `ON TIMER(1) Tick` counts as used. A procedure that only calls itself counts as used too.
- `unreachable`: `ERROR n`, `GOSUB`, `ON … GOTO` and `RUN file$` can go on with the next statement, so code after
  them is not reported. Neither is code after a single-line `IF … THEN GOTO`, nor code after a `$IF`, `$ELSE` or
  `$END IF` line, which may run on another platform.
- `used-once`, `unused-procedure` and `unused-label`: a name used in a `$IF` branch that this compile skips. A
  `$IF WIN THEN` branch that calls `WinSetup` counts as a call on Linux too.
- `never-set`: a parameter, a main-module variable, an array, a fixed-length string and a record, which a program
  may keep blank on purpose, such as a record written to blank a file's record. A variable passed to a SUB or
  FUNCTION that sets it counts as set, and so does one whose memory the program takes with `VARPTR`, `_MEM` or
  `_OFFSET`.
- `single-fraction`: a product inside a function's argument, such as `CINT(s! * 95)`, and a variable that an
  assignment computes, such as `p! = p! * 2`, or that a `FOR` counts. Such a variable does not stand for a number
  written out. A SUB that computes the variable through its parameter does not count, so that variable is still
  reported.
- `gosub-no-return`: a routine of the main module, and a path that ends the program. The compiler does not know
  which way a condition goes. So lines that run both in line and by `GOSUB`, and end in `IF called THEN RETURN`,
  are still reported.
- `computed-equality`: a comparison with a whole number written out, such as `x - y = 0`, and one of a variable with a number,
  such as `s = 2.1`.

`used-once`, `unused-procedure`, `unused-label`, `hides-shared` and `unreachable` are given only for the file you
compile, not for the files it includes with `$INCLUDE` or the modules it imports. A library file usually has
routines a program does not use. The other warnings in the table are given for those files too.

`-w` also gives the warnings QB64pe's `-w` gives, in its words and at its lines, included files too:

| Name | What it warns about |
|---|---|
| `unused-variable` | "Unused variable": a variable made by `DIM`, `REDIM`, `STATIC` or a parameter that is never named again, or a FUNCTION's result the FUNCTION never sets. The next line gives the name and type, as `dimonly%   INTEGER` |
| `empty-select` | "Empty SELECT CASE block": a `SELECT CASE` with no `CASE`, at its `END SELECT` |
| `duplicate-const` | "Duplicate constant definition": a `CONST` repeated with the same value. The next line gives it, as `a = 5` |
| `debug-incompatible` | "Feature incompatible with $DEBUG mode": `CHAIN` or `RUN` in a program with `$DEBUG` |

A variable that no `DIM` made gets `used-once` when it is named once, never "Unused variable". Our lines have a
column after the line number, and each warning is printed once, in source order. QB64pe prints its unused
variables last.

The warnings are given only when the program has no errors. Fix the errors first.

To turn a warning off for a project, name it in the `[lints]` table of `qb64rust.toml` (see
[The settings file](#the-settings-file)); for one run, give `--lint <name>=off`.

`qb64rust --report warnings <file or folder>...` counts the warnings over many programs, by name, and then prints
each one. It builds nothing.

## Testing your code

`qb64rust test` runs unit tests written in BASIC. A test file is a file whose name ends in `_test.bas`; it
includes the code it tests (`'$INCLUDE:'math.bm'`), and each `SUB` in it whose name starts with `Test` and that
takes no parameters is a test:

```
'$INCLUDE:'math.bm'

SUB TestAdd
    AssertEqualInt 5, AddUp&(2, 3), "sum"
END SUB
```

```
qb64rust test
qb64rust test lib\math_test.bas --filter TestAdd
```

In a project of the edition `next`, as `qb64rust init` makes, a call takes its arguments in parentheses, so the
assertion is written `AssertEqualInt(5, AddUp&(2, 3), "sum")`.

A test file may also `IMPORT` modules, at its top as in a main file; its imports cover the files it includes.
A `$STRINGS` line at its top chooses what its strings hold, as in a main file.

With no file or folder named, it runs every test file in the current folder and below it. Each test runs in a
program of its own, and passes only when its SUB returns: a failed assertion is a failure, and a runtime error,
`END` or `SYSTEM`, or more than 30 seconds (`--timeout <seconds>`) is an error, whatever the test printed. The
assertions are `AssertTrue`, `AssertFalse`, `AssertEqualInt`, `AssertEqualSingle`, `AssertEqualDouble`,
`AssertNear`, `AssertEqualStr` and `Fail`; `_ASSERT` works too, and `TestTempDir$` gives each test an empty folder of
its own. Tests are built as `$CONSOLE:ONLY` programs, so they are for code that does not draw on the screen
(images made with `_NEWIMAGE` work). `--list` lists the tests without running them, and `--format json` gives one
JSON object per line for other tools. `--coverage` counts the statements the tests run (see
[Measuring which lines run](#measuring-which-lines-run)). The exit status is 0 when every test passed, and 1 otherwise.

## Measuring which lines run

`qb64rust --coverage` builds a program that counts how many times each statement runs. Set the environment
variable `QB64RUST_COVERAGE` to a file name before running it:

```
qb64rust game.bas --coverage
set QB64RUST_COVERAGE=counts.txt
game.exe
```

When the program ends, it adds one record to that file. The program can end by `END` or `SYSTEM`, by running off
its end, by a runtime error, or by its window being closed. The record lists every statement with its file, line,
column and count, so statements that never ran are listed with 0. It also names the built-ins each statement
calls. Several runs can write to the same file; each adds its own record. Without `QB64RUST_COVERAGE`, the
program writes nothing and behaves as a normal build.

Unit tests can be counted too. `qb64rust test` with `--coverage` builds each test program this way, and adds one
record per test to the file `QB64RUST_COVERAGE` names:

```
set QB64RUST_COVERAGE=counts.txt
qb64rust test tests --coverage
```

A test's record also names the test's entry point (`<name>_test.bas.test-entry.bas`) and the test library
(`qb64rust-test/qbtest.bi` and `qbtest.bm`). The runner makes these files in memory, so they are not on disk.
Files included from another folder are named by their path from the test file's folder, such as `../game.bm`.

`tools\coverage\coverage.py` in the repository merges the records and lists the lines that did not run. The
record format is described in [tools/coverage/README.md](../tools/coverage/README.md).

## Recording the values of variables

`qb64rust --trace-values` builds a program that records the value each store leaves in a variable. Use it to
see which values a variable really takes over a whole run: its range, or that it never leaves a few values. Set
the environment variable `QB64RUST_TRACE` to a file name before running the program:

```
qb64rust game.bas --trace-values
set QB64RUST_TRACE=values.txt
game.exe
python tools\trace\value_trace.py values.txt
```

When the program ends, it adds one record to that file. The program can end by `END` or `SYSTEM`, by running off
its end, by a runtime error, or by its window being closed. Several runs can write to the same file; each adds
its own record. Without `QB64RUST_TRACE`, the program writes nothing.

`tools\trace\value_trace.py` in the repository merges the records and prints one block per variable:

```
HP  INTEGER  in MOVESHIP
  412 store(s), 0 after-call record(s), range 0 to 100, 23 distinct value(s)
       120 x  100    first at game.bas:88
        61 x  95    first at game.bas:140
```

What is recorded:

- A scalar variable, an array (all its elements together) and a member of a user type (`ship.hp`) each have an
  entry. A variable of the same name in another `SUB` or `FUNCTION` has its own.
- Each entry gives the number of stores, the distinct values with their counts and the line that first stored
  each, and the smallest and largest value. For a string it gives the shortest and longest length.
- An entry keeps at most 256 distinct values. After that it still counts stores and widens the range, and the
  report marks it as cut. Set `QB64RUST_TRACE_LIMIT` to a number for another limit.
- The value a variable starts with (0 or an empty string) is not a store and is not listed.
- A variable passed to a `SUB` or `FUNCTION` is read again after the call, and its value is recorded when it
  changed. An array passed to one is not read again: the report names the parameter whose entry holds the values
  stored through it.
- A statement that fills an array with new values (`b() = a()`, `_ARRAYCOPY`, `GET #1, , a()`) is recorded
  element by element. The strings of a `FIELD` are read again after each `GET #` into the record buffer.
- `REDIM` and `ERASE` write zeros, and statements such as `POKE`, `_MEMPUT` and `BLOAD` write at an address.
  They are counted and listed, without values.

A traced program behaves as the normal build does, with the same output, errors and exit code. It runs slower
and uses more memory, so build without the option for everyday use. The option combines with `--coverage` and
`--debug`. The trace tool's own options (JSON output, one variable by name), the full list of what is not
recorded, and the record format are described in [tools/trace/README.md](../tools/trace/README.md).

## The call stack of a runtime error

QB64pe's message for a runtime error names only the line. When that line is in a `SUB` that many places call, it
does not say which call led there. A program built with `--call-trace` adds the procedures that were running, the
innermost first, each with the line of the call it made:

```
qb64rust game.bas --call-trace
```

```
Line: 212 (in army.bm)
Illegal function call
Call stack:
  SUB flag_x (rules/army.bm:212)
  SUB resolve (rules/events.bm:88)
  Main module (game.bas:60)
  Main module, GOSUB (game.bas:41)
Continue?
```

A program of the edition `next` shows `Illegal function call (error 5)`, and ends without the question `Continue?`.

- The first row is where the error happened. Each row below it is the procedure that made the call above it, at
  the line of that call. Files are named by their path from the main file's folder.
- A `GOSUB` that has not returned yet has a row of its own, under the row of its procedure or the main module.
  Above, the main module called `resolve` on line 60, inside a subroutine that the `GOSUB` on line 41 jumped to.
- A `SUB` or label that `ON TIMER`, `ON KEY` or `ON STRIG` ran shows `(event)` on the row below it: the line the
  event interrupted is not known.
- An error inside an `ON ERROR` handler shows `Error handler` first. The procedure whose error it was handling has
  no line on its row.
- A long call stack shows its 16 innermost rows, a row of how many were left out, and its 7 outermost rows.
- Where `FINALLY` parts ran before the message, the rows are those of the moment the error was raised.
- The same block is in the dialog, in the text on stderr under `QB64PE_NOPROMPT`, and in the message of a
  critical error such as out of stack space.

A `--debug` build has the call stack unless `--no-call-trace` is given. `call_trace = true` in the settings file's
`[build]` table turns it on for every build of the project, and `call_trace = false` off; the command line wins
over the file, and the file over `--debug`. A build without it prints QB64pe's message.

The program otherwise behaves as without the option. Each call of a `SUB` or `FUNCTION` costs a little more: on
the development machine (Windows, 2026-11-22), a loop of 10 million calls of an empty `SUB` took 0.20 s in place of
0.13 s in the default build (about 7 ns a call), and 0.13 s in place of 0.08 s with `-f:OptimizeCppProgram=true`
(about 5 ns a call). On Linux the same loop took 0.17 s in place of 0.10 s, and 0.10 s in place of 0.08 s.
A whole game shows no difference: Civil War Strategy's ten test scripts (`g12_game`) all passed with the option
in a Windows VM (2026-11-22). Its `endings` script, timed three times with each build, took about 5 s to run
either way, and its build about 6 s either way.

## Using an AI assistant

A model has read much QBasic and little QB64Rust, so it writes old forms, or forms that do not exist. The skill
`qb64rust` corrects that: a short text that tells a coding agent which forms differ, how to check a program with
`qb64rust --check`, and where the language reference is. It follows the Agent Skills format, so it is not tied to one
company's agent.

Copy the folder [`skills/qb64rust`](https://github.com/davidshq/QB64Rust/tree/main/skills/qb64rust) into your project:

| Agent | Folder in your project |
|---|---|
| Codex | `.agents/skills/qb64rust/` |
| Claude Code | `.claude/skills/qb64rust/` |

The agent runs `qb64rust` itself, so the command must be on your `PATH`.

## Where it differs from QB64pe

The compiler takes the QB64pe 4.7.0 dialect and its programs behave as QB64pe's do, with a short list of
deliberate exceptions (most of them cases where QB64pe's own result is undefined, or where a program would crash).
They are listed in
[`DIVERGENCES-QB64PE.md`](https://github.com/davidshq/QB64Rust/blob/main/docs/divergences/DIVERGENCES-QB64PE.md). A few of QB64pe's features
are not supported yet. A program that uses one gets the error "not supported yet", which names the feature.

The one a script is most likely to notice: **a program that ends because of a runtime error exits with code 1**,
where QB64pe's exits with 0. That is an error that no `TRY` block or `ON ERROR` handler takes, when the program ends at
it (always in the edition `next`; in `qb64pe` with `QB64PE_NOPROMPT=y`, or "no" at the "Continue?" dialog), or a
critical error such as a failed `_ASSERT`. A program that goes on after the error, and a program's own `END n` or
`SYSTEM n`, keep their code.

## Reporting a problem

Open an issue at [github.com/davidshq/QB64Rust/issues](https://github.com/davidshq/QB64Rust/issues). Include
what `qb64rust --version` prints, the command you ran, its output, and the program (or the smallest part of it
that shows the problem).

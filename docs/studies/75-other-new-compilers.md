# 75. Other new compilers for the QB64 dialect: where they stand beside QB64Rust, and what to take

**Status:** open until the user answers §8. Written by Claude on 2026-12-21, at the user's request: "create a
study for this, we should also look for others besides QBooster and QBNex. Understand what we can take from
them, where we align and differ". Nothing here is decided.

**Scope.** This study is about other implementations of the QBasic, QuickBASIC and QB64 dialect: compilers,
transpilers and interpreters. Other BASIC dialects are in `..\basic-renaissance\11`, FreeBASIC's compiler in
`studies\archive\16`, and QBJS in `..\basic-renaissance\19`. The other open-source BASICs, such as EndBASIC,
BASIC-256, BlitzLLVM and MMBasic, are in `..\basic-renaissance\26`. The last survey of this kind was
`studies\archive\44` §4 (2026-11-09). This study starts from it and says what changed.

**Sources.** Every project was found with `gh search repos` and one web search, and read through the GitHub API
on 2026-12-21: its README, its file tree, its license, its commit count and, for the four main projects, its
design notes. No project was cloned, built or run. Every claim a project makes about itself, such as "matches
qb64pe 4.5.0 byte for byte" or "billions of compared results, 0 mismatches", is that project's claim and was
not checked. The sources are listed at the end.

## Summary

- **Four projects matter, and three of them are new since study 44.** All four were started or rebuilt in
  2026, and three show the pace of an AI coding agent: about 800 to 1,000 commits each in weeks or months, and
  `AGENTS.md` or `CLAUDE.md` files.
  - **QBX64** (`QB64-Phoenix-Edition/qbx64`): a rewrite of QB64pe's compiler and runtime in C++20, in QB64pe's
    own GitHub organization. It is by `a740g`, QB64pe's second most active contributor (1,071 commits). It
    puts QuickBASIC 4.5 first and QB64pe 4.7.0 second, and adds PDS 7.1 and VBDOS words and extensions of its
    own. BSD-3-Clause, 859 commits since 2026-07-31.
  - **QBNex** (`thirawat27/QBNex`): began from QB64. Its compiler is written in its own BASIC and translates to
    a text IR that a Rust VM runs, with a Cranelift JIT. It has a large standard library, GPU 3D, a language
    server and a debugger. GPL-3.0 with an exception for compiled programs since 2026-11-13 (MIT before).
    982 commits.
  - **QBooster** (`theraccoonbear/QBooster`): QB64pe 4.5.0 to C99, in C, with a small new runtime behind one
    platform interface. Its goal is one 26,000-line game on the web, phones, libretro and game consoles.
    MIT, 837 commits since 2026-12-15.
  - **LinBASIC** (`demosthenesk/LinBASIC`): QuickBASIC 4.5 only, to C through the bundled Tiny C Compiler,
    with an IDE, for Linux and Windows. Its QB 4.5 behavior was taken from probe programs built with `BC.EXE`
    in DOSBox, the same oracle as our `tools\qb45\`. GPL-3.0.
- **None of them aims at what QB64Rust aims at**: QB64pe 4.7.0's own behavior, measured against `qb64pe.exe`,
  with the editor tools around it. QBX64 and LinBASIC rank QB 4.5 above QB64pe, QBNex fixes QB64's bugs on
  purpose, and QBooster covers only what its game needs.
- **QBX64 is the one to watch.** It comes from QB64pe's own developers, and it rejects some programs QB64pe
  4.7.0 accepts: every keyword is reserved, and a FUNCTION called as a statement is an error. If it becomes
  QB64pe's next compiler, "QB64pe" will mean two different languages.
- **Several projects added the same extensions as ours, with other spellings**: enums, `DIM` with a value,
  interpolated strings, `BYVAL` and `BYREF`, typed `CONST`, `FOR EACH`. §5 compares them.
- **What we could take is ideas and test inputs, not code** (§6). The strongest are QBooster's one-thread
  browser build, which answers the question `studies\51` left open, and the QB 4.5 and QB64 behaviors that
  QBX64, QBNex and LinBASIC list, each to check against our oracles.
- **Working rule 3 names none of these projects** (§7). The user is asked how to treat them.

## 1. What changed since study 44

`studies\archive\44` §4 (2026-11-09) listed eight implementations to watch. Six weeks later:

| Project | Study 44 said | Now |
|---|---|---|
| `thirawat27/QBNex` | "A modern QBasic compiler, in C", MIT, "unclear yet whether it is new or a QB64 fork" | Rust runtime and VM, compiler in its own BASIC; says it "started as a refactor of QB64". GPL-3.0 with an exception since 2026-11-13. Release v2.6.0 on 2026-12-19 |
| `logiclrd/QBX` | PDS 7.1 in C#, LGPL-3.0 | Still active (pushed 2026-12-13), 48 stars; release builds for Windows only |
| `Hawkynt/PB-Compiler` | PowerBASIC, QuickBASIC and GW-BASIC to 16-bit DOS executables | Now also native x86-32 and x64 Linux executables from its own back end; pushed 2026-12-21 |
| `ngeor/rusty-basic` | QBasic interpreter in Rust | Pushed 2026-02-28; still the only other Rust QBasic found |
| `mojontwins/qblike` | QBasic 1.1 on `dos-like` | Pushed 2026-12-01 |
| `flukiluke/qb64-lang-utils` | Parser and formatter for QB64 in Python, by a QB64pe developer | The repository is gone from GitHub (not found on 2026-12-21) |
| `robhagemans/pcbasic`, `jichu4n/qbjc`, `elektito/qbee`, `microcai/llvm-qbasic` | GW-BASIC; small front ends | No change that matters here |

New since study 44: QBX64, QBooster and LinBASIC (§2), and smaller projects (§2.5).

QB64pe itself released 4.8.1 on 2026-12-19. QB64Rust's parity target stays 4.7.0 (working rule 20).

## 2. The projects

### 2.1 QBX64

**What it is.** "A modern re-implementation of the QB64-PE CLI compiler and runtime stack, incorporating
selected PDS 7.1 and VBDOS 1.0 language extensions, built on a C++20 compiler pipeline." It marks itself
experimental and points users to QB64pe. It is in the `QB64-Phoenix-Edition` organization. Its 672 commits by
`a740g` are the only contributor commits counted.

**How it is built.**
- The compiler is header-only C++20 (`src/compiler/*.hpp`): lexer, preprocessor, parser, semantic analyzer
  (350 KB), code generator (480 KB) and formatter. The driver `qbc` takes QB64pe's switches (`-x`, `-c`, `-z`,
  `-y`, `-w`).
- It writes C++20 that links against its own runtime, `libqbx64.a`. The runtime uses no third-party
  libraries: Win32, Cocoa and X11 for windows, WASAPI, AudioQueue and ALSA for sound, OpenGL with a software
  fallback. The BASIC program runs on a second thread, and the main thread runs the window.
- Clang is required on every platform (LLVM-MinGW on Windows). CI builds six targets: Windows, Linux and
  macOS, each on x64 and ARM64.
- Tests: 823 programs in `tests/compile_tests/` in 52 categories, each with `.output` or `.err`, run by a
  Catch2 runner. The tests print with `_ECHO` and end with `SYSTEM`.

**What it takes as its standard.** QuickBASIC 4.5 first. QB64pe 4.7.0 second, "provided that QB64-PE behavior
does not conflict with QuickBASIC 4.5 compatibility". Then PDS 7.1 and VBDOS 1.0 words: `ON LOCAL ERROR`,
`CALLS`, `ON SIGNAL`, `ON UEVENT`, `LOCK`/`UNLOCK`, `COMMON` blocks with names, `RUN` and `CHAIN`. Legacy DOS
words (`DEF SEG`, `PEEK`/`POKE` of DOS addresses, `CALL ABSOLUTE`, `INP`, `OUT`) raise error 80.

**Where it rejects what QB64pe accepts.** Its `AGENTS.md` says:
- "All keywords and built-in names are strictly reserved (no exemptions for variables, types, or members)."
- "Procedures returning values are strictly `FUNCTION`s; statement calls without receiving the return value
  are rejected unless invoked via `CALL[S]`."
- `$NOPREFIX` and `$MIDISOUNDFONT` are rejected as deprecated.
- Its `VARPTR` and `SADD` return real 64-bit addresses, where QB64pe's return offsets into an emulated
  16-bit memory. A program that does arithmetic on those values gets other results.

**Its extensions** are in `doc/extensions/`, 28 pages, each with a "QB64-PE Baseline" section. §5 compares
the ones we also have.

**What it records.** `doc/LEARNINGS.md` (51 KB) holds behaviors it found, with issue numbers. Examples:
QuickBASIC 4.5, PDS 7.1 and VBDOS accept spaces and tabs inside `< =` and `> =`; a type suffix on a name
declared with `AS` refers to the same variable (`samples%(3)` after `DIM samples(2 TO 4) AS INTEGER`); `RESUME 0`
is the same as `RESUME`.

### 2.2 QBNex

**What it is.** "A modern QBasic/QuickBASIC compiler." It "started as a refactor of QB64 into a CLI-driven
compiler without the IDE". The README and manual are in English and Thai.

**How it is built.**
- The compiler is about 35,000 lines of QBNex BASIC in `compiler/`, and compiles itself. A "self-host
  fixpoint" test checks that it rebuilds itself to the same output.
- It translates BASIC to QIR, a text IR. An executable is a launcher, a packed Rust runner (`qb-exec`) and the
  program's compressed QIR. The runner runs QIR on a register VM and compiles hot functions with Cranelift.
  A hello world is about 4.8 MB. A "native" kind links machine code ahead of time with `rust-lld` (console
  programs only, preview).
- The runtime is Rust crates: winit, softbuffer, cpal, skrifa, and wgpu for an optional GPU path. It links no
  OpenGL, FreeGLUT, FreeType or miniaudio. `SUB _GL` gets an OpenGL context through glutin.
- `DECLARE LIBRARY` loads shared libraries at run time through its own FFI. Header files, source files and
  static libraries cannot be used, because there is no C compiler or linker step.
- `PEEK`, `POKE` and `DEF SEG` work over an emulated 1 MB memory, and `CALL ABSOLUTE` and `CALL INTERRUPT`
  through a 16-bit x86 emulator.

**What it adds.**
- A standard library imported with `'$IMPORT:'module'`: `collections` (`List`, `Dict`, `Set`), `strings`,
  `json`, `url`, `path`, `csv`, `math`, `regex`, `hash`, `zip`, `http`, WebSocket, `utf8`, `datetime`.
- Language extensions: `_IIF`, `_ANDALSO`/`_ORELSE`, `$"…{expr}…"` interpolation, `FOR EACH`, `ENUM`,
  `TRY`/`CATCH`/`FINALLY`, `OPTIONAL` parameters with defaults, `CLASS`, and method syntax on TYPE values
  (`x.Add "a"` calls `T_Add x, "a"`). Planned: `+=`, array literals, `FUNCTION … AS type`.
- GPU 3D (`_MESH*`, `_CAMERA`, `_LIGHT`, WGSL shaders with `_SHADER`), a formatter, a language server, a
  debug adapter, a VS Code extension, a browser build of the runner (preview), and an installer.

**What it changes from QB64 on purpose.** Its `docs/manual/en/differences.md` lists bugs it fixed, each with
tests in `docs/dev/deviations.md`. Examples: `VAL("123E-2")` gives 1.23 where QB64 gave .000123; `CINT` rounds
half to even on every CPU; `\` and `MOD` by zero raise error 11, which `ON ERROR` catches, where QB64 ended
the program; `SOUND` and `PLAY` wait in `MF` mode, as in QBasic. It says the runtime was checked against the
old one with "billions of compared results, 0 mismatches outside the items below". It does not name the QB64
version it compares with.

### 2.3 QBooster

**What it is.** "A transpiler from the QB64 (QB64-PE) dialect of BASIC to C99, plus a small C runtime that
talks to the host only through a narrow platform interface." Its driving program is Super-Spaceguy-Shooter
(SSS), about 26,000 lines of QB64pe BASIC. Its goal is to build SSS unchanged "for targets QB64-PE does not
reach".

**How it is built.**
- The compiler is C (`compiler/src/`, about 600 KB): lexer, parser, semantic analysis and a C99 emitter that
  splits a large program into parts of 256 KB.
- The runtime (`qbrt_*`) is new code with ports of single libqb functions: `qbs_str`, `print_using`,
  `memblock.cpp`, the DATA readers. Graphics, sound and input reach the host only through
  `runtime/platform.h`. The back ends are headless (frames to PNG, audio to WAV), SDL2, libretro, the browser,
  Android, iOS and the Nintendo Switch.
- **The program can give control back to the host.** Normally a program runs straight through. With
  `QBRT_EXEC=host` it runs on a thread of its own, and a host loop steps it. The program yields at
  `_DISPLAY`, at its waits (`_DELAY`, `_LIMIT`, `SLEEP`), and when it reads `TIMER`, keys or the mouse after a
  time budget has passed (one 60 Hz frame by default). `--watchdog` adds a check on every loop back-edge.
  The generated C is the same in both modes.
- On wasm the same yield uses JSPI, or Asyncify limited to the functions that can reach a yield. The compiler
  writes that list itself (`compiler/src/asyncify.c`).
- The PS Vita, Switch and Wii U builds are checked off the device: the test suite runs under qemu with each
  console's compiler and newlib, including big-endian PowerPC for the Wii U.

**How far it has got.** Console programs, SUBs and FUNCTIONs, arrays, TYPEs, `_MEM`, files, `PRINT USING`,
headless graphics, SDL2 windows. Keyboard `INPUT` is not supported yet, nor `FIELD` and `LOCK`. `CIRCLE`
draws full circles only. 109 of QB64pe 4.5.0's `compile_tests` are on its passing list, and 70 of SSS's
console tests.

**How it is verified.** "The oracle for every behaviour is qb64pe (4.5.0 installed), run, not remembered."
Its tests diff a program's output against qb64pe's byte for byte. Its container pins the C library and the
compilers to exact versions, so results do not change with the host.

### 2.4 LinBASIC

**What it is.** "A QB 4.5 compatible BASIC compiler and IDE for Linux and Windows." Its compiler `lbc` is
written in Python (about 900 KB). It translates to C and compiles with the bundled Tiny C Compiler, or with
`gcc` under `-O`. Its runtime is C. The IDE is Linpad++, a Notepad++ clone, with a LinBASIC menu.

**How it was made.** By reverse engineering QB 4.5: `QB.EXE` and `BRUN45.EXE` in Ghidra for the menus and
the error messages, and probe programs built with `BC.EXE` and run in DOSBox for run-time behavior. Its README
lists what the probes settled: number formatting, print zones and wrapping, the 25th-line scroll rule, the
`RND` algorithm, the RANDOM-file record format, fixed-length strings filled with NUL, `/` of two LONGs giving
DOUBLE, and the `LINE`, box and `CIRCLE` algorithms.

**What it has that we lack.** It reads QB 4.5's binary "fast load" `.BAS` files, and converts them to text
(`lbc --convert`). It shows F1 help from the user's own QB 4.5 help files: it decodes the QuickHelp `.HLP`
format, checked on all 990 topics.

### 2.5 Smaller projects

| Project | What it is | License | Note |
|---|---|---|---|
| `thirawat27/QBasic-Nexus` | VS Code extension for QBasic and QB64 by QBNex's author | MIT | Another editor extension beside ours |
| `Pterox64/qb64pe-zed` | Zed extension for QB64pe: tree-sitter grammar, formatting, LSP and DAP | MIT | A tree-sitter grammar for the dialect; "written entirely by" an AI, says its description |
| `Deciheximal144/QB-Compiler-Test-Set` | "A collection of test programs to make sure a QBasic compiler works correctly" | None | Possible test inputs; no license, so nothing can be taken |
| `AArnott/gwbasic` | "A faithful recreation of the GW-BASIC interpreter", Rust | MIT | GW-BASIC, not QB |
| `AaryanSinghChauhan09/SigmaOS-dos-basic` | GW-BASIC and QBasic interpreter in Rust, for a hobby OS | Other | Small |
| `MikeSherman/qbasic-gorillas-port` | `GORILLA.BAS` in TypeScript, "checked pixel by pixel against the running original" | MIT | A port, not a compiler |
| Google's `wwwbasic`, BASIC Anywhere Machine | BASIC in the browser; BAM is a fork of wwwBASIC | Apache-2.0 | Their own dialects, not QB64's |

## 3. Where they align with QB64Rust and where they differ

| | QB64Rust | QBX64 | QBNex | QBooster | LinBASIC |
|---|---|---|---|---|---|
| Standard it matches | QB64pe 4.7.0, measured | QB 4.5 first, then QB64pe 4.7.0 | QB64 with its bugs fixed | QB64pe 4.5.0, measured | QB 4.5, measured |
| Oracle | `qb64pe.exe`; QB 4.5 and PDS 7.1 under DOSBox | QB64pe's wiki and source (its `AGENTS.md`) | QB64's old runtime, by differential tests | `qb64pe` 4.5.0 | `BC.EXE` under DOSBox |
| Compiler written in | Rust | C++20 | Its own BASIC | C | Python |
| Output | C++ | C++20 | Text IR run by a VM with a JIT | C99 | C |
| Runtime | QB64pe's libqb | New, C++20, no libraries | New, Rust | New, C, ports of libqb parts | New, C |
| Accepts every QB64pe 4.7.0 program | Nearly ("not supported yet" for a few forms) | No: reserved words, FUNCTION calls | Mostly; no header files in `DECLARE LIBRARY` | No: what SSS needs | No: QB 4.5 only |
| Extensions | Behind `$EXTENSIONS` and the edition `next` | Always on | Always on, new words with `_` or where QBasic gave an error | None | None |
| Editor tools | LSP, formatter, debugger, VS Code, own IDE | Formatter | LSP, formatter, debugger, VS Code | None | IDE on Linpad++ |
| Platforms | Windows, Linux, macOS; browser experimental | Windows, Linux, macOS on x64 and ARM64 | Windows, Linux, macOS; browser preview | Linux, macOS, browser, Android, iOS, libretro, consoles | Linux, Windows |
| License | MIT | BSD-3-Clause | GPL-3.0 with exception | MIT | GPL-3.0 |

**Where we align.**
- **The oracle is run, not remembered.** QBooster's "run, not remembered" is our method too. LinBASIC runs
  `BC.EXE` in DOSBox as our `tools\qb45\` does.
- **QB64pe's switches.** QBX64 and QBNex take QB64pe's `-x`, `-c`, `-z`, `-y`, `-w`, as we do.
- **Editor tools as part of the compiler.** QBNex ships `lsp`, `fmt` and `dap` subcommands, as we do.
- **AI-written, with agent instructions in the repo.** QBX64 has an `AGENTS.md` kept under 16 KB, skills in
  `.agents/skills/`, and a `LEARNINGS.md` of what it found. QBooster numbers its decision records past 1,400
  in six days.

**Where we differ.**
- **We keep QB64pe's libqb; all four write new runtimes.** That is the main reason we reached parity and they
  have not: libqb is QB64pe's behavior. Their new runtimes are what lets them reach new platforms (QBooster),
  drop dependencies (QBX64), or replace OpenGL with wgpu (QBNex).
- **Our extensions are off unless a program turns them on.** QBX64's and QBNex's are always on. QBX64's
  reserved words mean a QB64pe program with a variable named like one of its new words fails.
- **We list each difference from QB64pe and QB 4.5 as a row with its measurement**
  (`DIVERGENCES-QB64PE.md`, `DIVERGENCES-QB45.md`). QBNex lists its differences in prose; QBX64 per extension.

## 4. QBX64 and QB64pe's future

QBX64 is the project most likely to change our situation.

- **It is in QB64pe's organization, by QB64pe's second most active developer.** Whether QB64pe plans it as
  its next compiler is not said anywhere read for this study. Its README calls it experimental and sends users
  to QB64pe.
- **If it does become QB64pe**, programs that QB64pe 4.7.0 accepts may stop compiling there: a keyword used as
  a name, a FUNCTION called as a statement, `$NOPREFIX`. QB64Rust keeps accepting them, as working rule 20
  says for old programs.
- **Its extensions would become "QB64pe" words.** Some cover the same ground as ours with other spellings
  (§5). Working rule 20 says new features are not held to QB64pe compatibility, so this is no reason to
  change ours. It is information for the user.
- **Its tests are a second, independent reading of QB64pe 4.7.0.** Where its `.output` files and our recorded
  QB64pe outputs disagree on a program both accept, one of the two has a bug. §6 item 3.

## 5. Extensions compared

The same features turn up in several projects. This table shows the spellings. QB64pe 4.7.0 has none of them.

| Feature | QB64Rust | QBX64 | QBNex |
|---|---|---|---|
| Enum | `ENUM Hue … END ENUM`, members always `Hue.Red`; `ENUMNAME$`, `ENUMVALID` | `_ENUM Colors [AS type] … END _ENUM`, members always `Colors.Red`, an integer type may be named | `ENUM Color … END ENUM`; members become plain integer `CONST`s |
| Variable declared with its value | `DIM n AS LONG = 5` (`DIMINIT`) | `DIM i AS INTEGER = 20`; also arrays and TYPEs with braces: `DIM a(1 TO 3) AS INTEGER = {10, 20, 30}` | Planned: array literals |
| List literal | `[1, 2]` (`COLLECTIONS`) | Braces, only in a `DIM` | Planned |
| Typed `CONST` | `CONST total AS LONG = 3` (`DIMINIT`) | `CONST x AS LONG = 5` and `CONST AS LONG a = 1, b = 2` | — |
| Interpolated string | `$"{n} items"` (`INTERPOLATION`) | — | `$"Hello {name$}"`, numbers as `_TOSTR$` |
| Passing by value or by reference | Every argument a copy, `BYREF` to share (`PARAMS`) | By reference by default; `BYVAL`, `BYREF`, `CONST` parameters, defaults (`= expr`) | `OPTIONAL` parameters with defaults |
| A FUNCTION's type written out | — | `FUNCTION f (…) AS LONG` | Planned |
| Return a value | `RETURN value` (`RETURNVALUE`) | — | — |
| `FOR EACH` | Over enum members, lists and strings | — | Over every array element |
| Compound assignment | `+=`, `-=`, `*=` (`OPASSIGN`) | — | Planned |
| Errors | — | `ON LOCAL ERROR`, `ON ERROR RESUME NEXT` | `TRY`/`CATCH`/`FINALLY` built on `ON ERROR` |
| Methods | `names.Add("Ann")` on lists | — | `x.Add "a"` calls `T_Add x, "a"` for any TYPE |
| Names longer than 40 characters | No: the limit is kept (2026-11-02) | Yes, no limit | Up to 100 |
| Cast | — | `300.5 AS INTEGER` | — |

What this shows:
- **Enums: we and QBX64 chose the same rule**, members always qualified by the enum's name. QBNex makes them
  plain constants.
- **QBX64's parameters are close to what we rejected for `next`.** Its default is by reference with `BYVAL`
  to copy; ours in `next` is a copy with `BYREF` to share. The user decided ours on 2026-12-13
  (`DECISIONS.md`; `studies\64`).
- **`DIM n = 5` with no type**: QBX64 accepts it; we refuse it, to keep the form free for a type taken from the
  value (user, 2026-12-13).
- **Braces for aggregates in QBX64, brackets for lists in ours.** If both stand, BASIC will have two literal
  syntaxes.
- **Things they have that we do not**: typed `CONST` lists (`CONST AS LONG a = 1, b = 2`), TYPE values written
  as one literal, `TRY`/`CATCH`, parameter defaults, a FUNCTION's type after its parameters. These are
  candidates for the specification of `next` (`studies\67`), judged on their merits there.

## 6. What we could take

Nothing here copies code. §7 asks the user how these projects may be used.

1. **A one-thread browser build, after QBooster's model.** `studies\51` §5.1 chose threads for the wasm target and
   kept "JSPI as a later option". It found one obstacle: a loop such as Civil War Strategy's
   `DO: pressed$ = INKEY$: LOOP WHILE pressed$ = ""` freezes a one-thread page unless `INKEY$` itself can
   suspend. QBooster answers that. Its program yields when it reads keys, the mouse or `TIMER` once a frame's
   time has passed since the last yield, and `--watchdog` catches loops that read nothing. Its Asyncify list
   holds only the functions that can reach a yield, which cuts the cost the Emscripten documentation gives
   for Asyncify ("something like 50%"). This would let the browser target run on hosts that cannot send the
   two headers threads need. It belongs in `studies\51` as the answer to "what a one-thread build would cost".
2. **Check the QB64 bugs that QBNex lists against QB64pe 4.7.0.** Each item in its `differences.md` is a claim
   about QB64's behavior. For each one: write a program, record `qb64pe.exe`, and see what QB64Rust does.
   Where QB64pe 4.7.0 still has the bug, it is a candidate row for "QB64pe behaviors to review"
   (`docs\todo\someday\qb64pe-behaviors.md`), not a change: QB64Rust keeps QB64pe's behavior until the user
   rules otherwise. `VAL("123E-2")` and `MOD` by zero are the first to try.
3. **Use QBX64's 823 test programs as inputs.** They were written to QB64pe 4.7.0 and QB 4.5 by one of
   QB64pe's developers. Run the ones QB64pe 4.7.0 accepts through our verification: record `qb64pe.exe` and
   compare QB64Rust's output. Every difference from QB64pe is a bug of ours. Where QBX64's own `.output`
   disagrees with QB64pe, that tells us nothing about us. BSD-3-Clause allows copying with its notice, but
   §7 asks first. Before a run, the size of the run is said (working rule 6).
4. **Check QBX64's and LinBASIC's QB 4.5 findings against our QB 4.5 oracle.** QBX64's `LEARNINGS.md` and
   LinBASIC's README list QB 4.5 behaviors: spaces inside `< =`, the suffix rule for names declared with
   `AS`, the `RND` algorithm, the RANDOM-file record format, the `LINE` and `CIRCLE` algorithms. Each is a
   one-program check with `tools\qb45\`. One that differs from QB64Rust and is not in `DIVERGENCES-QB45.md` is
   a new row.
5. **Reading QB 4.5's binary "fast load" files.** LinBASIC converts them; QB64pe cannot read them. This is the
   `qb45-binary` row of `someday\tools.md`, which names `mark-iid/qb45detok` (Apache-2.0) as the reference.
   LinBASIC's decoder is GPL-3.0, so it is a second reference, not a source.
6. **F1 help from the user's own QB 4.5 help files.** LinBASIC decodes QuickHelp `.HLP` files the user owns.
   Our IDE (`..\qb64rust-ide`) could offer the same for people who have QB 4.5. Its own study decides.
7. **Watch QBX64 at each release.** Read its new extension pages and its `LEARNINGS.md` when `release` reviews
   QB64pe's new commits. This adds no step unless the user wants one (§8 question 3).

What not to take:
- **A new runtime of our own.** All four wrote one, and none has reached parity. QB64Rust's runtime is libqb,
  which carries QB64pe's behavior. Where a new platform needs a narrow host interface, as QBooster's
  `platform.h` is, `studies\51` and `studies\61` are where that is weighed.
- **Always-on extensions and reserved words.** Ours are off unless turned on, so old programs keep compiling
  (working rule 20).

## 7. How these projects may be used: working rule 3 does not name them

Working rule 3 (`docs\rules\other-projects.md`) sets three tiers for named projects: `qb64pe-vscode` and
FreeBASIC are reference only, the user's own `vscode-qb64fresh` and QB64Fresh may give small pieces, and QBJS is
a fork we contribute to. None of the projects here is named.

| Project | License | What the license allows |
|---|---|---|
| QBX64 | BSD-3-Clause | Copying, with the notice kept |
| QBooster | MIT | Copying, with the notice kept |
| `ngeor/rusty-basic` | MIT | Copying, with the notice kept |
| QBNex | GPL-3.0 with an exception for compiled programs | Copying only into GPL-3.0 code |
| LinBASIC | GPL-3.0 or later | Copying only into GPL-3.0 code |
| `logiclrd/QBX` | LGPL-3.0 (study 44) | Copying only under LGPL terms |
| `Hawkynt/PB-Compiler` | LGPL-3.0 | Copying only under LGPL terms |

Claude's proposal, for the user to decide (§8 question 1): a fourth tier, "other implementations of the
dialect". Reference only, like FreeBASIC: read for ideas, nothing copied. One exception for the MIT and BSD
projects: their test programs may be taken as test inputs, with their license notice beside them, and judged
by `qb64pe.exe`, never by the other project's expected output. A test program is not their compiler's code,
and our verification already takes QB64pe's own `compile_tests` (MIT) this way.

## 8. Questions for the user

1. **How may these projects be used?** Claude proposes the fourth tier of §7: reference only, with test
   programs from the MIT and BSD projects allowed as inputs. Or: reference only with no exception, or
   decide project by project.
2. **Which items of §6 should go ahead?** Claude's order: item 1 (written into `studies\51`, no code), item 2
   (a few programs, rows for "QB64pe behaviors to review"), item 4 (a few programs with `tools\qb45\`), then
   item 3 (needs question 1 first, and a run whose size would be said first).
3. **Should QBX64 be watched at each merge into `main`?** Reading its new extension pages and `LEARNINGS.md`
   would add a step to the skill `release`, beside the review of QB64pe's new commits. Or it is read only when
   the user asks.
4. **Should §5's comparison feed the specification of `next`?** Typed `CONST` lists, TYPE literals,
   `TRY`/`CATCH` and parameter defaults are not in `studies\67`. Each would be weighed there on its merits, with
   the comparison languages of working rule 4.

## 9. The panel

The usual five roles, and two more: a **web platform engineer**, because QBooster's main lesson is about the
browser target; and an **open-source licensing reviewer**, because §7 is a question about licenses.

- **Pragmatic engineer.** The value here is cheap: a few programs for items 2 and 4, and a section of text for
  item 1. Do those. Item 3 is worth it but costs a run and needs the license ruling first. Nobody here has
  anything we should rebuild around.
- **QB64 engineer.** QBX64 matters more than the other three together. If QB64pe's community moves to it, the
  meaning of "QB64pe-compatible" moves too, and our users will ask which one we match. The answer is in
  working rule 20 already: QB64pe 4.7.0 for old programs. Say so on the website when that day comes, not
  before. Watch it at each merge (question 3: yes).
- **Compiler and languages engineer.** §5 is the useful part. Three projects arrived at enums, `DIM` with a
  value and interpolation on their own. That is a sign these are the features BASIC programmers want. The
  difference between QBX64's braces and our brackets is worth a line in `studies\67`, as is QBNex's choice of
  plain constants for enum members, where ours are always qualified. Recommends question 4: yes, as inputs,
  not as constraints.
- **Rust engineer.** QBNex's Rust runtime shows what a libqb replacement in Rust looks like: winit, cpal,
  softbuffer and wgpu. We do not need one, but if the wasm or mobile work ever wants to drop libqb on one
  platform, its crate list is a starting point to read (not copy: GPL-3.0). Agrees with "reference only" for
  GPL projects.
- **Test engineer.** Item 3 is the strongest test idea: 823 programs written by someone who knows QB64pe's
  internals, testing corners our corpus may not. But judge them only by `qb64pe.exe`'s recording. Their
  `.output` files describe QBX64, which differs from QB64pe on purpose. Item 2 gives us candidate behaviors
  for the review list cheaply. Recommends questions 1 and 2 as proposed.
- **Web platform engineer.** Item 1 is the best idea in the study. `studies\51` left the one-thread build as an
  estimate, and QBooster has built one that runs a 26,000-line game in a page. The two key points are the
  yield on input polls after a time budget, and an Asyncify list cut down to what can reach a yield. Both can
  be judged against libqb's threads in `studies\51` without writing code.
- **Licensing reviewer.** BSD-3 and MIT test programs may be copied with the notice; GPL and LGPL ones may not be
  copied into an MIT repository. The fourth tier as proposed is sound. One caution: a test program's expected
  output written by the other project is that project's work too. Taking only the `.bas` and recording
  `qb64pe.exe` ourselves avoids the question.

**The panel's recommendation:** answer question 1 with the fourth tier; do items 1, 2 and 4 now; item 3 after
question 1; watch QBX64 at each merge; feed §5 into `studies\67` as inputs.

## Sources

Read on 2026-12-21 through the GitHub API (`gh api`, `gh repo view`, `gh search repos`) unless noted.

- QBX64: [repository](https://github.com/QB64-Phoenix-Edition/qbx64), its `README.md`, `AGENTS.md`,
  `doc/LEARNINGS.md` and `doc/extensions/` (README, `enum.md`, `inline-initialization.md`, `pointers.md`,
  `procedures.md`, `metacommands.md`, `as-type-cast.md`, `arrays.md`, `constants.md`, `identifier-length.md`,
  `run-chain.md`); the file tree of `tests/compile_tests/`.
- QB64pe's contributors and latest release:
  [contributors](https://github.com/QB64-Phoenix-Edition/QB64pe/graphs/contributors), the API's
  `releases/latest` (v4.8.1, 2026-12-19).
- QBNex: [repository](https://github.com/thirawat27/QBNex), its `README.md`,
  `docs/manual/en/differences.md`, `docs/manual/en/limitations.md`, `LICENSE-EXCEPTION.txt`, and the history of
  its `LICENSE` file.
- QBooster: [repository](https://github.com/theraccoonbear/QBooster), its `README.md`, `CONTEXT.md`,
  `conformance/qb64pe-tests-passing.txt` and `conformance/sss-passing.txt`.
- LinBASIC: [repository](https://github.com/demosthenesk/LinBASIC), its `README.md`.
- [logiclrd/QBX](https://github.com/logiclrd/QBX), [Hawkynt/PB-Compiler](https://github.com/Hawkynt/PB-Compiler),
  [ngeor/rusty-basic](https://github.com/ngeor/rusty-basic), [mojontwins/qblike](https://github.com/mojontwins/qblike),
  [jichu4n/qbjc](https://github.com/jichu4n/qbjc): READMEs and metadata.
- The smaller projects of §2.5: metadata only.
- BASIC Anywhere Machine: [its site](https://sites.google.com/view/basicanywheremachine/description) and
  [Hackaday, 2023-12-07](https://hackaday.com/2023/12/07/basic-in-your-browser), through a web search.
- Emscripten on Asyncify's cost: quoted from `studies\51`, which cites
  [Emscripten: Asyncify](https://emscripten.org/docs/porting/asyncify.html).

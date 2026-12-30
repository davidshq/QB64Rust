# 50. QB64 library collections, and a better way to use libraries

Written 2026-11-15, in answer to the user's questions:
- "Is there anything in here we should consider implementing in QB64Rust?", about Steve McNeill's fork of the
  QB64-PE Libraries Pack;
- "any functionality in this library we might want to add to QB64Rust, or perhaps to a standard library?";
- "we'll want to implement a better way to do libraries than `$USELIBRARY`";
- "Take a look at these as well": Steve McNeill's QB64-Phoenix-Edition-Toolbox, grymmjack's QB64_GJ_LIB, the
  official Libraries Pack and a740g's Toolbox64.

It is a review. The user answered §7 on 2026-12-06 (`DECISIONS.md`). Modules and `IMPORT` are built (release 0.6.0,
the extension `MODULES`), and so are dependencies per project (release 0.10.0, OpenSpec change
`project-dependencies`). The study stays active for the steps of §6.4 that are left: the editor's part, a
dependency's C or C++ part, one file per library, and unused SUBs. The standard library (§4, §5 and questions 1–2)
is in `studies\52`. The bugs it found, all fixed, the answered questions and the finished steps are in
`archive\50-libraries-pack-and-standard-library-completed.md`.

**Sources.**
- **The four collections**, read through the GitHub API on 2026-11-15:
  - the Libraries Pack: `QB64-Phoenix-Edition/QB64-PE-LibrariesPack` and its fork `SteveMcNeill/QB64-PE-LibrariesPack`;
  - `a740g/Toolbox64`;
  - `grymmjack/QB64_GJ_LIB`, also cloned at its latest commit `2086607` (2026-11-14);
  - `SteveMcNeill/QB64-Phoenix-Edition-Toolbox`.
- **Our results**: the community clones at their pinned commits (`python tools\community\community.py fetch`), and
  the counts of `tests\community\pass.list` on 2026-12-27.
- **The old compiler**: its library lookup in `..\QB64pe\source\qb64pe.bas` (lines 4488–5204), and `qb64pe.exe`
  at `16f629784e` run with `-z` on the programs §3 names, one at a time on the host.
- **Other languages**: what Python, Go, Rust and JavaScript do comes from Claude's general knowledge, as in
  `studies\48`. The native parts of dependencies in §6.3 were checked on 2026-12-21: Go's in
  <https://pkg.go.dev/cmd/cgo>, Cargo's in <https://doc.rust-lang.org/cargo/reference/build-scripts.html>, and
  Python's in <https://packaging.python.org/en/latest/discussions/package-formats/>.
- **QB64_GJ_LIB's UX** (§6.3): its `README.md`, `UX/README.md` and `UX/native/build.sh`, read through the GitHub
  API on 2026-12-21 at commit `bdfb6c2`.

## 1. The Libraries Pack

The pack is an add-on of QB64pe 4.3.0 and later: a `libraries\` folder that the user drops into QB64pe's own
folder. A program uses one of its libraries with one line, `$USELIBRARY:'author/library'`. The compiler then reads
the descriptor `libraries\descriptors\author\library.ini` and includes the files it names from
`libraries\includes\author\library\`, in three places:
- `IncAtTop` before the program's first line;
- `IncAfterMain` after the main module's last line;
- `IncAtBottom` after everything else.

**Why three places.** The main module runs from its first line. So a library's main-module code that is only
reached by a jump has to come after the main program: `DATA`, error handlers and `GOSUB` routines. SUBs and
FUNCTIONs do not need the bottom place. QB64pe 4.7.0 accepts a FUNCTION before the main code, and so does
QB64Rust: a scratch program with `FUNCTION Date.Twice&` on its second line printed `twice: 42` built by both
(2026-11-15). The pack's rule that a `.bi` holds no SUBs is the pack's convention. Toolbox64 and Steve McNeill's
Toolbox both put SUBs in files included at the top.

The pack also has a browser for its libraries, `LibraryExplorer.bas`, built with InForm.

**Versions.** The official pack's latest release is v1.5.0 (2026-11-08), at commit `fd10ed46`. That is the commit
`tests\community\repos.toml` pins, so the community run already covers all of it. Steve McNeill's fork is 26
commits behind the official pack and one ahead. The commit it is ahead by adds his "Keyhit Library" (Windows only,
version 1.0 of 2026-01-15).

**Licenses.** Every one of the 26 descriptors names MIT, MIT-0 or public domain (the Unlicense). None names the GPL
or LGPL.

## 2. What QB64Rust already does with the pack

QB64Rust has everything the pack relies on: `$USELIBRARY` (the `v58` family), `$INCLUDEONCE`, `ON ERROR GOTO
_NEWHANDLER` and `_LASTHANDLER` (the `v50` family), and `$IF VERSION < 4.3.0 THEN $ERROR`.

**78 of the pack's 79 programs compile.** The one left is not a
program: `libraries\includes\a740g\Catch\Catch.bas` is the `IncAfterMain` part of a library. Compiled alone it
fails with "cannot store a string in a number variable" at line 12.

**The fork's Keyhit Library** is not worth adding to the corpus. Its example cannot compile with either compiler:
it includes `Keyboard Library.bi` with `$INCLUDE`, but that file is in another folder. The library works around key
presses that QB64pe's window (GLUT) does not report. If QB64Rust's runtime misses them too, the fix belongs in the
runtime. That has not been measured.

## 3. Three other collections

None of the three uses `$USELIBRARY`. Each is a folder of include files that a program names with `$INCLUDE`.

### 3.1 a740g's Toolbox64

- **What it is**: 73 `.bi`, `.bas` and `.h` files in 14 folders, besides `external\`, by Samuel Gomes, who also wrote the pack's QBDS and Catch.
  MIT license. Latest commit `32f2b70` (2026-10-25), which is the commit `tests\community\repos.toml` pins.
- **How it is used**: as a git submodule named `include`. A program names `'$INCLUDE:'include/DS/HashTable.bi'`
  at the top and the matching `.bas` at the bottom. Every file has an include guard.
- **What is in it** (the general-purpose parts):
  - `CLI/Args.bi`: command-line arguments by name (`Args_GetArgumentName$`, `Args_GetArgumentIndex&`);
  - `Config/Ini.bi`: INI files, a revision of Fellippe Heitor's INI Manager;
  - `Core/String.bi`: 51 string routines, including formatting of numbers and booleans;
  - `DS/HashTable.bi`: a hash map that wraps C++17's `unordered_map` through a header (`HashTable.h`);
  - `DS/MemFile.bi`, `DS/StringFile.bi`: file-like reading and writing of memory;
  - `FS/Pathname.bi`: path parts (file name, folder, extension, separators);
  - `IO/File.bi`: load and save a whole file, also from a URL (`File_LoadFromURL$`);
  - `Algo/Sort.bi`: QuickSort of string arrays;
  - `Math/Math.bi`: 65 routines (random numbers, NaN tests, clamping), and 2D vectors;
  - `Debug/Test.bi`: the test framework the pack ships as Catch.
  - Also audio (a MIDI player, an OPL3 synthesizer), graphics (fonts, a small GUI, ANSI) and GIF playback, with
    third-party C and C++ under `external\` (Catch2, RtMidi, stb, microui, nuklear, tiny-AES).
- **Our results**: 8 of its 9 programs compile, among them those with a SUB and a FUNCTION of one name in a
  `DECLARE LIBRARY` block (a bug fixed 2026-11-22, `DECISIONS.md`). The one left, `Audio/MIDIPlayer.bas`, fails
  with QB64pe too ("File ../IO/File.bas not found").
- **Five other projects of the corpus use it, each at another commit**: `vga-font-editor` at `7133ae5`,
  `spaceshooter2k` at `04f1e36`, `particle-life` at `04eeaa9`, `mplayer64` at `21e26d0` and `ansi-print-64` at
  `528e433`. A submodule is how a QB64 project pins a library today.

### 3.2 grymmjack's QB64_GJ_LIB

- **What it is**: 26 libraries in its README's table, 394 files, for QB64pe 4 and later. MIT license. Its latest commit is `2086607`
  (2026-11-14), and the author commits often.
- **How it is used**: clone it and include `_GJ_LIB.BI` at the top and `_GJ_LIB.BM` at the bottom for everything,
  or one library's `.BI` and `.BM`. `$IF` guards keep each library usable alone. Names start with `GJ_` or the
  library's name, "to not clobber anything", as its README says.
- **What is in it**, in the areas of `studies\52` §2: `ARR` (arrays of every type), `DICT` (a dictionary of `.key` and `.val`
  pairs in an array), `STRINGS` ("batteries" for finding, parsing and arrays), `DUMP` (a debug print of a value, in
  the manner of PHP's `print_r`), `CONSOLE`, `SYS`, `VECT2D`. The rest is mostly for graphics programs and
  editors: ANSI text, Aseprite and Photoshop files, color pickers, file and message dialogs, text input, a flexbox
  layout solver, GLSL shaders, pen pressure, and Steam achievements.
- **Our results**: the corpus holds it three times, at three commits. 41 of its 128 programs compile as the
  submodule of grymmjack's DRAW (`2651577`), and 58 programs as the submodule of `img2ans` (`4400d3a`).
- **As a corpus entry of its own** (`qb64_gj_lib`, at `2086607`, the commit of 2026-11-14): 42 of its 129 programs
  compile. The other 87 stop at errors that QB64pe gives too:
  - The 25 programs under `IMGADJ\` call `QB64_GJ_SAFE_FREE_IMAGE`, which "is no statement and no SUB"
    (`IMGADJ.BM` line 634; three of them run with `-z` on 2026-12-27). QB64pe stops at the same line with a syntax
    error. The programs do not include `_GJ_LIB_COMMON.BI`, which defines the SUB. All 25 compile in `img2ans`'s
    copy.
  - 5 more programs stop at the same missing SUB.
  - 47 programs under `ASEPRITE\_\` include `ASEPRITE.BI`, which is in the folder above them. QB64pe: "File
    ASEPRITE.BI not found" (`chunk_debug.bas`, `-z`).
  - 4 test programs reach `TI__is_word_sep% = TRUE` in `TEXT_INPUT\TI-INPUT.BM` line 1148, where `TRUE` is not
    declared. QB64pe: "Variable 'TRUE' (SINGLE) not defined" (`CP-TEST.BAS`, `-z`).
  - 5 programs include `_GJ_LIB.BI` by a path that is not there, and `ARR\ARR_TEMPLATE.BAS` is a template with
    `{Q}` placeholders that `ARR\generate.sh` fills in.

### 3.3 Steve McNeill's QB64-Phoenix-Edition-Toolbox

- **What it is**: four libraries in single files, `Date Library.QLB`, `Draw Library.QLB`, `Input Devices.QLB` and
  `Keyboard Library.QLB`, with one Markdown page per routine. Its last commit is `ccf06a7` (2026-02-03). GitHub
  shows no license, but `Documentation\LICENSE.md` is MIT (2023, SteveMcNeill).
- **`.QLB` here is BASIC source**, not QuickBASIC's compiled Quick Library. Each file starts with
  `$INCLUDEONCE` and holds only SUBs and FUNCTIONs, and a program includes it at the top with `$INCLUDE`.
- **Its names look like namespaces**: `Date.Day$`, `Date.ToUniDate$`, `Draw.Circle.Fill`, `Draw.Line.Thick`. QB64
  allows a `.` inside a name, so `Date.` is a prefix, not a namespace, but it reads like one.
- **What is in it**: date parts, formatting and Unix timestamps; filled and thick shapes (circles, ellipses,
  rounded rectangles, triangles, quads); mouse buttons and joysticks; extended keyboard input. An older part lists
  `$LET` tags (`INCLUDE_ALL`, `INCLUDE_CONVERT_BASE64`, `INCLUDE_TIMESTAMP` and others) that turn single routines on,
  so that a program carries only what it uses.
- **Our results** (`qb64-phoenix-edition-toolbox`, added 2026-11-16, §7 question 5): 9 of its 37 programs compile,
  among them the demos of the Date, Draw and Input Devices libraries and the four programs of `Archives\BAS code`.
  The other 28 include files that are not in the repository: 24 old samples name `..\Library Files\Toolbox.BI`, and
  others `..\Sound.BI`, `Keyboard Library.Lib`, `..\Draw Library.BM` or `..\Screen Library.BM`. QB64pe fails the
  same way ("File ..\Draw Library.BM not found", `Draw Library Demo.bas`, `-z`). QB64Rust reports the first call of
  a missing SUB (`Draw.Circle.Fill`, line 5) where QB64pe reports the missing file (line 35); both reject it.

## 4 and 5. The standard library

In `studies\52` §2 and §3.

## 6. A better way to use libraries than `$USELIBRARY`

### 6.1 How QB64 code shares libraries today

The four collections show four ways, none of them good:
- **`$USELIBRARY`** (the pack): libraries dropped into the compiler's own folder.
- **A git submodule** (Toolbox64): pinned per project, but each user needs git's submodule commands.
- **"Clone it and point at it"** (QB64_GJ_LIB): an `$INCLUDE` path to wherever the user put it. Nothing pins the
  version.
- **Copy the file** (Steve McNeill's Toolbox): one `.QLB` per library beside the program.

And three conventions stand in for what the language lacks:
- **Prefixes in place of namespaces**: `SampleLib_`, `GJ_`, `HashTable_`, `Date.`.
- **A `__` prefix in place of private names**: Toolbox64's `__Args_ExtractName$` and `__Ini_Commit` are meant
  for the library alone.
- **`$LET` tags or include guards in place of leaving unused code out**: Steve McNeill's `INCLUDE_TIMESTAMP` and
  the guards of Toolbox64 and QB64_GJ_LIB.

### 6.2 What is wrong with `$USELIBRARY`

These hold for `$USELIBRARY` alone, as QB64pe has it. A `[dependencies]` table solves the first three (§6.3), and
a library written as a module has neither the three-file rule nor the one global namespace.

- **One place for every library: the compiler's own folder.** A project cannot have libraries of its own, two
  projects cannot use two versions of a library, and an update of the pack overwrites what a user dropped in. The
  pack's README says as much and advises against adding other libraries.
- **No fetching, pinning or lock.** A library is installed by copying folders by hand. Nothing records which version
  a program was built with.
- **Only the pack's layout.** Toolbox64, QB64_GJ_LIB and Steve McNeill's Toolbox have no descriptors, so
  `$USELIBRARY` cannot use them.
- **A library is up to three files, by the pack's rules.** The author must put declarations, main-module code and
  SUBs in separate files (`samplelib.bi`, `.bas`, `.bm`), and the comments of `SampleLib` spell out what may go
  where. §1 shows that SUBs could go at the top; only the main-module part needs a place of its own.
- **One global namespace.** Every name a library declares is the program's too, so libraries prefix everything
  (§6.1). The pack keeps `CheckAll.bas` only to find clashes between its own libraries.
- **A library named twice is included twice** unless its files start with `$INCLUDEONCE` (`SOMEDAY.md`, group
  `uselibrary`, `v58_u04`, `u05`).
- **The version check is by hand.** Every file of the pack repeats `$IF VERSION < 4.3.0 THEN $ERROR`.
- **The descriptor is loosely read.** The `v58` family measured its quirks: `$USELIBRARYX` is accepted, a word after
  the name is taken, and a missing value includes nothing without an error.
- **No documentation link for the editor.** Each descriptor names a document (`FullDocs`), but nothing in the
  editor shows it; LibraryExplorer is a separate program.

### 6.3 What a better way needs

**Built:**

- **`$USELIBRARY` and `$INCLUDE` keep working exactly as in QB64pe.** A program QB64pe 4.7.0 accepts behaves the same
  (`DECISIONS.md` 2026-11-11). Beside them, `IMPORT` names a module, behind the extension `MODULES` (user,
  `DECISIONS.md` 2026-12-06).
- **Libraries per project, declared and pinned**, in a `[dependencies]` table of `qb64rust.toml`, with a lock file and
  `qb64rust fetch` (`MANUAL.md`, "Dependencies"; spec `compiler/dependencies`). It replaces the submodule (Toolbox64)
  and the unpinned clone (QB64_GJ_LIB). A dependency is a folder of include files, a library root in the pack's
  layout, or a folder of modules. That covers the layouts of all four collections of §1 and §3, but not a C or C++
  part. A dependency can also replace a standard module (`studies\52` §3).
- **Private names and namespaces**: a module file's names are hidden unless its `EXPORT` list names them, and the
  program writes them `Module.Name` (`openspec\specs\language\modules\spec.md`). Library authors need no prefix and
  no `__`.

What is not covered: a dependency's own `[dependencies]` are not read, its git submodules are not followed, and there
are no version ranges (the change's design, "Non-Goals").

**Not built:**

- **A dependency with a C or C++ part.** The case is QB64_GJ_LIB's forms library UX, added on 2026-12-14
  (read on 2026-12-21 at commit `bdfb6c2`, not built). Its C++ part is RmlUi 6.3 and UX's own nine files,
  about 200 files that each user builds once per checkout with `UX/native/build.sh`, 20 to 40 seconds on a
  fast PC. The script also writes `native/ux_link.bi`, a `DECLARE LIBRARY` with the archive's absolute path.
  Its comment gives the reason: QB64pe looks for the archive by a path from its own folder only. QB64Rust does
  the same: "by the path written from the compiler's folder, `./` meaning the source's folder" (the reference
  page `declare-library`). So UX breaks when its folder moves, and QB64_GJ_LIB leaves it out of the unified
  include unless a program sets `$LET GJ_LIB_UX = TRUE`. The design needs two things for it:
  - **A library file (`.a`, `.dll`, `.so`) that a dependency's `DECLARE LIBRARY` names is looked for in the
    dependency's folder**, as a header already is in the folder of the file that holds the block
    (`verification\v58_u27_header_beside`).
  - **`qb64rust` builds the native part itself**, with the C++ toolchain it already has, and keeps the
    objects for each platform and toolchain. Three models: Go compiles the `.c` and `.cpp` files in a
    package's folder when the package imports `"C"`, with flags from `#cgo` lines and no script (the `cgo`
    documentation). Cargo runs the package's `build.rs` before building it, usually with the `cc` crate to
    compile the C (the Cargo Book). Python ships a prebuilt wheel for each platform, and pip compiles the
    source distribution when no wheel fits. I recommend Go's model, with the sources and flags listed in the
    dependency's manifest: a build script is code that runs at fetch time and must be written for three
    systems.

  The databases of `studies\71` §7 need this too: SQLite is C code.
- **Optional, behind the extensions switch: one file per library.** A module is one file already. This is for a
  library that a program includes. The compiler already reads the whole program,
  so it could place a single library file's parts itself: everything at the top except main-module code reached by
  a jump, which goes after the main module. Library authors would no longer split files by the pack's rules.
- **Optional: unused SUBs left out of the build.** The lint `unused-procedure` already finds them. Leaving them out
  of the C++ would make Steve McNeill's `$LET` tags unnecessary and shorten builds of large libraries such as
  QB64_GJ_LIB. The linker leaves out only the parts of libqb that a program does not reach. The program's own C++
  is not compiled for that (`DECISIONS.md` 2026-12-23).
- **The editor knows libraries.** The language server reads a dependency's files as a build does, and reports one
  that is not fetched. Left are completion of `$USELIBRARY:'…'` names and of dependency paths, hover showing a
  library's `ShortDesc` and `FullDocs`, and a command to add a dependency: the work of LibraryExplorer, inside VS
  Code. Completion after `IMPORT` offers the modules of the document's and the project's folders only, not those of
  the dependencies nor `Text` (`import_items` in `crates\lsp\src\completion.rs`).
- **A version check the compiler makes.** A descriptor or manifest key for the lowest compiler version, checked
  once, instead of `$IF VERSION` in every file.

### 6.4 The order to build it in

The steps keep their numbers, since other documents name them.

1. **`[dependencies]`, the lock file and `qb64rust fetch`**: built (§6.3).
2. **The editor's part**: completion, hover and an "add library" command. A dependency's C or C++ part is a change of
   its own, in either order with this one.
3. **One file per library**, behind the extensions switch, and unused SUBs left out.
4. **Private names**: built as modules, behind the extension `MODULES`.

## 7. Questions for the user

No question is open. Questions 1 and 2 went to `studies\52` §4. The answered questions 3 to 5 are in the archive
file, and what they decided is built (§3.2, §3.3, §6.3).

## 8. The panel's view

The panel's advice of 2026-11-15 that is carried out is in the archive file. What still applies:

- **Test engineer:** QB64pe is no oracle for the new parts, so each needs expected outputs written by hand. The
  pack's 78 programs that compile, and the Toolbox64 projects of the corpus, are a ready regression test for the
  dependency mechanism: build them with their libraries as dependencies instead of submodules and include roots.
  This is not done. The mechanism's tests use small libraries of their own
  (`crates\driver\tests\it\dependencies.rs`).
- **A package-manager engineer**, added because §6 designs one: add version ranges only when there is a registry to
  resolve them.

**Recommendation:** propose §6.4 step 2, the editor's part, as the next OpenSpec change in this area. The standard
library's recommendation is in `studies\52` §5.

# 52. A standard library for QB64Rust

Written 2026-11-16, split out of `studies\50` at the user's request ("lets break it out as a separate doc"). It
answers the user's question of 2026-11-15: "any functionality in this library we might want to add to QB64Rust, or
perhaps to a standard library? Most modern languages have standard libraries right?"

It lists what QB64 programs need and the language does not give them (§2), and the ways to provide it (§3).
`studies\50` keeps the four library collections themselves (§1–§3 there) and the better way to use libraries
(§6 there). It is a review. The user answered §4 on 2026-12-06
(`DECISIONS.md`): the standard library is a set of modules shipped with the compiler and written fresh, so it
does not compile with QB64pe, and process capture is a module's function. Others' libraries are fetched as a
project's dependencies only. It stays active until the library is begun. Its first module, `Text`, and the way
a program finds a standard module (after the project's own folders) are planned in the OpenSpec change
`utf8-strings` (`DECISIONS.md` 2026-12-09).

**Sources.**
- **The four collections**, as `studies\50` §1–§3 describes them: the QB64-PE Libraries Pack, a740g's Toolbox64,
  grymmjack's QB64_GJ_LIB and Steve McNeill's QB64-Phoenix-Edition-Toolbox. All four are in the community corpus
  (`tests\community\repos.toml`).
- **QB64Rust's words**: the language reference (`docs\reference\`).
- **Other languages**: what Python, Go and Rust ship (§2) was checked on 2026-11-16 in their documentation
  (`CLAUDE.md` working rule 17): Python's [library index](https://docs.python.org/3/library/index.html) and
  [built-in types](https://docs.python.org/3/library/stdtypes.html), Go's
  [standard packages](https://pkg.go.dev/std), Rust's [`std`](https://doc.rust-lang.org/std/index.html) (no JSON
  module, and `std::time` has no calendar dates), [`serde_json`](https://docs.rs/serde_json/latest/serde_json/)
  and [`chrono`](https://docs.rs/chrono/latest/chrono/).

## 1. Why a standard library

Most modern languages ship more than the language: a standard library of modules for common work. QB64's
equivalent is its several hundred built-in words. They are strong on graphics, sound and files, and have the gaps
§2 marks. Three authors of the four collections wrote INI files, maps and string helpers separately, which shows
the same gaps.

## 2. What is missing, and where people get it today

| Need | Where it is today | Does QB64Rust have it? | Verdict |
|---|---|---|---|
| Run a command and capture its stdout, stderr and exit code | Pack: SpriggsySpriggs/PipeCom (Windows and POSIX) | No. `SHELL` cannot capture output, and on Windows it opens a console window (`CLAUDE.md` working rule 6 has the cost of that) | **Standard** |
| Lists, maps, sets, queues, stacks | Pack: a740g/QBDS. Toolbox64: `DS/HashTable` (over C++ `unordered_map`). GJ_LIB: `ARR`, `DICT` | Lists and maps, yes: `LIST OF` and `MAP OF`, behind the extension `COLLECTIONS`. No sets, queues or stacks | **Standard**, as a language feature; lists and maps built |
| JSON parse and write | Pack: MattKilgore/QB64pe-Json | No | **Standard** |
| Dates and times: parts, formatting, timestamps | Pack: RhoSigma/QB-Time (`strftime`). Steve's Toolbox: Date Library | `DATE$`, `TIME$` and `TIMER` only | **Standard** |
| Formatting numbers and text | Pack: RhoSigma/QB-StdIo (`printf`). Toolbox64: `Core/String` | `PRINT USING`. `studies\48` §4.2 plans string interpolation | **Standard**, as formatting |
| String helpers: split, join, find, replace, trim | GJ_LIB: `STRINGS`. Toolbox64: `Core/String` | Partly: `INSTR`, `MID$`, `_TRIM$` | **Standard** |
| Command-line arguments by name | Toolbox64: `CLI/Args` | `COMMAND$` and `_COMMANDCOUNT`, with no option parsing | **Standard** |
| File paths: name, folder, extension | Toolbox64: `FS/Pathname` | No | **Standard** |
| Read or write a whole file at once | Toolbox64: `IO/File` | No | **Standard** |
| Sorting | Toolbox64: `Algo/Sort` | Partly: `list.Sort` on a list of numbers, strings or enum values (`COLLECTIONS`); nothing for arrays | **Standard** |
| SHA-256 | Pack: RhoSigma/Sha2-Hash | `_MD5$`, `_CRC32` and `_ADLER32`, but no SHA | **Standard** |
| INI files | Pack: FellippeHeitor/IniManager. Toolbox64: `Config/Ini` | No | **Standard**, maybe |
| A debug print of any value | GJ_LIB: `DUMP` | The debugger (M5), not a print | Maybe |
| UTF-8 and code pages | Pack: RhoSigma/Charsets | Partly: `_UPRINTSTRING` and `_UCHARPOS` | Maybe, with `studies\48` §4.3's UTF-8 helpers |
| Tests | Pack: a740g/Catch. Toolbox64: `Debug/Test` | Yes: `qb64rust test` and `qbtest.bi` (change `basic-unit-tests`) | Covered |
| C `va_list` for C's `printf` family | Pack: RhoSigma/QB-StdArg, the base of QB-StdIo and QB-Time | Not needed if formatting is built in | Not by itself |
| Filled and thick shapes | Steve's Toolbox: Draw Library | `LINE`, `CIRCLE`, `PAINT` | Too specialized |
| Dialogs, menus, widgets, layout | Pack: TerryRitchie/MenuLib. GJ_LIB: `FILE_DIALOG`, `MSG_BOX`, `TEXT_INPUT`, `LAYOUT`. Toolbox64: `Graphics/GUI` | No | Too specialized |
| Image and media formats, effects | Pack: Imageprocess, AnimManager, the Tony3068 video libraries. GJ_LIB: Aseprite, PSD, `IMGADJ`. Toolbox64: MIDI, OPL3, GIF | Partly: `_LOADIMAGE`, `_SNDOPEN` | Too specialized |
| Platforms: Steam, pen pressure | GJ_LIB: `STEAM`, `PRESSURE_DEVICE` | No | Too specialized |

**What other languages ship** (checked, see the sources). Python has `subprocess`, `json`, `datetime`,
`hashlib`, `configparser`, `argparse`, `pathlib` and built-in lists and dicts. Go has `os/exec`, `encoding/json`,
`time`, `flag`, `path/filepath`, `sort` and `crypto/sha256`. Rust ships its collections, `std::process` and
`std::path`, and leaves JSON and dates to packages such as `serde_json` and `chrono`.

## 3. Three ways to provide a standard library

1. **Built-in words, behind the extensions switch** (`DECISIONS.md` 2026-11-11). This suits what needs runtime
   code: capturing a process's output, lists and maps. It costs runtime C++, a reference page and tests with
   expected outputs written by hand, since QB64pe has no such words to measure.
2. **A library of our own, written in BASIC**, installed beside the compiler under a reserved author name, for
   instance `$USELIBRARY:'qb64rust/json'`. This suits JSON, INI files, dates, strings, paths, arguments and
   sorting. Written to compile with QB64pe 4.7.0 too, a program that uses it stays portable. It is shipped with
   each release, so its version always matches the compiler's.
3. **Ship or fetch others' libraries.** `SOMEDAY.md` has a row for the extension to download a pinned release of
   the pack. All four collections are MIT, MIT-0 or public domain (Toolbox64's `external\` folder holds third-party
   code under its own licenses). `CLAUDE.md` working rule 3 names none of them, so taking other authors' code in
   is the user's call.

These can be combined: option 1 for lists, maps and process capture; option 2 for the rest; option 3 for what
others have and we do not write. Option 3 would use the dependencies per project of `studies\50` §6.

**The form chosen** (user, `DECISIONS.md` 2026-12-06):
- The standard library is a set of modules (`IMPORT`, the extension `MODULES`), shipped with the compiler. It is
  option 2 in module form, and it need not compile with QB64pe.
- Process capture is a function of one of these modules, not a built-in word.
- Lists and maps are the one part built into the language, as the extension `COLLECTIONS`.
- Everything in it is written fresh here. Others' libraries are not shipped in a release or adapted into it.
  They are fetched only when a project's `[dependencies]` names them (`studies\50` §6.4 step 1).

## 4. Questions for the user

None is open. The two questions are in `archive\52-standard-library-completed.md`; their answers are §3's form
chosen.

## 5. The panel's view

- **Pragmatic engineer:** start with process capture. It is the gap people hit first, and it changes no syntax.
- **QB64 engineer:** our own BASIC library should compile with QB64pe too.
- **Compiler/languages engineer:** lists and maps belong in the language, where the checker knows their element
  types (`studies\48`).
- **Rust engineer:** Toolbox64's `HashTable` shows the shape of built-in maps: a thin layer over C++'s
  `unordered_map`.
- **Test engineer:** QB64pe is no oracle for the new parts, so each needs expected outputs written by hand.
- **A newcomer from Python or JavaScript**, added because a standard library is mostly for them: JSON, maps,
  string helpers and process capture are what they look for in the first week.

**Recommendation:** add one `SOMEDAY.md` row for each standard item of §2, as a module of the standard library,
process capture first.

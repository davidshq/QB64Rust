# 52. A standard library for QB64Rust

Written 2026-11-16, split out of `studies\50` at the user's request ("lets break it out as a separate doc"). It
answers the user's question of 2026-11-15: "any functionality in this library we might want to add to QB64Rust, or
perhaps to a standard library? Most modern languages have standard libraries right?"

It lists what QB64 programs need and the language does not give them (§2), and the ways to provide it (§3).
`studies\50` keeps the four library collections themselves (§1–§3 there) and the better way to use libraries
(§6 there). It is a review. The user answered §4 on 2026-12-06
(`DECISIONS.md`): the standard library is a set of modules shipped with the compiler and written fresh, so it
does not compile with QB64pe, and process capture is a module's function. Others' libraries are fetched as a
project's dependencies only. Its first module, `Text`, is built (`docs\reference\chapters\text-module.md`): it
counts, cuts and converts a string's characters. A program finds a standard module after the project's own
folders. The modules for §2's other needs are not begun. `studies\68` compares the standard libraries of all the
languages we look at, and its §6 gives the order to build ours in (user, `DECISIONS.md` 2026-12-17).

**Sources.**
- **The four collections**, as `studies\50` §1–§3 describes them: the QB64-PE Libraries Pack, a740g's Toolbox64,
  grymmjack's QB64_GJ_LIB and Steve McNeill's QB64-Phoenix-Edition-Toolbox. All four are in the community corpus
  (`tests\community\repos.toml`).
- **QB64Rust's words**: the language reference (`docs\reference\`).
- **Other languages**: what Python, Go and Rust ship (§2) was checked on 2026-11-16 in their documentation
  (`AGENTS.md` working rule 17): Python's [library index](https://docs.python.org/3/library/index.html) and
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
| Run a command and capture its stdout, stderr and exit code | Pack: SpriggsySpriggs/PipeCom (Windows and POSIX) | No. `SHELL` cannot capture output, and on Windows it opens a console window (`AGENTS.md` working rule 6 has the cost of that) | **Standard** |
| Lists, maps, sets, queues, stacks | Pack: a740g/QBDS. Toolbox64: `DS/HashTable` (over C++ `unordered_map`). GJ_LIB: `ARR`, `DICT` | Lists and maps, yes: `LIST OF` and `MAP OF`, behind the extension `COLLECTIONS`. No sets, queues or stacks | **Standard**, as a language feature; lists and maps built |
| JSON parse and write | Pack: MattKilgore/QB64pe-Json | No | **Standard** |
| Dates and times: parts, formatting, timestamps | Pack: RhoSigma/QB-Time (`strftime`). Steve's Toolbox: Date Library | `DATE$`, `TIME$` and `TIMER` only | **Standard** |
| Formatting numbers and text | Pack: RhoSigma/QB-StdIo (`printf`). Toolbox64: `Core/String` | Partly: `PRINT USING`, and string interpolation (`$"{n} items"`, the extension `INTERPOLATION`) | **Standard**, as formatting |
| String helpers: split, join, find, replace, trim | GJ_LIB: `STRINGS`. Toolbox64: `Core/String` | Partly: `INSTR`, `MID$`, `_TRIM$` | **Standard** |
| Command-line arguments by name | Toolbox64: `CLI/Args` | `COMMAND$` and `_COMMANDCOUNT`, with no option parsing | **Standard** |
| File paths: name, folder, extension | Toolbox64: `FS/Pathname` | No | **Standard** |
| Read or write a whole file at once | Toolbox64: `IO/File` | Yes: `_READFILE$` and `_WRITEFILE` | Covered |
| Sorting | Toolbox64: `Algo/Sort` | Partly: `list.Sort` on a list of numbers, strings or enum values (`COLLECTIONS`); nothing for arrays | **Standard** |
| SHA-256 | Pack: RhoSigma/Sha2-Hash | `_MD5$`, `_CRC32` and `_ADLER32`, but no SHA | **Standard** |
| Regular expressions | None of the four collections was searched for them | No | **Standard** (user, 2026-12-17), as our own engine in BASIC |
| INI files | Pack: FellippeHeitor/IniManager. Toolbox64: `Config/Ini` | No | **Standard**, maybe |
| A debug print of any value | GJ_LIB: `DUMP` | The debugger (M5), not a print | Maybe |
| UTF-8 and code pages | Pack: RhoSigma/Charsets | Yes for UTF-8: UTF-8 strings (`$STRINGS:UTF8`) and the module `Text`. Code pages other than 437: no | UTF-8 covered; code pages maybe |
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
   code under its own licenses). `AGENTS.md` working rule 3 names none of them, so taking other authors' code in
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
- It holds small things that many programs need. What is large, hard to keep secure, or built on other people's
  code is a package that a project adds through `[dependencies]`: an HTTP server and SQLite, someday (user,
  `DECISIONS.md` 2026-12-17).

**How it is kept and updated** (user, `DECISIONS.md` 2026-12-17). The modules ship together and have versions of
their own:
- There is one module per subject. Each has its own folder, version, tests and changelog, all in this repo.
- Every compiler release embeds a tested set of them, so `IMPORT` works offline with nothing to install.
- Once `[dependencies]` is built, a project can pin a newer version of one module without a new compiler. Each
  module states the oldest compiler it works with.
- A module is plain BASIC where possible. Its C++ helper, such as `text_rt.h`, is part of the compiler, so a change
  that needs a new helper waits for a compiler release.
- A change to one module is tested with its own tests and the programs that import it. What is supported is the
  shipped set, and a newer module on the current compiler, not every combination.

Today `Text` is one file, `crates\builtins\src\text.bas`, with no version of its own.

Other languages do it in three ways. Go's main library is tied to its release, with
[`golang.org/x`](https://go.dev/wiki/X-Repositories) kept outside it under looser promises. Deno's
[`@std`](https://deno.com/blog/std-on-jsr) is separate packages, each with its own version. Ruby ships its
[default gems](https://docs.ruby-lang.org/en/master/standard_library_md.html) and lets each be updated alone, which
is the closest to ours.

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

**Recommendation:** process capture first. The order and the rows are in `docs\todo\someday\language.md`, group
`library`.

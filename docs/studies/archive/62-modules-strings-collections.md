# 62. Modules, Unicode strings and collections: one design

Written 2026-12-04, at the user's request ("write joint study"). It is the study that the `SOMEDAY.md` row of
2026-11-29 asked for: one design for modules, Unicode strings and collections before any of the three is
built. It changes no code. Its last step, the keyboard, a Windows console's code page and UTF-8 strings in the
`next` edition, is built as the OpenSpec change `utf8-input`; the study moves to the archive with that change.

Modules (the extension `MODULES`) and lists and maps (`COLLECTIONS`) are built. Their designs, sections 8 and
10 (answered by the user on 2026-12-06), and the panel's view are in
`archive\62-modules-strings-collections-completed.md`. What stays here is the design of Unicode strings and
the parts it shares with the other two.

**Decided** (user, 2026-12-06, `DECISIONS.md`): every recommendation below that section 10 asked about. A list
and a map are values (5.1). Strings stay one type of bytes, with UTF-8 literals and character functions (5.2).
A program has one encoding at run time, chosen in the settings file or the main file, with code page 437 as
the default (5.2). New functions go into standard modules, and only what needs syntax becomes a word (5.5).
The order is that of section 7. Stage 1 of strings is built, as the OpenSpec change `utf8-strings`, whose eight
open points the user settled on 2026-12-09 (`DECISIONS.md`): they decide the warning at `CHR$` and invalid UTF-8
of 5.2, and replace the feature `UTF8` of section 6. Its build added two more of the user's rulings (5.2). Stages
2 and 3 are built as one OpenSpec change, `utf8-screen`, with the user's rulings of 2026-12-09 on what each
screen does with a character it cannot hold (5.2).

**What is decided, and by whom.** Section 1 lists the user's rulings this study builds on, and the paragraph
above those on its own design. Everything else here is Claude's proposal. A sentence that says "recommended" is not a decision.

**Sources.** The project's state comes from the files each section names. What other languages do comes from
their own documentation, listed in section 11. Those pages were read through search extracts, not in full.

**Limits.**
- The compiler's `sema` crate was not read for this study. Claims about how much work a part is are
  estimates, not measurements.
- libqb's screen and console code was not read for this study. The OpenSpec change `utf8-screen` read the
  screen's (its design, "Context"). Section 9 lists what must be read or measured before each OpenSpec change.
- No program was written or run for this study, except the family `verification\v83` of the same day.

## Summary

- **One rule joins the three: everything is a value.** A string, a record, a list and a map are all copied
  when assigned, and none can be null. BASIC already works this way for strings and records. So a module can
  export a function that returns a list of strings, and nobody has to ask who owns it.
- **Strings stay one type, made of bytes.** A program that chooses UTF-8 strings stores its literals as UTF-8.
  `LEN`, `MID$` and `ASC` keep counting bytes in every file. Characters are reached by new functions and by
  `FOR EACH`. This is Go's model. A second string type is Python 3's model, and it cost Python twelve years.
- **A program has one text encoding at run time,** code page 437 or UTF-8, chosen for the whole program.
  The screen is shared by every file, so it cannot be chosen per file.
- **Lists and maps are two built-in types** with a declared element type: `LIST OF STRING`,
  `MAP OF STRING TO LONG`. A map keeps the order its keys were added in, so a program's output is the same
  on every run.
- **A module is one file.** It starts with `MODULE Words`, lists what it offers with `EXPORT`, and hides the
  rest. Another file writes `IMPORT Words` and then `Words.Tidy`. The form follows QBJS, which the same
  community already uses.
- **New functions go into modules, not into reserved words,** once modules exist. A `Text` module can hold
  the Unicode helpers. Only what needs syntax becomes a word of the language.
- **Build order:** modules, then lists and maps, then strings in three stages, then the keyboard, the console
  and the `next` edition. All are built. String interpolation does not depend on any of them.

## 1. What is already decided

| Date | Ruling (user) | Where |
|---|---|---|
| 2026-11-11 | Compatibility with QB64pe 4.7.0 is kept, and the language may move beyond it | `DECISIONS.md` |
| 2026-11-11 | A language extension goes behind a switch | `DECISIONS.md` |
| 2026-11-11 | Aims: every kind of BASIC user, the 20 most used languages, and code an AI agent writes that a person can still read and check | `..\language-history\QUESTIONS.md`, answers 1 and 6 |
| 2026-11-11 | When simplicity and efficiency conflict, simplicity wins. "I'd rather the code be more verbose but clear" | `..\language-history\LESSONS.md` |
| 2026-11-18 | The switch is per file, one name per feature, with groups. New keywords are plain words | `DECISIONS.md`; spec `compiler/extensions` |
| 2026-11-29 | One design study for modules, Unicode strings and collections, kept as a row | `SOMEDAY.md` |
| 2026-12-04 | Modules are real syntax behind the switch. The comment-and-dotted-name form is not built | `DECISIONS.md` |
| 2026-12-04 | Writing a module out as plain QB64 is a someday row | `DECISIONS.md`, `SOMEDAY.md` |
| 2026-12-04 | A module file always requires its variables to be declared | `DECISIONS.md` |

## 2. What exists today

**Names.**
- A program has one space of names. `$INCLUDE` pastes a file's text in, so every SUB, FUNCTION, `CONST`,
  `TYPE` and shared variable of a library is the program's too.
- Libraries put a prefix on each name (`INI_`, `GJ_`), and a `__` prefix on names meant to be private
  (`studies\50` §6.1).
- A dot is legal inside a name. `Words.Tidy` is one name, unless a record variable `Words` is visible, and
  then it is a field access. `verification\v83` measured what goes wrong when both exist.
- Under the extension `MODULES`, a module file hides every name its `EXPORT` list does not name, and another
  file reaches the rest as `Words.Tidy` after `IMPORT Words` (spec `language/modules`).

**Strings.**
- A string is a length and a run of bytes: `struct qbs` in `libqb\internal\c\libqb\include\qbs.h`, with
  `chr` and `len`.
- The screen draws each byte as its code page 437 character.
- A source file declared `'$ENCODING:UTF8` may hold `é` or `╔`. The compiler stores each as its code page 437
  byte, so `LEN("─")` is 1. A character outside code page 437, such as `日`, is a compile error (spec
  `compiler/source-encoding`).
- `_UPRINTSTRING` already draws UTF-8, UTF-16 or UTF-32 text at a pixel position, on a graphics image only.
  On a text image it raises error 5 (`docs\reference\entries\_uprintstring.md`).
- Strings also hold binary data: `MKI$`, `GET` and `PUT`, `_MEM`. Old programs depend on `LEN` and `MID$`
  counting bytes.

**Values.**
- A string is a value. `b$ = a$` copies it.
- A record is a value. `q = p` copies every member (`docs\reference\entries\type.md`).
- A `TYPE` member may be a number, a `STRING` of any length, a `STRING * n`, an earlier user type, or an
  array with constant bounds. Below `$UNSTABLE:TYPEFIELDS` a member array may be `_DYNAMIC` and resized.
- A list and a map (extension `COLLECTIONS`) are values: `b = a` copies every item (spec
  `language/collections`).
- An array is not a value. It cannot be assigned as a whole, and a FUNCTION cannot return one.
- A FUNCTION's result type comes from its name's suffix or the default type. Under `COLLECTIONS` it may be
  written with `AS`, for any type a variable may have, a record or a list among them.
- A variable passed to a SUB is passed by reference.
- Nothing can be null, and no value is reached through a reference the program holds. Image and sound
  handles are numbers the program must free itself.

**The switch.**
- A file turns a feature on with `$EXTENSIONS:ENUM` before its first statement. A project sets defaults in
  the `[extensions]` table of `qb64rust.toml`. The group `QB64RUST` holds every extension of ours, and a
  project made by `qb64rust init` has it on.
- A file's setting does not pass to the files it includes. What a file declares with a feature on can be
  used from every file. A new form needs the feature in the file that writes it.
- The features built are `ENUM`, `MODULES`, `COLLECTIONS` and `CALLPARENS`. `edition = "next"` turns them all
  on. `FOR EACH` loops over an enum's members, a list's items and a map's keys.

**Tests without QB64pe.** The `ENUM` change's design (D12) set the pattern. QB64pe records each program
once, as rejected. Our output is reviewed by hand and kept in `tests\verification\diverged\`. Every refusal
has a front-end program with a snapshot, and each accepted form has a twin that shows the error with the
feature off.

## 3. Why the three are one design

Each of these questions belongs to more than one of the three features.

1. **What may cross a module's edge?** A useful module exports `Split`, which takes a string and gives back
   several. Today a FUNCTION can return neither an array nor a record. So modules need a result type that
   holds many values, which is a list.
2. **Who owns a list?** If two variables can name the same list, a module that returns one shares it with
   its caller. The runtime has no garbage collector. The answer decides what a module's interface means.
3. **What is in a string that a module returns?** If one file's strings are code page 437 and another's are
   UTF-8, a string that crosses the edge is read wrongly on the other side.
4. **What does the dot mean?** `Words.Tidy` is a module's function, `p.x` a record's field, `Hue.Red` an
   enum's member. A list needs `names.Count` or a word for it. One rule must order them.
5. **What does `FOR EACH` loop over?** Enum members today. A list's items, a map's keys and a string's
   characters are the same statement.
6. **Is a new function a word or a module's member?** Every reserved word can clash with a name in someone's
   program. Once modules exist, a helper can live in a module and reserve nothing.

Built one at a time, each feature would answer these for itself, and the second one built would have to
fit the first one's answer.

## 4. What other languages do

Each row was checked in the source named in section 11.

**Strings**

| Language | What a string is | Length and indexing |
|---|---|---|
| Go | A read-only run of bytes, UTF-8 by convention | Indexing gives bytes. Characters come from decoding [G1] |
| Rust | UTF-8 bytes | `s[0]` is a compile error. Bytes, scalar values and grapheme clusters are three separate views [R1] |
| Python 3 | A sequence of code points, with a separate `bytes` type | By code point. Text and bytes are converted with `encode` and `decode` [P1] |
| JavaScript | UTF-16 code units | `length` counts code units, so one emoji can be 2 [J1] |
| Swift | A collection of characters, each a grapheme cluster | Not indexed by an integer [S1] |
| VB.NET | 16-bit code points | One position per 16-bit unit. A character outside that range takes two [V1] |
| FreeBASIC | Three types: `String` and `ZString` of bytes, `WString` of wide characters | `WString` is UCS-2 on Windows and depends on the platform's C library [F1] |

Two families show. Go and Rust keep bytes and add views. Python, JavaScript, Swift and VB.NET define the
string as characters of some kind. Python moved from the first family to the second in version 3, and
`..\language-history\chapters\12-how-languages-change-without-breaking.md` records the cost: text strings
"became Unicode, with a separate type for bytes", and the move took from 2008 to 2020.

**Collections**

| Language | Lists and maps | Copying | Map order |
|---|---|---|---|
| Swift | `Array`, `Dictionary`, in the standard library | Values. A copy is made only when one side changes it [S2] | Not checked |
| Go | Slices and maps, built into the language | A map is a reference. Slices share one underlying array [G2] | Not specified, and the runtime makes it random [G3] |
| Python | `list` and `dict`, built in | Not checked | Insertion order, guaranteed since 3.7 [P2] |

**Modules**

| Language | A module is | Hidden unless | Names from another module |
|---|---|---|---|
| Python | A file. Its code runs once, at the first import [P3] | Not checked | Not checked |
| Rust | A `mod` block or file | Marked `pub`. Everything is private by default [R2] | By path, or brought in with `use` [R2] |
| Go | A package | The name starts with an upper-case letter [G4] | Written with the package's name [G4] |
| VB.NET | A `Module` block | Variables and constants are private by default, the rest public [V2] | Qualified with the module's name from outside, unless `Imports` names the module [V2] |
| QBJS | A file. `Export a, b` lists what it offers | Named in `Export` | `Import FS From "lib/io/fs.bas"`, then written with a dot |

The QBJS row comes from our fork's own sources: `..\qbjs\tools\qb2js.bas` lines 1 to 4, and
`..\qbjs\lib\io\fs.bas` lines 4 and 5. True BASIC, FreeBASIC and PureBasic are in
`..\basic-renaissance\07-modules.md` §3.

## 5. The design

### 5.1 The joining rule: everything is a value

**Decided** (user, `DECISIONS.md` 2026-12-06), and built. A list and a map are values, as a string and a record are. `b = a` gives `b` its own copy.
Nothing can be null. No two variables name the same list.

- **Why:** it is the rule BASIC already has, so there is one rule and not two. A reader of `b = a` knows
  that changing `b` leaves `a` alone. That serves "clarity first", and it serves a person checking code an
  agent wrote.
- **Lifetime follows from it.** A list is freed when its variable goes away, as a string is. No collector is
  needed, and the program never frees anything by hand.
- **Cost:** a copy of a large list takes time. Swift's answer is to share the storage until one side changes
  it [S2]. That can be added later without changing what a program means.
- **Passing to a SUB** stays as BASIC has it: by reference, so the SUB can change the caller's list. A
  FUNCTION's result is a new value.
- **The other choice** is Go's and Python's: a variable holds a reference to a shared list. It is faster by
  default. It adds aliasing, a null or empty reference, and the question of who frees what.

### 5.2 Strings

**The three options.**

1. **One type of bytes, UTF-8 by convention** (Go's model). `STRING` stays what it is. A program that
   chooses UTF-8 stores its literals as UTF-8 bytes. New functions and `FOR EACH` reach the characters.
2. **A second type for text**, beside `STRING` (Python 3's and FreeBASIC's model). Every built-in that takes
   a string then needs a ruling on which one, and every program converts between them.
3. **`STRING` itself changes** in a file with the feature on. A string would then mean two things in one
   program.

**Chosen: option 1** (user, `DECISIONS.md` 2026-12-06).

- `STRING` holds binary data in every old program. `LEN`, `MID$`, `ASC`, `GET`, `PUT` and `_MEM` must keep
  counting bytes, in every file.
- A string is the same thing on both sides of a module's edge. Nothing is converted there.
- A UTF-8 text file is read and written as it is, since the bytes are already right.
- The price: `LEN("é")` is 2 in a UTF-8 program. Go and Rust pay the same price and say so plainly [G1][R1].

**What stage 1 built** (OpenSpec change `utf8-strings`; user, `DECISIONS.md` 2026-12-09).

- **Literals.** In a UTF-8 program, every string literal and `DATA` item is stored as UTF-8, in every file.
  Any character is allowed.
- **Characters.** A character is a Unicode code point, a number. `FOR EACH ch IN s$` gives them in order; it
  is part of the extension `COLLECTIONS`. Eleven functions of the standard module `Text` count them, take
  the first *n* of them, and convert between a code point and its bytes. A character position starts at 1, as
  in `MID$`. In a code page 437 program, `FOR EACH` and `Text` read each byte as one character, with its code
  page 437 character's code point.
- **Not in the first version: grapheme clusters.** A flag emoji is two code points and one cluster. Finding
  clusters needs Unicode's tables, which change with each Unicode version. That is a cost that stays.
- **Invalid UTF-8.** A string can hold any bytes, so a function that reads characters needs a rule for
  bytes that are no character. Decided: each such byte counts as one character with the replacement
  code point U+FFFD, and nothing raises an error. `Text.Valid(s$)` tells a program beforehand.
- **`Text` is the compiler's, as a built-in is.** It ships inside the compiler, so `IMPORT Text` needs no
  file; a project's own `text.bas` is imported in its place, with the lint `hides-standard-module`. An
  error in it is raised at the caller's line (user, 2026-12-09). Its exported `Left$`, `Right$` and `Mid$`
  have built-ins' names, which a module may now use, called only with the module's name (user,
  2026-12-09). Coverage, the value trace, the call trace and the debugger leave its code out, as they leave
  out libqb's (Claude, 2026-12-09, from the ruling on errors).

**One encoding per program at run time.**

The screen, the keyboard and the console belong to the whole program. If one file prints code page 437
bytes and another UTF-8 bytes, the screen cannot know which is which. So the program chooses once.

- **Decided** (user, `DECISIONS.md` 2026-12-06 and 2026-12-09): the project's settings file
  (`strings = "utf-8"` under `[project]`) or the main file (`$STRINGS:UTF8`) chooses. Code page 437 stays the
  default, so an old program is not affected. The `next` edition chooses UTF-8 strings (OpenSpec change
  `utf8-input`; `DECISIONS.md` 2026-12-09 and 2026-12-11).
- Typed text reaches a UTF-8 program as UTF-8: `INKEY$` gives a character's bytes in one call, and `INPUT$(n)`
  from the keyboard counts keys (user, 2026-12-11). On Windows the console shows UTF-8 for the run.
- In a UTF-8 program, the literals of every file are stored as UTF-8. A file declared code page 437 has its
  literals converted when it is compiled. A file that declares nothing is UTF-8 when it is in the project's
  folder, and code page 437 outside it (`utf8-strings` design D2).
- What cannot be converted is a byte the program computes. `CHR$(196)` draws a line in code page 437 and is
  half a character in UTF-8. Decided: in a UTF-8 program, `CHR$` of a constant from 128 to 255 is the lint
  warning `chr-above-127`, which names `Text.Char$(code)`.
- So an old library that draws boxes with `CHR$` needs editing before it joins a UTF-8 program. This is the
  one place where old and new code do not mix freely, and the study names it as the main cost of the string
  design.

**Three stages.** Each is useful alone.

1. Literals, the `Text` module, `FOR EACH`, and UTF-8 text files. No change to the screen. Built.
2. `PRINT` on a graphics screen reads a UTF-8 program's text as characters. A font loaded with `_LOADFONT`
   draws each character's own glyph. A built-in font draws code page 437's glyphs, and `?` for any other
   character (user, 2026-12-09). Built, in `utf8-screen`.
3. `PRINT` on a text screen, `SCREEN 0`. A cell stays one character byte and one attribute byte, so a
   character is stored as its code page 437 byte, and as `?` when code page 437 lacks it (user, 2026-12-09).
   `SCREEN()`, `PEEK` and `_MEMIMAGE(0)` work as before. Built, in `utf8-screen`.

### 5.3 Lists and maps, and 5.4 Modules

Built. Their designs, with what the build changed, are in
`archive\62-modules-strings-collections-completed.md`; the merged specs `language/collections` and
`language/modules` describe them as they are.

### 5.5 Where the three meet

**The dot.** Before a dot stands one of four things, looked up in this order:

1. a variable that is visible: a record's field, or a list's or map's operation;
2. an enum's name: a member;
3. an imported module's name: an exported name;
4. in a file without `MODULES`, QB64pe's rule as measured: a plain name with a dot in it.

Cases 1 and 3 never both apply: a name clashes with an imported module's when a dot can follow it (spec
`language/modules`).

**`FOR EACH`.** One statement, four things to loop over: an enum's members, a list's items, a map's keys
and a string's characters (all built; the last in `utf8-strings`, under `COLLECTIONS`).

**A FUNCTION's result.** A module's functions must return lists, maps and records. The collections feature
built this: `FUNCTION Split (s AS STRING, sep AS STRING) AS LIST OF STRING`, a result type written with `AS`,
a record among them.

**Words or modules.** A standing rule (user, `DECISIONS.md` 2026-12-06): what needs syntax is a word of the language, and what
is a function goes into a standard module. `LIST`, `MAP`, `MODULE` and `FOR EACH` need syntax.
`Text.Count(s$)`, a JSON reader and a date formatter do not. Each reserved word can clash with a name in
someone's program, and a module's member cannot.

**The standard library.** With this rule, the standard library of `studies\52` is a set of modules shipped
with the compiler: `IMPORT Text`, `IMPORT Json`. A module does not compile with QB64pe, so this drops the
advice of `studies\52` §5 that our own library "should compile with QB64pe too". The someday row "Write a
module out as plain QB64" is what would restore it.

**Libraries of other languages.** `studies\53` sketches `IMPORT PYTHON "pandas" AS pd`. It uses the same
word, so the form `IMPORT <kind> "name" AS alias` should stay free for it.

## 6. The switch and the tests

**Two features, one group, and a setting.** `MODULES` and `COLLECTIONS` are separate names, as the user
ruled on 2026-11-18, and the group `QB64RUST` holds both. They do not need each other. The `Text` module
needs `MODULES`. Strings add no feature of their own (user, 2026-12-09): `FOR EACH` over a string is part of
`COLLECTIONS`, and the program's choice of UTF-8 is the setting below.

**The program's encoding is not a file's switch.** It is one setting for the program, beside the
`encoding` key that the `[project]` table already has for source files.

**Specifications.** One merged spec per feature under `openspec\specs\language\`, as `language/enums` is,
with a scenario for every rule. The reference gets a page per word and a chapter per feature.

**Tests.** The pattern of the `ENUM` change's D12, with one addition.

- A verification family per feature. QB64pe records each program as rejected, and our reviewed output goes
  to `tests\verification\diverged\`.
- A front-end program with a snapshot for every refusal, and a twin for each accepted form with the feature
  off.
- **Added: a twin in plain QB64 wherever one can be written.** A module with no hidden state has a twin
  with prefixed names. A list of numbers has a twin with an array. QB64pe records the twin, and the new
  program must print the same. The `ENUM` change did this for its error behavior (`v81_d1` to `d4` against
  `b1` to `b4`). It gives these features an oracle for part of what they do.
- One program per feature built with coverage, the value trace, the call trace, the debugger and the wasm
  target.

## 7. The order to build in

This order is the user's (`DECISIONS.md` 2026-12-06).

1. **Modules.** Built.
2. **Lists and maps,** with a FUNCTION's result written with `AS`. Built.
3. **Strings, stage 1,** the OpenSpec change `utf8-strings`: UTF-8 literals, the `Text` module, `FOR EACH`
   over characters, and the program's choice of strings. Built.
4. **Strings, stages 2 and 3:** `PRINT` on a graphics screen and on the text screen, one OpenSpec change,
   `utf8-screen` (user, 2026-12-09). Built.
5. **The keyboard, a Windows console's code page and UTF-8 strings in the `next` edition,** one change, with
   the edition last (user, `DECISIONS.md` 2026-12-09), `utf8-input`. Built.

Each step is an OpenSpec change. String interpolation, default and `BYVAL` parameters, methods on a `TYPE`
and `TRY`/`CATCH` are not part of this design. Methods reuse the dot, which collections now use too.
Interpolation can be built at any time.

## 9. What is not known

To read or measure before the strings stage it belongs to.

- **File names** with characters outside ASCII were not measured on either platform.
- **`PUT` of a record with a `STRING` member of any length.** Not looked up. It is the nearest thing today
  to a record with a list in it.
- **QBJS's `Import`** was read for its form only. What it does with a module's own state was not read.
- **The cost of copying.** A list's copy was not timed. If copies prove slow, sharing until a change is the
  known answer [S2].
- **Not checked in other languages' documents:** whether Go refuses import cycles, Python's convention for
  private names, and the map order of Swift.

## 11. Sources

All read on 2026-12-04 through search extracts, not the pages in full.

- [G1] The Go Blog, "Strings, bytes, runes and characters in Go". <https://go.dev/blog/strings>
- [G2] The Go Blog, "Go maps in action" ("Map types are reference types, like pointers or slices"), and the
  Go Tour on slices sharing an underlying array. <https://go.dev/blog/maps>
- [G3] The Go specification's sentence on the order of `range` over a map, as quoted in Go's issue tracker,
  and the runtime's source, which says the order is "explicitly randomized".
  <https://go.googlesource.com/go/+/HEAD/src/internal/runtime/maps/map.go>
- [G4] The Go specification, "Exported identifiers", from a change description and older drafts of the
  specification, not the current page. <https://golang.org/cl/5711043>
- [R1] The Rust Programming Language, "Storing UTF-8 Encoded Text with Strings".
  <https://doc.rust-lang.org/book/ch08-02-strings.html>
- [R2] The Rust Programming Language, chapter 7, and the Rust Reference, "Visibility and Privacy".
  <https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html>
- [P1] Python documentation, "Unicode HOWTO". <https://docs.python.org/3/howto/unicode.html>
- [P2] The commit that documented the guarantee, bpo-33609, "Document dict insertion order guarantee as of
  3.7". <https://mail.python.org/pipermail/python-checkins/2018-June/155421.html>
- [P3] The Python Tutorial, "6. Modules". <https://docs.python.org/3/tutorial/modules.html>
- [J1] MDN, "String: length". <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/length>
- [S1] Apple's documentation of `String` and `Character`. That a string is not indexed by an integer comes
  from a secondary article, not from Apple's page. <https://developer.apple.com/documentation/swift/string>
- [S2] Swift.org, "Value and Reference Types", and The Swift Programming Language, "Structures and
  Enumerations Are Value Types". <https://swift.org/documentation/articles/value-and-reference-types.html>
- [V1] Microsoft Learn, "String Data Type (Visual Basic)".
  <https://learn.microsoft.com/dotnet/visual-basic/language-reference/data-types/string-data-type>
- [V2] Microsoft Learn, "Module Statement" and "References to Declared Elements (Visual Basic)".
  <https://learn.microsoft.com/en-gb/dotnet/visual-basic/language-reference/statements/module-statement>
- [F1] FreeBASIC's documentation of `WString`, from a mirror of the manual.
  <https://www.planetsquires.com/docs/freebasic/standard-data-types/procedures/wstring.html>

# 62. Modules, Unicode strings and collections: one design

Written 2026-12-04, at the user's request ("write joint study"). It is the study that the `SOMEDAY.md` row of
2026-11-29 asked for: one design for modules, Unicode strings and collections before any of the three is
built. It changes no code. The user answered section 10 on 2026-12-06; the answers are at its end, and three
points of section 5.4 changed with them. It stays active while the three features are built.

**What is decided, and by whom.** Section 1 lists the user's rulings this study builds on. Everything else
here is Claude's proposal. A sentence that says "recommended" is not a decision.

**Sources.** The project's state comes from the files each section names. What other languages do comes from
their own documentation, listed in section 11. Those pages were read through search extracts, not in full.

**Limits.**
- The compiler's `sema` crate was not read for this study. Claims about how much work a part is are
  estimates, not measurements.
- libqb's screen and console code was not read. Section 9 lists what must be read or measured before each
  OpenSpec change.
- No program was written or run for this study, except the family `verification\v83` of the same day.

## Summary

- **One rule joins the three: everything is a value.** A string, a record, a list and a map are all copied
  when assigned, and none can be null. BASIC already works this way for strings and records. So a module can
  export a function that returns a list of strings, and nobody has to ask who owns it.
- **Strings stay one type, made of bytes.** A file that turns the feature on stores its literals as UTF-8.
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
- **Build order:** modules, then lists and maps, then strings in three stages. String interpolation does not
  depend on any of them.
- **Ten questions for the user** are in section 10.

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
- An array is not a value. It cannot be assigned as a whole, and a FUNCTION cannot return one.
- A FUNCTION cannot return a record either (`docs\reference\entries\function.md`, "A user type as the
  result"). Its result type comes from its name's suffix or the default type.
- A variable passed to a SUB is passed by reference.
- Nothing can be null, and no value is reached through a reference the program holds. Image and sound
  handles are numbers the program must free itself.

**The switch.**
- A file turns a feature on with `$EXTENSIONS:ENUM` before its first statement. A project sets defaults in
  the `[extensions]` table of `qb64rust.toml`. The group `QB64RUST` holds every extension of ours, and a
  project made by `qb64rust init` has it on.
- A file's setting does not pass to the files it includes. What a file declares with a feature on can be
  used from every file. A new form needs the feature in the file that writes it.
- `ENUM` is the one feature built. It is a type of its own in the checker, with a small C++ helper at run
  time, and `FOR EACH c IN Hue` loops over its members.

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

**Recommended.** A list and a map are values, as a string and a record are. `b = a` gives `b` its own copy.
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

1. **One type of bytes, UTF-8 by convention** (Go's model). `STRING` stays what it is. A file with the
   feature on stores its literals as UTF-8 bytes. New functions and `FOR EACH` reach the characters.
2. **A second type for text**, beside `STRING` (Python 3's and FreeBASIC's model). Every built-in that takes
   a string then needs a ruling on which one, and every program converts between them.
3. **`STRING` itself changes** in a file with the feature on. A string would then mean two things in one
   program.

**Recommended: option 1.**

- `STRING` holds binary data in every old program. `LEN`, `MID$`, `ASC`, `GET`, `PUT` and `_MEM` must keep
  counting bytes, in every file.
- A string is the same thing on both sides of a module's edge. Nothing is converted there.
- A UTF-8 text file is read and written as it is, since the bytes are already right.
- The price: `LEN("é")` is 2 in a UTF-8 program. Go and Rust pay the same price and say so plainly [G1][R1].

**What the feature adds.**

- **Literals.** In a file with the feature on, a string literal and a `DATA` item are stored as UTF-8. Any
  character is allowed.
- **Characters.** A character is a Unicode code point, a number. `FOR EACH ch IN s$` gives them in order.
  Helper functions count them, take the first *n* of them, and convert between a code point and its bytes.
  By section 5.5 they live in a `Text` module, not in new reserved words.
- **Not in the first version: grapheme clusters.** A flag emoji is two code points and one cluster. Finding
  clusters needs Unicode's tables, which change with each Unicode version. That is a cost that stays.
- **Invalid UTF-8.** A string can hold any bytes, so a function that reads characters needs a rule for
  bytes that are no character. Recommended: each such byte counts as one character with the replacement
  code point U+FFFD, and nothing raises an error. `Text.Valid(s$)` tells a program beforehand.

**One encoding per program at run time.**

The screen, the keyboard and the console belong to the whole program. If one file prints code page 437
bytes and another UTF-8 bytes, the screen cannot know which is which. So the program chooses once.

- **Recommended:** the project's settings file or the main file chooses `utf-8` or `cp437`. Code page 437
  stays the default, so an old program is not affected.
- In a UTF-8 program, the literals of every file are stored as UTF-8. A file declared code page 437 has its
  literals converted when it is compiled. Each file's encoding is already known (spec
  `compiler/source-encoding`), so this is a table lookup.
- What cannot be converted is a byte the program computes. `CHR$(196)` draws a line in code page 437 and is
  half a character in UTF-8. Recommended: in a UTF-8 program, a warning at `CHR$` of a constant above 127,
  which names `Text.Char$(code)`.
- So an old library that draws boxes with `CHR$` needs editing before it joins a UTF-8 program. This is the
  one place where old and new code do not mix freely, and the study names it as the main cost of the string
  design.

**Three stages.** Each is useful alone.

1. Literals, the `Text` module, `FOR EACH`, and UTF-8 text files. No change to the screen.
2. `PRINT` on a graphics screen draws UTF-8 text in a UTF-8 program. `_UPRINTSTRING` already holds the
   drawing code.
3. `PRINT` on a text screen, `SCREEN 0`. Its cells are believed to hold one byte per character. That was
   not read for this study. If so, this stage changes the screen's memory, which old programs read with
   `SCREEN()` and `PEEK`.

### 5.3 Lists and maps

**Recommended form.**

```text
DIM names AS LIST OF STRING
DIM ages AS MAP OF STRING TO LONG
```

- **Two built-in types, not a way to write new ones.** Generics that a user writes stay out, as
  `studies\48` §4.4 advises.
- **The element type is checked.** Adding a number to a `LIST OF STRING` is a compile error.
- **An element may be any type** that a variable may have: a number, a string, a record, an enum, or another
  list or map. With values, a list of lists needs no extra rule.
- **A map's key** is a string, an integer or an enum. Strings compare byte for byte.
- **A map keeps insertion order.** `FOR EACH` gives the keys in the order they were first added. Python
  guarantees this [P2], and Go leaves the order unspecified [G3]. With insertion order a program prints the
  same on every run, which our recorded tests need.
- **A missing key or index is a run-time error,** as an array subscript out of range is. A program asks
  first, with a "has" operation. Returning 0 or an empty string instead would hide typing mistakes in keys.
- **In a record.** A `TYPE` member may be a list or a map. Such a record cannot be written with `PUT` or
  read through `_MEM`, which is a compile error.
- **Arrays stay.** A list does not replace `DIM a(10)`. Two functions convert a list to an array and back.
- **At run time** a list and a map are a thin layer over C++'s containers, as `studies\50` §8 and
  `studies\52` §5 say. The wasm target builds the same C++, so it gets them with no work of its own.

**The operations: a dot, or words?** A list needs add, insert, remove, count, find and sort.

- **With a dot:** `names.Add "Ann"`, `n = names.Count`.
- **With words:** `LISTADD names, "Ann"`, `n = LISTCOUNT(names)`. Each is a new reserved word.

**Recommended: the dot.** It reserves no words. It is what the editor completes after a dot. It is the form
that "methods on a `TYPE`" will need (`studies\48` §4.2), so the two features share one mechanism. The dot's
meaning is settled in section 5.5.

**The first index.** An array's default lower bound is 0. `MID$` counts a string's bytes from 1. A list must
choose. Recommended: 0, as arrays have it, so that copying between an array and a list keeps each index.
`FOR EACH` is the usual way to walk a list, so the index matters less than it does for arrays.

### 5.4 Modules

**Recommended form.** The file `words.bas`:

```text
MODULE Words
EXPORT Tidy, Pad, Rec

TYPE Rec
    text AS STRING
END TYPE

DIM count AS LONG                  ' the module's own, hidden

FUNCTION Tidy$ (s AS STRING)
    count = count + 1
    Tidy$ = Strip$(s)
END FUNCTION

FUNCTION Pad$ (s AS STRING, n AS LONG)
    Pad$ = LEFT$(s + SPACE$(n), n)
END FUNCTION

FUNCTION Strip$ (s AS STRING)      ' not exported: hidden
    Strip$ = LTRIM$(RTRIM$(s))
END FUNCTION
```

And a program:

```text
IMPORT Words
DIM r AS Words.Rec
PRINT Words.Tidy$("  a  ")
```

The points, one by one:

1. **A module is a file.** `MODULE Words` is its first statement and covers the whole file. There is no
   `END MODULE`, and no module inside a module. Python does the same [P3]. A block form would allow several
   modules in one file, and a single-file program with modules inside it. It can be added later, and
   question 6 asks about it.
2. **`EXPORT` lists what the module offers,** near the top. Everything else is hidden. A reader, a reviewer
   or an agent sees the interface in one place and can skip the body, which is the verdict of
   `..\language-history\chapters\05-modules-and-large-programs.md`. It is also the form QBJS has. The other
   choice is `PUBLIC` on each declaration, as VB.NET has [V2] and True BASIC has.
3. **What can be exported:** a SUB, a FUNCTION, a `CONST`, a `TYPE` and an `ENUM`.
4. **A module's variables are never exported.** `DIM count AS LONG` at the module's top level is the
   module's own. It lives as long as the program, and replaces `DIM SHARED` for a module's state. Other
   files reach it only through the module's procedures. VB.NET makes a module's variables private by
   default [V2]; here there is no way to open them.
5. **A module has no statements of its own.** Its top level holds declarations only. So there is no question
   of which module's code runs first. A module that needs setting up exports an `Init` SUB, and the program
   calls it.
6. **`IMPORT Words` finds the file,** first beside the importing file, then in the project's folder, then
   in the project's dependencies (`studies\50` §6.3). `IMPORT Words FROM "lib/words.bas"` names the file, as
   QBJS writes it.
7. **A name from another module is always written with it:** `Words.Tidy`. A reader sees where each name
   comes from. `IMPORT Words AS W` gives a shorter name. Importing a name bare is left out of the first
   version. This answers question 2 of chapter 5.
8. **A module sees only its own names, its imports and the built-ins.** It does not see the program's
   global names. So a module can be read, checked and completed in the editor alone. That is what the
   `SOMEDAY.md` row "Modules in place of textual `$INCLUDE`" asks for.
9. **Two modules may not import each other.** With no module-level code this would be harmless to build.
   It is refused because a pair of modules that need each other is one module. The rule can be loosened
   later without breaking a program, and not the other way round.
10. **Variables must be declared** in a module file (user, 2026-12-04).
11. **The name limit is per part.** `Words` and `Tidy` may each have 40 characters.
12. **Old files.** A file without the feature cannot write `IMPORT`. It can still call into a module if
    another file hands it the value, by the switch's own rule: a new form needs the feature in the file that
    writes it. A module file may `$INCLUDE` an old `.bi` or `.bm` file. Whether the included names then
    become the module's hidden names is question 7: it would wrap an old library in a module without editing
    it, and it needs a prototype first.
13. **The switch.** The feature is `MODULES`, with the words `MODULE`, `IMPORT` and `EXPORT`, and the
    underscore spellings `_MODULE`, `_IMPORT` and `_EXPORT`. A module file has its own `$EXTENSIONS` set, as
    any file has. The importer's features do not pass to it.
14. **A variable and a module may not share a name where both are visible.** `verification\v83` shows what
    QB64pe does with the same clash in dotted names: two unclear errors, and one case with no error at all.
    Here it is one compile error that names both.
15. **The program is still compiled whole.** Separate compilation of each module is not part of the first
    version. A module's interface is designed so that it can come later.

### 5.5 Where the three meet

**The dot.** Before a dot stands one of four things, looked up in this order:

1. a variable that is visible: a record's field, or a list's or map's operation;
2. an enum's name: a member;
3. an imported module's name: an exported name;
4. in a file without `MODULES`, QB64pe's rule as measured: a plain name with a dot in it.

Point 14 of section 5.4 makes cases 1 and 3 never both apply.

**`FOR EACH`.** One statement, four things to loop over: an enum's members (built), a list's items, a map's
keys, and a string's characters.

**A FUNCTION's result.** A module's functions must return lists, maps and records. So the design needs
`FUNCTION Split (s AS STRING, sep AS STRING) AS LIST OF STRING`, a result type written with `AS`. Recommended
as part of the collections feature, with a record as a result allowed in the same change.

**Words or modules.** Recommended as a standing rule: what needs syntax is a word of the language, and what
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

**Three features, one group.** `MODULES`, `COLLECTIONS` and `UTF8` are separate names, as the user ruled on
2026-11-18. The group `QB64RUST` holds all three. `MODULES` and `COLLECTIONS` do not need each other. The
`Text` module needs `MODULES`.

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

1. **Modules.** They depend on neither of the others. They decide where every later function lives.
2. **Lists and maps,** with a FUNCTION's result written with `AS`. Maps come after lists in the same change
   or the next.
3. **Strings, stage 1:** UTF-8 literals, the `Text` module, `FOR EACH` over characters, and the program's
   encoding setting.
4. **Strings, stage 2:** `PRINT` on a graphics screen.
5. **Strings, stage 3:** the text screen, after its code is read and the cost is known.

Each step is an OpenSpec change. String interpolation, default and `BYVAL` parameters, methods on a `TYPE`
and `TRY`/`CATCH` are not part of this design. Methods should come after collections, since they reuse the
dot. Interpolation can be built at any time.

The known bug `v83_c4` in `STATUS.md` should be fixed before step 1. It is in the code that reads a dotted
name, which step 1 changes.

## 8. What this answers elsewhere

| Open question | What this design suggests |
|---|---|
| `STATUS.md` 1, `studies\50` §7 question 3: are dependencies in `qb64rust.toml` the next change for libraries? | They can be built before or after modules, since they add no syntax. `IMPORT` searches them (section 5.4 point 6) |
| `studies\50` §7 question 4: keep `$USELIBRARY` and `$INCLUDE`, or add `IMPORT`? | Both. The old two keep working, and `IMPORT` is the module's form |
| `STATUS.md` 2, `studies\52` §4 question 1: a standard library, and in which form? | Modules shipped with the compiler, and words only where syntax is needed (section 5.5) |
| `studies\52` §4 question 2: may others' code be shipped or fetched? | Not touched. It is still the user's call |
| `STATUS.md` 3, `studies\53` §8 | Not touched, except that `IMPORT` keeps a form free for it |
| `..\language-history\chapters\05` questions 1 and 2 | One file with an `EXPORT` list. Always `Module.Name` |
| `..\basic-renaissance\01-basic-revival.md` §9 question 3 | This study is that design study, for three of its twelve features |

## 9. What is not known

To read or measure before the OpenSpec change it belongs to:

- **How `sema`'s scopes take a module's scope.** Not read. It decides whether modules are a layer above the
  resolver, as the panel hopes, or a change inside it.
- **Whether the language server can stay off `sema`.** `crates\README.md` says `lsp` never depends on
  `sema`. Completion after `Words.` needs the module's export list, which the parser can give.
- **The text screen's cells in libqb.** Not read. Stage 3 of strings depends on it.
- **The console.** What a `$CONSOLE:ONLY` program's UTF-8 output looks like in a Windows console was not
  measured.
- **File names** with characters outside ASCII were not measured on either platform.
- **`PUT` of a record with a `STRING` member of any length.** Not looked up. It is the nearest thing today
  to a record with a list in it.
- **The keyboard.** Whether `INKEY$` and `_KEYHIT` already give code points was not checked.
- **QBJS's `Import`** was read for its form only. What it does with a module's own state was not read.
- **The cost of copying.** No list exists to time. If copies prove slow, sharing until a change is the
  known answer [S2].
- **Not checked in other languages' documents:** whether Go refuses import cycles, Python's convention for
  private names, and the map order of Swift.

## 10. The panel's view, and the questions

**The panel.**

- **Pragmatic engineer:** agrees with the order. Modules first gives every later feature a place to put its
  functions. Wants stage 3 of strings treated as optional until someone needs `SCREEN 0` in Japanese.
- **QB64 engineer:** the default stays code page 437 and no old program changes. Worried about the UTF-8
  program that includes an old library full of `CHR$(196)`. Wants the warning, and a converter later.
- **Compiler and languages engineer:** values everywhere is the decision that keeps the other answers
  simple. Wants the dot's order (section 5.5) written into the spec before any feature is built, since all
  three touch it.
- **Rust engineer:** lists and maps over C++ containers are small. Modules are the large change: the parser,
  the checker, the emitter's names, the formatter, the language server and the debugger. A whole-program
  compile keeps it bounded.
- **Test engineer:** the twins in plain QB64 are the most valuable part of section 6. Insertion order for
  maps is needed for recorded outputs. Every refusal needs its program.
- **Library author** (added because modules are for people who publish code): wants real hiding, types in
  modules, and an `EXPORT` list that the editor shows. Accepts that QB64pe users are lost until the export
  to plain QB64 exists.
- **A newcomer from Python or JavaScript** (added because these features are aimed at them): expects
  `names.Add`, `FOR EACH` and `IMPORT`. Will be surprised that `b = a` copies a list, and that `LEN("é")` is
  2. Both need a clear paragraph in the guide.
- **A teacher of beginners** (added because Unicode was their condition in
  `..\basic-renaissance\01-basic-revival.md` §9): stage 2 is what a classroom needs. A student's name must
  print.

**The panel recommends** the design as written, with the dot's order specified first.

**Questions for the user.** Each has the recommendation in parentheses.

1. **Is everything a value?** A list and a map are copied on assignment and can never be null. (Yes.)
2. **Strings:** one type of bytes with UTF-8 literals and character functions, or a second type for text?
   (One type.)
3. **One encoding per program at run time,** chosen in the settings file or the main file, with code page
   437 as the default? (Yes.)
4. **Collections' operations with a dot** (`names.Add "Ann"`), or as new words? (The dot.)
5. **A list's first index:** 0 or 1? (0, as an array's default.)
6. **A module is a whole file** that starts with `MODULE Name`, with no block form in the first version?
   (Yes.)
7. **`EXPORT` list near the top, or `PUBLIC` on each declaration?** And may a module file `$INCLUDE` an old
   library to wrap it? (`EXPORT`, as QBJS has. The wrapping after a prototype.)
8. **The strict rules of the first version:** names always written `Module.Name`, no exported variables, no
   module-level statements, no two modules importing each other? (Yes to all four. Each can be loosened
   later.)
9. **New functions go into standard modules, and only syntax becomes a word?** (Yes.)
10. **The order of section 7:** modules, lists and maps, then strings in stages? (Yes.)

**Answers** (user, 2026-12-06; `DECISIONS.md`). Questions 1 to 7, 9 and 10 are answered as recommended. For
question 7, wrapping an old library is decided after a prototype. Question 8 differs from section 5.4, after
the user asked that its rules be judged by Kemeny and Kurtz's design rules:

- **Point 7, names:** `Words.Tidy`, or bare when the import line names the item (`IMPORT Tidy FROM Words`).
  No form imports every name. This `FROM` must be told apart from the `FROM "file"` of point 6.
- **Point 4, variables:** a module's variable is exported when the `EXPORT` list names it. Other files can
  read and set it. A variable not listed stays hidden.
- **Point 5, statements:** a module's top-level statements run once before the main program, imported
  modules first. True BASIC's modules had such a section (Kurtz's tutorial, read as a search extract).
- **Point 9, cycles:** two modules that import each other are a compile error, as proposed. The order
  "imported modules first" depends on it.

Later the same day, while the OpenSpec change `modules` was written, the user also changed point 4's
sharing: a module's procedures see a top-level variable only when it is `DIM SHARED` or named in their own
`SHARED` statement, as in the main module. So the example's `DIM count AS LONG` reads `DIM SHARED count AS
LONG` in the change. The change's `design.md`, "Context", lists that answer and six others.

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

# 62. Modules, Unicode strings and collections: completed parts

Parts of `studies\62-modules-strings-collections.md` moved here on 2026-12-09, under the same headings.
Modules (the extension `MODULES`) and lists and maps (`COLLECTIONS`) are built, steps 1 and 2 of section 7.
Their merged specs, `openspec\specs\language\modules\spec.md` and
`openspec\specs\language\collections\spec.md`, describe them as built; where this design differs, the specs
are right. Section 8's questions and section 10's were answered on 2026-12-06. The active study keeps the
design of Unicode strings. Read only when needed (`CLAUDE.md` working rule 7).

## 5. The design

### 5.2 Strings: stages 2 and 3 as proposed

Moved here on 2026-12-10, when the OpenSpec change `utf8-screen` built both stages. The study proposed:

2. `PRINT` on a graphics screen draws UTF-8 text in a UTF-8 program. `_UPRINTSTRING` already holds the
   drawing code.
3. `PRINT` on a text screen, `SCREEN 0`. Its cells are believed to hold one byte per character. That was
   not read for this study. If so, this stage changes the screen's memory, which old programs read with
   `SCREEN()` and `PEEK`.

What came of it: the cells were read and hold one character byte and one attribute byte. The user chose on
2026-12-09 to keep them so, storing a character's code page 437 byte or `?`, and to draw `?` with a built-in
font, rather than widen the cells or ship a Unicode bitmap font (`DECISIONS.md`). `_UPRINTSTRING`'s drawing
code was not reused: `PRINT` and `_PRINTSTRING` call libqb's font renderer with code points instead
(`utf8-screen` design D4, D5).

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

**As built** (change `lists-and-maps`, `DECISIONS.md` 2026-12-07). An item is written in square brackets:
`names[0]`, `ages["Ann"]`, `grid[0][1]`. `LIST`, `MAP` and `OF` are words only after `AS`, so a file keeps an
array named `map`. A list literal is `["Ann", "Bob"]` or `[]`. A FUNCTION's result may be written with `AS`,
for any type a variable may have, a record among them.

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

**As built** (change `modules`, `DECISIONS.md` 2026-12-06). Points 4, 5 and 7 follow the user's answers at the
end of section 10. Point 14 was narrowed: a name clashes with an imported module's only when a dot can follow
it (a name that starts with `Words.`, an `ENUM` named `Words`, a variable of a `TYPE` named `Words`). A module
file may hold `DECLARE LIBRARY`, but not yet `$INCLUDE`, top-level jumps, error handlers, `DATA` or
program-wide metacommands.

## 8. What this answers elsewhere

| Open question | What this design suggests |
|---|---|
| `STATUS.md` 1, `studies\50` §7 question 3: are dependencies in `qb64rust.toml` the next change for libraries? | They can be built before or after modules, since they add no syntax. `IMPORT` searches them (section 5.4 point 6). Answered 2026-12-06: after modules |
| `studies\50` §7 question 4: keep `$USELIBRARY` and `$INCLUDE`, or add `IMPORT`? | Both. The old two keep working, and `IMPORT` is the module's form. Answered 2026-12-06 as suggested |
| `STATUS.md` 2, `studies\52` §4 question 1: a standard library, and in which form? | Modules shipped with the compiler, and words only where syntax is needed (section 5.5). Answered 2026-12-06 as suggested |
| `studies\52` §4 question 2: may others' code be shipped or fetched? | Not touched. Answered 2026-12-06: written fresh; others' libraries only as dependencies |
| `STATUS.md` 3, `studies\53` §8 | Not touched, except that `IMPORT` keeps a form free for it. Answered 2026-12-06 |
| `..\language-history\chapters\05` questions 1 and 2 | One file with an `EXPORT` list. Always `Module.Name` |
| `..\basic-renaissance\01-basic-revival.md` §9 question 3 | This study is that design study, for three of its twelve features |

## 7. The order to build in

Steps 1 and 2 as written: **Modules.** They depend on neither of the others. They decide where every later
function lives. **Lists and maps,** with a FUNCTION's result written with `AS`. Maps come after lists in the same
change or the next.

The known bug `v83_c4` in `STATUS.md` was to be fixed before step 1, since it is in the code that reads a dotted
name. It was fixed with modules (`afc64c23`).

Steps 4 and 5 as written, before the user joined them into one change on 2026-12-09: **Strings, stage 2:**
`PRINT` on a graphics screen. **Strings, stage 3:** the text screen, after its code is read and the cost is
known. Both were built in `utf8-screen`.

## 9. What is not known

Two items that belonged to modules, settled in the `modules` change's `design.md`:

- **How `sema`'s scopes take a module's scope.** Not read. It decides whether modules are a layer above the
  resolver, as the panel hopes, or a change inside it.
- **Whether the language server can stay off `sema`.** `crates\README.md` says `lsp` never depends on
  `sema`. Completion after `Words.` needs the module's export list, which the parser can give.

One item of strings' stage 1, measured in the `utf8-strings` change (task 1.3):

- **The console** was measured on 2026-12-09 (`verification\v88_a5_console_bytes`): a `$CONSOLE:ONLY`
  program's UTF-8 bytes reach redirected output as they are, and a Windows console whose code page is 437
  shows `é` as `├⌐`, with either compiler. Setting the console's code page is a `SOMEDAY.md` row.

One item of strings' stage 3, read in the `utf8-screen` change (design, "Context"):

- **The text screen's cells in libqb.** Each cell is two bytes, a character and an attribute, written by
  `printchr`. So a cell holds a code page 437 byte, and a character outside code page 437 is stored as `?`.

One item of the last step, read in the `utf8-input` change (design, "Context"):

- **The keyboard.** QB64pe's `INKEY$` reads a BIOS buffer of a byte and a scancode per key. A typed character
  that code page 437 has is stored as its byte, and any other reaches only `_KEYHIT`, as its code point with
  the flag `UC` (1073741824). So `INKEY$` gave no code points; `utf8-input` keeps a code point beside each entry.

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

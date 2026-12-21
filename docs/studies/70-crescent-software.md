# 70. What Crescent Software's tools teach us: QB Plus, P.D.Q. and QuickPak Professional

**Status:** open until the user answers §10. Written by Claude on 2026-12-20.

**Question:** do the QuickBASIC tools that Crescent Software sold around 1990 hold ideas QB64Rust should take?

**Answer:** eight ideas are worth keeping. Three are strong: a profiler; user-interface routines and forms that run one
step per pass of the program's own loop; and an "extract SUB" action in the editor that finds the new SUB's parameters.
The others add to rows we already have, or to the form builder study. Their source code adds little as test input, and
none of it goes into the community suite (§2).

## 1. What was read

Crescent Software made add-on libraries and tools for QuickBASIC 4.x, PDS 7.x and Visual Basic for DOS. Gene Buckle
bought the company's assets on 2018-10-26 and released them as public domain. The source is in his GitHub repositories
(`geneb/*`); the manuals are scanned PDFs at `http://annex.retroarchive.org/crescent/index.html`. Two of the repositories,
`xref` and `quickpakscientific`, have been in the community suite since 2026-11-09 (`studies\archive\44`).

| What | Size | How much was read |
|---|---|---|
| `geneb/QBPlus`, the repository | 35 Turbo Pascal files, 5 BASIC files, 3 `.EXE` | The 5 BASIC files, checked with `qb64rust -z`; its `README` |
| *QB Plus* manual (1991) | 3,529 lines of text | All, chapter 5 (the profiler) closely |
| *P.D.Q.* manual (version 3.10) | 23,806 lines | Table of contents, the overview, "Linking With Stub Files" |
| *QuickPak Professional* manual | 27,466 lines | Table of contents, the introduction's sections on polled routines, Action parameters, multi-tasking menus, `ON ERROR` and indexed sorts |
| *Don Malin's Cross Reference Program* manual (1990) | 2,155 lines | Introduction, the reports, tips and tricks |
| *Graphics QuickScreen* manual | 10,151 lines | Table of contents, field types and settings, numeric formulas, performing data entry |
| *QuickScreen* manual | a scan with no text | Not read: no OCR tool is installed. Graphics QuickScreen is its successor and has a converter from it, so the two likely share their forms model |

The reference pages of single routines in P.D.Q., QuickPak and Graphics QuickScreen, several hundred, were not read.

## 2. QB Plus as test input

QB Plus loaded beside the QuickBASIC editor and stayed resident. It had a memory viewer, keystroke macros, an `.EXE`
build helper and a profiler. The tool itself is Pascal; its 5 BASIC files are demos for the profiler.

| File | Lines | `qb64rust -z` |
|---|---|---|
| `MVPROFI.BAS` | 185 | passes |
| `TIMERUN.BAS` | 90 | passes |
| `PASSUBS.BAS` | 174 | 3 errors: `CALL INTERRUPT` with `RegType`, whose `TYPE` is in QB 4.5's `QB.BI`, not in the repository |
| `MVBAS.BAS` | 935 | 68 errors, nearly all calls to SUBs that live in `PASSUBS.BAS` |
| `MVIBAS.BAS` | 416 | 41 errors, the same cause |

`MVBAS.MAK` lists four modules (`MVBAS`, `PASSUBS`, `MVIBAS`, `MVPROFI`) that QuickBASIC builds as one program, so a
file checked alone cannot find the others' SUBs. Both causes are rows already: building a `.MAK` project
(`docs\todo\someday\project.md`, P4) and `CALL INTERRUPT` (`docs\todo\someday\qb64pe-features.md`, P2). Two small passing
programs do not repay a pin and an audit of three executables, so the repository stays out of the community suite.

## 3. QB Plus: its profiler

The profiler sampled the running program at 18 to 2,048 times a second. When the program ended it showed the total run
time, and for each SUB and FUNCTION its share of the time, its share of the calls, its number of calls and the average
time of a call, in microseconds. The manual's advice for reading them: a routine high in both time and calls should be
called less often; one high in time but low in calls should be made faster.

What chapter 5 teaches:

- **Shares mislead; show seconds.** SUB1 (10%) calls SUB2 (40%) in a run of 49 seconds. SUB2 is moved into SUB1 as a
  `GOSUB`. SUB1 now shows 50% of a run of 45 seconds: the share looks the same, though 4 seconds were saved.
- **It counted only SUBs and FUNCTIONs.** Code moved into a `GOSUB` for speed, as the manual itself recommends, dropped
  out of the profile.
- **Waiting for a key inflates a routine.** In `MVPROFI.BAS` the routine that reads the keyboard comes out on top. The
  cure was to record the keys once and replay them while profiling, so that each run is the same and nothing waits.
- **Sampling has blind spots.** A routine that runs in step with the sampling rate is either never sampled or always
  sampled ("Sample Rate Harmonics"). The manual suggests trying several rates.
- **Runs can be added together** to even out the noise between runs.
- **The hooks cost 2 to 6 percent**, more with sampling on.

QB64Rust has no profiler. `--coverage` counts statements but records no time. `--call-trace` already keeps a stack of
the running procedures, with a row for each `GOSUB` not yet returned and for each event handler (`docs\MANUAL.md`, "The
call stack of a runtime error"). A timestamp at each entry and exit would turn that into a profiler that records every
call, as Python's `cProfile` does (`ncalls`, `tottime`, `cumtime`), with no sampling and so no blind spot. Our
`tools\screen` `.keys` files already replay keys, and the four game ports use them.

This is recorded as a row of `docs\todo\someday\tools.md` ("A profiler: `--profile` …", P4), with each point above.

The rest of QB Plus does not apply: the memory viewer for EMS, XMS, CMOS and ports is for DOS; the debug adapter and
`qb64rust.toml` cover the debugger and the build helper; the editor has its own keystroke macros.

## 4. P.D.Q.: a smaller runtime

P.D.Q. replaced QuickBASIC's runtime library (`BCOM`) with one written in assembly language. The manual reports programs
six times smaller as typical for very small sources. It drops some features for size: little error checking, fewer
floating-point operations, no graphics or communications.

**Stub files.** A stub is an object file linked before the library, which replaces one statement with a smaller version:

- `_LOCATE.OBJ`: `LOCATE` with exactly two arguments, 29 bytes instead of 187.
- `_KILL.OBJ`: `KILL` without wildcards, about a third of the size.
- `_NOREAD.OBJ`: no `READ` at all. Stubs that remove a feature start with `NO`.
- `STR04096.OBJ`: a string pool of 4,096 bytes instead of 32,768.

The manual notes that a stub saves space only for a statement the program uses: the linker already leaves out what is
not called. QB64Rust does the same per feature, with the `_rt.h` headers that the code generator writes only into
programs that use them (`AGENTS.md` working rule 22). Smaller variants of single statements are not worth having on a
modern machine.

**`_DEBUGFP.OBJ`** is the useful idea. A program linked with it stops at the first floating-point operation with
"Floating Point Required at ####:####", so the programmer can find which statement pulled in the math library. QB64Rust
knows this when it compiles. A report such as "the sound runtime is in this program because of `PLAY` at line 212" would
help where size matters: the wasm target, whose page downloads every part. No wasm program sizes are on record yet, so
the first step would be to measure them.

## 5. QuickPak Professional: a toolbox

QuickPak Professional is several hundred routines, in assembly language and BASIC: arrays (search, sort, insert,
delete), DOS files and folders, keyboard and mouse, menus, dialogs and input fields, a text editor (QEdit) and a
spreadsheet (Spread) as callable routines, strings, video, EMS and XMS memory, dates, very long integers, financial and
statistics functions, and an expression evaluator. Four of its ideas matter here.

### 5.1 Routines that run one step at a time

Most of QuickPak's menus, input fields and QEdit take an `Action` argument:

| `Action` | Meaning |
|---|---|
| 0 | Run until done, like a normal SUB: save the screen, run, restore, return |
| 1 | Start: save the screen, draw, return at once; sets `Action` to 3 |
| 2 | Draw the data again without the frame; sets `Action` to 3 |
| 3 | Handle any key or mouse button waiting, then return at once |
| 4 | Set by the routine: the user chose or pressed Escape; read the results |
| 5 | Restore the screen and finish |

The program calls the routine on each pass of its own loop. Between calls it can draw, animate, show help for the
highlighted choice, or act on keys the routine ignores: the manual's example adds F2, F9 and F10 to QEdit without
changing QEdit. One `TYPE`, `Cnf`, carries the colors and whether a mouse is present to every routine, so they share one
look.

This fits a game loop (`DO … _LIMIT 60 … LOOP`), which is how most QB64 programs are written. It is an early form of
what Dear ImGui calls an immediate-mode GUI: the program's own variables hold the state, and the library keeps as little
as it can. The form builder study (`..\basic-renaissance\09-form-builder.md`) weighs only event models, Visual Basic's
and InForm's. A small library of such routines (a menu, a pick list, an input field with a mask, a yes/no box, one shared
theme `TYPE`) would serve programs like Civil War Strategy, which draws its own menus. In `next` the states would be an
enum, not numbers.

### 5.2 Indexed sorts

QuickPak's indexed sorts leave the data where it is and sort an integer array of positions. The program fills that array
with 0, 1, 2 … first (`InitInt`), so a second sort by another key can refine the order of the first. Parallel arrays,
common in old BASIC programs and throughout Civil War Strategy (`studies\65`), stay aligned.

The row "Standard library, 4 of 10: sorting an array" (`docs\todo\someday\language.md`) already offers this form, after
True BASIC's `CPSORTN`. QuickPak adds one point: sorting by several keys works when the sort is stable. Python guarantees
its sorts are stable, and its sorting guide sorts by the second key first and then the first. Go's
`slices.SortStableFunc` is stable too, but sorts in place.

### 5.3 Errors as values

"Eliminating ON ERROR" explains why QuickPak repeats `KILL`, `MKDIR`, `OPEN` and others: so that a program can write
`CALL KillFile(f$): IF DOSError% THEN …` with no handler. The manual's reason is that a program should learn at once that
a file was not there, without first saying where to `GOTO`. This is a 1990 BASIC precedent for the row "A `TRY` block
for run-time errors" (`docs\todo\someday\language.md`), which asks a study to weigh errors as values.

### 5.4 Financial and statistics functions

QuickPak's financial functions are the nine that VBA ships: `Pmt`, `PV`, `FV`, `NPV`, `IRR`, `Rate`, `DDB`, `SLN` and
`SYD`. Its statistics functions give the average, standard deviation and variance of an array. Neither is in the matrix
of `studies\68`. They would belong in its group 3, built when a program asks.

Not useful here: EMS and XMS, the DOS disk routines, `Soundex`, `SpellNumber`, and bit arrays (`_BIT` covers them).

## 6. Don Malin's Cross Reference: reports on a whole program

XREF read a program with all the modules of its `.MAK` file and every `$INCLUDE`, stored what it found in an "object
database" (`.ODB`) so later reports need not read the source again, and wrote reports. Its manual calls the report of
unused objects "probably the most important": BASIC does not make a program declare its variables, so a misspelled
name passes silently. QB64Rust's lints already cover that report: `unused-variable`, `used-once` (a variable named only
once, the usual sign of a misspelling), `never-set`, `unused-label` and `unused-procedure`. Its other reports:

- **A procedure tree**: which SUB and FUNCTION calls which, over the whole program, with an option to show each
  procedure's branch only once.
- **A cross reference**: every line that names an object, with `=` before the lines that assign it, and the procedure
  of each line.
- **Objects by procedure**: each variable a procedure uses, marked as static, automatic, parameter, shared or global.
- **Objects external to a range**: given a range of lines, the variables used inside it and also outside it. The manual
  uses this to move a block of code into a new SUB: these are the variables it must take as parameters or share.
- **A keyword summary**: every BASIC keyword the program uses, with how often. Keywords that bring in QuickBASIC's
  floating-point library are marked `f`, and those P.D.Q. lacks are marked `p`. The manual's tips list what pulls that
  library in: `^` even between integers (it shows `2 ^ Bit%` used to set bits), `/` between integers, and `PLAY`,
  `SOUND`, `LINE` and `VAL`.
- **Strings and comments extracted** to a file for a spell checker, with a tool that merges the corrections back.
- **Unused line numbers and labels removed** (`LINESOUT`).

What this means for QB64Rust:

- **A call hierarchy in the editor.** The language server protocol has had call hierarchy requests since version 3.16
  (`textDocument/prepareCallHierarchy`, `callHierarchy/incomingCalls`, `callHierarchy/outgoingCalls`); VS Code shows
  them as a tree. Our language server does not answer them. The same call graph is what the row "A procedure called
  only by unused procedures" (`docs\todo\someday\tools.md`) needs, so the two can be built together.
- **"Extract SUB" as a code action.** The editor takes the selected lines, finds the variables they share with the code
  around them (XREF's "external to a range"), and writes a new SUB with those as parameters and a call in their place.
  The checker already knows each variable's uses. A variable the lines assign and the code after them reads must be
  passed by reference: in `next`, a `BYREF` parameter (`studies\64`). No row has this yet.
- **The keyword summary is step 5's report**, from a second product (§4). XREF's floating-point list says which
  QuickBASIC statements were costly; ours would say which parts of libqb a program brings in.
- **Not new:** the unused-objects report (our lints), removing line numbers (the row "What users of `qb64pe-vscode`
  will expect" in `docs\todo\someday\tools.md`), the cross reference (the language server's references), and the spell
  checker's extract (editors check spelling in code themselves).

## 7. Graphics QuickScreen: forms for data entry

Graphics QuickScreen draws a screen in a paint program, then puts fields on it: a "form". The form is kept apart from
the picture: in a file of its own (`.FRM`), as a BASIC module the designer writes, or in a library file (`.GSL`) with
the pictures. "Make Demo" writes a starting BASIC program for the form.

**Typed fields with their checks.** A field has a type, and the type does the formatting and the checking: string,
proper-case string, upper-case string, integer, long, single, double, currency, two date orders, phone number, ZIP
code, Social Security number, yes/no ("logical"), multiple choice from a list, multi-line text, scroll bar and push
button. Each field has settings: a name, a range that input must fall within, a help message shown on F1, decimal
places, "protected" (display only), and a formula.

**Calculated fields.** A numeric field's formula is a BASIC expression over other fields' names, such as
`PURCHASE + (PURCHASE * .06)`, with about 40 functions. When a field changes, `CalcFields` works out the fields that
depend on it, as a spreadsheet does.

**Entry runs one step per pass.** `EditFormG` takes the same `Action` values as QuickPak's menus (§5.1): the manual says
it is "used in a manner similar to `INKEY$`" so the program can "achieve multi-tasking behavior". The form's values are
in a string array the program can read and change at any time.

**A form is a record.** The fields together have a fixed length, so a form is saved to and loaded from a random-access
file in one call each (`SaveRecG`, `GetRecG`). The manual suggests copying it into a `TYPE` to use names in place of
field numbers.

What this means for the form builder (`..\basic-renaissance\09-form-builder.md`): its level 3 takes Visual Basic's
event model, with a SUB per control and event. Graphics QuickScreen shows what a data-entry form needs beyond that, and
what business programs in QuickBASIC used:

- fields typed by what they hold (a date, an amount of money, a phone number), not only by their control;
- a range and a help message on each field, checked and shown by the runtime, not by code in the program;
- calculated fields from formulas over other fields;
- a form bound to a `TYPE`, which the compiler can fill and read by name, as `studies\68` proposes for JSON;
- entry that can run one step per pass of a game-style loop, beside the event model.

## 8. Steps

| # | Step | Where | Recommendation |
|---|---|---|---|
| 1 | A profiler built on `--call-trace` (§3) | `docs\todo\someday\tools.md` | Recorded, 2026-12-20 |
| 2 | Name stability and QuickPak beside `CPSORTN` (§5.2) | The sorting row of `docs\todo\someday\language.md` | Do: two clauses |
| 3 | Routines that run one step per pass of the program's loop (§5.1, §7) | A new row in `docs\todo\someday\language.md`, group `library` | Do, P4 |
| 4 | Add QuickPak's `DOSError%` as a source (§5.3) | The `TRY` row of `docs\todo\someday\language.md` | Do |
| 5 | A report of which line pulled each runtime part into a program, after measuring wasm sizes (§4, §6) | A new row in `docs\todo\someday\tools.md` | Do, P4 |
| 6 | `MVBAS.MAK` as a test project when `.MAK` projects are built (§2) | The `.MAK` row of `docs\todo\someday\project.md` | Do: one clause |
| 7 | Financial and statistics functions (§5.4) | None | Wait for a program that asks |
| 8 | A call hierarchy in the language server, built with the call graph of "A procedure called only by unused procedures" (§6) | A new row in `docs\todo\someday\tools.md`, a group shared with that row | Do, P4 |
| 9 | "Extract SUB" as a code action, with parameters found from the variables the lines share (§6) | A new row in `docs\todo\someday\tools.md` | Do, P3 |
| 10 | Typed fields, checks, calculated fields and binding to a `TYPE` for the forms runtime (§7) | A section of `..\basic-renaissance\09-form-builder.md` | Do, when level 3 is designed |

## 9. The panel's view

- **Pragmatic engineer:** steps 2, 4 and 6 are a clause each. Step 9 helps everyone who breaks up an old program's long
  main module into SUBs.
- **QB64 engineer:** step 3 matches how QB64 programs are written. Event-model GUIs fight the main loop. Step 10's typed
  fields are what the business programs of the time looked like.
- **Compiler/languages engineer:** step 2 should say "stable" in its contract. Step 9 must get by-reference right: a
  variable assigned in the lines and read after them. Step 5 falls out of the code generator's list of features.
- **Rust engineer:** steps 8 and 9 are language-server work on data the checker already has. Step 3 is BASIC library
  code, not runtime code.
- **Test engineer:** step 9 is testable as text in, text out, and the program built before and after must print the
  same. Step 3's routines can be tested with `.keys` scripts and screen checks, as the game ports are.
- **UI engineer** (added for steps 3 and 10): keep step 3 immediate-mode, the program owning the values. Step 10's
  formulas need a clear order of evaluation and a message for a cycle.

**Recommendation:** steps 2 to 6, 8 and 9 now; step 10 when the forms runtime is designed; step 7 when asked.

## 10. Questions for the user

1. Record steps 2 to 6, 8 and 9 in the someday lists?
2. Step 3: a row in `language.md`, or a study of its own first?
3. Step 10: add a section to the form builder study in `..\basic-renaissance\` now, or when level 3 is designed?

## 11. Sources

- [Crescent Software archive: manuals and disks](http://annex.retroarchive.org/crescent/index.html)
- [geneb/QBPlus](https://github.com/geneb/QBPlus), its `README` and `QBPLUS\README`
- *QB Plus* owner's manual, chapter 5; *P.D.Q.* manual, chapter 1 "P.D.Q. Overview" and chapter 2 "Linking With Stub
  Files"; *QuickPak Professional* manual, chapter 1; *Don Malin's Cross Reference Program* manual, chapters 1, 3 and 6;
  *Graphics QuickScreen* manual, "Field Settings", "Numeric Formulas" and "Performing Data Entry" (all from the archive
  above)
- [Language Server Protocol 3.16](https://microsoft.github.io/language-server-protocol/specifications/specification-3-16/):
  the call hierarchy requests
- [Python profilers (`cProfile`)](https://docs.python.org/3.14/library/profile.html)
- [Python sorting guide](https://docs.python.org/3/howto/sorting.html): sorts are stable; sorting in several passes
- [Go `slices` package](https://pkg.go.dev/slices): `SortStableFunc`
- [VBA financial keyword summary](https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/financial-keyword-summary)
- [Dear ImGui README](https://github.com/ocornut/imgui) and [About the IMGUI paradigm](https://github.com/ocornut/imgui/wiki/About-the-IMGUI-paradigm)

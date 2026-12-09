# 60 — Weaker ways and better ones, for the reference's pages

**Status:** a list for the user to decide on (2026-12-03). Nothing is built: no page of
`docs\reference\entries\` has such a note. Rows 4, 7, 43 and 44 name a better way that needs an extension;
question 5 of §6 asks whether a note may do that.

**Question:** which words' pages should say "this way works, but there is a better one", and what should they say?

The user decided on 2026-12-03 that the reference stays a description of the language, with advice in the guide
(`studies\59`). The user then asked for a narrower kind of note in the reference itself: where a word is a poor way
to do something, say so, and name the better way (user, 2026-12-03). This study lists the candidates.

Each fact below is taken from the reference's own pages, which rest on recorded programs. A row marked **probe**
rests on a claim no program here measures yet. It needs a probe program, or a timing, before it goes on a page
(`studies\59` §4). If the timing shows little difference, the row is dropped.

## 1. Old ways kept for old programs

These words work, and old programs need them. A new program has a clearer way.

| # | Page | The weaker way | Better | Why |
|---|---|---|---|---|
| 1 | `GOSUB` | `GOSUB label` … `RETURN` as a subroutine | `SUB` or `FUNCTION` | A SUB has parameters and its own local variables; a GOSUB shares every variable of the module |
| 2 | `GOTO` | `GOTO` to make a loop or to leave one | `DO … LOOP`, `EXIT DO`, `EXIT FOR`, `_CONTINUE` | The loop's shape is visible; no labels to follow |
| 3 | `WHILE` | `WHILE … WEND` | `DO WHILE … LOOP` | `DO` can also test at the end, and with `UNTIL`. Weak case: `EXIT WHILE` exists, so this row may be dropped |
| 4 | `DEFINT`, the suffixes | `DEFINT A-Z`, or types given by `%`, `&`, `$` on every name | `DIM name AS type`, with `OPTION _EXPLICIT` or `edition = "next"`, which checks as if the program began with it. A module file always requires declarations | A misspelled name becomes a compile error instead of a new variable that holds 0 |
| 5 | `LET` | `LET x = 1` | `x = 1` | `LET` adds nothing |
| 6 | `COMMON` | `COMMON SHARED` in a single program | `DIM SHARED` | `COMMON` was for `CHAIN`, and QB64Rust does not pass `COMMON` values to a chained program yet (`common.md`) |
| 7 | `CHAIN` | Splitting a program into parts joined by `CHAIN` | One program, with modules (extension `MODULES`) or `$INCLUDE` files, and SUBs | The parts were split to fit in 640 KB, which no longer applies. Values do not carry across `CHAIN` here yet (`common.md`). A module hides the names it does not export; an `$INCLUDE` file shares every name |
| 8 | `FIELD`, `LSET`, `RSET`, `MKI$`/`CVI` | A random-access record built with `FIELD` and `MKI$`, read back with `CVI` | A `TYPE` variable with `GET` and `PUT` | One `GET` reads a whole record into named, typed members (`get.md`) |
| 9 | `DEF SEG`, `PEEK`, `POKE` | Reading and writing memory by segment and offset | `_MEM` and its words, or an array | `PEEK` and `POKE` reach only emulated conventional memory (`peek.md`) |
| 10 | `VARPTR`, `VARSEG`, `SADD` | An address for `PEEK`, `POKE` or `CALL ABSOLUTE` | `_MEM(variable)`, `_OFFSET` | Same reason as row 9 |
| 11 | `CALL ABSOLUTE` | 16-bit machine code | `DECLARE LIBRARY` | It runs through an emulator of the processor (`absolute.md`) |
| 12 | `INP`, `OUT` | Setting the palette through ports `&H3C8` and `&H3C9` | `PALETTE`, `_PALETTECOLOR` | The ports are emulated only for the palette and blinking (`out.md`) |
| 13 | `BLOAD`, `BSAVE` | Saving the screen or an array as a memory image | `_SAVEIMAGE` and `_LOADIMAGE` for a screen, a binary file with `PUT` and `GET` for an array | They work through the `DEF SEG` segment (`bload.md`) |
| 14 | `PCOPY` | Drawing on a hidden page, then `PCOPY 1, 0` | `_DISPLAY` | One statement, no second page to manage |
| 15 | `SCREEN` | `SCREEN 12` or `SCREEN 13` for a new program | `SCREEN _NEWIMAGE(width, height, 32)` | Any size, and 32-bit color |
| 16 | `LOCATE`, `PRINT` | Text placed by row and column on a graphics screen | `_PRINTSTRING (x, y), text$` | Placed to the pixel |
| 17 | `STR$`, `LTRIM$` | `LTRIM$(STR$(n))` to drop the leading blank | `_TOSTR$(n)` | It has no blank (`_tostr-str.md`) |
| 18 | `OPEN`, `LINE INPUT #`, `EOF` | A loop that reads a whole file line by line, only to join it | `_READFILE$(name$)` | One call. The page should say: when the whole file fits in memory |
| 19 | `OPEN` | A fixed file number, `OPEN f$ FOR INPUT AS #1` | `f = FREEFILE`, then `AS #f` | No clash with a file a SUB or an `$INCLUDE` already opened |
| 20 | `SHELL` | `SHELL cmd$`, which shows a console window | `SHELL _HIDE cmd$`, or `_SHELLHIDE(cmd$)` for the exit code | No window flashes at the user |
| 21 | `END` | `END` to close a program | `SYSTEM` | `END` prints "Press any key to continue" and waits in a console program (`end.md`) |
| 22 | `INKEY$` | Game movement read with `INKEY$` | `_KEYDOWN(code)` | It reads several keys at once and a held key without the keyboard's repeat delay (`_keydown.md`) |
| 43 | `REDIM` | An array grown one item at a time with `REDIM _PRESERVE` | A list, `AS LIST OF type` (extension `COLLECTIONS`), and `names.Add` | No bound to track or raise (`collections.md`) |
| 44 | `CALL` | `CALL Show(3, 4)` | `Show(3, 4)` (extension `CALLPARENS`) | It reads as a FUNCTION call does (`editions.md`) |

## 2. Traps: code that looks right and is wrong

These are not old words. The code is ordinary, and it gives a result the writer did not expect.

| # | Page | The trap | Better | Why |
|---|---|---|---|---|
| 23 | `INPUT` | `INPUT name$` for typed text | `LINE INPUT name$` | `INPUT` splits the line at commas (`input.md`) |
| 24 | `INPUT #` | `INPUT #` for lines of text that hold commas | `LINE INPUT #` | Same reason |
| 25 | `VAL` | `n = VAL(a$)` as a check that the user typed a number | Check the characters first, as the cookbook's "Read a number safely" does | `VAL` stops at the first character it cannot read, and text gives 0 with no error (`val.md`) |
| 26 | `RND`, `RANDOMIZE` | `RND` with no `RANDOMIZE` | `RANDOMIZE TIMER` once, at the start | Without it the sequence is the same on every run (`rnd.md`) |
| 27 | `RANDOMIZE` | `RANDOMIZE TIMER` inside a loop | Once, at the start | **probe**: whether seeding again within the same moment repeats values |
| 28 | `INT` | `INT(x + 0.5)` to round | `_ROUND(x)` or `CINT(x)` | `INT` rounds down, so a negative half goes the wrong way (`int.md`) |
| 29 | `CINT`, `_ROUND` | Expecting 2.5 to round to 3 | Know that a value exactly halfway goes to the even number: 2.5 gives 2 | `cint.md`, `_round.md` |
| 30 | `SINGLE` | Money or counts in a SINGLE | A LONG or `_INTEGER64` of cents | A SINGLE keeps about 7 significant digits (`single.md`) |
| 31 | `SINGLE`, `DOUBLE` | `IF a = b` with two computed fractions | `IF ABS(a - b) < 0.000001` | Two results that print the same may differ in the last bit. **probe**: one program that shows it |
| 32 | `INTEGER` | A counter or a score in an INTEGER (or under `DEFINT`) | LONG | An INTEGER stops at 32767 with error 6, "Overflow" (`integer.md`) |
| 33 | `_RGB32`, `_RGB` | A color kept in a LONG | `_UNSIGNED LONG` | `_RGB32` gives an `_UNSIGNED LONG` (`_rgb32.md`). **probe**: what goes wrong in a LONG, such as a comparison with `POINT` |
| 34 | `STRING` | Comparing a fixed-length string with a shorter literal | `RTRIM$(f) = "ab"` | The padding is compared too: after `f = "ab"`, `f = "ab"` is false (`string.md`) |
| 35 | `_LOADIMAGE` | Using the handle without a check | `IF img& = -1 THEN` … before `_PUTIMAGE` | A file that cannot be loaded gives -1, with no error (`_loadimage.md`) |
| 36 | `_NEWIMAGE`, `_LOADIMAGE`, `_FREEIMAGE` | Making an image in a SUB called every frame, never freed | Make it once, or `_FREEIMAGE` it when done | An image stays until it is freed. **probe**: that memory grows, as the QB64pe wiki says |
| 37 | `SLEEP` | `SLEEP 1` as a pause in a game | `_DELAY 1`, or `_LIMIT` for a frame rate | A key or an event ends `SLEEP` early (`sleep.md`); `_DELAY` waits the full time (`_delay.md`) |
| 38 | `TIMER` | `t = TIMER: DO: LOOP UNTIL TIMER > t + 1` | `_DELAY 1` | Started in the last second before midnight, the loop never ends, since `TIMER` goes back to 0 (`timer.md`). **probe** for a second reason: it keeps a processor core busy |
| 39 | `INKEY$`, `DO` | A loop that waits on `INKEY$` with no pause | Add `_LIMIT 30`, or use `SLEEP` to wait for a key | **probe**: that the loop keeps a core busy |
| 40 | `CLS` | `CLS` and draw again each frame, with no `_DISPLAY` | `_DISPLAY` after the frame is drawn | **probe**: a recorded screen cannot show flicker; this row rests on how QB64pe draws, not on a measurement |
| 41 | `_MOUSEINPUT` | `IF _MOUSEINPUT THEN` once per frame | `DO WHILE _MOUSEINPUT: LOOP` (or `WHILE _MOUSEINPUT: WEND` for the latest only) | One call takes one event, so the queue falls behind. The page says the two forms already; only the warning is new |
| 42 | `ON ERROR` | `ON ERROR GOTO` with `RESUME NEXT` over a whole program | Check first, such as `_FILEEXISTS` before `OPEN`, and keep the handler for what cannot be checked | Every error after it, including bugs, is passed over silently |

## 3. Left out

- `DEF FN`: QB64pe and QB64Rust do not have it (`function.md`), so it has no page to put a note on.
- `$NOPREFIX` and `$MIDISOUNDFONT`: their pages already say they are deprecated and name the replacement.
- `_DONTBLEND` "draws faster" and "build a string with `+` in a loop is slow": speed claims, which need a timing
  before they go anywhere (`studies\59` §4). Not listed until timed.
- Line numbers: they are not a word, so they have no page. The tutorial avoids them (`studies\59` §7).

## 4. How a note would look on a page

A short section near the end of the page, after "Behavior" and before the example. Its title would be "A better
way", or "Watch out" for a trap. It holds one or two sentences and a link, for example:

> **A better way.** `SUB` and `FUNCTION` do what `GOSUB` does, with parameters and their own local variables. Old
> programs need `GOSUB`; a new one has no reason for it.

No program would be added for a note, except for the rows marked **probe**.

## 5. The panel

The roles: a pragmatic engineer, a QB64 engineer, a compiler/languages engineer, a Rust engineer, a test engineer,
a **technical writer** (the subject is documentation) and a **teacher of beginners** (a beginner is the reader most
likely to copy a weak way from an old listing).

- **Pragmatic engineer.** Take section 1 and the traps that rest on a page already (no **probe**). That is about 35
  short notes, each a few minutes. Do the probe rows once their programs exist.
- **QB64 engineer.** Rows 22, 36, 37 and 41 are what people ask about most. Row 3 (`WHILE`) is taste: drop it.
  Row 15 should not call `SCREEN 13` wrong: it is fine for a 320×200 game.
- **Compiler/languages engineer.** Row 4 is the strongest: `OPTION _EXPLICIT` turns a class of bug into a compile
  error. Rows 6 and 7 rest on QB64Rust's behavior today, which may change, so their notes should say "QB64Rust does
  not yet".
- **Rust engineer.** Nothing to build. `reference.py --check` already accepts any prose section.
- **Test engineer.** No note without its source. Rows marked **probe** wait for a program and a recording; row 40
  cannot be recorded and should be dropped or kept in the guide only.
- **Technical writer.** One title and one length for every note, so they are easy to skip. A trap is a different
  kind of note from an old way, so the two titles help.
- **Teacher of beginners.** Rows 23, 25, 26, 28 and 32 are the mistakes a beginner makes in the first week. Put
  them first.

The panel recommends: sections 1 and 2 without the probe rows, rows 3 and 40 dropped, and the probe rows added once
measured.

## 6. Questions for the user

1. Should the pages get these notes at all? Recommended: yes, as one or two sentences, not as advice sections like
   the QB64pe wiki's.
2. Which rows? Recommended: all but rows 3 and 40, with the **probe** rows (27, 31, 33, 36, 38, 39) only after their
   programs are measured.
3. Two titles, "A better way" for section 1 and "Watch out" for section 2, or one title for both? Recommended: two.
4. Built directly, or as an OpenSpec change? Recommended: directly, since it adds no mechanism (working rule 11).
   The probe programs go in `verification\` with the change.
5. May a note name a better way that needs an extension, such as a list in place of `REDIM _PRESERVE` (rows 4,
   7, 43 and 44), saying which extension turns it on? Recommended: yes. The documentation's programs are
   written for `next` (user, `DECISIONS.md` 2026-12-08), so the reader of a new page is likely to have it on.

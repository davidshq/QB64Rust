# 56 — QuickBASIC 4.5's manual against QB64Rust

**Status:** open until the user answers §5. Written 2026-11-29. The measured rows are entered as
`DIVERGENCES-QB45.md` Q-040 to Q-066 (user, 2026-11-29: "add measured rows to divergences").

**Question:** where does QB64Rust differ from QuickBASIC 4.5, including where QB64pe differs too? The
user asked for a pass through QB 4.5's manual and other documents (2026-11-29).

## 1. How it was done

- **The manual.** QB 4.5's language reference is its help file `QB45ADVR.HLP` (the "QB Advisor", in
  `..\qb45\install`). It is a Microsoft QuickHelp database: Huffman-coded, with a keyword dictionary and run-length
  codes. A small decoder written for this study turned its 533 topics into text. The decoder is not in the repo
  (§5, question 4). The 294 topics that hold rules were read in full: every keyword's "Details" topic, the data
  types, constants, names, operators, procedures, scoping, metacommands and the limits. The examples and the
  editor's topics were skipped. `README.DOC` and `PACKING.LST` hold nothing about the language.
- **Our side.** Each claim was checked against the word's page in `docs\reference\entries\`, and against
  `DIVERGENCES-QB45.md`, `DIVERGENCES-QB64PE.md` and `SOMEDAY.md`.
- **Measured.** The claims whose result was uncertain were put into seven probe programs, `verification\qb45\`
  `q45_literal_single`, `q45_float_beyond_integer`, `q45_illegal_calls`, `q45_file_open_rules`,
  `q45_on_error_0_in_handler`, `q45_compile_rules` and `q45_screen_color_width`, each with its `.qb45.txt`.
  They were built with QB 4.5's `BC` under DOSBox (`tools\qb45\qb45.py`), with `qb64rust` and with `qb64pe`, and
  run. The screen program ran with `$SCREENHIDE` added, so no window showed. "Measured" below means QB 4.5 and
  QB64Rust ran it on 2026-11-29. "Documented" means only the manual says so.
- **QB64pe** gave the same output as QB64Rust in all seven probes. The one difference is the exit code after the
  error of row 16 (1 here, 0 there: `DIVERGENCES-QB64PE.md` D-012).

## 2. Differences not yet recorded

Rows marked **measured** are firm, and are entered in `DIVERGENCES-QB45.md` as Q-040 to Q-066. Rows marked
**documented** rest on the manual, which was wrong in nine places (§4), so they need a measurement before they
become a row.

### 2.1 Numbers

| # | What | QB 4.5 | QB64Rust | Source |
|---|---|---|---|---|
| 1 | An unsuffixed decimal literal of up to 7 digits stored into a DOUBLE: `x# = 1.1` | The literal is a SINGLE: `x#` prints `1.100000023841858` | `1.1` | Measured |
| 2 | A `CONST` without a suffix: `CONST c = 1 / 3` and `CONST c11 = 1.1`, then `x# = c` | "The simplest type that can represent it": a SINGLE. `x#` prints `.3333333432674408` and `1.100000023841858` | DOUBLE: `.3333333333333333` and `1.1` | Measured |
| 3 | A float beyond the range of the integer it is stored in: `i% = d#` with 40000, `l& = d#` with 3E+09 | No error. The x87's "integer indefinite": -32768 and -2147483648 | The value wraps: -25536 and -1294967296 | Measured |
| 4 | An operator or function that converts a float beyond the LONG range: `d# \ 2`, `NOT d#`, `HEX$(d#)` with 3E+09 | No error, though the manual says "Overflow". The operand becomes -2147483648 (&H80000000): -1073741824, 2147483647, `80000000` | The 64-bit value is used: 1500000000, 1294967295, `B2D05E00` | Measured |
| 5 | Zero to a negative power: `z ^ m` with z = 0, m = -1 | Error 5, "Illegal function call" | Infinity, printed badly (row 22) | Measured |
| 6 | `VAL("&HFFFF")` | -1, as the literal `&HFFFF` is | 65535. The literal `&HFFFF` is -1 in both | Measured |

Rows 3 and 4 are values that come from the CPU. `AGENTS.md` working rule 8 says not to copy such values bit for
bit; they would get a row only.

### 2.2 Strings

| # | What | QB 4.5 | QB64Rust | Source |
|---|---|---|---|---|
| 7 | `INSTR(0, "abc", "b")` | Error 5 (the start is 1 to 32,767) | 2: searches from the first byte | Measured |
| 8 | `MID$("abc", 0)` and `MID$("abc", 1, -1)` | Error 5 for both. A length of 0 gives `""` | `"abc"` and `""`, no error | Measured |
| 9 | The `MID$` statement with a start of 0 or past the end: `MID$(a$, 0) = "x"`, `MID$(a$, 5) = "x"` | Error 5, `a$` unchanged | No error, `a$` unchanged | Measured |
| 10 | `SPACE$(-1)` and `STRING$(-1, 65)` | Error 5 | `""`, no error. The same kind as `LEFT$` with a negative count (Q-037) | Measured |
| 11 | `PRINT USING` with more than 24 digit positions: `"#########################"` | Error 5 | Prints the number | Measured |
| 12 | `COMMAND$` | Uppercased, leading blanks removed | As typed: `Hello World` | Documented (QB 4.5); measured (QB64Rust) |

### 2.3 Files

| # | What | QB 4.5 | QB64Rust | Source |
|---|---|---|---|---|
| 13 | A `FIELD` string after its file is closed | `""`: "all strings defined as fields … are set to null" | Keeps the last value: `abcdefgh` | Measured |
| 14 | `KILL` or `NAME` of a file that is open | Error 55, "File already open" | Error 75, "Path/File access error" (on Windows) | Measured |
| 15 | `OPEN` for `OUTPUT` of a file already open for output under another number | Error 55 | Opens it | Measured |

### 2.4 Errors and control flow

| # | What | QB 4.5 | QB64Rust | Source |
|---|---|---|---|---|
| 16 | `ERROR e` with `e` = 256 | Error 5, which a handler traps. A constant `ERROR 256` is BC's compile error "Math overflow" | The program ends: "Out of stack space", past the handler (the reference page of `ERROR` says so) | Measured |
| 17 | `ON ERROR GOTO 0` inside a running handler | The program stops with the message of the trapped error | The handler goes on | Measured |
| 18 | `ERDEV` and `ERDEV$` | The last device error's code and device name | No such words: each compiles as a plain variable, 0 and `""`, with no message | Documented (QB 4.5); measured (QB64Rust) |

### 2.5 What compiles

| # | What | QB 4.5 | QB64Rust | Source |
|---|---|---|---|---|
| 19 | A second `OPTION BASE` | "Syntax error". Once per module, before any array | Accepted anywhere, any number of times | Measured |
| 20 | A variable whose name starts with `FN`: `fnx = 5` | An error: an `FN` name is a `DEF FN` call ("Function not defined") | An ordinary variable | Measured |
| 21 | A `STRING * n` parameter: `SUB s1 (t AS STRING * 4)` | "Fixed-length string illegal" | Accepted | Measured |
| 22 | A `DECLARE` that disagrees with the `SUB`: `DECLARE SUB s2 (a AS INTEGER)`, `SUB s2 (a AS LONG)` | "Parameter type mismatch" | Accepted. A `DECLARE` is checked for form only (reference page of `DECLARE`) | Measured |
| 23 | `POKE` of a constant beyond a byte: `POKE p, 300` | BC's compile error "Math overflow". With the value in a variable, 44 is stored with no error, as in QB64Rust | Stores 44 | Measured |
| 24 | `TRON` and `TROFF` | Accepted. They trace only under BC's `/D` | Compile errors: "not implemented in QB64pe" | Measured |
| 25 | `CLEAR` in a SUB | Compiles, and runs with no error. The manual says error 5 | A compile error | Measured |
| 26 | Named `COMMON`: `COMMON SHARED /blk/ cb` | Accepted. The manual's `COMMON` page documents it with an example | A compile error. `coming-from-qb45.md` lists it among the "PDS-only forms", which is wrong | Measured |

### 2.6 Devices, screen and sound

| # | What | QB 4.5 | QB64Rust | Source |
|---|---|---|---|---|
| 27 | `OUT` with a port of 70000, or a value of 256 | Error 6, "Overflow", for the port. Nothing for the value, though the manual says 0 to 255 | No error for either | Measured |
| 28 | `PLAY(n)` | The number of notes left in the background queue, 0 in the foreground | The seconds of music queued (reference page of `PLAY`) | Documented |
| 29 | `COLOR 1` in `SCREEN 2` and `SCREEN 11`; a background, `COLOR 1, 2`, in `SCREEN 12` and `SCREEN 13` | Error 5 for each. `SCREEN 1: COLOR 1, 0` is accepted | No error | Measured |
| 30 | `WIDTH 60` and `WIDTH 100` in `SCREEN 0` | Error 5. `WIDTH 40` is accepted | No error | Measured |
| 31 | `DATE$ =` and `TIME$ =` | Set the system clock | Change nothing (reference pages). Kept on purpose: a program should not reset the user's clock; the lint `sets-clock` warns at each | Documented |
| 32 | `SCREEN 3` (Hercules) and `SCREEN 4` (Olivetti) | Modes | Error 5 | Documented |

Row 12 (`COMMAND$`) is not measured: `qb45.py` runs a program with no arguments.

### 2.7 One more defect, already recorded

- **Infinity is printed with junk.** `PRINT #1, 1 / z` writes `INF` followed by 10 NUL bytes, and `STR$` of
  infinity is 14 characters long. In row 5's probe the junk showed as ` INF 421356237`, bytes left in the buffer.
  `DIVERGENCES-QB64PE.md` D-010 records the padding and the stray `D` (fix decided 2026-10-08, not built). It does
  not mention the NUL bytes in a file. QB 4.5 prints `1.#INF` (Q-003).

## 3. Already known, and what the manual adds

- **`DEF FN`** is a `SOMEDAY.md` row. The row says its scope is "from memory". The manual settles it. Every
  variable in a `DEF FN` is the main module's, unless it is a parameter or in a `STATIC` statement inside the
  `DEF FN`. Arguments pass by value. A `DEF FN` must stand above its first call, or the call is "Function not
  defined". It cannot be recursive, cannot be nested, and leaves early with `EXIT DEF`. It stands only in the main
  module's code. Names differing only in suffix (`FNa$`, `FNa%`) are different functions. Arrays, records and
  fixed-length strings cannot be parameters.
- **Not built, as in QB64pe** (`studies\archive\08`): `ON COM`, `ON PEN`, `ON PLAY` (Q-012), `ON UEVENT`, `FRE`,
  `SETMEM`, `IOCTL`, `CALL INTERRUPT`, the devices `KYBD:`, `CONS:` and `LPTn:` (Q-039), and a `CHAIN` that runs.
- **Separately compiled modules.** QB 4.5 builds a program from several `.BAS` modules. `DECLARE` and `COMMON`
  link them, and an error looks for a handler back up the chain of modules. QB64Rust compiles one program with its
  `$INCLUDE` files, or its module files under the extension `MODULES`, all compiled together. `CDECL`,
  `ALIAS` and `BYVAL` in a `DECLARE` line are accepted and change nothing (`docs\reference\entries\declare.md`,
  `verification\v82_s4c_cdecl`, `v82_s4d_declare_byval`). `CALLS`, and `BYVAL` and `SEG` in a `CALL`, are
  compile errors here.
- **Larger limits here**, which accept programs QB 4.5 rejects: strings over 32,767 bytes, arrays over 64 KB and
  past 32,767 per dimension, file numbers above 255, records over 32,767 bytes, member arrays in a `TYPE`, a `SUB`
  in an `$INCLUDE` file (QB 4.5 forbids it), functions in `CONST`, and `RUN label` with a name, not a number (QB 4.5
  raises "Type mismatch" when it runs).

## 4. Where the manual is wrong

The program `BC` builds does not always do what the manual says. Measured 2026-11-29:

- `ATN`, `SQR` and `SIN` of a LONG are DOUBLE (`.7853981633974483` for `ATN(1&)`). The manual says single
  precision unless the argument is DOUBLE. QB64Rust gives the same DOUBLE.
- A literal of more than 7 digits is DOUBLE: `1.234567890123` and `3000000000` print in full. The manual says a
  literal is SINGLE below 15 digits. QB64Rust prints the same.
- `AND`, `NOT` and `\` beyond the LONG range raise no "Overflow" (rows 3 and 4).
- `STRING$(2, 256)` raises no error (the manual says 0 to 255). QB64Rust agrees.
- `SPC(-1)` raises no error (the manual says 0 to 32,767). QB64Rust agrees.
- Line number 65530 is accepted (the manual says 0 to 65,529).
- `CLEAR` in a SUB runs with no error (the manual says error 5).
- `OUT 128, 256` raises no error (the manual says the value is 0 to 255).
- The `RANDOMIZE` prompt is `Random-number seed (-32768 to 32767)?` in `BCOM45.LIB`, as in QB64Rust. The manual
  writes `Random Number Seed`.

## 5. Questions for the user

Answered on 2026-11-29:

- **Which rows to record:** all measured rows, Q-040 to Q-066. Those that keep QB64pe's behavior have rows in
  `SOMEDAY.md`'s "QB64pe behaviours to review", in the groups `literal-typing`, `arg-range`, `files`,
  `error-continue` and `qb45-decl-errors`.
- **What to change** ("do 1"): the error 5s of rows 5, 7 to 10 and 16, built as the fix
  `quickbasic-argument-errors`, off by default (`DECISIONS.md` 2026-11-29, `DIVERGENCES-QB64PE.md` "Fixes behind
  the switch", `verification\v80_a1`). Rows 29 and 30, `COLOR` and `WIDTH`, were built in it too and taken
  out after the review: a new project has the fixes on, and those limits refuse what works in QB64, such as
  `WIDTH 120` in `SCREEN 0`. They are a `SOMEDAY.md` row for a QB 4.5 group of the extensions switch, whose
  features may turn things off (user). Row 11, `PRINT USING` over 24 digits, is left out: only libqb
  parses a format's fields, so the check would copy its parser. It stays a `SOMEDAY.md` row.
- **Our two wrong records** ("do 2"): `coming-from-qb45.md` no longer calls named `COMMON` PDS-only, and the
  `DEF FN` row of `SOMEDAY.md` gives the manual's rules.

Still open:

1. **Keep the help decoder?** About 100 lines of Python. As `tools\qb45\qhdump.py` it would let a later session
   read the manual, which `DIVERGENCES-QB45.md` cites as the source of its "documented" rows.

**The panel** (pragmatic, QB64, compiler, Rust and test engineers): keep it. It costs one small file and its
test, and every "documented" row and every later check of the manual rests on reading that file. The test
engineer would add a test that decodes one topic of `QB45ADVR.HLP` when the file is found, and skips otherwise,
since QB 4.5 is outside the repo.

**Recommendation:** yes.

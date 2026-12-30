# 00 — Synthesis: start here

The one-page entry point to this folder. It summarises every study, the decisions, the plan, what was
measured, and what is still open. Details live in the numbered documents; each section points to them. 
Sections or parts moved out of this file (§5, §7 and §13 whole) are in `archive\00-synthesis-completed.md`, under the same headings.
Closed documents live in `archive\` and are read only when needed (`AGENTS.md` working rule 7): 
- the reviews of other repositories (`11`–`14`, conclusions in §11 here) and, 
- the reviews and plans whose outcomes are decided and built (`07`, `08`, `15`, `17`–`40`, `42`–`44`), and
- the studies of the old compiler that no milestone needs now (`01`, `02`, `04`, `05`, `06`, `09`, `10`, `16`).

Tree studied: `..\QB64pe`, HEAD `16f629784e`,
`Version$ = "4.7.0-GLFW"` (upstream QB64pe `main`).
Current phase and next steps: `STATUS.md`. Rules: `AGENTS.md`. Decision log: `DECISIONS.md`.

## 1. Decisions

The decisions that set the project's direction (2026-10-02: a ground-up rewrite, no port of the text-mode IDE
but a VS Code extension, the compiler in Rust, new error messages, no strict QuickBASIC 4.5 mode, upstream QB64pe
4.7.0 as the dialect) and every later one are in `DECISIONS.md`.

## 2. Plan: architecture and roadmap

From the expert panel (`07`), whose recommendations R1–R13 the decisions above adopt or leave standing:

- **Strategy (R1):** rewrite the compiler, refactor the runtime (libqb) in place, replace the IDE with VS Code.
- **Correctness (R2, R8):** the target is QB64pe behaviour **as observed** at a pinned commit, plus a divergence
  register for intentional differences. Fix memory-corrupting accidents; keep result-changing ones until decided
  (§7). Numeric rules get a written spec driven by differential testing.
- **Architecture (R5):** lossless syntax tree (keeps every byte: needed for formatter, LSP, include positions) →
  resolved, typed AST → typed IR with explicit conversions and explicit error/resume points → C++ emitter.
- **Back end (R6, R7):** first target is the existing libqb ABI and `qbx.cpp`, so every runtime behaviour and
  `DECLARE LIBRARY` keep working; the IR must not encode that ABI. Change the ABI only once the old compiler no
  longer produces code for it. Keep a C++ back end while C/C++ `DECLARE LIBRARY` and `SUB _GL` are supported.
- **Built-ins (R9):** table as data, extracted mechanically (done, §9); parse `specialformat` once.
- **Encoding (R12):** VS Code opens `.bas` as CP437 by default, per-file override; the compiler reads bytes.
  Round trip checked (`09`, last section): every byte survives except a lone 0x0D (becomes the line ending);
  a file containing 0x00 cannot be opened as text in VS Code at all, even with "Open Anyway".
- **Toolchain (R13):** pin and checksum the Windows C++ toolchain (QB64pe's setup downloads the latest llvm-mingw
  with no checksum; build problems in `baselines\README.md`).

Milestones, what each needed to be done: `docs\archived\ROADMAP-COMPLETED.md`.

## 3. The old system in one page

```
source text
  └─ lineformat$            lexer: line → CHR$(13)-separated "elements" (string), with side effects
      ├─ PREPASS            TYPE, CONST (own evaluator), DEFxxx, SUB/FUNCTION signatures, DECLARE LIBRARY
      └─ MAIN PASS          per statement: parse + type-check + emit C++ text + build formatter output
            ├─ fixoperationorder → evaluate → refer/setrefer     (expressions, all string-to-string)
            ├─ hard-coded statements (control flow, DIM, PRINT/INPUT, SWAP, …)
            └─ generic sub call: id table + `specialformat` mini-language (455 built-ins)
  (any of six conditions → throw everything away and restart both passes)
  └─ ~30 text fragments in internal\temp  ──#include──▶  internal\c\qbx.cpp  (one C++ TU)
        └─ make: qbx.o + libqb_make_<featurebits>.o + part libs (chosen by DEP_* flags) → exe
```

| Piece | Size | Nature |
|---|---|---|
| Compiler `source\qb64pe.bas` | 28,828 lines | Lines 1–14,352 are one flat GOTO-driven module; 116 SUB/FUNCTIONs after that |
| IDE `source\ide\ide_methods.bas` | 21,424 lines | `$INCLUDE`d into the compiler; one function (`ide2`) is 6,880 lines |
| Runtime `internal\c\libqb.cpp` | 27,119 lines | ~297 functions, 892 static locals, 628 gotos; plus ~24.5k lines already modularised in `libqb\src` |
| Skeleton `internal\c\qbx.cpp` | 1,608 lines | The TU user code is pasted into; owns `QBMAIN`, events, CHAIN |
| Vendored libs `internal\c\parts` | ~1,100 files | GLFW, miniaudio, FreeType, curl, stb, etc. (table in `05` §3) |
| Bootstrap `internal\source` | 2,079 files | Generated C++ of the compiler, committed by CI; usable to check codegen claims without building |
| Tests | 404 + 143 `.bas` | 331 with expected stdout, 56 with expected error text, 17 compile-only; plus 5 formatter sources |

Five properties define the current design (details `01`, `02`):

1. **No AST, no IR.** A line is a delimiter-separated string; expressions are rewritten in place into bracketed
   strings and then into C++ text. Types are one bit-packed LONG. Lvalues are strings like `id␚udt␚element␚offset`.
2. **Parse, check, emit and format in one step.** No formatter separate from the compiler, no analysis without code
   generation.
3. **Fixpoint by restart.** Late facts (a variable needs a 16-bit address, an array parameter's dimension count, a
   metacommand, a label that is really a SUB call) set a flag and re-run both passes.
4. **C++ is the semantic back end.** Arithmetic typing is delegated to C++ promotion rules; the runtime ABI is
   "whatever libqb's C++ overloads accept", including `passed` bitmasks for optional arguments.
5. **The IDE lives inside the compiler** as a coroutine reading compiler globals (`04`; dropped entirely by the
   VS Code decision, `06`).

## 4. Compatibility contract (what user programs depend on)

Full lists: `01` §11.1, `02` §9.1, `03` §9.1. Items marked ✓ were confirmed by running the old compiler (`09`, `10`); the rest are readings of
its source.

**Language front end**
- Lexical rules: suffix forms, `&H/&O/&B` typed by digit count with signed wrap (✓ `&HFFFF` = −1, `&HFFFF&` = 65535),
  float literals typed by significant digits, periods in names vs. UDT member access, 40-char names, `?` = PRINT,
  DATA captured raw.
- Name resolution: `x%`, `x&`, `x$` are different variables; `musthave`/`mayhave` suffix rules; four-step lookup;
  scalar and array of the same name coexist.
- Implicit declaration of scalars and arrays (upper bound 10); `OPTION _EXPLICIT` turns it off.
- Operator precedence (16 levels): `MOD` below `\` below `* /`; unary minus below `^` (✓ `-2 ^ 2` = −4); `^`
  left-associative (✓ `2 ^ 3 ^ 2` = 64); `NOT` below comparisons.
- Single-line IF forms, position-dependent DEFxxx, `'$DYNAMIC` from the next line, `$IF` evaluated left to right
  without parentheses.
- Three compile-time evaluators with different rules: CONST (✓ right-associative `^`: `CONST c = 2 ^ 3 ^ 2` is
  512), `$IF`, and ordinary constant folding.

**Numeric semantics** (highest risk of silent differences)
- Float → integer is round-half-to-even (✓ `CINT(2.5)` = 2, `CINT(3.5)` = 4), with no range check on store
  (✓ `x% = 70000` → 4464). INTEGER targets round the **single-precision** value (✓ `d# = 2.5000001: x% = d#` → 2,
  but `l& = d#` → 3).
- Integer `+ - *` on ≤32-bit operands is computed in 32-bit C `int`, no overflow error (✓ `32767 + 1` → −32768;
  `c% * d%` with 200 × 200 prints 40000 but stores −25536). Even two LONG **literals** wrap
  (✓ `2147483647 * 2` = −2).
- `int / int` is computed in `long double`, but prints with 16 digits like DOUBLE (✓ `PRINT 1 / 3` →
  ` .3333333333333333`; QB4.5 printed ` .3333333`). `^` goes through `long double` pow.
- SINGLE literals are emitted as C++ doubles (✓ even `d# = 0.1!` gives the exact double 0.1).
- Comparisons yield −1/0; logical operators are bitwise; float-vs-float comparisons narrow to the smaller type
  (✓ `s! = 2.1: IF s! = 2.1` is true).

**Runtime model**
- By-reference arguments, with a silent by-value temporary (no copy-back) on type mismatch, expression, or `(x)`.
- Arrays: column-major, descriptor layout, static-vs-dynamic rule; `REDIM _PRESERVE` keeps the flat position, not
  coordinates, unless only the last dimension changes (✓); `REDIM _RETAIN` keeps coordinates (✓, `v34`).
- Errors and events are serviced only at statement boundaries; `RESUME`/`RESUME NEXT` are statement-granular; a
  runtime error in one PRINT item skips the rest of the statement (`10` §2.1).
- Integer division or `MOD` by zero is **fatal** (critical error 11 from `qb_safe_idiv`/`qb_safe_mod`; not trappable,
  unlike QB4.5) (✓). Float division by zero gives IEEE infinity (✓). `CINT(40000)` raises a trappable error 6 (✓).
- One DATA blob for the whole program in source order.
- Emulated DOS memory is observable: SCREEN 13 at `&HA000`, SCREEN 0 at `&HB800`, BIOS keyboard buffer, DGROUP at
  segment `&H50`, `VARPTR`/`VARSEG` values, DAC ports, INT 33h mouse.
- Bit-exact library behaviour: `STR$`/PRINT number formatting, PRINT USING, `VAL`, the RND generator, `TIMER`
  quantisation, MBF conversions, screen-mode table, GET/PUT image format, INKEY$/`_KEYHIT` codes, file semantics.
- Part of the language is implemented in BASIC: the auto-included files (`beforefirstline.bi`, `aftermain.bas`,
  `afterlastline.bm`, color constants, `vwatch`) and `_IKW_` routines. The new front end must compile them.

## 5. Statement semantics worth knowing (measured)

Moved whole to `studies\archive\00-synthesis-completed.md` on 2026-11-09, under this heading. It holds the measured
facts of the families up to `v45`, closed to new facts since 2026-10-18; a later family's facts are its
recorded output and its line in `verification\README.md`. Code comments that cite `studies\00` §5 mean that
archived section (`AGENTS.md` working rule 7).

## 6. Bug-compatibility choices (all decided)

From the end of `09` and `10` §2.8, §3.2 and the measurements in §5. **All decided by the user on 2026-10-08**
(step 8 of `STATUS.md` "Next", `DECISIONS.md`), except where an earlier date is given. The rule applied: a
deterministic behaviour that changes results is **kept** (QB64pe programs rely on it, and the differential tester can
then expect equal output); a crash, memory corruption or failed compile is **fixed**. A difference from QB64pe is a
row in `DIVERGENCES-QB64PE.md`; a kept behaviour that differs from QuickBASIC 4.5 is a row in `DIVERGENCES-QB45.md`.

**Kept, as QB64pe:**
- Numbers: LONG and `_INTEGER64` overflow **wraps** (2026-10-03, D-001, D-002; also in the old compiler's default
  build, not its `-O2` build: `16` §8, `verification\v11_wrap_o2`); INTEGER arithmetic computed in 32 bits inside
  expressions (`i% + 1` gives 32768; Q-004); rounding half to even, with a DOUBLE narrowed to SINGLE before it is
  rounded into an INTEGER target (`d# = 2.5000001: x% = d#` gives 2, `l& = d#` gives 3); integer division by zero
  (`\ 0`, `MOD 0`) **fatal**, error 11 not trappable (Q-003).
- `CONST`: `^` right-associative (`CONST c = 2 ^ 3 ^ 2` is 512, 64 at run time; Q-008) and an integer-valued float
  typed `_INTEGER64`. **With a new compiler warning** for a `CONST` expression that chains `^` without parentheses
  (no effect on output).
- Control flow (`m2-control-flow-slice`): `RESUME NEXT` after an error in a `WHILE` condition loops forever; an
  error in an `ELSEIF` condition tests the placeholder value and is handled at the next statement; one `GOSUB` stack
  for the whole program (a SUB's `RETURN` consumes main's entry); a SUB called with a raising argument does
  nothing; a raising `CASE` item runs its body (as `IF`). `ON n GOTO` with n > 255 continues with the next statement
  and the static `SELECT CASE` copy (2026-10-07, Q-001, Q-002).
- Arrays (`m2-arrays-and-types`): a read with a bad index gives element 0's value; the value of a member-of-element
  store is evaluated before its index (so `ERR` reports the value's error); `LBOUND`/`UBOUND` typed `_INTEGER64`.
  Except: a member store into an element with a bad index **is skipped** (2026-10-07, D-004).
- Built-ins (`m2-core-builtins`; "for now" on 2026-10-08, final the same day): `HEX$` of a 64-bit expression that
  is not a place prints `""` for -1; `STRING$(n, "")` reads the first byte of the empty string (Q-007); `CSNG` of an
  integer and `VAL(s$, <integer type>)` not narrowed; a DOUBLE `ON n` narrowed to SINGLE before rounding (beyond
  LONG it raises 5); `_ROUND` and `VAL(…, _INTEGER64)` beyond the `_INTEGER64` range give its smallest value with no
  error.
- Decided before they were built, and now built: fixed-length strings start as NUL bytes (Q-005); `REDIM _PRESERVE` of several
  dimensions keeps each element's flat (column-major) position; `INPUT` prompts are string literals only (an
  expression prompt as an extension is in `SOMEDAY.md`).
- **Console comma zones exactly as QB64pe** (Q-006): a comma pads to a multiple of 10 columns on the Windows console
  and new-lines past `width - 10` (`libqb.cpp` `tab()`, measured); on the Linux and macOS console it prints **one
  space** (read, not run: console `PRINT` writes to `std::cout` without moving the page's cursor, so the text-screen
  code sees column 1). Window, graphics screens and files keep their 14-column (or 112-pixel) zones. The runtime
  tracks the console column itself instead of asking Windows, so a redirected program no longer hangs (D-011).
  Making it 14 everywhere is to be evaluated (`SOMEDAY.md`).

**Fixed (no compatibility value):** each is a row of `DIVERGENCES-QB64PE.md` (D-003, D-005 to D-014 from these
decisions, later ones from the changes that found them; the list that stood here until 2026-10-18 is in
`studies\archive\00-synthesis-completed.md`). Rejected by both compilers, so no register row, only a proper message: `ELSE` while an
inner `FOR` is open (the old one fails in C++), `CONST … \ 0` and `MOD 0` (the old compiler crashes) and
`CONST (-8) ^ (1 / 3)` (an internal compiler error).

The behaviors found by the `m2-numeric-types` measurements, and the state of their tests on 2026-10-09, moved to
`studies\archive\00-synthesis-completed.md` on 2026-11-29. Which test pins each choice is the "Pinned by" column
of its register row.

The full catalogue of about 45 accidental behaviours: `01` §11.3, `02` §9.2, `04` G.4; only the ones above have been
run. A newly measured oddity follows the same rule, without asking the user: a crash, hang, memory corruption or
failed build is fixed (a `DIVERGENCES-QB64PE.md` row); anything else is implemented as QB64pe does it and, if it looks
questionable, listed in `SOMEDAY.md` "QB64pe behaviours to review" (user, 2026-10-08, `DECISIONS.md`).

## 7. What can be dropped (implementation, not behaviour)

Moved whole to `studies\archive\00-synthesis-completed.md` on 2026-11-29. It listed the parts of the old compiler
not to carry into the new one, and the new compiler is built without them.

## 8. Runtime (libqb)

From `03` and `07` Session 7. 
- Leave alone: vendored libraries, `libqb\src` modules, the bit-exact units
(`rounding.h`, `qbs_str.cpp`, `qbs_val.cpp`, PRINT USING, RND, number parsers). 
- Fix early, low risk: `#define int32` macros leaking everywhere; the 892 `static` locals that make functions non-reentrant (`SUB _GL` and event handlers
re-enter). 
- Redesign later (planned for M6, a `SOMEDAY.md` row since `DECISIONS.md` 2026-10-28): the error model (`error()` returns, every function early-outs, a trapped error calls `QBMAIN` recursively and never unwinds), the moving string heap, flag-based thread synchronisation. The IR models "statement may raise; resume point here" explicitly so the error model can change without touching the front end.

## 9. Built-in table

`tools\builtins\extract_builtins.py` → `tools\builtins\builtins.json` (`10` §3; rerun when the reference clone moves):

- 455 registrations, 404 distinct names, 289 functions and 166 subs; 172 use the `specialformat` mini-language,
  28 are stubs. Argument and return types decoded for every entry.
- 86 names are also handled by hand in `qb64pe.bas` (type-generic math, variadic `_MIN`/`_MAX`/`_CLAMP`/`_IIF`,
  `_MEM*`, `VARPTR`, `LBOUND`/`UBOUND`, statements with their own parsers such as PRINT, INPUT, OPEN, GET/PUT,
  LINE): these need code, not just a table row.
- The constants of the auto-included BASIC files (`_TRUE`, `_FALSE`, color constants) are in the table under
  `auto_include`.
- **Used by `sema`** since `m2-core-builtins` (2026-10-08): the supported built-ins are rows `(name, Rule)` in
  `crates\sema\src\builtins.rs`; the table gives slots, optional masks, required suffixes and plain return types,
  and a rule overrides it where the old compiler special-cases a function. **Facts of the table found wrong by
  measurement** (§5, `verification\v20_*`; the table is not edited, the rule says so): `CLNG` returns LONG (table:
  INTEGER); `ASC` takes two arguments (table: one slot); `LBOUND`/`UBOUND` are `_INTEGER64` (table: LONG); `ERR` is
  LONG (table: `_UNSIGNED LONG`); `ABS`, `INT`, `FIX`, `EXP` and the float functions are typed by their argument
  (table: `_FLOAT` or any-numeric); `VAL` returns a number (table: STRING) and takes a type name as its second
  argument; `_FLOAT` slots pass the argument in its own type, not converted.

## 10. Testing position

How the new compiler is tested, tier by tier: `crates\README.md`; each test set and its counts: its `tests\*\README.md`; 
- when each run happens: `AGENTS.md` working rule 6; 
- the old compiler's baseline: `baselines\README.md`; 
- the runner and how it runs the old compiler's programs (`QB64PE_NOPROMPT=y`, fatal errors read from the output): `tools\legacy_tests\README.md`. The position as written on 2026-10-03, with the plan of R11's test layers, is in `studies\archive\00-synthesis-completed.md`.

## 11. Other repositories and sources: conclusions (reviews archived)

What may be taken from other projects is `AGENTS.md` working rule 3. The reviews behind these verdicts are closed and kept
in `studies\archive\` (`11`–`14`, plus the measurement scripts); nothing in the active plan needs them.

| Source | Conclusion |
|---|---|
| `qb64pe-vscode` (community extension) | Reference only, nothing copied. Its regex-based checks can flag code the compiler accepts, which our design avoids. Its feature list is a parity checklist. |
| `vscode-qb64fresh` (the user's extension) | Not the base (written fresh instead); small self-contained pieces may be taken after reading them in full. Lessons: one structured output parser, not a list of known messages; one file per concern. |
| QB64Fresh (the user's earlier Rust rewrite) | Not a base: matched QB64pe output on 19 of 331 tests; front end not lossless, IR name-based. Taken: its 261 `runtime_comparison` BASIC programs (recorded against the old compiler at the start of M2), small pieces per working rule 3, and process lessons: measure against `qb64pe.exe` from day one; one layer at a time; no special cases for one program; no status claims without measurements. |
| `rewrite-decision.md` (earlier external review) | Advised against an empty-repo rewrite; considered and overruled 2026-10-02 (`DECISIONS.md`). |
| FreeBASIC (`..\FreeBASIC`, GPL/LGPL) | No code. More modular than QB64pe but single-pass with a symbol-aware lexer: not a front-end model. Useful for runtime-call tables, defined C output (`-fwrapv`), lowering notes, test conventions (`16`, panel-reviewed). |
| QB64pe wiki | Primary documentation source. Fetched 2026-10-02 with `tools\wiki\fetch_wiki.py` (1,124 pages, git-ignored cache). No licence stated: local reference only until the maintainers are asked. |
| Microsoft QuickBASIC manuals (text, on `<share>`) | Best source for QB4.5 questions; copyrighted, never commit. |
| `docs-new-2` branch (internals docs on the user's QB64pe fork) | A map for M3/M5, never a spec: 5 of 13 checked explanations were wrong. |

In every case: the wiki, manuals and docs are hypotheses; `qb64pe.exe` is the answer.

## 12. Open questions and next steps

Kept in one place, `STATUS.md`.

## Document map

| Doc | Content |
|---|---|
| `03` (`-qb64rust`) | This repo's runtime library as it is now: what differs from QB64pe's, where the code is, units and flags, and what is left to do (§9.2) |
| `03` (`-qb64pe`) | QB64pe's runtime library: error model, strings, screen modes, graphics, files, input. The two keep the same section numbers. §10's settled items are in `archive\03-runtime-library-completed.md` |
| `47` | The next big wins, and the gaps against QB64pe, FreeBASIC, other modern BASICs and modern languages (2026-11-09): reach first, then real programs and what the ports found, then editor rows, fuzzing and build time; the panel's view and three questions. Open until the user answers question 2's order. Its finished parts are in `archive\47-next-wins-review-completed.md` |
| `48` | Language features of Python, C/C++, Rust, Go and JavaScript beside QB64Rust's (2026-11-11): a language table, a tooling table and what stands out; then each missing feature with the case for and against adding it, and the panel's view. The other languages' cells are from general knowledge. Its parts on what is built (the web target, enums, lists and maps, modules, macOS, string interpolation, `TRY`/`CATCH`, Unicode strings, the package manager) are in `archive\48-language-feature-comparison-completed.md` |
| `50` | QB64 library collections (2026-11-15): the Libraries Pack, Toolbox64, QB64_GJ_LIB and Steve McNeill's Toolbox; the bugs they found (a header beside a `$USELIBRARY` file, fixed by `v58_u27`; a SUB and FUNCTION of one name in a library block, fixed 2026-11-22); and a better way to use libraries than `$USELIBRARY` (dependencies per project, pinned). The standard library moved to `52`. Its questions are answered, and modules and dependencies per project (§6.4 step 1) are built; active for the editor's part (step 2), a dependency's C or C++ part, and step 3. Its finished parts are in `archive\50-libraries-pack-and-standard-library-completed.md` |
| `51` | Web and mobile targets (2026-11-15): QBJS compared (a subset, parameters by value); the ways to the web (Emscripten, its JavaScript output, Cheerp, plain `clang`, emulators, a Rust runtime, our own JavaScript), recommending the same C++ and libqb built with Emscripten; what blocks it (libqb's platform check, thread flags relying on x86 memory order, fixed-function OpenGL, 64-bit `_OFFSET`); what hosting a WebAssembly build needs; the 4158 console verification programs under Node as the first test; phones through the web build first, with Civil War Strategy worked through. The web target (W0 to W2) is built and M9 closed on 2026-11-28; the phone steps are not built (`SOMEDAY.md`, group `wasm`). Open until the user answers question 5, where built games must run. Its built parts are in `archive\51-web-and-mobile-targets-completed.md` |
| `52` | A standard library for QB64Rust (2026-11-16, split out of `50`): what QB64 programs need and the language lacks, with where the four library collections provide it today (process capture, lists and maps, JSON, dates, formatting, string helpers, arguments, paths, whole-file reads, sorting, SHA-256, INI files); three ways to provide it (built-in words, our own BASIC library, others' libraries). Decided 2026-12-06: a set of modules written fresh and shipped with the compiler; lists and maps are in the language. Its questions are in `archive\52-standard-library-completed.md`. Its first module, `Text`, is built; active for the modules that are not begun |
| `53` | Libraries of other languages (2026-11-17): what `DECLARE LIBRARY` can and cannot pass; three kinds of foreign library (C's calling convention: C, C++, Rust, Go; a runtime to embed: Python, Lua, JavaScript, .NET, Java; JavaScript as the web target's host); Python in three stages (a library over its C API, Python per project, a foreign-object type); a ranking that puts stronger C interop first and Python second. Nothing built. Its four questions answered 2026-12-06: a Python folder is allowed, the probe waits, C interop comes first, a foreign-object type is the last planned extension (`SOMEDAY.md`, group `foreign-libraries`) |
| `54` | Review of our QBJS fork (2026-11-19). Moved to `..\basic-renaissance\19-qbjs-fork-review.md` on 2026-11-19 (user; `DECISIONS-SMALL.md`) |
| `55` | Making the editor feel like BASIC (2026-11-25): what is hard in the extension today (nothing visible, no help, no examples, F5 debugs); five mockups in `55-mockups\index.html` (a QB64 side panel, help beside the code, a walkthrough, a home page, the program running beside the code); the panel recommends the first three as one change, in the one extension. Questions 1 to 4 answered 2026-11-25; the side panel was then set aside on a branch (2026-11-26). A table says what the extension and the IDE (`..\qb64rust-ide`) each have of the mockups. Open until the user answers questions 5 to 7. Questions 1 to 4 are in `archive\55-editor-experience-completed.md` |
| `56` | QuickBASIC 4.5's manual against QB64Rust (2026-11-29): its help file decoded and read; 32 differences, 27 of them measured with QB 4.5, QB64Rust and QB64pe (QB64pe gives QB64Rust's output) and entered as `DIVERGENCES-QB45.md` Q-040 to Q-066 (literal and `CONST` typing, missing error 5s in `INSTR`, `MID$`, `SPACE$`, `PRINT USING`, `COLOR`, `WIDTH`, `FIELD` after `CLOSE`, `ON ERROR GOTO 0` in a handler, what compiles); nine places where the manual is wrong. The argument error 5s are built as the fix `quickbasic-argument-errors` (2026-11-29); the `COLOR` and `WIDTH` limits wait for a QB 4.5 group of the extensions switch (`SOMEDAY.md`). Open until the user answers its last question, whether to keep the help decoder |
| `58` | The QB64pe wiki against our language reference (2026-12-02): the wiki cache's 1,124 pages paired with our 549 words, no wiki text copied. Two pages missing (`_ENCODEURL$`, `_DECODEURL$`); no page on operators, literal prefixes or exponents; no tables of key codes, code page 437, the types or C types. Many pages thin: 15 Windows-only words say nothing of Linux, and the option words of `DRAW`, `OPEN COM`, `_LOADIMAGE`, `_SNDOPEN` and `_LOADFONT` are missing. Two `SOUND` claims disagree, to be measured. R8, a summary and a Microsoft documentation link per OpenGL routine on the `_GL` page, decided 2026-12-02. R1 built 2026-12-02. Moved to `archive\` on 2026-12-03, when the user answered §6: the reference stays a description, gains a glossary of BASIC terms, and the wiki cache stays |
| `59` | A guide beside the language reference (2026-12-03): what the existing documents leave out (teaching, "how do I …?", working advice); a cookbook, a tutorial to a small game, and topic guides, each program tested as the reference's examples are; where it lives (`docs\guide\`, built into the website, recommended); cookbook first. Its questions answered 2026-12-03 (all as recommended, the tutorial for someone who has never programmed). The cookbook (28 recipes) and the tutorial (10 chapters) are built; six topic guides are proposed as the OpenSpec change `guide-topics`, not begun. Active until the topic guides are built |
| `60` | Weaker ways and better ones, for the reference's pages (2026-12-03): 42 candidate notes, 22 old words with a clearer way (`GOSUB` → `SUB`, `FIELD` → `TYPE` with `GET`, `PCOPY` → `_DISPLAY`) and 20 traps (`INPUT` splits at commas, `RND` without `RANDOMIZE`, `INT(x + 0.5)`), each with its source page or marked as needing a probe program; nothing built; questions for the user in §6, among them whether a note may name a better way that needs an extension |
| `61` | A playground, running programs in a web page (2026-12-04): six options for the user to choose among, an interpreter of the IR in Rust built once with libqb's wasm build, WebAssembly emitted from the IR, QBJS's JavaScript way, the C++ compiler in the page, examples built ahead of time, and compiling on a server, with the front end in the page as an addition to any; a measured build cost (Rust's standard library links into a threaded Emscripten module only with `-Zbuild-std`); a wasm build takes 3.5 to 4.4 s and is 0.8 to 1.4 MB; what generated C++ uses of libqb (93 functions, 10 header functions, 2 macros, about 80 globals in five programs); the interpreter's steps: the front end in the page, then a spike on the 22 programs of the wasm slice; nothing built; questions for the user in §7, open |
| `62` | Modules, Unicode strings and collections, one design (2026-12-04): everything is a value (lists and maps copied on assignment, never null); one string type of bytes with UTF-8 literals and character functions in a `Text` module; one text encoding per program, code page 437 by default; `LIST OF` and `MAP OF` as built-in types, maps in insertion order; a module is one file with `MODULE` and an `EXPORT` list, names always written `Module.Name`; the dot's order of lookup; build order modules, collections, then strings in three stages, decided 2026-12-06. Modules (`MODULES`) and lists and maps (`COLLECTIONS`) are built, and their designs and the questions are in `archive\62-modules-strings-collections-completed.md`. Unicode strings are built in three OpenSpec changes, `utf8-strings`, `utf8-screen` and `utf8-input`. Moved to `archive\` on 2026-12-12, when `utf8-input` was archived; the open points of its §9 are rows of `someday\language.md` |
| `63` | Language features that would simplify Civil War Strategy (2026-12-12): patterns counted in the game's 11,103 code lines; what is built and unused there (`CALLPARENS` for 1,191 `CALL` statements, a side as an enum); seven new features ranked, first a declaration with a value (848 local `DIM` lines), `+=` (246 lines) and `RETURN value`; a typed index in place of the parallel arrays, Claude's idea, not designed; nothing built; questions for the user in §6 |
| `64` | Parameters, results and jumps in the edition `next` (2026-12-13): the main decisions (arguments are copies, `BYREF` at the header and the call, `RETURN` gives a FUNCTION's results, SUB and FUNCTION stay, `EXIT SUB` and `EXIT FUNCTION` stay, `GOSUB` is off); what Go, Rust, C#, Swift, Python, TypeScript, C++, Zig, Visual Basic, True BASIC and FreeBASIC do, also for run-time errors; every argument is copied at every call. Answered; active until the OpenSpec changes `parameter-passing` and `return-value` are built |
| `65` | References between records, the data model of `next` (2026-12-16): Civil War Strategy's parallel arrays measured (1,343 uses of the arrays of sides, armies and cities; 89 lines that index one by another), how records refer to each other in other languages, and a design: `REF TYPE` for a record that is shared and not copied, `c.owner.cash`, `OR NOTHING`, counted references with a collector for circles, tried on paper on three programs; the designs not proposed (`CLASS`, a mark at each use, tables, typed indexes); answered, and built as the extension `REFTYPES`. Moved to `archive\` on 2026-12-18 |
| `66` | What `just merge` does, and what each part costs (2026-12-16): the order of a run, each step's time, place and who uses its result, from the merge of 2 h 55 min at `b095cdd2`; the C++ builds of the suites and Microsoft Defender's scanning in the suites VM, since turned off for our folders, were the largest costs; what the pass cache leaves; proposals in §7, open |
| `67` | A language specification for QB64Rust (2026-12-17): which BASICs have one (VBA, Visual Basic .NET, Full BASIC), what we have and what is missing, a design for the edition `next` (14 core chapters, a tested grammar, numbered rules), a sample chapter on expressions, and eleven behaviors of `next` it puts up for a ruling, weighed by Kemeny and Kurtz's design rules, the ECMA standards and what other languages do; open |
| `68` | What other languages' standard libraries include (2026-12-17): a matrix of 30 features across every language of `docs\rules\panel.md` rule 4, how common each is, which libraries are best, and the order for ours; answered |
| `69` | How numbers work in `next` (2026-12-18): today's wrong answers, what other languages do, five rules, what their checks cost in speed; answered and built, in `archive\` |
| `70` | What Crescent Software's tools teach us (2026-12-20): QB Plus, P.D.Q., QuickPak Professional, Cross Reference and Graphics QuickScreen, their source and manuals; a profiler, routines and forms that run one step per pass of the program's loop, indexed sorts, errors as values, a report of what pulls each runtime part in, a call hierarchy, "extract SUB", typed and calculated form fields; open |
| `71` | Databases (2026-12-20): how programs kept data from QuickBASIC's record files through dBASE, FoxPro, Paradox, Btrieve, PDS's ISAM and Visual Basic's Jet to SQLite and the SQL servers; what QB64Rust has; what 14 languages ship; an order (SQLite, then PostgreSQL, MySQL, ODBC and `.dbf` files on request), all as packages; what `[dependencies]` and the language must offer first; open |
| `73` | The IDE (2026-12-21): a pointer to the IDE's own study, `..\qb64rust-ide\docs\studies\01-the-ide.md`, and the table of what this repo supplies for the IDE (semantic tokens, the examples as a list, plain messages, a release an installer can use); why an IDE and the ways to build one are in `archive\72`; open |
| `74` | An MCP server, `qb64rust mcp` (2026-12-21): the three MCP servers for QB64pe (grymmjack's TypeScript and bash servers, a740g's wiki server) and what they teach, `gopls mcp` as the model, what QB64Rust already has, eight tools for a first step and two for a second, the protocol by hand without `rmcp`; open |
| `75` | Other new compilers for the QB64 dialect (2026-12-21): QBX64 (QB64pe's own C++20 rewrite), QBNex, QBooster and LinBASIC beside QB64Rust, what changed since `archive\44`, their extensions beside ours, what to take (a one-thread browser build after QBooster, QB64 and QB 4.5 behaviors to check, QBX64's tests as inputs), and how working rule 3 should treat them; open |
| `76` | Exceptions and error values (2026-12-25): the difference, how 11 languages, five other BASICs and FreeBASIC handle run-time errors, what `ON ERROR` cannot do in `next`, six options for `next` held against BASIC's principles, and what a `TRY` block takes to build; answered |
| `77` | Errors and bugs in `next` (2026-12-26): five options from today's `CATCH` to named errors, marks on calls and error values, what BASIC's authors and other languages' designers say of them, `FINALLY`, and how `TRY` covers `ON ERROR` and `RESUME`; `CATCH` takes everything (chosen); answered, `FINALLY` to be built |
| `78` | Native code generation and program size (2026-12-26): what fills an executable on Windows and on the web, trials without C++ streams and with `-Os` and `-Oz`, Cranelift, LLVM and an interpreter beside the C++ back end, a smaller toolchain, and what each means for the web and phones; open |
| `79` | Changing a variable by an amount (2026-12-30): what is wrong with `x = x - n` and with `x -= n`, counted in Civil War Strategy; what BASIC's authors and 16 other languages do; eight options, among them `INCREASE x BY n`, a word for the old value, and shorter names; answered, left as it is for now |
| `archive\` | Closed documents, read only when needed (`AGENTS.md` working rule 7); what each holds: `archive\README.md`. Among them: the old compiler's front end (`01`), code generation (`02`), the rest of the IDE and debugger (`04`), its build (`05`), the reviews and studies `35`–`40`, the closed study gaps (`10`: DIM family, PRINT/INPUT/WRITE, built-in table), FreeBASIC (`16`), VS Code parity (`06`: the IDE's features mapped to LSP, DAP, tasks and settings; what is left is in `SOMEDAY.md`), the first expert panel (`07`, its R1–R13 summed up in §2), the claims checked in M0 (`09`), the extension's testing and practices (`17`, `18`), the prior art of `value-trace` (`42`), the modern languages' tools (`43`, its open items in `47` §6), the QB64 projects on GitHub (`44`), the process-reset proposal (`41`, its P5–P7 postponed), the release of 0.4.0 (`57`) and the QB64pe wiki against our reference (`58`) |

Decisions taken on the basis of these documents are logged in `DECISIONS.md`.

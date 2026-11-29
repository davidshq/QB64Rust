# Roadmap: completed milestones

The milestones that are done, moved out of `ROADMAP.md` on 2026-10-27 as they were when each was declared done.
`ROADMAP.md` was deleted on 2026-11-28, when its last milestone, M9, moved here (`DECISIONS.md` 2026-11-28). What
comes next is in `STATUS.md` and `SOMEDAY.md`.

## Purpose

Moved from `ROADMAP.md` as it stood on 2026-11-28.

**A QB64 for anyone**: a QB64 programmer installs one thing, on Windows or
Linux, and has an editor, a compiler and a debugger for the QB64pe 4.7.0 dialect, with no QB64pe
installed. The project is done when that is true on both platforms. macOS was the third platform, milestone M8.
It was postponed to `SOMEDAY.md` on 2026-11-07 (`DECISIONS.md`). `UPSTREAM.md` stays as the record of QB64pe's bugs found here; offering them to QB64pe blocks nothing (user, 2026-10-27).

## M0. Baseline: done

- [x] The old compiler builds on Windows
- [x] Windows runner for the QB64pe test suites; baseline recorded (`baselines\`)
- [x] Dialect settled; study gaps closed (`study\09`, `study\10`)

## M1. VS Code extension on the old compiler: done

- [x] Highlighting, build and run, diagnostics from `-z`, formatting through `-y`, CP437 by default (`vscode\`)

## M2. Front end: done

Done when: a lossless parser with recovery reads the whole language with no false syntax error on any program the
old compiler accepts (corpus, upstream tests, `qbasic_testcases`, its own sources), with resolution, a type
checker and a thin language server.

The criterion is met (2026-10-12): tier 1 runs the front end over all four input sets with an exact round trip,
and its shrink-only lists hold no false error and no parse gap (`tests\known_false_errors.list`,
`tests\known_parse_gaps.list`: both empty). What the checker and the code generator do not cover yet is marked
"not supported yet", never a false error; those constructs are work of M3 and M4.

- [x] Golden corpus (`tests\corpus\`)
- [x] Rust workspace and an end-to-end slice (`crates\`)
- [x] Procedures and error handling
- [x] Upstream tests as inputs (`tests\upstream\`)
- [x] Control flow, operators and constants
- [x] Static arrays and `TYPE`
- [x] Parser breadth: every accepted program parses, no false error
- [x] Core built-ins, `SELECT CASE`, `ON … GOTO/GOSUB`
- [x] Thin language server (`qb64rust lsp`)
- [x] The numeric types, `_BIT`, fixed-length strings; the differential tester (`tests\differential\`)
- [x] Built-in statements and functions by demand; the call-site check (`tests\callsite\`)
- [x] The demand report (`qb64rust --report unsupported`) and tests of the test runner
- [x] The screen-state check (`tools\screen\`)
- [x] Default types, `COMMON`, dynamic arrays, arrays in procedures, array parameters, the rest of `TYPE`, member
      arrays
- [x] `$CONSOLE` (a program built with a console and a window), `$SCREENHIDE`, `$SCREENSHOW`; `_DEST`, `_SOURCE`,
      `_CONSOLE`, `_ECHO`
- [x] The rest of the same step, in the wider scope of `DECISIONS.md` 2026-10-12: the window built-ins of the
      upstream `glut` tests as compiled, never-run code; the constants of the auto-included file (`_TRUE`,
      `_FALSE`); the precompiler flags in `$IF`
- [x] The step's closing runs (the two full suites with the new compiler), its documents and CI after the push
      (group 7 of `m2-console-screenhide`)

## M3. Code generation to the existing ABI: done

Done when: the compiler emits the `qbx.cpp` fragments, links with libqb and passes the expected-output and
differential tests; programs without `$CONSOLE:ONLY` are checked by their screen state.

The criterion is met; M3 was declared done at the merge into `main` that took `m3-constant-evaluation` (pull
request 9; user, 2026-10-18, tenth review `study\35` §3 item 1). The areas it had left are now M4's, below.

**M3's steps** (user, `DECISIONS.md` 2026-10-12, and one row per later step; moved here from `STATUS.md` on
2026-10-28). Done, each archived under
`openspec\changes\archive\` with its `tasks.md` and `design.md`; its measurements in `study\00` §5; what stayed
marked in `SOMEDAY.md` ("Deferred QB64pe features"):

| Step | Change (archive folder) | What it brought |
|---|---|---|
| 1 | `2026-10-12-m3-window-output` | a program with a window; text-screen, drawing and pacing statements; screen functions |
| 2 | `2026-10-13-m3-get-put-bload` | graphics `GET`/`PUT`, `DEF SEG`, `BLOAD`/`BSAVE`, `TAB`, `SPC`, labels named like a SUB |
| 3 | `2026-10-13-m3-sound` | `SOUND`, `PLAY`, `BEEP`, `$EXEICON`, a template after `CALL`; the whole game builds |
| 4 | `2026-10-14-m3-console-files` | `PRINT USING`, random and binary files, `FIELD`, `LSET`, `RSET`, `_IIF`, `_MIN` … `_ROR` |
| 5 | `2026-10-14-m3-scripted-game` | Civil War Strategy's screens in a scripted game (`g12_game`) |
| 6 | `2026-10-14-m3-images-fonts-mouse` | images, colours, fonts, the mouse |
| 7 | `2026-10-14-m3-mem` | `_MEM` and its statements, `MKI$` … `_CV` |
| 8 | `2026-10-14-m3-asserts-debug-zlib` | `$ASSERTS`, `_ASSERT`, `$DEBUG`, checksums, compression, base64, `SYSTEM n`, the licence file |
| 9 | `2026-10-14-m3-redim-retain` | `REDIM _RETAIN`; D-018 |
| 10 | `2026-10-15-m3-typefields` | `$UNSTABLE:TYPEFIELDS`, member markers, `_DYNAMIC` member arrays; the arrays used after a marked declaration (`DECISIONS.md` 2026-10-14, item 1) are no longer named by the demand report |
| 11 | `2026-10-15-m3-whole-array-assign` | whole-array assignment `a() = b()` |
| 12 | `2026-10-16-m3-declare-library` | `DECLARE LIBRARY` in its four forms on Windows; D-023 and D-024 not built |
| 13 | `2026-10-16-m3-measured-copies` | what owner types copy after an error done QB64pe's way where no memory is misused (`v38`); D-019, D-021, D-022 narrowed |
| 14 | `2026-10-16-m3-divergence-trace` | the run-time trace of divergences (`QB64RUST_DIVERGENCES`), checked by the runner and the CLI tests |
| 15 | `2026-10-16-m3-old-wording-notes` | the old compiler's wording as a note after an error, from recorded output |
| 16 | `2026-10-16-m3-sound-handles` | `_SNDOPEN`, the `_SND*` family, `_MIDISOUNDBANK`, `_WAVE`: every name of the audio part; `_MEMSOUND` run |
| 17 | `2026-10-17-m3-versioninfo` | `$VERSIONINFO`: the version resource and manifest byte for byte; a compile error where the old build fails or its executable cannot start |
| 18 | `2026-10-17-m3-arraycopy` | `_ARRAYCOPY` in its six forms, member arrays included; D-004 widened, D-025 |
| 19 | `2026-10-17-m3-events` | `ON TIMER`, `ON KEY`, the switches, `_FREETIMER`, `KEY ON`/`OFF`/`LIST`, `KEY n, text$`; `STRIG` left for device input |
| 20 | `2026-10-17-m3-errorline-chr-const` | `CHR$` in a `CONST`, `_ERRORLINE`, `_INCLERRORLINE`, `_INCLERRORFILE$`, `_ERRORMESSAGE$`; the line of a joined line |
| 21 | `2026-10-17-m3-network-embed` | the network functions and `_SOCKETS_`, `$EMBED` and `_EMBEDDED$`, the URL functions, `afterlastline.bm` |
| 22 | `2026-10-18-m3-constant-evaluation` | the `CONST` evaluator in full: `_FLOAT` in software, its lanes and typing by text, every function (math functions certified, else D-026), suffixed constants, the auto-included constants, `$COLOR`; the dependency `astro-float-num` |

- [x] The slice links with libqb and runs (since M2's first slice)
- [x] A program with a window is built (`$CONSOLE` without `:ONLY`, since M2's last step)
- [x] A program with a window as its only output (no `$CONSOLE` at all); the text-screen statements (`SCREEN`,
      `CLS`, `COLOR`, `LOCATE`, `WIDTH`, `VIEW PRINT`), the drawing statements (`PSET`, `PRESET`, `LINE`,
      `CIRCLE`, `PAINT`, `DRAW`, `VIEW`, `WINDOW`, `PALETTE`, `PCOPY`), pacing (`_LIMIT`, `_DELAY`, `SLEEP`,
      `_DISPLAY`) and the functions `INKEY$`, `CSRLIN`, `POS`, `POINT`, `SCREEN`, with screen programs that pass
      on `tests\corpus\slice.list` (`m3-window-output`)
- [x] Graphics `GET` and `PUT`, `DEF SEG` with `BLOAD`, `BSAVE`, `PEEK`, `POKE`, `VARPTR` and `VARSEG` on arrays
      in conventional memory, `TAB` and `SPC`, labels named like a SUB, `_RGB32`, `_RGBA32`, `_FULLSCREEN`,
      `DATE$`, `TIME$`: what Civil War Strategy needs to build apart from sound (`m3-get-put-bload`)
- [x] Data files beside a corpus program (`<name>.files\`); five more programs cut from the game, three of them
      loading its pictures with `BLOAD`
- [x] Sound (`SOUND`, `PLAY` as statement and function, `BEEP`) with the audio part of libqb, checked without
      noise by what a program can observe (the queue, the waits, the errors); `$EXEICON`; a built-in statement
      with a template after `CALL` (`m3-sound`)
- [x] Civil War Strategy compiles with no diagnostic and builds (`m3-sound`; `tests\programs\README.md`, stage 2)
- [x] Civil War Strategy's screens match in a scripted game (`tests\programs\README.md`, stage 3): a copy with
      listed edits plays two turns from a keys file, 23 states compared; the screen-state check's keys file
      gained `prompt` and `state` (`m3-scripted-game`)
- [x] The image built-ins that run (`_LOADIMAGE`, `_PUTIMAGE`, `_MAPTRIANGLE`, the colour functions, …), fonts,
      the mouse fed by mouse steps of a keys file, 12 screen programs; `_SCREENIMAGE`, `_CLIPBOARDIMAGE`,
      `_PRINTIMAGE`, `_DEPTHBUFFER` and `_MOUSEMOVE` compiled and never run (`m3-images-fonts-mouse`)
- [x] `_MEM`: the type, the blocks of references, addresses, new memory and images, `_MEMGET`, `_MEMPUT`,
      `_MEMFILL`, `_MEMCOPY`, `_MEMFREE`, `_MEMEXISTS`, `_OFFSET`, every runtime error 300 to 313; `MKI$` …
      `_CV`; `_MEMSOUND` compiled and never run (`m3-mem`). Upstream 153 to 174 of 279
- [x] `$ASSERTS`, `$ASSERTS:CONSOLE`, `_ASSERT`; `$DEBUG` without the IDE's debugger (`DIVERGENCES-QB64PE.md` D-017);
      `_ADLER32`, `_CRC32`, `_DEFLATE$`, `_INFLATE$`, `_BASE64ENCODE$`, `_BASE64DECODE$`; `END n` and `SYSTEM n`;
      `-f:GenerateLicenseFile` (`m3-asserts-debug-zlib`). Upstream 174 to 186 of 279
- [x] `REDIM _RETAIN`, the elements kept by their indexes, for every kind of element and array; a `REDIM` with a
      FUNCTION in a bound that redims the same array no longer crashes (`DIVERGENCES-QB64PE.md` D-018)
      (`m3-redim-retain`). Upstream 186 to 193, now of 286 (the seven left `deferred.list`)
- [x] `$UNSTABLE:TYPEFIELDS`: the `_DYNAMIC`/`_STATIC` member markers; `_DYNAMIC` member arrays of variables,
      elements and nested values, their copies, `_MEM`, and whole arrays of their types in files; `DIVERGENCES-QB64PE.md`
      D-019 to D-021 (`m3-typefields`). Upstream 193 of 286 to 290 of 383 (the programs that needed it left
      `deferred.list`; the 21 left there need whole-array assignment or `_ARRAYCOPY`)
- [x] Whole-array assignment `a() = b()`: arrays and member arrays (plain and `_DYNAMIC`) of every element type and
      place, arrays of owner types, with the old compiler's compile-time and run-time checks; a type suffix on both
      names stays marked; `DIVERGENCES-QB64PE.md` D-004 widened and D-022 (`m3-whole-array-assign`). Upstream 290 of 383 to
      310 of 399 (16 programs left `deferred.list`; the 5 left need `_ARRAYCOPY` or, `t001`, a plain scalar beside
      an array typed by `DIM … AS`)
- [x] `DECLARE LIBRARY` in its four forms on Windows (plain, `STATIC`, `DYNAMIC`, `CUSTOMTYPE`): the old
      compiler's lookup, `nm` linkage, C++, calls and start-up errors 259 and 260; the forms whose C++ fails with
      the old compiler are rejected before the C++ (`m3-declare-library`; D-023 and D-024 proposed and not
      built). Upstream 310 to 318 of 399; CI's upstream list runs from the clone
- [x] The answers of 2026-10-16: what owner types copy after an error, QB64pe's way where no memory is misused
      (`m3-measured-copies`; D-019, D-021, D-022 narrowed); a run-time trace of the divergences that the runner
      checks (`m3-divergence-trace`); the old compiler's wording as a note after an error (`m3-old-wording-notes`)
- [x] Sound handles: `_SNDOPEN`, the `_SND*` family, `_MIDISOUNDBANK`, `_WAVE` (every name of libqb's audio part
      has a row), checked without a sound heard; `_MEMSOUND` run (`m3-sound-handles`). Upstream 318 to 325 of 399
- [x] `$VERSIONINFO`: the version resource and manifest byte for byte, beside `$EXEICON`'s icon; a compile error
      where the old compiler's build fails or its executable cannot start (`m3-versioninfo`). Upstream 325 to 328
      of 399
- [x] `_ARRAYCOPY` in its six forms, for arrays and member arrays (plain and `_DYNAMIC`) of numbers, `_OFFSET` and
      strings, with the old compiler's checks, order and libqb call; `DIVERGENCES-QB64PE.md` D-004 widened and D-025
      (`m3-arraycopy`). Upstream 328 to 332 of 399 (`deferred.list` holds `t001` alone)
- [x] The console programs of the corpus that waited: `PRINT USING`, `GET` and `PUT` on a random or binary
      file, `FIELD`, `LSET`, `RSET`, `LOCK`, `UNLOCK`, `EXIT SELECT`, `_IIF`, `_MIN`, `_MAX`, `_CLAMP`, `_SHL`,
      `_SHR`, `_ROL`, `_ROR`, and `CHAIN` and `LPRINT` compiled and never run (`m3-console-files`). No program
      of the corpus that the old compiler accepts is held back any more

The areas built from the unsupported report at the close of `m3-arraycopy`:

- [x] Event handlers and switches (`ON TIMER`, `ON KEY`, `TIMER ON`, `KEY(n) OFF`, and the related event forms),
      including dispatch through the existing runtime: handlers with a label or a SUB, numbered timers and
      `_FREETIMER`, `KEY ON`/`OFF`/`LIST` and `KEY n, text$`; `PEN`, `COM`, `UEVENT` real errors (`m3-events`).
      Upstream 332 to 336 of 399. `STRIG` events go with device input, below
- [x] Networking: clients, hosts, connection addresses and status (`_OPENCLIENT`, `_OPENHOST`,
      `_OPENCONNECTION`, `_CONNECTED`, `_CONNECTIONADDRESS$`, `_STATUSCODE`); the `_SOCKETS_` flag, which `$DEBUG`
      sets too, and QB64pe's `afterlastline.bm` compiled from a copy of the file (`_ENCODEURL$`, `_DECODEURL$`
      and libqb's helper) (`m3-network-embed`, with the next item). Upstream 339 to 347 of 399
- [x] Constant evaluation: `_FLOAT` arithmetic to the bit, the evaluator's three lanes and its typing by text,
      every function of its list (the math functions certified, else correctly rounded, D-026), suffixed constant
      references, the remaining constants of QB64pe's auto-included file, `$COLOR:0` and `$COLOR:32`
      (`m3-constant-evaluation`; `CHR$` with `m3-errorline-chr-const`). Upstream 347 to 356 of 399
- [x] Embedded resources (`$EMBED`, `_EMBEDDED$`), including their use for MIDI sound banks
      (`m3-network-embed`; each file stored as it is)

## After M3: the compiler in use

The first point at which someone would choose this over QB64pe (user, 2026-10-18, tenth review `study\35` §3
item 1). Three changes, in this order, before the work of M4 goes on:

- [x] Plain copy of QB64pe's `internal\c` into this repo at the reference clone's commit (`DECISIONS.md`
      2026-10-02 and 2026-10-09)
- [x] The extension's diagnostics on save from the new compiler instead of `qb64pe -z`: columns and several
      errors per run (`DECISIONS.md` 2026-10-02)
- [x] The extension published as a `.vsix` (`vscode-v0.2.0`, 2026-10-19)
- [x] The verification families run against the new compiler as a suite, so their recordings become regression
      tests and a change no longer writes slice programs by hand for forms a family covers (tenth review
      `study\35` §3 item 2, user 2026-10-18; `verification-compare`, `tests\verification\`)

## M4. Parity: done

Done when: the corpus and the upstream tests in reach match, and `qb64pe.bas` compiles with no diagnostic
(`DECISIONS.md` 2026-10-18; running the compiler built from it against the suite is in `SOMEDAY.md`).

The compile half of the criterion is met: since `m4-qb64pe-builtins` (on `main` since pull request 13),
`qb64rust -z` reports nothing for `qb64pe.bas` and `-x` builds an executable, which is not run. The rest of M4 is
the plan of six steps of `DECISIONS.md` 2026-10-22, all done: steps 1 to 4 (4 in two changes,
`m4-statements-metacommands` and `m4-builtins-remaining`), step 5 `SUB _GL` (`m4-sub-gl`), the 9 programs of
`tests\verification\known.list` that steps 2 and 3 left marked (`m4-left-marked`), step 6 the coverage review
(`m4-coverage-review`). The run half is met at the full set for the merge of branch `m4-sub-gl` (2026-10-24,
`STATUS.md`): every corpus program passes but `screen/c15_resize`, the desktop's (`STATUS.md`, "Known bugs"), and
upstream 402 of 404, the two left out of scope. M4 was declared done at that merge (user, 2026-10-24,
`DECISIONS.md`); the two items below that are not ticked moved to `SOMEDAY.md` then.

The areas M3 left (moved here on 2026-10-18), from the unsupported report at the close of `m3-arraycopy` and the
recorded gaps in `SOMEDAY.md`; each may take several changes. Deliberately marked behaviours still need their
recorded decisions or measurements; listing an area does not settle those choices:

- [x] The `$EXEICON` and `$EMBED` names relative to the old compiler's own folder (`icon/test`,
      `winresource/test`, `embed/test`; a `C:name` stays marked, `SOMEDAY.md`) (`m4-devices-continue-paths`)
- [x] Runtime error and source-location support: `ON ERROR GOTO _NEWHANDLER` and `_LASTHANDLER`; logging
      built-ins (`_ERRORLINE`, `_INCLERRORLINE`, `_INCLERRORFILE$`, `_ERRORMESSAGE$`, and a joined line
      numbered as its last, `m3-errorline-chr-const`; upstream 336 to 339 of 399; the handler chain, `_LOG*` and
      `_LOGMINLEVEL`, `m4-handlers-logging-checking`)
- [x] `$CHECKING:OFF` and the corresponding unchecked code generation, including memory operations and
      `_ARRAYCOPY` (read in `afterlastline.bm` only since `m3-network-embed`: no event checks there): OFF and ON
      anywhere, no event, error or index checks below OFF, the unchecked `_MEMGET`, `_MEMPUT` and `_MEMFILL`
      (`m4-handlers-logging-checking`)
- [x] OpenGL user code (`SUB _GL`) and its integration with the existing runtime (`m4-sub-gl`; `opengl/test`
      passes)
- [x] Remaining built-in families and statements: clipboard text, `_FILES$`, `_MD5$`, `_OS$`, `_CAST` and
      `CLEAR`; cover their forms through the call-site check and runnable tests where applicable (device
      input, `_DEVICES` and related functions, `STICK`, `STRIG()`, `ON STRIG` and `STRIG ON`, and `_CONTINUE`,
      `m4-devices-continue-paths`; upstream 355 to 363, then of 403; the rest `m4-builtins-param-types`)
- [x] Remaining name, declaration and array rules: a scalar beside an array typed by `DIM ... AS`
      (`arrays/t001_whole_array_core`, the last deferred upstream program), implicit arrays and forward
      procedure references, `REDIM` without bounds in procedures, and the remaining member-array forms (done: a
      scalar beside a typed array, `REDIM` of a scalar in a procedure, `TYPE` blocks anywhere,
      `m4-names-arrays`; a whole array as a value, `m4-line-numbers-whole-arrays`; implicit arrays where the old
      compiler allocates them, `STATIC` bounds, and the old compiler's errors for names that are no array or no
      SUB, `m4-names-implicit-arrays`; the programs those steps left marked, `m4-left-marked`; the forms still
      marked are rows of `SOMEDAY.md`)
- [x] Remaining memory and conventional-memory references: string-bearing types, nested and dynamic member
      arrays, `LEN` of a whole member array, and the `VARPTR`/`VARSEG` forms deferred until a program needs them
      (`SOMEDAY.md` records the individual forms and constraints) (done: `LEN` of a whole array and of a whole
      member array, not a dynamic one, `m4-names-arrays`; `VARPTR`, `VARSEG`, `SADD` and `VARPTR$` of any
      main-module variable at the old compiler's offsets, `LEN` and `_MEM` of string members, member array bounds
      that name a constant, `m4-memory-records`; a `TYPE` that holds a `STRING` in conventional memory and `FOR`
      over an element of a member array, `m4-left-marked`; still marked, rows of `SOMEDAY.md`: `VARPTR` and
      `VARSEG` of a procedure's arrays and the forms not measured)

The parity work:

- [x] The corpus and the upstream tests outside `tests\upstream\deferred.list` (upstream 379 to 391 of 404 with
      the old compiler's errors for its rejections, `m4-upstream-rejections`, to 401 with the `qb64pe/*`
      programs, which include the old compiler's sources, `m4-qb64pe-sources`, and to 402 with `opengl/test`,
      `m4-sub-gl`; the two left are out of scope: `http/read_example`, `const/math_funcs`)
- [x] Close the remaining compatibility gaps exposed by the full suites, including accepted programs still
      marked "not supported yet" and rejected programs receiving only that mark; keep false errors and parse
      gaps at zero (`tests\known_*.list`) (`tests\known_unsupported_rejections.list` empty since
      `m4-statements-metacommands`; every function and statement of the built-in table compiles or is the old
      compiler's error since `m4-builtins-remaining`, with `$ERRORLOCATION` and `$USELIBRARY`; no test program is
      marked "not supported yet" since `m4-sub-gl` and `m4-left-marked`)
- [x] Bring the last deferred upstream program into the parity run when its scalar/array naming rule is built;
      finish with no feature-deferred programs left (`tests\upstream\deferred.list`, empty since
      `m4-names-arrays`)
- [x] `qb64pe.bas`, reached through its own include files, smallest first (the idea of QB64Fresh's
      `qb64pe_incremental` tests, which compiled `qb64pe.bas` in phases through extracted sections and stubs; the
      idea is taken, not the files: the second review, `DECISIONS.md` 2026-10-04) (compiles with no diagnostic
      and builds since `m4-qb64pe-builtins`, reached whole rather than include by include; running the compiler
      built from it is in `SOMEDAY.md`)
- [x] Review the coverage of features checked only by emitted calls or compiled-but-never-run programs; add
      execution checks where needed to establish parity, using screen state for window output and retaining
      documented limits for hardware-dependent behaviour (`m4-coverage-review`: the built-ins no test runs are
      `tests\never_run.list`, 15, each with its reason, checked at each merge)
- [x] At the start of M4, before `qb64pe.bas` adds more mode flags: group the checker's fields (`Checker` in
      `sema\src\check\mod.rs`, 72 on 2026-10-16) into four structs by concern (the position in the file, the
      program's settings, the typing context of the current expression, the dimension solver), and pass the
      typing context as a parameter where it is now set around a call (`len_place`, `mem_store`). No behaviour
      change; tier 1 and the `typed` snapshots prove it (ninth review, `study\archive\30` §6)
      (`m4-checker-groups`)
- [ ] A string and array group of differential programs (ninth review, `study\archive\30` §9): moved to
      `SOMEDAY.md`, "Other ideas", when M4 was declared done

## M5. Debugger: done

Declared done at the merge of pull request 17 (branch `m5`, user, 2026-10-26, `DECISIONS.md`): every item below
is built, and the full set for the merge passed (`STATUS.md`).

Done when: a program built in debug mode by the new compiler is debugged in VS Code by BASIC line, with
breakpoints, stepping, pause, the call stack, the variables of every frame by BASIC name (scalars, strings,
arrays, user types), send value, data breakpoints and a stop at a runtime error; checked by tests that drive the
adapter (`study\36`, Path A; `DECISIONS.md` 2026-10-24). The toolchain's `lldb-dap` does the debugging; the
compiler supplies the line table (its `#line` directives, with `-g`) and the symbol file; a thin proxy speaks
BASIC to the editor.

- [x] Debug build (`--debug`, `-f:StripDebugSymbols`): `-g` on the program's own objects, unstripped, never
      optimised; the stepping questions measured with the toolchain's `lldb` first (`study\36` §3.1 "Risks";
      `m5-debug-build-symbols`)
- [x] The debug symbol file beside the executable: procedures, variables, user types, the descriptor layouts
      (`m5-debug-build-symbols`, spec `compiler/debug-info`)
- [x] `qb64rust dap`: the DAP proxy over the toolchain's `lldb-dap` (variables, evaluate, set value, stack,
      data breakpoints, set next line, the error stop); its protocol tests (`m5-dap-proxy`, spec
      `editor/debug-adapter`)
- [x] The extension's `debuggers` contribution and launch configuration; a debug build before launch
      (`m5-debug-launch`, spec `editor/debug-launch`)

## M5b. The editor without QB64pe: done

Declared done at the merge of pull request 18 (branch `mb5`, `fa91454`, 2026-10-26), as planned: every item
below is built, and the full set for the merge passed (`STATUS.md`).

What a user compares against the QB64pe IDE besides the debugger (`study\36` §5.3; `DECISIONS.md` 2026-10-25).
Comes before M6.

- [x] A formatter that matches `-y` (left M2's exit criterion on 2026-10-09, `DECISIONS.md`): `qb64rust -y`,
      held to the format oracle `tests\format\`; the extension formats with it (`m5b-formatter`, specs
      `compiler/format`, `testing/format-oracle`)
- [x] The language-server features `sema`'s symbol table supports: hover (a name's type and declaration), find
      references, rename, perhaps completion of names and built-ins; handed to the server by the driver as
      `Check` is (`m5b-language-features`: hover, references, rename, completion and the definition of any name,
      through a third hook of the driver; spec `editor/language-server`)

## M6. The runtime without QB64pe: done

Declared done on 2026-10-28, without the check on a machine with no QB64pe (user, `DECISIONS.md` 2026-10-28).
Moved here at the merge of branch `we-like-changes` (2026-11-06).

Rewritten on 2026-10-28 from "runtime modernisation" (`study\37` §5.1, `DECISIONS.md` 2026-10-28): measured, none
of the runtime's design debts shows as a failure a user meets, so the second backend and the redesign of the error
model, string heap and threading are a `SOMEDAY.md` row, with the conditions that would bring them back. Done when
the extension builds, runs and debugs a program with the toolchain and compiler it fetches, and the rows the user
ruled to change are edits of libqb with their tests; the check of that on a machine with no QB64pe is postponed
(below).

- [x] A C++ toolchain and `lldb-dap` the project fetches, pinned and checked, QB64pe's install a fallback
  (`m6-toolchain`)
- [x] The compiler as a download of its own beside the `.vsix`, one version number for both (`m6-compiler-download`)
- [x] The fixes switch and the crash-class rulings of `study\39`: the compiler half (`fixes-switch`) and libqb
  repaired in place through `tools\libqb\edits` (`libqb-fixes`)
- The check on a machine with no QB64pe (the released `.vsix` installs, fetches its toolchain, and builds, runs and
  debugs a program) is postponed to `SOMEDAY.md` (user, `DECISIONS.md` 2026-10-28); M6 is done without it

## M7. Linux: done

Declared done on 2026-11-07, when its CI jobs passed. Moved here at the merge of branch `after-pr25`
(pull request 26, `4b1066a5`, 2026-11-07).

The first platform after Windows (`study\38` §4 option 2, §5.4): a GitHub runner exists and libqb's Linux path is
the better exercised. Built as one change, `m7-linux` (user, `DECISIONS.md` 2026-10-28), archived on 2026-10-29
(`openspec\changes\archive\2026-10-29-m7-linux\`); spec `compiler/platforms`. Linux x64 only; 32-bit and ARM are
out of scope. Done when its CI jobs have run (below).

- [x] The C++ toolchain on Linux: the system's `g++`, `make` and `objcopy` and the distribution's development
  packages, not a fetched one (user, `DECISIONS.md` 2026-10-28; a pinned compiler is a `SOMEDAY.md` row);
  `qb64rust toolchain install` names the packages. `lldb-dap` 20 or later from `PATH` (`DECISIONS.md` 2026-10-29)
- [x] The driver builds and links a program on Linux (`make OS=lnx`, no `.exe`); the debugger works there; the test
  runner runs there (`--platform linux`, in WSL after `tools/linux/sync.sh`)
- [x] The extension packaged for Linux (`linux-x64` `.vsix`); the compiler's release asset for Linux
  (`qb64rust-linux-x64-<version>.tar.gz`)
- [x] Linux CI jobs pass: `rust.yml`, `vscode-extension.yml` and `release-vsix.yml` each have a `linux` job
  (`m7-linux` tasks 7.1–7.3; CI is not a gate). All three passed on branch `after-pr25` on 2026-11-07: `rust.yml`
  at `2e03ba49`, the other two at `efbdee1d`
- [x] Recordings judged per platform where QB64pe's output differs by platform: `<name>.linux.output` and
  `.linux.err` sidecars recorded from QB64pe built on Linux, and a `known.linux.list` per suite (spec
  `testing/golden-corpus`, "Recordings per platform")
- [x] Shared libraries in `DECLARE LIBRARY` (`.so`, `.a`, `/usr/lib64` and `/usr/lib`, `dlopen` for
  `DECLARE DYNAMIC LIBRARY`), in the old compiler's search order
- [x] The Linux runs in the test cadence: `tools\close\close.py`'s Linux family, run when a change touches what the
  build is made from or a Linux input, and always at a merge into `main` (`DECISIONS.md` 2026-10-28, 2026-10-29)

## After M7: calls with side effects left to right

- [x] The parts of one expression, call or statement are evaluated in the Windows build's order on every platform
  (user, `DECISIONS.md` 2026-10-28 and 2026-11-07; OpenSpec change `eval-order-left-to-right`, built on branch
  `after-pr25`). QB64pe's Windows build runs a call's arguments left to right and its Linux build often right to
  left. The codegen now holds a part in a temporary wherever another order could change the result
  (`codegen-cpp\src\order.rs`; `DIVERGENCES-QB64PE.md` D-060, with `SWAP`'s D-054 as its first case). The Linux
  sidecars that only recorded the other order are cut (`s86_field_lset`, `v30_g_iif_min_max`). The nine others
  are deleted. `verification\v69_*` shows it on both platforms.

## M9. The web target: closed

Closed on 2026-11-28, when the user moved what was left of it to `SOMEDAY.md` (`DECISIONS.md` 2026-11-28). Its
four steps are built. Not built: phones through the browser (step P1) and a one-thread build. Not tried: a
host other than GitHub Pages, and Safari. Each of the three is a row of `SOMEDAY.md`, "Other ideas raised during
the study", group `wasm`.

Programs built for the browser from the same C++ and the same libqb, compiled with Emscripten to `wasm32`
(user, `DECISIONS.md` 2026-11-19). The number M8 stays with macOS, which is postponed. The study behind it is
`study\51`: §5 has the design, §8 the steps in detail. Each step was an OpenSpec change of its own.

| Step | What | Ended with |
|---|---|---|
| W0, `wasm-console` (archived 2026-11-20) | The Emscripten SDK as a toolchain, libqb built for `wasm32` by edits, `--target wasm` in the driver for `$CONSOLE:ONLY` programs, the test runner's `--platform wasm` under Node | The share of the console verification programs that pass, and a list of where the rest differ |
| W0.5, `wasm-pointer-width` (archived 2026-11-21) | `_OFFSET` and `_MEM` at 4 bytes on this target, in `sema` and `codegen-cpp`; libqb's cross-thread flags as `std::atomic` | The programs W0 rejects for `_OFFSET` or `_MEM` build and are judged |
| W1, `wasm-window` (archived 2026-11-21) | A window in the browser: the GLFW port, the browser's main loop, a WebGL 2 presentation path, Web Audio, the virtual file system with storage, the list of words the target does not have | Civil War Strategy and the `screen/` corpus running in Chromium, judged by the screen state |
| W2, `wasm-publish` (archived 2026-11-28) | The folder a user uploads, `qb64rust serve`, the SDK download for users, "Run in browser" in the extension, a reference chapter | A user can build a game and put it on a host |

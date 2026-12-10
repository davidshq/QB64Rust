# Someday: the parts that were built

The rows of `docs\SOMEDAY.md`, or the parts of them, that were built, under the headings they stood under there
(`CLAUDE.md` working rule 7). What is still open is in `docs\SOMEDAY.md`.

## Deferred QB64pe features

Built 2026-11-26 (user: for each form that should be an error, show the correct message). Each was "not supported
yet" and is now a compile error. The programs named pass and are on `tests\verification\pass.list`.

| Priority | Group | Form | What was built | Source |
|---|---|---|---|---|
| P4 | varptr | `VARPTR` of a member of a `TYPE` type | "`VARPTR` of a member whose type is a `TYPE`". QB64pe gives an internal error | `verification\v66_a14` |
| P4 | varptr | `VARPTR$` of a member of an element (`VARPTR$(a(1).name)`) | "`VARPTR$` of a member of an array element: of an element it takes only an array of strings", where QB64pe says "VARPTR$ only accepts variable-length string arrays" | `verification\v66_a15` |
| P5 | varptr, mark-to-error | `_OFFSET` of a variable-length string member of a `TYPE`, or of a whole array of variable-length strings | "`_OFFSET` of a `STRING` member: a variable-length string has no fixed place" and "`_OFFSET` of a whole array of variable-length strings". QB64pe: "UDT must have fixed size", "Cannot pass array of variable-length strings". A member of an element stays marked | `verification\v66_b07`, `b08` |
| P4 | const-eval | A string argument to a color function in a `CONST` (`_RGB32("a")`) | "argument 1 of `_RGB32` needs a number", the error outside a `CONST`. QB64pe reads the string as 0 (`DIVERGENCES-QB64PE.md` D-078) | `verification\v66_d03` |
| P2 | unknown-type | A name that is no type in an `AS` clause: `REDIM` of a member array, `_UNSIGNED` before a name in `SHARED`, a parameter or `_DEFINE` | The errors of a name that is no type in each place, also after `_UNSIGNED`. A member array's `REDIM` is "Undefined type" in QB64pe for a fixed member array too (`v75_a1`, measured for this). `_UNSIGNED` and `* n` together stay marked in these places | `verification\v66_c08`–`c11`, `v75_a1` |
| P2 | fixedstr-dollar | `REDIM`, `STATIC` or `COMMON` of `a$(…)` beside a `STRING * n` array `a` | The error `DIM` gives: "`a$`: an array of variable-length strings beside the `STRING * n` one" (QB64pe: "Type mismatch") | `verification\v66_c12`–`c14` |
| P2 | mark-to-error | `x() = 1`, the whole array of a name that is no array as a place; a SUB written with a type suffix (`s$ 1` beside a `SUB s`); a function of the auto-included files as a place (`_ENCODEURL$(1) = "a"`) | "`x() =`: a store needs an element of the array, with its index"; "`s$` is no statement: the name of a SUB is written without a type suffix"; "`_ENCODEURL$(...) =`: `_ENCODEURL$` is a function of the language, which cannot be stored to". `READ x()` and `CALL s$(1)` stay marked: not measured | `verification\v66_c17`, `c19`, `c20` |
| P2 | mark-to-error | A statement named with one leading underscore that the table does not hold | "`_NOSUCHSTATEMENT` is no statement and no SUB" (QB64pe: "Syntax error"). After `CALL` it stays marked: not measured | `verification\v66_c24` |

Built 2026-11-29, from the community check.

| Priority | Group | Form | What was built | Source |
|---|---|---|---|---|
|  | community | `DECLARE FUNCTION name (x AS LONG) AS LONG`: the type of a FUNCTION given by `AS` after the parameter list, in QB64_GJ_LIB's `IMGADJ.BI` line 83 | A `DECLARE` outside a library takes it and ignores it, as QB64pe skips the line. It stays an error on a `FUNCTION` line and inside `DECLARE LIBRARY` (`DECISIONS.md` 2026-11-29) | `verification\v79_a1`, `v79_a2` |
|  | community | An array with the name of a constant (`CONST aKButton = 1` and `DIM aKButton(…)`), as the `aKFrameWork` dialog library does | The array is declared: the name alone is the constant, and with parentheses the array. `UBOUND` or `LBOUND` of the name is an error, as QB64pe's "Syntax error" (`DECISIONS.md` 2026-11-29) | `verification\v79_c1`, `v79_c2` |

## Popular BASIC PDS 7.1 features

| Priority | Group | Feature | What was built | Source |
|---|---|---|---|---|
| P2 | lints | A warning for a PDS-only function read as a variable (`CURDIR$` with no arguments) | The lint `pds-function` (2026-11-26, `DECISIONS.md`): "`CURDIR$` is a BASIC PDS 7.1 function that QB64 does not have: here it is a variable that is never set, so it is always `""`", at every use, in every file. It covers `CURDIR$`, `DIR$`, `STACK` and `SAVEPOINT`, the PDS functions with no argument that were measured. A variable the program declares or sets is left out | `verification\qb45\q45_pds_bare_functions` (PDS 7.1 reads the bare names as its functions), `verification\v75_b1_pds_bare_functions` (QB64pe builds them as variables, with no message); the World War 2 port (2026-11-05) |

## VS Code parity left

| Priority | Group | Feature | What was built | Source |
|---|---|---|---|---|
| P3 | f1-help | Contextual F1 help: help text of our own, the hover's part | The hover on a built-in gives, after its arguments, the first sentence of its page of the project's own language reference; a keyword with a page gives that sentence alone (2026-11-26, `DECISIONS.md`). The sentences are a table that `tools\reference\reference.py render` writes from the pages, `crates\lsp\src\help_table.rs`. The rest of the row, help by F1 and text checked against the recordings, stays in `SOMEDAY.md` | `study\archive\06` "Help system"; the panel, 2026-10-29 and 2026-11-08 |
| P2 | ls-navigation | `$INCLUDE` file opened by a click | `textDocument/documentLink`: the file name of each `$INCLUDE` the parse loaded links to the file (2026-11-26, `crates\lsp\src\links.rs`) | `study\archive\06` "Language server" |
| P3 |  | Signature help for built-ins and user procedures | `textDocument/signatureHelp` from the text before the cursor: a built-in's hover form, or a user procedure's header from the last parse, the argument under the cursor marked (2026-11-26, `crates\lsp\src\signature.rs`). A built-in whose form is more than a list (`LINE`, `CIRCLE`) is shown with no argument marked | The same |
| P3 | extension-settings | Tabs on load | `editor.insertSpaces` on for the language, and no file changed when it opens. A file shown with tabs is told of once per session, with "Turn Tabs into Spaces" (also the command `qb64rust.convertTabs`), unless `qb64rust.tabsNotice` is off (user, 2026-11-26). Tabs inside a string or a `DATA` statement stay, where the QB64pe IDE turns them too (2026-11-26, `vscode\src\tabs.ts`) | `study\archive\06` "Items to decide" |
| P2 | extension-settings | A setting for the license file | `qb64rust.build.licenseFile` passes `-f:GenerateLicenseFile=true` to either compiler (2026-11-26) | `study\archive\06`; `study\archive\04-ide-debugger-f-g.md` G.3 "Run" |
| P3 | extension-settings | Output to the source folder or a default folder; optimization, extra linker flags, logging, terminal choice | `qb64rust.build.outputFolder` (`project` or `source`), `qb64rust.build.optimize`, `qb64rust.build.extraLinkerFlags`, `qb64rust.run.terminal` (`integrated` or `external`), and `qb64rust.run.logLevel` with `logScopes`, `logHandlers` and `logFile`, which Run sets as the four `QB64PE_LOG_*` variables (2026-11-26). Extra C++ flags stay in `SOMEDAY.md`: the CLI has no option for them | `study\archive\06` |
| P3 |  | Snippets for the blocks (`SUB`, `FUNCTION`, `SELECT CASE`, `TYPE`, `FOR`, `DO`, `IF`) | Nine snippets of our own, `vscode\snippets\qb64rust.code-snippets` (2026-11-26) | `DECISIONS.md` 2026-10-02 |

Built 2026-12-03 as one batch of the language server and the extension (user: "Do the editor batch").

| Priority | Group | Feature | What was built | Source |
|---|---|---|---|---|
| P2 | f1-help | Contextual F1 help: a link to our website | Shift+F1 in a QB64 editor (the command `qb64rust.help`) asks the server for the word's page (`qb64rust/helpPage`) and opens `https://davidshq.github.io/qb64rust-website/docs/reference/<page>/`; the hover of a built-in or keyword ends with the same link. The address is `REFERENCE_SITE` in `crates\lsp\src\hover.rs`. VS Code's F1 (the Command Palette) is never replaced (user, 2026-12-03) | `study\archive\06` "Help system"; `DECISIONS.md` 2026-12-01 |
| P2 | ls-navigation | Go to a SUB or FUNCTION of any open file | `workspace/symbol`: the SUBs, FUNCTIONs, `TYPE`s and enums of every parsed program, from its files that are open or in a workspace folder, matched by the query's characters in order | `study\archive\06` "Language server"; review of the archive, 2026-10-30 |
| P3 |  | Comments above a SUB or FUNCTION shown in its hover | The run of comment lines just above the header, up to a blank line, code or a metacommand, shown under the header with Markdown's characters escaped; a line of only signs is left out. Signature help does not show them yet | `studies\47` (2026-11-09), §6 |
| P4 |  | Signature help after `THEN` or `ELSE` on one line | A statement starts again after the word `THEN` or `ELSE`, as after `:` (`crates\lsp\src\signature.rs`, `calls`) | `crates\lsp\src\signature.rs` |
| P4 | extension-settings | Manual-check mode (Shift+F9) | `qb64rust.checkWhileTyping`, on by default. Off, the server's parse after an edit publishes nothing, and errors come from a check on save or by "QB64: Check Program". No Shift+F9 binding was added | `study\archive\06` |
|  | extensions, vscode | A quick fix that adds the `$EXTENSIONS` line | A `quickfix` code action on the error "… is a language extension of QB64Rust, which this file does not turn on: add the line `$EXTENSIONS:ENUM` …": it inserts that line at the top of the file | OpenSpec change `extensions-switch-enum`, proposal "Not in this change" |

## QB64pe behaviours to review

Built 2026-11-29 (user: "implement the fixes"). Each is QB64pe's own fix after the reference, taken as a libqb edit
of `tools\libqb\edits\`, with its `DIVERGENCES-QB64PE.md` row and a `verification\v76` program judged by our output
in `tests\verification\diverged\`.

| Priority | Group | Behaviour (as it was, as QB64pe) | What was built | Source |
|---|---|---|---|---|
| P2 | window | `_TITLE$` in a program with a window gave a string of the title's length whose bytes were not the title and changed from run to run (11 bytes after `_TITLE "Probe title"`) | The title is copied into a new string: D-080, edits `d080-*.edit`, `v76_a1_title_readback` | QB64pe `55a71ac61` (pull request 815); `tests\sandbox\README.md`, "Not read back" |
|  | window, upstream | `_DROPPEDFILE$` of the last dropped file pointed at the name in a list it then cleared | The name is copied into a new string: D-081, edit `d081-droppedfile-copy.edit`. Not measured: a test cannot drop a file | QB64pe `108086a78` (pull request 786) |
|  | window, upstream | `_ICON` from the program's thread queued the change and returned at once, so an image freed right after it was read once gone. Measured when built: "Invalid handle" at the next line, and no icon right after `_ICON` | `_ICON` waits until the window's thread has set the icon, while the main loop runs: D-082, edits `d082-*.edit`, `v76_b1_icon_freed`, `v76_b2_icon_screenhide` | QB64pe `9fdb51be7` |
|  | upstream | `TIMER(accuracy)` was never finer than 1 ms | An accuracy finer than .001 reads microseconds; `TIMER` and `TIMER(.001)` are unchanged: D-083, edit `d083-timer-microseconds.edit`, `v76_c1_timer_microseconds` | QB64pe `c0dfe26ef` (pull request 798) |
|  | sound, upstream | `_SNDCLOSE` left the `_MEM` of `_MEMSOUND` valid and freed its lock later on the main loop's thread, which can make unrelated `_MEM` blocks invalid (QB64pe issue 811) | `_SNDCLOSE` frees the lock itself, on the program's thread: D-084, edit `d084-sndclose-mem-lock.edit`, `v76_d1_sndclose_memsound` | QB64pe `996668229` (pull request 812) |

Built 2026-12-08 (user: "implement those items we should do from a pragmatic engineering perspective"), in the
same way.

| Priority | Group | Behaviour (as it was, as QB64pe) | What was built | Source |
|---|---|---|---|---|
|  | upstream | In `SCREEN 0` with `_BLINK OFF`, `COLOR , b` kept only the background's low 3 bits, so backgrounds 8 to 15 could be had only through a foreground of 16 to 31 | With blinking off, 8 to 15 are bright backgrounds: D-093, edits `d093-*.edit`, `v87_a1_blink_off_bright_background` | QB64pe `6e5b92657` (pull request 806) |

Built 2026-12-10 (user: "Do 1", the three libqb bugs), as libqb changes with a `DIVERGENCES-QB64PE.md` row and a
program judged by our output in `tests\verification\diverged\`.

| Priority | Group | Behaviour (as it was, as QB64pe) | What was built | Source |
|---|---|---|---|---|
| P3 |  | `_PRINTSTRING STEP(x, y), t$` drew from the offset itself: after `PSET (100, 0)`, `STEP(4, 4)` drew at (4, 4). The row said libqb read a page as an image there; the cause was that the drawing used the arguments, not the stepped point | Draws from the stepped point: D-096, `sub__printstring` in `libqb-cpp\fonts.cpp`, `v90_a1_printstring_step`. `tests\corpus\screen\f01_builtin_fonts` gives the point (4, 4) plainly, which keeps its recorded screen | `m3-images-fonts-mouse` task 3.2 |
| P4 | fonts | When `_UPRINTSTRING` with an image argument raised an error (a text image, a handle of no font), `_DEST` stayed on that image, since `sub__dest` does nothing while an error is pending | `_DEST` is put back before the error: D-095, `sub__UPrintString` in `font.cpp` | `verification\v82_k1_uprint_arguments` |

Built 2026-11-29 (user: "do 1", `studies\56` §5) as the fix `quickbasic-argument-errors`, off by default. With it
on, each raises error 5 as QuickBASIC 4.5 does; off, each is QB64pe's behavior still.

| Priority | Group | Behaviour (as it was, as QB64pe) | What was built | Source |
|---|---|---|---|---|
| P3 | arg-range | No error for `z ^ m` with 0 and -1, `INSTR(0, …)`, `MID$` with a start of 0 or a negative length, the `MID$` statement with a start of 0 or past the end, `SPACE$` and `STRING$` of a negative count; `ERROR e` with `e` = 256 ended the program as "Out of stack space" | Error 5 for each, and for `ERROR` above 255 (Q-044 to Q-048, Q-050). `PRINT USING` over 24 digits stays open in `SOMEDAY.md` | `verification\v80_a1_quickbasic_argument_errors`; `verification\qb45\q45_illegal_calls` |

## Other ideas raised during the study

| Priority | Group | Idea | What was built | Source |
|---|---|---|---|---|
| P4 | test-infra | **libqb's own C++ unit tests** (QB64pe's `tests\c`: the buffer and the HTTP code) were not run here | The buffer test, with QB64pe's harness, is in `tests\libqb\`, and the `check` step `libqb-unit` builds and runs it with `tools\libqb\unit_tests.py` when libqb's own sources or the tests change (2026-12-10, user: "Do 1, 3"). The HTTP test is not taken: it downloads `www.example.com` and compares the page byte for byte | `studies\archive\22`; `tools\legacy_tests\README.md` "Not re-implemented" |
|  |  | **A number as the variable of `FOR`**: `FOR 5 = 1 TO 2: NEXT` gave "internal error: incomplete syntax tree" beside the parser's error | Only "expected a variable after `FOR`" now: a `FOR` header that stops early keeps the rest of the statement inside it, so `sema` skips it (2026-11-26). QB64pe: "Unsupported variable used in FOR statement" (`v75_a2`, measured for this) | `verification\v75_a2`; batch 4 of the language reference (2026-11-11) |
| P3 | lints | **A warning when a fraction in a SINGLE variable stands where a literal fraction was.** `r% = .3 * 95` gives 28, since a fraction written out is a DOUBLE, but `s! = .3: r% = s! * 95` gives 29. Over Civil War Strategy's fractions and the integers 0 to 3000, 112 products rounded differently, with both compilers (measured 2026-11-16), so every fractional tuning knob became a DOUBLE | The lint `single-fraction` (2026-11-28, `DECISIONS.md`): a SINGLE set to a fraction that a SINGLE cannot hold exactly, named as a factor of a product that a store rounds to an integer. In every file. Not looked into: a product inside a function's argument, such as `CINT(s! * 95)`, and a SINGLE that an assignment computes or a `FOR` counts. The refactoring warning the row also offered was not built | User, 2026-11-16 (the panel's review of Civil War Strategy's tuning knobs); Civil War Strategy's `docs\qb64-friction.md`, section 7 |
| P3 | lints | **`hides-shared` for arrays and for a local of another type.** It reported a scalar `DIM` or `REDIM` of the name and type of a `DIM SHARED` variable only | Built 2026-12-03 (the editor batch): also a local of another type under the plain name (`DIM score` beside `DIM SHARED score AS LONG`), and a new local array of a procedure's `DIM` or `REDIM` whose name a `DIM SHARED` array has, as "a new local array". A `DIM` of the shared array's own name and type is that array (`v24_x270`) and gets none (`tests\frontend\lints_hides_shared_warnings.bas`) | OpenSpec change `lints`, design "Found while building" |
| P5 | sandbox | **The `printer` rows of `tests\never_run.list` in the sandbox** (`LPRINT`, `_PRINTIMAGE`): Windows Sandbox with "Microsoft Print to PDF" as its default printer, the PDF compared | Built 2026-12-02 in the test VM, not Windows Sandbox, which has no PDF printer and cannot add one. Each print job is printed again into a file of its own, and its pages are judged by a summary of their streams: `tests\sandbox\lprint_page`, `printimage_page`. `WIDTH LPRINT` runs there too | OpenSpec change `sandbox-printer-dialogs` (user, 2026-12-01) |
| P4 | sandbox | **The `person` rows of `tests\never_run.list` in the sandbox** (`_MESSAGEBOX`, `_INPUTBOX$`, the file, folder and color dialogs), each answered by UI Automation | Built 2026-12-02: `tools\sandbox\answer.ps1` finds each dialog with UI Automation and answers it with window messages, from the program's `<name>.answers.txt`. Six programs `tests\sandbox\*_answers`, in the VM and in Windows Sandbox | OpenSpec change `sandbox-printer-dialogs` (user, 2026-12-01) |
|  | extensions | **One design study for modules, Unicode strings and collections, before any of the three is built** | Written 2026-12-04 as `studies\62`. It proposes values everywhere, one string type of bytes with UTF-8 literals, lists and maps as built-in types, and a module as a file with an `EXPORT` list. Nothing is built; its ten questions wait on the user (`STATUS.md`) | User, 2026-11-29 and 2026-12-04 ("write joint study") |
| P5 | language-server | **Modules in place of textual `$INCLUDE`**: a file that declares what it exports, so that it is a unit of its own. A language extension; QB64pe has only textual includes | Built 2026-12-06 as the OpenSpec change `modules`, behind the extensions switch: a file that starts with `MODULE name` keeps its own names and offers those of its `EXPORT` list, and another file reaches them with `IMPORT` (spec `language/modules`). What modules still lack is in the rows of group `modules` in `SOMEDAY.md` | OpenSpec change `include-file-program`, proposal, 2026-11-11 |
|  |  | **QBJS, a web build.** `boxgaming/qbjs` (MIT) runs QB64-style BASIC in the browser. A web target, or a check that a program uses only what QBJS supports | A web target of our own, built with Emscripten, as `studies\51` (2026-11-15) recommended over a QBJS check: the wasm target (OpenSpec changes `wasm-console`, `wasm-window` and `wasm-publish`; `docs\reference\chapters\wasm-target.md`). What it still lacks is in the rows of group `wasm` in `SOMEDAY.md` | `studies\44` §3.8; `studies\51` |
|  | extensions, collections | **`FOR EACH` over a string's characters.** It belongs with Unicode strings, stage 1, where a character is defined, and is planned there as part of `COLLECTIONS` (user, `DECISIONS.md` 2026-12-09) | Built 2026-12-09 in the OpenSpec change `utf8-strings`: with `COLLECTIONS` on, `FOR EACH c IN s$` gives each character's code point, in a UTF-8 and in a code page 437 program (`verification\v88_c1_for_each_chars` to `c6`; reference chapter "Unicode strings") | OpenSpec change `lists-and-maps`, proposal, "Not in this change"; OpenSpec change `utf8-strings` |
|  | encoding | **Unicode strings on the screen**: `PRINT "日本"` drawing those characters, as stages 2 and 3 of `studies\62` §7 | Built 2026-12-10 in the OpenSpec change `utf8-screen`: in a UTF-8 program, text on a screen is read as characters. A text screen and a built-in font hold code page 437's characters and `?` for any other; a font loaded with `_LOADFONT` draws each character's own glyph (`verification\v89_*`; reference chapter "Unicode strings"). The console's code page is still open, as its own row | OpenSpec change `utf8-source`, proposal "Not in this change"; OpenSpec change `utf8-strings` |

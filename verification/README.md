# Verification programs

Small programs that measure what the old compiler (`qb64pe.exe` at the reference clone's commit) does, each
recorded with its output. The facts the families up to `v45` establish are written in `studies\archive\00-synthesis-completed.md` §5, which takes no
new facts since 2026-10-18 (`AGENTS.md` working rule 7): a later family's facts are its recorded output, and its
line here says what it shows. This file
is the catalogue of the families, moved here from `AGENTS.md`'s layout table on 2026-10-16 (`studies\archive\30` §2).
A new family, or new numbers in one, gets a line here, not in `AGENTS.md`.

The new compiler is compared against these recordings by the same runner (`--suite verification` with
`qb64rust`); what it is held to, the pass list and the known differences, is in `tests\verification\` (change
`verification-compare`). A new family's programs go on one of its lists.

**Linux recordings** (OpenSpec change `m7-linux`, task 5.4). A program whose output from QB64pe's Linux build
differs from its recording has a `<name>.linux.out.txt` of that output, by which it is judged on Linux; what cannot
pass there is in `tests\verification\known.linux.list` (`v40`, which reads the version information with PowerShell,
and `v22_d_shell`, which `SHELL`s `cmd`; the `v29` queue programs and `v39_c`, whose sound on ALSA's null device
changes from run to run). The families with
Linux recordings, and what each shows of Linux:

- `v16`, `v26_h2`, `v58_e12`: `$IF WIN`/`WINDOWS` are false and `LINUX` true, so the other branch is compiled
  (`v16_m6_error_active` and `v58_e12` compile, `v16_m6_error_inactive`, `m6_inactive_header` and `m6_sub_in_meta`
  do not).
- `v26_x114` (its `diverged\` file): `_STR_NAT_EOL` is `CHR$(10)`, as the auto-included file's `$IF WIN` gives
  it.
- None for the order of calls. QB64pe's Linux build runs the calls of one C++ expression right to left in
  `v18_c`, `v30_k`, `v30_l`, `v33_a03`, `v33_a04` and `v30_g` (the `<t>` pair). QB64Rust runs them left to right
  on Linux too, so these programs are judged by their Windows recordings there (`DIVERGENCES-QB64PE.md` D-060,
  OpenSpec change `eval-order-left-to-right`; QB64pe's Linux recordings are in git history).
- `v22`: `/` in `_CWD$`, other errors of `OPEN` and `CHDIR`, environment names in their own case. `v52_c`, `v49_b`: the file system's errors and separator, `_FILES$` with no `.\` and `..\` and in the file
  system's order. `v30_d`, `v30_i`: a write past the end, and `LOCK` that raises nothing.
- `v22_f`, `v30_g`: a NaN prints as `nan` and `-nan`, not `-nan(ind)`. `v58_f01`, `v58_f04`: glibc's hyperbolic
  functions differ from the C runtime's in the last digit.
- `v24_x9*`: an array of 1 TB or more is allocated (Linux overcommits), where Windows raises "Out of memory".
  Whether the kernel allows it varies: `x93` and `x96` (8 TB) were "Out of memory" in WSL on 2026-11-02, in
  QB64pe's build too, so they are `varies` on `known.linux.list`.
- `v26_x05`, `v26_x16`, `v33_a09`: `_DEST _CONSOLE` without `$CONSOLE` is "Invalid handle", and an error in a
  window program prints its message on the console.
- `v27_x58`: `CLS` on the console writes ANSI codes. `v55_x56`, `v58_e23`, `v80_a1`: the console's output is
  flushed in another order.
- `v29_e16`: `$EXEICON` with a file that is not an icon compiles, as Linux writes no icon.
- `v31_d`: `_LOADFONT` finds no Windows font. `v53_c`: `_DIR$` names no Windows folder. `v49_c`: `_OS$` is
  `[LINUX]`.
- `v33_c03`, `c09`, `c10`: an exit code is its low 8 bits.
- `v57_r*`: `RUN` of a program that is not there goes to the shell, which prints "not found", instead of error 53.
- `v37`, `v58_e28`, `v63`: the library and console programs of their own lines above.
- `v77_a1`: `KYBD:`, `CONS:` and `LPT1:` are ordinary files, colon included. Each opens in every mode and reads
  back what was written, and the program removes them.
- `v82`: the words the QB64pe wiki marks as Windows only, described in its own line below.

**The wasm target** (OpenSpec change `wasm-console`). Nothing is recorded for it: a program built with
`--target wasm` and run under Node is judged by the Linux recordings above. What its first whole-family run
(2026-11-20) showed that the Linux recordings do not is on `tests\verification\known.wasm.list`, each line with
what was seen:
- `v30_a`, `v58_f01`, `v58_f04`: a `_FLOAT` is IEEE quad precision (`DIVERGENCES-QB64PE.md` D-069). `v20_d`,
  `v20_f`, `v33_c06`: a float out of an integer's range converts by saturating (D-071). `v22_f`: musl's `tanhf`
  (D-070).
- `v16_m6`, `v49_c`, `v18_d`, `v20_i`, `v63_g2`, `v63_g3`: a 32-bit target that is not Linux (`$IF`, `_OS$`, an
  index past 32 bits wraps, wasm32's 4 GB).
- `v49_b`, `v52_c`, `v58_s02`: Node's file system on a Windows host. `v58_e01`–`e04`, `e19`: a deep recursion
  ends in Node's `RangeError`, not error 256 (not explained yet).

**macOS recordings** (OpenSpec change `m8-macos`, task 6.3). Recorded with QB64pe's build on Apple silicon, on
GitHub's `macos-15` runner (record runs 47458152172 to 47469396546 of `macos-suites.yml`, 2026-12-05). A program
whose output there differs from what Linux gives (its `.linux.out.txt`, else its recording) has a
`<name>.macos.out.txt`, by which it is judged on macOS. What cannot pass there is in
`tests\verification\known.macos.list`. Where QB64pe's macOS build differs and this compiler gives the Windows and
Linux result, nothing is recorded: those programs are in `tests\verification\unrecorded.macos.list`, each with its
cause (`DIVERGENCES-QB64PE.md` D-091). A program with a `diverged\` file is judged by it on macOS too, so its macOS
recording judges nothing; 33 such are recorded all the same, as QB64pe's result there (the user, 2026-12-05): QB64pe
crashes in another way (`v17_d`, `v60_d6`, `v63_g2`, `v63_g3`, `v44_x59`), saturates (`v17_e`, `v45_x40`, `v49_x18`,
`v62_h2`), does not trap an integer division overflow (`v17_g_*`), prints its prompt before an error's message
(`v24_x89`–`x91`, `v35_g2`, `v62_a1`, `v62_a2`) and so on. What the macOS files show:

- `v16_m6_conditions`: `_ARM_` is true, beside `LINUX`, `MAC` and `MACOSX`. `v49_c`: `_OS$` is
  `[MACOSX][LINUX][64BIT][ARM]`.
- `v20_c`, `v30_a`, `v32_c`, `v45_a_precision`: a `_FLOAT` is a `DOUBLE` (D-087); in `v58_f06` a `_FLOAT`
  `CONST` of `_G2D(100)` so equals the value computed at run time. `v41_m`: `_ARRAYCOPY` of `_FLOAT`
  member arrays loses other elements than on Windows, as the element sizes differ there (8 bytes in a variable, 32
  in a member). `v26_x114`, `v45_a_auto`, `v45_a_lanes`, `v45_b_conv` have QB64pe's macOS output here and this
  compiler's in their `diverged\` macOS files: the `CONST`s folded in 64 bits (D-089); `v45_x35`, a `_FLOAT` literal
  beyond `DOUBLE`, is on `known.macos.list`.
- `v20_d`, `v20_f`, `v20_i`, `v33_c06`, `v45_x36`, `v45_x39`: a float outside an integer type's range
  converts by saturating (`VAL` of 1E30 as `_INTEGER64` is 9223372036854775807; `SYSTEM 2^40` exits with 255).
- `v20_b`, `v22_f`, `v45_b_funcs_plain`, `v52_b`, `v58_f01`, `v58_f03`, `v58_f04`: Apple's math library differs
  from glibc's and the C runtime's in the last digit. `v30_g`: a NaN prints as `nan`, without glibc's sign.
- `v57_r*`: the shell's message for a program that is not there is `sh: … command not found`.
- `v30_d`: a `GET` at and past the end of a `BINARY` file leaves other values and positions (its lines 27 to 30;
  which statement gives them is not traced). `v49_b`, `v58_s02`: `_FILES$` and `FILES` in APFS's order. `v82_h1`: a `RANDOM` record read through a second handle before the first is closed holds zeros.
  `v53_c`: `_DIR$` of the runner's folders. `v49_d`: the clipboard of the runner.
- `v37_f`, `v37_l1`: not compiled. QB64pe's macOS build reads plain `nm`, which does not demangle, so a C++
  library's functions are not found; and `v37_l1` names Linux's C library,
  `/usr/lib/x86_64-linux-gnu/c:6`, which a Mac does not have.
- `v59_f1`, `f2`, `f6`, `f7`, `f8`: the `_GL` programs crash (exit 127) under the runner's software renderer, in
  both compilers. Whether they do on a Mac with a GPU is for the person's session of task group 9 of `m8-macos`.

The runner writes a crash on Unix as `exit=127`, whatever the signal, where Windows' access violation is 139.

Small programs behind `studies\09`, `studies\10` and later measurements:

- `v13*`: type suffixes on DIMmed names
- `v14*`, `v15*`: procedures, scopes, reserved names, errors
- `v16*`: comment metacommands, `DATA`, line numbers, blocks, templates, `$IF`, `$INCLUDE`, member access, with include files in `v16_inc\`
- `v17*`: control flow, constants, operators. Added on 2026-11-05, after the World War 2 port:
  `v17_d_gosub_left_in_sub` is a SUB that leaves its own `GOSUB` by `GOTO` and ends while the main module's
  `GOSUB` is pending. The main module's `RETURN` then raises error 3 (`DIVERGENCES-QB45.md` Q-018).
  `v17_d_err_on_local_error_sub` and `_main` are BASIC PDS 7.1's `ON LOCAL ERROR GOTO`, which QB64pe rejects
  as "Name already in use (ERROR)" in a SUB and in the main module. `v17_d_on_error_sub_stays` shows why a port
  of it needs `ON ERROR GOTO 0`: a handler set by `ON ERROR GOTO` in a SUB stays active after the SUB returns,
  until a SUB turns it off.
- `v18*`: arrays, `TYPE`, store rules per place
- `v19*`: procedure names (`v19_proc_names.py` and its list), blanks around a dot, `OPTION _EXPLICIT` and runtime errors in included files, with include files in `v19_inc\`
- `v20*`: core built-ins, `SELECT CASE`, `ON … GOTO/GOSUB`, `v20_x*` one rejection each
- `v21*`: the new numeric types, `_BIT`, fixed-length strings, the numeric-types spec scenarios, `v21_x*` one rejection each
- `v22*`: built-in statements (`v22_a` statement calls, `v22_b` files, `v22_c` data, `v22_d` `SWAP`, `MID$`, `RANDOMIZE`, `SHELL`, `ENVIRON$`, `v22_e` console input with `.stdin` files, `v22_f` functions added by demand, `v22_x*` one rejection or accepted form each, include files in `v22_inc\`)
- `v23_post_keys.py`: posts keys to a program's window, the method measured and not taken for the screen-state check; its programs are in `tests\corpus\screen\`
- `v24*`: step 10, measured before its design: `v24_a` default types, `v24_b` dynamic arrays and `$DYNAMIC`, `v24_c` `REDIM` and `_PRESERVE`, `v24_d` `ERASE`, `v24_e` `OPTION BASE`, `v24_f` arrays used without `DIM`, `v24_g` arrays in procedures, array parameters and `COMMON`, `v24_h` `TYPE` member arrays, `STRING` members, whole values and `TYPE` parameters, `v24_i` the type before the names, `v24_j` a minus right of `^`, `v24_x*` one accepted or rejected form each (`x244`–`x255`: measured while group 4 was built and reviewed; `x256`–`x263`: before group 5, arrays used without `DIM`; `x264`–`x268`: by the review of group 5, where their allocation runs inside a statement; `x269`–`x282`: while group 6 was built, arrays in procedures, `STATIC` arrays and procedures, `SHARED a()`; `x283`–`x285`: by the review of group 6, `DIM` in a procedure with `STATIC` after its header and after `STATIC c(3)`; `x286`–`x296`: before group 7, array parameters; `x297`–`x302`: while group 7 was built, what gives an array listed by `COMMON a()` or `STATIC a()` its number of dimensions; `x303`–`x305`: by the review of group 7, what may stand between an array parameter's parentheses; `x306`–`x308`: before group 8, the order of a whole-value copy and more forms of a user-type parameter; `x309`: by the review of group 8, `STRING` members in arrays, parameters and procedures; `x310`–`x326`: before and while group 9 was built, member arrays: what finds the place of one, the order of a store through a member, whole values, arguments, and ten forms settled one program each; `x327`–`x328`: QB64pe issue 95, `REDIM` without `AS` of a `TYPE` array, which QB64pe leaves alone beside a second `SINGLE` array, D-068)
- `v25*`: the signs the old compiler drops from an expression (`v25_signs`, `v25_signs_const`, `v25_x*` one rejection each)
- `v26*`: step 11, measured before its design: `$CONSOLE`, `$SCREENHIDE`, `_DEST _CONSOLE`, `_ECHO`, the flag `_CONSOLE_` (`v26_a`–`v26_h2`, `v26_x*` one accepted or rejected form each; `x40`–`x56`: measured as the step's first task group, the line rules of every metacommand and more on the flags, include files in `v26_inc\`; `x57`, `x58`: while its group 2 was built, a colon in a branch that is not taken, a tab after a metacommand; `x59`–`x61`: by the review of group 2, a tab or a word after `$INCLUDEONCE`, a letter after `$CONSOLE:ONLY`; `x62`–`x73`: while its group 3 was built, more forms of `_DEST`, `_SOURCE`, `_CONSOLE` and `_ECHO`, accepted and rejected; `x74`–`x113`: while its group 4 was built, the window built-ins, one accepted program and one rejected form each; `x114`–`x126`: while its group 5 was built, the constants of the auto-included file; `x127`: while its group 6 was built, precompiler flags across an included file; `x128`: by the review of groups 4 to 6, `SWAP` after `CALL`)
- `v27*`: the first step of M3, a program with a window and the screen statements: `v27_a` `INKEY$`, `CSRLIN` and `POS` in a console program, `v27_x*` one accepted or rejected form each (`x01`–`x50`: measured before its design, the forms of every screen statement and function, and after `CALL`; `x51`–`x57`: while its group 3 was built, a statement's name, parentheses and `=`; `x58`–`x63`: while its group 5 was built, a statement's name and a colon at the start of a line; `x64`: by the review of group 4, `PALETTE USING`)
- `v28*`: the second step of M3, measured before its design: `v28_a` `TAB` and `SPC`, `v28_b` `DEF SEG`, `VARSEG`, `VARPTR`, `PEEK`, `POKE`, `BSAVE` and `BLOAD`, `v28_c` a line that is a SUB's name and a colon, `v28_x*` one accepted or rejected form each (`x71`–`x81`: labels with the name of a SUB or FUNCTION), and as the step's first task group `v28_d` the index inside `VARPTR` and `VARSEG`, `v28_e` arrays in conventional memory used as any array is, `v28_f` one that is too large, `x82`–`x92` which statements make a SUB's name a label, `x93`–`x95` `GET` and `PUT` with a parenthesised first argument, `VARPTR` in `HEX$`
- `v29*`: the third step of M3, sound and `$EXEICON`, measured before its design: `v29_a` what `PLAY(n)` gives for queued sound, `v29_b` which statements hold the program, `v29_c` the run-time errors, `v29_x*` one accepted or rejected form of `SOUND`, `PLAY` and `BEEP` each (numbers 33–39 not used), `v29_e*` one form of `$EXEICON` each, files in `v29_inc\`, and as the step's first task group `v29_d` volume 0, `v29_f` the queue read as a slice program reads it, `v29_g` voices, `v29_h` the ranges left open, `e29`–`e31` a second `$EXEICON` across an included file and a `$IF` branch; `e32`: by the review of the change, two slashes after the dot of an `$EXEICON` name; `x87`–`x98`: while its group 2 was built, a statement with a template after `CALL`
- `v30*`: the fourth step of M3, the console programs of the corpus that still wait, measured before its design: `v30_a`–`v30_c` `PRINT USING` (numbers, strings and several values, to a file), `v30_d` `GET` and `PUT` on a binary file, `v30_e` on a random file, `v30_f` `EXIT SELECT`, `v30_g` `_IIF`, `_MIN`, `_MAX`, `_CLAMP`, `v30_h` `_SHL`, `_SHR`, `_ROL`, `_ROR`, `v30_i` `LOCK` and `UNLOCK`, `v30_x*` one accepted or rejected form each (also of `CHAIN` and `LPRINT`; numbers 49, 57–59, 68 and 69 not used; `x66`: with task 3.1 of the change, `EXIT CASE` before a `SELECT` in the same `CASE`; `x67`: with its task 5.1, an array's name alone as the variable of `PUT`; `x171`–`x178`: by the review of the change, a FUNCTION's name with empty parentheses and an array that is not declared in `GET`, `PUT`, `FIELD`, `LSET` and `RSET`), and as the step's first task group `v30_j` `FIELD`, `v30_k` its run-time errors and those of `GET` and `PUT` with no variable, `v30_l` `LSET` and `RSET`, `x100`–`x132` one form of `FIELD` each, `x140`–`x170` one form of `LSET` or `RSET` each (numbers 133–139 not used), `v30_result_types.py` and its table `v30_result_types.txt`: the type of the result of `_MIN`, `_IIF` and `_CLAMP` for every pair of numeric types and of `_ROL` and `_SHL` for every type, read from the old compiler's C++)
- `v31*`: the sixth step of M3, the image, colour, font and mouse built-ins, measured before its code: `v31_a` the colour functions, `v31_b` image handles, sizes, the clear colour, a palette entry, blending, `PMAP` and `_AUTODISPLAY`, `v31_c` images saved in six formats and loaded again, `v31_d` fonts built in and loaded from Windows, `_UCHARPOS`, `_PRINTMODE`, `_MAPUNICODE`, `v31_x01` every accepted form as code that is not reached, `v31_x02`–`x109` one rejected form each)
- `v32*`: the seventh step of M3, `_MEM`, measured before its code: `v32_a` the members of the block of every kind of place, `v32_b` reading, writing, filling and copying through a block by each type, an image, when a block stops being valid, `v32_c` `MKI$` … `_CV`, `v32_d01`–`d34` one runtime error or fact about a block's life each (each error 300 to 313, `d33` a double free in libqb, `d34` the lock of the body where `_MEM` stands), `v32_x01` every accepted form as code that is not reached, `v32_x02`–`x116` one other form each (all rejected but `x80`, whose C++ fails to build), `x117`–`x120`: by the review of the change, `READ` and `INPUT #` into a member of a block, `_MEMELEMENT` of members of an element, `_UNSIGNED STRING * n`)
- `v33*`: the eighth step of M3, measured before its code: `v33_a*` `$ASSERTS` and `_ASSERT` (on, off, a message, a console, where the metacommand stands, an included file in `v33_inc\`), `v33_b*` the checksum, compression and base64 functions, `v33_c*` the exit code of `SYSTEM n`, `v33_d*` what `$DEBUG` changes outside the IDE, `v33_x01` every accepted form as code that is not reached, `v33_x02`–`x55` one other form each)
- `v34*`: `REDIM _RETAIN`, measured before its change: `v34_a` numbers, `v34_b` the other kinds of element, `v34_c` the places of an array, `v34_d` a FUNCTION in a bound that gives the same array new bounds (`v34_d2` with plain `REDIM`, `v34_d3` with `_PRESERVE`, recorded as the change closed), `v34_x01`–`x24` one accepted or rejected form each)
- `v35*`: `$UNSTABLE:TYPEFIELDS` and the member markers, measured before its change: `v35_a` a `_DYNAMIC` member of a variable, `v35_b` of array elements and the parent's `REDIM`, `ERASE`, `SWAP` and copy, `v35_c` every kind of element, `v35_d` procedures, `v35_e` statements and whole-array files, `v35_f` `_STATIC` and unmarked members beside the flag, `v35_g`–`g3` runtime errors, `v35_h` the metacommand, `v35_x01`–`x59` one accepted or rejected form each, `x60`: by the review of group 2, a marker before an `AS type` list; `x61`: with task 4.3, the evaluations of a copy of nested owner types and a source member that is not allocated; `x62`: with task 4.2, `READ`, `INPUT`, `LINE INPUT` and `MID$` into a place through a member, with a `.stdin`; `x63`–`x66`: with group 5, `COMMON` of an array and `LEN` of an element of an owner type, files of nested owner types, `_MEM` of a `_DYNAMIC` member; `x67`: while `s118` was recorded, `GET` into a released array; `x68`: with task 6.2, `_OFFSET` of an owner value)
- `v36*`: whole-array assignment, measured before its change: `v36_a` numbers, `v36_b` the other kinds of element, `v36_c` the places of an array, `v36_d` member arrays, `v36_e` owner types, `v36_f` the run-time errors, `v36_x01`–`x52` one accepted or rejected form each, `x53`–`x55`: by the review of the change, the value in parentheses and a SUB as the source)
- `v37*`: `DECLARE LIBRARY`, measured before its change: `v37_a` no library name, `v37_b` every numeric type by value and by reference, `v37_c` what each kind of argument passes, `v37_d` strings, `v37_e` a TYPE and `ALIAS` of C++ names, `v37_f` a `.a`, `STATIC`, a `.o` and a C++ `.a`, `v37_g` `DYNAMIC`, `v37_h` `CUSTOMTYPE`, `v37_i` where a block may stand, `v37_j` error 260, `v37_x01`–`x55` one accepted or rejected form each (`x56`–`x66`: by the review of the proposal, which `BYVAL` 0 is `NULL`, the default types told apart, a `STRING * n` member's missing NUL; `x67`, by task 4.4: two `DYNAMIC` blocks of one DLL; `x68`, `x69`, by the review of group 4: a header without a guard that only declares named twice, a block whose last name is a folder only; `x70`, a library beside the program in a folder whose name holds a `$`, recorded from such a folder with `--verification-root`, not from here: in `verification\` it compiles; `x71`–`x74`, with the fix of 2026-11-22: a library SUB and a library FUNCTION of one name, the SUB first, the FUNCTION first, in two blocks, and beside a program FUNCTION of the name, which is "Name already in use"; `x75`–`x77`, by the reviews of that fix: the pair in a block without a header, whose C++ fails, in such a `CUSTOMTYPE` block, which builds, and split between a block with a header and one without, whose C++ fails); the C sources and headers in `v37_lib\` with `build_libs.py`, which builds the libraries into `verification\` (git-ignored: built from the sources with the toolchain at hand, per platform, not committed binaries that could go stale against another compiler; `check`'s step `v37-libs` builds them before the verification programs run; run it before recording; on Linux under the names QB64pe's Linux build looks for, `libv37c.a` … `libv37dll.so`), an included file in `v37_inc\`; `v37_l1`–`l4` (task 3.5 of `m7-linux`) the Linux twins of `v37_g`, `x06`, `x67`, with the C library by `DYNAMIC LIBRARY "/usr/lib/x86_64-linux-gnu/c:6"` where those name `kernel32`, and that library named by its whole file name, which is not found; on Windows none compiles. On Linux (QB64pe's Linux build) `v37_g` does not compile (no `kernel32`), `v37_l1` runs as `v37_g` does on Windows, and `v37_i` and `x60` do not compile (`$IF WIN` is false there, and gcc finds `h_over(NULL)` ambiguous): their `.linux.out.txt`
- `v38*`: what types with `_DYNAMIC` member arrays copy after an error, measured before `m3-measured-copies`: `v38_a` a `GET` of a whole array whose read raised an error, `v38_b` `PUT` and `GET` with a member of other bounds or another number of dimensions, `v38_c` a whole-array copy of a member of another number of dimensions, `v38_d` a whole-array copy of arrays of such a type with other bounds
- `v39*`: sound handles, measured before the code of `m3-sound-handles`: `v39_a` handles and their state (open, length, position, copy, play, pause, stop, loop, limit, a handle that is not open, a raw handle), `v39_b` `_SNDNEW` and `_MEMSOUND` (a new sound, one decoded from memory, the arguments refused), `v39_c` a WAV file the program writes, `_SNDPLAYFILE`, `_SNDPLAYCOPY`, raw sound, `_WAVE` and MIDI from memory (each builds its WAV and MIDI data in a string), `v39_x01` every accepted form as code that is not reached, `v39_x02`–`x72` one other form each (the arrays of `_WAVE` and `_SNDRAWBATCH` among them), `x73`–`x81` one form of `$MIDISOUNDFONT` each
- `v40*`: `$VERSIONINFO`, measured before the proposal of `m3-versioninfo`: `v40_a`–`v40_l` accepted forms (every key, numeric keys alone and in order, letter case, quotes and blanks, a repeated key, with `$EXEICON`, the places of a line, the `$VERSIONINFOX` prefix), `v40_g*` special characters (those whose executable does not start among them), `v40_h*` numeric parts (those whose build fails among them), `v40_x01`–`x22` one rejected form each (`x20` accepted); each accepted program prints its own version resource with `v40_inc\show_version.ps1`. `v40_rc.py` records the files the old compiler writes for the resource compiler into `v40_rc\` (`icon.rc`, `manifest.h`, the manifest, and the console output of `-z -w`), which the runner does not
- `v41*`: `_ARRAYCOPY`, measured before the proposal of `m3-arraycopy`: `v41_a` the four forms of one dimension, overlap and an array copied to itself, `v41_b` every element type, `v41_c` several dimensions, numbers and strings, `v41_d` member arrays of a plain `TYPE` and the order of their indexes, `v41_e` `_DYNAMIC` member arrays, `v41_f` the places of an array, `v41_g` the run-time errors, `v41_h` the order of evaluation and the rounding of bounds, `v41_x01`–`x76` one accepted or rejected form each; while the proposal was written: `v41_i` `_FLOAT` arrays, `v41_j` an index outside its bounds on the way to a member array, `v41_k` `STRING` member arrays of a plain `TYPE`; after the change's review: `v41_l` `_DYNAMIC` member arrays that a `REDIM` gave another number of dimensions; 2026-11-05: `v41_m` `_FLOAT` member arrays, whose elements lie 32 bytes apart (member to member is right; a copy between a member array and an array variable moves every other value)
- `v42*`: event trapping, measured as the first task of `m3-events`: `v42_a` timer 0 (off, on, `STOP`, `OFF`, during `_DELAY` and a loop, a slow handler), `v42_b` numbered timers, `_FREETIMER`, `FREE` and the run-time errors, `v42_c` SUB handlers and their argument, a handler set up in a SUB, `v42_d` `KEY` in a console program (its own forms, the switches, the errors, a float key number), `v42_e` when an event is serviced (`SLEEP`, a SUB, a FUNCTION, an error handler), `v42_f` an event that comes during an error handler, `v42_x01`–`x60` one accepted or rejected form each
- `v43*`: `CHR$` in a `CONST` and the error functions, measured before the proposal of `m3-errorline-chr-const`: `v43_a` `_ERRORLINE`, `_INCLERRORLINE`, `_INCLERRORFILE$` and `_ERRORMESSAGE$` in the main file, `v43_b` in included files (`v43_inc\`), `v43_c` the accepted forms of `CHR$` in a `CONST`, `v43_d` lines joined by a continuation, `v43_e` the message of an untrapped error on one, `v43_x01`–`x28` one form of `CHR$` in a `CONST` each, `x29`–`x44` one form of the error functions each, `x45`, `x46` a FUNCTION in a single-line `IF`'s condition, on one line and continued
- `v44*`: `$EMBED`, `_EMBEDDED$`, the network functions and `afterlastline.bm`, measured before the proposal of `m3-network-embed`: `v44_a` the accepted forms of `$EMBED` and `_EMBEDDED$` (every byte value, an empty file, 300,000 bytes, blanks, `.\`, `..`), `v44_b` the network functions where nothing listens, `v44_c` `_SOCKETS_` from `_OPENCLIENT` in a SUB never called, `v44_d` `_ENCODEURL$` and `_DECODEURL$`, `v44_e` (with the change's task 1.2) a TCP/IP exchange over the loopback address on port 47391 (it listens: Windows may ask once whether it may), `v44_x01`–`x68` one accepted or rejected form each (`x66` not used; `x59` ends with an access violation; `x69`–`x71`: by the review of the change, a file as `./` and as `.\`, another separator after `./`, a string for a number parameter of a user FUNCTION); the files they embed in `v44_files\` (byte for byte, `.gitattributes`), an included file in `v44_inc\`
- `v45*`: the `CONST` evaluator in full and `$COLOR`, for `m3-constant-evaluation`: `v45_a` the measurements
  before its proposal (precision, typing by text, the lanes, the clamp, the auto-included limits), and as its task
  1.2 `v45_b_conv` floats in the integer lanes, `v45_b_funcs` every function as a `_FLOAT` constant,
  `v45_b_funcs_plain` some without a suffix, `v45_b_colors32` and `v45_b_colors_m<mode>` the colour functions per
  screen mode, `v45_b_asc_suffix` `ASC` and suffixed constants inside a `CONST`, `v45_b_color0` and
  `v45_b_color32` the colour constants, `v45_x01`–`x66` one accepted or rejected form each (functions, colours,
  `$COLOR`), an included file in `v45_inc\`; as its task 1.3 `v45_sample` the library results behind the
  certification of the functions
- `v46*`: Civil War Strategy as a whole game (`cws-whole-game`): `v46_a_play_v0` the game's own `PLAY` strings and
  `SOUND`s after one `PLAY "V0"`, the edit of its copy: the foreground ones take their time, the background ones
  queue their length and play out in it, as `v29_d` found for plain strings. That the volume holds for later
  statements (no game string holds a `V`, no `SOUND` gives a volume) and nothing is heard is read in libqb's
  `audio.cpp`: one amplitude per voice, set only by `V` and `SOUND`'s third argument
- `v47*`: the four parts of `m4-devices-continue-paths`, measured as its task 1.1: `v47_a_continue` `_CONTINUE` in
  every kind of loop (through `IF` and `SELECT`, the innermost loop, in a SUB and a FUNCTION, the tests of `LOOP
  WHILE`/`UNTIL` still run), `v47_b_devices` the device functions, `STICK` and `STRIG` with no game controller (the
  keyboard and the mouse are devices 1 and 2 with libqb's fixed counts; the error 5 cases; nothing that counts
  controllers, `AGENTS.md` working rule 8), `v47_c_dot_blanks` blanks around a dot after a plain name (a member
  array's element and bounds, a by-reference argument, nested members, plain dotted names), `v47_e01`, `e02` a
  relative `$EXEICON` and `$EMBED` name found under the compiler's folder (each names its file in a `.root`
  sidecar, which the runner puts there for the compile, `tools\legacy_tests\README.md`; the files in
  `v47_files\`), `v47_x01`–`x31` one accepted or rejected form each (`_CONTINUE` outside a loop, with an
  argument, as a variable; `ON STRIG`'s operand and handler errors; an odd button number of `ON STRIG` or the
  switch, error 5 at run time in libqb, `x13`, `x27`; the device functions' argument errors; `DIM a . b` and
  `SUB a . b`, both accepted; `s$ . x`, rejected)
- `v48*`: the four parts of `m4-names-arrays`, measured as its task 1.1: `v48_a_scalar_array` a scalar and an
  array of one name, one typed by `AS` (the plain scalar is of the default type; between two arrays the one typed
  by `AS` keeps the plain name; in a SUB, beside a shared one, `PUT` and `GET`), `v48_b_redim_scalar` `REDIM name
  [AS type]` in a SUB, a FUNCTION and a `SUB … STATIC` (a second run keeps the value), `v48_c_type_anywhere`
  `TYPE` blocks in a SUB, a FUNCTION, an `IF`, a `FOR` and a `SELECT CASE`, each a type of the whole program,
  `v48_d_len_whole` `LEN` of a whole array and a whole member array (0 after `ERASE`), `v48_x01`–`x26` one
  accepted or rejected form each (the `LEN` errors; `_MEM` of an array of a `TYPE` with a `STRING` member, no
  error; a second `TYPE` block of a name; a parameter typed by a block below its SUB, rejected; `x16`–`x24` which
  array a plain name names, after `qb64pe.bas` 9260: a list `STATIC c() AS type` makes no array until reached);
  `x27`–`x30` from the change's review: a `TYPE` block in a SUB bounds its `_DYNAMIC` member array by the SUB's
  own `CONST`, also where the main module has one of the name; `LEN` of a whole array with a dotted name; `LEN` of
  a whole member array of variable-length strings, no error (32 for four elements)
- `v49*`: the built-ins and the parameter types of `m4-builtins-param-types`, measured as its task 1.1:
  `v49_a_cast` `_CAST` to every numeric type (a float truncated toward zero; the result seen as the type named),
  `v49_b_files` `_FILES$` of a folder, a pattern and no match (a folder's name ends in a backslash; a bare call with
  no listing is error 5), `v49_c_md5_os` `_MD5$` and `_OS$`, `v49_d_clipboard` `_CLIPBOARD$` (the text up to its
  first NUL), `v49_e_clear` what `CLEAR` resets (every kind of variable, `STATIC`, `DATA`, files, dynamic arrays
  released) and `v49_e2_clear_gosub` `RETURN` after it (error 3), `v49_f_param_type` a parameter typed by a
  `TYPE` above (in a SUB, after a `DECLARE`, in an included file in `v49_inc\`), `v49_x01`–`x66` one accepted or
  rejected form each (`x18`: a float constant out of range in `_CAST`, undefined in C++, a different value on each
  build; `x30`–`x38` `CLEAR`'s forms, `CALL CLEAR` accepted; `x60`–`x66` where a parameter's `TYPE` may stand)
- `v50*`: the handler chain, the log statements and `$CHECKING` of `m4-handlers-logging-checking`, measured as its
  task 1.2: `v50_a_chain` `ON ERROR GOTO _NEWHANDLER` and `_LASTHANDLER` (three deep and back, nothing kept, after
  `ON ERROR GOTO 0`, a plain label between, in a SUB and a FUNCTION; error 11 is left out, a critical error no
  handler catches), `v50_b_log` the four log statements and `_LOGMINLEVEL` (2 with the runner's log file), its
  entries in `v50_b_log.log.txt` (the file as a full path, an included one as its includer's folder and the path
  as written; the procedure's C name; a message cut at 199 bytes; include files in `v50_inc\`), `v50_c_checking`
  an error raised below `$CHECKING:OFF` (nothing of libqb runs while it is pending; it is serviced at the next
  checked statement, and `RESUME` runs that statement again), a SUB and an included file below OFF, an `ON
  TIMER` that comes due there, `v50_d_mem` `_MEMGET`, `_MEMPUT` and `_MEMFILL` below OFF (`_FLOAT` left out: the
  old compiler's build crashed on it with checking on too), `v50_e_index` array, member-array and dynamic
  member-array elements below OFF, `v50_x01`–`x28` one accepted or rejected form each (`x12` `$CHECKING:OFF` in an
  `IF` block accepted, `x13` a line number after `_NEWHANDLER`, `x16` `_LOGINFO ("a")` with its log; `x27`, `x28`
  a label with a leading `_` after `_NEWHANDLER`: not defined, and "Invalid name" where it is defined, added on the
  change's review)
- `v51*`: the forms next to the upstream programs that `m4-upstream-rejections` turned into errors, measured as its
  task 1.1, one accepted or rejected form each: `x01`–`x15` a member array's bound (a variable, an unknown name, a
  `CONST` below the block or in a SUB, `LEN`, an element, a FUNCTION: rejected; a `CONST` above with a suffix,
  `_PI`, `ABS(…)`: accepted), `x20`–`x27` a member's type (a later block's type, near words, `* n`: "Undefined
  type"; an `AS type` list its own error), `x28`–`x39` `LBOUND` and `UBOUND` of an element, a value and an
  expression (`LBOUND((a))` and `LBOUND(n)` of a scalar accepted), `x40`–`x54` operators and names in a `CONST`
  (`x50`: `x = OR` outside one), `x60`–`x89` type names by place (`DIM`, `REDIM`, `STATIC`, `COMMON`, `SHARED`,
  parameters, `DECLARE LIBRARY`, `_DEFINE`; `STRING` with a word glued to it; `* n` after other words;
  `_UNSIGNED`), `x90` a `TYPE` named `StringList` (a name that starts with `STRING`) in `DIM`, `DIM SHARED`,
  `REDIM`, `STATIC` and a parameter: accepted; numbers 16–19, 55–59 not used
- `v52*`: what the ten `qb64pe/*` upstream programs of `m4-qb64pe-sources` need, measured as its tasks 1.1 and 1.2:
  `v52_a_instrrev` `_INSTRREV` with and without a start (an empty string or search string, a start of 0, below 0,
  beyond the length, of other types), `v52_b_math` `_ARCSEC`, `_ARCCSC`, `_ARCCOT`, `_SECH`, `_CSCH` of each type
  and at the edges of their domains (outside one: error 5 and 0), `v52_c_files` `_READFILE$`, `_WRITEFILE` and
  `_FULLPATH$` (errors 53 and 76; `_FULLPATH$(".")` is not `_CWD$ + "\"`), `v52_d_asc` the `ASC` statement
  (positions, an empty string: error 5, values converted to LONG and cut to a byte, every kind of string place,
  the place, position and value evaluated in that order); `x01`–`x09` the `ASC` statement's rejected forms,
  `x10`–`x19` `STOP` (ends as `SYSTEM` without a prompt, in a window too; its expression checked as a number, not
  evaluated), `x20`–`x37` `key$`, `exp$`, `base$` in each place (`FUNCTION exp$` and `CONST key$` rejected, `DIM
  key$ AS STRING` its own error), `x39`–`x49` the `$` name of a `STRING * n` array or variable (the same array or
  variable; `DIM a$(3)` beside the array "Type mismatch", `DIM s$` beside the variable the same variable),
  `x50`–`x64` the new built-ins' rejected forms, `x65`, `x66` a dotted name in a procedure beside a main-module
  `TYPE` variable it does not share (a variable of its own), `x67`, `x68` `CONST exp$` and `CONST key!` ("Name
  already in use", as `x32`), `x69`–`x72` the other declarers of `s$` beside a `STRING * n` variable `s` (`REDIM
  s$` and, in a SUB, `STATIC s$` the same variable; `SHARED s$` in a SUB a variable-length one of its own; `STATIC`
  in the main module rejected), `x73`, `x74` `DIM` and `STATIC` mixed in a SUB (`s$` the fixed-length variable
  either way); `v52_builtin_name_suffixes.py` and its `.txt`, the sibling of
  `v15_builtin_names`: every keyword and built-in name with each other suffix, `variable`, `statement` or
  `rejected`; numbers 38 not used
- `v53*`: the built-ins and `$RESIZE` that `qb64pe.bas` needs, measured as task 2.1 of `m4-qb64pe-builtins`:
  `v53_a_window` (`$CONSOLE`) `_CONSOLE OFF` and `ON` with the console a pipe (output goes on while off), `_EXIT`
  with no request (0), each form of the statement `_RESIZE`, the drop built-ins with nothing dropped
  (`_DROPPEDFILE` with an index of 0 or below: empty, no error); `v53_b_colours` `_DEFAULTCOLOR` and
  `_BACKGROUNDCOLOR` after `COLOR` in each kind of screen, of images of each depth, of pages (one that does not
  exist: no error), of a handle of no image or a freed one (error 258, the value 0); `v53_c_system` `_DIR$` of each
  name (the last character, whether it exists, whether it is the desktop's; never the path; the same on any
  Windows machine: libqb asks for each folder with `CSIDL_FLAG_CREATE` and falls back to the user's profile, so
  each exists, `filesystem.cpp` `FS_GetKnownDirectory`), `_SHELLHIDE` exit
  codes (an empty command: error 5 and the value 1), `_COMMANDCOUNT`, the shapes of `_COMPILEDATE$` and
  `_COMPILETIME$`, `_READBIT` of each type; `v53_d_keys` `_KEYHIT`, `_KEYDOWN` (0 and below: error 5) and
  `_KEYCLEAR` (0, 4, -1: error 5) with no key; `x01`–`x64` one wrong form each of the new built-ins (all rejected
  but `_MESSAGEBOX` and `_SELECTFOLDERDIALOG$` with no argument, `_MESSAGEBOX` statement and function with slots
  left out, and `_SCREENMOVE` alone), `x70`–`x83` the forms of `$RESIZE` (any case, in `$CONSOLE:ONLY`, in a SUB,
  two of them: accepted; alone, another word, a blank or a tab by the colon, anything after: "Syntax error"; an
  equals sign for the colon: "Invalid expression"); numbers
  65–69 not used. The programs with a window and keys are screen programs of the corpus (`k02`–`k04`,
  `c15`–`c17`, `tests\corpus\screen\SOURCE.md`)
- `v54*`: line numbers, unsigned literals and a whole array as a value, measured as task 1.1 of
  `m4-line-numbers-whole-arrays`: `v54_a_line_numbers` `ERL` before any numbered line (0), after one, after an
  unnumbered one (the last numbered line run, a numbered handler's too), for `10.5`, `20&`, `4294967296`, in a SUB
  and after it, in an included file (`v54_inc\`), after `RESUME n`; `GOSUB` and `RETURN n`, `ON n GOSUB`, `ON ERROR
  GOTO n` with numbers; `v54_b_unsigned_literals` an unsuffixed literal above 9223372036854775807 printed, in an
  operation (`18446744073709551614 + 1` is -1), stored into `~&&`, `&&`, `DOUBLE`, in `HEX$` and `STR$` (in a
  `CONST`, `x38`, it prints 9223372036854775807, D-027); `v54_c_whole_values` the element a whole array stands for (the first in
  memory, `a(5)` of `a(5 TO 7)`), and `READ`, `INPUT #` and `SWAP` of whole arrays (one item, one element);
  `v54_d_whole_erased` an erased array (0, no error); `x01`–`x38` one form each: the spellings of a line number
  (`010` is `10`, a duplicate; `10.0`, `1.10`, `30#` their own; `010&` gives `ERL` 8, C++'s octal; 41 digits
  "Invalid label!"), a number of another body and `RETURN n` in a SUB (errors), `IF c GOTO n`, `a()` in any
  expression (accepted) and the forms rejected (an assignment's whole value, `SWAP` of two types, a member array,
  a scalar parameter, `LEN` of strings), `-18446744073709551615` (1); `x39`–`x45`, with the review of the change:
  `VARPTR(a())` (the first element's), `08&` and a number of 25 digits (the C++ build fails), an erased array of
  `STRING` printed (empty) and read into (the text shows after later output), of `STRING * 20` printed (blanks),
  `t.m&() = u.m&()` ("Expected array index")
- `v55*`: names and implicit arrays, measured as task 1.1 of `m4-names-implicit-arrays`:
  `v55_a_implicit_headers` below `$DYNAMIC`, an array first named in the line of each kind of block, run twice
  under `RESUME NEXT` (the second allocation raises error 10: the `IF`, a `CASE` and a loop tested at the top run
  their body though the test is false, `LOOP UNTIL` leaves, an `ELSEIF` skips its branch's first statement, a
  `FOR` runs its body with the variable as it was; a `CASE` after one that matched allocates nothing);
  `v55_b_implicit_whole`, `v55_b2_implicit_whole_base1` the whole array `x()` of a name that is no array (`LEN`
  44 for `SINGLE`, 40 under `OPTION BASE 1`; in a SUB 0 and no error); `v55_c_static_bounds` `STATIC` bounds that
  are expressions of constants (taken with their value); `v55_d1`–`d4` `STATIC a(5)` beside a shared array (a
  dynamic one is allocated by it, error 10 at the main `DIM`; one of another type is another array; "Duplicate
  definition" also when the SUB is never called); `x01`–`x75` one form each: built-in names as a place or a target
  (all rejected, "Expected variable =", "Expected variable" or the statement's own error), statements with a
  suffix, names that are no SUB as a statement, after `CALL` or `THEN`, functions as statements ("Syntax error",
  "Expected CALL sub-name"), jumps to built-in names ("Invalid label!", "Invalid label") and lines named like a
  built-in function ("Syntax error"), FUNCTIONs named like built-ins with a suffix ("Name already in use"; `chr&`
  accepted), one leading underscore ("Invalid array name", "Invalid name"; `_CONNECTIONADDRESS$` and `__foo(1)`
  accepted), declared names with blanks around a dot (accepted; beside a `TYPE` variable "DIM: Expected ,"),
  `WIDTH (3) = 5` (an array), `x()` then `x(1, 2)` and `LEN(xs$())` (rejected), `STATIC` bounds of `LEN("abc")`
  (3), a shared variable (its value when the start code runs, 0) and a FUNCTION (what it prints is lost); by the
  change's review, `x85` the whole array `x()` in an index of a store and of a `READ` target (a value: `LEN` 44 and
  88)
- `v56*`: memory and record forms, measured as task 1.1 of `m4-memory-records`: `v56_a1`–`a7` the offsets
  `VARPTR` gives in conventional memory (taken from 65520 down, in the order of declaration, no alignment;
  `COMMON SHARED` first; every `_BIT` scalar takes 4 bytes there, named or not; a string's descriptor 4 bytes, a
  fixed-length string its bytes then a descriptor; a static array of strings a descriptor per element, last first,
  a dynamic one when `REDIM` runs; arrays of numbers, fixed-length strings and a `TYPE` elsewhere), a string's
  descriptor through every kind of assignment (its `VARPTR` never changes), `PEEK` and `POKE` through them, a
  whole array of strings, fixed-length strings or a `TYPE` named without an index (the implicit `SINGLE` scalar);
  `a5` a `TYPE` with a `STRING` member in conventional memory (its strings are never made: the program crashes,
  exit 139); `b1`–`b5` `VARPTR$` (a type byte, then the offset; of a fixed-length string the descriptor's offset)
  and `SADD`; `c` `HEX$`, `OCT$`, `_BIN$` of `VARPTR`, `VARSEG` and `_SCREENEXISTS` (width 0: `HEX$` of -1 is
  empty); `d` graphics `GET`/`PUT` of a plain variable, a string (its characters), a member (from it to the end of
  the variable), an undeclared name, an element of an array of strings (its characters) and of fixed-length
  strings or a `TYPE` (to the array's end), error 5 when too small; `e`, `e2` file `GET` of `und()`, `unl&()`,
  `und$()` (element 0, as a string) and `_UCHARPOS` of `nd&()`, `PUT` of `uns$()` rejected; `f1`–`f4` `FOR` over
  a member (`r.v`, `ro.n.v`; `r.m(i)` evaluates its index at every pass); `g1`, `g2` `LEN` of a whole member array
  of strings (8 bytes an element) and `_MEM` of a `TYPE` with a `STRING` member; `t01`–`t09` `VARPTR`, `VARSEG` and
  `VARPTR$` of `TYPE` variables, members and elements (`VARPTR(r)` of a `TYPE` variable is the old compiler's
  internal error; `VARPTR$(r.v)` gives the variable's offset, not the member's); `x01`–`x30` one form each:
  `VARPTR$` of an element of fixed-length strings or a `TYPE`, `SADD` of a number, a member, an element of
  fixed-length strings or a `TYPE` (rejected), `VARPTR` of a `_BIT` scalar (accepted) and of a `_BIT` array,
  `VARPTR$` and `SADD` of `sa()` (element 0), `FOR` over a whole member array or a fixed-length string member,
  `STRING * n` with a float `CONST` (rounded half to even), a string `CONST`, an unknown name or a variable, the
  name `fs$5` as a SUB, a `CONST` or a member (rejected) and as a parameter (accepted), `LEN` of a `TYPE` with a
  `STRING` member ("UDT must have fixed size"), `VARPTR` of members of such a `TYPE`, `STRING * n` of a member
  with a `CONST`
- `v57*`: statements and metacommands, measured as task 1.1 of `m4-statements-metacommands` (its `design.md`, D1,
  lists what each group found): `m01`–`m09` unknown and bare metacommands ("Syntax error", also in an included
  file; nothing in a branch not taken); `s01`–`s20` the old compiler's stubs ("Command not implemented", also
  after `CALL` and when not reached; `RESET`, `CALL RESET` and `CALL CLOSE` compile); `r01`–`r19` `RUN` with no
  argument, a label, a line number, from a SUB and a FUNCTION, of a file (error 53), with the screen, the timer,
  `COMMON SHARED` and `STATIC` after it, and its rejected forms; `r20`–`r24` (review of the change) `RUN` of a
  string `CONST`, with or without its suffix, and of a name under `DEFSTR`, assigned or not (a file, error 53), and
  of a numeric `CONST` (a label, "Label not defined"); `x01`–`x12` `RESUME` in a SUB reached from a
  main-module handler (the SUB is left; with no error, error 20), in a FUNCTION (the C++ build fails) and its
  labels; `p01`–`p16` places in parentheses in `SWAP`, `READ`, `INPUT`, `LINE INPUT`, `LBOUND` and `UBOUND` (all
  the place itself); `o01`–`o21` an argument left out of a function ("Invalid expression" the last, "Incorrect
  number of arguments" or "Syntax error" another; `INSTR(, a$, b$)` compiles); `f01`–`f11` a program FUNCTION as
  a statement; `l01`–`l04` a library and a program procedure of one name (the header in `v57_lib\`); `a01`–`a04`
  `ALIAS` outside a library; `c01`–`c03`, `c05`–`c08` `_RED` beyond the palette in a `CONST` (0 in mode 0; in mode
  13 "UNEXPECTED INTERNAL COMPILER ERROR!"; `c04`, `c09`, `c10` not kept: their value changed from build to build,
  0, 1, 32 or 179, and `_RED(65535, 0)` crashed `qb64pe.exe`); `g01`–`g12` a `$IF` between two settings of a flag
  (no branch compiled; a `CONST` of the branch the line's value chooses is "Name already in use" where used);
  `j01`–`j06` (review of the change) a label or line number in such a `$IF`'s branches ("Label not defined" for a
  `GOTO`, `GOSUB` or line number naming it, also in a SUB; no jump compiles), and a `DO` opened in a `$IF` and
  closed after its `$END IF` ("PROGRAM FLOW ERROR!", also where the two passes agree);
  `b01`–`b20` blocks, SUBs and FUNCTIONs opened in one file and closed in another, both ways (all compile), with
  the files in `v57_inc\`; `b21`–`b25` (review of the change) a `NEXT` inside a `$IF` of an included file for a
  `FOR` of the main file ("NEXT without FOR"), and a `CONST` in the main-file part of a SUB opened in an included
  file: the SUB's (0 in the main module, "Name already in use" for a main-module `CONST` of the name after it, a
  `TYPE` in the SUB sized by it compiles, one of the main module after it "Invalid number/constant after STRING *
  type"); `h01`–`h04` the function `_SCREENHIDE`; `e01`–`e13` neighbours of the forms the parser
  marked; `u01`–`u06` `PALETTE USING`; `t01`–`t03` `STRING * n` members with a `CONST`
- `v58*`: the built-ins no program used, `$ERRORLOCATION` and `$USELIBRARY`, measured as task 2.1 of
  `m4-builtins-remaining` (its `design.md`, D1): `f01` the hyperbolic functions of each type and out of their
  domain (the C library's `nan` and `inf`, no error), `f02`–`f04` their values stored into each type (the `CONST`
  evaluator rejects them, `x107`), `f05`–`f08` the gradian conversions beside the `CONST` of the same literal (the
  `CONST` evaluator's `_D2G(90)` is 99.99999999900001, the expression's 100: they need not agree), `f09` the bit
  functions of each integer type, a bit of 64 or -1 (the x86 shift mask), floats, `f10` the MBF conversions' bytes
  and values, their errors (a value too large for the format, a string too short), `f11` `_COMPILERVERSION$`
  (`QB64-PE v4.7.0-GLFW-UNKNOWN` for the clone), `_ENVIRONCOUNT` beside a count of `ENVIRON$(i)`, `_UPTIME` as
  comparisons, `LPOS` (1, error 5 above 3 or below 0), `f12` the lock keys in a console program (0, no window to
  read), `f13` `_CONSOLEINPUT` and `_CINP` with nothing waiting (0), `f14` `_DISPLAY` (-2 in screen 0, `_DEST`
  after `SCREEN _NEWIMAGE`), `_SCALEDWIDTH` and `_SCALEDHEIGHT` (640 and 400 for 320 by 200: the window is
  doubled), `_SMOOTH`, `_DESKTOPREFRESHRATE` and the lock keys as comparisons in a hidden window, `f15` the
  dialogs compiled and never run, `f16` `INPUT$` on a file (with and without `#`, past the end: error 62, a negative
  count: 52, a file open for output: 75, not open: 52; `x112`–`x116` its rejected forms, `INPUT$(1, #)` "Invalid
  expression"); `s01` the emulated ports in screen 13 (the palette through `OUT`/`INP`, port
  `&H60`, a port not emulated, `_BLINK` -8 after `OUT &H3C0, 8`, error 6 for `INP` outside ±65535 and nothing for
  `OUT`), `s01b` `WAIT` (returns, also for a port not emulated; error 6 out of range), `s02` `FILES` in `v58_fil\`
  (the 8.3 path, entries padded 8.3-style, `.` and `..` of a folder, the free space on the entries' line when the
  console's position is 1, error 53 for no match; masked by `tests\verification\normalize\v58_s02_files.normalize`),
  `s03` `DATE$ =` and `TIME$ =` (nothing changes), `s04` the console statements (`_CONSOLECURSOR` bare accepted,
  `x33`), `s05` the display statements (`_DISPLAYORDER` bare and with a word twice, `_FPS` bare: accepted,
  `x40`, `x41`, `x44`), `s06`, `s06b` `_BLINK`, `s07`, `s08` the lock-key and desktop statements compiled only;
  `i01` `INSTR` with its start left out (the search starts at 1); `e01`–`e29` `$ERRORLOCATION` (the critical
  error's message names the line of the recursive call, of the division, and the included file's name; a joined
  line by its last physical line; `ON` and `OFF` in one program are the error at the first `$ERRORLOCATION` line,
  also across an included file and a `$IF` taken; `ON` twice and a setting in an included file alone hold; `ERL`,
  `_ERRORLINE` and other errors unchanged; `$ERRORLOCATION` bare, `:MAYBE`, with a blank or a comment: "Syntax
  error"; `e27` a `DYNAMIC` library that does not exist, rejected when compiled ("DYNAMIC LIBRARY not found"),
  `e28` a function the library lacks, error 260 at the `FUNCTION` line, `e29` an error in a `$USELIBRARY` top
  file, at its line and name, with `v58_root`'s `test/eloc`), include files in `v58_inc\`; `u00`–`u27` `$USELIBRARY` with the test libraries of `v58_root\libraries\`
  (each program's `.root` sidecar names the folder, recorded with the runner's copy of the release,
  `tools\legacy_tests\README.md`): each kind of file, two libraries (top files last-first, bottom files in
  order), one named twice or by a library's top file too ("Name already in use": included once per line), a
  library that uses another (its files first), the descriptor's sections, quotes, `;` and `'` comments, key case
  and blanks, an empty value and no section (nothing included), `$USELIBRARY` in an included file, in lower case,
  without the colon, as `$USELIBRARYX`, with a tab after the name (all accepted), the three errors, a `$IF`
  branch not taken, after a colon, `u17` without the sidecar (the release's own "descriptor not found"), and `u27`
  a `DECLARE LIBRARY` header found beside the library's top file (`test/header`); `n01`–`n05`
  a built-in with its result's suffix (`_UFONTHEIGHT&`: "Invalid variable name", "Invalid array name"); `x01`–`x111`
  one accepted or rejected form each (the five accepted above and `_SETBIT(1, 1.5)`; the hyperbolics,
  `_SETBIT`, `MKSMBF$`, `_COMPILERVERSION$` and `_ENVIRONCOUNT` in a `CONST` "Unexpected element"; a function as a
  statement "Syntax error", a statement as a function "Name already in use" or "Invalid array name")
- `v59*`: `SUB _GL` and the OpenGL names, measured as task 1.1 of `m4-sub-gl` (its `design.md`, D1). OpenGL gets a
  hardware context on the runner's hidden desktop (the machine's driver; the renderer is printed only as named).
  `a1`–`a6` the forms accepted: plain, `STATIC` (a local kept between calls), in an included file (`v59_inc\`), in
  lower case with `()` and the OpenGL names in any letter case, a SUB defined before it using a routine; under
  `$CONSOLE:ONLY` and `$SCREENHIDE` it compiles and is never called; `b1`–`b4` the names without `SUB _GL` (a
  statement "Syntax error", a function and a constant "Invalid variable name"); `c` the constants (585 of them:
  values, a `#define` naming an earlier one, `_INTEGER64` arithmetic, the suffixes as for a `CONST`); `d` the
  conversions read back (a float rounded half to even into `GLint`, -1 into `GLuint` as all ones, 256 into
  `GLboolean` as 0, an out-of-range clear colour clamped, -1 into `GLenum`: `GL_INVALID_ENUM`); `e`, `e2` the
  functions (`_glGetString` a `STRING`, empty for a name OpenGL does not know; `_glGetError` an `_UNSIGNED LONG`);
  `f1`–`f9` the errors: 270 for a routine with a helper outside `SUB _GL` (in the main module or a SUB it calls,
  `_glGetString` too) and 271 for `END` or `SYSTEM` inside it are libqb's critical errors (a message, exit 0, no
  handler runs; each program waits after the call, since lines printed just after it race the program's end), the
  routines without a helper (`_glFlush`, `_glGetError`) and `_gluPerspective` raise nothing, `STOP` inside it hangs
  (timed out); `g` reading back (a cleared pixel, the viewport, `_glIsEnabled`, `_glGetError`); `h1`–`h3` the SUB
  called under `_GLRENDER _BEHIND`, `_ONLY`, `_ONTOP`; `x01`–`x47` one accepted or rejected form each (`SUB _GL`
  with a parameter, as a FUNCTION, twice or with a suffix "Invalid name" or "Type symbols after a SUB name are
  invalid", a call "Cannot call SUB _GL directly", a program's name or `CONST` of an OpenGL name "Invalid name", a
  `CONST` naming an OpenGL constant "Unexpected element"; accepted: `CALL _glViewport(…)`, `_GL_TRUE&`, a `LONG` or
  a whole array where an `_OFFSET` goes, `DECLARE SUB _GL ()`, a constant as a `DIM` bound and a `CASE`; `x48`–`x54`:
  by the review of the change, a routine with a suffix as a statement "Syntax error" and after `CALL` "Expected CALL
  sub-name", a count error of a one-argument routine, the third argument a string "3rd sub argument requires a
  number", a constant as a member's bound or `STRING * n` rejected and as a variable's `STRING * n` accepted;
  `x55`–`x57`: by the review of those fixes, a suffix with empty parentheses in an expression "Invalid array name"
  and as a statement "Syntax error", after `CALL` without arguments "Expected CALL sub-name")
- `v60*`: the forms steps 2 and 3 of M4's plan left marked, measured as task 1.1 of `m4-left-marked` (its
  `design.md`, D1–D5): `a1`–`a7` `STATIC v(bounds)` whose bound reads a shared variable, an element of a shared
  array, a main-module `CONST` or calls a FUNCTION (read when the start code allocates the array: at the start,
  also for a SUB never called, and when a handler is entered while `ERASE` has released it, with the values of that
  moment; a FUNCTION does not run while the array is allocated, what it prints at the start is lost and later
  seen; several bounds in file order); `b1`–`b10` in a procedure, `REDIM` of a shared array whose bound first names
  an array used without `DIM` (the name is the procedure's array in the whole procedure, above the `REDIM` too and
  below `SHARED sd()`, new on each call also in `SUB … STATIC` and with `_PRESERVE`; other procedures and the main
  module keep the shared one; in a list only that item; `b7`: named above the `REDIM`, the shared array is given
  the bounds); `c1`–`c6` `FOR` over an element of a member array (steps, `EXIT FOR`, a nested member, an index out
  of range at `NEXT` under a handler, every numeric type, `_OFFSET`, two dimensions); `d1`–`d8` a `TYPE` that holds
  a `STRING` in conventional memory (offsets of members, nested and two strings, among scalars, `VARPTR$` of a
  number member; `d5` an element's string used, no crash; `d6` a variable's string used, exit 139; `d7` `VARPTR`
  of an element's `STRING` member and `d8` `VARPTR$` of a `STRING` member: the C++ build fails)
- `v61*`: the forms QB64pe's `qbasic_testcases` need, measured as task 1.1 of `qbasic-testcases` (its `design.md`,
  D1–D4): `a1`–`a10` `VARPTR`, `VARSEG` and `SADD` of a procedure's variables (a local allocated from the top of
  `dblock` on each call and given back, the second call's at the same offset; a `STATIC` one, also those of `SUB …
  STATIC`, allocated at the start after the main module's, so a later call's locals lie below it; every numeric
  type, strings, a fixed-length string, a `TYPE` and its members, `STRING * n` members at their offset, local and
  `STATIC` arrays, a `REDIM` there, implicit variables, recursion 2 bytes a level; `a10` the name of a FUNCTION
  without parameters is a call there, "Expected reference to a variable/array"); `p1`–`p8` parameters whose
  address is taken (a `TYPE` through a chain of three and from a SUB's variable, an array parameter with static,
  dynamic, `COMMON` and a SUB's arrays, a `REDIM` of one, a scalar called with a literal, a variable in
  parentheses and an expression, each call site a slot of its own placed among the variables in source order
  (`p8`), an element and a member, a member of a `TYPE` parameter and an element of an array parameter passed on;
  `VARPTR` and `VARSEG` of a scalar parameter are those of where its argument lies, an array's segment too; a
  string expression's copy is not in conventional memory, `VARPTR` 0); `p9` `VARSEG` and `VARPTR` of an element of
  a member array of a `TYPE` parameter, called with an element of a `TYPE` array (`VARSEG` the nearest segment,
  4177, `VARPTR` the offset from `dblock` cut to 16 bits, 20, so a `POKE` through the two misses the element);
  `p10` `VARPTR$` of a scalar parameter called with an array element, a member and a value (its offset taken from
  `dblock` as for a variable, which for the element equals `VARPTR`'s only because the array's segment is 4096
  above `dblock`'s); `px1`–`px8` a plain variable passed there (main, shared, a SUB's, a string, through a
  parameter, implicit, a scalar parameter passed on, a fixed-length string): "UNEXPECTED INTERNAL COMPILER
  ERROR", as is `px9`, `VARPTR` of a whole `TYPE` parameter; `px10` what a SUB writes through the address
  reaches the caller's variable, in QB64Rust only (D-124); `c1`–`c9` `CALL ABSOLUTE` (a far return, a store through an
  argument, a string's descriptor offset and a `SINGLE` slot, in a SUB with a literal, a `DOUBLE` and shared
  variables and `SADD` of a `STATIC` string as offset, `INT 33h` answered by libqb, the program's own `SUB
  ABSOLUTE` called only without `CALL`; `ABSOLUTE` without `CALL` "Syntax error", `CALL ABSOLUTE` without
  parentheses "Expected CALL sub-name (...)"); `m_<name>` a `TYPE` member named like each name of the old
  compiler's reserved table and some built-ins, written by `v61_members.py` (refused, "Name already in use", the
  names with `HASHFLAG_TYPE`, `_OPERATOR`, `_CUSTOMSYNTAX` or `_XELEMENTNAME`; `AS`, `DATA`, `ELSE`, `REM` and `END`
  with other messages; a single leading underscore "Invalid name"; every other name taken)
- `v62*`: the fixes, QB64pe's side of each always-on fix of `studies\39`, measured as task 1.2 of `fixes-switch` (its
  `design.md`, D5): `a1`, `a2` `DIM` and `REDIM` with a count below zero under a handler ("Out of memory", which the
  handler does not receive; row 3); `b1` `STATIC a(5)` in a SUB beside a shared static array ("Duplicate
  definition" at the start; row 4); `c1`–`c5` an erased whole array used whole (row 7): `PRINT` gives 0, but `READ`
  and `LINE INPUT #` store into libqb's `nothingvalue` so every later `PRINT` ends with the text, `SWAP` with an
  allocated array gives it the zero, `FIELD` leaves spaces after every later `PRINT`, `PUT` and `GET` do nothing;
  `d1`–`d5` a `_MEM` block of a released array (row 8): after `REDIM` `_MEMEXISTS` gives 0 and `_MEMPUT` ends with
  "Memory has been freed", as for a SUB's local dynamic array after the SUB (`d5`) and unlike after `ERASE`
  (`v32_d29`), `CLEAR` (`d3`) and `RUN` (`d4`), after which the block stays valid and writes into released memory
  (`d3` and `d4` keep the block in a file); after `ERASE` of a static array it stays valid and writes into the
  array (`d2`); `e1`, `e2` a `STRING * n` element and member passed to `char*` (row 10): C reads on into the next
  element or member and upper-cases them too, and the element's index is evaluated once; read in the C++ of `qb64pe
  -z`: an element is passed as `(char*)(qbs_new_fixed(&data[i * n], n, 1))->chr`, its own bytes with the next
  element after them, no NUL; `f1`–`f4` `RESUME`, `RESUME 0`, `RESUME NEXT` and `RESUME label` in a FUNCTION called
  by a main-module handler (row 13): the first three are a C++ build failure (a bare `return;` in a function with a
  value), `RESUME label` goes to the FUNCTION's label; `f5` the block of a SUB's local after `RESUME NEXT` leaves it
  (still valid, -1, where the SUB's end makes it 0); `g1` `RUN` from a SUB again and again ("Out of stack space"
  after about 2,400 runs; row 14); `g2`, `g3` the output of a `$CONSOLE:ONLY` program after `RUN label` and `RUN
  100` from a SUB (lost) and after `RUN` with no argument (kept: the program's start, `S_0` in the C++ of `qb64pe
  -z`, selects the console with `sub__dest(func__console()); sub__source(func__console());`, which `RUN` with no
  argument runs again and the others jump past); `g4`, `g5`, by the review of the change: `RUN` from a FUNCTION
  called in an expression with a second FUNCTION after it, and from a FUNCTION called in a loop below
  `$CHECKING:OFF` (both start again at once: nothing of the statement after the call runs); `h1` `_CAST` of a `DOUBLE` and a `SINGLE` variable to each integer
  type, in range, out of it, NaN and infinity (the narrow types through the low bits of a 32-bit conversion, whose
  out-of-range value is -2147483648; `_UNSIGNED LONG` through a 64-bit one; `_UNSIGNED _INTEGER64` as
  `a | (b AND (a < 0))` of the 64-bit conversions `a` of the value and `b` of the value less 2^63; row 16), `h2` the
  same values as constants (the C++ cast is undefined, and g++ folded each to another value)
- `v63*`: the libqb fixes, QB64pe's side of each always-on fix of `studies\39` that lives in libqb, measured as task
  1.2 of `libqb-fixes` (its `design.md`, D8): `a1`–`a5` console reads at the end of a redirected input (row 2):
  `LINE INPUT` and `INPUT` from the null device wait for ever (`a1`, `a5`), as does `LINE INPUT` on a last line with
  no newline (`a2`, its `.stdin` holds `abc`); `INPUT$` with no file number waits for ever even with data on its
  input, since it reads only the keyboard buffer that console events fill (`a3`, its `.stdin` holds `abcdef`), and
  from the null device (`a4`); `a6` (2026-10-28, from the review of `libqb-fixes`) reads a redirected input with
  CR LF line ends: `LINE INPUT` drops every CR (`e` CR CR LF reads as `e`), `INPUT` reads `c,d` as two fields, and
  the program stops before the end of its input; the new compiler passes it, and its `INPUT$` read of the same kind
  of input (CR LF as one LF, a CR alone kept, Ctrl+Z the end) is the CLI test
  `input_string_reads_redirected_input_in_text_mode`; `b1`–`b5` `BLOAD` and `BSAVE` at the top of the block of conventional memory (1,114,099
  bytes; row 5): a `BLOAD` of 1000 bytes to `&HFFFF:&HFFF0`, given or from the file's header, writes past the block
  with no error (`b1`, `b4`), one of a file whose header gives size 0 and whose data is 200,000 bytes crashes (`b2`,
  exit 139), a `BSAVE` there writes a file of 1007 bytes read past the block (`b3`), and the block's last 19 bytes,
  which fit, are saved and loaded (`b5`; the 3 at offsets past `&HFFFF` read 0 through `PEEK`); `c1`–`c4` `_MEMNEW(0)`
  blocks freed (row 9): first of all and between two 16-byte blocks they free cleanly (`c1`, `c3`), two after a
  freed block crash (`c2`, exit 127), freed twice is error 307 (`c4`); `d1` `_STATUSCODE` of a host handle (error 52)
  and of the same handle closed (exit 139; row 11); `e1`, `e2` `ERROR 11` and an integer `\` or `MOD` by 0 under a
  handler: "Division by zero", which the handler does not receive, ending the program at the first (row 12); `f1`
  bit numbers and shift counts of 64 or more and negative ones as constants and in a LONG variable: the same values,
  each masked to its low 6 bits (rows 17, 18); `f2` the program of the fix `bit-number-check`, bit numbers in a
  variable under a handler, with its fixes-on output in `tests\verification\fixed\`; `g2` (2026-11-18, QB64pe
  issues 278 and 559, `DIVERGENCES-QB64PE.md` D-066) a string that makes the string pool grow past 4 GB: one of
  1,123,123,123 bytes assigned seven times crashes at the fourth (exit 139). With the fix it commits up to about
  4.5 GB of memory. A `g1`, two strings of 1.5 GB at once, crashed the same way before printing anything; it was
  not kept, as it needs 6 GB and covers the same edit; `g3` (2026-11-18, D-067) a concatenation past the longest
  string, 2,147,483,647 bytes, under a handler: `a$ + a$` with `a$` of 1.2 GB crashes before anything is printed
  (exit 139). With the fix it commits up to about 4.5 GB. On Linux (task 5.5 of
  `m7-linux`, QB64pe's Linux build) `a1`–`a5` wait for ever the same way; four have Linux recordings
  (`.linux.out.txt`): `a6`, where `LINE INPUT` ends a line at a CR as at an LF, so `ab` CR LF reads as `ab` and an
  empty line, and `INPUT` then gets two empty fields; `b2` and `d1`, whose crashes exit with 127; and `c2`, whose double
  free the C library reports on standard error
- `v64*`: the two member-array forms `SOMEDAY.md` listed as not measured (2026-10-30, at the user's request):
  `a1` a `_DYNAMIC` member array of an array element beside other targets of one `ERASE` (the statement goes on
  with every target after an index out of range raises, and that target releases the member of element 0, as a
  store of the old compiler does, D-004; the index of each such target is evaluated twice, its FUNCTION called
  twice, but once an error is pending a later target's index is not evaluated again or at all, and the target
  releases the member of element 0: `ERASE a(9).d, a(one(1)).d` does not call `one` and leaves `a(1).d`); `a2` the
  same target alone (the index evaluated twice there too, once when the first evaluation raises, element 0
  released for an index outside). The new compiler evaluates each index once (`DIVERGENCES-QB64PE.md` D-055), so
  both are on `tests\verification\known.list`; the rest of their output is the same. `b1`–`b3` `REDIM t.v(0) AS
  LONG` under `OPTION BASE 1`, of a member declared `v(0 TO 3)`, `v(0)` under `OPTION BASE 0` and `v(1 TO 1)`:
  "Invalid array bounds" each, so the number 0 has no rule of its own there, `1 TO 0`, as in the `TYPE` block
  (in a `DIM` it keeps `0 TO 0`); `b4` the same `REDIM` of a `_DYNAMIC` member and of a plain dynamic array, also
  with `_PRESERVE`, at run time: bounds `0 TO 0`, no error; `b5` a plain array under `OPTION BASE 1`: `DIM s(0)`
  is `0 TO 0`, `REDIM x(n)` with `n` = 0 and `REDIM x(0 + 0)` raise error 5 and leave `LBOUND` 1 and `UBOUND` 0
  (QB 4.5 beside it: `DIVERGENCES-QB45.md` Q-016)
- `v65*`: `REDIM` of a `_DYNAMIC` member array of an array element (2026-10-30). `a1` beside other targets of one
  `REDIM`: as `ERASE` in `v64_a1`, the statement goes on with every target after an index out of range raises,
  that target takes the new bounds for the member of element 0, and while an error is pending a later target's
  index is not evaluated (element 0 again); unlike `ERASE`, each index is evaluated once, and with `_PRESERVE`
  the values stay. `a2` alone: every bound first, lower before upper, first dimension first, then the index; a
  dimension with no element raises error 5 there and a bound may raise error 9, after which the index is not
  evaluated and element 0 takes the bounds (only the first error is handled); a FUNCTION in a bound that erases
  the same member, gives it two dimensions or other bounds does no harm, the `REDIM` then giving its bounds, and
  `_PRESERVE` keeps what the FUNCTION left. With `dim-empty-error` on (`tests\verification\fixed\`, written by
  hand), an error of the bounds leaves element 0's member not allocated, and an index out of range allocates as
  without the fix
- `v66*`: the forms `SOMEDAY.md` listed as not measured (2026-10-31, at the user's request), one form or one
  question per program, most with the row's form on the last line or printed. `a01`–`a21` addresses: of a `TYPE`
  variable that owns a `_DYNAMIC` member array and of a `_MEM` variable, `VARPTR` is "UNEXPECTED INTERNAL COMPILER
  ERROR", `SADD` "User defined types in expressions are invalid", `VARSEG` 80 and `VARPTR$` three bytes of type 0;
  `VARPTR` of a whole array of strings is an offset (65504), of fixed-length strings and of a `TYPE` 0, `VARSEG` of
  it 80, `VARSEG` of a `_BIT` array or element 4176; `VARPTR` of a member whose type is a `TYPE` is an internal
  compiler error; `VARPTR$` of a member of an element is "VARPTR$ only accepts variable-length string arrays", of
  a member array's element the variable's offset (as for a member, `v56_t05`); a `_BIT` array in graphics `GET` or
  `PUT` is "Variable/element cannot be _BIT aligned"; a FUNCTION in the index there runs twice in each; `X` with
  `VARPTR$` in `DRAW` and `PLAY` runs the string (an invalid letter inside raises error 5 as outside).
  `b01`–`b16` `_MEM`: `_MEMGET`, `_MEMPUT`, `_MEMFILL` with a `TYPE` that holds a `STRING`, and `_OFFSET` of a
  `STRING` member, are "UDT must have fixed size"; with an element or member of variable-length strings they compile;
  `_OFFSET` of a whole array of strings is "Cannot pass array of variable-length strings", of an element compiles;
  through an element of a member array of `TYPE` elements `_OFFSET` is the member's place, and `_MEM` of such an
  element runs to the end of the array; `_OFFSET` of a whole `_DYNAMIC` member array and the three statements with
  an element or the whole of one compile and work. `c01`–`c28` names: `p . q(1)` makes the array used without `DIM`
  `p.q`, `c . k` is the `CONST`, `f . g = 7` sets the FUNCTION's result; `DIM g(3)` beside `COMMON SHARED g() AS
  DOUBLE` leaves the plain `g(1)` the `COMMON` array (error 9); `_MEM(x())` of no array makes it (0 to 10); `LEN`
  of a whole array of an owner type is an error, of a whole `_DYNAMIC` member array its bytes; a name that is no type
  after `_UNSIGNED` or in a `REDIM` of a member gives the place's own message (as `v51`); `REDIM`, `STATIC`,
  `COMMON` of `a$()` beside a `STRING * n` array `a` are "Type mismatch", and `COMMON SHARED s$` beside such a
  variable names it; `ASC((a$)) = 65` stores into `a$`; `x() = 1` is "Expected array index", `READ x()` makes the
  array and reads into its first element; `s$ 1` for a SUB `s` and an unknown `_NAME` statement are "Syntax error";
  `_ENCODEURL$(1) = "a"` is "String required for function"; in a SUB, `STATIC a()` beside a shared array names the
  shared one, `STATIC a(5, 5)` beside one of one dimension is "Cannot change the number of elements an array has!",
  and `STATIC v(n)` with a local bound fails the C++ build; `CALL INTERRUPT` and `INTERRUPTX` `&H33` run (mouse
  reset: -1, 3); `LEN` and `REDIM` above its block of a `TYPE` whose member bound names a `CONST` work.
  `d01`–`d10`: a `DECLARE LIBRARY` SUB as an `ON TIMER` handler builds with no argument (`d09`, the header
  `v66_d_lib.h`) and fails the C++ build with one (`d01` srand, `d10`); `_EMBEDDED$(("h"))` is an error;
  `_RGB32("a")` in a `CONST` is `&HFF000000`; an infinite value inside a `CONST`'s function or power is
  "Unexpected argument: INF" or "Unexpected element 'INF'", while `SIN` of an infinite `CONST` is 0 (D-029).
  `e01`–`e18`: a name of 41 characters of any kind (a parameter, a label, a `DECLARE LIBRARY` name, `_` and 40
  letters among them) is "Identifier longer than 40 character limit"; 40 letters and a suffix, 40 characters of each
  kind, and a word of 41 in a comment, a string, `DATA` or a `$IF` branch not taken compile; a dotted name of two
  parts of 30 is "Invalid variable name" for a variable, "Invalid name" for a `CONST` or a SUB (`e17`, `e18`; a
  short dotted `CONST` and SUB compile, `v66_c02`, `v55_x61`). `f01`: `ON TIMER` events during `TIMER STOP` run once at `TIMER
  ON`, and one during a slow handler does not run at the statements after it (no doubled event seen). `g01`–`g11`
  arguments left out: `SCREEN(1, , 1)` is "Incorrect number of arguments", `LBOUND(a, )` and `UBOUND(a, )` "Syntax
  error"; the middle or first argument of `_LOADIMAGE`, `_LOADFONT`, `_UPRINTWIDTH`, `_UCHARPOS`, `_SNDNEW`,
  `_INSTRREV`, `_INPUTBOX$` and `_OPENFILEDIALOG$` may be left out
- `v67*`: `_BIT` parameters (2026-11-02, `DIVERGENCES-QB64PE.md` D-057). The reference commit fails its C++ build
  for every program but `b`, which it rejects at line 5 ("Cannot pass _BIT array offsets"). So the recordings say
  `(not compiled)`, and each program is judged by its `tests\verification\diverged\` sidecar. Each sidecar equals
  the output of a build of upstream's `main` at `8070eebd2`, which has the fix `fae85f8e1`. `a_values`: a copy
  is not cut to the width until stored (`s 100` to `_BIT * 5` prints 100, then 4). `c_signs`: a `_BIT * 3`
  variable is passed by reference to an `_UNSIGNED _BIT * 3` parameter, and is left holding 6; another width, a
  `LONG` and parentheses give copies. `d_alias`: the parameter is the variable itself, also a SHARED one, from a
  SUB, a FUNCTION and a `DECLARE`d SUB. `e_wide`: 33 and 40 bits. `f_element_paren`: an element in parentheses
  is a copy
- `v68*`: the warnings of `qb64pe -w` (2026-11-06, OpenSpec change `lints`, task 5.1). Besides the usual
  recordings, `v68_warnings.py` records `qb64pe -z -w -q` for each program into `v68_warnings\<name>.txt`, which
  the CLI test `qbpe_warnings_as_recorded` compares with `qb64rust -w -z`. "Unused variable" (`a_unused`,
  `a2_types`, `a3_more`, `a4_params`, `b_shared`, `c_input`, `d_include`): given for a variable made by `DIM`,
  `DIM SHARED`, `REDIM`, `STATIC` or a parameter that is never named again. An assignment counts as a name
  (`a3` `setonly`). A parameter is reported also after a `DECLARE`, with a suffix or an `AS` clause, and in a body
  of comments only (`a4`). It is also given for a FUNCTION's result the FUNCTION never assigns, at its header; never for a variable made by its first use (read
  once, set once, a `FOR` counter, an `INPUT` target, an array used without `DIM`), nor for `COMMON`, `COMMON
  SHARED` or one a `SHARED` statement made. The detail is the name as declared with QB64pe's suffix for its type
  (`~&`, `$5`, `` `3 ``, `%&`, none for a `TYPE` and `_MEM`) and `()` for an array, padded to the longest name
  reported plus one, two blanks, then the type's name (a `TYPE` as its `TYPE` line writes it). In an included file
  the warning names that file and its line (`d_include`). QB64pe prints these after all other warnings. "Empty
  SELECT CASE block" (`e1`): at the `END SELECT` of a `SELECT` with no `CASE`; a statement before the first
  `CASE` is the error "Expected CASE expression" (`e2`, `e3`). "Duplicate constant definition" (`f1`): a `CONST`
  repeated with the same value, the detail `name = value` with the name as written without its suffix and the
  value evaluated (`e = 6` for `2 + 4`), a string as `"x",1`; another value is "Name already in use" (`f2`).
  "Feature incompatible with $DEBUG mode" (`g1`, `g2`): `CHAIN` and `RUN` in a program with `$DEBUG`, also
  outside the IDE, with the detail `CHAIN` or `RUN`. In `f1`, `g1` and `g2` QB64pe compiles the program twice and
  prints each warning of the pass twice
- `v69*`: the order in which the parts of one expression, call or statement are evaluated (2026-11-07, OpenSpec
  change `eval-order-left-to-right`; spec `language/evaluation-order`). Each FUNCTION prints its name and argument,
  so the output shows the order the calls ran in. QB64pe's Windows build evaluates them left to right in the order
  of its C++: the operands of each operator (`a_operands`); the arguments of built-in functions (`b`), of
  FUNCTIONs, SUBs and library functions (`c`); `FIELD`'s file number, then each target's index before its width
  (`e`); `LSET`, `RSET` and the `MID$` statement, target first (`f`); `_ASSERT`'s condition before its message
  (`g`); the coordinates and colors of `PSET`, `LINE` and `CIRCLE` (`h`); `PUT` and `GET` (`i`). A store into an
  element evaluates the index first, and a number stored through a member is evaluated before the index (`j`).
  Only the part of `_IIF`, `_ANDALSO` and `_ORELSE` that is needed runs (`k`). When two parts raise, the first one's
  error is reported, and two index checks give error 9 either way (`d`, `l`). `m` holds places no other program
  reaches: `MID$`, `INSTR`, `_RGB32`, an element with two FUNCTION indexes, `CHR$ + CHR$` and `SWAP`. None has a
  Linux recording: QB64Rust gives the Windows order on Linux too (`DIVERGENCES-QB64PE.md` D-060).
- `v70*`: forms that community programs use, found by the GitHub survey (2026-11-09, `studies\44` §2). QB64pe
  accepts a SUB and a FUNCTION of one name, in either order and with a `DECLARE` for each: the name as a statement
  runs the SUB, as a value the FUNCTION (`a1`–`a5`). A `_` at a line end is a continuation also against the word
  before it: `or_`, `_ANDALSO_`, `a_` and `a_b_` (`b1`–`b4`). A `STRING * n` member takes `$` (`v.s$`) but not
  `%`, "Incorrect symbol after element name" (`c1`, `c2`). `< =`, `> =` and `< >` with a space are operators, and
  so are `=<` and `=>` (`d1`–`d4`). A stray comma before `AS` in a `DECLARE FUNCTION` line compiles (`e1`).
  `ON ERROR GOTO __h` from a SUB works (`f1`). A whole `FOR … NEXT` stands in either branch of a single-line `IF`,
  also as `NEXT ELSE` (`g1`, `g2`). A one-bit FUNCTION called with its suffix is "Name already in use", without
  it a call as any other (`h1`, `h2`). `v70_root` holds two libraries whose files start with `$INCLUDEONCE`:
  named twice, or pulled in by another library, each is read once (`i1`, `i2`); its `DECLARE CUSTOMTYPE LIBRARY`
  with no name aliases `memcpy`, which the C headers declare. A file of `$INCLUDEONCE` in `v70_inc\`, included
  again by its name in capitals, is included twice (`i3`, D-065; recorded 2026-11-13 for the upstream review).
- `v71*`: forms QB64pe rejects, recorded for the language reference's pages of those words (2026-11-12, the
  second review of OpenSpec change `language-reference`, task 7.3): `_BASE64DECODE$` with a number or no argument
  (`x01`, `x02`), `_SNDLOOP` with no handle or two arguments (`x03`, `x04`), `_SNDPAUSE` and `_SNDSTOP` with no
  handle (`x05`, `x06`), and `_WINDOWHASFOCUS` with an argument (`x07`).
- `v72*`: packed lines and single-line `IF`s, each beside the form the formatter writes with its two rewrite
  settings (2026-11-13, OpenSpec change `format-statement-lines`, design D9). `v72_<form>` is the packed program,
  `v72_<form>_r` the same with `OneStatementPerLine` and `BlockIf`, and `v72_<form>_b` with `BlockIf` alone. QB64pe
  prints the same for each program and its forms. So it reads every rewritten form as the packed one: statements
  split at colons (`a`), a single-line `IF` with `ELSE` as a block (`b`), `THEN 100 ELSE 200` and `IF a GOTO 100`
  as blocks holding `GoTo` (`c`, `d`), a `FOR` and a `DO` on one line (`e`, `n`), `x = 1: If a Then` followed by
  lines and `End If` as a block (`f`, its `_b`), the header of a block `IF` after a colon (`g`), a single-line `IF`
  in another's branch with the `ELSE` the inner one's (`h`), an empty `THEN` branch (`i`), a colon right after
  `THEN` and after `ELSE` (`j`), a `SELECT CASE` on one line (`k`), statements after `ELSEIF … THEN` and a block's
  `ELSE` (`l`), `CLS:`, a label and a SUB's name before a colon (`m`), a `REM` comment moved above an `IF` (`o`),
  and a comment moved above a numbered line that a `GOTO` names (`p`).
- `v73*`: the sizes and values that follow a pointer's size (2026-11-20, OpenSpec change `wasm-pointer-width`,
  design D8). Each program compares them with `W`, which is 4 under `$IF 32BIT` and 8 otherwise, and prints -1.
  So the recording of QB64pe's 64-bit build also holds on the wasm target, where a pointer is 4 bytes. `a`:
  `LEN` of an `_OFFSET` and of a `TYPE` that holds one, and an array of that type. `b`: `LEN` of a `_MEM` (56, or
  40 on wasm), `_MEMPUT` and `_MEMGET` at a member's offset, an array of `_MEM`, the `TYPE` value of a block of an
  `_OFFSET`. `c`: a member array of `STRING`, and a type that owns two `_DYNAMIC` member arrays (its size is
  five pointers). `d`: `HEX$` of -1, `_MK$`, `_CV`, `PUT`, `GET` and `INPUT #` of an `_OFFSET`, and an `_OFFSET`
  variable passed to an `_INTEGER64` parameter, which is by reference only where both are 8 bytes. `e`: console
  `INPUT` into an `_OFFSET` between other variables.
- `v74*`: the encoding of a source file (2026-11-24, OpenSpec change `utf8-source`, task 1.1). QB64pe reads
  `'$ENCODING:UTF8`, `'$ENCODING:CP437`, the line in lower case after blanks, and `'$ENCODING:LATIN1` as comments
  and builds each program (`a1`–`a4`). It copies a UTF-8 string's bytes as they are, declared or not:
  `LEN("─"); ASC("─")` prints ` 3  226`, and `PRINT "─"` writes the three bytes (`b`, `e`). `$ENCODING:UTF8`
  outside a comment is "Syntax error" (`c`). A file that starts with the byte order mark 0xEF 0xBB 0xBF is
  "Unexpected character on line" at line 1, also when its first line is `'$ENCODING:UTF8` (`d1`, `d2`).
  QB64Rust gave the same for all nine before the change. `f1` and `f2` (task 2.6) are one program with box
  characters, accents, `√` and the heart of byte 3 in strings, `DATA`, a `CONST` and a `SELECT CASE`, saved as code page 437 and as
  UTF-8, each with its `'$ENCODING` line. `f2` is judged by a copy of `f1`'s recording
  (`tests\verification\diverged\`).
- `v75*`: forms of `SOMEDAY.md` rows not measured before (2026-11-26). `a`: recorded when those rows were built
  as errors. `a1`: `REDIM x.d(3) AS nosuch` of a member array that is not `_DYNAMIC` is "Undefined type", as for
  a `_DYNAMIC` one (`v66_c08`). `a2`: `FOR 5 = 1 TO 2` is "Unsupported variable used in FOR statement".
  `b1`: recorded for the lint `pds-function`. The bare names of the BASIC PDS 7.1 functions `CURDIR$`, `DIR$`,
  `STACK` and `SAVEPOINT` build with no message, as variables that print `""` or 0. PDS 7.1 reads them as its
  functions (`qb45\q45_pds_bare_functions`).
- `v76*`: QB64pe's fixes after the reference, taken as libqb edits (2026-11-29, `DIVERGENCES-QB64PE.md`
  D-080 to D-084). Each is judged by our output in `tests\verification\diverged\`. `a1`: `_TITLE$` after
  `_TITLE "Probe title"` has 11 bytes that are not the title. `b1`: right after `_ICON` of an image that is
  then freed, the window has no icon (Windows' `WM_GETICON`), and "Invalid handle" is raised at the next line.
  `b2`: `_ICON` in a `$SCREENHIDE` program returns, with no argument and with an image; judged by QB64pe's
  recording, as our first form of D-082 hung there.
  `c1`: `TIMER(.000001)` is a whole number of milliseconds in each of 50 reads; `TIMER(.001)` too, and
  `TIMER(0)` and `TIMER(-1)` are error 5. `d1`: the block of `_MEMSOUND` still exists right after `_SNDCLOSE`,
  and is gone .2 s later.
- `v77*`: the open question of `studies\03` §10 (2026-11-29). `a1`: QuickBASIC's device names `KYBD:`, `CONS:` and
  `LPT1:` opened `FOR OUTPUT`, `FOR INPUT` and `FOR BINARY`. On Windows every `OPEN` raises error 53, "File not
  found", and makes no file. libqb's `gfs_open` passes the name to `CreateFileA`, and an error it does not map
  becomes 53. `_FILEEXISTS("LPT1")` is true there, as Windows reserves the name. The recording machine had no
  parallel port, and nothing is written to `LPT1:`.
- `v78*`: an `$INCLUDE` name that starts with a slash, as the QBPool programs of the community check write them
  (2026-11-29). `a1`: `v78_inc\a.bi` includes `/sub/b.bi`, which is `v78_inc\sub\b.bi`, and `b.bi` includes
  `\..\c.bi`, which is `v78_inc\c.bi`. QB64pe adds the including file's folder to the name as text, so the slash
  does not start at the root of the drive. `a2`: such a name for a file that is not there stays "not found", at
  line 2 of `v78_inc\d.bi`. The same holds at the main file's level, with the main file named with a folder or
  without one (measured with `qb64pe -z`, not recorded).
- `v79*`: three forms that stopped community programs (2026-11-29). `a`: a FUNCTION's type after `AS`, as
  QB64_GJ_LIB's `IMGADJ.BI` writes it. `a1`: a `DECLARE
  FUNCTION` outside a library takes it, and QB64pe skips the line, so the type is not checked: `Half` is declared
  `AS _UNSIGNED _INTEGER64` and prints 3.5, as its `FUNCTION` line makes it SINGLE. `a2`: on a `FUNCTION` line
  itself it is "Expected )". `b1`: a `DECLARE LIBRARY` parameter may have a procedure's name, as raylib-64's
  `BYVAL wrap AS LONG` beside raymath's `FUNCTION Wrap!`; `v79_b_lib.h` is its header. `b2`: a parameter of the
  program's own SUB may not, "Name already in use". `c1`: an array may have a constant's name, as aKFrameWork's
  `aKLabel`; the name alone is the constant and with parentheses the array. `c2`: `UBOUND(k)` of such an array is
  "Syntax error".
- `v80*`: the fix `quickbasic-argument-errors` (2026-11-29, `studies\56`). `a1`: the arguments QuickBASIC 4.5
  rejects with error 5, in variables under a handler: QB64pe raises nothing (`0 ^ -1` is infinity, `INSTR(0, …)`
  searches from 1, `MID$` and `SPACE$` give what they can), and `ERROR 256` ends the program as "Out of stack
  space". Its fixes-on output is in `tests\verification\fixed\`. `a2`: `COLOR` in `SCREEN 2`, `11`, `12` and
  `13` and `WIDTH 60` in `SCREEN 0`, on a hidden screen: QB64pe raises nothing, where QB 4.5 raises error 5
  (for a later QB 4.5 group of the extensions switch).
- `v81*`: the extensions switch and `ENUM` (2026-11-30, OpenSpec change `extensions-switch-enum`). `a`: the
  forms of the change, which QB64pe rejects. `a1`: `$EXTENSIONS:ENUM` on line 1 is "Syntax error" at that line,
  with nothing of the extension below it; QB64Rust reads the line and runs the program (`D-085`). `a2`: an
  `ENUM` block is "Syntax error" at its `ENUM` line. `a3`: `FOR EACH c IN Hue` is "Expected FOR name = start
  TO end". `a4`: a `TYPE` block on one line, its parts separated by colons, compiles. `b`: the error model
  the enum conversions are held to, built-ins that raise error 5 under a handler. `b1`: `ASC("")` under
  `RESUME NEXT` gives 0, and the statement runs to its end, the rest of its line too. `b2`: `CHR$(-1)` the same,
  with an empty string. `b3`: under `RESUME`, after the handler fixes the cause, the statement runs again.
  `b4`: an argument with a side effect is evaluated once, and a user FUNCTION called while the error is
  pending does not run its body. QB64pe rejects the programs below at their `$EXTENSIONS` line (`e1` already at
  its `TYPE` member of an enum, `c2` in its include), so each is judged by its reviewed output in
  `tests\verification\diverged\` (`D-085`). `c1`: arrays declared by an enum, with a negative value and a gap,
  `REDIM`, `_ARRAYCOPY` and the four kinds of array parameter. `c2`: an enum of `v81_inc\colors.bi` used from a
  file with no `$EXTENSIONS` line. `d1`–`d4`: `b1`–`b4` with `Hue(n)` and `ENUMNAME$` in place of `ASC("")` and
  `CHR$(-1)`; each gives its twin's recorded output. `e1`: values, names, `PRINT`, the conversions, `ENUMVALID`,
  a FUNCTION of an enum, `CONST`, `SWAP` and `LEN` of a record. `e2`: `FOR EACH`, closed and left each way. `e3`:
  conversions that fail under `RESUME NEXT`. `e4`: one with no handler, error 5 at its line. `e5`: an enum's
  bytes in a file, a value that is no member, and a `SELECT CASE` that names every member.
- `v82*`: the words the QB64pe wiki marks as Windows only, on Linux (2026-12-02, `studies\58` R2). On Windows
  each program prints only "measured on Linux only", since the words would change the console, the keyboard or
  the printer of the host. Their `.linux.out.txt`, from QB64pe's Linux build, holds the measurement. `a1`:
  `_CONSOLETITLE`, `_CONSOLECURSOR`, `_CONSOLEFONT`, `LPRINT`, `_SCREENCLICK`, `_SCREENPRINT` and `CHAIN` of a
  file that is not there do nothing and raise nothing; `_CONSOLEINPUT` and `_CINP` give 0; `WIDTH 100, 40` in a
  `$CONSOLE:ONLY` program makes a hidden 100 by 40 text screen the destination. `a2`, with a window under Xvfb:
  `_SCREENX` and `_SCREENY` give the place `_SCREENMOVE` set; `_SCREENIMAGE` gives a blank image of the desktop's
  size; `_CAPSLOCK`, `_NUMLOCK` and `_SCROLLLOCK` as statements change nothing; `_ACCEPTFILEDROP` works;
  `_PRINTIMAGE` does nothing.
  The other programs measure the option words and command strings of `studies\58` R3. `b1`: every `DRAW`
  command on a 256-color image, the end point and pixels of each; the color, angle and scale carry to the next
  `DRAW`, `CLS` resets the angle and scale, `PSET` with a color sets the color; `X` and `=` with `VARPTR$`; the
  strings that raise error 5. `b2`: `DRAW` in `SCREEN` 1 to 13, where only a turned move follows the mode's aspect
  ratio. `c1`: what `CLS`, `CLS 0`, `1` and `2` clear on a text image with `VIEW PRINT` and on a graphics image
  with `VIEW`, the color argument, the third argument and errors 5. `d1`: `_LOADIMAGE` of a file of each format
  `_SAVEIMAGE` writes, `MEMORY`, modes 256 and 257, `ADAPTIVE`, the mode left out, the eight pixel scalers, and
  -1 for a file that is no image. `e1` (`.external`, sound): `_SNDOPEN` of a WAV with each capability word, in
  any case; the bytes without `memory` give 0. `f1`: `_LOADFONT`'s `MONOSPACE`, `AUTOMONO`, `DONTBLEND`, ignored
  words, the index in `cambria.ttc`, a `.fon` file, `MEMORY`, 0 on failure; `_FONT` 8 to 17 on a text and a
  graphics image; `_FREEFONT` errors 258 and 5. It loads Windows' fonts, so it is skipped on Linux. `g1`: the
  options string of `OPEN "COM200:…"`: error 68 for each string libqb takes, as no machine has COM200, and 64 for
  each it rejects, `1.5` stop bits among them. Skipped on Linux, where no port is opened. `h1`: `OPEN`'s
record length left out, -1, 40000, 0 and -2, `LEN` ignored for `OUTPUT`; the 2-byte and 8-byte lengths of a
string in a `RANDOM` file and error 59; `SCRN:` with `PRINT #`, `WRITE #`, `SEEK`, `LOC`, `LOF` and `EOF`.
`h2`: `CHR$(26)` in a file read `FOR INPUT` by `LINE INPUT`, `INPUT #` and `INPUT$`, as its first byte, and
`FOR BINARY`. `i1`: `_SAVEIMAGE`'s format by extension and by requirement word, the extension it adds, pages
and the handle left out, a text image's size, its errors; `_COPYIMAGE`'s modes, pages and error 258. `j1`, with
a hidden window: `SCREEN`'s pages, what a change of mode clears, the color switch, the color flag of the
function `SCREEN` on a text and a graphics screen, and `LOCATE`'s cursor arguments. `k1`: `_UPRINTWIDTH`,
`_UPRINTSTRING` and `_UCHARPOS` with each encoding, a byte order mark, invalid text, the clipping width, fonts,
an image argument, and `_DEST` after an error with an image argument: QB64pe leaves it on that image, and this
compiler puts it back (D-095, judged by its `diverged\` output).
`h1` and `k1` also have a `.linux.out.txt` from QB64pe's Linux build (2026-12-06). In `h1`, a record `PUT`
through `#1` is not yet in the file when `#9` reads it, so the bytes read are zeros, as on macOS. In `k1`,
`_UPRINTWIDTH` gives 8 for `"A" + CHR$(&HC3)` as UTF-8 and 16 for an odd number of UTF-16 bytes, where
Windows gives 0.
The programs `l1` to `p1` measure what `studies\58` R4 to R7 needed. `l1` (`.external`, sound): `SOUND`'s
frequencies 19 to 32768 and its tick of 1/18.2 second, from the seconds each `SOUND` adds to `PLAY(0)`. On
Linux it is on `known.linux.list`: QB64pe's build crashed recording it on ALSA's null device. `m1`:
the precedence of the operators, what a comparison gives, strings compared, `&H`, `&O` and `&B` literals with
and without a suffix, and the exponent letters `E`, `D` and `F`. `n1`: what the image, font and color words take
when the handle is left out (`_DEST`; `POINT` reads `_SOURCE`), the handle 0, and error 258 for a freed image.
`o1`: each numeric type's size and its largest and smallest value. `p1`: the Unicode character `_MAPUNICODE`
gives for each of the bytes 0 to 255, and the table changed with `_MAPUNICODE … TO`. `reference.py render` writes
the appendices of types and of code page 437 from the output of `o1` and `p1`.
The programs `q1` to `r1` measure the ranges and screen modes of `studies\58` §4.2 c and d, on a hidden screen.
`q1`: `_RGB32`, `_RGBA32`, `_HSB32` and `_HSBA32` with values out of range and the round trip through
`_HUE32`, `_SATURATION32` and `_BRIGHTNESS32`; `PALETTE` with ten values in each of the modes 0 to 13, and
entries out of range; `PALETTE USING` with -1, -2, a short array and an INTEGER array; `COLOR` with twelve values
in each mode, and what its background argument changes in modes 0 to 10. `q2`: the last row
and column `LOCATE` takes in each mode, after `WIDTH` and with `VIEW PRINT`; the first screen takes rows 26 to
50 and becomes 80 by 50. `r1`: `POINT` in `SCREEN 0` and off the image; `_PRINTMODE` and `_PRINTWIDTH` on a
text image; `PSET`, `PRESET` and `LINE` in modes 2, 11 and 12; error 5 from `_BLEND`, `_COPYPALETTE` and
`_PALETTECOLOR` on an image of the wrong kind; a new 32-bit image before and after `CLS`; `_CLEARCOLOR` on a
text image.
The programs `s1` to `s4` measure the rest of `studies\58` §3.2 and §4.2 g. `s1`, on a hidden screen: error 5
from `_FREEIMAGE` of a page of the screen and of an image while it is the screen, `_DEST` and `_SOURCE` after
freeing their image; `_LASTBUTTON`, `_LASTAXIS` and `_LASTWHEEL` before `_DEVICES`, and error 5 with no device
selected; errors 75 and 76 from `CHDIR`, `MKDIR` and `RMDIR`. `s2`, on a hidden screen: the text of `SCREEN 0`
at `&HB800` and its pages in 80 by 25, 40 by 25 and 80 by 50; the pixels of `SCREEN 13` at `&HA000`, and none
of `SCREEN 12`'s there. `s3`: `ERR` and `_ERRORMESSAGE$` after `ERROR n` for the numbers neither libqb nor the
C++ raises, `ERROR 0` and -1 (error 5), and numbers with no message. `s4`: `ERDEV`, `ERDEV$` and `SIGNAL` are
ordinary names. `s4b`: `CALLS` is rejected. `s4c`: `CDECL` in a `DECLARE SUB` line builds, since QB64pe ignores
the line's contents. `s4d`: so does `BYVAL` before a parameter of such a line.
The programs `s5` to `s8` measure the ten pages `studies\58` §4.5 named. `s5`: the names `_DIR$` takes for each
folder, compared with each other and with the desktop, and the separator at the end of `_DIR$`, `_CWD$` and
`_STARTDIR$`; no path is printed. `s6`, on a hidden screen: `_NEWIMAGE`'s error 5, what an image made with no
mode takes from `_DEST`, the font of each mode; `PAINT` with no border, on the border, with `STEP`, and a tile
string in `SCREEN` 13, 1, 2 and 12. `s7`: `_MAPTRIANGLE` with `_SEAMLESS`, with source points outside the image
and with no destination. `s8`, on a hidden screen: what `WIDTH` changes in `SCREEN 0`, in modes 1 to 13 and on a
256-color and a 32-bit screen, an argument left out, and 0.
`s9`, on a hidden screen, measures the other 80 pages of `studies\58` §4.5: `KILL` with a pattern, of a folder
and in a folder that is not there (error 53 each); `LOF` of a number not open; `MKI$` and `MKL$` of values out of
range, which wrap; a SUB argument in its own parentheses; `_LIMIT`'s error 5; `VIEW SCREEN`, and `VIEW`'s fill
color and border; `VIEW PRINT`'s error 5; `PCOPY` to pages 1 to 8 in modes 0, 7, 9, 12 and 13, with no error;
`GET` reading `_SOURCE`; `_PRINTMODE` with an image; `_DEVICEINPUT` with no event; last, `_MEMPUT` outside its
block, which ends the program.
- `v83*`: what a module written with dotted names and comment metacommands meets in QB64pe (2026-12-04, the four
  measurements of `..\basic-renaissance\50-modules.md` §7). `a1`: unknown metacommands in comments, such as
  `'$MODULE:` and `REM $MODULE:`, are ignored; `a2`: `$MODULE:` outside a comment is "Syntax error". `b1`, `b2`,
  `b4`: a dotted name compiles for a `DIM SHARED` variable with `AS` or a suffix, a shared array, and names of
  three parts for a FUNCTION, a SUB, a `CONST` and a shared variable. `b3`: `TYPE Words.Rec` is "Expected TYPE
  typename". `b5`: a whole module with an exported and a private FUNCTION compiles and runs. `c1`: a main-module
  record `Words` with a field `Tidy` beside `FUNCTION Words.Tidy` is "Unregistered SUB/FUNCTION encountered".
  `c2`: beside such a record, a call of `SUB Words.Pad` is "Syntax error". `c3`: `Words.Total`, no field of the
  record, is "Element not defined". `c4`: a record `Words` local to a SUB hides `FUNCTION Words.Tidy` there, and
  the main module still calls the function. `c5`: a plain variable `Words` and `FUNCTION Words.Tidy` live side by
  side. `d1`–`d5`: the 40-character limit counts the whole dotted name with its dots; 40 compiles, and 41 is
  "Invalid name" for a SUB or FUNCTION and "Invalid variable name" for a variable.
- `v84*`: modules (2026-12-06, OpenSpec change `modules`). `a`: the forms of the change, each alone, which
  QB64pe rejects with "Syntax error". `a1`: `$EXTENSIONS:MODULES` on line 1, at that line; QB64Rust reads the
  line and runs the program. `a2`: a `MODULE Words` line, at that line. `a3`: an `EXPORT Tidy, Pad` line, at
  that line. `a4`: an `IMPORT Words` line, at that line. `a5`: variables named `import`, `module` and `export` compile and
  run. The module programs of the change have no QB64pe
  output; each is judged by a reviewed output in `tests\verification\diverged\`, and module files stand in
  `v84_mod\`. `b`: a module and a program. `b1` imports `v84_mod\words_hello.bas` and calls its SUB; `b2`, its
  twin in plain QB64 with `SUB Words.Hello`, prints `hi`, the output `b1` is judged by. `b3` imports
  `v84_mod\words_tidy.bas`, whose exported `Tidy$` calls the hidden `Strip$`; `b4`, its twin with dotted
  FUNCTION names, prints `[a]`. `c`: a module's names from another file. `c1`: a constant, a type, an enum
  member and a record field of `v84_mod\shapes.bas` (no twin: plain QB64 has no `ENUM`). `c2`: `Tidy$` imported
  bare; `c4`: the exported variable of `v84_mod\game.bas` set and passed to a SUB; `c6`: a module imported as
  `W`. `c3`, `c5` and `c7` are their twins in plain QB64, with dotted names. `d`: a module's top level and
  variables. `d1`: module `B` imports `A`, the program imports `B` then `A`, and the three print `A`, `B`,
  `main`, as `d2`, its twin, prints. `d3`: the variables of `v84_mod\words_vars.bas` kept between calls, set up by
  its top level, and reached through `SHARED count AS LONG`. `d4`: the program's `DEFINT A-Z` does not reach the
  module, whose `Half` gives ` 1.5`. `d5`: the SUB of `v84_mod\words_count.bas` jumps with `GOTO` and `GOSUB`
  to its own labels, and prints ` 1  2  3 done`, as `d6`, its twin, prints. `e`: a C library in a module,
  with the header `v84_mod\calc.h` beside the module files, found from the module's folder. `e1`: module
  `Calc` exports the C function `add&` and the program prints ` 5`, as `e2`, its twin with a dotted name and
  an `ALIAS`, prints. `e3`: the hidden `add&` used by the exported `Twice&`, ` 8`. `e4`: modules `Calc` and
  `Sums` each declare `add&` from the same header, and the program prints ` 5  2`.
- `v85*`: lists and maps (2026-12-07, OpenSpec change `lists-and-maps`). `a`: the forms of the change, each
  alone with no switch line, which QB64pe rejects at their own line. `a1`: `$EXTENSIONS:COLLECTIONS` on line
  1, "Syntax error", as `v84_a1`. `a2`: `DIM a AS LIST OF STRING` and `a3`: `DIM m AS MAP OF STRING TO LONG`,
  "Unknown type". `a4`: `a.Add 1` with `a` declared nowhere, "Syntax error". `a5`: `FOR EACH n IN a` over a
  `LONG`, "Expected FOR name = start TO end", as `v81_a3`. `a6`: `FUNCTION Twice (n AS LONG) AS LONG`,
  "Expected )" at the header's line. `a7`: `PRINT a[0]` on an array, and `a8`: `a = [1, 2]`, "Unexpected
  character on line": QB64pe reads no square bracket outside a string or a comment. `b`: the twins of a
  list's missing index, an array's subscript out of range under `RESUME NEXT`, with `ERR` and `ERL` printed;
  each handler sees error 9 at the line. `b1`: in an expression, the element reads as the array's first
  element, so `n = a(2) + 1` gives 6 where `a(0)` is 5, and the statements after the colon run. `b2`: as the
  target of `a(2) = Side&(7)`, `Side&` is not called and nothing is stored. `b3`: as a SUB's argument, also
  in parentheses, the SUB is not called. `c`: the type's words as names. `c1`: `list = 3` and `c2`: `TYPE
  List` are "Name already in use": `LIST` is a word QB64pe reserves. `c3`: an array named `map`, a variable
  named `of` and a SUB named `Add` compile and run. `d`: lists and maps at run time, each program with its
  `$EXTENSIONS:COLLECTIONS` line, which QB64pe rejects, so judged by a reviewed output in
  `tests\verification\diverged\`. `d1`: lists and maps of every storage (main, `DIM SHARED`, `STATIC`, local)
  and every item kind (number, string, enum, record, list, map) are made and freed; a SUB's locals twice,
  then `CLEAR`. `d2`: a list's items by index, read and replaced, and a missing index under `RESUME NEXT`
  in a read, as a store's target (`Side&` not called), below 0, with an index rounded, and twice in one
  expression of strings (line 60, one error 9; it runs that path, and does not detect a freed zero item);
  each error 9 at its line. `d3`: its array twin, recorded with QB64pe: the same lines but at line 20, where
  the array reads its first element (6) and the list the zero value (1). `d4`: a list and an array of one
  name side by side. `d5`: a list's operations (`Add`, `Insert`, `Remove`, `Clear`, `Count`, `Find`, `Has`,
  `Sort`, `Reverse`) on lists of strings, `LONG`, `DOUBLE` and `_FLOAT` (which runs the path of an item
  larger than its C++ value, and does not detect an over-read), an index outside its range under `RESUME
  NEXT`, and an operation in any letter case. `d6`: its array twin, recorded with QB64pe: `REDIM _PRESERVE`
  for `Add`, `UBOUND` for `Count`, and an insertion sort by `<`, which puts `Apple` before `fig` and `pear`.
  `d7`: a local list is new on each call and a `STATIC` one keeps its items. `d8`: a list is a value: a copy
  is its own, a SUB changes the caller's list, one in parentheses a copy, and `SWAP`. `d9`: the list
  literal. `e1`: `ToArray` and `FromArray`, and `b4` (recorded with QB64pe): `LBOUND` and `UBOUND` of a
  dynamic array after `ERASE` raise error 9. `e2`: built-ins read an item, and `PUT` writes one. `e3`: an
  item is a place: a record item's member, a list of lists and its operations, a statement that starts with
  an item and ends in an operation, nested literals, a nested list copied, and a missing index on the way
  under `RESUME NEXT` (error 9 at each line, the operation not run). `e1` also copies records each way. `e4`:
  maps: values by key, every operation, the order of keys (also after 38 of 42 keys are removed), a key of
  each kind, letter case in a key, a map of lists, a missing key under `RESUME NEXT` (error 9, and no key
  added through an operation on it), a map as a value, copied, swapped and passed, and a map of records (a
  record copied to 20 new keys of the same map; a store from a missing key adds no key, as for numbers). `e5`:
  an item as an argument, copied in and back: a record item, one in parentheses (not copied back), a member of
  an item, a string item, a list item, a map's item to a SUB and to a FUNCTION, members of types no list holds,
  an index found once although the SUB changes its variable, an item the SUB removes (error 9 at the call's
  line), and a missing index (the SUB not entered). `e6`: an array of lists through `REDIM`, `REDIM
  _PRESERVE`, `ERASE` and an array parameter, a local one new on each call, a record with a list member
  copied and as a list's item, and `ToArray` and `FromArray` of a list of lists; a static array of lists and
  of maps with `ERASE`, an element assigned, read, passed and swapped whole, an array of records with a list
  member, and a whole-array assignment. `e7`: memory, by the helper's counters read through
  `v85_lib\v85h.h`: 200 rounds of lists and maps of strings, records and nested lists made, copied, passed
  and freed leave no item, list or map behind; each failed read under `RESUME NEXT` leaves one zero item.
  `e8`: `FOR EACH` over a list's items and a map's keys, over `Keys`, a literal, an item and a member; items
  added in the body do not lengthen the loop, the variable is a copy, an empty list leaves it as it was, `EXIT
  FOR`, nested loops, a list of records and of lists, and the loop in a SUB called twice. `e9`: its array
  twin for "A list's items", recorded with QB64pe: the same three lines. `f1`: a FUNCTION's result written
  with `AS`: a list, a record (with and without a list member), a number, a `STRING` and a map; each call's
  result is new; a result in an assignment, an item, an element, as an argument and after `IN` (called
  once); `EXIT FUNCTION` and a recursive FUNCTION; 200 rounds of results in a SUB leave nothing behind.
  `f2`: its twin in plain QB64, recorded with QB64pe: a SUB that fills an array parameter for the list, a
  suffix for the number and the string; the same four lines. `f3`: lists in a module, `v85_mod\words.bas`:
  an exported FUNCTION that returns a list, an exported list variable changed and read with the module's
  name before it (`Words.seen.Add`, `Words.seen.Count`), a list of the module's exported `TYPE`, and `FOR
  EACH` over an exported FUNCTION's result. `g1` (2026-12-09): an item given to an operation of its own list
  or map, `names.Insert 0, names[k]`, `people.Add people[0]`, `grid.Add grid[0]` and `m[i] = m[0]`, each
  200 times as the list or map grows: every copy is whole. Before the fix the list's items moved to new memory
  before the item was copied, and `people.Add people[0]` crashed. `g2` (2026-12-18): a list or a map copied
  for a call, `Show((nums), Wipe(1))`, where a later argument's FUNCTION empties the original: the copy is made
  first. Before the fix the compiler stopped with an internal error. `g3` (2026-12-18): an item that a FUNCTION
  removes while the statement still uses it. A string read before it keeps its text, `l[0] + Wipe$`. An index's
  FUNCTION runs before the item is found, `g[0][Renew(0)]`, and so does an assigned list's,
  `g[0] = [STR$(Renew(5))]`. Before the fix each used freed memory. `g4` (2026-12-19): a whole member array of
  an item as an array argument, `Cells people[0].scores(), Grow(1)`: copied in and back, while a FUNCTION or the
  SUB adds to the list; strings; a `_DYNAMIC` member array with a `REDIM` in the SUB; one in a map's item; error
  9 at the call's line when the SUB removed the item, and for a missing index. Before the fix the SUB got the
  item's own memory, which the list had freed.
- `v86*`: SUB calls with parentheses (2026-12-08, OpenSpec change `call-parens`). `a`: what QB64pe does, and
  the line that turns the extension on. `a1`: `$EXTENSIONS:CALLPARENS`, "Syntax error" at line 1; QB64Rust
  runs `Show(3, 4)` and prints ` 7`. `a2`: with no extension, `Show(3, 4)` is "Syntax error" at its line.
  `a3`: with no extension, `Bump(n)` passes a copy, so `n` stays 1, and `Bump n` and `CALL Bump(n)` change it.
  `b`: programs with the extension on, which QB64pe rejects at the line, each judged by a reviewed output in
  `tests\verification\diverged\`, the output of its twin with `CALL`. `b1`: two arguments, a blank before the
  parenthesis, `CALL`, `Refresh()` and `Refresh`, a call in a one-line `IF` and after a colon; `b2`, its twin.
  `b3`: `Bump(n)` changes `n`, `Bump((n))` and `Bump(n + 0)` do not, and `Bump(a(1))` and `Pair(n, a(1))`
  change their variables; `b4`, its twin. `b5`: `Words.Show(3, 4)` of `v86_mod\words.bas`, whose own call has
  the old form; `b6`, its twin with a dotted SUB name. `b7`: `bump_it(n)` of the C header `v86_mod\bump.h`
  changes `n`, and `bump_it((n))` does not; `b8`, its twin. `c1`: list and map operations as statements with
  parentheses, also through an item, and `Clear()` and `Clear`, reviewed against spec `language/collections`
  (no twin: QB64pe has no lists).
- `v87*`: QB64pe's fixes after the reference, taken as libqb edits, as `v76` (2026-12-08,
  `DIVERGENCES-QB64PE.md` D-093). Each is judged by our output in `tests\verification\diverged\`. `a1`: in
  `SCREEN 0` with `_BLINK OFF`, QB64pe's `COLOR 7, 12` writes the attribute 71 (background 4) and
  `_BACKGROUNDCOLOR` gives 4; the same after `CLS` (30 for `COLOR 14, 9`) and on the line a scroll clears (87
  for `COLOR 7, 13`). This compiler writes 199 and `_BACKGROUNDCOLOR` gives 12, then 158 after `CLS` and 215
  on the scrolled line. In both, `COLOR 20, 1` gives 148, and with `_BLINK ON` `COLOR 7, 12` gives 71.
- `v88*`: Unicode strings, stage 1 (2026-12-09, OpenSpec change `utf8-strings`). `a`: what QB64pe does with
  each new form, alone. `a1`: `$STRINGS:UTF8` on line 1, "Syntax error" at line 1. `a2`: `FOR EACH c IN s$`
  over a string with no switch line, "Expected FOR name = start TO end" at the loop's line, as `v85_a5`.
  `a3`: `IMPORT Text` with no `text.bas` anywhere, "Syntax error" at its line, as `v84_a4`. `a4`: a UTF-8
  file with no `'$ENCODING` line holds `PRINT LEN("日")`; QB64pe reads the bytes as they are and prints ` 3`,
  then the bytes 230, 151 and 165. QB64Rust passes it, since such a file is code page 437. `a5`: a
  `$CONSOLE:ONLY` program prints the bytes 0xC3 0xA9; redirected, the recording holds the two bytes and a line
  end. In a console window whose code page is 437 the same program shows `├⌐`, built by QB64pe or QB64Rust
  (read from a hidden console's screen buffer on the host, 2026-12-09; the window is not part of the run).
  `b`: UTF-8 programs, each judged by a reviewed output in `tests\verification\diverged\` (D-094). `b1`: the
  literals and `DATA` items of a UTF-8 file that declares nothing, in the main file's folder: `LEN("日本")` 6,
  `LEN("─")` 3 and `ASC` 226, `DATA café, "naïve"` 5 and 6 bytes, and `LEFT$`, `ASC`, `UCASE$`, `CHR$(196)`,
  `INSTR` and `MID$` counting bytes; `b2`, its twin, writes the same bytes with `CHR$` and QB64pe prints the same.
  `b3`: an include file declared code page 437 above the `$STRINGS` line: its byte 0xC4 is stored as the 3 bytes
  of `─`, and its byte 0x03 stays. `b4`: `PRINT #1, "東京"` writes 6 bytes and CR LF, and `LINE INPUT #1` reads
  the text back. `b5`: `PRINT "é"` in `SCREEN 0` puts the characters 195 and 169 on the screen. `b6`: `PRINT "é"`
  to a redirected output writes 0xC3 0xA9, as `a5`.
  `c`: `FOR EACH` over a string's characters, each judged by a reviewed output in `tests\verification\diverged\`
  (D-094). `c1`: a UTF-8 program loops over `"Zü"` (90, 252), over a copy when the body changes the string,
  not at all over `""`, once over a FUNCTION's result, and with each of the seven variable types; `EXIT FOR`
  leaves the variable at that pass's character. `c2` and its twin `c3`, a code page 437 program in a UTF-8
  file, both give 233 and 9472 for `"é─"`; in `c3` the smiling face is the byte 1, and `CHR$(3)` is 3.
  `c4`: the table of invalid sequences, each byte of one giving 65533 (cut short, longer than needed, a
  surrogate, above 1114111, a byte that starts none). `c5`: `$EXTENSIONS:QB64RUST` turns the loop on. `c6`:
  `COLLECTIONS` alone leaves the strings code page 437, so `LEN("é")` is 1.
  `d`: the standard module `Text`, each judged by a reviewed output in `tests\verification\diverged\` (D-094,
  D-085). `d1`: every scenario of spec `library/text` in a UTF-8 program: `Text.Count("Zürich")` 6 where
  `LEN` is 7, `Left$`, `Mid$` and `Right$` by whole characters, `Char$`, `Code`, `Codes` and `FromCodes$`,
  `Valid`, and both conversions; each error 5 is raised at the caller's line. `d2`: the same scenarios
  that name no encoding, in a code page 437 program, where `"é─"` is 2 characters and `Char$(9472)` is
  the byte 196. `d3`: the byte 0x82 read from a file becomes the 2 bytes of `é`. `d4`: a module's
  `FUNCTION Left$`, called as `Words.Left$`, while `LEFT$` alone stays the built-in
  (`verification\v88_inc\words.bas`).
- `v89*`: Unicode strings on the screen, stages 2 and 3 (2026-12-09, OpenSpec change `utf8-screen`). `a`: the
  same three characters, `é─ñ`, printed on a screen by a UTF-8 program and by its code page 437 twin, which
  QB64pe records. `a2`: the twin in `SCREEN 0`, `CHR$(130); CHR$(196); CHR$(164)`: the cursor ends at column
  4, and `SCREEN()` reads 130, 196 and 164. `a4`: the twin in `SCREEN 12`: the same column and cells, and a
  weighted sum of each cell's pixels (30675, 7260, 32970).
  `b1`: a UTF-8 program's `PRINT` in `SCREEN 0`: the cursor moves one column a character, `CHR$(13)` still
  starts a row, `é─` is stored as 130 and 196, `日本` as 63 and 63, the lone byte 195 as 63, and `☺` as the
  byte 1, which does not act. `b2`: a code page 437 program's `CHR$(195) + CHR$(169)` still fills two cells,
  195 and 169. `b3`: in `SCREEN 12`, `日` draws the same pixels as `?`. `b4`: `_PRINTWIDTH` counts
  characters (1 for `é` and 3 for `日本é` in `SCREEN 0`, 16 for `éé` in `SCREEN 12`), and 79 letters and `é`
  fill row 1, with `é` at column 80. `b5`: each row of `v88_c4_invalid_bytes` printed in `SCREEN 0`: the
  cursor's move and the cells equal `Text.Count` and `Text.Utf8ToCp437$` of the same bytes. `b6`: the code page
  437 side of a full row, which QB64pe records: 79 letters and `CHR$(130)` keep the byte at column 80 with
  `CSRLIN` 2; 79 letters and the two bytes 195 and 169 move both to row 2.
  `c1`–`c6`: fonts in `SCREEN 12`; all but `c5` load Windows' `arial.ttf` or `cour.ttf` and are skipped on
  Linux and macOS. `c1`: with Arial 20, `Ž` moves the cursor by its `_UPRINTWIDTH` (12 pixels) and is not drawn
  as `?`; the lone byte 195 draws the same pixels as U+FFFD, 15 pixels wide and not `?`. `c2`: `é` with Courier
  New 16 by `PRINT` and `_PRINTSTRING`; its twin `c3`, which QB64pe records, prints `CHR$(130)`: both give column
  11 and the same pixels. `c4`: `_PRINTSTRING` of `Žé` with Arial draws 23 pixels, `_PRINTWIDTH("Žé")` and the
  sum of each. `c5`: `_PRINTSTRING` with the built-in font draws `é` as `PRINT` does and `日` as `?`. `c6`:
  after `_MAPUNICODE 9731 TO 65`, `PRINT "A"` with Arial still draws `A`. `c7`: the bytes 1, 3 and 127 with
  Courier New 16 by `PRINT` and `_PRINTSTRING` draw code page 437's symbols; its twin `c8`, which QB64pe
  records, gives column 31, `_PRINTWIDTH` 30 and the same pixels.
  `d1`: in a UTF-8 program `_UPRINTWIDTH` and `_UCHARPOS` read UTF-8 with no encoding given (`é` is 8 pixels,
  16 with encoding 0; `"a" + CHR$(195)` is 16), and `_UPRINTSTRING` with the built-in font draws `日` and U+FFFD
  as blank cells and `é` as code page 437's `Θ` (byte 233). `d2`: the code page 437 side, which QB64pe records:
  the bytes 195 and 169 are 16 pixels, and with encoding 8 `"a" + CHR$(195)` is 0 pixels and draws nothing.
- `v90*`: libqb's own bugs, fixed (2026-12-10). `a1`: `_PRINTSTRING STEP(x, y)` without an image counts from
  the destination's last point (D-096): 104, 4 after `PSET (100, 0)` and `STEP(4, 4)`, and 30, 60 after
  `_PRINTSTRING (10, 60)` and `STEP(20, 0)`. QB64pe draws at the offset itself, outside the area measured, so
  its recording gives -1 -1 for both. The form without `STEP` is unchanged (200, 120).
  `a2` to `a4` (2026-12-13), each judged by its `diverged\` output. `a2`: `GET` of a string whose length word
  says 9 in a record of 10 is error 59 and leaves the string as it was (D-099); QB64pe reads one byte past the
  record, no error, length 9. `a3`: `INPUT` of `&H`, `&O` and `&B` numbers into `_INTEGER64` and `_UNSIGNED
  _INTEGER64` from its `.stdin` takes up to 64 bits (D-100); QB64pe's limit came from the stack, 44 bits in the
  recording. `a4`: `PAINT` with a tile of 200 rows in `SCREEN 13` gives the same in both; with 65 rows in `SCREEN
  1`, row 64 is 3 3 3 3, where QB64pe's array of 64 rows gives 1 1 1 3 (D-098). QB 4.5 raises error 5 for any
  tile over 64 bytes: `qb45\q45_paint_long_tile` (`DIVERGENCES-QB45.md` Q-068).
  `a5` (2026-12-18), judged by its `diverged\` output: `GET` in `SCREEN 1` of rows 1 to 9 pixels wide stores each
  row's last pixels (D-104), and `GET` of 16 pixels into an array of 6 bytes is error 5 (D-105), both as QB 4.5
  does: `qb45\q45_get_screen1`. QB64pe ends the rows with `&HE0`, left by a `GET` in `SCREEN 2`, and writes 8
  bytes into the 6.
  `a6` (2026-12-19), judged by its `diverged\` output: `_LOADIMAGE` of an ICO file of 2 by 2 pixels with a mask,
  at 16 bits per pixel and at 15, which the program writes. It prints blue, white, red with alpha 0 and green
  (D-108). QB64pe reads 16 bits as 565, decodes those pixels a second time as 24-bit ones, and swaps red and
  blue in both. A third file, marked `BI_BITFIELDS`, does not load.
- `v91*`: QuickBASIC 4.5 behaviors that QB64pe lacks, recorded as QB64pe has them (2026-12-11). `a1`:
  `WIDTH #n, columns` on a file raises error 5 every time, also for a file number that is not open, and
  `PRINT #` never wraps (`DIVERGENCES-QB45.md` Q-067). QB 4.5 and PDS 7.1 set the line width instead:
  `qb45\q45_width_file`, the same steps.
- `v92*`: what a `$CONSOLE:ONLY` program answers through libqb's window code, which it never opens (OpenSpec
  change `console-without-window`, 2026-12-12). `a1`: `_CAPSLOCK`, `_NUMLOCK` and `_SCROLLLOCK` are 0, and
  `_TOGGLE` and `ON` change nothing and raise no error. `a2`: after `DEF SEG = 0`, `PEEK(&H417)`, `&H418` and
  `&H497` are 0, also after `_CAPSLOCK _TOGGLE`. `a3`: `_MOUSEHIDE`, `_MOUSESHOW` with and without a style,
  `_MOUSEMOVE 1, 1` and `_MOUSECURSOR 0` do nothing and raise no error; `_MOUSEHIDDEN`, `_MOUSEDISABLED` and
  `_MOUSEINPUT` stay 0. `a4`: `_UPTIME` is under 60 at start, and grows by 0.4 to 2 over `_DELAY 0.5`. `a5`: 100
  waits of `_DELAY 0.001` take under 0.6 seconds, as QB64pe's start-up sets the Windows timer to 1 ms. `a6`: the
  thread's DPI awareness is 2, per-monitor, in its version 2. `a5` and `a6` are Windows only.
- `v93*`: declarations with a value, the language extension `DIMINIT` (OpenSpec change `declare-with-value`,
  2026-12-13). `a1`, `a3` and `b1` turn the extension on, so QB64pe rejects them, and each is judged by its
  `diverged\` output. Each has a twin in plain QB64 that QB64pe records (`a2`, `a4`, `b2`), and the two give the
  same output. `a1`: `DIM i AS INTEGER = 2.7` is 3. A fixed-length string of 4 is cut to `xyz1` or padded to
  `ab  `. A record is copied, and an item reads the item before it on the same line. `DIM SHARED` gives its
  value to a SUB. A `DIM` in a loop assigns its value on each pass (11 21 31). Error 9 in a value has the
  `DIM`'s line number as `ERL`, and the variable stays 0. `a3`: the value of an enum and of a list. `b1`:
  counters of `INTEGER`, `DOUBLE`, `_BYTE` and `_UNSIGNED LONG`, with `STEP`, three loops of `i`, nested loops,
  and a SUB whose loop of `i` leaves the module's loop of `i` as it was, all under `OPTION _EXPLICIT`.
  `c1` (2026-12-21): `STATIC` with a first value, stored once when the program starts and again by `CLEAR`.
  Each numeric type, `INTEGER` 2.5 is 2, a `CONST` in the value, one variable for recursive calls, a string
  joined from constants and a `STRING * 4` padded to `xy  `. Its twin `c2` sets each value at the first call.
  `d1` (2026-12-21): `CONST name AS type = value` for each type, in expressions and in a SUB. Its twin `d2`
  writes each type as a suffix.
- `v94*`: compound assignment, the language extension `OPASSIGN` (OpenSpec change `compound-assign`,
  2026-12-14). `a1`, `b1` and `c1` turn the extension on, so QB64pe rejects them, and each is judged by its
  `diverged\` output. Each has a twin in the long form, `t = t + (v)`, that QB64pe records (`a2`, `b2`, `c2`),
  and the two give the same output. `a1`: each operator on `_BYTE`, `_UNSIGNED _BYTE`, `INTEGER`, `LONG`,
  `_INTEGER64`, `_UNSIGNED LONG`, `_BIT * 3`, `SINGLE`, `DOUBLE` and `_FLOAT`. A sum wraps as the long form's
  store wraps (127 + 1 is -128). `INTEGER` 3 `*= 1.5` is 4 and 5 `*= 1.5` is 8. `+=` joins strings, and a
  `STRING * 4` is cut to `ab  `. `b1`: an element, a member, a member array's element, a record element's
  member and two dimensions. A FUNCTION in the index is called once, and the indexes come before the value.
  With `i% = 1`, `a(i%) += Bump%(i%)` adds to `a(1)` though `Bump%` makes `i%` 2. A recursive FUNCTION in the
  value keeps each call's index. Error 9 in the value or in the index has the statement's `ERL`. In the index,
  the value is not evaluated. `c1`: an item of a list of numbers, of strings and of records, and of a map. Its
  twin uses arrays. `d1` (2026-12-16, with `RETURNVALUE`, no twin): `+=`, `*=` and `-=` on a FUNCTION's first
  named result, a number and a string, as on its second.
- `v95*`: interpolated strings, the language extension `INTERPOLATION` (OpenSpec change `string-interpolation`,
  2026-12-14). `a1` and `b1` turn the extension on, so QB64pe rejects them, and each is judged by its
  `diverged\` output. Each has a twin that joins the text with `+` and `_TOSTR$`, which QB64pe records (`a2`,
  `b2`), and the two give the same output. `a1`: each integer type, `SINGLE` 0.5 as `0.5`, `DOUBLE` `1D-08`,
  and a `_FLOAT` set from `0.1##` (`0.1`) and from `0.1#` (`0.1000000000000000056`). A string and a
  `STRING * 4` stand as they are. Calls, operators and string literals in braces; `{{` and `}}`; `""` and a
  backslash; no braces and an empty string; as an argument, beside `+`, and as `PRINT` items with `;`. A
  comma is left out, as QB64pe's twin would write spaces forever (`DIVERGENCES-QB64PE.md` D-011). The braces
  run left to right, and error 9 in braces has the statement's `ERL`. `b1`: a UTF-8 program
  (`$STRINGS:UTF8`) with text beyond ASCII around the braces and in them; its twin writes those characters with
  `CHR$`. `c1` (2026-12-16, no twin): a string in braces is copied where it stands. A later pair of braces
  whose FUNCTION changes the variable does not change the text already taken, for a variable, an element, a
  member and `LTRIM$` that gives its argument back. An interpolated string passed to a SUB by reference does
  not change the variable. A plain `s + Bang$` still reads `s` after the call changes it, as QB64pe does:
  `c2`, which QB64pe records, prints `B!` for it, `A-!` for `s + "-" + Bang$` and `y|` for an element.
  `d1` (2026-12-21, with `ENUM`, no twin): an enum's value in braces writes its member's name, as `PRINT` does,
  for a variable, a member such as `Hue.Red`, a `FOR EACH` counter and a `STATIC` enum variable with a first
  value.
- `v96*`: `RETURN` with a value and several results, the language extension `RETURNVALUE` (OpenSpec change
  `return-value`, 2026-12-14). `a1`, `b1`, `c1` and `d1` turn the extension on, so QB64pe rejects them, and each
  is judged by its `diverged\` output. `a1`, `b1` and `d1` have twins that QB64pe records (`a2`, `b2`, `d2`),
  and each pair prints the same. `a1`: one result of each type, converted as an assignment converts (`_BYTE`
  100.5 is 100 and 300 is 44, `STRING * 3` cut and padded); `RETURN` in a `FOR` and a `DO` loop, in a
  `SELECT CASE` and in a single-line `IF`, before `ELSE` too; two FUNCTIONs that call themselves; the name and
  `EXIT FUNCTION` beside `RETURN`; a bare `RETURN` in a SUB. Its twin writes `name = value: EXIT FUNCTION` and
  `EXIT SUB`. `b1`: two results, and three of mixed types; a record and a string as results; results set by
  name, and `EXIT FUNCTION` that leaves the second at 0; `RETURN second, first` and `m, n = Swap(m, n)`;
  targets that are a member, an element and an element's member. The order is the arguments, the call, the
  values, then the targets' indexes. Its twin is a SUB whose last parameters take the results. `c1`, with
  `COLLECTIONS`: a list as a result, and an item of a list and of a map as targets. Error 9 in an argument
  passed by reference makes no call and stores 0 in each target, as one result does. Error 9 in a target's
  index skips that target, and `RESUME NEXT` goes on with the next. Error 11 in both of `RETURN`'s values is
  serviced once. Each has the statement's `ERL`. `d1`: a timer, a key and a joystick button handled by a SUB;
  the timer's SUB leaves by a bare `RETURN`. `e1` (2026-12-16, with `MODULES`, no twin): the module
  `v96_mod\shapes.bas` exports procedures whose parameter or result has the type of the module it imports,
  `v96_mod\geom.bas`, named `Geom.Pt` and through a bare import, without exporting the type.
  `f1` (2026-12-21, with `CALLPARENS` and `COLLECTIONS`, no twin): an element, an element's member and an item
  of a list and of a map as the first of several targets. The indexes run after the call, left to right.
  Error 9 in the first target's index skips it, and `RESUME NEXT` goes on with the next.
- `v97*`: copied arguments and `BYREF`, the language extension `PARAMS` (OpenSpec change `parameter-passing`,
  2026-12-15). `a1`, `b1`, `c1`, `d1` and `e1` turn the extension on, so QB64pe rejects them, and each is judged
  by its `diverged\` output. `a1`, `b1`, `d1` and `e1` have twins that QB64pe records (`a2`, `b2`, `d2`,
  `e2`), and each pair prints the same. `a1`: a copy of each numeric type but `_BIT` (QB64pe's own C++ build fails for a `_BIT`
  parameter), of an element and a member, of a string, a `STRING * 5` and a string element, and of a record
  with a string and member arrays; a FUNCTION and a SUB that call themselves, and a `STATIC` SUB. Its twin
  passes numbers in parentheses and strings and records through variables of their own: in QB64pe a string
  variable is shared even in parentheses, and so is `s + ""`. `b1`: `BYREF` for each of those, for an element,
  a member, a member array's element and a whole array, in a SUB and a FUNCTION; copies and `BYREF` in one
  call, the same variable as both, `SWAP` of two `BYREF` parameters, and a `BYREF` parameter passed on. Its
  twin writes no mark. `c1`, with `COLLECTIONS`: a list and a map copied and shared, items copied, `BYREF`
  items copied in and back, and an item removed by the procedure, error 9 at the call's line. `d1`: error 9
  in a `BYREF` element's index and a copied one's, with `RESUME NEXT`: the call is not made. `e1`: whole arrays
  copied, of numbers, of strings in two dimensions, of records, of `STRING * 3` and a member array; a
  `REDIM _PRESERVE` of the copy, an array not allocated, a SHARED array changed during the call, a FUNCTION,
  a recursion where each level has its own copy, and a `BYREF` array. Its twin copies each array by hand into a local array.
- `v98*`: shared records, the language extension `REFTYPES` (OpenSpec change `ref-type`, 2026-12-18). Every
  program turns the extension on, so QB64pe rejects it, and each is judged by its `diverged\` output. None has a
  twin: QuickBASIC and QB64pe have no record that is shared. The header `v98_lib\refs.h` gives the number of
  live records (`live_refs&`) and runs the collector (`collect`); neither is in the language. `a1`: `NEW` with
  named fields, a field of each kind, two names of one record, a record changed by a SUB, a FUNCTION's result,
  `FOR EACH` over a list. `b1`: circles through a field, a list, a map and a plain record; 100,000 of them made
  and dropped, with the live count below a bound; a chain of 1,000,000 records; references in arrays, `REDIM`
  and `ERASE`. `c1`: error 91 handled by `RESUME NEXT`, a list's index that is not there, a FUNCTION that gives no
  record, `SWAP`, `READ` and `MID$` on fields, `BYREF`, and when a record is released. `d1`: the ways out of a SUB,
  with the records that `RESUME label` keeps, `STATIC`, `CLEAR`, and lists and maps of records with `Find` and `Has`.
  `e1`: `PARAMS` off. `f1`: records of a plain `TYPE` that hold references, in member arrays too, and several
  results. `g1`: arrays of references, copied whole, erased, `STATIC` and of two dimensions. `h1`: error 91 with no handler.
  `i1`: a game of sides, cities and armies, played for several turns and cleared, twice, with no record left. It
  is also in the wasm slice. `j1`: a module that exports a `REF TYPE` (`v98_mod\world.bas`), and two modules with
  types of one name (`v98_mod\other.bas`). `k1`: records let go while a statement still uses them, by
  the copy of a list they hold (`nodes = nodes[0].kids`) and by a FUNCTION in an index, a key, an `_ARRAYCOPY`
  range, a later argument or the rest of an expression; and the list of a map's `Values`, which keeps no record.
- `v99*`: facts measured for the language reference (2026-12-18). `a1`: the first 16 palette entries of each
  screen mode, and `CIRCLE`: the default aspect of each mode, what an aspect does to the width and height, the
  direction of an arc, a negative angle's line to the center, and error 5 for an angle past 2 * pi.
- `v100*`: forms of QuickPakPro that QB64pe accepts, found by the community check (2026-12-21). `a1`: `END SUB`
  closing a FUNCTION and `END FUNCTION` closing a SUB; each procedure works as its header says. `a2`: a `DECLARE
  SUB` or `DECLARE FUNCTION` outside a library is not read past the name, so `SEG`, a type no `TYPE` names, a
  wrong count and unbalanced parentheses compile. `x1`: `SEG` on a `SUB` line is an error. QuickBASIC 4.5
  rejects the forms of `a1` and `a2` (`qb45\q45_end_and_declare_unchecked`, `DIVERGENCES-QB45.md` Q-069, Q-070).
- `v101*`: behaviors of QB64pe's commits after the reference (2026-12-23), after its own tests. `a1`: `NOT` after a
  `PRINT` item with no separator, which the reference does not build; ours is judged by its `diverged\` output
  (`DIVERGENCES-QB64PE.md` D-119). `x1` to `x3`: the same in `PRINT #`, after `USING` and in a function's argument,
  which the reference does not build either. `b1`: a recursion of 4,000 levels (D-118).
- `v102*`: files on Linux as on Windows (2026-12-23). `a1`: `PUT` to a file open with `ACCESS WRITE`, `FOR BINARY` and
  `FOR RANDOM`, goes to the place it names (`DIVERGENCES-QB64PE.md` D-121), and `FOR APPEND` writes at the end.
- `v103*`: conventional memory with strings and numbers in it (2026-12-23). `a1`: loops that free strings there and
  then need room for numbers, values passed, a fixed-length string and the copy a SUB makes of one. QB64pe's program
  ends in "Out of memory" in the first loop, though nearly all of the 64 KB is free (D-125)
- `v104*`: a variable larger than all the room left in conventional memory (2026-12-23). `a1`, `a2`: a SUB that calls
  itself with a local `STRING * 3500` and with a `TYPE` of 3,500 bytes. `a3`: one `STRING * 70000`. QB64pe's programs
  crash in all three (D-126)
- `v105*`: `TRY` blocks and what a failing statement leaves behind (2026-12-25; `$EXTENSIONS:TRYCATCH`, which QB64pe
  rejects, so each is judged by its `diverged\` output). `a1`: assignments of every kind of value to every kind of
  target, which keep the old value, under a handler and in a `TRY` part. `a2`: the same under the handler with `TRYCATCH`
  off, which stores the empty value. `b1`: built-in statements and library calls with a part that fails, which do nothing.
  `c1`: procedures left in the middle by an error two calls deep, while they hold values of every kind, round after round;
  the number of rounds may be given on the command line. `d1`: `ERROR n, message$`
- `v106*`: `CHAIN` with `COMMON` (2026-12-26). `a1`: a program that chains to itself and reads its variables and arrays
  of each kind there. `x01` to `x04`: a `_BIT` and a `TYPE` with a `STRING` member in `COMMON`, which QB64pe rejects,
  also as arrays with bounds; `x05`: the arrays never given bounds, which it accepts. `x06`: a `_MEM` and an `_OFFSET`.
  `x07`: an array of fixed-length strings, which QB64pe rejects and this compiler takes (D-133)
- `v107*`: the `FINALLY` part of a `TRY` block (2026-12-27; `$EXTENSIONS:TRYCATCH`, so each is judged by its `diverged\`
  output). `a1`: every way out of a block (its end, `RETURN`, each `EXIT`, `_CONTINUE`, `GOTO`, an error) from every place
  in it and in a block inside it, a line of output each. `b1`: procedures left through their parts while they hold values,
  by an error three calls deep and in a SUB that calls itself; the number of rounds may be given on the command line

`qb45\` holds programs measured with QuickBASIC 4.5, not QB64pe (`q45_*.bas`, each with `<name>.qb45.txt`,
recorded by `tools\qb45\qb45.py`; `--suite verification` reads only this folder's top level, so it does not see
them), each behind a row of the crash-class rulings (`studies\39`): `q45_static_local`,
`q45_static_dims` `STATIC` in a SUB beside a shared array of that name (row 4); `q45_whole_array_value` a whole
array `a()` as a value (row 6); `q45_whole_array_erased` `READ a()` and `SWAP a(), b()`, and an element of an
erased array (row 7); `q45_div_zero` `\`, `MOD`, `ERROR 11` and a float `/` by zero under `ON ERROR` (row 12,
`DIVERGENCES-QB45.md` Q-003); `q45_resume_in_sub` `RESUME` in a SUB (row 13); `q45_run_from_sub` `RUN` and `RUN
100` in a SUB (row 14). Beside `v64` (2026-10-30), as QB 4.5 has no arrays in a `TYPE`: `q45_index_count` the index
of an element of a `TYPE` array, stored, read, swapped (a FUNCTION in it called once each time) and out of range (error
9, nothing stored, `a(0).m` stays 0; in item 2 the `PRINT #1` inside the FUNCTION loses the outer `PRINT`'s value);
`q45_base1_zero_dim` `DIM x(0)` and `q45_base1_zero` `REDIM x(0)` under `OPTION BASE 1`: "Lower bound exceeds upper
bound" at compile time, and `REDIM x(n)` with `n` = 0 error 9 at run time, the array then not allocated (QB64pe:
`0 TO 0` for the literal, error 5 for the variable, `v64_b4`, `b5`; `DIVERGENCES-QB45.md` Q-016).

Seven programs check the `DIVERGENCES-QB45.md` rows that were believed, not measured, and one row they led to
(2026-11-02):
- `q45_select_recursion` (Q-002): `SELECT CASE` in a recursive FUNCTION. `rec(1) = 1`; QB64pe gives 2.
- `q45_int_overflow` (Q-004): INTEGER and LONG arithmetic beyond their range. Error 6 each time, also for
  `l& = i% + 1`.
- `q45_fixed_init` (Q-005): the first bytes of a fixed-length string. NUL bytes, as in QB64pe.
- `q45_string_empty` (Q-007): `STRING$(n, "")`. Error 5, also for `n` = 0.
- `q45_const_pow` (Q-008): `^` in a `CONST`. "Syntax error", also for a single `^`; 64 at run time.
- `q45_implicit_sub` (Q-009): an array used without `DIM` in a SUB, a FUNCTION and a `SUB … STATIC`. A warning,
  "Array not dimensioned", then an array 0 to 10 kept between calls. In the plain SUB the first read gave
  1.234183E-38, not 0.
- `q45_implicit_main` (Q-017): the same in the main module. The same warning; the array is 0 to 10 and starts
  at 0.

Each program's recorded output lies beside it (`<name>.out.txt` and the like). `run.sh` starts the runner's
`--suite verification`, which records them (`tools\legacy_tests\README.md`).

`m1-extension.md` is the walkthrough record of the M1 extension (`m1-vscode-extension-v0`, tasks 8.1 and 8.2).

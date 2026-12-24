# What is not supported yet

<!-- Written by tools/reference/reference.py render; do not edit. -->

The forms QB64pe accepts that QB64Rust still rejects with "not supported yet", and the forms it builds
that no test runs, from `docs/todo/someday/qb64pe-features.md` ("Deferred QB64pe features", where each
row says why it waits). 52 rows.

| Group | Form |
|---|---|
|  | `SCREEN …, _MANUALDISPLAY n` is compiled, and no test runs it |
| sleep | `_LIMIT`, `_DELAY` and `SLEEP` are run by one screen program with small values; how long they wait is not checked |
| sleep | `SLEEP` with no time in a screen program |
| graphics-get-put | Graphics `GET` and `PUT` of a `TYPE` that holds a `STRING` |
| varptr | `VARSEG` and `VARPTR$` of a `TYPE` that owns a dynamic member array, or of a `_MEM` |
| varptr | `VARPTR` and `VARSEG` of a whole array `x()` that is not of numbers |
| varptr | `VARSEG` of a `_BIT` array or element |
| varptr | `VARPTR$` of an element of a member array |
| sub-colon | A line that is the name of a SUB and a colon, where a line the parser could not read has the word in it |
| embed-paths | An `$EXEICON` or `$EMBED` name with a drive and no slash after it (`C:game.ico`, `$EMBED:'C:f.txt','h'`) |
| sound | The sound programs need a machine with a sound device: `s75_sound_wait`, the second part of `s76_sound_errors`, and the sound handle programs `s127`–`s129` |
|  | `CHAIN` runs only to a program that is not there |
| member-arrays | A reference through an element of a member array that is not its last step (`x(0).n(1).q`), or to a member array of user-type elements |
| varptr | `_OFFSET` of an element of variable-length strings; `_MEMGET`, `_MEMPUT` and `_MEMFILL` with an element or member of them |
| member-arrays | `_OFFSET(x.v())` of a whole `_DYNAMIC` member array |
| member-arrays | `_MEMGET`, `_MEMPUT` and `_MEMFILL` with a `_DYNAMIC` member array or an element of one as the variable |
| undeclared-array | An array used without `DIM` as the array of `_WAVE` or `_SNDRAWBATCH` |
| declare-library, events | A SUB of a `DECLARE LIBRARY` block as a handler |
| embed-same-file | Two absolute `$EMBED` names of one file written differently (`<drive>/d/f` and `<drive>\d\f`, or with `..`): "was already embedded" in the old compiler, which resolves the folder first (`CHDIR`, `_CWD$`, `qb64pe.bas` 3765–3777); compared as written here, so both are accepted |
|  | Compressing an embedded file as the old compiler does when that saves a fifth |
|  | A successful HTTP download, from a server on the same machine, in the suites VM |
| dotted-names | A dotted name written with blanks around the dot: `p . q(1)` where no array `p.q` is declared (an array used without `DIM`), `c . k` where `c.k` is a `CONST`, and a store `f . g = 7` to the name of a FUNCTION `f.g` |
| undeclared-array | `_MEM(x())` of a name that is no array |
| member-arrays | `LEN(x.d())` of a whole `_DYNAMIC` member array |
|  | A log statement in an included file found in the compiler root (`--include-root`) |
| fixedstr-dollar | `COMMON SHARED s$` beside a `STRING * n` variable `s` |
| paren-place | `ASC((a$)) = 65`: the place in parentheses |
| undeclared-array | `READ x()` of a name that is no array |
| static-proc-arrays | `STATIC a()` in a SUB beside a shared array `a` of the main module |
|  | `CALL INTERRUPT[X]` (`CALL ABSOLUTE` compiles since `qbasic-testcases`) |
| type-order | A `TYPE` whose member array bounds name a `CONST`, used above its block by `LEN` (`DIM e AS late: PRINT LEN(e)` above `TYPE late`) |
| bit-dblock | A `_BIT` scalar of the main module in a program whose only use of `dblock` is a slot `passN` (a value to `CALL ABSOLUTE`, or to a parameter whose address is taken): compiled, the `_BIT` scalar left out of `dblock` |
| long-names | A word of more than 40 characters in a metacommand line other than a `$LET` name (a `$IF` condition: `$IF abcdefghijabcdefghijabcdefghijabcdefghijk = 1 THEN`) |
| community | A string element or member in parentheses as an argument (`f((a$(1)))`, `f((r.s))`) |
| community | A `STATIC` variable in a procedure beside a `DIM SHARED` one of the same name |
| community | A `TYPE` named like a keyword or built-in (`TYPE swap`, `TYPE time`) |
| community | `IF a THEN` followed by many spaces and a second `IF b THEN …` on one line: "`IF` without `END IF` before the end of the single-line `IF`" |
| community | `SHARED mascot$, stadium$` inside a SUB, when the main module declares the names: "name already in use" |
| community | "name already in use" for a variable of an InForm-PE module (`keyList` at `InForm\InFormPropertyGrid.bm` line 1073, in the `Duck Shoot` example and in MPlayer64's copy) and for `clicks` in p5js.bas's `mousebuttons.bas` |
| upstream | `_SEAMLESS` in `CIRCLE` and `LINE`, added by QB64pe after the reference: `CIRCLE …, _SEAMLESS` plots every pixel whose distance from the center rounds to the radius, so circles one radius apart leave no gaps. `LINE (x1, y1)-(x2, y2), c, _SEAMLESS` (in the place of `B` or `BF`) also plots the corner pixel at each diagonal step |
| upstream | `_FILELEN(file$)`, `_GETATTR(path$)` and `_FILEDATETIME$(file$)`, added by QB64pe after the reference: a file's size, its attributes, and its time of last change |
| upstream | A FUNCTION that returns a user type, added by QB64pe after the reference: `FUNCTION MakePair (n AS LONG) AS PairData`, its result assigned to a variable of the type, and a member read straight from a call (`MakeOwner(740).items(2).textValue`). A FUNCTION that returns a `_MEM` is covered too. Recursion takes less stack, and `LBOUND` or `UBOUND` of a member of a call is an error |
| upstream | A whole member array as a buffer or a list of values, added by QB64pe after the reference (its issue 818, with `$UNSTABLE:TYPEFIELDS`): `GET #` and `PUT #` of `owner.members()`, graphics `GET` and `PUT`, `PALETTE USING`, `CALL INTERRUPT`, and `INPUT #`, `PRINT #` and `WRITE #` of a whole array (`INPUT #fh, box.liveNums()`). A member array of variable-length strings, or of a type with `_DYNAMIC` member arrays, is an error as a raw buffer |
| upstream, declare-library | Checked `DECLARE SUB` and `DECLARE FUNCTION` lines, added by QB64pe after the reference: a line whose parameter or result types differ from the procedure's own line is an error, and so is `AS ANY` without a BASIC `SUB` or `FUNCTION` of that name, even when the line is never called ("AS ANY requires a matching BASIC SUB or FUNCTION (legacy external libraries are not supported)"). Where the procedure takes `AS LONG`, an `INTEGER` array passed through `AS ANY` is "Incorrect array type passed to sub" |
| upstream, fonts | FreeType 2.15.0 and PSF fonts, from QB64pe after the reference: `_LOADFONT` reads PSF bitmap fonts, and `_UPRINTSTRING` with a built-in font draws a character above 127 as its code page 437 glyph, or `?` when code page 437 lacks it. The reference draws the glyph at the code point's number up to 255 and a blank above (QB64pe issue 679, in the row of open issues below). The same commit keeps the last mouse move in the console's input queue on Windows |
| upstream, macos | A deep recursion on macOS ends with "Out of stack space" after 2,000 to 3,000 levels of a small SUB. libqb starts the program's thread with the default attributes of a POSIX thread: 512 KB on macOS, of which `libqb_check_stack` keeps 256 KB in reserve. Windows gives about 768 KB and Linux about 7.75 MB. QB64pe now asks for at least 8 MB on every POSIX platform, and keeps the default when it is larger |
| upstream, keyboard | Ctrl+Pause in a window may not give Ctrl+Break. GLFW reports it as Pause with the Control modifier, and QB64pe now maps that to `QBVK_BREAK` in `GLUT_KEYBOARD_BUTTON_FUNC` before `TranslateKey` |
| upstream, sound | `_SNDNEW` with a frame count of 0 or less: the reference takes the count as an `_UNSIGNED LONG`, so -1 asks for a sound of 4,294,967,295 frames. QB64pe now takes a `LONG` and returns 0 for a count of 0 or less |
| upstream, sound | Sound files of 2 GB or more, and long sounds' times. The audio code opens a file with `fopen`, `fseek` and `ftell`, whose `long` is 32 bits on Windows, and `_SNDLEN` and `_SNDGETPOS` go through miniaudio's `float` seconds. QB64pe now uses 64-bit file positions (`_fseeki64`, `fseeko`) and divides the 64-bit frame count by the sample rate as a `DOUBLE`; the MOD, MIDI, HVL and RAD decoders now check a file's header before reading the whole file into memory |
| upstream, mouse | `_MOUSESHOW` styles. In the reference `"TOPLEFT_BOTTOMRIGHT"` and `"TOPRIGHT_BOTTOMLEFT"` show each other's cursor, `_MOUSESHOW` with no style resets the cursor to the arrow, and an unknown style shows the cursor before it raises error 5. QB64pe now maps the two diagonals right, keeps the current cursor when no style is given, and raises the error without showing the cursor |
| upstream, print | `NOT` after a `PRINT` or `LPRINT` item without a separator: `PRINT 15 NOT 7`. QB64pe now puts a semicolon before the `NOT`, as QuickBASIC does, so it prints ` 15 -8 `. Not inside parentheses, not in `PRINT USING`, and not in `PRINT #` or `WRITE` |
| upstream, runtime | New versions of the libraries under libqb, from QB64pe after the reference: miniaudio 0.11.26 (ours 0.11.25), curl 8.24.0 (ours 8.17.0), stb_vorbis, stb_image and stb_image_write, nanosvg, miniz, clip, the Opal emulator of the RAD player, and WebP by `sg_webp` in place of `tiny_webp` |

## Other limits, the same as QB64pe's

- QuickBASIC's words that QB64pe dropped, which QB64Rust rejects too, are in
  [Coming from QuickBASIC 4.5](coming-from-qb45.md).
- On Linux, these 19 words compile and run but do less than on Windows, or nothing. The
  paragraph "On Linux" of each page says what: [`$EXEICON`](entries/meta-exeicon.md), [`$VERSIONINFO`](entries/meta-versioninfo.md), [`CHAIN`](entries/chain.md), [`LOCK`](entries/lock.md), [`UNLOCK`](entries/lock.md), [`LPRINT`](entries/lprint.md), [`WIDTH`](entries/width.md), [`_CAPSLOCK`](entries/_capslock.md), [`_NUMLOCK`](entries/_capslock.md), [`_SCROLLLOCK`](entries/_capslock.md), [`_CONSOLETITLE`](entries/_consoletitle.md), [`_CONSOLECURSOR`](entries/_consoletitle.md), [`_CONSOLEFONT`](entries/_consoletitle.md), [`_CONSOLEINPUT`](entries/_consoleinput.md), [`_CINP`](entries/_consoleinput.md), [`_PRINTIMAGE`](entries/_printimage.md), [`_SCREENCLICK`](entries/_screenclick.md), [`_SCREENIMAGE`](entries/_screenimage.md), [`_SCREENPRINT`](entries/_screenprint.md).

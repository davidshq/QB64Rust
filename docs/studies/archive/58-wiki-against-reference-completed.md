# 58 — The QB64pe wiki against our language reference: completed parts

Parts of `studies\58-wiki-against-reference.md` moved here on 2026-12-02 and 2026-12-03, under the same headings. They are the
gaps that R1 to R8 filled, and the record of what was built. The rest of the study, with §6's questions and the
user's answers, was archived beside this file on 2026-12-03 (`archive\58-wiki-against-reference.md`). Read only when needed (`CLAUDE.md` working rule 7).

## 3. Pages we don't have

### 3.1 Keyword pages

| Wiki page | Here |
|---|---|
| `_ENCODEURL$`, `_DECODEURL$` | **Missing** (written since, R1). Both work: they are functions of the auto-included `crates\builtins\src\afterlastline.bm`, which `sema` knows (`check\places.rs`). They are not in the inventory, because they are BASIC functions, not entries of `builtins.json`. `_WHATISMYIP$`, from the same file, has a page |
| `&H`, `&O`, `&B` | Only [`VAL`](../../reference/entries/val.md) showed them. No page said how a literal with these prefixes is written, typed (`&HFFFF` against `&HFFFF&`) or how big it may be. The "Literals" section of Numbers covered only decimal integers (written since, R6) |
| `+`, `-`, `*`, `/`, `\`, `^`, Negation | No page per operator. Numbers covered their arithmetic, but there was no table of operator precedence: 10 pages, such as `AND`, `EQV`, `IMP` and `MOD`, each mentioned it for their own word (written since, R6) |
| Relational Operations | No page for `=`, `<>`, `<`, `>`, `<=` and `>=`: what they give (-1 and 0) and how strings compare (written since, R6) |
| Scientific notation | Not covered: `1E3`, `1D3`, and which type each makes (written since, R6) |

### 3.2 Topic pages

The rows of the table of reference tables that R4 filled, in whole or in part:

| Wiki topic | Here |
|---|---|
| Variable Types, Data types | No single table of the types: name, suffix, size in bytes, range. Each type had its own page (written since, R4). The Mathematical Operations part of the row stays in the study |
| ASCII, ASCII Table | No table of code page 437, the characters 0 to 255 (written since, R4). The code pages `_MAPUNICODE` can load stay in the study |
| Keyboard scancodes, Scancodes, Extended keys | No table of key codes: not of `INKEY$`'s two-byte codes, not of `_KEYHIT`'s and `_KEYDOWN`'s codes, not of `INP(&H60)`'s scan codes (written since, R4) |
| C Libraries, DLL Libraries | No table of C types against BASIC types for `DECLARE LIBRARY` (written since, R4) |

The rows done on 2026-12-03:

| Wiki topic | Here |
|---|---|
| ERROR Codes | [Run-time errors](../../reference/appendix-errors.md) listed every number and message from libqb, and said only that 300 to 315 end the program. The wiki also sorts them into errors `ON ERROR` can trap, errors that always end the program, and legacy numbers that only `ERROR n` raises. Done: the appendix names the errors that end the program (from libqb's `fix_error` and `error`), and a column says which errors libqb or the C++ back end raise. `reference.py` reads that from their calls of `error(n)`: 30 of the 71 numbers only `ERROR n` raises (`verification\v82_s3`) |
| Keywords currently not supported | Ours ([What is not supported yet](../../reference/appendix-unsupported.md)) lists what *we* reject. The wiki's lists what *QB64pe* ignores or stubs. Done: the QuickBASIC words QB64pe dropped are a row of [Coming from QuickBASIC 4.5](../../reference/coming-from-qb45.md), with `DEF FN` and `CALLS` among them; `ERDEV`, `ERDEV$` and `SIGNAL` are ordinary names (`v82_s4`, `s4b`). `CDECL` in a `DECLARE` line is not dropped: QB64pe ignores the line. We rejected it, a bug fixed on 2026-12-03 (`v82_s4c`), with `BYVAL` before a parameter of such a line (`v82_s4d`). The words that do less on Linux are listed in the appendix, from `words.toml`'s `linux_less` |
| Code Pages, Unicode | No table of the code pages `_MAPUNICODE` can load. There is none to make: libqb holds only code page 437, and a program sets another with `_MAPUNICODE … TO` from its own data. The `_MAPUNICODE` page says so |
| Screen Memory | Not covered: the text screen at segment `&HB800` and the graphics memory at `&HA000`. Done: a section of [Conventional memory](../../reference/chapters/conventional-memory.md), linked from `DEF SEG`: the cells of `SCREEN 0`, its pages 4096 bytes apart in 80 by 25, 2048 in 40 by 25 and 8000 in 80 by 50, and the pixels of `SCREEN 13` (`v82_s2`) |

## 4. Information we don't have

### 4.2 Kinds of missing information

**a. Which systems a word works on.** The wiki marks 32 pages as Windows only: on Linux and macOS the word compiles
and does nothing, or gives 0. For 29 of those 32, our matching page names no system at all. Several wiki pages
share one page of ours, so these are 15 of our pages. QB64Rust ships for Windows and Linux, so a Linux user cannot
tell from our page that these words do nothing there:

`$EXEICON`, `$VERSIONINFO`, `CHAIN`, `LOCK` and `UNLOCK`, `LPRINT`, `WIDTH` (its console form),
`_ACCEPTFILEDROP` and its three companions, `_CAPSLOCK`, `_NUMLOCK` and `_SCROLLLOCK` (the statements; the functions
work everywhere), `_CONSOLETITLE`, `_CONSOLECURSOR`, `_CONSOLEFONT`, `_CONSOLEINPUT`, `_CINP`, `_PRINTIMAGE`,
`_SCREENCLICK`, `_SCREENIMAGE`, `_SCREENPRINT`, `_SCREENX` and `_SCREENY`.

What our Linux build does with each is not measured. The wiki's claim is about QB64pe, so it has to be checked on our
build before a page says so.

**b. Handles and defaults.** Done by R5. Most image, font and sound words take an optional handle. The wiki states
three rules on page after page; ours rarely did:
- the handle left out means `_DEST` (or `_SOURCE` for the words that read);
- 0 means the screen;
- a handle of no image raises error 258.

Pages lacking them included `_RED`, `_GREEN`, `_BLUE`, `_ALPHA`, `_CLEARCOLOR`, `_COPYPALETTE`, `_DEFAULTCOLOR`,
`_DEST`, `_FONT`, `_FONTWIDTH`, `_PRINTSTRING`, `_UPRINTSTRING` and `_BLEND`.

**c. Ranges, and what happens outside them.** Done on 2026-12-02, from `verification\v82_q1_color_ranges` and
`v82_q2_locate_modes` and libqb's `qbg_palette`, `qbg_sub_color` and `sub_paletteusing`. The pages: `_RGB32`
(clipped, a fraction rounded half to even), `_HSB32` (clipped, not wrapped; the alpha of `_HSBA32` in percent),
`PALETTE` (a table of the entries and colors of each mode, the entry's low 8 bits; `PALETTE USING` needs a LONG
array in modes 11 to 13 and an element per entry), `COLOR` (a table of each mode, and the modes where the
background sets a palette entry), and `LOCATE` (the rows and columns of each mode). `LOCATE`'s cursor shape was
already on its page.

**d. How the screen mode changes the result.** Done on 2026-12-02, from `verification\v82_r1_mode_effects`. The
pages: `POINT` (error 5 on a text image, -1 off the image), `_PRINTMODE` (only `_FILLBACKGROUND` on a text image),
`_PRINTWIDTH` on `_PRINTSTRING`'s page (`LEN` on a text image), `PSET` (a palette image keeps the color's low
bits), `_BLEND` (the statement raises error 5 on a palette or text image, `_DONTBLEND` and the function do not),
`_COPYPALETTE` and `_PALETTECOLOR` (error 5 for a 32-bit image and an entry outside 0 to 255), `_NEWIMAGE`
(`CLS` fills with the background color, opaque black), and `_CLEARCOLOR` (a text image takes any clear color).
This also answered two examples of §4.2 g: `_PALETTECOLOR` with an entry out of range, and `_BLEND` on a palette
image.

**e. Option words and small languages inside strings.** The rows done by R3:

| Word | What our page leaves out |
|---|---|
| `DRAW` | All commands but `C`, `R`, `L`, `U` and `D`: the diagonals `E`, `F`, `G` and `H`, `M` (move to a point, absolute or relative), `B` (move without drawing), `N` (return after drawing), `A` and `TA` (angles), `S` (scale), `P` (paint), `X` (run a substring), and numbers given as `=` with `VARPTR$` |
| `OPEN "COMn:…"` | The whole options string: speed, parity, data bits, stop bits, and the options `ASC`, `BIN`, `CD`, `CS`, `DS`, `OP`, `RB`, `TB` and `RS`; ports 1 to 9 |
| `_LOADIMAGE` | Modes 33 (a hardware image) and 257 (an adaptive palette), and the requirement words `HARDWARE`, `ADAPTIVE`, `MEMORY` and the pixel scalers; the file formats |
| `_SNDOPEN` | The file formats beyond WAV (FLAC, OGG, MP3, the tracker and MIDI formats, QOA) and every capability word but `memory` |
| `_LOADFONT` | The style words (`MONOSPACE`, `UNICODE`, `DONTBLEND`, `MEMORY`, `AUTOMONO`; `BOLD`, `ITALIC` and `UNDERLINE` do nothing now), the font formats, -1 on failure, and that a negative index takes a collection's first font |
| `_FONT`, `_LOADFONT` | The built-in fonts 9, 15 and 17 (double width, `SCREEN 0` only) beside 8, 14 and 16, and which mode uses which. A font in use, or a built-in one, cannot be freed |
| `CLS` | What the methods 0, 1 and 2 clear, and what `CLS` alone clears |
| `OPEN` | The default record length 128 and the 512-byte buffer, the device names `SCRN:`, `KYBD:`, `CONS:`, `LPTn:`, and for `RANDOM` the maximum record length 32767 and the 2 or 8 bytes a variable-length string needs |
| `_SAVEIMAGE` | The format words (`BMP`, `GIF`, `HDR`, `ICO`, `JPG`, `PNG`, `QOI`, `TGA`) and saving a page by number |
| `_COPYIMAGE` | Handle 0 (the destination), handle 1 (the last hardware surface), modes 32, 33 and 256 |
| `SCREEN` | The active and visual page arguments, that a change of mode clears the screen, and the pages each mode has. Our page has a table of the modes' sizes and colors |
| `SCREEN` (function) | The color flag: the attribute it gives, and how to split it into foreground, background and blinking |
| `_UPRINTSTRING`, `_UPRINTWIDTH`, `_UCHARPOS` | The optional arguments: a clipping width, the encoding (0, 8, 16, 32), the font and the image. UTF-16 and UTF-32 are little-endian, a byte order mark is not skipped, and invalid UTF-8 gives a width of 0 |
| `_RGB32` | The two-argument form, a gray with an alpha |
| `_OS$` | The words `[LINUX]`, `[MACOSX]` and `[ARM]`; ours shows `[WINDOWS]` and `[WASM]` only |
| `_MIDISOUNDBANK` | The sound bank formats (found from the signals only) |
| `LOCATE` | What the cursor arguments do (the syntax shows them) |
| `GET`, `PUT` | The HTTP and TCP/IP forms: a string grows to what arrived, a fixed-length variable waits for its bytes |
| `EOF` | `EOF` of an HTTP handle, and that a file read `FOR INPUT` ends at `CHR$(26)` |
| `SEEK` | 0 for a device that has no position |

**f. Lookup tables.** The rows done by R4: the keyboard's codes for `_KEYHIT` and `_KEYDOWN`, `INKEY$`'s two-byte
codes, the scan codes of `INP(&H60)`, code page 437, and the types. The two left over were done on 2026-12-02 by
one table on the `_MEM` page, which `reference.py render` writes (block `memtype`): the bits of a `_MEM` block's
`TYPE`, and the value of each kind of block. The values come from the recorded output of
`verification\v32_a_blocks` and from the lines of libqb that set `_MEMIMAGE`'s and `_MEMSOUND`'s type. The size
part of `_MEMSOUND`'s value is the bytes per sample of each sound format.

**g. Run-time errors of particular arguments.** Done on 2026-12-03, from `verification\v82_s1` and libqb's
`sub__freeimage`, `func__lastbutton`, `sub_chdir`, `sub_mkdir` and `sub_rmdir`. The study's examples were:
- `_FREEIMAGE` of the screen in use raises error 5. True, and of any handle of 0 or more. Freeing `_DEST` or
  `_SOURCE` makes the visible page the destination or the source.
- `_LASTBUTTON` before `_DEVICES` raises error 5. Wrong for the compiler we match: libqb sets up the keyboard and
  the mouse at the start. Only the form with no argument raises error 5 before any `_DEVICEINPUT`.
- `CHDIR`, `MKDIR` and `RMDIR` raised errors our page did not name. They are 76 (path not found) and 75 (a name
  already there, a folder not empty).

### 4.3 Claims that disagree

Two claims of the wiki disagreed with our pages, and R7 measured both (`verification\v82_l1_sound_tick`). Our
page was right both times:

- **`SOUND`'s frequency.** The wiki gives 37 to 32767, and silence from 20,000 up as in QB 4.5. Our page gives 0
  (a rest) or 20 to 32767. QB64pe takes 20 to 32767: 19 and 32768 raise error 5, 20 and 36 play. libqb plays
  silence from 20,000 up, which the page now says.
- **`SOUND`'s tick.** The wiki says 1/18 of a second. Our page says 1/18.2: `SOUND 440, 1820` queues 100 seconds,
  not 101.1.

Three more claims, as the study summarized them, were wrong when §4.2 c and d were measured
(`verification\v82_q1_color_ranges` and `v82_r1_mode_effects`):

- **`PSET` in modes 2 and 11** does not draw every nonzero color as white. It keeps `color AND 1`, so 2, 6 and
  256 draw black (libqb's `pset`, `col & write_page->mask`).
- **`_HSB32`'s round trip** through `_HUE32`, `_SATURATION32` and `_BRIGHTNESS32` is not exact. The color has 8
  bits per part: `_HSB32(200, 50, 75)` comes back as about 200.21, 49.74 and 74.90.
- **`_BLEND` on a palette image** raises error 5 only as a statement. The function gives 0, as our page already
  said.

One more, as §4.2 g was measured (`verification\v82_s1`): `_LASTBUTTON` does not raise error 5 before
`_DEVICES`.

Four more, as the other 80 pairs of §4.5 were read (2026-12-03):

- **`KILL`** in a folder that is not there raises error 53, not "Path not found" (76) (`verification\v82_s9`).
- **`_SNDBAL`'s volume** does not fall linearly to silence at a distance of 1000. With `y` or `z` the sound is
  placed in miniaudio's 3D space, which computes the fall; with `x` alone it is panned (`audio.cpp`
  `SetSoundBalance`).
- **`_SNDPLAYFILE`'s volume** out of 0 to 1 is not taken as full volume: libqb passes it on as it is.
- **`_CONNECTIONADDRESS` of an HTTP handle** starts with `HTTP:`; the wiki shows the URL alone.

Reading them also found one of our own pages wrong: `BLOAD` with no offset reads to the segment in the file's
header, not the `DEF SEG` segment (`libqb.cpp`, `sub_bload`). The page is fixed.

### 4.5 The pairs compared by signals only

The ten pairs §4.5 named first, read side by side on 2026-12-03. They rest on `verification\v82_s5` to `s8`,
recorded with `qb64pe.exe` and passed by our build on Windows:
- `_DIR$`: the names it takes for each folder, in any letter case; any other name gives the desktop; on Linux a
  folder that is not there gives the home folder. `v82_s5` prints no path, since paths hold the user's name.
- `_CWD$` and `_STARTDIR$` end with the separator; error 51 when the system gives no folder.
- `_NEWIMAGE`: error 5 for a size below 1 or a mode that is none; with the mode left out, what it takes from
  `_DEST`; the font of each mode.
- `PAINT`: the border left out, a start on the border, `STEP`, and the tile string in each kind of mode.
- `_MAPTRIANGLE`: the destination left out, source points that repeat the image, and `_SEAMLESS`.
- `WIDTH`: what it changes in `SCREEN 0`, in modes 1 to 13 (where some sizes go back to `SCREEN 0`), and on a 256-color or 32-bit screen; an argument left out; the console's buffer.
- `$EMBED`: QB64pe compresses a file, QB64Rust does not (design D4 of `m3-network-embed`).
- `_DISPLAY`, `_MEM` and `DEF SEG`: nothing left but advice, or what §3.2 and §4.2 f already added.

The other 80 pairs, read side by side on 2026-12-03 at the user's request (the study had left them until each page
was next edited). 35 pages gained facts, 45 needed nothing. The probes are in `verification\v82_s9_pairs_80`,
recorded with `qb64pe.exe` and passed by our build on Windows. The rest come from libqb's source, or from programs
already recorded (`v22_e_input`, `v49_b_files`, `v82_b1_draw_commands`):
- Measured: `KILL` with `*` and `?`, of a folder and in a missing folder (53 each); `LOF` of a number not open
  (52); `MKI$` and `MKL$` out of range wrap; `CALL f((n))` passes a copy; `_LIMIT` 0, negative or below one a
  minute (5); `VIEW SCREEN`, `VIEW`'s fill and border; `VIEW PRINT`'s error 5; `PCOPY` makes any page; `GET`
  reads `_SOURCE`; `_PRINTMODE` with an image; `_DEVICEINPUT` with no number; `_MEMPUT` past its block ends the
  program; `PRINT USING`'s `_`, `,`, trailing `-`, `$$`, `**`, `+` and five carets; `INPUT`'s `&H`, exponents
  and a decimal point in an integer field.
- From libqb: `_EXIT`'s bits, `_LOGMINLEVEL`'s levels, the default orders of `_DISPLAYORDER` and `_GLRENDER`,
  `_WAVE`'s default sine wave, `_SNDBAL`, `_SNDPLAYFILE`'s volume, `_SNDNEW`'s rate, `_MOUSEWHEEL`'s sign,
  `_DEVICE$` of a controller, `_FILES$` on Linux, `_CONNECTIONADDRESS` of a host and an HTTP handle, `LOF` and
  `CLOSE` of network handles, `_FULLSCREEN` with no mode, `_RESIZE`'s function, `_MOUSECURSOR` with no image,
  `BSAVE`'s header and `BLOAD`'s errors; from our compiler, `_COMPILEDATE$`'s form and `$VERSIONINFO`'s keys
  and errors.
- Nothing to add: `_MOUSEX`, `COMMAND$`, `FILES`, `_BIT`, `_CLIPBOARD$`, `POS`, `RESTORE`, `_CONTROLCHR`,
  `_PIXELSIZE`, `_ROUND`, `_SNDRAW`, `IF`, `_SETBIT`, `EXIT`, `_MD5$`, `_AXIS`, `_MIDISOUNDBANK`, `STRING`,
  `_SHL`, `RESET`, `DO`, `$NOPREFIX`, `RND`, `_SNDPLAYCOPY`, `PMAP`, `CVI`, `WRITE`, `CSRLIN`, `FREEFILE`,
  `COMMON`, `EXP`, `LOC`, `REDIM`, `_ROL`, `_SNDRAWLEN`, `LSET`, `_CONSOLE`, `RANDOMIZE`, `STICK`, `TAB`,
  `_MESSAGEBOX`, `SYSTEM`, `_OFFSET`, `STRIG`, `TYPE`. What the wiki adds there is advice or history.

## 5. The panel

| # | Do | Effort |
|---|---|---|
| R1 | Pages for `_ENCODEURL$` and `_DECODEURL$`, and the inventory taught to list the auto-included functions | About half an hour |
| R2 | A platform line on each Windows-only word, measured on our Linux build in the suites VM. It could become a field of the Availability block, from a list in `tools\reference\words.toml` | An hour or two, plus one VM run of about 25 small probes |
| R3 | The option words and command sets of §4.2 e, page by page, from libqb's source and probes. `DRAW`, `OPEN COM`, `_LOADIMAGE`, `_SNDOPEN`, `_LOADFONT` and `CLS` first | A few hours; the largest item. Each page needs its probes recorded with `qb64pe.exe` |
| R4 | Appendices of key codes (`_KEYHIT` and `_KEYDOWN`, `INKEY$`, scan codes), code page 437, the types, and the C types for libraries, generated by `reference.py render` where the source allows | Two or three hours |
| R5 | One section on handles and defaults (§4.2 b), linked from the image, font and sound pages | About an hour |
| R6 | An operators page: precedence, relational results, literal prefixes, exponents | About an hour |
| R7 | One probe for the two `SOUND` claims (§4.3) | Minutes |
| R8 | A column in the table of OpenGL routines on the `_GL` page: a one-line summary of what each routine does, and a link to its page in Microsoft's Windows OpenGL reference (user, 2026-12-02: "yes, add it"). The routines are the 336 of OpenGL 1.1 and `gluPerspective`. The summaries are written by hand in our own words | About an hour, most of it the 337 summaries |

R1 is built (user, 2026-12-02: "do R1"): the pages `_encodeurl.md` and `_decodeurl.md` with an example each, and
`reference.py inventory` lists `_IKW_` functions by the name a program calls.

R2 is built, and R3 in part (user, 2026-12-02: "Do R2, R3"; `DECISIONS-SMALL.md` 2026-12-02):
- **R2.** The 15 pages of §4.2 a have a paragraph on Linux under "Differences". It is
  measured in WSL with our Linux build and QB64pe's (`verification\v82_a1`, `a2`), or read in libqb where no
  program can show it (the icon and the version information). Two of the wiki's claims are out of date for
  the compiler we match: `_SCREENX` and `_SCREENY` work on Linux, and so do the dropped-file words, since libqb
  takes both from GLFW.
- **R3.** The six words named first are done: `DRAW` (all its commands, what carries from one `DRAW` to the
  next, the aspect ratio of the old modes), `CLS` (the methods, the color and image arguments), `_LOADIMAGE` (the
  modes, the requirement words, the scalers, the formats), `_SNDOPEN` (the capability words, the formats),
  `_LOADFONT` and `_FONT` (the options, the index, the built-in fonts 9, 15 and 17), and `OPEN "COMn:"` (the
  options string). They rest on `verification\v82_b1` to `g1`. Two more wiki claims were wrong: `_LOADFONT`
  gives 0 on failure, not -1, and `OPEN COM` rejects stop bits of `1.5`.

The rest of R3 is built (user, 2026-12-02: "Do R3 in 58-wiki-agaisnt-reference"; `DECISIONS-SMALL.md`
2026-12-02). The other 13 rows of the §4.2 e table are on their pages, resting on `verification\v82_h1` to `k1`
and on libqb's source:
- `OPEN`: the record length, which may pass 32767, the 2-byte and 8-byte lengths of a string in a `RANDOM` file,
  and `SCRN:`. The device names `KYBD:`, `CONS:` and `LPTn:` were already on the page (`v77_a1`).
- `SEEK` gives 0 for `SCRN:`. `EOF`: `CHR$(26)` in a file read `FOR INPUT`, and network handles. `GET` and `PUT`:
  network handles, from libqb only, since no network program runs on the host.
- `_SAVEIMAGE`: the format by extension and by word, the extension it adds, pages. `_COPYIMAGE`: pages and modes.
- `SCREEN`: pages, the mode change, the color switch, the function's color flag. `LOCATE`: the cursor.
- `_UPRINTSTRING` (with `_UPRINTWIDTH`) and `_UCHARPOS`: the optional arguments. `_RGB32`: two arguments, already
  measured in `v31_a`. `_OS$` and `_MIDISOUNDBANK`: from libqb only.

What the wiki has wrong for the compiler we match: there is no 512-byte buffer and no 32767 limit on a record; a
`GET` of a fixed-length value on a network handle does not wait for its bytes; a UTF-16 byte order mark is read,
not drawn; `_COPYIMAGE(0)` is page 0, not the destination, and 1 is page 1. Two QB64pe behaviors found on the way
are `SOMEDAY.md` rows: `_DEST` left on the image after an error of `_UPRINTSTRING`, and `EOF` of a file that
starts with `CHR$(26)`.

R4 to R8 are built (user, 2026-12-02: "Do R4-R8"; `DECISIONS-SMALL.md` 2026-12-02). They rest on
`verification\v82_l1` to `p1` and `tests\corpus\screen\k07_inkey_modifiers`, recorded with `qb64pe.exe` and passed
by our build on Windows:
- **R4.** Three appendices that `reference.py render` writes. `appendix-types.md`: each type's suffix, size and
  range from the output of `v82_o1`, and the C type of each in a library declaration from the C++ back end's
  `c_type`. `appendix-keys.md`: the `_KEYHIT` and `_KEYDOWN` codes, the keypad with Num Lock on and off,
  `INKEY$` alone and with Shift, Ctrl and Alt, and the scan codes of `INP(&H60)`, all read from libqb's
  `keyboard.h` and `keyboard.cpp`. The screen program `k07` measured 14 `INKEY$` codes with modifiers held, to
  check the reading of libqb's table. `appendix-cp437.md`: the 256 characters, from what `_MAPUNICODE` gives
  in `v82_p1`.
- **R5.** A section of the chapter Images on handles: a handle left out is `_DEST` (`POINT` reads `_SOURCE`,
  `_COPYPALETTE` copies from `_SOURCE` to `_DEST`), 0 or more is a page of the screen, and a freed handle
  raises 258 (`v82_n1`). Thirteen pages link to it, and the two that said "QB64pe's run-time error" now say 258.
  The `_WIDTH` page said its console size came from `$CONSOLE:ONLY`; libqb gives it on Windows while
  `_SOURCE` is the console. That is a new `SOMEDAY.md` row.
- **R6.** In the chapter Numbers: `&H`, `&O` and `&B` literals with and without a suffix, the exponent letters,
  a table of the 16 levels of operator precedence (from the parser's `expr.rs`), and comparisons of numbers and
  strings (`v82_m1`).
- **R7.** `v82_l1`, with the result under §4.3.
- **R8.** `tools\reference\gl_summaries.toml` holds a summary per family of routines, 148 lines for the 337. The
  table links each routine to Microsoft's page of its name in lower case. 335 pages answered on 2026-12-02;
  `glIndexub` and `glIndexubv` have none, and link to the page of the `glIndex` routines.

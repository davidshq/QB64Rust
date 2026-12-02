# 58 — The QB64pe wiki against our language reference: completed parts

Parts of `studies\58-wiki-against-reference.md` moved here on 2026-12-02, under the same headings. They are the
gaps that R1, R2 and R3 filled, and the record of what was built. The active study keeps the open gaps, R4 to
R8 and the questions of §6. Read only when needed (`CLAUDE.md` working rule 7).

## 3. Pages we don't have

### 3.1 Keyword pages

| Wiki page | Here |
|---|---|
| `_ENCODEURL$`, `_DECODEURL$` | **Missing** (written since, R1). Both work: they are functions of the auto-included `crates\builtins\src\afterlastline.bm`, which `sema` knows (`check\places.rs`). They are not in the inventory, because they are BASIC functions, not entries of `builtins.json`. `_WHATISMYIP$`, from the same file, has a page |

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

## 5. The panel

| # | Do | Effort |
|---|---|---|
| R1 | Pages for `_ENCODEURL$` and `_DECODEURL$`, and the inventory taught to list the auto-included functions | About half an hour |
| R2 | A platform line on each Windows-only word, measured on our Linux build in the suites VM. It could become a field of the Availability block, from a list in `tools\reference\words.toml` | An hour or two, plus one VM run of about 25 small probes |
| R3 | The option words and command sets of §4.2 e, page by page, from libqb's source and probes. `DRAW`, `OPEN COM`, `_LOADIMAGE`, `_SNDOPEN`, `_LOADFONT` and `CLS` first | A few hours; the largest item. Each page needs its probes recorded with `qb64pe.exe` |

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

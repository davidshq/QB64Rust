# 58 — The QB64pe wiki against our language reference

**Status:** open until the user answers §6. Written 2026-12-02. R1, R2 and R3 are built.
The gaps they filled and the record of what was built moved to `archive\58-wiki-against-reference-completed.md`
on 2026-12-02, under the same headings: §3.1's `_ENCODEURL$` row, §4.2 a and e, and R1 to R3 of §5.

**Question:** what does the QB64pe wiki have that our language reference (`docs\reference\`) does not? Which pages
are missing, and what information is missing from the pages we have? The user asked for the comparison without
copying the wiki's material (2026-12-02).

## 1. How it was done

- **The wiki.** The local cache `tools\wiki\cache\`, fetched on 2026-10-03 (`DECISIONS.md` 2026-10-02): 1,124
  pages, 1,084 of them articles and 40 templates. It is git-ignored and stays a local reference; the wiki states no
  license. Nothing of its text is in this study. Where a fact is named here, it is named in a few words as a gap to
  fill, not quoted.
- **The version.** The wiki describes QB64pe up to its v4.x releases. The tags v4.2.0 to v4.7.0-GLFW are all
  ancestors of the parity target `16f629784e` (checked in `..\QB64pe-latest`). So the wiki's version notes, such as
  "since v4.5.0", apply to the compiler we match.
- **Pairing.** A scratch script matched each wiki page to the reference's 549 words (`docs\reference\inventory.json`)
  by title. A page with a syntax section counts as a keyword page; one without counts as a topic page.
- **Reading.** For each of the 384 pairs of a wiki keyword page and our page, a second script measured the words of
  each, the examples, and the names and topics (platforms, `SCREEN 0`, defaults, errors) the wiki states and our
  page does not. Then:
  - the 92 pairs where our page has less than half the wiki's words were read side by side, in a condensed form
    (markup, examples and long tables dropped, long pages cut after the first 600 to 1,800 characters);
  - 15 topic pages were read the same way (the not-supported list, error codes, metacommands, types, scan codes,
    and others named in §3.2);
  - the other 292 pairs were compared by the measured signals only, listed in §4.5;
  - the other topic pages were sorted by title and first lines.
- **Our side.** Each claim of a gap was checked against our page, the chapters under `docs\reference\chapters\` and
  the appendices.
- The scripts are not in the repo. They were written for this study under `target\scratch\`.

**The wiki is not a source for our pages.** The reference is written from the repository's own sources and
measurements (`studies\49` §2; `DECISIONS.md` 2026-11-11). So each gap below is a question to answer from libqb's
source, `qb64pe.exe` or a probe program, never a sentence to take from the wiki.

## 2. Summary

| What | Count |
|---|---|
| Wiki keyword pages paired with one of our pages | 384 |
| OpenGL routine pages (`_glBegin` and the rest) | 336, all named in the table of our [`_GL`](../reference/entries/_gl.md) page |
| Wiki keyword pages with no page of ours | 29: 2 were real gaps, now filled by R1 (§3.1) |
| Wiki topic pages | 112: tables, guides, glossary terms, pages about the wiki (§3.2) |
| Redirects and templates | 46 and 40, skipped |
| Our pages with no wiki page | 21 (§3.3) |
| Our words against the wiki's, per pair | median 0.84; under 0.5 for 92 pairs, under 0.3 for 30 |
| Examples | wiki 675, ours 328; 58 of our pages have none |

In short: we lack few pages, but many of our pages are thin. A typical page of ours gives the syntax, one measured
fact, the compile errors and one example. The wiki's page adds what each argument means, its defaults and range, the
run-time errors, how the screen mode changes the result, and which systems the word works on.

## 3. Pages we don't have

### 3.1 Keyword pages

| Wiki page | Here |
|---|---|
| `&H`, `&O`, `&B` | Only [`VAL`](../reference/entries/val.md) shows them. No page says how a literal with these prefixes is written, typed (`&HFFFF` against `&HFFFF&`) or how big it may be. The "Literals" section of [Numbers](../reference/chapters/numeric-semantics.md) covers only decimal integers |
| `+`, `-`, `*`, `/`, `\`, `^`, Negation | No page per operator. [Numbers](../reference/chapters/numeric-semantics.md) covers their arithmetic. There is no table of operator precedence: 10 pages, such as `AND`, `EQV`, `IMP` and `MOD`, each mention it for their own word |
| Relational Operations, Bitwise Operators | No page for `=`, `<>`, `<`, `>`, `<=` and `>=`: what they give (-1 and 0) and how strings compare. The bitwise words have pages of their own (`AND`, `OR`, `XOR`, `NOT`, `EQV`, `IMP`) |
| Scientific notation | Not covered: `1E3`, `1D3`, and which type each makes |
| `_CLIP`, `_DONTWAIT`, `_HIDE`, `KEY(n)`, `STRIG(n)` | Covered on the pages of `PUT`, `SHELL`, `KEY` and `STRIG`, and in [Events](../reference/chapters/events.md) |
| `INTERRUPT`, `INTERRUPTX` | In [What is not supported yet](../reference/appendix-unsupported.md) (`SOMEDAY.md`, P2) |
| `_SNDOPEN-v0.954`, `_SNDOPEN-v0.960`, `_BlankPage`, Handle, Parameter(s) | Historic pages, a page template and glossary terms; nothing to add |

### 3.2 Topic pages

The wiki's 112 topic pages fall into four groups.

**Reference tables.** These hold facts a reference needs, and we have only some of them:

| Wiki topic | Here |
|---|---|
| ERROR Codes | [Run-time errors](../reference/appendix-errors.md) lists every number and message from libqb. The wiki also sorts them into errors `ON ERROR` can trap, errors that always end the program, and legacy numbers that only `ERROR n` raises. Ours says only that 300 to 315 end the program |
| Keywords currently not supported | Ours ([What is not supported yet](../reference/appendix-unsupported.md)) lists what *we* reject. The wiki's lists what *QB64pe* ignores or stubs: the QB 4.5 words it drops (`FRE`, `IOCTL`, `TRON`, `SETMEM` and others, which have pages here) and the words that do nothing on Linux and macOS (§4.2 a) |
| Metacommand | [Metacommands](../reference/appendix-metacommands.md) has them all |
| Constants | [Constants](../reference/appendix-constants.md) has them all |
| Variable Types, Data types, Mathematical Operations | **No single table of the types**: name, suffix, size in bytes, range, and whether `_UNSIGNED` applies. Each type has its own page. The wiki's Mathematical Operations page also shows how to compute functions BASIC lacks (`SEC`, `COSH` and others) from the ones it has. We have built-ins for several of those (`_SEC`, `_SINH`) |
| ASCII, ASCII Table, Code Pages, Unicode | **No table of code page 437** (the characters 0 to 255 as the default font draws them), and no table of the code pages `_MAPUNICODE` can load. [`$ENCODING`](../reference/entries/meta-encoding.md) covers the source file's encoding only |
| Keyboard scancodes, Scancodes, Extended keys | **No table of key codes** anywhere: not of `INKEY$`'s two-byte codes, not of `_KEYHIT`'s and `_KEYDOWN`'s codes, not of `INP(&H60)`'s scan codes (§4.2 f) |
| C Libraries, DLL Libraries | **No table of C types against BASIC types** for `DECLARE LIBRARY` (`int` as LONG, `long long` as `_INTEGER64`, a pointer as `_OFFSET`). [Libraries](../reference/chapters/external-libraries.md) says how arguments pass, not which type to declare |
| Screen Memory | Not covered: the text screen at segment `&HB800` (a character byte and a color byte per cell) and the graphics memory at `&HA000`, as `DEF SEG` with `PEEK` and `POKE` reach them. [Conventional memory](../reference/chapters/conventional-memory.md) says the memory is emulated, but not where the screen is |
| Line number(s), Base Comparisons, HEX$ 32 Bit Values, Converting Bytes to Bits | Small topics; [Control flow](../reference/chapters/control-flow.md) covers line numbers |

**Guides and demos** (about 45 pages): arrays, bitmaps, icons and cursors, GIF files, sprite masks, hardware images,
controller devices, the DAC palette, libraries and the Windows API (Windows Libraries alone is the wiki's largest
page), the registry, printer settings, an SQL client, an e-mail demo, a DTMF demo, screen savers and others. These
teach; a reference does not need them. A few hold facts a page of ours lacks, and those facts are in §4 under their
words: hardware images (`_LOADIMAGE` and `_COPYIMAGE` mode 33), controller devices (the device strings), the Console
Window page (`_CONSOLE ON` and `OFF`).

**Glossary terms** (about 25 pages): Apostrophe, Argument, Boolean, Colon, Comma, Concatenation, Expression,
Statement, Variable and the like. We have no glossary of BASIC terms; `docs\GLOSSARY.md` explains the compiler's own
terms. A reader new to BASIC would use one.

**Pages about the wiki or the old IDE** (about 15): Main Page, Download, Change Logs, QB64 FAQ, QB64 Help Menu, the
keyword indexes, Historic Pages, and the wiki's about, copyright, disclaimer and privacy pages. Nothing to take. The
FAQ is mostly about the IDE, antivirus programs and installation.

### 3.3 Our pages that the wiki lacks

21 pages: our own words (`ENUM`, `_ENUMNAME$`, `_ENUMVALID`, `$EXTENSIONS`, `$ENCODING`), QB 4.5 words that QB64pe
ignores and the wiki only lists (`FRE`, `IOCTL`, `TRON`, `SETMEM`, `FILEATTR`, `PEN`, `UEVENT`, `COM`, `ABSOLUTE`),
QB64pe words the wiki names only in its alphabetical index (`_ARCSEC`, `_SEC`, `_SECH`, `_SINH`), and QB64pe
words that appear nowhere in the cached wiki (`_FPS`, `_SCALEDWIDTH`, `_WHATISMYIP$`).

## 4. Information we don't have

### 4.1 Where our pages are as good or better

Our pages are often better where they were measured:

- They list the compile errors with their messages, which the wiki never does.
- They give the differences from QuickBASIC 4.5 and from QB64pe, each with its row in `DIVERGENCES-QB45.md` or
  `DIVERGENCES-QB64PE.md`.
- They state results the wiki leaves out:
  - `ON n GOTO` rounds `n` half to even;
  - `LOCK` and `UNLOCK` raise errors 52, 5, 75 and 70;
  - `_LASTBUTTON` gives 512 buttons for the keyboard;
  - `PRINT` prints a number with a blank on each side;
  - `_MOUSEMOVEMENTX` counts its first event from wherever the cursor was;
  - `$DEBUG` writes no IDE debugger code here.
- Every example's output is recorded from `qb64pe.exe` and compared with `qb64rust`.

### 4.2 Kinds of missing information

The pages named are the ones read side by side, unless the text says the gap was found from the signals only.

**a. Which systems a word works on.** Done by R2; moved to the archive.

**b. Handles and defaults.** Most image, font and sound words take an optional handle. The wiki states three rules
on page after page; ours rarely do:
- the handle left out means `_DEST` (or `_SOURCE` for the words that read);
- 0 means the screen;
- a handle of no image raises error 258.

Pages lacking them include `_RED`, `_GREEN`, `_BLUE`, `_ALPHA`, `_CLEARCOLOR`, `_COPYPALETTE`, `_DEFAULTCOLOR`,
`_DEST`, `_FONT`, `_FONTWIDTH`, `_PRINTSTRING`, `_UPRINTSTRING` and `_BLEND`. One section of
[Images](../reference/chapters/images.md) could state the rules once, and each page could link to it.

**c. Ranges, and what happens outside them.**
- `_RGB32` and `_RGBA32` take 0 to 255 and clip a value outside.
- `_HSB32` takes a hue of 0 to 360 and the rest in percent, clips too, and gives an opaque color. Its result goes
  back through `_HUE32`, `_SATURATION32` and `_BRIGHTNESS32` exactly.
- `PALETTE` takes values whose range depends on the mode: 0 to 63 per part in modes 11 to 13, other ranges in
  modes 0, 1, 2, 7, 8, 9 and 10.
- `PALETTE USING` keeps an entry whose element is -1.
- `COLOR`'s attributes depend on the mode: blinking colors 16 to 31 in `SCREEN 0`, only three in `SCREEN 10`.
- `LOCATE`'s rows and columns depend on the mode, and its cursor shape takes scan lines 0 to 31.

**d. How the screen mode changes the result.**
- `POINT` does not work in `SCREEN 0`, and gives -1 off the image.
- `_PRINTMODE` works on graphics images only.
- `_PRINTWIDTH` in `SCREEN 0` is the text's `LEN`.
- In the monochrome modes 2 and 11, `PSET` and `PRESET` draw any nonzero color as white.
- `_BLEND`, `_COPYPALETTE` and `_PALETTECOLOR` raise error 5 on an image of the wrong kind.
- A new 32-bit image starts transparent black, so `_ALPHA` of its background is 0 until `CLS`.
- `_CLEARCOLOR` works on a text image since QB64pe v4.5.0.

**e. Option words and small languages inside strings.** Done by R3; moved to the archive.

**f. Lookup tables.** The wiki gives tables a programmer looks up while writing a program; we have none of these:
- the keyboard's codes for `_KEYHIT` and `_KEYDOWN`, with the code ranges and the names of the special keys;
- `INKEY$`'s two-byte codes, for the function keys, the arrows, and Shift, Ctrl and Alt combinations;
- the scan codes of `INP(&H60)`;
- the bits of a `_MEM` block's `TYPE` (our pages give two values, 132 and 512, as examples);
- the bytes per sample of `_MEMSOUND` by sound format;
- code page 437, and the types (§3.2).

**g. Run-time errors of particular arguments.** For example:
- `_FREEIMAGE` of the screen in use raises error 5;
- `_LASTBUTTON` before `_DEVICES` raises error 5;
- `_PALETTECOLOR` with an entry out of range raises error 5;
- `_BLEND` on a palette image raises error 5;
- `CHDIR`, `MKDIR` and `RMDIR` raise errors whose numbers our page does not name (it says "QB64pe's errors").

Our pages give run-time errors where a probe measured them, so a gap here is often an error no probe has tried.

**h. Advice.** The wiki gives working advice that is not a rule of the language. Examples:
- keep 32-bit colors in an `_UNSIGNED LONG`;
- a color written to a file comes out in the byte order B, G, R, A;
- free images, since they outlive the SUB that made them;
- `_DONTBLEND` draws faster;
- `SHELL _HIDE` output can go to a file.

These help a reader, but they are not facts of the language. §6 asks whether the reference should hold them.

### 4.3 Claims that disagree

Two claims of the wiki disagree with our pages. Neither is measured yet:

- **`SOUND`'s frequency.** The wiki gives 37 to 32767, and silence from 20,000 up as in QB 4.5. Our page gives 0
  (a rest) or 20 to 32767.
- **`SOUND`'s tick.** The wiki says 1/18 of a second. Our page says 1/18.2.

A probe with `qb64pe.exe` settles both. If QB64pe and QB64Rust agree with our page, the wiki is wrong and nothing
changes here.

### 4.4 Examples

The wiki has 675 examples on the 384 paired pages, against our 328. Ours are one per page, by design: each is a
program recorded with `qb64pe.exe` and compared with `qb64rust` (`studies\49`). 58 of our pages have none. Nearly all
of those are words a test cannot run: windows, dialogs, the desktop, the printer, the network, `SHELL`, `CHAIN`,
`SLEEP`. The number of examples is not a gap to close for its own sake.

### 4.5 The pairs compared by signals only

For the 292 pairs not read side by side, the signals point at the same kinds of gap: 90 pairs have between half and
four fifths of the wiki's words, and 202 have more. Over all 384 pairs, the wiki names Linux or macOS on about 25
pages where our page does not, a default on 62, `SCREEN 0` on 20 and a 32-bit image on 31. These counts are crude:
the wiki often names a default that our page states in other words. The 90 pairs at 0.5 to 0.8 are the next ones to read, starting with
`_MAPTRIANGLE`, `_DIR$`, `$EMBED`, `_NEWIMAGE`, `_DISPLAY`, `_MEM`, `PAINT`, `_CWD$`, `WIDTH` and `DEF SEG`.

## 5. The panel

The roles: a pragmatic engineer, a QB64 engineer, a compiler/languages engineer, a Rust engineer, a test engineer,
and a **technical writer**, added because the question is about documentation.

- **Pragmatic engineer.** The two missing pages are an easy fix. The platforms are the gap that can mislead a user
  most, since a Windows-only word compiles on Linux and silently does nothing. Do those first. Lookup tables are
  next: a programmer looks up a key code far more often than a run-time error. Leave the guides, demos and advice
  to the wiki.
- **QB64 engineer.** The QB64 community's programs use `DRAW`, `INKEY$` codes, `_KEYHIT`, `_LOADIMAGE` modes and
  `OPEN COM` options heavily. A reference that leaves those out sends people back to the wiki, while F1 is to link
  to our own pages only (`DECISIONS.md` 2026-12-01). Fill §4.2 e and f first.
- **Compiler/languages engineer.** Operators need a page: precedence, the literal prefixes `&H`, `&O` and `&B`, the
  exponent letters and the type of each literal. These are rules of the language, now spread over five pages or
  missing.
- **Rust engineer.** Several tables can be generated rather than written: the key codes from libqb's keyboard
  source, the `_MEM` `TYPE` bits from the runtime's flags, code page 437 from the font tables. `reference.py render`
  already writes the error table and the constants this way, so the new tables stay true to the code.
- **Test engineer.** Every new fact needs its source, as the reference's rule says: a probe program or a line of
  libqb. The platform claims need a run on Linux, in the suites VM. The two `SOUND` claims need one probe. Do not
  take the wiki's word on any of these; §4.3 shows the wiki can be wrong.
- **Technical writer.** Keep the pages short, and put shared rules in one place: one section on handles and
  defaults, one appendix of key codes, one table of types, each linked from the pages. Do not add advice to the
  pages. A separate "how to" guide could hold it later.

**Recommendation**, with the effort counted in Claude's time:

| # | Do | Effort |
|---|---|---|
| R4 | Appendices of key codes (`_KEYHIT` and `_KEYDOWN`, `INKEY$`, scan codes), code page 437, the types, and the C types for libraries, generated by `reference.py render` where the source allows | Two or three hours |
| R5 | One section on handles and defaults (§4.2 b), linked from the image, font and sound pages | About an hour |
| R6 | An operators page: precedence, relational results, literal prefixes, exponents | About an hour |
| R7 | One probe for the two `SOUND` claims (§4.3) | Minutes |
| R8 | A column in the table of OpenGL routines on the `_GL` page: a one-line summary of what each routine does, and a link to its page in Microsoft's Windows OpenGL reference (user, 2026-12-02: "yes, add it"). The wiki's 337 routine pages hold only the syntax, a table of OpenGL's type names and that same link; our table already gives the types. The routines are the 336 of OpenGL 1.1 and `gluPerspective`. Microsoft's reference has a page for each, by the routine's name in lower case (`learn.microsoft.com/en-us/windows/win32/opengl/glbegin` and `…/gluperspective` both answered on 2026-12-02). `reference.py render` would write the link from the name. The summaries are written by hand in our own words | About an hour, most of it the 337 summaries |

R1, R2 and R3 are built; their rows and the record of what was built are in the archive.

What it costs beyond Claude's time: the user's time to read and stage several hundred lines of new pages, and one
VM run for R2. Not recommended: the guides, the demos, a glossary of BASIC terms and the wiki's advice (§4.2 h),
until the user wants the reference to teach as well as describe.

## 6. Questions for the user

1. Which of R4 to R7 should be done, and in what order? The panel's order is R1, R2, R7, R3, R4, R6, R5. R8 is
   decided (user, 2026-12-02); only its place in the order is open. R2 and R3 were asked for on 2026-12-02 and
   are built; R4 to R7 are open.
2. Should the reference hold advice and how-to material (§4.2 h), or stay a description of the language, with advice
   left for a guide written later?
3. Should a glossary of BASIC terms (§3.2) be written for readers new to BASIC?
4. Still open from 2026-12-01: keep the wiki cache and `reference.py overlap`, which checks that our pages copy no
   wiki text? This study used the cache. The panel's view is unchanged: keep both while pages are being written.

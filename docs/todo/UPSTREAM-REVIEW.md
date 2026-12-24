# Reviews of upstream's new commits

QB64pe's commits after the reference `16f629784e`, read at each merge into `main` (`AGENTS.md` working rule 7,
`DECISIONS.md` 2026-11-12). Each commit gets one result:

- **Same here:** this project already does what the commit does.
- **Wanted:** a `SOMEDAY.md` row names the commit. Taking it is a `DIVERGENCES-QB64PE.md` row, since the parity
  target stays the reference.
- **Not relevant:** the commit changes something this project does not use (QB64pe's IDE, its own compiler's
  internals, its build files and test scripts), or a platform it does not build for.

`STATUS.md` names the last commit reviewed. A review is written here while it is under way. Once each commit has
its result, the review moves whole to `docs\archived\UPSTREAM-REVIEW-completed.md`, and its wanted commits are
added to the list below.

## Wanted, not yet taken

Each row's details are in its `SOMEDAY.md` row. When a commit is taken, its row here is removed; its record is
the `DIVERGENCES-QB64PE.md` row and the commit.

| Commit | What it does | `SOMEDAY.md` row | Reviewed |
|---|---|---|---|
| `50c371e13` | Thread safety in the audio engine, libxmp-lite and QOA updated, a `_FULLSCREEN` fix (pull request 800) | D-062's row for the audio part (one line of it taken); the `_FULLSCREEN` row | 2026-11-13 |
| `acf8ade9c`, `1ad362bd0`, `c57ea8e0b`, `75915083e`, `7e4f0439a`, `021c0fdb8`, `65aaf24fb` | Window sizing and scaling by the display scale, `_SCALEDWIDTH` and `_SCALEDHEIGHT` as the framebuffer's size, fractional `_MOUSEMOVE` (pull request 786) | The display-scale row | 2026-11-13 |
| `8288757ca`, `56171415c` | `_SEAMLESS` in `CIRCLE` and `LINE` | "Deferred QB64pe features" | 2026-11-13 |
| `04993e54e` | `_FILELEN`, `_GETATTR`, `_FILEDATETIME$` | "Deferred QB64pe features" | 2026-11-13 |
| `ea33181ed`, `3f3959c21`, `8a6cafb6c`, `051344528`, `fbc9f6a3b`, `e2d9731ad`, `7d789ef1f` | A FUNCTION may return a user type or a `_MEM` (pull request 779) | "Deferred QB64pe features", the row of a FUNCTION that returns a user type | 2026-11-21 |
| `15d005032` | A whole member array as a buffer or a list of values (pull request 819) | "Deferred QB64pe features", the row of a whole member array as a buffer | 2026-11-21 |
| `429cc0577`, `b3088a135`, `c6d9c5f8a` | `DECLARE SUB` and `DECLARE FUNCTION` lines checked against the procedure, and `AS ANY` only for a BASIC procedure (pull request 825) | "Deferred QB64pe features", the row of checked `DECLARE` lines | 2026-12-06 |
| `bad634063` | FreeType 2.15.0, PSF fonts, `_UPRINTSTRING` with a built-in font maps Unicode to code page 437, the console's last mouse move (pull request 826) | "Deferred QB64pe features", the row of FreeType 2.15.0 and PSF fonts | 2026-12-06 |
| `0d1573c81` | The program's thread gets at least 8 MB of stack on POSIX, so a deep recursion on macOS no longer runs out at 2,000 to 3,000 levels (pull request 828) | "Deferred QB64pe features", the row of the stack on macOS | 2026-12-09 |
| `c20d3fdb9` | Restores DPI scaling and resizing on Windows and X11 after pull request 786 (pull request 785) | The display-scale row, taken with pull request 786 | 2026-12-09 |
| `31e2965c4` | Ctrl+Pause in a window gives Ctrl+Break again (pull request 836) | "Deferred QB64pe features", the row of Ctrl+Break | 2026-12-13 |
| `17354cdab` | `_SNDNEW` takes a signed frame count and returns 0 for 0 or less (pull request 833) | "Deferred QB64pe features", the row of `_SNDNEW` | 2026-12-13 |
| `a7efd97cb`, `700e7bdcd`, `862e04139`, `40b19023e`, `9ab57744e`, `5fb61c387`, `b1c2e5b1f`, `327808ff4`, `2891bd363`, `0bc756e68`, `cd558e732`, `c136af21e` | New versions of miniaudio, curl, stb_vorbis, stb_image, nanosvg, miniz, clip, Opal and WebP (pull request 833) | "Deferred QB64pe features", the row of the library updates | 2026-12-13 |
| `92c4b2271`, `84b0d2a1e`, `e3c782503`, `051b7be8d`, `59b991589` | More display-scale fixes: mixed-DPI window sizes, sharp bilinear scaling, `_DESKTOPWIDTH` and `_DESKTOPHEIGHT` (pull requests 834, 837, 839) | The display-scale row, taken with pull request 786 | 2026-12-13 |
| `e4a1f9f0c`, `4c40156b8` | Resizing a `$RESIZE:ON` window by hand on Linux/X11: the frame is resized when the mouse button is released, not during the drag (pull request 841) | The display-scale row, taken with pull request 786 | 2026-12-16 |
| `553653ad3`, `8938fc860`, `8c14a4972`, `11c113c61` | A window larger than the desktop and DPI changes on Windows; `_SCREENMOVE _MIDDLE` right after `SCREEN` centers the new size (pull requests 842, 845) | The display-scale row, taken with pull request 786 | 2026-12-20 |
| `3949bdf5b` | `_MOUSESHOW`: the two diagonal cursors no longer swapped, no style keeps the current cursor (pull request 844) | "Deferred QB64pe features", the row of `_MOUSESHOW` styles | 2026-12-20 |
| `4fdccfd22`, `4f5f0d5ee` | Sound files of 2 GB or more, and `_SNDLEN` and `_SNDGETPOS` as `DOUBLE` from the frame count (pull request 847) | "Deferred QB64pe features", the row of large sound files | 2026-12-20 |
| `036058ee2` | `PRINT 15 NOT 7` prints two items, as QuickBASIC does (pull request 854) | "Deferred QB64pe features", the row of `NOT` after a `PRINT` item | 2026-12-23 |

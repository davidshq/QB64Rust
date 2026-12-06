# Reviews of upstream's new commits

QB64pe's commits after the reference `16f629784e`, read at each merge into `main` (`CLAUDE.md` working rule 7,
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
| `6e5b92657` | Backgrounds 8 to 15 in `SCREEN 0` with `_BLINK OFF` | The `SCREEN 0` row | 2026-11-13 |
| `50c371e13` | Thread safety in the audio engine, libxmp-lite and QOA updated, a `_FULLSCREEN` fix (pull request 800) | D-062's row for the audio part (one line of it taken); the `_FULLSCREEN` row | 2026-11-13 |
| `acf8ade9c`, `1ad362bd0`, `c57ea8e0b`, `75915083e`, `7e4f0439a`, `021c0fdb8`, `65aaf24fb` | Window sizing and scaling by the display scale, `_SCALEDWIDTH` and `_SCALEDHEIGHT` as the framebuffer's size, fractional `_MOUSEMOVE` (pull request 786) | The display-scale row | 2026-11-13 |
| `8288757ca`, `56171415c` | `_SEAMLESS` in `CIRCLE` and `LINE` | "Deferred QB64pe features" | 2026-11-13 |
| `04993e54e` | `_FILELEN`, `_GETATTR`, `_FILEDATETIME$` | "Deferred QB64pe features" | 2026-11-13 |
| `ea33181ed`, `3f3959c21`, `8a6cafb6c`, `051344528`, `fbc9f6a3b`, `e2d9731ad`, `7d789ef1f` | A FUNCTION may return a user type or a `_MEM` (pull request 779) | "Deferred QB64pe features", the row of a FUNCTION that returns a user type | 2026-11-21 |
| `15d005032` | A whole member array as a buffer or a list of values (pull request 819) | "Deferred QB64pe features", the row of a whole member array as a buffer | 2026-11-21 |
| `429cc0577`, `b3088a135`, `c6d9c5f8a` | `DECLARE SUB` and `DECLARE FUNCTION` lines checked against the procedure, and `AS ANY` only for a BASIC procedure (pull request 825) | "Deferred QB64pe features", the row of checked `DECLARE` lines | 2026-12-06 |
| `bad634063` | FreeType 2.15.0, PSF fonts, `_UPRINTSTRING` with a built-in font maps Unicode to code page 437, the console's last mouse move (pull request 826) | "Deferred QB64pe features", the row of FreeType 2.15.0 and PSF fonts | 2026-12-06 |

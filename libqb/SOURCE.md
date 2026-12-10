# Source of `libqb/`

Commit: `16f629784e` (2026-09-30) of QB64pe (`github.com/QB64-Phoenix-Edition/QB64pe`), the reference clone's commit
(`DECISIONS.md` 2026-10-09).

`libqb/` began as QB64pe's `Makefile`, `internal/c/` (without the toolchain `internal/c/c_compiler`, which no git
tracks; the build takes it from the clone), `licenses/` and `COPYING.txt` at that commit. It is this project's code
now, edited directly (OpenSpec change `own-libqb`, `DECISIONS.md` 2026-12-09). The new compiler builds against it
with `make -C libqb`; the libqb objects it builds here are git-ignored.

To see every difference from QB64pe's files, with `../QB64pe` at that commit, run
`git diff --no-index ../QB64pe/internal/c libqb/internal/c` (and the same for `Makefile`). Each row of
`DIVERGENCES-QB64PE.md` that libqb carries names the function and file it changed; the wasm target's changes have a
`QB64Rust:` comment in the code; `UPSTREAM.md` has the fixes offered to QB64pe. The files named `qb64rust-*` are this project's own, not QB64pe's.

License: MIT for QB64pe's code (`COPYING.txt`, `licenses/license_qb64.txt`); the parts under `internal/c/parts`
keep their own licenses, listed in `licenses/`.

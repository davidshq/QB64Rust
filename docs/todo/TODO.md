# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.
- A row holds only what is still to do. When part of it is built, that part leaves the row, and what is
  worth keeping goes into the permanent document it belongs to (user, 2026-12-18).

- **Convert a `$NOPREFIX` program** (user, 2026-12-21; moved up from `someday\tools.md`). QB64pe rejects
  `$NOPREFIX` ("To convert this program, open it in the IDE"), and so do we. 148 programs of the community
  corpus stop there: 88 in `qb64-samples`, 59 in `resources` and 1 in `img2ans`. Add a converter that puts the
  underscore back on QB64pe's own names and removes the metacommand: a `qb64rust` command, with a `codeAction`
  in the language server over the same code. QB64pe's IDE converter is the reference; the `addprefix` suite of
  `run_legacy_tests.py` already runs its test case. Then check the converted programs and add the passes to
  `pass.list`.

- **A line `$EDITION:NEXT`, so that a single file can be a program of the edition `next`** (user, 2026-12-23).
  Today only `edition` in `qb64rust.toml` and `--edition next` choose it. A settings file covers every program in
  its folder, so the IDE cannot write one beside a new program that is saved among old ones. With the line, a new
  program in the IDE starts in `next`, and so in UTF-8 (`..\qb64rust-ide\openspec\changes\files-and-session`,
  design D8a). It needs a design first, as an OpenSpec change:
  - where the line may stand, and whether `$EDITION:QB64PE` exists too;
  - which wins when the line and `qb64rust.toml` or `--edition` name different editions;
  - how the file's encoding, which the edition sets, is found before the file is read, as for `'$ENCODING`;
  - that it covers the program's included files.

- **On Linux, `LINE INPUT #` loses characters from a named pipe, and a terminal gives error 70.** Both are QB64pe's own
  faults, found on 2026-12-26 while testing `libqb-without-streams`. macOS was not tested.
  - The first letter of each line read from a named pipe is lost: `one`, `two`, `three` come out as `ne`, `wo`,
    `hree`.
  - On a terminal, and so most likely a serial port, open `FOR BINARY`, the second `PUT` after a `GET` gives error 70
    ("Permission denied").

  Both come from moving in a file that has no positions (`gfs_setpos` and `gfs_lof` in `gfs.cpp`). A fix must not
  make ordinary files slower: `qb64rust-file.h` says what was measured.

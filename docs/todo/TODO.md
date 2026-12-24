# To do

How an item is built and removed:
- A larger item becomes an OpenSpec change, named in `STATUS.md` under "Next". Its row is removed when the change
  is archived.
- A small item needs no OpenSpec change (`AGENTS.md` working rule 11 says what "small" means and what a direct
  change still records). It is built directly, and its row is removed when it is built.
- A row holds only what is still to do. When part of it is built, that part leaves the row, and what is
  worth keeping goes into the permanent document it belongs to (user, 2026-12-18).

- **Make executables smaller** (user, 2026-12-18). A console program with one `PRINT` is 0.82 MB on Windows: the
  C++ library is 0.36 MB of it, libqb with the program 0.22 MB, and the C library 0.08 MB (link map, 2026-12-23).
  Decide whether to replace the C++ streams in libqb (`gfs.cpp`, `text-output.cpp`, `logging.cpp`,
  `pe_symtab.cpp`). The C++ library's locale code, 0.18 MB, is the largest single piece, and streams use it.
  `unicode.h` and `font.cpp` include `<locale>` too.

- **Convert a `$NOPREFIX` program** (user, 2026-12-21; moved up from `someday\tools.md`). QB64pe rejects
  `$NOPREFIX` ("To convert this program, open it in the IDE"), and so do we. 148 programs of the community
  corpus stop there: 88 in `qb64-samples`, 59 in `resources` and 1 in `img2ans`. Add a converter that puts the
  underscore back on QB64pe's own names and removes the metacommand: a `qb64rust` command, with a `codeAction`
  in the language server over the same code. QB64pe's IDE converter is the reference; the `addprefix` suite of
  `run_legacy_tests.py` already runs its test case. Then check the converted programs and add the passes to
  `pass.list`.

- **Stop "Out of memory" in programs with strings and numbers in conventional memory** (user, 2026-12-23). A loop
  of 40,000 rounds that calls a SUB with `SADD` of a local string, then a SUB with `VARPTR` of three local `DOUBLE`s,
  ends in "Out of memory" with strings of 5, 9 or 40 characters, not of 1 or 300. QB64pe 4.7.0 does the same. So
  does a loop that passes a `STRING * 9` variable whose `VARPTR` is taken to any SUB, 60,000 times. Cause: a freed
  string's bytes come back only when `qbs_concat_cmem` packs the strings, and only another string's allocation
  calls it. A number, a fixed-length string or a string's descriptor only compares `cmem_sp` with `qbs_cmem_sp` and
  raises the error (`alloc_dblock` and `cmem_slot` in `crates\codegen-cpp\src\cmem.rs`; `qbs_create_cmem` and
  `qbs_new_fixed_cmem` in `libqb\internal\c\libqb\src\qbs_cmem.cpp`). Pack the strings there first, and raise the
  error only if that is not enough. Pack nowhere else, so that the addresses `SADD` gives in programs that work stay
  as they are. Then accept a fixed-length string variable passed to a parameter whose address is taken: take its
  error out of `conventional_args` (`crates\sema\src\check\proc.rs`), and `verification\v61_px8` gets a `diverged\`
  output (D-124). It needs a D row of its own and an entry in `UPSTREAM.md`.

- **A line `$EDITION:NEXT`, so that a single file can be a program of the edition `next`** (user, 2026-12-23).
  Today only `edition` in `qb64rust.toml` and `--edition next` choose it. A settings file covers every program in
  its folder, so the IDE cannot write one beside a new program that is saved among old ones. With the line, a new
  program in the IDE starts in `next`, and so in UTF-8 (`..\qb64rust-ide\openspec\changes\files-and-session`,
  design D8a). It needs a design first, as an OpenSpec change:
  - where the line may stand, and whether `$EDITION:QB64PE` exists too;
  - which wins when the line and `qb64rust.toml` or `--edition` name different editions;
  - how the file's encoding, which the edition sets, is found before the file is read, as for `'$ENCODING`;
  - that it covers the program's included files.

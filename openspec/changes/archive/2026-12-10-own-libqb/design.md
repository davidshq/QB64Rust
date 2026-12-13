# Design

## Context

Motivation: `proposal.md`, "Why". The user's rulings that bound the design, all of 2026-12-09
(`DECISIONS.md`):

- libqb is no longer held byte for byte to QB64pe's commit.
- Option C: libqb becomes this project's C++ code, with the same ABI. It needs this OpenSpec change.
- A libqb refactor is tested by proving it a pure move where it can be, and moves come in batches of about
  five to ten per `just quick` (`TODO.md`, option C's item).
- The pass cache keys on the compiled libqb objects a program links, not on libqb's source files (user,
  2026-12-09, after comparing it with a key on preprocessed text). It is exact: nothing the compiler
  produces is ignored. The preprocessed-text check stays as a quick tool while working (D5).

What exists today:

- `tools\libqb\copy_libqb.py` writes `libqb\` from the reference clone `..\QB64pe` with `git cat-file`. It
  applies the 124 edit files of `tools\libqb\edits\` in name order and copies the 3 files of
  `tools\libqb\own\`. `--check` is the `libqb-copy` step of `check` (`tools\check\steps.py`).
- An edit file's `builtins:` line lets `check quick` run only the programs whose coverage records hold those
  built-ins (`libqb_builtins` and `programs_holding` in `tools\check\check.py`).
- `tools\macos\build_qb64pe.sh` builds QB64pe for the macOS recordings and applies one edit file to it,
  `d086-macos-software-renderer.edit`, through `tools\macos\apply_edits.py`, which reuses `copy_libqb.py`'s
  parser.
- `tools\repo_check\check_repo.py` skips `libqb\*` as a third-party copy, except `libqb\SOURCE.md`.
- Each program's pass-cache key takes every libqb file by content (`libqb_digest` in
  `tools\legacy_tests\run_legacy_tests.py`). Any libqb change makes every program run again. Moving the font
  arrays made `slice` run all 500 programs in 718 s, against 30 to 160 s in the 11 earlier runs that day.
  The key is looked up before the build, so a hit skips the build as well as the run.
- QB64pe's `Makefile` passes `libqb.cpp`'s object and the 38 objects of `libqb\src` to the linker directly,
  so every program links all of them; only the `parts\` libraries are archives the linker takes members from.
  No `-ffunction-sections` or `--gc-sections` is set. Each runner worker builds libqb's objects for a feature
  set once, in its own copy of `internal\c`, with its first program of that set.
- `qbx.cpp` is compiled with each program and includes libqb's headers, so a header change reaches each
  program's own object, not only libqb's.
- `libqb.cpp` has 4 calls of `libqb_log_*` or `assert`, whose `__LINE__` goes into the object.
- The toolchain's `g++.exe` is clang 23.1.2 (llvm-mingw). It accepts `-D__LINE__=0` and `-D__FILE__=...` with
  a warning, `-Wbuiltin-macro-redefined` (tried on 2026-12-09).

## Goals / Non-Goals

**Goals:**

- Remove the mechanism that holds libqb to QB64pe's bytes, keeping every reason it recorded.
- Make a refactor of libqb cheap to test when it changes no code.
- Keep the narrowing of a libqb fix to the programs of its built-ins.

**Non-Goals:**

- Changing any libqb code. The switch leaves every libqb source as it is, so no program can change.
- A pass-cache key taken from preprocessed text: the user chose the compiled-object key instead (D6).
- Linking only what a program reaches (`-ffunction-sections`, `--gc-sections`). It would make programs
  smaller, but changes what every program links; a change of its own if wanted.
- Moving `libqb\` to another path. Its path is in the driver, the VS Code extension's bundle, the Linux and
  macOS steps and many documents; moving it would gain nothing.

## Decisions

### D1. `libqb\` becomes the source in place

The files under `libqb\` stay where they are, with the content they have now, and are edited directly. The
three own files are already in `libqb\` (`qb64rust-fonts.h`, `qb64rust-utf8.h`, `qb64rust-utf8.cpp`). Removed:
`tools\libqb\copy_libqb.py`, `test_copy_libqb.py`, `edits\`, `own\`, and the `libqb-copy` step with its
`LIBQB` inputs `tools/libqb/edits/**` and `tools/libqb/own/**` in `tools\check\steps.py`.

*Alternative: keep `copy_libqb.py` and make the edit files bigger.* That is option A of the six options in
`SOMEDAY.md`, which the user set aside for C. A split of `libqb.cpp` into modules would be hundreds of edit
files, each quoting its old lines.

### D2. The reasons in the edit files move to a record or to the code

Each edit file starts with comment lines that say why it was made. Before the edit files are removed, each
is read, and its reason is kept in one of these places:

- a `DIVERGENCES-QB64PE.md` row, a `DECISIONS.md` row or an `UPSTREAM.md` entry that already says it: then
  that record is rewritten to name the libqb file and function instead of the edit file;
- otherwise a comment at the edited place in libqb, starting `QB64Rust:`, of one to three lines.

A group of edits with one reason (`atomic-thread-flags-b` to `-s`, 16 files) gets one record and no comment at
each place. Comments are removed by the preprocessor, so D5's tool proves that this step changes no code.

*Alternative: one `libqb\CHANGES.md` listing every change from QB64pe.* It would repeat the divergence rows,
and each later change would have to update it. The comment at the place is read by whoever edits that code.

### D3. `SOURCE.md` names the origin, not a file list

`libqb\SOURCE.md` keeps the commit `16f629784e`, the date, and the link to QB64pe. It says that the code is
QB64pe's under the MIT license in `COPYING.txt`, and is this project's code since this change. It says that
`git diff --no-index` against `..\QB64pe` at that commit shows every difference. The list of 124 edits and
3 own files, and the file and byte counts, go: they described the copy that `copy_libqb.py` wrote.

### D4. The macOS fix becomes a patch file

`tools\macos\d086-macos-software-renderer.patch`, a unified diff made from the edit file, applied in
`tools\macos\build_qb64pe.sh` with `git apply`. `tools\macos\apply_edits.py` is removed. The QB64pe it builds
is QB64pe's own, used to record, so it stays a patch on a QB64pe checkout. The comment in
`.github\workflows\rust.yml` names the patch.

*Alternative: keep `apply_edits.py` with its own copy of the parser.* A Python parser for one patch is more
code than `git apply`, which the macOS runner already has.

### D5. The pure-move check: `tools\libqb\same.py`

`python tools/libqb/same.py [--base <rev>]` compares libqb at `<rev>` (default `HEAD`) with the working tree.
It is a quick check while working on a refactor, run by hand in seconds; neither `check` nor the pass cache
uses it (D6 decides what runs). It says whether a step changed any code, before any build.

1. **Sources.** The translation units a build compiles: `internal\c\libqb.cpp`, each `.cpp` that
   `internal\c\libqb\build.mk` and the 10 `build.mk` files under `parts\` list, and `qbx.cpp`. The tool takes
   the list from the working tree's makefiles and from `<rev>`'s, so that a source added or removed shows as
   a difference. `qbx.cpp` includes a program's generated files (`../temp/global.txt` and others), so it is
   preprocessed with the generated files of one fixed program, `tests\corpus\slice\s01_literals.bas`'s, written once
   per run by the release build.
2. **Defines.** Each unit is preprocessed twice: with every `DEPENDENCY_*` feature the Makefile sets off, and
   with every one on. The other flags are the Makefile's `CXXFLAGS` for the host. The tool reads them from
   `make -n` of a build, so they cannot drift from the Makefile.
3. **Line numbers and file names.** `-D__LINE__=0 -D__FILE__="libqb" -Wno-builtin-macro-redefined`, and `-P`
   to drop line markers. This covers `logging.h`'s macros and `assert`. A log message's line number changes
   with a move; nothing the suites compare reads it.
4. **Base tree.** `<rev>`'s libqb is written to `target\libqb-same\base\` with `git archive`, so the base is
   preprocessed from the same folder layout.
5. **Which units.** With every feature on, a build compiles 531 units, too many to preprocess in seconds. A
   unit is preprocessed when its command differs between the trees, or when its source or a file it
   includes, directly or through other headers, is among the files `git diff` names. Includes are matched
   to files by name, so the tool may check more units than need it, never fewer. A unit in one tree only is
   reported without preprocessing. Measured on 2026-12-09: 5 s with no change, 25 s for comments in
   `common.h` and `qbs.h`, which nearly every unit includes.
6. **Result.** "same" when every text is equal. Otherwise the units that differ, with the first differing
   line of each. Exit status 0 for same, 1 for different, 2 for an error (a toolchain missing, a unit that
   does not preprocess).

Platform code: libqb.cpp has 55 conditionals on `QB64_WINDOWS`, `QB64_LINUX` or `QB64_MACOSX`, and the
host's preprocessor sees only the Windows side. With `--linux` the tool runs in WSL, in the Linux steps'
copy (`tools\linux\sync.sh`, then `run.sh`), with git reading the Windows tree. macOS is covered by its CI run on push. A move that touches only code for another
platform is therefore proven on Linux, or tested by the macOS suites.

Why the text and not the objects here: the objects need a build, and they differ when a move shifts one of the
logging calls. While working, "did this step change any code" is the question, and the text answers it
without the noise. Whether programs must run is the cache's question (D6), and there the objects answer it
exactly.

*Alternative: compare the sources with comments and blank lines removed.* It cannot see that a block moved
into a header is included at the same place.

A unit that is new, such as code moved from `libqb.cpp` into a new `.cpp`, is never "same". That move can
change the order in which static objects are set up, and what the compiler inlines, so it needs program runs.

### D6. The pass cache keys on the compiled libqb

The model is Bazel's: a step whose input bytes are unchanged is not run again, even when the sources behind
those inputs changed. Go's test cache likewise keys on the test binary, not on its sources.

Today a program's pass key is the program's half from the driver (`--print-build-inputs`: its C++, its make
flags, its resource and library files) plus `run_inputs` in `tools\legacy_tests\run_legacy_tests.py`, which
hashes every libqb file (`libqb_digest`) once per run. The new key replaces `libqb_digest` with the compiled
libqb of the program's features:

1. **The objects.** The bytes of the libqb objects and archives the program's link takes: `libqb.cpp`'s object
   for its feature set, the objects of `libqb\src`, and the `parts\` archives its features add. These are
   built with the run's toolchain if they are missing, as the program's own build would build them.
2. **What `qbx.cpp` reads.** `qbx.cpp` is compiled with each program, so its own content and that of every
   libqb header it includes for the program's features go into the key by content. The list of headers is the
   compiler's dependency list (`-MM`) for those features, taken once per feature set per run.
3. **The makefiles.** `libqb\Makefile` and the `build.mk` files by content, since they set the flags of the
   program's own compile and link.
4. The toolchain stamp and `RUNNER_PASS_VERSION`, as today. The version goes up by one, so no old entry is
   read under the new key.

Where the code lives: the driver works out the objects for the program's make flags and builds them, since it
already knows those flags and builds libqb's objects in the copy's git-ignored places
(`crates\driver\src\build.rs`, the code behind `--print-build-inputs`). It prints the hash of 1 to 3 as a
second line. The runner reads it in `build_inputs`, and `run_inputs` keeps only the toolchain and the
version.

**Cost.** A lookup now needs libqb's objects for the program's feature set. A run that finds libqb changed
builds them once per feature set, which is what its first program's build does today. When nothing in libqb
changed, the objects are already there.

Working out the half takes two runs of `make` and the compiler's `-MM`: 1.1 s per program, measured on
2026-12-09, against 0.04 s for the program's half. So the driver remembers it, in `libqb\inputs.memo`
(git-ignored), under the size and time of every libqb file, the objects' stamp, and the `make` arguments that
are not one program's own. While none of these changed, the remembered half is printed: 0.05 s per program.
Any change to a libqb file works it out again from the objects, so a comment still leaves the key as it was.
This is a memo on the driver's side, not the runner's per-run cache this design first named; it also holds
across runs.

**Measured** on the host on 2026-12-09 (task 4.2): `check slice` with a comment added at the end of
`libqb.cpp` served 388 of 500 programs from the cache, the same 388 as the run before without it, in 297.5 s
against 246.6 s. The 112 that ran are the 109 programs with an `.external` sidecar, which are never served,
and 3 others, as in both runs. The extra 51 s is libqb's objects built again for each feature set, the same
bytes as before. Under the old key the same comment ran all 500, as the font move did in 718 s.

**Determinism.** The key works only if the same sources and flags give the same object bytes, in every worker
and every run. Measured on 2026-12-09 (task 1.1), building `s01_literals.bas` against clean copies of libqb in
two folders:

- llvm-mingw's clang writes the time of the compile into each object's COFF header (bytes 4 to 7). 12 of the
  76 objects and archives differed in that field alone; the rest matched only because they were compiled in
  the same second. The archives write no time stamps of their own; `core.a` and `clipboard.a` differed only
  through their members.
- With `-mno-incremental-linker-compatible` (clang's name for Microsoft's `/Brepro`), clang writes 0 there.
  The stamp serves only the incremental mode of Microsoft's `link.exe`, which no build uses. The user chose
  it on 2026-12-09. The driver passes it on Windows to every C and C++ object, as it passes
  `-ffp-contract=off` on macOS (`WINDOWS_REPRO_FLAGS` and `toolchain_make_args` in
  `crates\driver\src\build.rs`), and `objects_stamp` names it, so objects built without it are built again.
- With the flag, all 76 objects and archives were the same bytes in both folders, and again in a third copy
  whose `libqb.cpp` had one comment line more at its end. The linked executables still differ: an executable
  holds the time of its link, and the key never takes it.
- ELF and Mach-O objects hold no such time stamp, so Linux and macOS need no flag.

**What it catches and what it does not.** A comment, a reformat, or a block moved into a header gives the same
objects, unless the move shifts the line of one of `libqb.cpp`'s 4 logging or `assert` calls (or those of the
file it touches): then the object differs, correctly, and the programs run once. A change to a header that
`qbx.cpp` includes runs the programs that include it. A change of behavior always changes an object.

`check` itself does not change for this: a libqb change still plans the program steps, and the runner serves
from the cache each program whose key is unchanged. With `--builtins` (D7) the step runs only those programs.

*Alternative: key on preprocessed text (D5's normalization).* It catches the moves that shift a logging call,
but it ignores the line numbers that really differ in the program. The user chose the exact key.

*Alternative: key on each program's executable.* Exact too, but the key is known only after the build, and
the build is most of a program's time.

### D7. `--builtins` replaces the `builtins:` line

`check quick --builtins "PRINT _PRINTSTRING"`. The names are as an edit file's `builtins:` line takes them
today, and `programs_holding` reads them the same way. Nothing checks that the names are right, as nothing
checks a `builtins:` line today. The option is written in the reply that hands the change over, so the user
sees which programs stood for it.

### D8. libqb is checked by `check_repo.py`

`libqb\*` leaves `THIRD_PARTY`. The checks of human rule 2 (private paths and names) and the control-byte
check then cover it. QB64pe's own text may fail some checks: what fails at the switch is listed in
`check_repo.py` as known findings of QB64pe's text, one line each, and new text must pass. The profanity rule
keeps text copied from elsewhere as it is (`docs\rules\writing.md` rule 19), so QB64pe's comments are not
reworded.

### D9. `utf8-screen` changes with this

`utf8-screen` is open, with 2 of 9 tasks done. Its design says every libqb change is an edit file, and D8 of
its design lists its edit files. This change rewrites those parts: its libqb changes are made in place, with
`QB64Rust:` comments where D2 asks for them. Whichever of the two changes is built second follows the other's
state; this change is meant to be built first, since it is mostly removal.

### The panel

- **Pragmatic engineer:** the switch is mostly deleting tools, and D2 is the only real work: reading 124
  headers. D6 is what makes option C pay: a refactor stops costing a full run. Do the determinism test
  first; if it fails, nothing else in D6 is worth building. Keep `same.py` small.
- **QB64 engineer:** keep the ABI exact. `qbx.cpp` and the generated C++ depend on names, `extern`s and
  struct layouts, and a refactor can break the link without breaking any one file. D6's key covers that:
  a header `qbx.cpp` includes counts by content, and a changed object makes the programs build and link.
  The key must take the objects of the program's own feature set and the `parts\` archives it links.
- **Compiler and languages engineer:** the object key is exact, and that is its strength. Keep the
  toolchain stamp in it, since another compiler version gives other bytes. For `same.py`, redefining
  `__LINE__` and `__FILE__` is a clean way to drop the noise. Its two feature sets miss a combination
  where two features interact, which libqb has few of; the cache key has no such gap.
- **Rust engineer:** the driver gains the libqb half of the key, next to `build_key` in
  `crates\driver\src\build.rs`, with tests like the existing `build_key_follows_*` ones. `crates\README.md`
  changes one sentence, where it says the copy is written by `copy_libqb.py`.
- **Test engineer:** the risk of D6 is a key that misses an input, so a changed program is served from the
  cache. Test it with the cases of the delta spec `testing/golden-corpus`: a comment in `libqb.cpp` (served),
  a constant changed (run), a header `qbx.cpp` includes (run), a feature's `parts\` archive changed (run for
  programs with that feature only). After the switch, run `verification` once in the VM, and the merge runs
  everything without the cache, as now.
- **Build engineer** (added, since D5 and D6 depend on the Makefile): taking flags and link inputs from
  make itself keeps both true to the Makefile. Archives must be written without time stamps, or the key
  changes on every build.

## Risks / Trade-offs

- [What libqb does is held only by the suites, no longer also by being QB64pe's code] → The suites stay as
  they are, and the merge runs them whole without the pass cache.
- [The compiler does not give the same bytes twice] → The determinism test comes first (D6). If it fails,
  the decision goes back to the user before D6 is built.
- [The key misses an input, so a changed program is served from the cache] → The key's tests (Test engineer
  above), and the merge, which never uses the cache.
- [A move shifts a logging call's line, so its object differs] → The programs run once; that is correct. If
  it happens often, the remedy is counted before it is chosen.
- [`--builtins` names the wrong built-ins] → The same risk as a wrong `builtins:` line today. The merge runs
  every program without the pass cache.
- [QB64pe's text fails `check_repo.py` in ways not seen before] → Known findings listed once (D8).
- [A platform-only move is proven on Windows only] → The WSL run of `same.py` (D5); macOS's CI on push.

## Migration Plan

1. D2 first, while the edit files still exist: the reasons go to records or comments. The comments are a
   change to libqb, written directly into `libqb\`, and `copy_libqb.py --check` will report those files.
   That is expected, since the tool is removed in the same task.
2. Remove the tool, the edits, the own files and the step (D1). Rewrite `SOURCE.md` (D3).
3. The macOS patch (D4), `check_repo.py` (D8), `check.py` (D7), `same.py` (D5).
4. The pass-cache key (D6), after its determinism test, which can run first of all since it needs nothing
   else.
5. Rewrite `utf8-screen`'s parts (D9).

Rollback: revert the commit. `copy_libqb.py` and the edits come back with it, and the copy they write equals
the `libqb\` of before the comments.

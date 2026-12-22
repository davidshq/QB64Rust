# Design

## Context

`compile.rs` takes the build folder from `build::build_dir(exe)`: `<exe folder>/<exe name>.qb64rust`, with the
name's odd characters replaced by `_`. The folders above it stay as they are. `make_command` gives `make` three
full paths in it (`EXE`, `QB_QBX_SRC`, `PATH_INTERNAL_TEMP`), and `build_with_make` a fourth, `-f <build>/program.mk`.
The `Makefile` uses the first three as targets, prerequisites and unquoted words of `cmd` lines.

`make` runs as `make -C <libqb>`, so the current folder of `make` and of every compiler it starts is libqb.
`OBJ_C` and `QBX_PCH` are already given relative to it, which is why libqb's own objects build under a path with
a space.

## Goals / Non-Goals

**Goals:**

- `make` sees no character of the program's folder that it, `cmd` or `sh` could misread.
- Nothing changes for a program in an ordinary folder: the same build folder, the same `make` arguments.

**Non-Goals:**

- Quoting inside QB64pe's `Makefile`. GNU make splits targets at spaces whatever the quotes.
- The toolchain's path and libqb's own path (Risks), and the path of a library file (Risks).

## Decisions

**D1. The other folder is `<libqb>\build\programs\<key>`.** `<key>` is 16 hex digits of the `Fnv128` hash of the
executable's absolute path, so two programs built at once never share one, and the same program finds its own
again. The compiler must be able to write in `libqb\build` already, for libqb's objects, so this asks for no new
writable place. Built by `build::program_dir(libqb, exe)`.

*Alternatives:*

- **Paths relative to libqb, the build folder left where it is.** A program in `Documents\my game\` still has a
  space in its relative path. Not taken.
- **`%TEMP%`.** It is under the same profile. Not taken.
- **Windows' short names (`JANEDO~1`).** They can be turned off per drive, and Linux and macOS have none. Not
  taken.
- **Every program built there.** One rule instead of two, but it moves the kept build folder of every user, and
  tools and tests read `<exe>.qb64rust`. Not taken.

**D2. The folder is chosen by a list of safe characters.** `build::make_takes(path)` is true when every character
of the build folder's path is an ASCII letter or digit or one of `. _ - ~ + @ /`, and on Windows `\` and `:` too.
On Linux and macOS `make` ends a target at a `:`, and `\` is part of a name. Anything else means the folder of D1.
The list is shorter than what built on Windows in the proposal's table. `#`, `(` and `^` worked in
one program under `cmd`; `sh`, on Linux and macOS, reads parentheses and `#` differently. A list of safe
characters also covers what was not tried. A program in such a folder builds as before, only elsewhere.

**D3. `compile.rs` chooses once libqb is found.** `-z` stops before that and keeps `build_dir(exe)`: it runs no
`make`, and its folder is the result the user asked for. Every later use, `--print-build-inputs` among them, takes
the chosen folder.

**D4. A path inside the build folder reaches `make` relative to libqb when the folder is D1's.** One helper,
`make_path(libqb, path)`, strips libqb's path and writes `/`; a path outside libqb comes back whole, as today. It
is used in `make_command` (`EXE`, `QB_QBX_SRC`, `PATH_INTERNAL_TEMP`), in `build_with_make` (`-f program.mk`, the
wasm target's `--pre-js` and `-ffile-prefix-map`), for the `-f` files `objects.mk` and `libqb-inputs.mk`, and
for `-MF` in `libqb_inputs_makefile`. `OBJ_C` and `QBX_PCH`, which strip the path by hand today, use it too.

**D5. Finished files are moved by a copy.** `build::move_file(from, to)` copies the executable, the license file
and the wasm target's `.wasm`, and removes the source. A rename fails between two drives: libqb on `C:` and the
program on `D:`. On Windows it also keeps the permissions of the folder the file came from. Measured: a program
built in `libqb\build` and renamed into a private folder could be changed by every account of the machine. A copy
that fails removes what it wrote, so that no half executable stays at the output path.

**D6. The user is told where the folder is.** `BuildError::Toolchain` already prints "build folder kept:" with the
absolute path. With `--keep-build` and D1's folder, `compile.rs` prints the same words when the build works,
unless `-q` was given: without it nobody would look inside libqb.

**D7. `build\programs` has a cleaning of its own.** `remove_unused_folders` and `purge_objects` treat every folder
in `build` as one of libqb's objects, with a lock and a stamp.

- `remove_unused_folders` skips `programs` and removes each folder in it whose own modification time is more than
  `UNUSED_FOLDER_DAYS` (30) old. It runs only when a new objects folder is made, which is seldom, so D1's choice
  runs the same step for `programs` too.
- The driver sets that time when it takes a folder (`touch_folder`), so a folder built in again counts as used.
- `purge_objects` (`-p`) removes `programs` whole, with no lock.
- `source_stamps` already skips `build`, so these folders change no key.

**D8. The build cache's version goes from 10 to 11.** The comment in `program_inputs` asks for it when
`build_with_make`'s fixed arguments change. Every program is then built once more at the next run of the suites.

**D9. The libqb half of the pass key leaves out `build\programs`.** `libqb_file` left out a program's own files
because they were outside libqb. In D1's folder they are inside it, and the half would differ from program to
program.

## Risks / Trade-offs

- [A libqb that cannot be written to, whose objects are already built, builds programs today] → A program in an
  odd folder fails there. The message names the folder that could not be written and says why the program is not
  built beside itself.
- [`-p` while such a program is being built removes its folder] → That build fails and is run again. libqb's
  objects keep their locks, so no wrong program comes out of it.
- [The toolchain under `C:\Users\Tom & Ann`] → It fails before and after this change ("is not recognized as an
  internal or external command"). A Windows profile folder is seldom called that, and a letter of the user's own
  Windows language is in its code page. `STATUS.md` gets it as a known bug in place of this one.
- [A `DECLARE LIBRARY` library file in a folder such as `a&b` or `日`] → The link still takes the file by its own
  path and fails, as before (measured on Windows; a space, `'`, `;`, `%`, `(`, `,` and `é` link). Copying the file
  into the build folder is not safe for a shared library on Linux, whose path at the link can be recorded in the
  program. `STATUS.md` has it as a known bug.
- [Linux and macOS were not measured before the change] → They take the same paths through the same functions. The
  CLI test of task 2.1 runs on both at the next merge.
- [A debug build's debug information names the C++ files relative to libqb] → The build is made with
  `-fdebug-compilation-dir=.` already. Task 2.3 sets a breakpoint in such a build.

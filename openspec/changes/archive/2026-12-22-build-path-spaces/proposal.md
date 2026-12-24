# Proposal

## Why

A program in a folder whose path has a space does not build on Windows, so a user whose profile is
`C:\Users\Jane Doe` cannot build anything in Documents or in `%TEMP%` (`STATUS.md`, known bugs, found
2026-12-21). The IDE's installer (`qb64rust-ide`, study 01, step 2) cannot go to users before this works, since
it puts its untitled programs and the user's own under that profile.

The build folder is made beside the program, and its full path is given to `make`, `cmd` and the compiler. Small
builds on Windows on 2026-12-22, with one odd character in the program's folder:

| Fails | Builds |
|---|---|
| a space, `$`, `'`, `&`, `;`, `%`, and a letter outside the Windows code page (`日` on a Western Windows) | `#`, `(`, `)`, `,`, `=`, `+`, `@`, `~`, `!`, `[`, `]`, `{`, `}`, `^`, and `é` |

## What Changes

- A program whose folder has a character outside a short safe list is built in a folder inside libqb's
  git-ignored `build` folder, and `make` is given that folder relative to libqb. No part of the program's path
  reaches `make`. The finished files are then moved beside the program, also when it is on another drive.
- A program in any other folder is built beside itself, as today.
- When such a build fails, or `--keep-build` is given, the message names the folder that was kept. Folders left
  behind are removed after 30 days without use, as unused folders of libqb's objects are, and by `-p`.
- Unchanged: `-z` still writes its C++ beside the program, since it runs no `make`.

Not in this change:

- **A `$`, a `&` or a letter outside the Windows code page in the path of the C++ toolchain or of libqb.** With
  the toolchain in such a path the build fails, before and after this change (measured 2026-12-22); libqb in such a
  path was not tried. A space in either path works: libqb's since `a487a62d`, the toolchain's as measured on
  2026-12-22. See `design.md`, Risks.
- **The same characters in the path of a `DECLARE LIBRARY` library file.** A space there is already quoted.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `compiler/pipeline`: "C++ output and build" no longer keeps every program's build folder outside libqb's copy.
  Three new requirements say that a program builds whatever its folder is called, where its build folder is, and
  when a kept one goes.

## Impact

- `crates/driver/src/build.rs` and `compile.rs`: where the build folder is, the paths given to `make`, moving the
  finished files, and the cleaning of `libqb\build`.
- `STATUS.md` loses the known bug, and `CHANGELOG.md`'s Unreleased entry on spaces is completed.
- The language reference: no page changes, since no word of the language changes.
- `qb64rust-ide`: its installer README and study §12 name this fix as needed before step 2. They are updated
  there once a release has it.

# The self-build check

`self_build.py` has qb64rust compile QB64pe's own compiler, a program of about 28,800 lines and its includes. It
then checks that the result works as the original does (spec `testing/self-build-check`):

1. qb64rust builds `source\qb64pe.bas` of the reference clone (`..\QB64pe`, 4.7.0) to an executable.
2. That executable and the clone's own `qb64pe.exe` each translate `source\qb64pe.bas` to C++ (`-z`).
3. Every file the two write must be the same, byte for byte: 2,069 files on 2026-12-24.

```
python tools\self_build\self_build.py          # the check, about a minute
python tools\self_build\self_build.py --keep   # keep the scratch folder, to look at the two sides' C++
just check self-build                          # the same as a step of check, after the build
```

It is a step of `just full` and `just merge`. It needs the clone with `qb64pe.exe` and the C++ toolchain, so it
runs on Windows only. The exit code is 0 when every file is the same, 1 when not, and 2 when a compiler or the
source is missing.

- **The clone is only read.** QB64pe writes beside itself, so each side runs in a copy of the clone, without its C++
  toolchain, in a scratch folder that is removed at the end. The path of that copy, which QB64pe writes into some
  files, is replaced by `<tree>` before the comparison.
- **The build is made as the suites make theirs**: `--edition qb64pe --fixes off --no-settings`.

**What it does not show.** It opens no window, so QB64pe's IDE is not tested. Our build of QB64pe does not go on to
build an executable. The latest QB64pe is not tested either, only the reference commit.

A failure names the first files that differ, each with its first differing line on both sides. The cause is then in
how our build of QB64pe ran, not in the C++ that qb64rust wrote for it.

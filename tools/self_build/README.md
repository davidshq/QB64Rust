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

**What it does not show.** It opens no window and builds no executable with our build of QB64pe: the IDE check
below does both. The latest QB64pe is not tested either, only the reference commit.

A failure names the first files that differ, each with its first differing line on both sides. The cause is then in
how our build of QB64pe ran, not in the C++ that qb64rust wrote for it.

## The IDE check

`ide.py` drives the IDE in our build of QB64pe with keys and mouse, on the desktop of the test VM `qb64rust-desktop`
(`tools\winvm\README.md`). Nothing shows on the host.

```
just check self-build-ide                      # the check, after the build
python tools\self_build\ide.py --record        # drive the original qb64pe.exe, and record its pictures again
```

**When to run it.** Only when something it covers has changed (user, 2026-12-24). It is in no layer, so `quick`,
`full` and `merge` never run it. `just status` lists `self-build-ide` as "to run" after a change to the check, to the
clone, or to libqb's window, keyboard, mouse, text screen, clipboard, dialogs or `SHELL` (`IDE_LIBQB` in
`tools\check\steps.py`). A change to the compiler alone does not ask for it: `self-build` covers that. After a change
to how such a built-in is called, or to `libqb.cpp`, which the list leaves out because it changes so often, name it
by hand.

**What it does**, in one session of the IDE:

1. Answers the two welcome messages of a new installation.
2. Types a program of six lines, then a wrong line, whose error must show. Undoes and deletes that line.
3. Copies the program, pastes it and undoes the paste.
4. Maximizes the window and restores it.
5. Opens the File menu with the mouse, and finds a word.
6. Saves the program through Windows' own dialog.
7. Presses F5. The IDE builds the program and starts it, and the program ends at a key.
8. Exits. The exit code must be 0.

**How it judges.** After each step the window must become, pixel for pixel, the picture recorded from the original
in `ide_shots\` (18 pictures). A step waits up to 20 s for that, so a slow machine and the blinking cursor do no harm.
The copied text, the saved file and the file the program writes are compared too. The first failure ends the run.
`target\self-build-ide\run\results\ide\` then holds `log.txt` and `failed.png`, to lay beside the recorded picture.

**Record again** when the clone moves to another QB64pe, when the steps in `ide_inside.ps1` change, or when the VM's
Mesa or screen size does. Look at the new pictures before staging them.

**What it leaves out**, and why:

- The help pages: the IDE downloads them, and the VM has no network.
- The debugger (`$DEBUG`): it opens a port, and the firewall would ask.
- A large program: `self-build` translates QB64pe's own source, though without the window.
- The picture of Windows' Save dialog, which is Windows' and not ours.

# The sandbox family's runner

`run.py` runs the programs of `tests\sandbox\`: the built-ins that act on the desktop, the clipboard or the
console (`_SCREENMOVE`, `_MOUSEMOVE`, `_SCREENCLICK`, `_SCREENPRINT`, `_NOTIFYPOPUP`, `_CLIPBOARDIMAGE`,
`_CONSOLEFONT`), which no test may run on the user's desktop, those that print (`LPRINT`, `_PRINTIMAGE`), and
the dialogs (`_MESSAGEBOX`, `_INPUTBOX$`, `_OPENFILEDIALOG$`, `_SAVEFILEDIALOG$`, `_SELECTFOLDERDIALOG$`,
`_COLORCHOOSERDIALOG`) (spec
`testing/desktop-sandbox`; OpenSpec changes `desktop-sandbox`, `windows-vm` and `sandbox-printer-dialogs`).

```
python tools/sandbox/run.py > target/scratch/<date>/sandbox.log 2>&1   # build with qb64rust --coverage, run in the VM, judge, coverage check
python tools/sandbox/run.py --record                    # build with qb64pe.exe, run, write the recordings
python tools/sandbox/run.py --glob "screen*"            # a part of the family (no coverage check)
python tools/sandbox/run.py --timeout 30                # the limit of one program, in seconds (default 20)
python tools/sandbox/run.py --where sandbox             # in Windows Sandbox instead of the test VM
python -m unittest tools/sandbox/test_run.py            # its own tests, no sandbox or VM needed
```

## Two places to run

- **The test VM, the default** (`--where vm`). A Hyper-V VM made once by `tools\winvm\create.ps1`
  (`tools\winvm\README.md`). `tools\winvm\run.ps1` restores its checkpoint, copies the run's folder in, runs
  `inside.ps1` on the VM's desktop, copies the results out and turns the VM off. **Nothing appears on the host's
  screen**, and the host's display scale is never read or changed; the VM's display is at 100%. The host can be
  used while it runs. A run of the seven takes about a minute: 47 to 84 s from the start of the VM run to its
  end, 50 s typically (2026-11-03). A run of the 23 programs with the printer and the dialogs took 298 s
  (2026-12-02). `--scale` is refused here (exit 2).
- **Windows Sandbox** (`--where sandbox`), as before the VM. **It takes the screen for about a minute.** The
  23 programs with the dialogs took 214 s (2026-12-02), the 2 print programs skipped. The
  sandbox's window opens on the host's desktop and the programs move its mouse and type into it; nothing reaches
  the host's own desktop, clipboard or console, but run it alone, after any other test run, and leave the mouse
  and keyboard alone while it runs.

Building, judging, recording and the coverage check are the same for both. Only the start, the copying and the
wait differ. In `just full` it is the last step to start, in the VM, and may run beside other steps
(`tools\check\steps.py`). On 2026-11-03 it passed 3 times in 3 while the verification step held the host's CPU at
88 to 100%, taking about 100 s in place of 50.

The rest of this file is about Windows Sandbox, except where it says the VM.

## What the host needs

Windows Sandbox, a feature of Windows 10 and 11 Pro, Enterprise and Education (not Home), with virtualization
turned on in the firmware. Turn it on in "Turn Windows features on or off" (Windows Sandbox), or from an
administrator's PowerShell:

```
Enable-WindowsOptionalFeature -Online -FeatureName Containers-DisposableClientVM
```

then restart. Without it the runner refuses to start (exit 2), naming the feature; with a sandbox already open
(one runs at a time) it refuses too and leaves that sandbox open. A recording run (`--record`) needs the primary
monitor's display scale at 100% and sets it itself for the run ("The display scale" below), refusing only when
that fails: the sandbox's desktop takes the host's, and under another scale QB64pe's `_SCREENCLICK` lands at the
scale times its place on the desktop (at 125%, a click at 100, 80 in the window read back as 166, 151); this
project's libqb fixes that (`DIVERGENCES-QB64PE.md` D-056), so a judging run goes ahead at any scale and prints
the one it ran at. The family passes at 100% and 125% (2026-10-30; at 125% `_SCREENCLICK` lands 2 pixels off
across, which its program allows); other scales are not measured, so a failure there may be the scale's. A refusal
is not a pass. No toolchain and no Python
are needed inside: the executables need only system DLLs, and the script inside is PowerShell.

## What a run does

1. Builds each program into `target\sandbox\run\bin\<name>.exe`: with a copy of `target\release\qb64rust.exe`
   (`tools\legacy_tests\compiler_copy.py`; the log's first line names its hash) and
   `--coverage --fixes off`, or under `--record` with the clone's `qb64pe.exe`, holding the clone's lock
   (`tools\legacy_tests\clone_lock.py`). A program that does not build fails. Under `--record`, a program with a
   `$STRINGS` or `$EXTENSIONS` line, which QB64pe rejects, is skipped and keeps its reviewed recording.
2. Writes `target\sandbox\run\sandbox.wsb`: that folder mapped read-write to `C:\run`, and networking, the
   clipboard, the printer, audio and video input not shared. The host's path is written there at run time only;
   nothing under `tests\` or `tools\` holds one.
3. Starts the sandbox. At logon, `inside.ps1` (copied to `C:\run`) runs the programs in order, each copied to its
   own `results\<name>\` and run there (a QB64 program makes its executable's folder the current one), with
   `QB64RUST_COVERAGE` naming `results\<name>\counts`. It writes `results\<name>\exit` (the exit code, or `timeout`
   when the program was ended at the limit), then `results\done`, then shuts the sandbox down.
4. Waits for `done` and for the virtual machine's processes (`WindowsSandboxServer.exe`, `vmmemWindowsSandbox`) to
   end, then closes the sandbox's window (`WindowsSandboxRemoteSession.exe`), which stays open after the shutdown.
   The run's limit is 120 s plus the program limit times the number of programs; past it the runner ends the
   sandbox and fails, naming the programs with results and those without. A run of the seven takes about a minute.
5. Judges each program: its `out.txt` against `tests\sandbox\<name>.out.txt` (line ends aside: a program writes
   CRLF, git keeps LF), with a unified diff on a difference, and its exit code against `<name>.exit.txt` (0 when
   there is none). A missing recording, a missing result, a timeout or a missing `out.txt` fails. Its printed
   pages are judged too ("The printer" below). `--record` writes the recordings instead (and `<name>.exit.txt`
   for an exit code other than 0, and `<name>.print.txt` for a program that printed).
6. The coverage check (design D6): each built-in that `tests\never_run.list` gives the reason `sandbox` must have run
   in a program of the family, read from the counts with `tools\coverage\builtin_runs.py`'s merge. Skipped, and
   said so, for a recording (`qb64pe.exe`'s builds count nothing) and for `--glob`. A built-in whose row in
   the list names a program that was skipped (a print program in Windows Sandbox) is not asked for; the summary
   line names it ("left out with the skipped programs").

In the test VM, steps 2 to 4 differ. No `.wsb` is written. `run.ps1 -Check` first refuses (exit 2) when the VM
cannot be used: Hyper-V not usable, no VM or no checkpoint `ready`, the VM running, or a console window of it
open. Then `run.ps1 -Folder target\sandbox\run -Limit N` restores `ready` and checks the guest's clock, its
license and its `C:\mesa`. It copies `bin\`, `list.txt`, `timeout.txt` and `inside.ps1` to the guest's
`C:\run`. It runs `inside.ps1 -Grant tester` as the administrator ("The printer" below), then
`inside.ps1 -OpenGL C:\mesa` as the test account, in its logged-on desktop session, through a
scheduled task. It waits for `results\done`, copies `results\` back and turns the VM off. `-OpenGL` puts Mesa's
software OpenGL beside each program for its run (`tools\winvm\README.md`, "OpenGL"). `inside.ps1` does not shut
the VM down: only the sandbox's command passes `-Shutdown`. `run.ps1`'s exit 1, the programs' limit passed, is
reported as in step 4, naming the programs with results and those without. If `run.ps1` itself does not end in
time, `run.py` kills it and turns the VM off with `run.ps1 -Stop`. A `run.ps1 -Check` that does not end within
60 s counts as a refusal.

In the test VM, a program that timed out runs once more, alone with the others that timed out, in a second start
of the VM. Its verdict is the second run's, and the line says "on its second run". A wrong output or exit code is
not run again. *Why:* on 2026-11-12, on a loaded host, one or two programs timed out in most runs, a different one
each time, among programs that had passed 14 runs in a row (user: "if it passes on a second run, that's fine").

The last lines of its output are `coverage: PASS|FAIL (...)` and `sandbox: N pass, M fail` (`, K skipped` when
programs were skipped); exit 0 only when every program passed or was skipped and the coverage check passed.

## The printer

Every program runs with Windows' "Microsoft Print to PDF" as its default printer (OpenSpec change
`sandbox-printer-dialogs`, design D1 to D3, which holds the measurements). What `inside.ps1` does:

- **`-Grant tester`, once, as the administrator.** It makes `C:\print\` and adds an ACE for the test account to
  the printer's security descriptor. The test account then may manage that one printer, which it needs to set
  the printer's port. It writes what it did to `results\grant`.
- **Once, as the test account.** It turns off "Let Windows manage my default printer", makes the PDF printer the
  default, and turns on its `KeepPrintedJobs`.
- **Before each program**, it empties the queue and sets the port `C:\print\scratch.pdf`.
- **After each program**, it prints each kept job again, one at a time, to a port of its own, and moves the file
  to `results\<name>\print-<k>.pdf`. libqb sends a page as one print job, at a form feed and at the end. The
  printer reads its port only when it writes the file, at the end of a job, so the jobs must go one at a time to
  get a file each. It writes the queue it saw to `print.log`, and `print.fail` when a job gives no file within 30 s.

`run.py` reduces the files to a summary, one line per page and per image: the hash of the page's content stream,
and each image's name, size and the hash of its stream as stored. The images are JPEG, and the same pixels gave
the same bytes in every print on 2026-12-01 and 2026-12-02. It compares the summary with `<name>.print.txt`.
A difference shows the diff of the summaries and keeps the PDFs in `target\sandbox\prints\qb64rust\<name>\`. A
recording keeps QB64pe's PDFs in `target\sandbox\prints\qb64pe\<name>\`. A printed file with no recording fails,
and so does a recording with no printed file.

**In Windows Sandbox there is no printer.** None is installed, and its driver is not in the sandbox's driver
store (2026-12-02). `inside.ps1` then writes `results\noprinter`, and `run.py` skips each program that has a
`<name>.print.txt`. In the test VM the same file fails those programs, since the printer is expected there.

A print program is slow in the VM, about 7 s for each job. So it has `tests\sandbox\<name>.limit.txt`, its own
limit in seconds, which `run.py` passes in `list.txt` after a tab. The run's limit grows by that limit plus 30 s
for each such program.

## Dialogs

A program that opens dialogs has `tests\sandbox\<name>.answers.txt`. `run.py` copies it, with `answer.ps1`, to
the run's `answers\` folder, and `run.ps1` copies both into the VM. `inside.ps1` starts `answer.ps1` beside the
program, in a window not shown, and it follows the file's steps, one per line:

```
window <title>     wait for a dialog (#32770) of the program's process with this title, other than the last one
set <id> <text>    put the text in the dialog's Edit control whose control id (UI Automation's AutomationId) is <id>
press <button>     press the dialog's Button of that name
```

UI Automation finds the windows and controls, searching only the windows of the program's own process. Window
messages act on them (`WM_SETTEXT`, `BM_CLICK`), since from Windows PowerShell UI Automation offers no way to
press or fill these Win32 controls (design `sandbox-printer-dialogs`, "Context", which lists each dialog's titles,
ids and buttons). Each step waits for its window or control, enabled, polling every 100 ms. Each done step goes
to `results\<name>\answers.log`. A step that cannot be done, because the program's limit passed or the program
ended first, writes `answers.fail` with the step and why, and `run.py` fails the program with it ("dialog not
answered: press Yes: …"). The next program runs as usual. `answer.ps1` takes about 3 s to start in the VM, so
a dialog program has a `<name>.limit.txt` of 30 s or more.

## The display scale

The runner reads and sets the host's display scale itself (user, 2026-10-30: "you set settings and document for
yourself how to do it in future"), so nobody has to open Settings:

- **Reading it:** `display_scale()` asks the primary monitor's effective DPI (`GetDpiForMonitor`, `MDT_EFFECTIVE_DPI`)
  on a thread made per-monitor DPI aware for the call (`SetThreadDpiAwarenessContext(-4)`), and divides by 96:
  120 is 125%. Not the registry's `AppliedDPI`, which keeps the value of the logon (it said 96 while the screen was
  at 125%), and not `GetDpiForSystem`, which a process that is not DPI aware reads as 96.
- **Setting it:** `set_display_scale(percent)` calls `SystemParametersInfoW(SPI_SETLOGICALDPIOVERRIDE, steps, NULL,
  SPIF_UPDATEINIFILE)`, `SPI_SETLOGICALDPIOVERRIDE` being `0x009F`, undocumented and what the Settings page itself
  calls: `steps` is the scale as a number of steps along Windows' list (100, 125, 150, 175, 200, 225, 250, 300, …)
  from the one it recommends for the monitor, negative below it. It takes effect at once, no logoff, and is read
  back within a few seconds. The step in effect is read from nowhere: the registry's `HKCU\Control
  Panel\Desktop\PerMonitorSettings\<monitor>\DpiValue` said 0 while -1 was in effect (2026-10-30; trusting it set
  the display to 150%). So the runner first sets step 0, which shows the recommended scale, then the target's step
  from it (`SCALES.index(target) - SCALES.index(recommended)`): two calls at most, each read back.
  Measured 2026-10-30 on this machine: 125% recommended, `-1` gave 100%, `0` gave 125% back.
- **The tests never call it:** every test of `test_run.py` that reaches `main` or `set_display_scale` stands the API
  and the reads in. On 2026-10-30 one test ran `main(["--record"])` with the read patched and the call not, and set
  the machine's display to 100%.
- **When:** a recording run sets 100% (`qb64pe.exe`'s libqb has no D-056) and `--scale N` sets N for a judging run;
  either puts the scale found back when the run ends, whatever its result, and says so (`display scale: 125% set to
  100% for the run`, `put back to 125%`). A run without `--scale` leaves the scale alone.
- **The sandbox follows the host:** its desktop takes the host's scale when it starts, so the switch must come
  before the sandbox is started, as the runner does; a sandbox already open keeps the old one.

## When it runs

On request (`just check sandbox`); in `just full` when its inputs changed since its last pass (`tests\sandbox\`,
`tools\sandbox\`, `tests\never_run.list`, the compiler, libqb: `tools\check\steps.py`); always at a merge into
`main` (`just merge`). Never in CI: the hosted
runners have no Windows Sandbox, no test VM and no desktop.

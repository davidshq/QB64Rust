# Design

## Context

See `proposal.md`, "Why". What the code shows (read on 2026-12-01):

- **Printing.** In libqb, `_PRINTIMAGE` (`sub__printimage`) asks Windows for the default printer
  (`GetDefaultPrinterA`), opens it with `CreateDCA("WINSPOOL", …)` and `StartDocA` with no output file, and
  stretches the image over the page. `LPRINT` prints into a page-sized image, and that image is sent by
  `sub__printimage` in three cases: at a form feed (`CHR$(12)`), 10 s after the last `LPRINT`, and at the
  program's end (`QB64pe\internal\c\libqb.cpp` 10737, 26187, 26261). So both reach the printer the same way,
  and one fake default printer covers both.
- **Dialogs.** libqb's dialogs are tinyfiledialogs' Windows forms (`libqb\internal\c\parts\gui\gui.cpp`,
  `tinyfiledialogs.c`): `MessageBoxW`, `GetOpenFileNameW` (open and save), `SHBrowseForFolderW`, `ChooseColorW`,
  and for `_INPUTBOX$` an in-process Win32 dialog (`displayInputBox`). Each is a window of the program's own
  process, owned by its window (`GetDialogWindow`). None starts PowerShell or another process.
- **The family's runner.** `tools\sandbox\inside.ps1` runs each program in its own `results\<name>\` folder, with
  a time limit, in the logged-on desktop session of the test VM (account `tester`, a local administrator,
  `tools\winvm\README.md`) or of Windows Sandbox. `run.py` builds, judges `out.txt` and the exit code, and runs
  the coverage check over the rows of `tests\never_run.list` with the reason `sandbox`.
- **What Microsoft documents about a printer that writes a file.** A printer whose port is a local port named by
  a file path writes each job to that file without asking ("How to Print to File without user intervention",
  Microsoft Learn). `Add-PrinterPort -Name <path>` makes such a port (`Add-PrinterPort`, Microsoft Learn). "Microsoft
  Print to PDF" asks for a file name because its port is `PORTPROMPT:` (Microsoft Q&A, "Microsoft Print to PDF").
  **Not measured:** that the test VM's Windows 11 Enterprise and Windows Sandbox have that printer installed, and
  that the trick still works there. Task 1 measures both.
- **Measured in the test VM (task 1.2, 2026-12-01, Windows 11 Enterprise Evaluation 10.0.26300).** Probe
  programs built by `qb64rust`, run by a probe script in the place of `inside.ps1`.
  - "Microsoft Print to PDF" is installed, on `PORTPROMPT:`. The XPS writer is not
    (`Printing-XPSServices-Features` is Disabled), so D1's fallback is not there.
  - The administrator's session (PowerShell Direct) can add a file-path port and point the printer at it. The test
    account, which runs the programs unelevated, can add a port, but `Set-Printer -PortName` is refused ("Access
    was denied"). Setting the default printer works for it (`SetDefaultPrinter` returned 0).
  - With the port set, `_PRINTIMAGE` and an `LPRINT` flushed at the program's end each wrote a PDF with no dialog.
    The queue was empty and the file complete 1.6 to 1.8 s after the program ended.
  - The page is 5099 pixels wide. Its image is cut into strips of 514 rows or less, each an image object with
    `/Filter /DCTDecode` (JPEG); blank strips are left out. The page's content stream, which places the strips, is
    `FlateDecode`. Two prints of the same `_PRINTIMAGE` page gave byte-identical image and content streams; the
    files differ only in `/CreationDate`. So D2's fallback holds: the hash is of each stream as stored.
  - **A form feed makes a separate print job, and the second job overwrites the first in the file.** An `LPRINT`
    program with `CHR$(12)` between "page one" and "page two" left a one-page PDF holding "page two". libqb calls
    `sub__printimage`, one `StartDocA` each, at each form feed and at the end.
  - The dialogs' UI Automation trees: each dialog is a `#32770` window of the program's process, and the program's
    own window (`GLFW30`) is disabled under it. The Win32 controls' `Name` is their text, not their label, so an
    edit field is found by its `AutomationId` (the control's id); buttons are found by name.

    | Dialog | Window title | Edit field id | Buttons |
    |---|---|---|---|
    | `_MESSAGEBOX` | the given title | none | `OK`; `Yes`, `No`; `Yes`, `No`, `Cancel` |
    | `_INPUTBOX$` | the given title | `200` (a `Static` also has id 200) | `OK`, `Cancel` |
    | `_OPENFILEDIALOG$` | the given title | `1148` (file name); `1136` is the filter's combo box | `Open`, `Cancel` |
    | `_SAVEFILEDIALOG$` | the given title | `1001` | `Save`, `Cancel` |
    | `_SELECTFOLDERDIALOG$` | `Browse For Folder` | `14148` (folder) | `OK`, `Cancel`, `Make New Folder` |
    | `_COLORCHOOSERDIALOG` | `Color` | `706`, `707`, `708` (red, green, blue); `703` to `705` hue, sat, lum | `OK`, `Cancel` |

    The message and input boxes and the color and folder dialogs were up within 4 s. The open and save dialogs
    took 5.8 to 6.9 s to appear.
  - **UI Automation finds the controls but cannot act on them.** From Windows PowerShell 5.1, the controls show
    as `Pane` with no Invoke or Value pattern ("Unsupported Pattern"). Window messages to each control's
    `NativeWindowHandle` work: `BM_CLICK` (posted) pressed No in a Yes/No box, and the program wrote `0`.
    `WM_SETTEXT` (sent) put `hello` in the input box, and after OK the program wrote `hello`.
- **Getting each print job into its own file (2026-12-02, test VM).** The printer reads its port when it writes
  the file at the end of a job, not when the job starts. Four ways were tried with the two-job `LPRINT` program:
  - Pausing the printer: the program hung until its limit at its second job. With one job it did not hang.
  - Switching the port as soon as a job shows `Printing`: both jobs went to the last port, the second over the first.
  - Holding the jobs by the printer's schedule (`Set-Printer -StartTime -UntilTime`, an hour that is not now): the
    program did not hang, but neither clearing the schedule nor a window around now released the jobs within 20 s.
  - **Keeping printed jobs works.** With `KeepPrintedJobs` on, both jobs printed to a scratch port and stayed in
    the queue as `Printed`. Each was then printed again with `Restart-PrintJob`, after the port was set to its own
    file, and waited for: `job-1` held "page one x" and `job-2` "page two". Each took 1.2 s.
  - Once an administrator adds an ACE for the test account to the printer's security descriptor (`0xF000C` on the
    printer, `GA` inherited by its jobs), the test account can set the port, the printer's options and its jobs.
  - The two-job program took about 20 s to end in the VM, and a one-job `_PRINTIMAGE` program about 7 s. So the
    print programs need a longer limit than the family's 20 s.
- **Measured in Windows Sandbox (2026-12-02, Windows 11 Enterprise 10.0.26100).** The logon command runs as
  `WDAGUtilityAccount`, elevated. **The sandbox has no printer, and none can be added**: `Get-Printer` lists none,
  the "Microsoft Print To PDF" driver is not in its driver store (`Add-PrinterDriver`: "does not exist in the
  driver store"), and `Printing-PrintToPDFServices-Features` is an unknown feature there. So the printer programs
  run in the test VM only (user, 2026-12-02: a second probe first, and the VM only if it failed). Answering by
  window messages worked there as in the VM (`0` and `hello`). The dialogs were up in 1.3 to 1.6 s.

## Goals / Non-Goals

**Goals:** the eight built-ins run and are judged by QB64pe's result, in both places the family runs; the run
stays one command; an unanswered dialog or a missing page fails with a message that names it.

**Non-Goals:** checking the text of a printed page (it is an image, compared by pixels); a printer of the host;
dialogs in another Windows language than the VM's (English); the wasm target's dialogs (D-074).

`WIDTH LPRINT` and `LPOS` come along in the printer programs, since they change or read the same page (half of
`SOMEDAY.md`'s "compiled, and no test runs them" row for `WIDTH LPRINT`).

## Decisions

### D1. "Microsoft Print to PDF" on file-path ports, each job printed again into its own file

Corrected after task 1.2: the test account cannot set a port, and a program's jobs all go to one port (Context).

- **Once per run, as the administrator.** `run.ps1` runs `inside.ps1 -Grant tester` in its PowerShell Direct
  session before it starts the programs. That makes `C:\print\` (the test account may write it) and adds an ACE
  for the test account to the printer's security descriptor (`0xF000C` on the printer, `GA` on its jobs). Then the
  test account can manage this one printer and nothing else. `C:\print\` is local, since the spooler writes there.
- **Once per run, as the test account.** `inside.ps1` turns off "Let Windows manage my default printer"
  (`HKCU\…\Windows NT\CurrentVersion\Windows\LegacyDefaultPrinterMode` = 1), makes "Microsoft Print to PDF" the
  default (`Win32_Printer`'s `SetDefaultPrinter`), and turns on `KeepPrintedJobs`.
- **Before each program**, it removes any job left in the queue and points the printer at the port
  `C:\print\scratch.pdf`.
- **After each program**, it waits until no job is spooling or printing. Then it takes the kept jobs in the order
  of their ids. For each, it sets the port to `C:\print\<name>-<k>.pdf`, prints the job again
  (`Restart-PrintJob`), waits for it, and moves the file to `results\<name>\print-<k>.pdf`. So a form feed's page
  and the page at the end each get a file.
- **Every program gets this**, so a program that prints when it should not is caught.
- **Where there is no such printer** (Windows Sandbox), `inside.ps1` writes `results\noprinter` once and skips all
  of this. `run.py` then skips each program that has a `<name>.print.txt`, saying "needs the test VM's printer". The
  coverage check of such a run leaves out the built-ins that only the skipped programs run, and names them.

Code: the functions `Grant-RunPrinter`, `Set-RunPrinter` and `Save-RunPrints` in `tools\sandbox\inside.ps1`; one
call in `tools\winvm\run.ps1`.

*Instead of:*
- **A change in libqb** that writes the page to a file: it would test our change, not the path QB64pe's build
  takes, and QB64pe's recording could not be made the same way.
- **"Generic / Text Only" on a `FILE:` port:** libqb sends a bitmap, which a text-only driver drops.
- **"Microsoft XPS Document Writer":** an XPS file is a zip, easy to read with Python's `zipfile`. But it is
  not installed in the test VM (task 1.2).
- **Holding the jobs while the program runs** (a paused printer, or the printer's schedule): a paused printer
  hangs the program at its second job, and the schedule did not release the jobs (task 1.2).
- **Running the scheduled task elevated**, so that the test account could set the port itself: the programs
  would then run elevated too, unlike the family's other programs and a user's machine.

### D2. A printed page is judged by a text summary

`run.py` reads each `print-<k>.pdf` with Python's standard library. For each page, in order, it takes the page's
content stream (which places the images) and each image it draws, with its `/Width` and `/Height`. Each stream is
hashed (SHA-256) as stored: the images are JPEG (`DCTDecode`), and two prints of the same page gave the same bytes
(task 1.2). The summary is written as lines, for example:

```
job 1 pages 1
job 1 page 1 content 9addd1c0173fbb1b
job 1 page 1 image 5099x514 30b7bb12457ba16d
```

The hashes are cut to 16 hex digits, enough to tell pages apart.

The recording is `tests\sandbox\<name>.print.txt`, made from QB64pe's build. A difference fails the program, shows
the two summaries, and keeps both PDFs under `target\sandbox\run\` for a person to look at. Code: a function
`print_summary` in `tools\sandbox\run.py`, with tests in `test_run.py` on a small PDF written by the test.

*Instead of:* committing the PDF and comparing bytes. A PDF carries its creation time, so it differs on each
run. And a binary file in the repo is hard to review.

### D3. Waiting for the pages, and a longer limit for a program that prints

After the program ends, `inside.ps1` waits until no job is spooling or printing. After each job is printed again, it
waits until the job shows `Printed` and the file's size has stayed the same for one second. Each wait is at most
30 s. A job that does not finish writes `print.fail` with its number, and `run.py` fails the program with it.

The print programs are slow in the VM: about 7 s for one job and 20 s for two (task 1.2), against the family's
limit of 20 s. So a program may have `tests\sandbox\<name>.limit.txt`, its own limit in seconds. `run.py` passes
it in `list.txt` as a second field. Code: `inside.ps1`, after `WaitForExit`; `run.py`'s `prepare`.

### D4. An answering script driven by a steps file, using UI Automation

`tools\sandbox\answer.ps1` is started by `inside.ps1` right after a program that has an answers file, with the
program's process id. It loads `UIAutomationClient` (part of .NET Framework, in Windows PowerShell 5.1) to find
the windows and controls, and acts on them by window messages, since UI Automation cannot act on these controls
(task 1.2). It follows `<name>.answers.txt`, one step per line:

```
window <title>          wait for a dialog (#32770) of the program's process with this title
set <id> <text>         put the text in the Edit control whose AutomationId (control id) is <id> (WM_SETTEXT)
press <button>          press the Button named <button> (BM_CLICK)
```

The ids are in the table under "Context". The `keys` step of the first design is dropped: the folder dialog is
answered with OK on its default and with Cancel, which need no keys.

Each step waits for its window or control, polling every 100 ms, up to the program's limit. Each finished step is
appended to `answers.log` in the program's results folder. A step that times out writes `answers.fail` with the
step's line. `run.py` then fails the program with that line, whatever its exit. The script searches only the
windows whose process id is the program's, so it can never press a button of another window.

*Instead of:*
- **SendKeys alone:** keys go to the foreground window. Earlier measurement showed only a session's first window
  gets keys until it is clicked (`desktop-sandbox`, task 1.2). A key sent blind can't say what it missed.
- **AutoHotkey or another tool:** a download into a VM with no network, and a tool to keep.
- **A hook in libqb that answers its own dialogs:** it would skip the Windows dialog, which is the part being
  tested.

### D5. What the programs print

Each program writes each returned value to `out.txt`, with a label. A path is printed with the program's own
folder (`_STARTDIR$`) replaced by `<dir>`, so the output doesn't depend on where the family runs. The programs, by
built-in, each answered in the ways shown:

| Built-in | Answers |
|---|---|
| `_MESSAGEBOX` (statement) | OK |
| `_MESSAGEBOX` (function) | `yesno`: Yes (1) and No (0); `okcancel`: Cancel (0); `yesnocancel`: No (2) |
| `_INPUTBOX$` | a typed value; the default kept; Cancel; an empty default, which makes it a password box |
| `_OPENFILEDIALOG$` | a file the program made, picked by name; with a filter; two files with multiple selection (`\|` between them); Cancel |
| `_SAVEFILEDIALOG$` | a new name typed; Cancel |
| `_SELECTFOLDERDIALOG$` | OK on the default folder; Cancel |
| `_COLORCHOOSERDIALOG` | OK on the default; red, green and blue typed; Cancel |
| `LPRINT`, `WIDTH LPRINT`, `LPOS` | items, zones, `TAB`, `USING`, a narrower width; a form feed that starts a second page |
| `_PRINTIMAGE` | a small image of known pixels |

The values in brackets are what libqb's comment says it returns (`libqb\internal\c\parts\gui\gui.cpp` 147: 1 for
OK or Yes, 0 for Cancel or No, 2 for No in `yesnocancel`). The recording, not this table, is what judges.

### D6. The eight rows of `tests\never_run.list` become `sandbox`

Each row keeps a note naming its program. The reasons `printer` and `person` stay in the list of reasons
(`NEVER_RUN_REASONS` in `crates\driver\tests\it\inputs.rs`), unused, for a later built-in. The coverage check of
`run.py` then requires each of them to run in the family, with no new code.

### D7. Recorded in the test VM

The recordings come from QB64pe's builds run in the test VM, where the family runs by default. The dialog programs
are run once in Windows Sandbox before the change is done; the printer programs cannot run there (D1). A
difference between the two places (a dialog's layout) is written in `tests\sandbox\README.md`, as it is for
`window_display_scale` now.

## Risks / Trade-offs

- [The PDF printer is missing] → In Windows Sandbox it is (task 1.2): the printer programs are skipped there and
  said so (D1). A VM made again without it would show the same skip, and its run would fail the coverage check.
- [Printing a kept job again gives other bytes than the first print] → Both prints go through the same driver;
  the recording is made the same way, so it compares like with like.
- [A dialog's controls are named differently on another Windows build] → The steps name what the VM shows,
  measured in task 1. A failing step names itself, so a rename shows up as one clear failure.
- [UI Automation finds a window before it can take input] → Each `set` and `press` waits for its control to be
  enabled. A timed-out program runs once more in the VM, as now.
- [A page's pixels differ between the VM and Windows Sandbox, by the driver's version] → D7: recorded in one, the
  difference written down.
- [A dialog left open holds the program] → The program is ended at its limit, as now; `answers.fail` says which
  step was missing.

## Migration Plan

None: a test family grows. If the printer half is dropped, its rows stay `printer` in `tests\never_run.list`.

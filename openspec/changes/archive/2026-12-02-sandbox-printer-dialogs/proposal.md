# Proposal: run the printer and dialog built-ins in the sandbox family

## Why

Eight built-ins are compiled but never run by any test. Two print a page: `LPRINT` and `_PRINTIMAGE`. Six open a
dialog and wait for an answer: `_MESSAGEBOX` (statement and function), `_INPUTBOX$`, `_OPENFILEDIALOG$`,
`_SAVEFILEDIALOG$`, `_SELECTFOLDERDIALOG$` and `_COLORCHOOSERDIALOG`. The call-site check shows that each call
equals QB64pe's, but not what the call does. The sandbox family already runs seven desktop built-ins in a throwaway
test VM, so the place to run these exists. What is missing is a printer that writes a file and something that
answers a dialog (user, 2026-12-01: "can't we have these run in the VM? and with a fake printer?").

## What Changes

- **A printer that writes a file.** Before each program, `tools\sandbox\inside.ps1` points Windows' built-in
  "Microsoft Print to PDF" at a local port named by a file path in the program's results folder. It also makes
  that printer the default. A page printed by `LPRINT` or `_PRINTIMAGE` then lands in that file with no dialog.
  The runner reduces the PDF to a short text summary: the page count, and each page's image size and pixel hash.
  It compares the summary with QB64pe's recording.
- **An answering script for dialogs.** A new `tools\sandbox\answer.ps1` runs beside a program that has a
  `tests\sandbox\<name>.answers.txt`. It follows the file's steps: wait for a window of the program's process, set
  a field, press a button. It uses Windows' UI Automation, which ships with Windows PowerShell 5.1. The program
  writes what the dialog returned to its `out.txt`, as the family's programs already do.
- **New programs in `tests\sandbox\`**, each recorded from QB64pe's build: two or three for the printer, and one
  or more for each dialog. Each dialog is answered both ways where it has two: OK and Cancel, Yes and No, a typed
  value and the default.
- **The eight rows of `tests\never_run.list` take the reason `sandbox`.** After this change no built-in is left
  that no test runs anywhere.
- **The two unchecked points are measured first**, in one run in the test VM and one in Windows Sandbox. Is
  "Microsoft Print to PDF" installed there? Does a file-path port print with no dialog? If either fails, the
  printer half stops and is put to the user. The dialog half goes ahead on its own.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `testing/desktop-sandbox`: the family gains the printer and the dialogs. Its programs may have a printed page
  and an answers file. The runner judges the page's summary and fails a program whose dialog was not answered.
- `language/images`: `_PRINTIMAGE` moves from "run by no test" to "runs only in the sandbox family".
- `language/console-and-window`: "No test opens a dialog" becomes "the dialogs run only in the sandbox family,
  each answered by a script".
- `language/builtin-statements`: `LPRINT` gains a scenario: a page printed in the sandbox family matches QB64pe's.

## Impact

- **Code:** `tools\sandbox\inside.ps1` (the printer port before each program, the answering script beside it, and
  the wait for the print queue), `tools\sandbox\answer.ps1` (new), `tools\sandbox\run.py` (copying the answers
  files, the PDF summary, judging it), `tools\sandbox\test_run.py`, and `tools\winvm\run.ps1` if it must copy more
  files in. No compiler or runtime code changes.
- **Tests:** new programs and recordings in `tests\sandbox\`; eight rows of `tests\never_run.list`.
- **Documents:** `tests\sandbox\README.md`, `tools\sandbox\README.md`, the language reference pages of the eight
  built-ins (`lprint.md`, `_printimage.md`, `_messagebox.md`, `_inputbox-str.md`, `_openfiledialog-str.md`,
  `_colorchooserdialog.md`; `_SAVEFILEDIALOG$` and `_SELECTFOLDERDIALOG$` have no page yet), and two `SOMEDAY.md` rows
  removed (the `printer` and `person` rows of `tests\never_run.list` in the sandbox).
- **Machine time:** about 10 to 20 more programs in the family. That adds roughly 30 to 60 s to a run, which
  happens on request, in `just full` when its inputs change, and at each merge into `main`. Never in CI.
- **No new dependency:** the PDF summary uses Python's standard library (`zlib`, `hashlib`) if the PDF's image
  streams are Flate-compressed. Whether they are is measured in the first task. Another encoding is put to the
  user before any library is added.

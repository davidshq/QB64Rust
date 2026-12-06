# Tasks

Standing rules: CLAUDE.md. What this change does differently: the printer half stops and is put to the user if
task 1.2 finds no printer that writes a file without a dialog (design D1). Windows Sandbox takes the host's screen
for about a minute, so each run there (1.2 and 4.2) is said beforehand and started when the user agrees.

## 1. What the VM and the sandbox give (measured before anything is built)

- [x] 1.1 `DECISIONS.md`: a row for running the printer and dialog built-ins in the sandbox family, with a file-path
  port on "Microsoft Print to PDF" and an answering script using UI Automation (design D1, D4), naming
  `openspec\changes\sandbox-printer-dialogs\design.md`. Verify: the row is there.
- [x] 1.2 Probe, with scratch files under `target\scratch\2026-12-01\sandbox-probe\`, once in the test VM and once in Windows Sandbox:
  is "Microsoft Print to PDF" installed (`Get-Printer`); does a file-path port with that printer as the default
  print `_PRINTIMAGE` and an `LPRINT` at the program's end with no dialog; which `/Filter` its image streams use;
  is the decoded image the same in two prints of the same page; and the UI Automation names (window titles, edit
  fields, buttons) of each of the six dialogs, from a dump of each dialog's tree. Verify: each answer is written
  in `design.md` under "Context", D1 to D5 are corrected where a measurement differs, and if the printer fails,
  the user is asked before group 2 starts.

## 2. The printer

- [x] 2.1 `tools\sandbox\inside.ps1`: `Grant-RunPrinter` (its `-Grant` mode, called once by `tools\winvm\run.ps1`
  in the administrator's session), `Set-RunPrinter` before each program, `Save-RunPrints` after it, and
  `results\noprinter` where there is no PDF printer (design D1, D3). Verify: run in the VM by hand with the 1.2
  probe programs; the two-job program leaves `print-1.pdf` and `print-2.pdf` holding its two pages, and a program
  that prints nothing leaves no file.
- [x] 2.2 `tools\sandbox\run.py`: `print_summary`, the judge of `<name>.print.txt`, `--record` writing it, keeping
  the PDFs on a difference, `print.fail`, `<name>.limit.txt` passed in `list.txt`, and in Windows Sandbox the skip
  of the print programs and the coverage check leaving their built-ins out (design D1 to D3). Verify: new tests in
  `tools\sandbox\test_run.py` pass (`python -m unittest tools/sandbox/test_run.py`): a summary of a PDF written by
  the test; a difference; a page with no recording; a recording with no page; the skip without a printer.
- [x] 2.3 Programs `tests\sandbox\lprint_page.bas` and `printimage_page.bas` (design D5), recorded from QB64pe's
  builds in the VM (`run.py --record --glob "*_page"`). Verify: each recording is read against what its program
  means to show (the page count of the form feed, the image's size), and `run.py --glob "*_page"` passes with
  `qb64rust`'s builds.
- [x] 2.4 `tests\never_run.list`: `LPRINT` and `_PRINTIMAGE` become `sandbox`, each naming its program (design D6).
  Language reference: `docs\reference\entries\lprint.md` and `_printimage.md` say they run in the sandbox family;
  `reference.py render` and `reference.py --check`. `tests\sandbox\README.md` and `tools\sandbox\README.md`:
  rows for the two programs, the printer and the summary. Verify: `cargo test -p qb64rust-driver --test it inputs`
  passes, and `--check` passes.

## 3. The dialogs

- [x] 3.1 `tools\sandbox\answer.ps1` with the three steps (design D4), started by `inside.ps1` beside a program that
  has `<name>.answers.txt`; `run.py` copies the answers files in and fails a program whose `answers.fail` exists,
  naming the step; `tools\winvm\run.ps1` copies the answers files to the VM if it does not already copy the whole
  folder. Verify: new tests in `test_run.py` pass (the failed step named, a run with no answers file unchanged);
  and in the VM by hand, a probe whose answers file presses a button that is not there fails naming
  `press <button>`, and the next program still runs.
- [x] 3.2 Programs and answers files for `_MESSAGEBOX` (statement and function), `_INPUTBOX$`, `_OPENFILEDIALOG$`,
  `_SAVEFILEDIALOG$`, `_SELECTFOLDERDIALOG$` and `_COLORCHOOSERDIALOG`, each answered the ways in design D5,
  paths printed with `<dir>`, recorded from QB64pe's builds in the VM. Verify: each recording is read against
  its answers (Cancel gives an empty string or 0), and `run.py` passes with `qb64rust`'s builds.
- [x] 3.3 `tests\never_run.list`: the six dialog rows become `sandbox`, each naming its program. Language reference:
  `_messagebox.md`, `_inputbox-str.md`, `_openfiledialog-str.md` and `_colorchooserdialog.md` drop "No test opens
  a dialog yet" (`_SAVEFILEDIALOG$` and `_SELECTFOLDERDIALOG$` already have their page, `_openfiledialog-str.md`,
  so no skeleton is made); `render`
  and `--check`. `tests\sandbox\README.md` and `tools\sandbox\README.md`: rows for the programs, the answers file
  and its steps. Verify: `cargo test -p qb64rust-driver --test it inputs` and `--check` pass.

## 4. The whole family

- [x] 4.1 `python tools\sandbox\run.py` in the VM, the whole family with the coverage check. Verify: every program
  passes and `coverage: PASS`, with all fifteen `sandbox` rows run.
- [x] 4.2 The whole family once in Windows Sandbox (`run.py --where sandbox`; about a minute of the host's screen,
  said to the user first). Verify: the dialog programs pass, the print programs are skipped saying so, and the
  coverage check names only `LPRINT` and `_PRINTIMAGE` as left out; each other difference from the VM is written
  in `tests\sandbox\README.md` (design D7).
- [x] 4.3 `SOMEDAY.md`: remove the two rows "The `printer` rows … in the sandbox" and "The `person` rows … in the
  sandbox", and the `WIDTH LPRINT` part of the "compiled, and no test runs them" row. `STATUS.md` "Next" updated.
  `just quick` in the background. Verify: `just quick` passes, or what stood is said with its reason.

## Workflow follow-up

- Archive the change after the user has staged and committed it, syncing the four delta specs.

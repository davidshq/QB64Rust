# Spec Delta

## MODIFIED Requirements

### Requirement: The sandbox family
`tests\sandbox\` SHALL hold one or more programs for each built-in that `tests\never_run.list` gives the reason
`sandbox`. A program SHALL write, to the file `out.txt` in its own folder (not to standard output: design D2), the
effect of the call read back by the program itself where the built-in has one that can be read, and otherwise that
the call raised no error and the program went on. A dialog's effect is the value it returned. A printed page is
judged by the runner, not read back by the program.

#### Scenario: A built-in with an effect to read back
- **WHEN** the program for `_SCREENMOVE` moves its window to 100, 120
- **THEN** its output holds the values of `_SCREENX` and `_SCREENY` read after the move

#### Scenario: A built-in with nothing to read back
- **WHEN** the program for `_NOTIFYPOPUP` shows a notification
- **THEN** its output holds `ERR` after the call and a line printed after it

#### Scenario: A dialog's answer
- **WHEN** the program for `_MESSAGEBOX` shows a Yes/No box and the answering script presses No
- **THEN** its output holds the value the function returned, 0, as QB64pe's build returned

## ADDED Requirements

### Requirement: A printer that writes a file
Before each program, the runner SHALL make the machine's default printer one that writes the printed pages to
files in that program's results folder, without a dialog, one file for each print job. It SHALL wait until the
program's jobs are written before it records the program's exit, so that a page printed at the program's end is
in a file.

#### Scenario: A page printed at the end
- **WHEN** a program runs `LPRINT "abc"` and ends
- **THEN** the program's results folder holds a file with one printed page

#### Scenario: A form feed between two pages
- **WHEN** a program runs `LPRINT "one"`, `LPRINT CHR$(12);` and `LPRINT "two"`, and ends
- **THEN** the program's results folder holds two printed files, the first with "one" and the second with "two"

#### Scenario: No page printed
- **WHEN** a program prints nothing
- **THEN** its results folder holds no printed file

### Requirement: No printer, no print programs
Where the machine has no such printer (Windows Sandbox), a program with a recorded page SHALL be skipped and said
so, and the coverage check SHALL name the built-ins it leaves out for that reason.

#### Scenario: No printer in Windows Sandbox
- **WHEN** the family runs in Windows Sandbox, which has no PDF printer
- **THEN** each program with a `<name>.print.txt` is skipped with a line saying it needs the test VM's printer,
  and the coverage check names `LPRINT` and `_PRINTIMAGE` as left out

### Requirement: Printed pages judged by their recording
The runner SHALL reduce a program's printed files to a text summary: for each job, the number of pages, and for
each page a hash of its content stream and each image's width, height and a hash of its stream as stored. It SHALL compare that summary with the program's recorded summary,
`<name>.print.txt`, as it compares `out.txt`. A printed file with no recorded summary, or a recorded summary with
no printed file, SHALL fail the program.

#### Scenario: A page that differs
- **WHEN** `qb64rust`'s build prints a page whose pixels differ from QB64pe's recording
- **THEN** the program fails, and the difference of the two summaries is shown

#### Scenario: A page not expected
- **WHEN** a program that has no `<name>.print.txt` prints a page
- **THEN** the program fails, naming the printed file

### Requirement: Dialogs answered by a script
A program of the family MAY have an answers file, `tests\sandbox\<name>.answers.txt`. The runner SHALL then start
a script beside the program that follows the file's steps in order. A step waits for a window of the program's
own process with a given title, sets a field of it, or presses one of its buttons. The script SHALL act only on
windows of the program's process.

#### Scenario: A value typed and confirmed
- **WHEN** the program for `_INPUTBOX$` opens its box and the answers file types `hello` and presses OK
- **THEN** its output holds `hello`

#### Scenario: A dialog cancelled
- **WHEN** the program for `_OPENFILEDIALOG$` opens its dialog and the answers file presses Cancel
- **THEN** its output holds an empty string

### Requirement: A dialog not answered fails
When a step of the answers file cannot be done within the program's time limit, the script SHALL write which step
failed to the program's results folder, and the program SHALL fail, naming that step. A dialog left open SHALL NOT
stop the programs after it from running.

#### Scenario: A button that is not there
- **WHEN** an answers file presses `Yes` on a box that has only OK
- **THEN** the program fails, its message naming the step `press Yes`, and the next program still runs

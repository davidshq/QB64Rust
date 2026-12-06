# testing/desktop-sandbox Specification

## Purpose

Runs the built-ins that act on the desktop, the clipboard or the console in a throwaway Windows Sandbox, so they are
tested by what they do without touching the user's desktop, and compares each result with QB64pe's.

## Requirements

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

### Requirement: Recordings from QB64pe
Each program of the family SHALL have a recording of its output from QB64pe's build of it run in the sandbox. The
runner SHALL record with `qb64pe.exe` when asked, and SHALL otherwise judge `qb64rust`'s build of each program by its
recording.

#### Scenario: Output that differs
- **WHEN** `qb64rust`'s build of a program prints a value its recording does not hold
- **THEN** the run fails, naming the program and showing the difference

#### Scenario: A program with no recording
- **WHEN** a program of the family has no recording
- **THEN** the run fails, naming the program

### Requirement: The sandbox is closed to the host
The runner SHALL start the sandbox with the clipboard, networking, the printer, and audio and video input not shared
with the host, and SHALL share with it only a folder of the run's executables and results. No path of the host
SHALL be written into the repo: the sandbox's configuration is written at run time. The test VM SHALL have no
network adapter during a run; it is online only while it is made, to activate Windows. The runner SHALL exchange
files with it only through the hypervisor: the executables in and the results out. The test VM's clipboard SHALL
NOT be shared with the host's.

#### Scenario: The clipboard program runs
- **WHEN** the program for `_CLIPBOARDIMAGE` writes an image to the clipboard in the sandbox
- **THEN** the host's clipboard holds what it held before the run

#### Scenario: The clipboard program runs in the VM
- **WHEN** the program for `_CLIPBOARDIMAGE` writes an image to the clipboard in the test VM
- **THEN** the host's clipboard holds what it held before the run

### Requirement: A run that cannot start
The runner SHALL refuse to run, with a message saying why and a nonzero exit, when Windows Sandbox is not installed
or a sandbox is already running. A refused run SHALL NOT count as a pass. In the test VM it SHALL refuse in the same
way when Hyper-V's tools cannot be used, the VM or its checkpoint does not exist, the VM is running when the run
starts, or the VM's evaluation license has expired. The message SHALL name what to do.

#### Scenario: Windows Sandbox not installed
- **WHEN** the runner is started on a machine without Windows Sandbox
- **THEN** it exits nonzero with a message naming the Windows feature to turn on, and builds nothing

#### Scenario: A sandbox already running
- **WHEN** a sandbox is open when the runner starts
- **THEN** it exits nonzero, saying a sandbox is running, and leaves that sandbox open

#### Scenario: No test VM
- **WHEN** the runner is started for the VM on a machine where the VM was never made
- **THEN** it exits nonzero, naming the script that makes it and the choice to run in Windows Sandbox instead

#### Scenario: The VM is in use
- **WHEN** the test VM is running when the runner starts
- **THEN** it exits nonzero, saying the VM is running, and leaves the VM as it is

#### Scenario: The evaluation license has expired
- **WHEN** the VM's evaluation period has ended
- **THEN** the runner exits nonzero, saying to make the VM again with the script

### Requirement: Timeouts
Each program SHALL run in the sandbox with a time limit; a program over it SHALL be ended and fail. The whole run
SHALL have a time limit on the host; past it the runner SHALL close the sandbox and fail, reporting the programs that
finished. The same limits SHALL hold in the test VM; past the run's limit the runner SHALL turn the VM off and fail
in the same way. In the test VM, the programs that timed out SHALL run once more, in a second start of the VM, and
their verdicts SHALL be the second run's, marked as such; a program with a wrong output SHALL NOT run again.

#### Scenario: A timeout in the test VM runs once more
- **WHEN** a program times out in the test VM
- **THEN** it runs once more in a second start of the VM; it passes if that run matches its recording, and its
  verdict says it passed on its second run

#### Scenario: A program that hangs
- **WHEN** a program does not end within its limit
- **THEN** it is ended, it fails as timed out, and the programs after it still run

#### Scenario: The sandbox does not shut down
- **WHEN** the sandbox has not shut down within the run's limit
- **THEN** the runner closes it and fails, naming the programs with results and those without

#### Scenario: The VM's run does not finish
- **WHEN** the run in the test VM has not finished within the run's limit
- **THEN** the runner turns the VM off and fails, naming the programs with results and those without

### Requirement: The family reaches its built-ins
The runner SHALL build `qb64rust`'s executables with `--coverage` and fail when a built-in that
`tests\never_run.list` gives the reason `sandbox` ran in no program of the family.

#### Scenario: A program that no longer calls its built-in
- **WHEN** an edit leaves the call of `_SCREENPRINT` in its program unreached
- **THEN** the run fails, naming `_SCREENPRINT` as listed for the sandbox but not run there

### Requirement: Where the family runs
The runner SHALL run the family in the test VM by default, and in Windows Sandbox when asked. Building, judging,
recording and the coverage check SHALL be the same in both. A run in the test VM SHALL put no window on the host's
screen and SHALL leave the host's display scale as it found it.

#### Scenario: A run with no choice given
- **WHEN** the runner is started without saying where to run
- **THEN** the programs run in the test VM, and the host's screen shows no window of the run

#### Scenario: A run in Windows Sandbox
- **WHEN** the runner is asked to run in Windows Sandbox
- **THEN** the programs run there as before this change, judged against the same recordings

#### Scenario: A recording run in the VM
- **WHEN** a recording run happens in the test VM
- **THEN** the host's display scale is not changed

### Requirement: The test VM is made once
A script SHALL make the test VM from a Windows 11 Enterprise evaluation ISO that the user supplies, without
showing Windows setup. When the VM is ready, the script SHALL save a checkpoint of it with its test account logged
on and idle. Making the VM SHALL write no path of the host into the repo. The script SHALL keep a copy of the
disk from before its first boot, and SHALL make the VM again from that copy without administrator rights.

#### Scenario: The VM is made again
- **WHEN** the VM has been removed and the script is run from the kept disk, from a shell without administrator
  rights
- **THEN** a VM exists with its checkpoint saved and an activated license

#### Scenario: The VM is made
- **WHEN** the script is run once, as administrator, with the ISO's path
- **THEN** a VM exists with its checkpoint saved, and nothing under the repo's tracked files names a host path

#### Scenario: The VM already exists
- **WHEN** the script is run while a VM of that name exists
- **THEN** it stops without changing that VM and says how to remove it first

### Requirement: Each run starts from the checkpoint
Every run in the test VM SHALL start from the saved checkpoint, so that no run sees files, settings or processes
left by an earlier run. After the run the VM SHALL be turned off.

#### Scenario: A program left a file behind
- **WHEN** a program of one run leaves a file in the VM
- **THEN** the next run does not find that file

#### Scenario: A run ends
- **WHEN** a run in the VM ends, passed or failed
- **THEN** the VM is off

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

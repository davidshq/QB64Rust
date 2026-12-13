## MODIFIED Requirements

### Requirement: A coverage build of libqb
The compiler SHALL take `--libqb-coverage`, on Windows. A program built with it SHALL link libqb objects, built
from `libqb\`'s own sources into a folder of their own, that count each region of libqb's code that runs, and
SHALL write those counts when it exits. The program SHALL print, read and return what it does without the
option. The objects that other builds link, and the executables the build cache keeps for them, SHALL not change.
On another platform the option SHALL stop the build with a message saying that it is Windows only.

#### Scenario: Same output
- **WHEN** `tests\corpus\slice\s01_literals.bas` is built with `--libqb-coverage` and run
- **THEN** its output equals its recorded output, and a counts file is written

#### Scenario: Ordinary builds untouched
- **WHEN** a program is built with `--libqb-coverage` and then without it
- **THEN** the second build links libqb's usual objects, with no counting, and the first build's objects are not
  rebuilt by it

#### Scenario: No second copy of the sources
- **WHEN** a program is built with `--libqb-coverage` in a checkout with no `target` folder
- **THEN** no copy of libqb's sources is made, and the counts name files under `libqb\`

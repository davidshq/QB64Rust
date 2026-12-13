## ADDED Requirements

### Requirement: The window's keyboard and mouse words in a program without a window
In a program without a window, the words that read or set the window's keyboard and mouse state SHALL answer as
a QB64pe 4.7.0 console program's do, recorded from `qb64pe.exe`. No lock key is set or toggled through the window,
the mouse pointer words do nothing, and the BIOS keyboard bytes hold no lock key.

#### Scenario: Lock keys
- **WHEN** a program with `$CONSOLE:ONLY` prints `_CAPSLOCK`, `_NUMLOCK` and `_SCROLLLOCK`, then runs
  `_CAPSLOCK _TOGGLE` and prints `_CAPSLOCK` again
- **THEN** it prints what `qb64pe.exe`'s build of it prints

#### Scenario: The BIOS keyboard bytes
- **WHEN** a program with `$CONSOLE:ONLY` runs `DEF SEG = 0` and prints `PEEK(&H417)` and `PEEK(&H497)`
- **THEN** it prints what `qb64pe.exe`'s build of it prints

#### Scenario: The mouse pointer words
- **WHEN** a program with `$CONSOLE:ONLY` runs `_MOUSEHIDE`, `_MOUSESHOW "CROSSHAIR"`, `_MOUSEMOVE 1, 1` and
  `_MOUSECURSOR 0`, and prints `_MOUSEHIDDEN`, `_MOUSEDISABLED` and `ERR` after each
- **THEN** it prints what `qb64pe.exe`'s build of it prints

#### Scenario: _UPTIME
- **WHEN** a program with `$CONSOLE:ONLY` prints whether `_UPTIME` is at least 0 and under 60, then waits half a
  second and prints whether `_UPTIME` grew by 0.4 to 2 seconds
- **THEN** it prints `-1` twice

### Requirement: The process settings of a program without a window
On Windows, a program without a window SHALL run with the timer resolution and the DPI awareness a QB64pe 4.7.0
console program runs with: a timer of 1 ms, so that a wait of 1 ms takes about 1 ms, and per-monitor DPI
awareness, so that the desktop's size is in physical pixels on a scaled display.

#### Scenario: Short waits
- **WHEN** a program with `$CONSOLE:ONLY` runs `_DELAY 0.001` 100 times on Windows and prints whether the 100
  waits took under 0.6 seconds
- **THEN** it prints `-1`, as `qb64pe.exe`'s build of it does

#### Scenario: DPI awareness
- **WHEN** a program with `$CONSOLE:ONLY` asks Windows for its thread's DPI awareness through `DECLARE LIBRARY`
  and prints it
- **THEN** it prints what `qb64pe.exe`'s build of it prints

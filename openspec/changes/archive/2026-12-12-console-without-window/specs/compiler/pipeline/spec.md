## ADDED Requirements

### Requirement: A program without a window links no window code
A program without a window (`$CONSOLE:ONLY`) SHALL link neither libqb's window emulation nor GLFW and GLAD. In
their place it SHALL link this project's console stand-ins for the window functions the rest of libqb names. A
change to the window emulation or to GLFW SHALL leave the pass key of every program without a window as it was.
Every object of libqb that both kinds of program link SHALL be one object, built the same way for both.

#### Scenario: A console program's link
- **WHEN** a program with `$CONSOLE:ONLY` and `PRINT "hi"` is built
- **THEN** its link takes no `glut-emu.o` and no `core.a`, and the executable holds no GLFW function

#### Scenario: A window program's link
- **WHEN** a program with no console metacommand and `PRINT "hi"` is built
- **THEN** its link takes `glut-emu.o` and `core.a`, as before

#### Scenario: A console program built first
- **WHEN** `mouse.cpp` has changed, a program with `$CONSOLE:ONLY` is built, and then a window program with
  `_MOUSEHIDE` and `PRINT _MOUSEHIDDEN` is built and run
- **THEN** the window program prints what it prints when it is built first, and what `qb64pe.exe`'s build of it
  prints

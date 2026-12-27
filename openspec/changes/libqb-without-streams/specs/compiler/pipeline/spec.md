# Spec Delta

## ADDED Requirements

### Requirement: A program links no C++ stream or locale code
A program built for Windows or the web SHALL hold none of the C++ standard library's stream code, locale code or
name demangler, unless C++ code of the program's own `DECLARE LIBRARY` uses them. Its output, sounds and text SHALL be
the same as with them. Its files SHALL be the same on every system.

#### Scenario: A console program
- **WHEN** a `$CONSOLE:ONLY` program with one `PRINT` is built for Windows
- **THEN** the linker's map names no part of the C++ library's streams, locales or demangler

#### Scenario: A game with sound and fonts
- **WHEN** a window program that plays a MIDI file and draws with `_UPRINTSTRING` is built for Windows
- **THEN** the linker's map names no part of the C++ library's streams, locales or demangler

#### Scenario: Files on the web and on Linux
- **WHEN** a program writes, appends to, reads, patches in the middle and reads again a file, on Linux and on the web
- **THEN** its output and the file's bytes are the same as on Windows

#### Scenario: GET and PUT in turn
- **WHEN** a program writes `0123456789` to a `BINARY` file, runs `PUT #1, 1, a$` with `AB`, reads three bytes with
  `GET #1, , b$`, and runs `PUT #1, , c$` with `xy`
- **THEN** `b$` is `234` and the file holds `AB234xy789`, on every system

#### Scenario: Text cut off inside a character
- **WHEN** `_UPRINTWIDTH` is given UTF-8 or UTF-16 text that ends inside a character
- **THEN** it gives 0 on every system, as before the change

#### Scenario: A stream used again
- **WHEN** a file of libqb other than `qb64rust-qbx.h` and `qb64rust-file.h` includes `<iostream>`, `<fstream>`,
  `<sstream>`, `<iomanip>`, `<istream>`, `<ostream>`, `<ios>`, `<locale>` or `<codecvt>`
- **THEN** `cargo test -p qb64rust-driver` fails, naming the file and the line

#### Scenario: Stream code linked by another way
- **WHEN** a change to libqb makes a console program link the C++ library's streams, locales or demangler, without one
  of those headers
- **THEN** the CLI test of the linker's map fails on Windows, naming the part of the C++ library

#### Scenario: A library of the program's own
- **WHEN** a program's `DECLARE LIBRARY` names a C++ header that writes with `std::cout` and includes no header for it
- **THEN** the program builds and runs, and the header's text is written

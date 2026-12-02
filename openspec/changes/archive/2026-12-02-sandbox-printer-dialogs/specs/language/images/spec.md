# Spec Delta

## MODIFIED Requirements

### Requirement: Image built-ins that no test runs
`_SCREENIMAGE`, `_CLIPBOARDIMAGE` (function and statement), `_PRINTIMAGE`, `_DEPTHBUFFER` and the 3-D form of
`_MAPTRIANGLE` SHALL compile to the call the old compiler writes, and SHALL link the part of libqb each needs.
The 3-D form of `_MAPTRIANGLE` is run by no test, since what it draws is OpenGL's. `_PRINTIMAGE` runs only in the
sandbox family, which prints its page to a file and compares the page with QB64pe's (`tests\sandbox\`; spec
`testing/desktop-sandbox`). `_CLIPBOARDIMAGE` runs only in the sandbox family, in the test VM, which puts an image
on the clipboard and reads it back (`tests\sandbox\clipboardimage_roundtrip`; spec `testing/desktop-sandbox`).
`_SCREENIMAGE` (the upstream tests) and `_DEPTHBUFFER` (a screen program) are run, what they read or draw not
compared.

#### Scenario: A desktop image
- **WHEN** `i = _SCREENIMAGE` is compiled
- **THEN** it compiles to the call the old compiler writes, and the program is linked with the screen-capture
  part of libqb

#### Scenario: A desktop image takes no corners or all four
- **WHEN** `i = _SCREENIMAGE(1, 2)` is compiled
- **THEN** it is an error that `_SCREENIMAGE` takes 0 or 4 arguments, as the old compiler rejects it

#### Scenario: A depth buffer on a hardware image
- **WHEN** a program makes a hardware image with `_COPYIMAGE(…, 33)` and runs `_DEPTHBUFFER ON`, `_CLEAR` and
  `OFF` on it
- **THEN** it goes on after them, and its screen is the old compiler's

#### Scenario: An image printed
- **WHEN** the sandbox family's program draws a known image and runs `_PRINTIMAGE` on it
- **THEN** the printed page's summary matches the one recorded from QB64pe's build

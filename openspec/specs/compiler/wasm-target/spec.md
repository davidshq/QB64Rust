# compiler/wasm-target Specification

## Purpose
The WebAssembly target of `qb64rust`: what a build with `--target wasm` writes, which programs it takes, what
it rejects, and whose behavior a wasm program is held to.

## Requirements

### Requirement: A wasm build
A build with `--target wasm` SHALL compile the program's C++ and libqb with the Emscripten SDK for `wasm32`. For a
`$CONSOLE:ONLY` program it SHALL write two files: `<name>.js` and `<name>.wasm`. `node <name>.js` SHALL run the
program. Its standard input, standard output, exit status, command line and files SHALL be those of the Node
process, and its current folder the folder of `<name>.js`. With no `-o` the files SHALL be in the output folder
(spec `compiler/cli`, "The output folder"), so a data file the program opens by name alone is found there: in
`[build]` `copy`, or put there by hand. A program without `$CONSOLE:ONLY` SHALL be built for a browser page ("A
window program runs in a page").

#### Scenario: Hello
- **WHEN** `qb64rust -x --target wasm hello.bas` builds a `$CONSOLE:ONLY` program that prints `Hello`, with no
  settings file
- **THEN** `build/hello.js` and `build/hello.wasm` are in the source's folder, and `node build/hello.js` prints
  `Hello` and exits with status 0

#### Scenario: A file beside the program
- **WHEN** a wasm program opens `data.txt` for input and the file is in the folder of its `.js` file
- **THEN** it reads the file's lines, whatever folder `node` was started from

#### Scenario: A copied data file
- **WHEN** the settings file beside `hello.bas` has `[build]` and `copy = ["data.txt"]`, and the program opens
  `data.txt`
- **THEN** `qb64rust -x --target wasm hello.bas` copies it to `build/data.txt`, and the program reads it there

#### Scenario: The exit status
- **WHEN** a wasm program ends with `SYSTEM 3`
- **THEN** the Node process exits with status 3

### Requirement: What the target does not have is rejected
A program that uses a word the wasm target does not have SHALL be rejected at compile time, at the word's
line, with "`<word>` is not available on the wasm target", and never built with a routine that does nothing.
The words SHALL be those of the table `WASM_UNAVAILABLE` (`crates\sema\src\target.rs`), which the
reference's chapter on the target lists: shell and network words, prebuilt libraries, `$DEBUG`, `_CLIPBOARD$`,
and in a window program `_WINDOWHANDLE`, the dialogs and `SUB _GL`.

#### Scenario: SHELL
- **WHEN** a program with `SHELL "dir"` on line 4 is compiled with `--target wasm`
- **THEN** the exit status is 1 and the error at line 4 is "`SHELL` is not available on the wasm target"

#### Scenario: The same program for the host
- **WHEN** the same program is compiled without `--target`
- **THEN** it builds as before

#### Scenario: A header-only library
- **WHEN** a program's `DECLARE LIBRARY "helper"` resolves to `helper.h` alone
- **THEN** the wasm build compiles the header with the program

#### Scenario: Checking only
- **WHEN** the program with `SHELL` is checked with `qb64rust -z --target wasm`
- **THEN** the same error is reported and the exit status is 1

#### Scenario: $DEBUG
- **WHEN** a program with `$DEBUG` on line 2 is compiled with `--target wasm`
- **THEN** the exit status is 1 and the error at line 2 is "`$DEBUG` is not available on the wasm target"

#### Scenario: _WINDOWHANDLE
- **WHEN** a window program with `h& = _WINDOWHANDLE` on line 2 is compiled with `--target wasm`
- **THEN** the exit status is 1 and the error at line 2 is "`_WINDOWHANDLE` is not available on the wasm target"

#### Scenario: SUB _GL
- **WHEN** a window program has `SUB _GL` on line 2
- **THEN** the error at line 2 is "`SUB _GL` is not available on the wasm target"

#### Scenario: A console program keeps them
- **WHEN** a `$CONSOLE:ONLY` program has `SUB _GL` and `h& = _WINDOWHANDLE`
- **THEN** it builds for Node as before: it never shows a window

### Requirement: Parts of libqb the target does not build yet
A program that uses a built-in whose part of libqb the wasm build leaves out SHALL be rejected at compile time,
at the built-in's line, with "`<word>` is not available on the wasm target yet: libqb's `<part>` part is not
built for it". The part is the built-in table's `dependency`: `DEPENDENCY_MINIAUDIO` (audio) in a
`$CONSOLE:ONLY` program, `DEPENDENCY_DEVICEINPUT` (device-input, `ON STRIG`) or `DEPENDENCY_SCREENIMAGE`
(screen-image). A page SHALL play sound through Web Audio.

#### Scenario: A new built-in of a part
- **WHEN** a built-in is added to the table with one of these dependencies
- **THEN** a wasm build rejects it without another change

#### Scenario: SOUND
- **WHEN** a `$CONSOLE:ONLY` program with `SOUND 440, 1` on line 2 is compiled with `--target wasm`
- **THEN** the exit status is 1 and the error at line 2 names `SOUND`, says "yet" and names the audio part

#### Scenario: PLAY in a window program
- **WHEN** a window program with `PLAY "C"` is compiled with `--target wasm`
- **THEN** it builds, and its page plays the note

#### Scenario: ON STRIG
- **WHEN** a program with `ON STRIG(0) GOSUB h` on line 3 is compiled with `--target wasm`
- **THEN** the error at line 3 names `ON STRIG` and the device-input part

### Requirement: A pointer is 4 bytes on this target
On the wasm target a pointer SHALL be 4 bytes, the size libqb has on `wasm32`; on Windows and Linux it SHALL stay
8. `_OFFSET` and `_UNSIGNED _OFFSET` SHALL take 4 bytes and hold 32-bit values. If the compiler and libqb
disagree about a pointer's size, the C++ build SHALL fail. The auto-included constants SHALL be those of the
`$IF 32BIT` branch of QB64pe's `beforefirstline.bi`: `_SIZE_OF_OFFSET` 4, `_OFFSET_MIN` and `_OFFSET_MAX` the
limits of `LONG` and of that type, `_UOFFSET_MIN` and `_UOFFSET_MAX` the limits of `_UNSIGNED LONG` and of that
type.

#### Scenario: LEN of an _OFFSET
- **WHEN** a `$CONSOLE:ONLY` program with `DIM p AS _OFFSET` prints `LEN(p)`, built with `--target wasm`
- **THEN** it prints ` 4 `; built for Windows or Linux it prints ` 8 `

#### Scenario: The constants of an _OFFSET
- **WHEN** a `$CONSOLE:ONLY` program prints `_SIZE_OF_OFFSET`, `_OFFSET_MAX` and `_UOFFSET_MAX`, built with
  `--target wasm`
- **THEN** it prints ` 4 `, ` 2147483647 ` and ` 4294967295 `; built for Windows or Linux it prints ` 8 `,
  ` 9223372036854775807 ` and ` 18446744073709551615 `

### Requirement: Arithmetic on an _OFFSET on this target
On the wasm target, an operator with an `_OFFSET` operand SHALL keep the result type of
`language/numeric-semantics`. It SHALL be computed in 64 bits and cut to 32 when stored in an `_OFFSET`. `HEX$`,
`OCT$` and `BIN$` of an `_OFFSET` SHALL give its 32 bits. An `_OFFSET` variable SHALL be passed by reference to
a parameter of another integer type only when that type is 32 bits wide.

#### Scenario: An unsigned _OFFSET of -1
- **WHEN** a program has `DIM u AS _UNSIGNED _OFFSET: u = -1: PRINT u; HEX$(u)`, built with `--target wasm`
- **THEN** it prints ` 4294967295 FFFFFFFF`

### Requirement: Layouts with pointers on this target
On the wasm target, a `TYPE`'s `_OFFSET` member, variable-length `STRING` member and dynamic member array slot
SHALL each take 4 bytes, also in `LEN` of a member array of `STRING` and in `_MEM` of a value. A type that owns
dynamic member arrays SHALL align them to 4 bytes. `_MEM` SHALL take 40 bytes, libqb's block on `wasm32`.
Where `language/arrays-and-types`, `language/mem-blocks` or `language/numeric-semantics` give 8 bytes for one
of these, that is the Windows and Linux number.

#### Scenario: A TYPE with an _OFFSET and a STRING
- **WHEN** a program has `TYPE t: a AS LONG: p AS _OFFSET: s AS STRING * 2: END TYPE` (as a block) and prints
  `LEN` of a value of it, built with `--target wasm`
- **THEN** it prints ` 10 `; for Windows or Linux ` 14 `

#### Scenario: _MEM
- **WHEN** a program with `DIM m AS _MEM` prints `LEN(m)`, built with `--target wasm`
- **THEN** it prints ` 40 `

#### Scenario: A block of a LONG
- **WHEN** a program has `DIM a AS LONG: m = _MEM(a): _MEMPUT m, m.OFFSET, 7 AS LONG: PRINT a; m.SIZE`, built
  with `--target wasm`
- **THEN** it prints ` 7  4 `

#### Scenario: A member array of strings
- **WHEN** a program's `TYPE` has the member `a(0 TO 1) AS STRING`, and it stores into both elements and prints
  them, built with `--target wasm`
- **THEN** it builds and prints the two strings

### Requirement: An array for an _OFFSET array parameter on this target
On the wasm target, an array passed to an array parameter of `_OFFSET` SHALL have integer elements of 4 bytes:
a `LONG` array is accepted and an `_INTEGER64` array is a compile error, the reverse of Windows and Linux.

#### Scenario: An _INTEGER64 array for an _OFFSET array parameter
- **WHEN** a program passes `q()`, of `DIM q(3) AS _INTEGER64`, to `SUB f (a() AS _OFFSET)`, checked with
  `--target wasm`
- **THEN** it is the error that the array cannot be passed to an array parameter of type `_OFFSET`; for
  Windows or Linux it builds

### Requirement: Reading and writing an _OFFSET on this target
On the wasm target, `PUT` and `GET`, `_MK$(_OFFSET, …)` and `_CV(_OFFSET, …)` SHALL write and read 4 bytes for an
`_OFFSET`. `INPUT` and `INPUT #` into one SHALL store 4 bytes. `_MEM` of an `_OFFSET` SHALL give the `TYPE` and
`ELEMENTSIZE` of a 4-byte offset.

#### Scenario: _MK$ of an _OFFSET
- **WHEN** a program prints `LEN(_MK$(_OFFSET, 5))`, built with `--target wasm`
- **THEN** it prints ` 4 `

### Requirement: The target's name in a program
On the wasm target, `$IF WASM` SHALL be true and `$IF WIN`, `$IF WINDOWS`, `$IF LINUX`, `$IF MAC` and
`$IF MACOSX` false; `$IF 32BIT` SHALL be true and `$IF 64BIT` false. `_OS$` SHALL be `[WASM][32BIT]`. On the
other targets `$IF WASM` SHALL be false.

#### Scenario: A branch for the target
- **WHEN** a program prints `wasm` inside `$IF WASM THEN` and `other` inside `$ELSE`, and is built with
  `--target wasm`
- **THEN** it prints `wasm`; built for Windows or Linux it prints `other`

#### Scenario: _OS$
- **WHEN** a wasm program prints `_OS$`
- **THEN** it prints `[WASM][32BIT]`

### Requirement: A wasm program behaves as on Linux
A wasm program SHALL give the output and exit status that QB64pe's Linux build gives for the same program,
apart from the rows of `DIVERGENCES-QB64PE.md` that name the wasm target. Where the result comes from the C
library or from `_FLOAT` arithmetic, the wasm target SHALL give a well-defined value, and the row SHALL say
which.

#### Scenario: Comma zones
- **WHEN** a wasm program prints `1, 2`
- **THEN** the items are separated as on the Linux console (D-011)

#### Scenario: A _FLOAT result
- **WHEN** a wasm program prints a `_FLOAT` value whose last digits differ from the x87 result
- **THEN** the value is the one the target's row of `DIVERGENCES-QB64PE.md` defines, and the program is on
  `known.wasm.list` with the reason `float`

### Requirement: The C++ is the same as for Linux
For a program the wasm target accepts, the C++ fragments written with `--target wasm` SHALL equal those
written on Linux, byte for byte. A difference is allowed only where a requirement of this spec names it. The
requirements on the pointer's size name one: a size, an offset, an alignment or a number of bits that comes from
a pointer's size, and the size checks that hold the pointer's size.

#### Scenario: Same fragments
- **WHEN** a `$CONSOLE:ONLY` program without `DECLARE LIBRARY` is compiled with `-z --target wasm` and with
  `-z` on Linux
- **THEN** the fragments are equal byte for byte, apart from the size checks, when the program has no
  `_OFFSET`, `_MEM`, `STRING` member or dynamic member array

#### Scenario: A program with an _OFFSET
- **WHEN** a program with `DIM p AS _OFFSET` is compiled with `-z --target wasm` and with `-z` on Linux
- **THEN** the fragments differ only in the sizes and offsets that come from the pointer's size

### Requirement: A window program runs in a page
A program without `$CONSOLE:ONLY` built with `--target wasm` SHALL be built for a browser. Without `-o` the
build SHALL write the page as `index.html` into the web folder, `web` in the output folder, with `<name>.js`
and `<name>.wasm` beside it. With `-o <file>.js` it SHALL write `<file>.html`, `<file>.js` and `<file>.wasm`.
Opening the page from a host that sends the two headers of threads
(`Cross-Origin-Opener-Policy`, `Cross-Origin-Embedder-Policy`) SHALL run the program in the page's canvas, with
the keyboard and the mouse, and show the screen its desktop build shows. A `$CONSOLE:ONLY` build SHALL remove a
`<name>.html` left beside its `.js` file.

#### Scenario: A drawing
- **WHEN** `qb64rust -x --target wasm game.bas` builds `SCREEN 12: LINE (10, 10)-(100, 50), 4, BF: SYSTEM`
- **THEN** `index.html`, `game.js` and `game.wasm` are in `build/web`, and the page, run in headless
  Chrome, ends with exit status 0 and a screen state equal to the desktop build's

#### Scenario: A named output
- **WHEN** the same program is built with `-o out/game.js`
- **THEN** `out/game.html`, `out/game.js` and `out/game.wasm` exist, and no `web` folder is written

#### Scenario: Keys
- **WHEN** a page's program waits in `INKEY$` and a key is typed over its canvas
- **THEN** `INKEY$` returns the key as on the desktop

#### Scenario: A console program afterwards
- **WHEN** `game.bas` is changed to `$CONSOLE:ONLY` and built again with `--target wasm`
- **THEN** `game.html` no longer exists

### Requirement: The canvas fits the browser window
A page SHALL show its canvas at the program's screen size when the browser window has room for it. When the
window is smaller, the page SHALL scale the canvas down to fit the window in both directions, keeping the screen's
shape. The program's screen size SHALL stay the same, and the mouse SHALL keep pointing at the same pixels.

#### Scenario: A large screen in a small window
- **WHEN** a program with a 1280 by 960 screen runs in a page in a browser window of 1000 by 700
- **THEN** the whole screen shows in the window, scaled down, with its shape kept

### Requirement: A page's files
A wasm build of a window program without `-o` SHALL write the files that `[build]` `copy` names into
`<name>.data` in the web folder, which SHALL put them in the program's folder, at their paths in the output
folder, before it starts. The page SHALL keep what the
program writes there in the browser's storage across visits; a shipped file the program changed SHALL stay
changed until the page ships another version of it.

#### Scenario: A shipped file
- **WHEN** `qb64rust.toml` has `[build]` `copy = ["data"]` and the program reads `data/hello.txt`
- **THEN** the page's program reads the file, though the web folder holds no `data` folder

#### Scenario: A file kept across visits
- **WHEN** the program appends a line to `save.txt` and the page is opened three times in one browser
- **THEN** the third run counts three lines

#### Scenario: A new version of a shipped file
- **WHEN** the program changed its shipped `data/score.txt`, and the game is built again with another
  `data/score.txt`
- **THEN** the next visit reads the new version

#### Scenario: A build with -o
- **WHEN** the same program is built with `-o out/game.js`
- **THEN** no `out/game.data` is written, as nothing of `[build]` `copy` is copied

### Requirement: The page's script
The page SHALL keep a `Module` object set before its script, adding only what it lacks. A `$CONSOLE` program's
console output SHALL go to the page's `Module.print`, and its standard input SHALL come from `Module.stdin`.

#### Scenario: A test's Module
- **WHEN** a script run before the page sets `Module.print`
- **THEN** the program's console output goes to that function

### Requirement: libqb's messages in a page
In a page, libqb's own messages (an unhandled error's "Continue?", an alert) SHALL be the page's dialogs:
`alert` for a message, `confirm` for a question, whose OK is Yes. They SHALL also go to standard error, as on the
desktop.

#### Scenario: An unhandled error
- **WHEN** a page's program runs `ERROR 5` with no handler, and the question is answered No
- **THEN** the message is on standard error and the program ends with the screen as it was

### Requirement: Full screen in a page
`_FULLSCREEN` in a page SHALL ask the browser for the full screen of the page's canvas. A request made outside a
key press or a click SHALL be granted at the next one, as the browser allows.

#### Scenario: Leaving full screen
- **WHEN** a page's program runs `_FULLSCREEN _OFF` in full screen
- **THEN** the page leaves the browser's full screen

### Requirement: Keys pressed over a page
A key the player presses while the page has the keyboard SHALL reach the program, as on the desktop. The page's
window SHALL count as focused, so `_WINDOWHASFOCUS` SHALL be true in a page.

#### Scenario: A letter and a function key
- **WHEN** a page's program waits in `INKEY$` and the player presses `a`, then F3
- **THEN** `INKEY$` returns `"a"`, then `CHR$(0) + "="`

### Requirement: Sound in a page
A browser starts a page's sound only after the player acts on the page. The page SHALL start it at a click, a
touch or a key press. Escape does not count as acting on the page, so the page SHALL try again at each key while
the sound waits.

#### Scenario: A game played with keys
- **WHEN** a page's program runs `SOUND 440, 1` before any input, in a browser that waits for the player, and
  the player then presses Escape and then F3
- **THEN** the sound still waits after Escape, and runs after F3

### Requirement: BEEP on this target
`BEEP` SHALL sound as QB64pe's does on the desktop: a 900 Hz tone for half a second, and the program SHALL wait
that half second. In a page the tone SHALL play through the browser's Web Audio; a page whose sound the browser
does not let start yet SHALL play nothing and still wait. Under Node, which has no sound, `BEEP` SHALL only wait.

#### Scenario: A line before and after
- **WHEN** a program prints a line, runs `BEEP` and prints another, in a page or under Node
- **THEN** both lines are printed, the second half a second after the first, and the program ends normally

### Requirement: Keys the browser would act on
The page SHALL keep from the browser F1 to F4, F6 to F10, the four arrows, PgUp, PgDn, Home and End, when no Ctrl,
Alt or Meta is held: the program gets them and the browser does not act on them. The page SHALL leave to the
browser F5, F11, F12, every key that types a character, and every key held with Ctrl, Alt or Meta.

#### Scenario: F3 and a letter
- **WHEN** the player presses F3 and then `a` over a page
- **THEN** the browser's own action for F3 is blocked and the one for `a` is not, and the program gets both

### Requirement: The web folder is uploaded whole
The web folder SHALL hold what a host needs and nothing else of the build: `index.html`, `<name>.js`,
`<name>.wasm`, `<name>.data` when the project has a `copy` list, `_headers` and `qb64rust-sw.js`. The build
SHALL replace each of these and remove a `<name>.data` that it no longer writes. It SHALL leave any other file
of the folder alone. A `$CONSOLE:ONLY` build SHALL write no web folder. No file the build writes there SHALL
name the folder the program was built in, or the folder of an earlier build.

#### Scenario: Beside a desktop build
- **WHEN** a project with a `copy` list is built for the desktop and then for wasm
- **THEN** `build/web` holds the six files, and no executable, saved game or copied data folder

#### Scenario: The copy list removed
- **WHEN** the `copy` list is removed from the settings file and the game is built again
- **THEN** `build/web/<name>.data` is gone

#### Scenario: A file of the user's
- **WHEN** the user put `favicon.ico` into `build/web` and the game is built again
- **THEN** `favicon.ico` is still there

#### Scenario: No build path
- **WHEN** a window program is built for wasm without `-o`
- **THEN** no file of `build/web` contains the path of the project's folder, with `/` or with `\`

#### Scenario: A script from the SDK's cache
- **WHEN** the Emscripten SDK gives the build a script it generated for an earlier build in another folder
- **THEN** each `// include:` and `// end include:` comment of `<name>.js` names a file without its folder

### Requirement: The headers file
The web folder's `_headers` SHALL ask a host that reads such a file for `Cross-Origin-Opener-Policy:
same-origin` and `Cross-Origin-Embedder-Policy: require-corp` on every path.

#### Scenario: The file's text
- **WHEN** a window program is built for wasm without `-o`
- **THEN** `_headers` is the line `/*` followed by the two headers, each indented, one per line

### Requirement: A page on a host without the headers
A page that is not cross-origin isolated SHALL register the web folder's `qb64rust-sw.js` as a service worker
and reload once. The worker SHALL add the two headers to what the page loads, so that the program then starts.
A page that is already isolated SHALL register nothing. A page built with `-o` SHALL have no such step.

#### Scenario: A host that sends no headers
- **WHEN** the web folder is served without the two headers, over HTTPS or from `127.0.0.1`
- **THEN** the page reloads once and the program runs

#### Scenario: A host that sends them
- **WHEN** the web folder is served with the two headers
- **THEN** the program runs without a reload and no service worker is registered

#### Scenario: A second visit
- **WHEN** the page of a host without the headers is opened again in the same browser
- **THEN** the program runs without a reload

### Requirement: A page that cannot start says why
When the page is not cross-origin isolated and a service worker cannot make it so, the page SHALL show a
message in place of "Loading...". The message SHALL name the two headers and say that the host must send them.
The page SHALL not reload more than once for this.

#### Scenario: Opened from the disk
- **WHEN** `index.html` is opened as a file
- **THEN** the page says that it must be opened through a web server, and names `qb64rust serve`

#### Scenario: A worker that does not help
- **WHEN** the page is still not isolated after its one reload, as inside a frame of another site that is not
  isolated
- **THEN** the page shows the message and does not reload again

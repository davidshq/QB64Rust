# compiler/platforms Specification

## Purpose

The platforms `qb64rust` builds programs for (Windows x64, Linux x64), how a build's platform is chosen, and what
follows from it: the executable's name, the C++ the old compiler writes differently per platform, and whose
behaviour a program has on each.

## Requirements

### Requirement: Supported platforms
`qb64rust` SHALL build, check, format, serve the editor and debug on Windows x64, on Linux x64 (glibc) and on
macOS arm64 (Apple silicon). A build SHALL target the platform `qb64rust` runs on, unless `--target wasm` names
the WebAssembly target (spec `compiler/wasm-target`). There is no other cross-compilation. On any other
platform, building SHALL fail with a message naming the platforms supported. Checking (`-z`, `--dump`, `lsp`,
`-y`) SHALL still work there.

#### Scenario: Build on Linux
- **WHEN** `qb64rust -x hello.bas` runs on Linux x64 with the system toolchain present
- **THEN** an ELF executable `hello` is written beside the source, and it runs

#### Scenario: Build on macOS
- **WHEN** `qb64rust -x hello.bas` runs on macOS arm64 with the Xcode Command Line Tools installed
- **THEN** a Mach-O arm64 executable `hello`, with no extension, is written beside the source, and it runs

#### Scenario: Build on an Intel Mac
- **WHEN** `qb64rust -x hello.bas` runs on macOS x64
- **THEN** it fails with exit status 1 and a message naming Windows x64, Linux x64 and macOS arm64

#### Scenario: Checking needs no supported platform
- **WHEN** `qb64rust lsp` runs on a platform that is not supported
- **THEN** the language server works as on Windows

#### Scenario: A build for WebAssembly on Windows
- **WHEN** `qb64rust -x --target wasm hello.bas` runs on Windows x64 with the Emscripten SDK found
- **THEN** `hello.js` and `hello.wasm` are written, and no `hello.exe`

### Requirement: The C++ follows the platform
The C++ `qb64rust` writes for a program SHALL be what the old compiler writes on the build's platform. Where
`qb64pe.bas` writes something else with `os$ = "LNX"` (dynamic libraries, library link names, quoting of file
names), a Linux build SHALL write the Linux form. Everything else SHALL be the same on both platforms.

#### Scenario: Same program, two platforms
- **WHEN** a program without `DECLARE LIBRARY` is compiled with `-z` on Windows and on Linux
- **THEN** the C++ fragments are equal byte for byte

#### Scenario: A dynamic library
- **WHEN** a program with `DECLARE DYNAMIC LIBRARY` is compiled with `-z` on Linux
- **THEN** its fragments call `dlopen` and `dlsym` and hold no `LoadLibrary`, `GetProcAddress` or `CALLBACK`

### Requirement: A program behaves as QB64pe's on its platform
A program built on Linux SHALL behave as the same program built by QB64pe 4.7.0 at the reference commit on Linux,
apart from the rows of `DIVERGENCES-QB64PE.md`. Where QB64pe's Linux and Windows builds differ, the Linux build
SHALL follow QB64pe's Linux build, with one exception. Where they differ only in the order in which the parts of
one expression, call or statement are evaluated, the Linux build SHALL follow the Windows build's order (spec
`language/evaluation-order`). `_OS$` SHALL report `[LINUX][64BIT]`.

#### Scenario: Comma zones on the Linux console
- **WHEN** a `$CONSOLE:ONLY` program prints `1, 2` on Linux
- **THEN** the items are separated as QB64pe's Linux build separates them (D-011), not in 10-column zones

#### Scenario: Comma zones on Windows when the output is a file
- **WHEN** a `$CONSOLE:ONLY` program with `PRINT "a", "b", "c"` runs on Windows with its output sent to a file
  or a pipe
- **THEN** it writes `a        b         c`, the 10-column zones of the console, and ends; QB64pe's program
  writes spaces without end (D-011, CLI test `print_comma_ends_when_the_output_is_no_console`)

#### Scenario: The platform's name
- **WHEN** a program prints `_OS$` on Linux x64
- **THEN** it prints `[LINUX][64BIT]`

#### Scenario: The order of calls on Linux
- **WHEN** a program built on Linux prints `f(1) - f(2)` for a FUNCTION `f` that adds 1 to a SHARED counter and
  returns it, with the counter at 0
- **THEN** it prints `-1`, as QB64pe's Windows build does, where QB64pe's Linux build prints `1`

### Requirement: The C++ on macOS
On macOS the C++ `qb64rust` writes for a program SHALL be what the old compiler writes there. The old compiler
treats macOS as `os$ = "LNX"` with `MacOSX` set, so a macOS build SHALL write the Linux forms, and the macOS
form wherever `qb64pe.bas` tests `MacOSX`.

#### Scenario: Same program, three platforms
- **WHEN** a program without `DECLARE LIBRARY` is compiled with `-z` on Windows, Linux and macOS
- **THEN** the C++ fragments are equal byte for byte

#### Scenario: A dynamic library on macOS
- **WHEN** a program with `DECLARE DYNAMIC LIBRARY` is compiled with `-z` on macOS
- **THEN** its fragments call `dlopen` and `dlsym` and hold no `LoadLibrary`, `GetProcAddress` or `CALLBACK`

### Requirement: A program on macOS behaves as QB64pe's there
A program built on macOS SHALL behave as the same program built by QB64pe 4.7.0 at the reference commit on
macOS arm64, apart from the rows of `DIVERGENCES-QB64PE.md`. The order in which the parts of one expression,
call or statement are evaluated SHALL be the Windows build's (spec `language/evaluation-order`). `_OS$` SHALL
report `[MACOSX][LINUX][64BIT][ARM]`.

#### Scenario: The platform's name
- **WHEN** a program prints `_OS$` on macOS arm64
- **THEN** it prints `[MACOSX][LINUX][64BIT][ARM]`

#### Scenario: The order of calls on macOS
- **WHEN** a program built on macOS prints `f(1) - f(2)` for a FUNCTION `f` that adds 1 to a SHARED counter and
  returns it, with the counter at 0
- **THEN** it prints `-1`, as on Windows and Linux

### Requirement: The $IF names on macOS
On macOS the predefined names of `$IF` SHALL have the values the old compiler gives them there: `MAC`, `MACOSX`
`LINUX` and `_ARM_` are true, `WIN` and `WINDOWS` are false, `64BIT` is true and `32BIT` is false
(`qb64pe.bas` 65–70 reads them from `_OS$`).

#### Scenario: A Linux branch is taken on macOS
- **WHEN** a program with `$IF LINUX THEN` … `$ELSE` … `$END IF` is compiled on macOS
- **THEN** the `LINUX` branch is compiled, as the old compiler does on macOS

#### Scenario: A Mac branch
- **WHEN** a program with `$IF MAC THEN` is compiled on macOS, and on Linux
- **THEN** the branch is compiled on macOS and skipped on Linux

### Requirement: Floating-point results on arm64
A program's `SINGLE` and `DOUBLE` arithmetic SHALL give the same values on macOS arm64 as on Windows x64 and
Linux x64. The C++ compiler SHALL NOT fuse a multiplication and an addition into one operation with a single
rounding.

#### Scenario: A product and a sum
- **WHEN** a program computes `a# * b# + c#` for values where one rounding and two roundings differ in the last
  bit
- **THEN** it prints the same digits on macOS arm64 as on Windows x64

### Requirement: Constants on macOS
On macOS a `CONST` SHALL be computed as the program computes the same expression at run time there: a `_FLOAT` in
64 bits, and a float stored in an integer beyond its range saturated, as arm64 converts. A math function's value
SHALL be the correctly rounded `double`, with the warning of `DIVERGENCES-QB64PE.md` D-026 (D-090).
`_FLOAT_MAX`, `_FLOAT_MIN` and `_FLOAT_MIN_FRAC` SHALL be `DOUBLE`'s limits (D-089).

#### Scenario: A _FLOAT constant
- **WHEN** a program with `CONST t## = 0.1 * 3` prints `_TOSTR$(t##)` on macOS
- **THEN** it prints `0.3000000000000000444`, as QB64pe's build there, where Windows gives `0.3`

#### Scenario: A float beyond _INTEGER64 in an integer lane
- **WHEN** a program with `CONST s = 1E+30 OR 0` prints `s` on macOS
- **THEN** it prints `-1`, as QB64pe's build there, where Windows gives `-9223372036854775808`

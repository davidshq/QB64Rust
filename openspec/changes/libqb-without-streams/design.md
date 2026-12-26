# Design

## Context

See `proposal.md` for why. What the code looks like, read on 2026-12-26:

- **`gfs.cpp` has two versions of the file layer.** Windows uses `CreateFile`, `ReadFile` and `WriteFile`
  (`GFS_WINDOWS`). Every other system uses `std::fstream` (`GFS_C`). So streams carry `OPEN`, `PRINT #` and `GET #`
  only on Linux, macOS and the web.
- **Streams on every system:** console text in `text-output.cpp` (`std::cout`), `BSAVE` and `BLOAD` in `libqb.cpp`,
  and the parsing of `QB64PE_LOG_HANDLERS` and `QB64PE_LOG_SCOPES` in `logging.cpp`.
- **A game still held the locale code when the core had none** (Civil War Strategy, 184 KB). `llvm-nm` on its
  objects names three that need it: `font.o`, `primesynth.o` and `VSTiPlayer.o`.
- **The demangler has two users on Windows:** `pe_symtab.cpp`, for stack traces, and the C++ library itself, in the
  message it writes for an uncaught exception (`cxa_default_handlers.cpp.obj`). So taking our call out does not
  remove it.
- **Linux and macOS load the C++ library from the system.** Programs there hardly shrink.
- **The web and macOS use LLVM's C++ library, libc++**, and Linux GNU's, libstdc++. They differ in D1's fault.

Sizes from the trial, which changed only the core files (`studies\78` §2):

| Program | Today | Trial |
|---|---|---|
| Windows console, one `PRINT` | 819 KB | 369 KB |
| Windows window, one `PRINT` | 1,526 KB | 1,076 KB |
| Civil War Strategy | 5,476 KB | 5,299 KB, and about 180 KB less is expected with D3 and D4 |
| Web console, `.js` and `.wasm` | 711 KB | 546 KB |

## Goals / Non-Goals

**Goals:**

- The same bytes in files and on the console, and the same errors, on every system. On the web, files become the
  same as on Linux, which they are not today (D1).
- One version of `gfs.cpp`'s code for Linux, macOS and the web.

**Non-Goals:**

- Changing Windows' file layer, or file locking on the other systems, which `GFS_C` ignores today.
- Removing C++ exceptions, `std::string` or `std::vector`, which cost little.

## Decisions

### D1. A small file class takes the place of `std::fstream`

`qb64rust_file`, in a new header `libqb\include\qb64rust-file.h`, has the operations `gfs.cpp` uses: open, close, read,
write, seek, and whether an operation failed. It is over C's `FILE`. Only with libstdc++, on Linux, it holds a
`std::fstream`, so files there do as with QB64pe. `gfs.h` holds a pointer to one under `GFS_C`. `BSAVE` and `BLOAD`
in `libqb.cpp` use it on every system.

- **The modes carry over one for one.** The C++ standard defines a file stream's open modes by `fopen`'s: read is
  `rb`, read and write `r+b`, read, write and empty `w+b`, write at the end `ab`, and read and write at the end `a+b`.
- **C requires a seek between a read and a write** on one file. Over `FILE`, the class remembers the last
  operation and seeks to where it stands when the kind changes.
- **Positions are 64-bit** (`fseeko`, `ftello`), for files over 2 GB.
- **A seek drops what was read ahead**, as a stream's seek does, so that a read sees what another handle wrote.
- **On Windows, a name is opened as today**, with the narrow name `filepath_fix_directory` gives.

*Instead of:* the system's own `open`, `read` and `write`. They have no buffer, so each small `PRINT #` would be a
system call, and another program would see the text at other times than today.

*Instead of:* `FILE` on Linux too. It was built and measured on Linux (2026-12-26), 200,000 records each. `GET`
and `PUT` of the same record in turn took 1,449 to 1,717 ms in six of eight runs, against 1,118 to 1,308 ms with QB64pe's
code. C's `fseeko` reads a page at each move, also before a write. With the stream inside the class it takes 735 to
771 ms, against 927 to 1,004 ms with QB64pe's code in the same series, since `gfs_setpos` moves once where it moved
twice. The cost of this choice: Linux's test suites do not test the `FILE` version, which
macOS and the web use. `check wasm-slice` tests it on the web, `s163_get_put_in_turn` among its programs, and the
merge on GitHub on macOS. `gfs_calls.h` was run by hand, on the web and with the `FILE` version on Linux.

**libc++'s file streams are wrong**, found while building this (2026-12-26), and so files on the web are today. The
new cases of `gfs_calls.h`, built for the web and run under Node, fail 13 of 113 checks with `std::fstream` and 3 with the new class. The 10 are
reads and writes in turn: after `PUT #1, 1, "AB"` over `0123456789`, `GET #1, , b$` gave `012` in place of `234`, and
a `PUT` that follows wrote to the wrong place. The 3 test file permissions and the opening of a folder, and fail in both.
The corpus program `s163_get_put_in_turn` holds the right output, recorded from QB64pe on Windows.

macOS uses libc++ too, so it takes the `FILE` version. The fault was not seen on a Mac. A small C++ program with the
same steps, built on Windows with libc++ 23.1.2, read nothing after the write and wrote far past the end. With
libstdc++ on Linux it was right.

`gfs.cpp` changes last, in a group of tasks of its own. It carries most of the risk, and Windows gains nothing from it.
If it is left out, the web and macOS keep libc++'s streams and their fault.

### D2. Console text goes through `fwrite` to `stdout`

`std::cout` passes its bytes on to C's `stdout` already, since libqb never turns `sync_with_stdio` off. So the bytes,
and Windows' line ends, are the same. `std::endl` also flushes, so each place that uses it calls `fflush(stdout)`.
Whether `std::cout` appears in a program's `DECLARE LIBRARY` does not matter: both write to the same `stdout` in order.

### D3. The font code reads UTF-8 and UTF-16 itself

`Unicode::ConvertUTF8` and `ConvertUTF16` in `unicode.h` keep their names and results, and lose
`std::wstring_convert`. Today's rule stays (D-107): text with any invalid part gives no characters at all. That is not
the rule of `qb64rust_utf8_next`, which gives U+FFFD and goes on. So `ConvertUTF8` calls that decoder and gives an
empty result at the first byte it could not read. It must tell such a byte from a real U+FFFD in the text, which takes
3 bytes where an error takes 1.

`ToUTF8` and `ToUTF16` have no caller and are removed.

Before the old code goes, a scratch program runs both on the same input and compares: every text of 1 and 2 bytes,
every UTF-16 unit alone and in pairs at the edges of the surrogates, the byte order marks, and a million random texts.
A difference is fixed in the new code, not accepted.

### D4. The sound code

- `primesynth.cpp` reads a SoundFont with `std::ifstream`: `read`, `ignore`, and a test that the file opened. It uses
  `qb64rust_file`.
- `VSTiPlayer.cpp` writes one number in hexadecimal through a `std::stringstream`. It uses `snprintf` with `%x`.

### D5. A small demangler with the C++ library's own name

A new file, `libqb\src\qb64rust-demangle.cpp`, defines `__cxa_demangle` for Windows and the web. The linker then never
takes the library's version, also not for the library's own use. The trial did this with a stub, and the link had no
conflict.

- It reads `_Z` or `_ZL`, a length and a name, and gives the name: `_Z8FUNC_FOOPs` gives `FUNC_FOO`. The program's
  procedures and libqb's plain functions have such names.
- For any other name it gives status -2, "not a valid name". `pe_symtab.cpp` then shows the name as it is.
- Linux and macOS keep the system's version, which costs a program nothing.

`libqb_log_resolve_qb64_symbol` (`qb64pe_symbol.cpp`) cuts a name at `(` and accepts `QBMAIN` with or without its
types. So the trace is the same on every system.

*Instead of:* marking the generated procedures `extern "C"`, which would leave their names plain. It does not remove the
library's own use, and it changes generated code and the names the debugger looks up. *Instead of:* our own
`std::set_terminate` handler. The library's handler is still linked, and the demangler with it.

### D6. Two guards: a test of the sources and a test of the link

A test in `crates\driver`, beside the one that guards the macro flags, reads libqb's `.cpp`, `.h` and `.hpp` files and
fails at an `#include` of a banned header, with the file and line. It runs in `just quick` and builds nothing.

`qb64rust-file.h` is left out, since it includes `<fstream>` on Linux. So is `qb64rust-qbx.h`, which only
generated programs include. QB64pe's `common.h` gives every program
`<iostream>` and `<fstream>`, so a `DECLARE LIBRARY` header may use `std::cout` without including it. The two includes
move there from `common.h`, which libqb's own files include too.

It cannot see a header of the C++ library that pulls locale code in by itself. So a CLI test on Windows links two
programs with a linker map: a console program, and one with sound and fonts. It fails when a map names
`locale.cpp`, `iostream.cpp`, `ios.cpp` or `cxa_demangle.cpp` of the C++ library. The first test names the line to fix
within seconds. The second catches what the first cannot see.

## Risks / Trade-offs

- **[The file class behaves unlike `std::fstream` somewhere]** This matters on the web and macOS. → The unit
  tests of the file layer (`tests\libqb\whole\gfs_calls.h`, `files.h`, `file_get_put.h`, `file_fields.h`) run on Linux
  before and after. New cases cover a read after a write, a write after a read, a position past the end, and a
  position over 2 GB.
- **[A program's own C++ code calls `abi::__cxa_demangle`]** It gets the small version and status -2 for most names. →
  A row in `DIVERGENCES-QB64PE.md`. A search of the community corpus for the name found none (2026-12-26).
- **[`__cxa_demangle` is a name that belongs to the C++ library]** Defining it is outside the standard, and a later
  toolchain could make it a link error. → That error would show at the update of the toolchain, in every build.
- **[An uncaught C++ exception's message shows a raw type name]** For example `St13runtime_error`. → Accepted. It
  shows only for a bug in libqb.
- **[libqb's other files got a C header through `gfs.h`'s `<iostream>`]** In the trial, `file-fields.cpp` lost `malloc`
  on the web. → Each such file includes what it uses.
- **[The changed files drift from QB64pe's]** → `QB64Rust:` comments mark the lines, as elsewhere in libqb.

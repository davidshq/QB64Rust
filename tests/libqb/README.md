# libqb's C++ unit tests

`tools\libqb\unit_tests.py` builds each test program here with the libqb sources it tests, and runs it. It is the
`check` step `libqb-unit`.

| File | What it is |
|---|---|
| `test.h`, `test.cpp` | The test harness |
| `buffer.cpp` | The tests of libqb's `buffer.cpp` |
| `utf8.cpp` | This project's tests of `qb64rust-utf8.cpp`: the UTF-8 encoder and the UTF-16 to UTF-8 conversion of a UTF-8 program's console input (OpenSpec change `utf8-input`) |
| `demangle.cpp` | This project's tests of `qb64rust-demangle.cpp`: the names of procedures in a log entry's stack trace, and the function that takes the place of the C++ library's (OpenSpec change `libqb-without-streams`) |
| `ref_rt.cpp` | This project's tests of the code generator's `crates\codegen-cpp\src\ref_rt.h`: counted references and the collector for circles of shared records, with records made by hand as the generated code makes them (OpenSpec change `ref-type`). It links no libqb source, and defines the few names of libqb the header takes |
| `whole\` | Tests that link the whole libqb, built by the compiler as BASIC programs: `PRINT USING`, the x86 emulator, the network code (`whole\README.md`) |
| `unit-coverage.md` | What these tests run of the libqb file each is written for, written by the `check` step `libqb-unit-coverage` (`tools\coverage\README.md`) |
| `coverage.md` | What the corpus, verification and upstream suites run of libqb, written by the `check` step `libqb-coverage` |

## Source and license

`test.h`, `test.cpp` and `buffer.cpp` are QB64pe's `tests/c` at commit `16f629784e` (`github.com/QB64-Phoenix-Edition/QB64pe`), the same
commit `libqb\` began from (`libqb\SOURCE.md`). They were taken on 2026-12-10 unchanged. They are under QB64pe's MIT
license; its notice is `libqb\licenses\license_qb64.txt`.

QB64pe's `tests/c/http.cpp` is not taken. It downloads `www.example.com` and compares the page byte for byte, so it
fails whenever the network or that page changes.

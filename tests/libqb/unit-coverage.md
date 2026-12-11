# libqb's coverage by its unit tests

Written by `tools\coverage\libqb_coverage.py --unit` from the `check` step `libqb-unit-coverage`: which
lines, branches and functions of each libqb file its unit tests run on Windows (`tests\libqb\README.md`).
Only the files a test program is written for have a row. What the suites run is in `coverage.md`. Do not
edit by hand.

Commit `caaa45e5 + changes`; 6 test programs, 0 of them without counts.
The network tests' loopback checks did not run: they run only in the suites VM.

| File | Test programs | Lines | Branches | Functions |
|---|---|---|---|---|
| `internal/c/libqb-cpp/network.cpp` | `network`, `network_stub` | 184 / 555 (33.2%) | 69 / 210 (32.9%) | 9 / 17 (52.9%) |
| `internal/c/libqb-cpp/print-using.cpp` | `print_using` | 664 / 748 (88.8%) | 324 / 386 (83.9%) | 6 / 6 (100.0%) |
| `internal/c/libqb/src/buffer.cpp` | `buffer` | 51 / 55 (92.7%) | 11 / 12 (91.7%) | 6 / 6 (100.0%) |
| `internal/c/libqb/src/x86-emulator.cpp` | `x86_emulator`, `x86_emulator_exit` | 712 / 901 (79.0%) | 516 / 550 (93.8%) | 6 / 6 (100.0%) |

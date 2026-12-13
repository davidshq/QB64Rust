# libqb's coverage by its unit tests

Written by `tools\coverage\libqb_coverage.py --unit` from the `check` step `libqb-unit-coverage`: which
lines, branches and functions of each libqb file its unit tests run on Windows (`tests\libqb\README.md`).
Only the files a test program is written for have a row. What the suites run is in `coverage.md`. Do not
edit by hand.

Commit `af44e416 + changes`; 29 test programs, 0 of them without counts.
The network tests' loopback checks did not run: they run only in the suites VM.

| File | Test programs | Lines | Branches | Functions |
|---|---|---|---|---|
| `internal/c/libqb/src/buffer.cpp` | `buffer` | 51 / 55 (92.7%) | 11 / 12 (91.7%) | 6 / 6 (100.0%) |
| `internal/c/libqb/src/colors.cpp` | `colors` | 298 / 298 (100.0%) | 164 / 172 (95.3%) | 8 / 8 (100.0%) |
| `internal/c/libqb/src/display.cpp` | `display` | 535 / 582 (91.9%) | 245 / 276 (88.8%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/draw.cpp` | `draw` | 554 / 554 (100.0%) | 229 / 242 (94.6%) | 2 / 2 (100.0%) |
| `internal/c/libqb/src/drawing.cpp` | `drawing` | 1474 / 1542 (95.6%) | 628 / 694 (90.5%) | 23 / 23 (100.0%) |
| `internal/c/libqb/src/file-get-put.cpp` | `file_get_put` | 336 / 434 (77.4%) | 137 / 180 (76.1%) | 4 / 4 (100.0%) |
| `internal/c/libqb/src/files.cpp` | `files` | 1180 / 1559 (75.7%) | 662 / 990 (66.9%) | 21 / 24 (87.5%) |
| `internal/c/libqb/src/fonts.cpp` | `fonts` | 570 / 604 (94.4%) | 318 / 348 (91.4%) | 11 / 11 (100.0%) |
| `internal/c/libqb/src/graphics-get-put.cpp` | `graphics_get_put` | 534 / 534 (100.0%) | 324 / 334 (97.0%) | 2 / 2 (100.0%) |
| `internal/c/libqb/src/hardware-rendering.cpp` | `hardware_rendering`, `hardware_rendering_window` | 598 / 1393 (42.9%) | 221 / 562 (39.3%) | 20 / 29 (69.0%) |
| `internal/c/libqb/src/icon.cpp` | `icon`, `icon_window` | 14 / 14 (100.0%) | 10 / 10 (100.0%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/image-api.cpp` | `image_api` | 746 / 770 (96.9%) | 364 / 376 (96.8%) | 23 / 23 (100.0%) |
| `internal/c/libqb/src/images.cpp` | `images` | 451 / 486 (92.8%) | 157 / 170 (92.4%) | 9 / 9 (100.0%) |
| `internal/c/libqb/src/input.cpp` | `input` | 905 / 993 (91.1%) | 520 / 608 (85.5%) | 2 / 3 (66.7%) |
| `internal/c/libqb/src/network.cpp` | `network`, `network_stub` | 207 / 555 (37.3%) | 90 / 210 (42.9%) | 9 / 17 (52.9%) |
| `internal/c/libqb/src/print-using.cpp` | `print_using` | 664 / 748 (88.8%) | 324 / 386 (83.9%) | 6 / 6 (100.0%) |
| `internal/c/libqb/src/printimage-stub.cpp` | `printimage_stub` | 4 / 4 (100.0%) | - | 1 / 1 (100.0%) |
| `internal/c/libqb/src/printimage.cpp` | `printimage` | 25 / 85 (29.4%) | 4 / 22 (18.2%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/putimage.cpp` | `putimage` | 1328 / 1408 (94.3%) | 590 / 660 (89.4%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/qb64rust-glut-console.cpp` | `glut_console` | 50 / 58 (86.2%) | 2 / 8 (25.0%) | 15 / 15 (100.0%) |
| `internal/c/libqb/src/qb64rust-utf8.cpp` | `utf8` | 112 / 142 (78.9%) | 70 / 100 (70.0%) | 8 / 9 (88.9%) |
| `internal/c/libqb/src/screen.cpp` | `screen` | 1138 / 1447 (78.6%) | 701 / 946 (74.1%) | 7 / 7 (100.0%) |
| `internal/c/libqb/src/screenimage.cpp` | `screenimage` | 78 / 78 (100.0%) | 18 / 18 (100.0%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/text-output.cpp` | `text_output` | 1046 / 1184 (88.3%) | 533 / 654 (81.5%) | 16 / 18 (88.9%) |
| `internal/c/libqb/src/x86-emulator.cpp` | `x86_emulator`, `x86_emulator_exit` | 728 / 917 (79.4%) | 518 / 552 (93.8%) | 7 / 7 (100.0%) |

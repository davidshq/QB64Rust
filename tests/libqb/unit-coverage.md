# libqb's coverage by its unit tests

Written by `tools\coverage\libqb_coverage.py --unit` from the `check` step `libqb-unit-coverage`: which
lines, branches and functions of each libqb file its unit tests run on Windows (`tests\libqb\README.md`).
Only the files a test program is written for have a row. What the suites run is in `coverage.md`. Do not
edit by hand.

Commit `e5c44213 + changes`; 54 test programs, 0 of them without counts.
The network tests' loopback checks did not run: they run only in the suites VM.

| File | Test programs | Lines | Branches | Functions |
|---|---|---|---|---|
| `internal/c/libqb.cpp` | `libqb_core`, `libqb_end_window` | 2303 / 3057 (75.3%) | 871 / 1346 (64.7%) | 67 / 98 (68.4%) |
| `internal/c/libqb/src/buffer.cpp` | `buffer` | 51 / 55 (92.7%) | 11 / 12 (91.7%) | 6 / 6 (100.0%) |
| `internal/c/libqb/src/colors.cpp` | `colors` | 299 / 299 (100.0%) | 166 / 174 (95.4%) | 9 / 9 (100.0%) |
| `internal/c/libqb/src/command.cpp` | `command` | 44 / 44 (100.0%) | 17 / 18 (94.4%) | 3 / 3 (100.0%) |
| `internal/c/libqb/src/datetime.cpp` | `datetime` | 142 / 192 (74.0%) | 30 / 54 (55.6%) | 8 / 10 (80.0%) |
| `internal/c/libqb/src/display.cpp` | `display` | 526 / 578 (91.0%) | 242 / 276 (87.7%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/draw.cpp` | `draw` | 499 / 499 (100.0%) | 247 / 260 (95.0%) | 5 / 5 (100.0%) |
| `internal/c/libqb/src/drawing.cpp` | `drawing` | 1090 / 1156 (94.3%) | 502 / 562 (89.3%) | 40 / 40 (100.0%) |
| `internal/c/libqb/src/error_handle.cpp` | `error_handle` | 143 / 355 (40.3%) | 155 / 290 (53.4%) | 9 / 23 (39.1%) |
| `internal/c/libqb/src/file-fields.cpp` | `file_fields` | 214 / 274 (78.1%) | 76 / 108 (70.4%) | 7 / 7 (100.0%) |
| `internal/c/libqb/src/file-get-put.cpp` | `file_get_put` | 335 / 433 (77.4%) | 137 / 180 (76.1%) | 4 / 4 (100.0%) |
| `internal/c/libqb/src/files.cpp` | `files` | 1065 / 1363 (78.1%) | 612 / 838 (73.0%) | 29 / 30 (96.7%) |
| `internal/c/libqb/src/fonts.cpp` | `fonts` | 589 / 604 (97.5%) | 328 / 348 (94.3%) | 11 / 11 (100.0%) |
| `internal/c/libqb/src/gfs.cpp` | `gfs_calls` | 590 / 795 (74.2%) | 346 / 530 (65.3%) | 23 / 23 (100.0%) |
| `internal/c/libqb/src/graphics-get-put.cpp` | `graphics_get_put` | 534 / 534 (100.0%) | 324 / 334 (97.0%) | 2 / 2 (100.0%) |
| `internal/c/libqb/src/graphics.cpp` | `maptriangle` | 2062 / 2275 (90.6%) | 842 / 986 (85.4%) | 2 / 9 (22.2%) |
| `internal/c/libqb/src/hardware-rendering.cpp` | `hardware_rendering`, `hardware_rendering_window`, `hardware_drawing` | 1261 / 1391 (90.7%) | 458 / 564 (81.2%) | 29 / 29 (100.0%) |
| `internal/c/libqb/src/hexoctbin.cpp` | `hexoctbin` | 208 / 208 (100.0%) | 96 / 96 (100.0%) | 6 / 6 (100.0%) |
| `internal/c/libqb/src/icon.cpp` | `icon`, `icon_window` | 14 / 14 (100.0%) | 10 / 10 (100.0%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/image-api.cpp` | `image_api` | 738 / 762 (96.9%) | 364 / 376 (96.8%) | 23 / 23 (100.0%) |
| `internal/c/libqb/src/images.cpp` | `images` | 448 / 482 (92.9%) | 157 / 170 (92.4%) | 9 / 9 (100.0%) |
| `internal/c/libqb/src/input.cpp` | `input` | 559 / 585 (95.6%) | 407 / 458 (88.9%) | 23 / 23 (100.0%) |
| `internal/c/libqb/src/keyboard.cpp` | `keyboard`, `keyboard_window` | 1124 / 1491 (75.4%) | 784 / 1174 (66.8%) | 64 / 64 (100.0%) |
| `internal/c/libqb/src/memblock.cpp` | `memblock` | 179 / 269 (66.5%) | 68 / 106 (64.2%) | 14 / 27 (51.9%) |
| `internal/c/libqb/src/mouse.cpp` | `mouse_window` | 54 / 483 (11.2%) | 45 / 254 (17.7%) | 5 / 24 (20.8%) |
| `internal/c/libqb/src/network.cpp` | `network`, `network_stub` | 206 / 553 (37.3%) | 88 / 208 (42.3%) | 9 / 17 (52.9%) |
| `internal/c/libqb/src/print-using.cpp` | `print_using` | 580 / 594 (97.6%) | 318 / 340 (93.5%) | 8 / 8 (100.0%) |
| `internal/c/libqb/src/printimage-stub.cpp` | `printimage_stub` | 4 / 4 (100.0%) | - | 1 / 1 (100.0%) |
| `internal/c/libqb/src/printimage.cpp` | `printimage` | 25 / 85 (29.4%) | 4 / 22 (18.2%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/putimage.cpp` | `putimage` | 1329 / 1408 (94.4%) | 592 / 660 (89.7%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/qb64rust-demangle.cpp` | `demangle` | 42 / 46 (91.3%) | 27 / 32 (84.4%) | 2 / 2 (100.0%) |
| `internal/c/libqb/src/qb64rust-glut-console.cpp` | `glut_console` | 50 / 58 (86.2%) | 2 / 8 (25.0%) | 15 / 15 (100.0%) |
| `internal/c/libqb/src/qb64rust-utf8.cpp` | `utf8` | 117 / 142 (82.4%) | 77 / 100 (77.0%) | 8 / 9 (88.9%) |
| `internal/c/libqb/src/qbs.cpp` | `qbs` | 349 / 522 (66.9%) | 140 / 268 (52.2%) | 19 / 27 (70.4%) |
| `internal/c/libqb/src/qbs__tostr.cpp` | `qbs_tostr` | 129 / 160 (80.6%) | 50 / 72 (69.4%) | 11 / 11 (100.0%) |
| `internal/c/libqb/src/qbs_cmem.cpp` | `qbs_cmem` | 167 / 175 (95.4%) | 57 / 70 (81.4%) | 8 / 8 (100.0%) |
| `internal/c/libqb/src/qbs_str.cpp` | `qbs_str` | 205 / 211 (97.2%) | 68 / 72 (94.4%) | 12 / 12 (100.0%) |
| `internal/c/libqb/src/screen.cpp` | `screen` | 1139 / 1447 (78.7%) | 707 / 946 (74.7%) | 7 / 7 (100.0%) |
| `internal/c/libqb/src/screenimage.cpp` | `screenimage` | 78 / 78 (100.0%) | 18 / 18 (100.0%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/shell.cpp` | `shell_calls` | 544 / 1038 (52.4%) | 208 / 414 (50.2%) | 8 / 8 (100.0%) |
| `internal/c/libqb/src/string_functions.cpp` | `string_functions` | 281 / 313 (89.8%) | 175 / 218 (80.3%) | 13 / 13 (100.0%) |
| `internal/c/libqb/src/text-output.cpp` | `text_output` | 1067 / 1185 (90.0%) | 542 / 654 (82.9%) | 19 / 20 (95.0%) |
| `internal/c/libqb/src/x86-emulator.cpp` | `x86_emulator`, `x86_emulator_exit` | 726 / 915 (79.3%) | 518 / 552 (93.8%) | 7 / 7 (100.0%) |
| `internal/c/parts/audio/audio.cpp` | `sound_files`, `sound_exit` | 548 / 2493 (22.0%) | 184 / 1240 (14.8%) | 52 / 154 (33.8%) |
| `internal/c/qbx.cpp` | `qbx_calls` | - | - | - |

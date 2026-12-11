# libqb's coverage

Written by `tools\coverage\libqb_coverage.py` from the `check` step `libqb-coverage` (OpenSpec change
`libqb-coverage`): which of libqb's own lines, branches and functions the corpus, verification and
upstream suites run on Windows. Third-party code is left out. Do not edit by hand.

Commit `993d9b61 + changes`; 2919 runs, 0 of them without counts.

| File | Lines | Branches | Functions |
|---|---|---|---|
| `internal/c/common.h` | 5 / 5 (100.0%) | - | - |
| `internal/c/libqb-cpp/colors.cpp` | 214 / 298 (71.8%) | 113 / 172 (65.7%) | 8 / 8 (100.0%) |
| `internal/c/libqb-cpp/display.cpp` | 396 / 582 (68.0%) | 175 / 276 (63.4%) | 1 / 1 (100.0%) |
| `internal/c/libqb-cpp/draw.cpp` | 440 / 554 (79.4%) | 177 / 242 (73.1%) | 2 / 2 (100.0%) |
| `internal/c/libqb-cpp/drawing.cpp` | 950 / 1542 (61.6%) | 403 / 694 (58.1%) | 21 / 23 (91.3%) |
| `internal/c/libqb-cpp/files.cpp` | 1164 / 1557 (74.8%) | 650 / 990 (65.7%) | 22 / 24 (91.7%) |
| `internal/c/libqb-cpp/fonts.cpp` | 489 / 604 (81.0%) | 272 / 348 (78.2%) | 11 / 11 (100.0%) |
| `internal/c/libqb-cpp/get-put.cpp` | 555 / 968 (57.3%) | 250 / 514 (48.6%) | 6 / 6 (100.0%) |
| `internal/c/libqb-cpp/hardware-rendering.cpp` | 572 / 1209 (47.3%) | 221 / 508 (43.5%) | 17 / 24 (70.8%) |
| `internal/c/libqb-cpp/image-api.cpp` | 591 / 770 (76.8%) | 288 / 376 (76.6%) | 23 / 23 (100.0%) |
| `internal/c/libqb-cpp/images.cpp` | 342 / 486 (70.4%) | 122 / 170 (71.8%) | 9 / 9 (100.0%) |
| `internal/c/libqb-cpp/input.cpp` | 606 / 965 (62.8%) | 315 / 584 (53.9%) | 2 / 2 (100.0%) |
| `internal/c/libqb-cpp/network.cpp` | 450 / 555 (81.1%) | 136 / 210 (64.8%) | 16 / 17 (94.1%) |
| `internal/c/libqb-cpp/print-using.cpp` | 671 / 748 (89.7%) | 336 / 386 (87.0%) | 6 / 6 (100.0%) |
| `internal/c/libqb-cpp/putimage.cpp` | 700 / 1408 (49.7%) | 347 / 660 (52.6%) | 1 / 1 (100.0%) |
| `internal/c/libqb-cpp/screen-capture.cpp` | 59 / 413 (14.3%) | 3 / 104 (2.9%) | 1 / 4 (25.0%) |
| `internal/c/libqb-cpp/screen.cpp` | 942 / 1454 (64.8%) | 568 / 948 (59.9%) | 8 / 8 (100.0%) |
| `internal/c/libqb-cpp/text-output.cpp` | 824 / 1184 (69.6%) | 409 / 654 (62.5%) | 15 / 18 (83.3%) |
| `internal/c/libqb-cpp/x86-emulator.cpp` | 136 / 901 (15.1%) | 94 / 550 (17.1%) | 2 / 6 (33.3%) |
| `internal/c/libqb.cpp` | 2257 / 3324 (67.9%) | 805 / 1398 (57.6%) | 82 / 103 (79.6%) |
| `internal/c/libqb/include/audio.h` | 12 / 13 (92.3%) | 2 / 4 (50.0%) | 1 / 9 (11.1%) |
| `internal/c/libqb/include/bitops.h` | 51 / 51 (100.0%) | 4 / 4 (100.0%) | 17 / 26 (65.4%) |
| `internal/c/libqb/include/error_handle.h` | 10 / 11 (90.9%) | - | 17 / 36 (47.2%) |
| `internal/c/libqb/include/extended_math.h` | 86 / 112 (76.8%) | 29 / 32 (90.6%) | 23 / 40 (57.5%) |
| `internal/c/libqb/include/font.h` | 6 / 6 (100.0%) | - | - |
| `internal/c/libqb/include/game_controller.h` | 3 / 4 (75.0%) | - | - |
| `internal/c/libqb/include/graphics.h` | 156 / 208 (75.0%) | 16 / 24 (66.7%) | 37 / 547 (6.8%) |
| `internal/c/libqb/include/image.h` | 8 / 8 (100.0%) | 3 / 4 (75.0%) | - |
| `internal/c/libqb/include/keyboard.h` | 4 / 6 (66.7%) | - | - |
| `internal/c/libqb/include/libqb-common.h` | 3 / 3 (100.0%) | - | - |
| `internal/c/libqb/include/logging.h` | 12 / 12 (100.0%) | 2 / 2 (100.0%) | - |
| `internal/c/libqb/include/main-thread.h` | 7 / 10 (70.0%) | 5 / 8 (62.5%) | - |
| `internal/c/libqb/include/memblock.h` | 2 / 2 (100.0%) | - | - |
| `internal/c/libqb/include/mutex.h` | 6 / 6 (100.0%) | - | 2 / 2 (100.0%) |
| `internal/c/libqb/include/qbmath.h` | 63 / 65 (96.9%) | 15 / 18 (83.3%) | 29 / 30 (96.7%) |
| `internal/c/libqb/include/qbs.h` | 8 / 14 (57.1%) | 4 / 4 (100.0%) | 2 / 124 (1.6%) |
| `internal/c/libqb/include/ring-buffer.h` | 25 / 34 (73.5%) | 3 / 6 (50.0%) | 20 / 24 (83.3%) |
| `internal/c/libqb/include/rounding.h` | 110 / 148 (74.3%) | 29 / 42 (69.0%) | 25 / 147 (17.0%) |
| `internal/c/libqb/include/unicode.h` | 38 / 78 (48.7%) | 13 / 16 (81.2%) | 5 / 10 (50.0%) |
| `internal/c/libqb/src/array-copy.cpp` | 557 / 673 (82.8%) | 274 / 438 (62.6%) | 34 / 34 (100.0%) |
| `internal/c/libqb/src/buffer.cpp` | 9 / 55 (16.4%) | 1 / 12 (8.3%) | 2 / 6 (33.3%) |
| `internal/c/libqb/src/command.cpp` | 44 / 44 (100.0%) | 17 / 18 (94.4%) | 3 / 3 (100.0%) |
| `internal/c/libqb/src/console.cpp` | 99 / 186 (53.2%) | 38 / 74 (51.4%) | 7 / 13 (53.8%) |
| `internal/c/libqb/src/datetime.cpp` | 166 / 192 (86.5%) | 42 / 54 (77.8%) | 10 / 10 (100.0%) |
| `internal/c/libqb/src/environ.cpp` | 69 / 69 (100.0%) | 14 / 14 (100.0%) | 4 / 4 (100.0%) |
| `internal/c/libqb/src/error_handle.cpp` | 307 / 344 (89.2%) | 248 / 284 (87.3%) | 20 / 22 (90.9%) |
| `internal/c/libqb/src/file-fields.cpp` | 208 / 274 (75.9%) | 74 / 108 (68.5%) | 7 / 7 (100.0%) |
| `internal/c/libqb/src/filepath.cpp` | 71 / 86 (82.6%) | 32 / 44 (72.7%) | 8 / 9 (88.9%) |
| `internal/c/libqb/src/filesystem.cpp` | 506 / 544 (93.0%) | 325 / 362 (89.8%) | 26 / 26 (100.0%) |
| `internal/c/libqb/src/gfs.cpp` | 625 / 795 (78.6%) | 387 / 526 (73.6%) | 23 / 23 (100.0%) |
| `internal/c/libqb/src/glut-emu.cpp` | 829 / 1655 (50.1%) | 179 / 462 (38.7%) | 124 / 257 (48.2%) |
| `internal/c/libqb/src/graphics.cpp` | 650 / 2271 (28.6%) | 273 / 986 (27.7%) | 9 / 9 (100.0%) |
| `internal/c/libqb/src/hexoctbin.cpp` | 208 / 208 (100.0%) | 91 / 96 (94.8%) | 6 / 6 (100.0%) |
| `internal/c/libqb/src/key-events.cpp` | 94 / 100 (94.0%) | 42 / 50 (84.0%) | 5 / 5 (100.0%) |
| `internal/c/libqb/src/keyboard.cpp` | 506 / 1448 (34.9%) | 294 / 1136 (25.9%) | 33 / 62 (53.2%) |
| `internal/c/libqb/src/logging/handlers/fp_handler.cpp` | 21 / 34 (61.8%) | 7 / 14 (50.0%) | 2 / 3 (66.7%) |
| `internal/c/libqb/src/logging/logging.cpp` | 103 / 132 (78.0%) | 58 / 92 (63.0%) | 8 / 8 (100.0%) |
| `internal/c/libqb/src/logging/logging_private.h` | 0 / 1 (0.0%) | - | - |
| `internal/c/libqb/src/logging/mingw/file.cpp` | 87 / 106 (82.1%) | 23 / 38 (60.5%) | 16 / 17 (94.1%) |
| `internal/c/libqb/src/logging/mingw/file.hpp` | 1 / 3 (33.3%) | - | 1 / 3 (33.3%) |
| `internal/c/libqb/src/logging/mingw/pe.cpp` | 87 / 98 (88.8%) | 21 / 34 (61.8%) | 5 / 5 (100.0%) |
| `internal/c/libqb/src/logging/mingw/pe.hpp` | 1 / 1 (100.0%) | - | 1 / 1 (100.0%) |
| `internal/c/libqb/src/logging/mingw/pe_symtab.cpp` | 68 / 70 (97.1%) | 14 / 16 (87.5%) | 11 / 11 (100.0%) |
| `internal/c/libqb/src/logging/mingw/pe_symtab.hpp` | 4 / 4 (100.0%) | - | 2 / 2 (100.0%) |
| `internal/c/libqb/src/logging/mingw/symbol.cpp` | 30 / 34 (88.2%) | 6 / 10 (60.0%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/logging/qb64pe_symbol.cpp` | 13 / 13 (100.0%) | 8 / 8 (100.0%) | 1 / 1 (100.0%) |
| `internal/c/libqb/src/logging/stacktrace.cpp` | 44 / 47 (93.6%) | 14 / 16 (87.5%) | 3 / 3 (100.0%) |
| `internal/c/libqb/src/main-thread-console.cpp` | 10 / 14 (71.4%) | - | 4 / 6 (66.7%) |
| `internal/c/libqb/src/main-thread-gui.cpp` | 73 / 84 (86.9%) | 12 / 16 (75.0%) | 8 / 8 (100.0%) |
| `internal/c/libqb/src/memblock.cpp` | 222 / 269 (82.5%) | 92 / 106 (86.8%) | 17 / 27 (63.0%) |
| `internal/c/libqb/src/mouse.cpp` | 275 / 488 (56.4%) | 82 / 254 (32.3%) | 18 / 24 (75.0%) |
| `internal/c/libqb/src/qb64rust-utf8.cpp` | 72 / 73 (98.6%) | 53 / 54 (98.1%) | 6 / 6 (100.0%) |
| `internal/c/libqb/src/qb_http-stub.cpp` | 2 / 44 (4.5%) | - | 2 / 11 (18.2%) |
| `internal/c/libqb/src/qb_http.cpp` | 162 / 264 (61.4%) | 20 / 54 (37.0%) | 14 / 23 (60.9%) |
| `internal/c/libqb/src/qblist.cpp` | 101 / 119 (84.9%) | 34 / 44 (77.3%) | 6 / 7 (85.7%) |
| `internal/c/libqb/src/qbs.cpp` | 472 / 525 (89.9%) | 220 / 268 (82.1%) | 26 / 27 (96.3%) |
| `internal/c/libqb/src/qbs__tostr.cpp` | 83 / 160 (51.9%) | 38 / 72 (52.8%) | 6 / 11 (54.5%) |
| `internal/c/libqb/src/qbs_cmem.cpp` | 76 / 168 (45.2%) | 20 / 66 (30.3%) | 4 / 7 (57.1%) |
| `internal/c/libqb/src/qbs_mk_cv.cpp` | 318 / 350 (90.9%) | 54 / 70 (77.1%) | 38 / 38 (100.0%) |
| `internal/c/libqb/src/qbs_str.cpp` | 201 / 201 (100.0%) | 64 / 64 (100.0%) | 11 / 11 (100.0%) |
| `internal/c/libqb/src/qbs_val.cpp` | 187 / 219 (85.4%) | 138 / 166 (83.1%) | 3 / 3 (100.0%) |
| `internal/c/libqb/src/shell.cpp` | 507 / 1038 (48.8%) | 194 / 414 (46.9%) | 8 / 8 (100.0%) |
| `internal/c/libqb/src/string_functions.cpp` | 319 / 329 (97.0%) | 195 / 218 (89.4%) | 13 / 13 (100.0%) |
| `internal/c/libqb/src/threading-windows.cpp` | 51 / 54 (94.4%) | - | 13 / 14 (92.9%) |
| `internal/c/libqb/src/threading.cpp` | 19 / 19 (100.0%) | 2 / 2 (100.0%) | 4 / 4 (100.0%) |
| `internal/c/libqb/src/window-console.cpp` | 6 / 181 (3.3%) | 0 / 70 (0.0%) | 2 / 34 (5.9%) |
| `internal/c/libqb/src/window-gui.cpp` | 193 / 310 (62.3%) | 77 / 174 (44.3%) | 30 / 35 (85.7%) |
| `internal/c/os.h` | 11 / 11 (100.0%) | - | - |
| `internal/c/parts/audio/audio.cpp` | 1756 / 2367 (74.2%) | 796 / 1186 (67.1%) | 134 / 146 (91.8%) |
| `internal/c/parts/audio/extras/hively_ma_vtable.cpp` | 80 / 323 (24.8%) | 22 / 122 (18.0%) | 6 / 21 (28.6%) |
| `internal/c/parts/audio/extras/midi_ma_vtable.cpp` | 219 / 363 (60.3%) | 61 / 164 (37.2%) | 16 / 22 (72.7%) |
| `internal/c/parts/audio/extras/mod_ma_vtable.cpp` | 79 / 341 (23.2%) | 21 / 136 (15.4%) | 6 / 20 (30.0%) |
| `internal/c/parts/audio/extras/qoa_ma_vtable.cpp` | 77 / 335 (23.0%) | 21 / 124 (16.9%) | 6 / 20 (30.0%) |
| `internal/c/parts/audio/extras/radv2_ma_vtable.cpp` | 87 / 377 (23.1%) | 24 / 128 (18.8%) | 6 / 22 (27.3%) |
| `internal/c/parts/audio/framework.h` | 27 / 82 (32.9%) | 8 / 30 (26.7%) | 3 / 12 (25.0%) |
| `internal/c/parts/audio/stub_audio.cpp` | 1 / 1 (100.0%) | - | 1 / 1 (100.0%) |
| `internal/c/parts/data/compression.cpp` | 46 / 46 (100.0%) | 11 / 12 (91.7%) | 4 / 4 (100.0%) |
| `internal/c/parts/data/encoding.cpp` | 9 / 9 (100.0%) | 2 / 2 (100.0%) | 2 / 2 (100.0%) |
| `internal/c/parts/gui/gui.cpp` | 4 / 239 (1.7%) | 0 / 96 (0.0%) | 1 / 19 (5.3%) |
| `internal/c/parts/input/game_controller/game_controller.cpp` | 19 / 167 (11.4%) | 0 / 76 (0.0%) | 3 / 8 (37.5%) |
| `internal/c/parts/os/clipboard/clipboard.cpp` | 38 / 210 (18.1%) | 10 / 98 (10.2%) | 2 / 4 (50.0%) |
| `internal/c/parts/video/font/font.cpp` | 745 / 934 (79.8%) | 385 / 536 (71.8%) | 26 / 26 (100.0%) |
| `internal/c/parts/video/font/hashing.cpp` | 16 / 16 (100.0%) | 4 / 4 (100.0%) | 1 / 1 (100.0%) |
| `internal/c/parts/video/font/stub_font.cpp` | 0 / 52 (0.0%) | - | 0 / 8 (0.0%) |
| `internal/c/parts/video/image/image.cpp` | 501 / 730 (68.6%) | 206 / 310 (66.5%) | 12 / 15 (80.0%) |
| `internal/c/parts/video/image/sg_curico/sg_curico.cpp` | 335 / 457 (73.3%) | 108 / 170 (63.5%) | 37 / 45 (82.2%) |
| `internal/c/parts/video/image/sg_pcx/sg_pcx.cpp` | 249 / 338 (73.7%) | 116 / 162 (71.6%) | 26 / 34 (76.5%) |
| all | 26028 / 42112 (61.8%) | 11381 / 20308 (56.0%) | 1328 / 2589 (51.3%) |

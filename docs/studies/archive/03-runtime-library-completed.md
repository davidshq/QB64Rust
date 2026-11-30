# 03 — QB64pe C++ Runtime Library Study: completed parts

Parts of `studies\03-runtime-library.md` moved here on 2026-11-29, under the same headings. The list moved is
§10's "Settled": items checked again on 2026-10-29, each answered with where. §10's two open items were
settled the same day and added at the end. The active study keeps the list of what was not read. Read only when
needed (`CLAUDE.md` working rule 7).

## 10. Not determined / to verify

**Settled**

- **Array-descriptor slots.** Archived `studies\02` §3.4 maps every slot: `[1]` unused, `[2]` flags, `[3]` the
  dimension count (read for member arrays only), `[4k+2]` the multiplier, and the `_MEM` lock at `[4*dims+4]`.
  `crates\codegen-cpp\src\decl.rs` (`dim_slot`, `lock_slot`) emits that layout.
- **INPUT redo.** QB64pe never asks again; there is no "Redo from start" (`studies\00`, `v22_e_redo`). Asking
  again as QB 4.5 does is a `SOMEDAY.md` row.
- **The 8x14 font.** It has no table of its own: `printchr` draws rows 1-14 of the 8x16 glyph
  (`cp = &charset8x16[character][1][0]`, `libqb.cpp:10308-10309`).
- **`_SCREENCLICK`, `_SCREENPRINT`, `_SCREENIMAGE` off Windows.** `_SCREENCLICK` and `_SCREENPRINT` have only
  Windows and macOS branches (`libqb.cpp:22315-22651`, `22772-23378`), so on Linux they do nothing.
  `_SCREENIMAGE` off Windows returns a new desktop-sized 32-bit image, not a capture (`GLFW_TODO`,
  `libqb.cpp:22308-22311`). Read from the source; not run on Linux.
- **ON COM / ON PEN / ON PLAY.** `ON PEN`, `ON COM(n)`, `PEN ON` are compile errors (spec `language/events`);
  `ON PLAY(n) GOSUB` is `ON <number> GOSUB` with the function `PLAY` (`DIVERGENCES-QB45.md` Q-012).
- **The generated-code protocol (`temp\*.txt`).** No longer inferred: `crates\codegen-cpp` writes these files
  itself, and the `driver` snapshot tests hold them.
- **`KYBD:`, `CONS:` and `LPTn:` opened as files** (settled 2026-11-29). `gfs_open` recognizes `SCRN:`
  (`gfs.cpp:619-640`) and `COMn:` only. Measured by `verification\v77_a1_device_names`, with QB64pe and QB64Rust
  on Windows and Linux. On Windows every `OPEN` of the three names, in every mode, raises error 53. `CreateFileA`
  fails, and libqb maps an error it does not know to 53 (`gfs.cpp:851-865`). `_FILEEXISTS("LPT1")` is true. On
  Linux each is an ordinary file whose name ends in a colon. The recording machine had no parallel port, and the
  program writes nothing to `LPT1:`. QuickBASIC opens them as devices (`DIVERGENCES-QB45.md` Q-039, and a
  `SOMEDAY.md` row).
- **Versions of the vendored libraries with no stamp in their files** (settled 2026-11-29). Each library's own
  repository was cloned. Each upstream commit was compared with QB64pe's files at the reference commit, ignoring
  whitespace. "Equal" means no line differs.

  | Library | Version in QB64pe at `16f62978` | How it was found |
  |---|---|---|
  | clip (`dacap/clip`) | tag v1.13, `4e878e1` (2025-11-13) | equal |
  | libstem_gamepad (`ThemsAllTook/libstem_gamepad`) | `66a52ee` (2023-05-15), the last commit; no tags | equal but for the `#include` paths |
  | nanosvg (`memononen/nanosvg`) | `7ba839c` (2025-09-28); no tags | equal |
  | qoi (`phoboslab/qoi`) | `4ab68bb` (2025-04-28); no tags | equal |
  | tiny_webp (`justus2510/tiny-webp`) | `f1c2ddb` (2025-07-04), the last commit; no tags | equal |
  | jo_gif (Jon Olick) | 1.00 (2015-11-03) | stamped in its header |
  | libmidi (`stuerp/libmidi`) | `b576b7f` (2025-02-24); no tags | 28 of 29 files carry the same `$VER` date. QB64pe changed much of the code |
  | foo_midi (`stuerp/foo_midi`) | `Player.h` of `884773d` (2024-08-21, after tag v2.11.0.0-alpha8) | its `$VER` date. Only the player base comes from foo_midi. QB64pe wrote the other player classes |
  | primesynth (`mosmeh/primesynth`) | tag v1.0, `dc5abf8` (2018-07-11), the only tag and the last commit | QB64pe joined its files into one, "Modified by a740g for QB64-PE" |
  | ymfmidi (`devinacker/ymfmidi`) | no upstream commit matches | "Modified by a740g for QB64-PE", about half rewritten. When QB64pe added it (2024-07-01), the newest upstream commit was `e0f7c37` (2024-02-28), after tag 0.5.0 |
  | hqx | none | "Adapted from https://github.com/brunexgeek/hqx and modified by Philipp K. Janert, September 2022". That repository's last commit is `0c1caa3` (2020-03-18) |
  | mmpx | none | Its header names only the MMPX paper's page. It is not the C port that `image.h` names (`ITotalJustice/mmpx`, last commit `cce3900`, 2021-07-15): a diff with that port's 186-line `mmpx.c` changes 164 lines |
  | sxbr | none | Hyllian's Super-xBR (2016). The file names five xBRZ ports and no source of its own |

  Stamped in their files: libxmp-lite 4.6.3 (`XMP_VERSION`), stb_vorbis 1.22, TinySoundFont 0.9, modp_b64 1.3.

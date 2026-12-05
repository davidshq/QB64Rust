# Design

## Context

For the motivation see `proposal.md` ("Why"); for the behavior, the delta specs. This design was written on
2026-12-04 on a Windows machine. Nothing in it was run on a Mac. Each fact below says where it was read.

How the parts stand (branch `after-pr-30`):

- **The platform value.** `crates\base\src\platform.rs` has `Platform::{Windows, Linux, Wasm}`.
  `Platform::host()` returns `Linux` for every host that is not Windows, and `host_is_supported()` accepts
  x86-64 Windows and Linux only. `pointer_bytes`, `exe_extension`, `name` and `toolchain` match on it.
- **The toolchain.** `crates\driver\src\toolchain.rs` has one lookup per platform. On Linux it finds `g++`,
  `make` and `objcopy` on `PATH` (`SYSTEM_TOOLS`) and reads `/etc/os-release` for the package hint.
- **libqb's copy** already has QB64pe's macOS path. `libqb\Makefile` has an `OS=osx` branch (lines 153–175):
  it links the OpenGL, IOKit, Cocoa, CoreVideo, CoreAudio and other frameworks, strips with `-s` in place of
  `objcopy` (lines 276–283, 543), and builds GLFW's Cocoa sources, `clip_osx.mm` and `Gamepad_macosx.c`.
  `libqb-common.h` defines `QB64_MACOSX` from `__APPLE__` and `QB64_ARM` from `__aarch64__`.
- **`_OS$`** is `[MACOSX][LINUX][64BIT]` on macOS, with `[ARM]` on arm64 (`libqb.cpp`, `func__os`).
  `qb64pe.bas` 65–70 reads the `$IF` names from that text, so `LINUX`, `MAC`, `MACOSX` and `_ARM_` are all
  true on an Apple silicon Mac. `crates\syntax\src\pp.rs` sets `MAC`, `MACOSX` and `_ARM_` to 0 today.
- **The old compiler on macOS** is `os$ = "LNX"` with `MacOSX = 1`. The differences from Linux in
  `qb64pe.bas`: `.dylib` in the library lookup (4642, 4716, 4760, 4834, 5045, 5092, 5122, 5169), `OS=osx` on
  the make line (13963), `nm` without `--demangle -g` and C names with a leading `_` (13976–14006), and two
  `.command` files it writes: `recompile_osx.command` (14092) and `<name>_start.command` (14174).
- **The cross-thread flags** of libqb are `std::atomic` on every platform since `wasm-pointer-width`
  (`tools\libqb\edits\atomic-thread-flags-*.edit`, 16 files). Their header says ARM is one of the reasons.
- **The debugger** reads the error code from the first argument's register: `$ecx` on Windows, `$edi`
  elsewhere (`crates\dap\src\lib.rs`, `FIRST_ARG`). On arm64 that register is `w0`.
- **The runner** has `--platform`, `<name>.linux.*` sidecars and `known.linux.list`
  (`tools\legacy_tests\run_legacy_tests.py`, about 110 lines that name Linux).
- **CI** runs on `windows-latest`, `ubuntu-24.04` and `ubuntu-latest`. `release-vsix.yml` has a `windows` and
  a `linux` job and a third that publishes.

Outside facts, checked on 2026-12-04:

- **GitHub's hosted macOS runners.** `macos-15` and `macos-26` are arm64; `macos-15-intel` and
  `macos-26-intel` are x64; `macos-14` is being retired; `macos-latest` moved to macOS 26 in mid-2026.
  Source: GitHub's "Supported runners and hardware resources" page and its changelog entries of 2026-02-26,
  2026-05-14 and 2026-10-01.
- **QB64pe tests macOS on Intel only.** Its `build-process.yml` at the reference clone has one macOS row,
  `macos-15-intel`, with Xcode 16.4. So QB64pe's arm64 build is the less exercised one.
- **`lldb-dap` is part of Xcode and its Command Line Tools from Xcode 16**, found with `xcrun -f lldb-dap`.
  Source: LLVM's "Getting started with lldb-dap" page, and a post by an LLDB maintainer
  (jonasdevlieghere.com/post/lldb-dap). Not found: the first Command Line Tools version number that has it.
- **VS Code's platform packages** take `darwin-arm64` and `darwin-x64` as `vsce package --target` values.
  Source: the `@vscode/vsce` documentation and its type definitions.
- **What macOS runner minutes cost this repository: nothing.** `davidshq/QB64Rust` is public (`gh repo
  view`, 2026-12-04). GitHub's standard hosted runners, `macos-15` among them, are free and unlimited on a
  public repository; only larger runners are billed there. Source: GitHub's "GitHub-hosted runners reference"
  and "GitHub Actions billing" pages. So the runs of this change cost machine time, not money.
- **A workflow started by hand must first be on the default branch.** GitHub dispatches a `workflow_dispatch`
  workflow only when its file exists on `main`; after that, `gh workflow run <file> --ref <branch>` runs the
  branch's copy. Source: GitHub's "Events that trigger workflows" and "Manually running a workflow" pages.
  So `macos-suites.yml` cannot run from this branch until a copy of it is on `main`.
- **The `macos-15` runner** (probe run 47365828749, 2026-12-04): macOS 15.8.2 (24H232), arm64, Xcode 16.4
  (16F6), Apple clang 17.0.0 (clang-1700.0.13.5). `xcrun -f` finds `clang++`, `make`, `nm`, `dsymutil` and
  `lldb-dap`; the last two are Xcode's, not checked in the Command Line Tools alone.
- **QB64pe at the reference commit builds on arm64** with `make OS=osx BUILD_QB64=y` (same run). The link
  warns `ld: warning: -s is obsolete`.
- **Programs QB64pe builds there** (same run): the console program `s01_literals` and the sound program
  `s75_sound_wait` (`$CONSOLE:ONLY`, `PLAY` and `SOUND` at volume 0) built, ran and exited 0, and every line
  of `s75_sound_wait` answered "yes". The window programs `d16_screen_13` (`SCREEN 13`, ends in `SYSTEM`) and
  `i03_save_load` (`_SAVEIMAGE`) built, but neither ended within 30 seconds.
- **No OpenGL window opens on the runner** (probe run 47373935460, 2026-12-04). The runner has a desktop: the
  screenshot shows Finder and a QB64pe alert "Failed to initialize window". libqb's `GLUTEmu_WindowCreate`
  failed (`main-thread-gui.cpp`, `initialize_glut`), and the program then hangs in `tinyfd_messageBox`, which
  waits on `fgets` from standard input (`sample`). The machine's GPU is Apple's paravirtual one
  (`AppleParavirtGPUMetalIOGPUFamily` among the loaded images). GLFW's error text was not logged. Others
  report GLFW's NSGL "failed to find a suitable pixel format" on GitHub's macOS runners, while GLUT and SDL2
  reach Apple's software renderer there (glfw issue 2570, runner-images issue 9712; reports, not GitHub's
  documentation).
- **The cause is GLFW's request for an accelerated renderer** (`tools\macos\pixel_format.c`, run 47375828885,
  2026-12-04). The runner has one OpenGL renderer, `0x01020400`, not accelerated. A pixel format with
  `kCGLPFAAccelerated` is refused, with 4 samples or none. Without it, both are given, and draw with "Apple
  Software Renderer", OpenGL 2.1 APPLE-21.1.1. GLFW's `nsgl_context.m` always adds `NSOpenGLPFAAccelerated`
  (line 202); libqb's 4× multisampling is not the cause.
- **With the fallback, windows open on the runner** (libqb edit `d086-macos-software-renderer.edit`, applied
  to QB64pe by `tools\macos\build_qb64pe.sh`; probe run 47376794973, 2026-12-04). `d16_screen_13` and
  `i03_save_load` end with exit 0 within 10 seconds. `tools\macos\probe_window.bas` (probe run 47377341718)
  draws in `SCREEN 13`, plays a `PLAY` in its window, which holds the program as on Windows, and saves its
  screen with `_SAVEIMAGE`: the picture has the white frame, the box in color 4 (170, 0, 0), the circle and
  the text. Whether a person would see the window is not known from a runner; group 9 checks it.
- **The differential programs under QB64pe's arm64 build** (probe runs 47378418928 without and 47378431639 with
  `-f:ExtraCppFlags=-ffp-contract=off`, 2026-12-04; compared with the Windows recordings by each line's label).
  The flag changed no output of the 65 programs. `print`, `str` and `array` equal the Windows recordings. Lines
  differ in `ops` (472 whose label names `_FLOAT`, 932 others, of 44,996), `store` (14 and 28 of 2,023),
  `unary` (1 and 2 of 357) and `fold` (2,181 `_FLOAT` and 18,280 others of 43,722, most of them labels printed
  on one side only). Three causes are seen: `long double` is 64 bits on Apple's arm64, so a `_FLOAT` is a
  `DOUBLE` there (`DOUBLE FLOAT 4` of `fold/add`: -9.014415460545D+291 on Windows, 0 on macOS; `SINGLE FLOAT 8`:
  -1.1253 and -1.125299999117851); a float outside an integer type's range converts by saturating on arm64
  (`store/ubyte`, `SINGLE max`: 0 on Windows, 255 on macOS); and integer literals take other C++ types where
  `long` is 64 bits (`fold/add`, `ULONG ULONG 5`: 4294967296 on Windows, 0 on macOS). The differential programs
  have no Linux recordings, so the third is not yet shown to be Linux's too.
- **The `_FLOAT` verification programs under QB64pe's arm64 build** (record runs 47383712095 without and
  47383716815 with `-f:ExtraCppFlags=-ffp-contract=off`, 2026-12-04). The 153 programs on the workflow's branch
  that use `_FLOAT` or `##` all ran. Against what a Linux run reads (its Linux file, else Windows'), 28 differ
  without the flag and 27 with it; 26 of the 27 differ from Windows' recording too. The flag changes one
  program, `v20_a_slots`: `SQR(q) * SQR(q) - q` gives 1.23142981293689 with a fused multiply-add and 2, as on
  Windows, without one (design D7). With the flag, the 27 are:
  - 9 where `_FLOAT` is a `DOUBLE`: `v20_c_string_edges`, `v30_a_using_numbers`, `v45_a_auto`,
    `v45_a_precision`, `v45_b_funcs`, `v45_sample` (9,500 lines), `v45_x35`, `v26_x114_auto_const_accepted` and
    `v32_c_mk_cv` (`_TOSTR$` of 1/3 gives 0.3333333333333333148; `MKF$` holds a `DOUBLE`'s 8 bytes; the
    largest `_FLOAT` is `DOUBLE`'s, so no `INF` comes from it).
  - 2 where a copy of `_FLOAT` values loses some: `v41_i_float` (a whole array and a range copied to the start
    give zeros) and `v41_m_float_members` (a variable copied to a member, and back, keeps the first value only).
    QB64pe sizes a `_FLOAT` as 256 bits (`FLOATTYPE`, `source\utilities\type.bi` line 64), while `long double`
    is 8 bytes on Apple's arm64. Which copy goes wrong through that mismatch is not yet traced.
  - 3 where a float outside an integer type's range saturates on arm64: `v20_d_val` (`VAL` of 1e30 as
    `_INTEGER64` gives 9223372036854775807), `v20_f_math_edges` and `v49_a_cast` (a negative value cast to an
    unsigned type gives 0).
  - 6 where Apple's C library prints or computes otherwise: `v22_f_functions`, `v58_f01_hyperbolic`,
    `v58_f03_acosh_const` and `v20_b_result_types` differ in a last digit (`_ASIN(.5)` .5235987755982988 against
    .523598775598299); `v30_g_iif_min_max` prints `nan` where glibc prints `-nan`; and `v58_f04_atanh_const`
    equals Windows' recording, so its Linux file would be removed.
  - 2 whose text is the same and whose line ends are LF, not CRLF: `v18_h_type_members`, `v35_c_dyn_kinds`.
  - 1 that QB64pe does not compile on macOS: `v32_a_blocks`. The recording keeps no compiler output there,
    so the reason is for task 6.3.
  - 4 not yet traced: `v30_d_binary`, `v41_b_kinds`, `v52_b_math`, `v58_f06_g2d_const`.

  QB64pe also writes a `<name>_start.command` beside each program it builds on macOS. Nothing from these
  runs is in the repository; the macOS files come with task 6.3.
- **The library lines of `-z` on macOS** (task 4.3; `tools\macos\library_lines.py`, run 47548404211, 2026-12-05).
  Of the 107 verification programs that declare a library, both compilers take 47. For 46 the lines are equal, or
  differ only by `extern "C"`: QB64pe's `-z` writes `#include "externtype1.txt"`, which its build fills after `nm`
  (`v37_x68`, `v37_x70`). The one left is `v37_x27`, whose block named `""` gets a prototype from QB64pe and none
  here, as on Windows and Linux (`m7-linux` design). `v37_j_no_function` loads `./v37dll` as `libv37dll.dylib`.
- **The suites three times, and ThreadSanitizer** (task 6.5, 2026-12-05). The corpus, the verification suite
  and the compile suite each ran three times on the runner; the qbasic suite once. No program failed in one run
  and passed in another, except `v42_a_timer`, which QB64pe's macOS build fails the same way (`known.macos.list`).
  The slice list built with `-fsanitize=thread` in libqb and the program (run 47548417601) passes, 477 of 477 with
  3 known, and reports 487 data races at 65 distinct pairs of places, all in libqb, and 1,116 thread leaks (libqb's
  threads are not joined at exit). Most reported: `new_error` (`error` against `func_timer`, 82 programs), the
  text screen's memory (`display` against `printchr`), `display_frame` (`GLUT_DISPLAY_REQUEST` against `display`),
  the keyboard buffer (`keyboard_keydown` against `qbs_inkey`), and the timer thread's lists. Seven are plain
  flags, of the kind `atomic-thread-flags-*.edit` made atomic; the rest are buffers that two threads share.
  `atomic-tsan-flags-*.edit` made six of the flags atomic: `new_error`, `shell_call_in_progress`, `resize_auto`,
  `screen_last_valid`, `sleep_break` and `display_called` (`DECISIONS.md` 2026-12-05). `qbevent` stays plain,
  as the user accepted on 2026-11-20. The second run (47553137948, at ca745000) has 476 passes, 4 known failures and none other.
  The fourth is `s74_sound_queue`, listed as `varies`. It reports none of the six flags. It still finds 65
  distinct pairs, in 454 reports: 13 pairs went and 13 others came, because a race shows only when the threads
  meet at the wrong moment. The grouped report is `tools\macos\tsan-races.txt`. The races left are a
  `SOMEDAY.md` row.
- **This compiler's `_FLOAT` on macOS:** it is written as C++ `long double`, as QB64pe writes it
  (`crates\codegen-cpp`), so on Apple's arm64 it would be 64 bits, as QB64pe's is there.
- **The oldest macOS** (checked 2026-12-04, for task 8.5): `qb64rust` itself runs on macOS 11.0 and later, the
  default of Rust's `aarch64-apple-darwin` target (rustc book, "apple-darwin"). Xcode 16, whose `lldb-dap` the
  debugger needs, requires macOS 14.5 or later (Apple's "Xcode 16 release notes"); that its Command Line Tools
  need the same is a forum answer (Apple Developer Forums thread 768782). So the manual names 14.5 as the oldest
  supported. A build on an older macOS with older tools is not tested.
- **Signing.** On Apple silicon every executable must be signed at least ad hoc, and the linker does that when
  it links. A file downloaded with a browser gets the `com.apple.quarantine` attribute, and Gatekeeper then
  refuses a binary that is not notarized. `xattr -dr com.apple.quarantine` lifts it. Source: Apple Developer
  Forums threads 740680 and 857202. These are forum answers, not Apple's documentation.

Not checked, and so measured in the first task group before anything rests on them:

- whether a window opens and OpenGL draws on a hosted macOS runner;
- whether `dsymutil` is in the Command Line Tools without Xcode;
- whether VS Code's unpacking of a `.vsix` leaves the quarantine attribute on `bundle/bin/qb64rust`;
- whether QB64pe at the reference commit builds and passes its own tests on arm64;
- how `_FLOAT` behaves, since `long double` is 64 bits wide on Apple's arm64.

## Goals / Non-Goals

**Goals:**

- On an Apple silicon Mac, the compiler, the extension and the debugger do what they do on Linux, from the same
  sources and the same copy of libqb.
- Every program the suites hold is judged on macOS against QB64pe's macOS build, with as few macOS-only
  recordings as the differences need.
- Windows and Linux builds, recordings and runs do not change by a byte.

**Non-Goals:**

- Intel Macs, a universal binary, and macOS versions older than the hosted runner's.
- An Apple Developer ID, notarization, `.app` bundles and `.dmg` images.
- The two `.command` files the old compiler writes. They belong to its IDE's way of starting programs.
- Matching QB64pe's arm64 build where its result comes from the CPU or from Apple's C library (working rule 8).
- A new runtime ABI. The `SOMEDAY.md` row "Redesign the runtime ABI" names Apple silicon as one condition for
  it; D8 says how this change finds out whether that condition is real.

## Decisions

### D1: Apple silicon only (user, 2026-12-04)

The platform is macOS arm64. An Intel Mac gets the "not supported" message.

*Why:* Apple has sold no Intel Mac since 2023 (from memory, unchecked), so the teachers and hobbyists the proposal names mostly have
Apple silicon. One architecture means one CI job, one package pair and one set of recordings.

*Alternatives:* (a) x64 only, run under Rosetta 2 on Apple silicon. This is the configuration QB64pe tests,
and it avoids every arm64 question (D7, D8). But it depends on Rosetta, which Apple is winding down
(unchecked: the schedule), and it gives users a translated compiler. (b) Both. The code is the same but for
D7, D8 and the debugger's register. The cost that stays is a second CI job and two more release files. It can
be added later as a small change, and `SOMEDAY.md` gets a row for it.

*Where:* `Platform::host_is_supported` in `crates\base\src\platform.rs`.

### D2: `Platform::MacOs`, one value, treated as Linux except where named

`Platform` gets `MacOs`. `host()` returns it under `cfg!(target_os = "macos")`. Every `match` on `Platform` is
visited once: `exe_extension` (none), `pointer_bytes` (8), `host_path` (as Linux), `name` ("macOS"),
`toolchain`. Code that asks "is this Linux?" to choose the Unix form gets a helper `Platform::is_unix()`, so
that macOS is not forgotten at a call site.

*Why not a flag on `Linux`, as `qb64pe.bas` does with `MacOSX`:* the toolchain, the library lookup, the `$IF`
names and the sidecars all differ, and a separate value makes the compiler list every `match` that must
decide.

*Where:* `crates\base\src\platform.rs`; `crates\syntax\src\pp.rs` (`PpFlags`, the predefined names);
`crates\codegen-cpp\src\library.rs`; `crates\driver`.

### D3: Apple's toolchain, found through `xcrun` (user, 2026-12-04)

The build runs `xcrun -f clang++`, `xcrun -f make` and `xcrun -f nm` once and keeps the paths. If `xcrun`
fails or `xcode-select -p` names no folder, the toolchain is missing. `/usr/bin/clang++` is not started to
test for it, because on a Mac without the tools that stub opens the system's install dialog.

`toolchain install` prints the `xcode-select --install` line and exits 1, as it prints the package line on
Linux. `Tool::Objcopy` is not looked for, and `OBJCOPY` is not passed to `make`.

*Why:* it is the user's decision of 2026-10-28 for Linux applied to the next Unix: the system's compiler,
nothing downloaded. Apple's tools are one install with one name, so there is no package list to keep.

*Alternative:* a pinned LLVM download, as on Windows. It would still need Apple's SDK for the frameworks, which
only Xcode or the Command Line Tools provide, so it saves the user nothing.

*Where:* `crates\driver\src\toolchain.rs` (`find`, a `macos_missing_message`, `install`), `build.rs`
(`build_with_make`: `OS=osx`, the tool list).

### D4: `.dylib` lookup and `nm`, as `qb64pe.bas` writes them

`driver\src\library.rs` `find` gets the macOS order of the delta spec `language/external-libraries`. The
linkage of a library without a header is read from plain `nm` output, by the name with a leading `_`.
`codegen-cpp\src\library.rs` writes the Linux forms for `MacOs`.

*Fixtures:* the `v37` family needs its libraries as `.dylib` files, made with `clang -dynamiclib`. Task 4.3
finds how the Linux `.so` files of that family are made and adds the macOS step beside it.

### D5: The debugger: `xcrun -f lldb-dap`, a `.dSYM`, and `w0`

- `qb64rust dap` starts the `lldb-dap` that `xcrun` names. There is no version to choose between, as there
  is on Ubuntu.
- On macOS the linker leaves DWARF in the object files and writes only a map to them into the executable. The
  build cache may remove or replace those objects. So a debug build runs `dsymutil <exe>` after the link, which
  collects the DWARF into `<exe>.dSYM`. `lldb` finds a `.dSYM` beside its executable by itself.
- `FIRST_ARG` becomes a function of the platform and the architecture: `$w0` on arm64.

*Where:* `crates\dap\src\lib.rs`; `crates\driver\src\build.rs` (after the link of a debug build), `main.rs`.

### D6: Recordings fall back from macOS to Linux to the shared file

The runner reads `<name>.macos.output`, else `<name>.linux.output`, else `<name>.output`.

*Why:* the old compiler treats macOS as Linux. Most of what differs from Windows (comma zones on the console,
"Press enter to continue", `/` in paths, no version information) should be equal on both. With a two-step
fallback, the Linux sidecars (16 in the corpus and 62 in the verification suite when `m7-linux` was built)
serve macOS too, and a macOS file is written only
for what macOS alone does: `_OS$`, the `$IF` names, the C library's text for a few floats, the frameworks.

*Risk:* a Linux sidecar that records a `g++` evaluation order would be wrong for `clang++`. The spec fixes the
order to the Windows build's on every platform, so such a sidecar is replaced by a macOS file, or the program
is fixed.

*Where:* `tools\legacy_tests\run_legacy_tests.py` (`platform_sidecar`, the lists, the check for a sidecar that
adds nothing), with its unit tests.

### D7: No fused multiply-add on arm64

Program code and libqb are compiled with `-ffp-contract=off` on macOS arm64.

*Why:* clang may fuse `a * b + c` into one instruction on arm64, which rounds once where x86-64 rounds twice.
The numeric rules of this project are fixed by its numeric-semantics spec and its differential programs, and a
program should print the same digits on a Mac as on Windows. Working rule 8 says to take the well-defined
value where QB64pe's result comes from the CPU. If QB64pe's arm64 build prints other digits, that is a
`DIVERGENCES-QB64PE.md` row.

*Unchecked:* clang's default for `-ffp-contract`. The first task measures whether the flag changes any output.

*Where:* `crates\driver\src\build.rs` (`CXXFLAGS_EXTRA` on the make line).

### D8: The suites decide whether the runtime holds on ARM

libqb's flags between threads are atomic already. Nothing else is changed for ARM in advance. The whole
suites run on the arm64 runner three times. A failure that comes and goes there, and never on x86, is read as
a memory-order fault until shown otherwise, and is fixed with an edit under `tools\libqb\edits\`. One run is
built with ThreadSanitizer (`-fsanitize=thread`) over the slice list, to find races the suites pass by luck.

*Why not redesign first:* `studies\37` measured that none of the three ABI concerns shows as a failure a user
meets. Apple silicon is the first place where one could. Measuring costs three runner runs.

### D9: Built and measured on hosted runners (user, 2026-12-04)

There is no Mac in the project. Development goes through a workflow started by hand, `macos-suites.yml`, with
inputs for the suite, the list and the mode (`run` or `record`). It builds `qb64rust`, and for recording
builds QB64pe from the reference commit in a scratch folder (`tools\macos\build_qb64pe.sh`, the twin of
`tools\linux\build_qb64pe.sh`). It uploads the logs, and in `record` mode the new sidecars, as an artifact.
Claude fetches the artifact with `gh run download`, scans it for the runner's paths (human rule 2), and puts
the files into the repository.

*Cost:* each round trip is a runner job, so a fix that takes a minute on the host takes ten or more. The
work is ordered so that most of it is unit-tested on Windows first (D2, D3, D4 and D6 are all testable by
value, as the Linux rules are), and the runner is used for what only a Mac can show.

*What a runner cannot show:* how the window looks and behaves, sound, the keyboard's Command key, and the
VS Code debugger in a person's hands. That is one session by a person with a Mac, with a written checklist
(task group 9). Neither the change nor a release waits for it; the checklist is in `TODO-HUMAN.md` (user,
2026-12-05).

### D10: Packages, unsigned (user, 2026-12-04)

`release-vsix.yml` gets a `macos` job on `macos-15`. It builds the release binary, packages
`qb64rust-darwin-arm64-<version>.vsix` (`npm run package:macos`) and
`qb64rust-macos-arm64-<version>.tar.gz` (`package_download.py --platform macos-arm64`), and checks both. The
publishing job needs all three.

The binary has the linker's ad hoc signature only. The manual gives the quarantine command for the download.
Programs a user builds are linked on their own Mac and run there without any step. A program sent to another
Mac meets the same quarantine; the manual says so.

*Alternative:* an Apple Developer ID. It removes the quarantine step and the warning. It costs a yearly fee
(about 99 US dollars, unchecked), puts a certificate into the repository's secrets, and adds a notarization
step to each release. It can be added later without changing anything else here.

## Risks / Trade-offs

- **[QB64pe's arm64 build is not the one QB64pe tests]** → Where its result looks like a fault of the old
  compiler on arm64, compare with the Linux recording before recording it. A fault gets a divergence row, not
  a sidecar.
- **[No window on a hosted runner]** → Task 1.3 measures it first. If no window opens, window programs are
  judged on macOS only by the person's session, the suites run their console programs, and the proposal goes
  back to the user before more is built.
- **[Slow round trips]** → See D9. The tasks name what is tested on the host.
- **[A race that only shows on ARM]** → D8.
- **[`_FLOAT` on arm64]** → `long double` is 64 bits there. Task 1.4 runs the `_FLOAT` verification families
  first. If they fail, the change stops and the result goes to the user: it would need the software `_FLOAT`
  on this platform, which is a design of its own. *Answered 2026-12-04:* they differ, and the user chose a
  64-bit `_FLOAT` on macOS, as QB64pe's build there has (`DIVERGENCES-QB64PE.md` D-087).
- **[Apple removes OpenGL]** → It is deprecated since macOS 10.14 and still shipped. QB64pe has the same
  exposure. Nothing is done here.
- **[A third set of sidecars to keep]** → D6 keeps it small. The check that a sidecar adds something stops it
  growing by copies.
- **[Runner minutes]** → Task 1.1 checks what the plan charges before any long run.

## Migration Plan

Nothing changes on Windows or Linux. The macOS packages first appear in the release whose merge carries this
change. `docs\rules\release.md` then names six files; its clean-machine check gets a macOS line that a person
with a Mac does, or the release notes say it was skipped.

## Questions the user answered

The user answered all four on 2026-12-04, each as recommended: "Apple silicon", "yes", "yes", "unsigned". The
second question also asked who has the Mac for the session of task group 9; that part has no answer yet and
is asked again at task 9.1. The panel here is the usual five roles and a macOS release engineer, added
because signing, Gatekeeper and Apple's toolchain are the parts no other role covers.

1. **Which Macs: Apple silicon only, Intel too, or Intel only under Rosetta?** (D1)
   - Pragmatic engineer: Apple silicon only. Add Intel when someone asks.
   - QB64 engineer: QB64pe releases an Intel build only, so some QB64 users on old Macs exist. They can stay
     on QB64pe until the second package comes.
   - Compiler engineer: arm64 is where the real questions are (D7, D8, `_FLOAT`). Answer them now.
   - Rust engineer: both targets build from one source; the cost is CI and release files, not code.
   - Test engineer: one architecture, one set of recordings. Two doubles the macOS runs.
   - macOS release engineer: arm64. A new tool shipped Intel-only in 2026 looks abandoned.
   - **Recommendation: Apple silicon only.**
2. **Is building and testing on GitHub's runners acceptable, with one session on a real Mac before the
   release? And who has the Mac?** (D9)
   - Test engineer: acceptable for the suites, which are judged by text and screen state. Not enough for the
     window and the debugger.
   - Pragmatic engineer: yes, and stop after task group 1 if the runner cannot open a window.
   - macOS release engineer: someone must run the `.vsix` on a real Mac before it is announced.
   - **Recommendation: yes, with the person's checklist as a release condition.**
3. **Apple's own toolchain with nothing downloaded?** (D3) All roles agree, as on Linux.
   **Recommendation: yes.**
4. **Unsigned at first, or an Apple Developer ID from the start?** (D10)
   - macOS release engineer: for teachers, a Gatekeeper warning is a real barrier. Sign before promoting it
     to schools.
   - Pragmatic engineer: unsigned first. The `.vsix` route may not meet the quarantine at all (unchecked,
     task 1.5), and the fee and the certificate are the user's.
   - **Recommendation: unsigned in this change, with a `SOMEDAY.md` row for signing that names the revival as
     its reason.**

## Open Questions

- Whether the wasm target's SDK is found on macOS as on Linux. It is tried in task group 8 and listed as not
  supported if it needs more than a path.

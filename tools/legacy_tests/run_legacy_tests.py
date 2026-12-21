#!/usr/bin/env python3
"""Windows-friendly runner for the QB64pe test suites.

Re-implements tests/compile_tests.sh, tests/qbasic_tests.sh, tests/format_tests.sh and
tests/add_prefix_test.sh from the QB64pe repository so they can run without bash. It works with any compiler
that accepts the qb64pe command line (-x, -y, -q, -m, -o, -f:...), so the same runner
can measure the old compiler (baseline) and, later, the new one.

Rules followed from compile_tests.sh:
  * every *.bas under tests/compile_tests is a test; category = parent folder
  * <name>.err present      -> compile must fail, no exe, compiler stdout == .err
  * <name>.output present   -> compile, run, merged stdout+stderr == .output
  * neither                 -> compile only
  * sidecars: .flags, .noprompt, .compile-from-base, .<os>.license
  * internal/temp is emptied before each compile
  * output comparison ignores trailing LF / CRLF line endings
Rules followed from format_tests.sh:
  * every *.bas under tests/format_tests is a source; <name>.flagmap lists one
    variant per line: <expected file> <compiler flags...>
  * each variant: qb64 -y -m <flags> <name>.bas -o <out>, run in the test's folder;
    must succeed, write the output, and match the expected file with all CRs
    removed and trailing newlines ignored
Rules followed from add_prefix_test.sh (--suite addprefix):
  * build internal/support/converter/AddPREFIX.bas, run it on a copy of
    tests/converter_tests/addprefix.bas (it rewrites the file in place), and compare
    the copy with addprefix.output, trailing newlines ignored
For a compiler other than qb64pe (both the compile and the corpus suite), an .err program passes
when the compile fails, writes no exe and the compiler's last line is its error summary with at
least one error not marked "not supported yet" ("2 errors (1 not supported yet)"); the .err text
is not compared.
The corpus suite (tests/corpus of this repo, recorded with the old compiler; no bash original):
  * every *.bas under <corpus-root>/<group>/ is a test; it has exactly one of
    <name>.output (compile, run, merged stdout+stderr == .output),
    <name>.err (compile must fail, no exe, compiler stdout == .err ignoring CRs) or
    <name>.norun (compile only, the exe is never started; the file holds the reason)
  * the .bas is copied into a fresh folder <results>/corpus/<group>-<name>/ and compiled
    there with -q -m -x only; the exe runs there with no arguments, stdin from the null
    device, QB64PE_NOPROMPT=y (or the contents of <name>.noprompt, e.g. 'continue') and a 60 s
    timeout; the folder is deleted on a pass
  * <name>.stdin: the exe's stdin is a copy of that file, byte for byte, instead (for programs
    that read the console with INPUT or LINE INPUT), when checking and when recording
  * <name>.normalize: one rule per line, <regex><TAB><replacement> ('#' lines are comments),
    applied in order to each line of the actual output before comparing or recording
  * <name>.exitcode (beside an .output): the exit code the run must end with, in decimal as the
    process reports it (END n, SYSTEM n); without it, 0. --record writes it when the code is not
    0 (the two runs must agree) and removes it when the code is 0
  * <name>.screen (beside an .output): a screen program. It is built with tools/screen/screen_state.cpp
    on the link line (-f:ExtraLinkerFlags=) and run with QB64_SCREEN_STATE naming a file in the
    results folder; the state of the screen it writes there at exit must equal .screen (CRLF as
    LF), and a run that writes none fails. <name>.keys, when present, is given to it as
    QB64_SCREEN_KEYS (the keys it reads); a .keys without a .screen is an error in the test.
    --record writes .screen when both runs wrote equal states
  * <name>.<script>.keys beside a screen program <name>.bas: a script of it (spec testing/screen-state,
    "Scripts of a screen program"), a test of its own named <group>/<name>.<script>, judged by its
    own <name>.<script>.screen, .output and other sidecars by the rules for a screen program, and
    run from <name>.bas with <name>.files. The tests of one program share one build in a run
    (<results>/<group>-<name>-build/). --glob, --list, --record, --pass-cache and --check-list
    take the test name. A script without its .screen fails at stage "expected" (--record writes it)
  * --full-states <group>/<name>[.<script>]: that test's `digest` steps write full states
    (QB64_SCREEN_DIGEST_AS_STATE=1), kept in the results folder to look at; the test fails at stage
    "screen" with their file named, as its states are not compared
  * --coverage <file> (qb64rust): every program is built with --coverage and each run's counts
    (QB64RUST_COVERAGE, a file in the results folder) are appended to <file> once it has passed
    or failed, one record per run (tools/coverage); not with --record. The verification and
    compile suites take it too (OpenSpec change m4-coverage-review). With --pass-cache a pass
    keeps its record, which a program served from the cache adds (OpenSpec change merge-pass-cache)
  * --libqb-coverage <file> (qb64rust, Windows): every program is built with --libqb-coverage,
    libqb into a folder of objects of its own in libqb/build (OpenSpec change libqb-build-folder), and each
    run's counts of libqb's code (LLVM_PROFILE_FILE, files in the results folder) are turned by
    the toolchain's llvm-profdata and llvm-cov into one record, appended to <file>
    (tools/coverage/libqb_lcov.py); a run that wrote none gives a record that says so. Corpus,
    verification and compile; not with --record or --pass-cache; combines with --coverage. Such
    a run does not stand for a run of a pass list (OpenSpec change libqb-coverage)
  * --trace-values <file> (qb64rust): every program is built with --trace-values and each run's
    record of its variables' values (QB64RUST_TRACE, a file in the results folder) is appended
    to <file>, as --coverage appends the counts; the two combine. A program must give the
    output recorded for the build without the option (OpenSpec change value-trace). Such a
    run does not stand for a run of a pass list
  * --call-trace (qb64rust): every program is built with --call-trace, and the `Call stack:`
    block of each runtime error is cut from its output before the compare, so a program must
    give the output recorded for the build without the option (OpenSpec change call-trace).
    Corpus, verification and compile; not with --record or --pass-cache. Such a run does not
    stand for a run of a pass list
  * --sanitize address (qb64rust): every program is built with --sanitize address, so its own
    C++ runs under AddressSanitizer, and must give its recorded output. Each report goes to a
    file `sanitizer.<process>` in the results folder; the run prints each and fails when there
    is one. libqb's log is left off, so a program with a recorded <name>.log.txt fails at the
    stage "log" (sanitizing). Corpus, verification and compile; not with --record or
    --pass-cache. Such a run does not stand for a run of a pass list
  * <name>.files: a folder of data files the program reads (the pictures a game loads with
    BLOAD). Everything in it is copied into the program's folder before it is compiled, with
    either compiler, when checking and when recording; beside an .err or a .norun it is an
    error in the test
  * every run (also in the compile suite) has QB64RUST_DIVERGENCES naming a fresh file in the
    results folder, where a program built by the new compiler writes D-0nn the first time it takes
    the path of that row of DIVERGENCES-QB64PE.md; when checking, a row that <name>.divergences (one
    D-0nn per line, '#' starts a comment) does not list fails the program (stage "divergences").
    A compile-suite program's sidecar is tests/upstream/divergences/<category>/<name>.divergences
  * --record compiles once, runs twice, and writes .output (or .err for a failed compile)
    only if both normalised runs are equal; otherwise the program is reported
    non-deterministic and nothing is written. With a compiler other than qb64pe, a failed compile
    is recorded only when it is a rejection by the rule above (not a crash or a failed C++ build)
  * --cpp-opt adds -f:OptimizeCppProgram=true and compares against the same files
  * --list <file> runs only the programs named in the file: one <group>/<name> per line
    (no .bas), '#' starts a comment; also for --suite compile, with <category>/<name>
    (e.g. tests/upstream/pass.list); a list that names no program runs nothing and passes
    (a list whose programs --category or --glob leave out is still an error)
The verification suite (verification/ of this repo; verification/run.sh only starts it). With qb64pe
it records, with any other compiler it compares (verification_compare). Recording:
  * the programs named on the command line (no .bas), or every *.bas of the folder, are compiled
    where they are with qb64pe -x -q -m, so that their included files are found; <name>.exe is
    written beside the program and runs there with stdin from the null device (or <name>.stdin),
    QB64PE_NOPROMPT=y (or the contents of <name>.noprompt), a 60 s timeout and no key-press helper
  * writes <name>.compile.txt (the compiler's stdout and stderr, then "exit=<code>") and
    <name>.out.txt (the program's stdout and stderr, "(timed out after 60 s)" after a timeout, then
    "exit=<code>"; or "(not compiled)" when there is no exe), and prints the latter
  * the run's log goes to a file (QB64PE_LOG_HANDLERS=file); when it holds entries of scope QB64 (the
    program's own: _LOGINFO and the rest), they are written to <name>.log.txt with their stack frames,
    without timestamps and frame addresses, the folder masked (program_log); else a stale one is removed
  * exit codes are written as Git Bash reports them (bash_exit_code): the files were recorded by a
    shell script and stay comparable. One program at a time
  * <name>.root: what the program finds in the compiler's own folder, one path relative to verification/
    per line ('#' starts a comment). A file ($EXEICON, $EMBED) is copied to the same path under the
    compiler's folder for the compile and removed after, with the folders it made (a file already there,
    or a listed file that is missing, is an error before anything is copied). A folder (v58_root, holding
    libraries/ for $USELIBRARY; at most one) is the compiler's folder itself: the program is recorded with
    qb64pe.exe in a copy of the release under <results>/../qb64pe-root/<folder>/ (a copy of the clone's
    qb64pe.exe, Makefile and settings/, a directory junction internal to the clone's, and the folder's
    contents), made again when the clone's qb64pe.exe, Makefile, settings or the folder change (a stamp,
    root-stamp.txt), so
    that nothing is written into the clone but what every compile writes into internal/temp. The compare
    copies files and folder alike under <results>/verification/<name>/root/ and gives qb64rust that folder
    as --include-root
Comparing (tests/verification/README.md; spec testing/verification-suite):
  * each program is compiled with -x -q -m in a fresh folder <results>/verification/<name>/ holding the
    program, its .stdin and .noprompt and the support items of its family, of no family, and of another
    family that its source names (verification_support); nothing is written into verification/
  * it runs as recorded, through press_any_key.py --no-keys --hidden-desktop: stdin from the null
    device or the .stdin, the recorded QB64PE_NOPROMPT, a 60 s timeout, no key presses
  * "(not compiled)" passes on a rejection by the rule above; any other recording passes when the run's
    verification_text (the folder masked, the exit= line as Git Bash writes it) equals it, CRLF as LF,
    after tests/verification/normalize/<name>.normalize on both sides; no <name>.out.txt fails
  * the run's program_log equals <name>.log.txt, or is empty when there is none; else the stage "log"
  * the trace of divergences as in the corpus, the sidecar tests/verification/divergences/<name>.divergences;
    a program of tests/verification/known.list that fails is a known failure (KFAIL)
  * --list (one name per line), --jobs, --build-cache, --pass-cache and --check-list as for the corpus
The format-corpus suite (the format oracle, tests/format/README.md; spec testing/format-oracle). With qb64pe
it records, with any other compiler it compares (format_corpus_test):
  * recording: every *.bas (any case of the suffix) without an .err beside it in tests/corpus,
    tests/upstream/compile_tests, tests/snippets and tests/programs is formatted with
    -y -m and QB64pe's six layout defaults as -f: settings (FORMAT_DEFAULTS), in its own folder (a
    corpus program with <name>.files in a fresh folder holding the program and those files; an
    upstream program in the clone's tests/compile_tests, as the compile suite builds it); the
    output is written to tests/format/<set>/<path within the set> unless what is there equals it with
    line endings taken as LF. A failed format writes nothing. One program at a time, the clone's
    lock held
  * comparing: every recording under tests/format is formatted from its source in the same way
    (upstream with --include-root tests/upstream/root); it passes when the exit code is 0 and the
    output equals the recording with line endings taken as LF, or when it differs and the
    recording's <name>.divergences names a row of DIVERGENCES-QB64PE.md. Nothing is written into
    tests/format. --jobs, --category (a set) and --glob apply
  * the other layout settings (m5b-format-settings): each program tests/format/settings.list names
    (<set>/<path within the set>, '#' comments) is also recorded and compared under each variant of
    FORMAT_VARIANTS, the defaults with that one setting in place (format_flags), at
    tests/format/settings/<variant>/<set>/<path>; the folder name is the -f: setting. A listed program
    with no default recording fails, naming the line of the list; a compare fails on a variant not
    recorded, or on a recording the list does not name. --category <set> takes that set's variants too
Speed (corpus and compile suites; the C++ build is most of each program's time):
  * --jobs N runs N programs at a time, after the first one alone (it builds any libqb object the
    clone lacks); results are printed as they finish. Compile tests of one folder run (not build)
    one at a time, since it is their working folder. --record runs one at a time. With qb64rust a
    program that fails beside other builds runs again alone after them and both outcomes are
    reported; a pass alone fails the run unless the program is timing-sensitive (timing_sensitive).
    A program with a <name>.alone sidecar runs after the others, one at a time
  * runs of qb64rust share the clone's lock, so two of them (the corpus and the compile suite, say)
    run side by side; a run of qb64pe in the clone has it alone (clone_lock.py)
  * --jobs N with qb64pe (corpus suite only): qb64pe builds inside its own folder (internal/temp,
    and the libqb objects in internal/c), so each worker compiles with a private copy of the
    compiler under --copies-dir (default target/qb64pe-copies/w1..wN, about 800 MB each: qb64pe.exe,
    the Makefile, internal/, settings/). Nothing is shared between workers and a copy compiles one
    program at a time. A copy is made again when the clone's qb64pe.exe, Makefile or internal/c
    differ from what it was made from. A program that fails runs again alone in the clone and both
    outcomes are reported. With one job, and for --record, the clone itself compiles, as before
  * --build-cache DIR reuses an executable when a program's C++ build has exactly the inputs of an
    earlier one (QB64RUST_BUILD_CACHE, crates/driver/src/build.rs: the fragments, qbx.cpp, the
    Makefile, the options and every file of the clone's internal/c that no build writes, by size
    and time); the program is still compiled by qb64rust, run and compared. For local runs (e.g.
    target/build-cache, about 2.4 MB per program); CI builds every program. At the run's end the
    entries used longest ago are removed down to --build-cache-limit GB (default 10)
  * a run of qb64rust compiles with a copy of it, made at its start under target/test-bin/<hash>
    (compiler_copy.py), so that a build during the run changes nothing the run reads; the line
    "[compiler] <path> sha256 <hash> started <time>" names it, and the results file names the
    compiler as given
Differences from the bash runners (all deliberate):
  * .err and .license comparisons ignore CR characters (line-ending normalisation)
  * .output comparison treats CRLF as LF (bare CR still significant); the bash
    runner relies on git converting expected files to CRLF on Windows checkouts
  * per-test timeouts so a hung program cannot stall the run; on timeout the whole
    process tree (compiler, make, C++ compiler, test program) is killed
  * tests listed in known_failures.txt are reported as KFAIL and do not fail the run
"""

from __future__ import annotations

import argparse
import atexit
import bisect
import concurrent.futures
import contextlib
import fnmatch
import functools
import glob
import hashlib
import json
import os
import queue
import re
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import threading
import time
from collections.abc import Callable
from dataclasses import asdict, dataclass
from pathlib import Path

from clone_lock import (
    BUSY_EXIT,
    CLONE_BUSY,
    clear_temp,
    clone_lock_kind,
    lock_clone,
    lock_folder,
    name_objects_lock,
)
from compiler_copy import header, run_copy
from digest import file_sha256, framed
from mask import mask_folder
from mesa_dlls import link_opengl

# The records of --libqb-coverage, shared with the report (tools/coverage/libqb_coverage.py).
sys.path.append(str(Path(__file__).resolve().parents[1] / "coverage"))
import libqb_lcov  # pylint: disable=wrong-import-position,import-error

COMPILE_TIMEOUT = 900  # seconds; first compiles build libqb for each feature set
RUN_TIMEOUT = 120
CORPUS_RUN_TIMEOUT = 60
# Linked into every screen program of the corpus (tools/screen/README.md).
SCREEN_STATE_SOURCE = Path(__file__).resolve().parent.parent / "screen" / "screen_state.cpp"
# Runs a window program of the wasm target in headless Chrome (tools/wasm/README.md).
BROWSER_LAUNCHER = Path(__file__).resolve().parent.parent / "wasm" / "browser.mjs"
VERIFICATION_RUN_TIMEOUT = 60
# What holds the new compiler to the verification programs (tests/verification/README.md): pass.list, known.list
# and the sidecars divergences/<name>.divergences and normalize/<name>.normalize.
VERIFICATION_LISTS = Path(__file__).resolve().parents[2] / "tests" / "verification"
# macOS (OpenSpec change m8-macos, design D6): judged by its own sidecars, else Linux's, else the shared recording.
MACOS = "macos"
# The platform a run judges by (--platform, OpenSpec change m7-linux, design D6): the host by default.
HOST_PLATFORM = "windows" if os.name == "nt" else (MACOS if sys.platform == "darwin" else "linux")
# The extension of a program's executable on the host: none off Windows, as qb64pe and qb64rust name them
# there (qb64pe on Linux drops an ".exe" given with -o).
EXE = ".exe" if os.name == "nt" else ""
# The old compiler's executable in its folder (a Linux one built by tools/linux/build_qb64pe.sh).
QB64PE = f"qb64pe{EXE}"
# The recorded files a Linux sidecar can stand for (spec testing/golden-corpus, "Recordings per platform").
PLATFORM_SUFFIXES = (".out.txt", ".output", ".err")
# The known list of a suite on Linux beside its folder (same format as tests/verification/known.list):
# <name><TAB><reason>, where a reason starting with "windows" skips the program there.
LINUX_KNOWN = "known.linux.list"
# The known list of a suite on macOS, beside its known.linux.list, in the same format: on macOS it adds to the Linux
# list, as known.wasm.list does for the wasm target.
MACOS_KNOWN = "known.macos.list"
# The verification programs whose QB64pe macOS result is not recorded: this compiler gives the Windows and Linux result
# there, which its run on macOS is judged by (m8-macos task 6.3; the user, 2026-12-05). <name><TAB><cause>, as
# known.list. --record --platform macos writes no .macos.out.txt for them.
MACOS_UNRECORDED = "unrecorded.macos.list"
# The wasm target (OpenSpec change wasm-console, design D7): built with `--target wasm` into <name>.js and
# <name>.wasm, run by the Emscripten SDK's Node, and judged as Linux, by Linux's recordings and lists.
WASM = "wasm"
# The known list of a suite for the wasm target, beside its known.linux.list, in the same format. Every reason
# starts with a word of WASM_REASONS (spec testing/golden-corpus, "The wasm known list"); a program listed with one
# of WASM_SKIPPED is skipped, not built.
WASM_KNOWN = "known.wasm.list"
# The reason window went with the OpenSpec change wasm-window: a program without $CONSOLE:ONLY runs in a page.
WASM_REASONS = ("target", "float", "clib", "width", "node", "varies", "open")
WASM_SKIPPED = ("target",)
# The SDK whose Node runs a wasm program (set by tools/check in the suites VM).
EMSDK_ENV = "QB64RUST_EMSDK_ROOT"


# ALSA's null device, for the programs run on Linux (design D6 of m7-linux).
ALSA_NULL = Path(__file__).resolve().parents[1] / "linux" / "asound-null.conf"


@functools.cache
def empty_runtime_dir() -> str:
    """An empty folder of this run, made once and removed when the runner exits. It is the XDG_RUNTIME_DIR of
    every program on Linux, so that libpulse finds no server socket in it."""
    path = tempfile.mkdtemp(prefix="qb64rust-runtime-")
    atexit.register(shutil.rmtree, path, ignore_errors=True)
    return path


def program_env(linux: bool = os.name != "nt") -> dict[str, str]:
    """The environment a compile and a program run in. It is this process's environment, with the sound
    device fixed on Linux. ALSA_CONFIG_PATH names ALSA's null device, unless it is set already.

    No PulseAudio server is reachable. PULSE_SERVER is cleared. XDG_RUNTIME_DIR names an empty folder of
    this run, as tools/linux/run.sh does. In WSL the usual folder holds WSLg's socket
    (/run/user/<uid>/pulse/native), and libpulse finds it there even without PULSE_SERVER; the program
    would then play on the host's speakers at 44100 Hz, where CI has 48000.

    So a program meets the same device when recorded and when run, on any machine (WSLg's server, a card
    or none), and prints none of ALSA's complaints about a missing card."""
    env = dict(os.environ)
    if linux:
        env.setdefault("ALSA_CONFIG_PATH", str(ALSA_NULL))
        env.pop("PULSE_SERVER", None)
        env["XDG_RUNTIME_DIR"] = empty_runtime_dir()
    return env


def noprompt_of(folder: Path, name: str) -> str:
    """The QB64PE_NOPROMPT a program runs with: the text of <name>.noprompt in folder, else "y"."""
    np_file = folder / f"{name}.noprompt"
    return np_file.read_text(encoding="latin-1").strip() if np_file.is_file() else "y"


def run_env(noprompt: str, log: Path) -> dict[str, str]:
    """The environment a program of the compile suite or the corpus runs in: program_env, with
    QB64PE_NOPROMPT set to noprompt and the runtime's log of the program's and libqb's scopes sent to log."""
    env = program_env()
    env["QB64PE_NOPROMPT"] = noprompt
    if not sanitizing(env):
        env.update(
            {
                "QB64PE_LOG_HANDLERS": "file",
                "QB64PE_LOG_SCOPES": "qb64,libqb,libqb-image,libqb-audio",
                "QB64PE_LOG_FILE_PATH": str(log),
            }
        )
    return env


def sanitizing(env) -> bool:
    """Whether `env` is a --sanitize run's (sanitizer_setup). Such a run leaves libqb's log off. With the log on,
    libqb writes a stack trace for each runtime error, and reading the debug information of a sanitizer build for
    each trace takes so long that a program raising a few hundred errors passes its time limit
    (verification/v98_d1_ways_out: 0.3 s without the log, over 60 s with it). So a program with a recorded
    <name>.log.txt fails such a run at the stage "log"."""
    return SANITIZER_LOG in env.get("ASAN_OPTIONS", "")


def read_if_file(path: Path) -> bytes | None:
    """The bytes of path, or None when there is no such file (a part of a pass key, pass_key)."""
    return path.read_bytes() if path.is_file() else None


# libqb's own words that differ by platform, Linux's then Windows': END with the window hidden and the console
# shown prints "Press enter to continue" on Linux, "Press any key to continue" on Windows (libqb.cpp, one branch per
# #ifdef). On Linux a program's output is judged with Windows' words, so that one recording holds for both and the
# corpus needs no sidecar for each program that ends with END (design D6 of m7-linux, "Risks").
LINUX_WORDS = ((b"Press enter to continue", b"Press any key to continue"),)


def judged_as(platform: str) -> str:
    """The platform whose recordings and rules judge a run: Linux for the wasm target, under which libqb takes its
    Unix branches (design D7 of wasm-console); else the platform itself."""
    return "linux" if platform == WASM else platform


def is_unix(platform: str) -> bool:
    """Whether libqb takes its Unix branches on platform, so that Linux's rules judge it: Linux, the wasm target
    and macOS, which the old compiler treats as Linux (design D6 of m8-macos)."""
    return judged_as(platform) in ("linux", MACOS)


def exe_path(folder: Path, name: str, platform: str) -> Path:
    """The file a build writes: <name>.js for the wasm target (its .wasm file beside it), else the executable."""
    return folder / f"{name}.js" if platform == WASM else folder / f"{name}{EXE}"


def target_args(platform: str) -> list[str]:
    """The compile line's target: `--target wasm` for the wasm target, nothing for the host."""
    return ["--target", WASM] if platform == WASM else []


def built_files(exe: Path, platform: str) -> set[str]:
    """The names of the files a build wrote, which the folder of a run keeps (reset_folder)."""
    if platform == WASM:
        return {exe.name} | {exe.with_suffix(s).name for s in (".wasm", ".html", ".data")}
    return {exe.name}


@functools.cache
def wasm_node() -> Path:
    """The Node of the Emscripten SDK that QB64RUST_EMSDK_ROOT names: node/<version>/node.exe on Windows,
    node/<version>/bin/node elsewhere. Exits the run with a message when there is none."""
    root = os.environ.get(EMSDK_ENV)
    rel = "node.exe" if os.name == "nt" else "bin/node"
    found = sorted(Path(root).glob(f"node/*/{rel}")) if root else []
    if not found:
        raise SystemExit(
            f"--platform wasm runs the programs with the Node of the Emscripten SDK: set {EMSDK_ENV}"
        )
    return found[0]


# The detail of a window program of the wasm target that was built but not run, where browser.mjs finds no Chrome
# or Edge.
BROWSER_SKIP = (
    "not run: a window program of the wasm target runs in Chrome or Edge (tools/wasm/browser.mjs), and neither is "
    "found here"
)


@functools.cache
def browser_found() -> bool:
    """Whether tools/wasm/browser.mjs finds a Chrome to run a page in (its --find-chrome), asked once a run."""
    try:
        found = subprocess.run(
            [str(wasm_node()), str(BROWSER_LAUNCHER), "--find-chrome"],
            capture_output=True,
            timeout=60,
        )
    except (OSError, subprocess.TimeoutExpired):
        return False
    return found.returncode == 0


def browser_skipped(exe: Path, platform: str) -> bool:
    """Whether a built program is a page (a window program of the wasm target) with no Chrome to run it in."""
    return platform == WASM and exe.with_suffix(".html").is_file() and not browser_found()


def run_line(exe: Path, platform: str) -> list[str]:
    """How a built program is started: for the wasm target `node <name>.js`, or for a window program, which the
    build gave a page, `node tools/wasm/browser.mjs <name>.html` (OpenSpec change wasm-window); else the
    executable."""
    if platform != WASM:
        return [str(exe)]
    page = exe.with_suffix(".html")
    if page.is_file():
        return [str(wasm_node()), str(BROWSER_LAUNCHER), str(page)]
    return [str(wasm_node()), str(exe)]


def platform_neutral(data: bytes, platform: str) -> bytes:
    """A program's output with LINUX_WORDS made Windows' on Linux and macOS; as it is on Windows."""
    if is_unix(platform):
        for linux, windows in LINUX_WORDS:
            data = data.replace(linux, windows)
    return data


def exit_code_on(platform: str, code: int) -> int:
    """The exit code a process ending with a recorded code reports on platform: on Linux its low 8 bits
    (END -1, recorded as Windows' 4294967295, ends with 255), so that one .exitcode holds for both."""
    return code & 0xFF if is_unix(platform) else code


def platform_of(args) -> str:
    """The platform a run judges by: --platform, else the host."""
    return getattr(args, "platform", None) or HOST_PLATFORM


def platform_sidecar(path: Path, platform: str) -> Path:
    """<name>.<platform>.<ext> for a recording <name>.<ext> (.output, .err, .out.txt)."""
    for suffix in PLATFORM_SUFFIXES:
        if path.name.endswith(suffix):
            return path.with_name(f"{path.name[: -len(suffix)]}.{platform}{suffix}")
    raise ValueError(f"no platform sidecar for {path.name}")


def linux_sidecar(path: Path) -> Path:
    """<name>.linux.<ext> for a recording <name>.<ext> (.output, .err, .out.txt)."""
    return platform_sidecar(path, "linux")


def sidecar_platforms(platform: str) -> tuple[str, ...]:
    """The sidecars a run on platform reads, first first: on macOS its own then Linux's (design D6 of m8-macos), on
    Linux and the wasm target Linux's, on Windows none."""
    return {"linux": ("linux",), MACOS: (MACOS, "linux")}.get(judged_as(platform), ())


# The platform whose files a recording on Linux or macOS is compared with: a sidecar is written only where the result
# differs from what would be read without it.
BELOW = {"linux": "windows", MACOS: "linux"}


def judged_pair(path: Path, other: Path | None, platform: str) -> tuple[Path, Path | None]:
    """path and other (a program's .output and .err, in either order) as platform reads them: the sidecars of the
    first platform of sidecar_platforms with a sidecar of either kind, so that the shared file of the other kind is
    not read; else the shared files."""
    for p in sidecar_platforms(platform):
        side, other_side = platform_sidecar(path, p), platform_sidecar(other, p) if other else None
        if side.is_file() or (other_side and other_side.is_file()):
            return side, other_side
    return path, other


def expected_file(path: Path, platform: str) -> Path:
    """The recording a program is judged by on platform: on macOS its macOS sidecar, else its Linux sidecar, on Linux
    its Linux sidecar, when there is one; else the recording shared by all platforms. On Windows always the shared
    one (the sidecars are never read there), and Linux never reads a macOS file. The wasm target is judged as Linux
    (judged_as)."""
    return judged_pair(path, None, platform)[0]


def load_linux_list(path: Path, suite: str) -> dict[str, str]:
    """Reads a suite's known.linux.list into {"<suite>:<name>": reason} (empty if there is none):
    <name><TAB><reason> per line, '#' lines and blank lines skipped. A row with no tab, no reason or a space in
    its name raises ValueError, naming it: without the tab, the whole row would be read as a name."""
    known: dict[str, str] = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            if not line.strip() or line.startswith("#"):
                continue
            name, tab, reason = line.partition("\t")
            if not tab or not reason.strip() or " " in name.strip():
                raise ValueError(f"{path}: not <name><TAB><reason>: {line}")
            known[f"{suite}:{name.strip()}"] = reason.strip()
    return known


def load_wasm_list(path: Path, suite: str) -> dict[str, str]:
    """Reads a suite's known.wasm.list as load_linux_list reads known.linux.list. A reason that does not start with a
    word of WASM_REASONS raises ValueError, naming the line (spec testing/golden-corpus, "The wasm known list")."""
    known = load_linux_list(path, suite)
    for key, reason in known.items():
        if reason_word(reason) not in WASM_REASONS:
            raise ValueError(
                f"{path}: the reason of {key.split(':', 1)[1]} starts with none of {', '.join(WASM_REASONS)}: {reason}"
            )
    return known


def reason_word(reason: str) -> str:
    """The first word of a known list's reason, without the colon or comma after it."""
    return reason.split(" ", 1)[0].rstrip(":,")


def skipped_on(platform: str, reason: str) -> bool:
    """A program of a Linux list whose reason starts with "windows" needs Windows: skipped, not run, on Linux and on
    the wasm target and macOS. On the wasm target so is one of known.wasm.list whose reason is in WASM_SKIPPED."""
    word = reason_word(reason)
    if platform == WASM and word in WASM_SKIPPED:
        return True
    return is_unix(platform) and word == "windows"


# Set by check's steps in the suites VM (tools/check/check.py): network programs run there.
ALLOW_NETWORK = "QB64RUST_ALLOW_NETWORK"
NETWORK_SKIP = (
    "not run on a Windows host: it uses the network, and a program that opens a port makes Windows Defender "
    f"Firewall ask the user (AGENTS.md working rule 6). It runs in the suites VM; the user may set "
    f"{ALLOW_NETWORK}=1 to run it here"
)
# Set by check's steps in the suites VM too: clipboard programs run there.
ALLOW_CLIPBOARD = "QB64RUST_ALLOW_CLIPBOARD"
CLIPBOARD_SKIP = (
    "not run on a Windows host: it writes the system clipboard, which the user may be using, and Windows' "
    "clipboard history can hold the clipboard open so that the program reads its own copy back (STATUS.md, known "
    f"bugs). It runs in the suites VM; the user may set {ALLOW_CLIPBOARD}=1 to run it here"
)
# The skips of a Windows host (host_skip): a result with one of these details was skipped, not run.
HOST_SKIPS = (NETWORK_SKIP, CLIPBOARD_SKIP)


def external_sidecar(suite: str, bas: Path) -> Path | None:
    """The .external sidecar of a program of the corpus, compile or verification suite (a script's test takes its
    program's); None for another suite."""
    if suite == "compile":
        return compile_external(bas.parent.name, bas.stem)
    if suite == "verification":
        return bas.with_suffix(EXTERNAL)
    if suite == "corpus":
        script = script_of(bas)
        return (script[0] if script else bas).with_suffix(EXTERNAL)
    return None


def host_skip(suite: str, bas: Path, env=os.environ, windows: bool = os.name == "nt") -> str | None:
    """Why a program is skipped on a Windows host, or None when it runs. A program marked `network:` is skipped
    unless ALLOW_NETWORK is 1 (AGENTS.md working rule 6, 2026-11-05): one that opens a port makes Windows Defender
    Firewall ask the user. A program marked `clipboard:` is skipped unless ALLOW_CLIPBOARD is 1 (DECISIONS.md
    2026-11-07): it overwrites the user's clipboard, and the clipboard history makes it fail now and then. Linux,
    WSL and GitHub's CI run both: no firewall asks there, and no one is using the clipboard."""
    # GitHub's runners set CI=true.
    if not windows or env.get("CI") == "true":
        return None
    sidecar = external_sidecar(suite, bas)
    if not (sidecar and sidecar.is_file()):
        return None
    text = sidecar.read_bytes()
    if text.startswith(b"network:") and env.get(ALLOW_NETWORK) != "1":
        return NETWORK_SKIP
    if text.startswith(b"clipboard:") and env.get(ALLOW_CLIPBOARD) != "1":
        return CLIPBOARD_SKIP
    return None


def equal_sidecars(roots: list[Path]) -> list[Path]:
    """The Linux and macOS sidecars under roots that equal byte for byte the file read without them (a Linux
    sidecar's shared recording; a macOS sidecar's Linux sidecar, or with none its shared recording): each should be
    deleted (spec testing/golden-corpus, "A Linux file equal to the shared one", "A macOS file that adds nothing").
    The file below is found as a run reads it (judged_pair): a Linux sidecar of the other kind stands for Linux's
    result, so a macOS .output is not compared with the shared .output when Linux has a .linux.err."""
    other_kind = {".output": ".err", ".err": ".output"}
    found = []
    for root in roots:
        for platform in ("linux", MACOS):
            for suffix in PLATFORM_SUFFIXES:
                for sidecar in sorted(root.rglob(f"*.{platform}{suffix}")):
                    shared = sidecar.with_name(sidecar.name.replace(f".{platform}{suffix}", suffix))
                    other = None
                    if suffix in other_kind:
                        other = shared.with_name(shared.name[: -len(suffix)] + other_kind[suffix])
                    below = judged_pair(shared, other, BELOW[platform])[0]
                    if below.is_file() and below.read_bytes() == sidecar.read_bytes():
                        found.append(sidecar)
    return found


@dataclass
class Result:
    """The outcome of one test (one variant for the format suite), as written to results.json."""

    suite: str
    test: str  # category/name, or the qbasic path
    kind: str  # output | error | compile-only | format
    status: str = "PASS"  # PASS | FAIL | KFAIL (failed, listed in known_failures.txt)
    stage: str = ""  # stage that failed
    detail: str = ""
    seconds: float = 0.0

    def timed(self, t0: float) -> Result:
        """The result, with its seconds counted from t0 (time.time() when the test began)."""
        self.seconds = round(time.time() - t0, 1)
        return self

    def end(self, t0: float, status: str = "PASS", stage: str = "", detail: str = "") -> Result:
        """The result, with its status, stage and detail set and its seconds counted from t0."""
        self.status, self.stage, self.detail = status, stage, detail
        return self.timed(t0)


def strip_trailing_newlines(data: bytes) -> bytes:
    """Mirrors filesize_without_trailing_newlines: removes trailing LFs, and a CR before each."""
    while data.endswith(b"\n"):
        data = data[:-1]
        if data.endswith(b"\r"):
            data = data[:-1]
    return data


def norm_output(data: bytes) -> bytes:
    """Program output in the form compared against .output.

    Windows programs write CRLF; the clone's .output files may hold LF. Treats CRLF as LF, keeps
    bare CRs significant, then drops trailing line endings like the bash runner."""
    return strip_trailing_newlines(data.replace(b"\r\n", b"\n"))


def norm_text(data: bytes) -> list[str]:
    """The lines of a text file with all CRs and trailing newlines removed (.err, format output)."""
    return data.decode("latin-1").replace("\r", "").rstrip("\n").split("\n")


def is_old_compiler(qb64: Path) -> bool:
    """True for qb64pe, whose .err files hold its exact message text."""
    return qb64.stem.lower() == "qb64pe"


# The compiler root for included files of the upstream tests (m2-parser-breadth design D9): it holds
# tests/compile_tests/extra, which two tests include relative to the compiler's own folder.
INCLUDE_ROOT = Path(__file__).resolve().parents[2] / "tests" / "upstream" / "root"

# The .divergences sidecars of the compile suite, as <category>/<name>.divergences: not beside the program, whose
# folder is the clone's (read-only) or tests/upstream/compile_tests (a copy the copy script remakes).
UPSTREAM_DIVERGENCES = Path(__file__).resolve().parents[2] / "tests" / "upstream" / "divergences"
# The copy of the upstream tests, whose folder holds the compile suite's Linux list (LINUX_KNOWN).
UPSTREAM_ROOT = Path(__file__).resolve().parents[2] / "tests" / "upstream"


def compile_sidecar(category: str, name: str) -> Path:
    """The .divergences sidecar of a compile-suite program."""
    return UPSTREAM_DIVERGENCES / category / f"{name}.divergences"


def compile_external(category: str, name: str) -> Path:
    """The .external sidecar of a compile-suite program (EXTERNAL): kept in tests/upstream/external, as the
    program is read from the reference clone, which nothing writes to."""
    return UPSTREAM_ROOT / "external" / category / f"{name}.external"


def include_root_args(qb64: Path) -> list[str]:
    """The new compiler's --include-root; qb64pe finds included files under its own folder."""
    return [] if is_old_compiler(qb64) else ["--include-root", str(INCLUDE_ROOT)]


def fixes_args(args) -> list[str]:
    """`--fixes off --no-settings` for the new compiler, in every command that compiles or lays out a program, so
    that a qb64rust.toml in the tree or above it changes no result (spec testing/verification-suite, "Suites build
    with the fixes off"; OpenSpec change fixes-switch, design D4, and project-settings, design D4). qb64pe has no
    such option. With `--edition`, `--edition <name> --no-settings` instead, so that the edition's fixes stay on:
    the guide's topic programs are written for the edition `next` (OpenSpec change guide-topics, design 4)."""
    if is_old_compiler(args.qb64):
        return []
    edition = getattr(args, "edition", None)
    if edition:
        return ["--edition", edition, "--no-settings"]
    return ["--fixes", "off", "--no-settings"]


# The new compiler's last line after errors in the program (spec compiler/cli): "1 error",
# "3 errors", "3 errors (2 not supported yet)". Only the front end prints it, so a failed C++ build
# or an internal compiler error (exit code 3) never matches, even when clang's output holds "error:"
# lines.
SUMMARY_RE = re.compile(r"^(\d+) errors?(?: \((\d+) not supported yet\))?$")


def new_compiler_rejection(rc: int, out: bytes) -> str:
    """Why a failed compile by a compiler other than qb64pe does not count as a rejection, or "" if
    it does.

    An .err program passes when the compile fails, writes no executable (checked by the caller) and
    reports at least one error not marked "not supported yet" (DECISIONS.md, 2026-10-04); the
    message text is not compared."""
    if rc == 3:
        return "internal compiler error (exit code 3)"
    lines = [ln.strip() for ln in out.decode("latin-1").splitlines() if ln.strip()]
    m = SUMMARY_RE.match(lines[-1]) if lines else None
    if not m:
        return f"exit code {rc} without an error summary (not an error in the program)"
    total, marked = int(m.group(1)), int(m.group(2) or 0)
    if total <= marked:
        return f"only errors marked not supported yet ({lines[-1]})"
    return ""


# QB64pe's line of an error in its .compile.txt ("LINE 6:PRINT a"), and the wording of a message about an error in
# an included file, whose LINE is then the $INCLUDE's ("… in line 3 of <file> included", "… auto-included").
RECORDED_LINE_RE = re.compile(r"^LINE (\d+):")
INCLUDED_RE = re.compile(r"\bin line \d+ of .+ (?:auto-)?included\b")
# One error of the new compiler: "<file>:<line>:<column>: error: <message>" (qb64rust_base::Diagnostic::render).
ERROR_LINE_RE = re.compile(r"^(.+):(\d+):\d+: error: (.*)$")
MARKED = "not supported yet: "


def recorded_line(compile_txt: bytes) -> int | None:
    """The line of the main file QB64pe's .compile.txt names for its error (its first `LINE n:`), or None when it
    names none (no `LINE`, or `LINE 0:` after "[INFORMATION UNAVAILABLE]") or its message places the error in an
    included file (OpenSpec change pin-rejection-line, D1, D4)."""
    before = []
    for line in compile_txt.decode("latin-1").splitlines():
        m = RECORDED_LINE_RE.match(line)
        if m:
            return None if INCLUDED_RE.search("\n".join(before)) else int(m.group(1)) or None
        before.append(line)
    return None


def earliest_error_line(output: bytes, main: str) -> int | None:
    """The lowest line of the file `main` that holds an error of the new compiler not marked "not supported yet",
    whatever order they are printed in, or None when there is none (OpenSpec change pin-rejection-line, D2, D3)."""

    def same_file(name: str) -> bool:
        name = name.replace("\\", "/").lower()
        return name.removeprefix("./") == main.replace("\\", "/").lower()

    lines = []
    for line in output.decode("latin-1").splitlines():
        m = ERROR_LINE_RE.match(line.rstrip("\r"))
        if m and same_file(m.group(1)) and not m.group(3).startswith(MARKED):
            lines.append(int(m.group(2)))
    return min(lines, default=None)


# The exceptions to the line of a rejection, beside known.list (tests/verification/README.md).
LINES_LIST = "lines.list"
# The detail of a program of lines.list that passed on QB64pe's own line: the run's end names it.
LINES_NOT_NEEDED = "lines.list row not needed"


def load_lines_list(path: Path) -> dict[str, tuple[int, str]]:
    """Reads tests/verification/lines.list into {name: (line, reason)} (empty if it does not exist). Lines:
    <name><TAB><line><TAB><reason>; '#' lines and blank lines are skipped (inputs.rs checks the rows). A row
    whose line is not a number raises ValueError, naming it."""
    rows: dict[str, tuple[int, str]] = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            if not line.strip() or line.startswith("#"):
                continue
            name, _, rest = line.partition("\t")
            number, _, reason = rest.partition("\t")
            try:
                rows[name.strip()] = (int(number), reason.strip())
            except ValueError:
                raise ValueError(f"{path}: not <name><TAB><line><TAB><reason>: {line}") from None
    return rows


def rejection_line(
    compile_txt: Path, output: bytes, main: str, exception: int | None, diverged: bool = False
) -> tuple[str, str]:
    """Whether a rejection stands on the line QB64pe names (spec testing/verification-suite, "The line of a
    rejection"): ("", detail) when it passes, (why, "") when it fails. `exception` is the program's line of
    lines.list, which stands for QB64pe's. A `diverged` rejection is one QB64pe built, so QB64pe names no line:
    the row of lines.list is the only line, and it is required (OpenSpec change known-output, design D3)."""
    if diverged:
        if exception is None:
            return "a diverged rejection needs a row of lines.list giving its line", ""
        got = earliest_error_line(output, main)
        if got == exception:
            return "", ""
        found = (
            f"no unmarked error in {main}"
            if got is None
            else f"the earliest error is on line {got}"
        )
        return f"lines.list gives line {exception}, {found}", ""
    want = recorded_line(compile_txt.read_bytes()) if compile_txt.is_file() else None
    if want is None:
        # No line compared: a row of lines.list for the program is never used.
        return "", ("" if exception is None else LINES_NOT_NEEDED)
    got = earliest_error_line(output, main)
    if exception is not None and got == want:
        return "", LINES_NOT_NEEDED
    pinned = want if exception is None else exception
    if got == pinned:
        return "", ""
    named = (
        f"QB64pe names line {want}" if exception is None else f"lines.list gives line {exception}"
    )
    found = (
        f"no unmarked error in {main}" if got is None else f"the earliest error is on line {got}"
    )
    return f"{named}, {found}", ""


# qb64pe several at a time (--jobs with qb64pe, corpus suite). qb64pe builds inside its own folder:
# the generated C++ in internal/temp, the libqb objects in internal/c. Instances started from one
# folder would share the objects, and the old compiler's answer is what gets recorded as truth, so
# each worker compiles with a private copy of the compiler instead: nothing is shared, and a copy
# compiles one program at a time, exactly as the clone does with one job.
COPY_STAMP = "copy-stamp.txt"


def written_by_builds(parts: tuple[str, ...], name: str) -> bool:
    """True for a file of internal/c (parts: its folder below internal/c) that a build writes, by
    either compiler: the libqb objects, qbx<N>.cpp and qbx*.o of the program being built, the
    generated header in parts/core/gl_header_for_parsing/temp. Such a file may change or vanish
    while another run builds in the clone, so a copy neither depends on it nor takes it: a copy
    builds its own libqb objects, once, with its first programs."""
    if "c_compiler" in parts:  # the C++ compiler's own objects and libraries: never written
        return False
    if "temp" in parts or name.endswith((".o", ".a", ".tmp")):
        return True
    return not parts and name.startswith("qbx") and name != "qbx.cpp"


def clone_settings(qb_root: Path) -> dict[str, bytes]:
    """The files of the clone's settings/, read once. config.ini holds options a compile follows
    (OptimizeCppProgram, ExtraCppFlags, ...), so a copy must have the clone's; qb64pe may rewrite the
    file, so the stamp goes by its bytes and the copy is written from the same bytes."""
    folder = qb_root / "settings"
    if not folder.is_dir():
        return {}
    return {
        p.relative_to(folder).as_posix(): p.read_bytes()
        for p in sorted(folder.rglob("*"))
        if p.is_file()
    }


def clone_stamp(qb_root: Path, settings: dict[str, bytes]) -> str:
    """A digest of what a copy is made from: qb64pe.exe, the Makefile and every file of internal/c
    by path, size and time (not what a build writes there), and the settings by content. A copy made
    from another state of the clone has another stamp and is made again."""
    internal_c = qb_root / "internal" / "c"
    files = [qb_root / QB64PE, qb_root / "Makefile"]
    for dirpath, dirnames, filenames in os.walk(internal_c):
        dirnames.sort()
        folder = Path(dirpath)
        parts = folder.relative_to(internal_c).parts
        files += [folder / f for f in sorted(filenames) if not written_by_builds(parts, f)]
    h = hashlib.sha256()
    stamp_by_time(h, qb_root, files)
    stamp_settings(h, settings)
    return h.hexdigest()


def stamp_by_time(h, qb_root: Path, files: list[Path]) -> None:
    """Feeds the hash h one line per file of the clone: its path in qb_root, its size and its time."""
    for p in files:
        st = p.stat()
        h.update(f"{p.relative_to(qb_root).as_posix()}\t{st.st_size}\t{st.st_mtime_ns}\n".encode())


def stamp_settings(h, settings: dict[str, bytes]) -> None:
    """Feeds the hash h one line per settings file (clone_settings): its path and its SHA-256."""
    for name, data in settings.items():
        h.update(f"settings/{name}\t{hashlib.sha256(data).hexdigest()}\n".encode())


def copy_release(qb_root: Path, root: Path, settings: dict[str, bytes]) -> None:
    """Copies the clone's qb64pe.exe and Makefile into root, and writes settings into root/settings."""
    for name in (QB64PE, "Makefile"):
        shutil.copy2(qb_root / name, root / name)
    for name, data in settings.items():
        target = root / "settings" / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)


def make_copy(qb_root: Path, root: Path, stamp: str, settings: dict[str, bytes]) -> None:
    """Makes root a private copy of the compiler: qb64pe.exe, the Makefile, internal/ (without what
    builds write, written_by_builds) and settings/. The stamp is written last: a copy that was
    interrupted has none and is made again."""
    if root.exists():
        shutil.rmtree(root)
    root.mkdir(parents=True)
    copy_release(qb_root, root, settings)
    internal = qb_root / "internal"

    def skip(folder: str, names: list[str]) -> list[str]:
        if Path(folder) == internal:  # temp, temp2, ...: build folders of earlier compiles
            return [n for n in names if n.startswith("temp")]
        try:
            parts = Path(folder).relative_to(internal / "c").parts
        except ValueError:  # internal/source, internal/support, ...
            return []
        return [n for n in names if written_by_builds(parts, n) and not (Path(folder) / n).is_dir()]

    shutil.copytree(internal, root / "internal", ignore=skip)
    (root / "internal" / "temp").mkdir()
    (root / COPY_STAMP).write_text(stamp, encoding="ascii")


class CopiesInUse(Exception):
    """Another run holds the folder of copies."""


class CompilerCopies:
    """The private copies of qb64pe for --jobs: <folder>/w1 ... w<count>, one per worker.

    One run at a time per folder (CopiesInUse otherwise): a second run would compile in the same
    copies, or remake them under the first."""

    def __init__(self, qb_root: Path, folder: Path, count: int, wait: bool):
        """Takes the folder's lock and makes the `count` copies, or keeps those that match the
        clone. Raises CopiesInUse when another run holds the folder."""
        self._lock = lock_folder(
            folder, wait, f"waiting for another run to leave the copies in {folder}"
        )
        if self._lock is None:
            raise CopiesInUse(
                f"another run is using the copies in {folder}; start again when it has ended, "
                "pass --wait, or give this run its own --copies-dir"
            )
        settings = clone_settings(qb_root)
        stamp = clone_stamp(qb_root, settings)
        roots = [folder / f"w{k}" for k in range(1, count + 1)]
        stale = [
            r
            for r in roots
            if not (r / COPY_STAMP).is_file()
            or (r / COPY_STAMP).read_text(encoding="ascii") != stamp
        ]
        if stale:
            print(f"copying qb64pe for {len(stale)} of {count} workers to {folder}", flush=True)
            with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
                list(pool.map(lambda r: make_copy(qb_root, r, stamp, settings), stale))
        self._free: queue.SimpleQueue[Path] = queue.SimpleQueue()
        for r in roots:
            self._free.put(r)

    @contextlib.contextmanager
    def lease(self):
        """A copy no other worker is using, for the time of one compile."""
        root = self._free.get()
        try:
            yield root
        finally:
            self._free.put(root)

    def close(self) -> None:
        """Gives the folder back to other runs."""
        self._lock.close()


def copy_if_exists(src: Path, dst: Path) -> None:
    """Copies src to dst if src is a file; does nothing otherwise."""
    if src.is_file():
        shutil.copyfile(src, dst)


def kill_tree(p: subprocess.Popen) -> None:
    """Kills a process and all its children, then waits for it (at most 30 s).

    Popen.kill() ends only the direct child; the compiler's make/clang children or a program's own
    children would survive and keep files in internal/temp open."""
    if os.name == "nt":
        subprocess.run(
            ["taskkill", "/T", "/F", "/PID", str(p.pid)],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=False,
        )
    else:
        p.kill()
    try:
        p.wait(timeout=30)
    except subprocess.TimeoutExpired:
        pass


def run_proc(
    args,
    cwd,
    stdout_path: Path,
    timeout,
    env=None,
    merge_stderr=False,
    creationflags=0,
    stdin_path: Path | None = None,
    ask_first=False,
):
    """Runs a command with stdin from the null device (or from stdin_path) and stdout (and stderr
    if merge_stderr) to stdout_path; stderr is discarded otherwise.

    Returns (exit code, False), or (None, True) when the timeout killed the process tree. With
    ask_first (Windows) the process gets Ctrl+Break first and 5 s to end: it then writes out what
    it has printed so far (a prompt without a line end, say), which a killed process loses."""
    ask_first = ask_first and os.name == "nt"
    if ask_first:
        creationflags |= subprocess.CREATE_NEW_PROCESS_GROUP  # Ctrl+Break reaches only this group
    with contextlib.ExitStack() as stack:
        out = stack.enter_context(open(stdout_path, "wb"))
        stdin = stack.enter_context(open(stdin_path, "rb")) if stdin_path else subprocess.DEVNULL
        p = subprocess.Popen(
            args,
            cwd=cwd,
            stdout=out,
            stderr=subprocess.STDOUT if merge_stderr else subprocess.DEVNULL,
            stdin=stdin,
            env=env,
            creationflags=creationflags,
        )
        try:
            return p.wait(timeout=timeout), False
        except subprocess.TimeoutExpired:
            if ask_first:
                try:
                    p.send_signal(signal.CTRL_BREAK_EVENT)
                    p.wait(timeout=5)
                except (OSError, subprocess.TimeoutExpired):
                    pass
            kill_tree(p)
            return None, True


# Set, --build-cache is ignored: the suites VM keeps none (vm-suites, design D4).
NO_BUILD_CACHE_VAR = "QB64RUST_NO_BUILD_CACHE"


def build_cache_given(folder: Path | None) -> Path | None:
    """--build-cache, unless QB64RUST_NO_BUILD_CACHE is set: check.py sets it in its steps in the suites VM, and it
    reaches the runner also when a tool starts it with --build-cache (tools/coverage/coverage.py)."""
    return None if os.environ.get(NO_BUILD_CACHE_VAR) else folder


# One lock per test folder: a compile test's executable runs in its folder, as the bash runners run
# it, and some programs there use the same file names (tests/upstream/compile_tests/arrays: three
# OPEN "test"). With --jobs the builds run side by side, the programs of one folder one at a time.
_folder_locks: dict[Path, threading.Lock] = {}
_folder_locks_guard = threading.Lock()


def folder_lock(folder: Path) -> threading.Lock:
    """The lock of a test folder, made on first use."""
    with _folder_locks_guard:
        return _folder_locks.setdefault(folder, threading.Lock())


def compile_test(bas: Path, args, results: Path, qb_root: Path, os_tag: str) -> Result:
    """Runs one program of the compile suite by the rules of compile_tests.sh (module docstring)."""
    category = bas.parent.name
    name = bas.stem
    tdir = bas.parent
    exe = results / f"{category}-{name} - output{EXE}"
    compile_out = results / f"{category}-{name}-compile_result.txt"
    err_file = expected_file(tdir / f"{name}.err", platform_of(args))
    out_file = expected_file(tdir / f"{name}.output", platform_of(args))
    kind = "error" if err_file.is_file() else ("output" if out_file.is_file() else "compile-only")
    r = Result("compile_tests", f"{category}/{name}", kind)
    t0 = time.time()

    # Only qb64pe builds in the clone's internal/temp (qb64rust builds in a folder of its own, which
    # --jobs needs).
    if is_old_compiler(args.qb64):
        clear_temp(qb_root)
    # glob.escape: test and category names may contain glob characters (e.g. "parens()", "[").
    # A folder is a build folder qb64rust kept after a failed build.
    for stale in results.glob(glob.escape(f"{category}-{name} - output{EXE}") + "*"):
        if stale.is_dir():
            shutil.rmtree(stale, ignore_errors=True)
        else:
            stale.unlink(missing_ok=True)

    flags: list[str] = []
    flags_file = tdir / f"{name}.flags"
    if flags_file.is_file():
        flags += flags_file.read_text(encoding="latin-1").split()
    license_file = tdir / f"{name}.{os_tag}.license"
    check_license = license_file.is_file()
    if check_license:
        flags.append("-f:GenerateLicenseFile=true")
    noprompt = noprompt_of(tdir, name)

    base = [
        "-f:OptimizeCppProgram=true",
        "-f:StripDebugSymbols=false",
        *flags,
        "-q",
        "-m",
        "-x",
        *include_root_args(args.qb64),
        *fixes_args(args),
        *instrument_flags(args),
    ]
    if (tdir / f"{name}.compile-from-base").is_file():
        # relpath, not relative_to: with --compile-tests the program is outside qb_root.
        cmd = [str(args.qb64), *base, os.path.relpath(bas, qb_root), "-o", str(exe)]
        cwd = qb_root
    else:
        cmd = [str(args.qb64), *base, f"{name}.bas", "-o", str(exe)]
        cwd = tdir
    # --pass-cache, as for a corpus program: a program that passed with these build inputs (design D1 of
    # testing-reset), this source and these expected files is neither built nor run again. It runs in its
    # category's folder, so every file there counts (one it writes and leaves only makes it run again).
    remembered = None
    pass_cache = getattr(args, "pass_cache", None)
    sidecar = compile_sidecar(category, name)
    if pass_cache and kind == "output" and not compile_external(category, name).is_file():
        build = build_inputs(args.qb64, cmd, cwd, results / f"{category}-{name}-inputs.txt")
        if build is not None:
            parts = [
                b"compile suite",
                bas.read_bytes(),
                out_file.read_bytes(),
                read_if_file(sidecar),
                noprompt.encode(),
                data_files(tdir),
                license_file.read_bytes() if check_license else None,
            ]
            remembered = pass_cache / pass_key(build, parts + coverage_part(args))
            if serve(args, remembered):
                r.detail = PASSED_BEFORE
                return r.timed(t0)
    rc, timed_out = run_proc(cmd, cwd, compile_out, COMPILE_TIMEOUT)
    if is_old_compiler(args.qb64):
        copy_if_exists(
            qb_root / "internal" / "temp" / "compilelog.txt",
            results / f"{category}-{name}-compilelog.txt",
        )

    def fail(stage, detail=""):
        forget(args, remembered)
        return r.end(t0, "FAIL", stage, detail)

    if timed_out:
        return fail("compile", "timeout")

    if kind == "error":
        if rc == 0:
            return fail("compile", "compiled successfully, expected an error")
        if exe.exists():
            return fail("exe exists", "exe produced although an error was expected")
        if not is_old_compiler(args.qb64):
            why = new_compiler_rejection(rc, compile_out.read_bytes())
            if why:
                return fail("error result", why)
        elif norm_text(err_file.read_bytes()) != norm_text(compile_out.read_bytes()):
            return fail("error result", "compiler output differs from .err")
        return r.timed(t0)

    if rc != 0:
        return fail("compile", f"exit code {rc}")
    if not exe.exists():
        return fail("exe exists", "no executable produced")
    if check_license:
        lic = Path(str(exe) + ".license.txt")
        got = lic.read_bytes() if lic.is_file() else b""
        if strip_trailing_newlines(license_file.read_bytes()).replace(
            b"\r", b""
        ) != strip_trailing_newlines(got).replace(b"\r", b""):
            return fail("license", "generated license text differs")
    if kind == "compile-only":
        return r.timed(t0)

    run_out = results / f"{category}-{name}-run-output.txt"
    env = run_env(noprompt, results / f"{category}-{name}-log.txt")
    trace = results / f"{category}-{name}-divergences.txt"
    set_trace(env, trace)
    counts = results / f"{category}-{name}-coverage.txt"
    coverage_env(args, env, counts)
    with folder_lock(tdir):
        link_opengl(exe)
        rc, timed_out = run_proc(
            [str(exe), str(results), f"{category}-{name}"],
            tdir,
            run_out,
            RUN_TIMEOUT,
            env=env,
            merge_stderr=True,
        )
    append_counts(args, counts, timed_out)
    append_libqb_counts(args, counts, exe, f"{category}-{name}", timed_out)
    if timed_out:
        return fail("run", "timeout")
    want = wanted_exit_code(0, trace)
    if rc != want:
        return fail("run", f"exit code {rc}" + (f", expected {want}" if want else ""))
    got = platform_neutral(without_call_stacks(args, run_out.read_bytes()), platform_of(args))
    if norm_output(out_file.read_bytes()) != norm_output(got):
        return fail("result", "program output differs from .output")
    odd = unexpected_rows(trace, allowed_rows(sidecar))
    if odd:
        return fail("divergences", "took " + ", ".join(odd) + " of DIVERGENCES-QB64PE.md")
    remember(args, remembered, counts)
    return r.timed(t0)


def jobs_problem(jobs: int, suite: str, record: bool, qb64: Path, qb_root: Path) -> str | None:
    """Why --jobs cannot be used as given, or None. Above 1 it needs a suite that compiles each program on its
    own: the corpus and compile suites, a compare of the verification and format-corpus suites, and the qbasic
    suite with a compiler other than qb64pe (which builds in the clone's internal/temp); never --record."""
    if jobs <= 1:
        return None
    old = is_old_compiler(qb64)
    if (
        record
        or (old and suite in ("verification", "format-corpus", "qbasic"))
        or suite
        not in (
            "corpus",
            "compile",
            "verification",
            "format-corpus",
            "qbasic",
        )
    ):
        return (
            "--jobs above 1 needs --suite corpus or compile, or a compare of --suite verification or "
            "format-corpus, or --suite qbasic with a compiler other than qb64pe, and no --record"
        )
    # The compile suite's programs include files relative to the compiler's folder and some compile
    # from the clone's root; a copy has neither.
    if old and (suite != "corpus" or qb64 != qb_root / QB64PE):
        return "--jobs above 1 with qb64pe needs --suite corpus and the qb64pe.exe of --qb-root"
    return None


def remove_stale_exe(exe: Path) -> None:
    """Removes an executable of an earlier run and whatever begins with its name: a folder is a build folder
    qb64rust kept after a failed build."""
    for stale in exe.parent.glob(glob.escape(exe.name) + "*"):
        if stale.is_dir():
            shutil.rmtree(stale, ignore_errors=True)
        else:
            stale.unlink(missing_ok=True)


def qbasic_test(bas: Path, args, results: Path, qb_root: Path) -> Result:
    """Compiles one program of the qbasic suite; it passes when the compile succeeds. qb64rust builds in a
    folder of its own beside the executable, so several programs may compile at a time (--jobs)."""
    rel = bas.relative_to(qb_root / "tests" / "qbasic_testcases").as_posix()
    r = Result("qbasic_testcases", rel, "compile-only")
    t0 = time.time()
    old = is_old_compiler(args.qb64)
    if old:
        clear_temp(qb_root)
    key = rel.replace("/", "-")[:-4]
    exe = results / f"{key}-output.exe"
    remove_stale_exe(exe)
    rc, timed_out = run_proc(
        [
            str(args.qb64),
            "-x",
            *fixes_args(args),
            str(bas.relative_to(qb_root)),
            "-o",
            str(exe),
        ],
        qb_root,
        results / f"{key}-compile_result.txt",
        COMPILE_TIMEOUT,
    )
    log = results / f"{key}-compilelog.txt"
    if old:
        copy_if_exists(qb_root / "internal" / "temp" / "compilelog.txt", log)
    else:
        log.unlink(missing_ok=True)  # a log of an earlier qb64pe run
    if timed_out or rc != 0:
        r.status, r.stage = "FAIL", "compile"
        r.detail = "timeout" if timed_out else f"exit code {rc}"
    return r.timed(t0)


def addprefix_test(bas: Path, args, results: Path, qb_root: Path) -> Result:
    """QB64pe's add_prefix_test.sh: builds the $NOPREFIX converter (internal/support/converter/AddPREFIX.bas),
    runs it on a copy of tests/converter_tests/addprefix.bas, which it rewrites in place, and compares the copy
    with addprefix.output, trailing newlines (and a CR before each) ignored, as the script's $(cat …) drops
    trailing LFs."""
    r = Result("addprefix", "AddPREFIX", "convert")
    t0 = time.time()

    def fail(stage: str, detail: str) -> Result:
        return r.end(t0, "FAIL", stage, detail)

    # Only qb64pe builds in the clone's internal/temp; another compiler's run copies no log of it.
    old = is_old_compiler(args.qb64)
    if old:
        clear_temp(qb_root)
    exe = results / "AddPREFIX.exe"
    remove_stale_exe(exe)
    rc, timed_out = run_proc(
        [
            str(args.qb64),
            "-x",
            *fixes_args(args),
            str(bas.relative_to(qb_root)),
            "-o",
            str(exe),
        ],
        qb_root,
        results / "addprefix-compile_result.txt",
        COMPILE_TIMEOUT,
    )
    log = results / "addprefix-compilelog.txt"
    if old:
        copy_if_exists(qb_root / "internal" / "temp" / "compilelog.txt", log)
    else:
        log.unlink(missing_ok=True)  # a log of an earlier qb64pe run
    if timed_out or rc != 0:
        return fail("compile", "timeout" if timed_out else f"exit code {rc}")
    if not exe.exists():
        return fail("exe exists", "no executable produced")
    cases = qb_root / "tests" / "converter_tests"
    converted = results / "addprefix.bas"
    (results / "addprefix-noprefix.bas").unlink(
        missing_ok=True
    )  # the converter's backup of a run before
    shutil.copyfile(cases / "addprefix.bas", converted)
    link_opengl(exe)
    rc, timed_out = run_proc(
        [str(exe), str(converted)], qb_root, results / "addprefix-convert_result.txt", RUN_TIMEOUT
    )
    if timed_out or rc != 0:
        return fail("convert", "timeout" if timed_out else f"exit code {rc}")
    want = strip_trailing_newlines((cases / "addprefix.output").read_bytes())
    if strip_trailing_newlines(converted.read_bytes()) != want:
        return fail("result", "converted file differs from addprefix.output")
    return r.timed(t0)


def addprefix_sources(qb_root: Path) -> list[Path]:
    """The one program of the addprefix suite: the converter, built from the clone."""
    return [qb_root / "internal" / "support" / "converter" / "AddPREFIX.bas"]


def format_tests(bas: Path, args, results: Path, qb_root: Path) -> list[Result]:
    """Runs every variant in a format test's .flagmap; one result per variant."""
    category = bas.parent.name
    name = bas.stem
    tdir = bas.parent
    out: list[Result] = []
    flagmap = (tdir / f"{name}.flagmap").read_text(encoding="latin-1").replace("\r", "")
    for line in flagmap.split("\n"):
        if not line.strip():
            continue
        variant, *flags = line.split()
        r = Result("format_tests", f"{category}/{name}/{variant}", "format")
        t0 = time.time()
        clear_temp(qb_root)
        key = f"{category}-{name}-{variant}"
        output = results / f"{key}-output"
        output.unlink(missing_ok=True)
        rc, timed_out = run_proc(
            [
                str(args.qb64),
                "-y",
                "-m",
                *fixes_args(args),
                *flags,
                f"{name}.bas",
                "-o",
                str(output),
            ],
            tdir,
            results / f"{key}-compile_result.txt",
            COMPILE_TIMEOUT,
        )
        if timed_out or rc != 0:
            r.status, r.stage = "FAIL", "format"
            r.detail = "timeout" if timed_out else f"exit code {rc}"
        elif not output.is_file():
            r.status, r.stage, r.detail = "FAIL", "output exists", "no formatted output written"
        elif not (tdir / variant).is_file():
            r.status, r.stage, r.detail = "FAIL", "result", f"expected file {variant} missing"
        elif norm_text((tdir / variant).read_bytes()) != norm_text(output.read_bytes()):
            r.status, r.stage, r.detail = "FAIL", "result", "formatted output differs from expected"
        out.append(r.timed(t0))
    return out


# The format oracle (spec testing/format-oracle): the old compiler's -y output of each program that it
# accepts in these sets, kept as tests/format/<set>/<path within the set>.
FORMAT_ROOT = Path(__file__).resolve().parents[2] / "tests" / "format"
FORMAT_SETS = {
    "corpus": Path(__file__).resolve().parents[2] / "tests" / "corpus",
    "upstream": Path(__file__).resolve().parents[2] / "tests" / "upstream" / "compile_tests",
    "snippets": Path(__file__).resolve().parents[2] / "tests" / "snippets",
    "programs": Path(__file__).resolve().parents[2] / "tests" / "programs",
}
# QB64pe's built-in layout defaults, given explicitly so that its config.ini plays no part.
FORMAT_DEFAULTS = [
    "-f:autoindent=1",
    "-f:autoindentsize=4",
    "-f:indentsubs=1",
    "-f:autolayout=1",
    "-f:keywordcapitals=0",
    "-f:keywordlowercase=0",
]
# The other layout settings (m5b-format-settings, design D1): each is the defaults with one setting changed, and
# is recorded for the programs of settings.list under tests/format/settings/<variant>/<set>/<path>. The folder
# name is the -f: setting itself.
FORMAT_VARIANTS = [
    "autoindent=0",
    "autoindentsize=2",
    "indentsubs=0",
    "autolayout=0",
    "keywordcapitals=1",
    "keywordlowercase=1",
]
FORMAT_SETTINGS = "settings"


def format_flags(variant: str | None = None) -> list[str]:
    """The -f: settings of a recording: the defaults, with the one a variant (<name>=<value>) names in its
    place."""
    flags = list(FORMAT_DEFAULTS)
    if variant is None:
        return flags
    name, _, value = variant.partition("=")
    at = [i for i, f in enumerate(flags) if f.partition("=")[0] == f"-f:{name}"]
    if not value or not at:
        raise ValueError(f"not a layout setting: {variant}")
    flags[at[0]] = f"-f:{variant}"
    return flags


def settings_list(path: Path) -> dict[str, int]:
    """settings.list: each <set>/<path within the set> it names, with its line ('#' starts a comment)."""
    entries: dict[str, int] = {}
    if path.is_file():
        for n, line in enumerate(path.read_text(encoding="latin-1").splitlines(), 1):
            entry = line.split("#", 1)[0].strip()
            if entry:
                entries[entry] = n
    return entries


def format_variant_targets(
    format_root: Path = FORMAT_ROOT, set_name: str | None = None
) -> list[Path]:
    """The recordings under the other settings that settings.list asks for, of every set or of one: each listed
    program under each variant, written or not."""
    return [
        format_root / FORMAT_SETTINGS / variant / entry
        for entry in settings_list(format_root / "settings.list")
        if set_name is None or entry.split("/")[0] == set_name
        for variant in FORMAT_VARIANTS
    ]


def format_sources(sets: dict[str, Path] | None = None) -> list[Path]:
    """The programs a recording formats: every .bas of each set (any case of the suffix, as Civil War
    Strategy's CWSTRAT.BAS) that has no .err beside it, set by set."""
    found = []
    for root in (sets or FORMAT_SETS).values():
        found += sorted(
            (
                bas
                for bas in root.rglob("*")
                if bas.is_file()
                and bas.suffix.lower() == ".bas"
                and not bas.with_suffix(".err").is_file()
            ),
            key=lambda p: p.relative_to(root).as_posix(),
        )
    return found


def format_recordings(format_root: Path = FORMAT_ROOT) -> list[Path]:
    """What a compare runs: every recorded output under format_root, set by set, then those under the other
    settings, variant by variant and set by set."""
    if not format_root.is_dir():
        return []

    def folders(root: Path) -> list[Path]:
        return sorted((p for p in root.iterdir() if p.is_dir()), key=lambda p: p.name)

    def recorded(folder: Path) -> list[Path]:
        return sorted(
            (p for p in folder.rglob("*") if p.is_file() and p.suffix.lower() == ".bas"),
            key=lambda p: p.relative_to(folder).as_posix(),
        )

    found = []
    for folder in folders(format_root):
        if folder.name != FORMAT_SETTINGS:
            found += recorded(folder)
    variants = format_root / FORMAT_SETTINGS
    for variant in folders(variants) if variants.is_dir() else []:
        for folder in folders(variant):
            found += recorded(folder)
    return found


def format_text(data: bytes) -> bytes:
    """A -y output as the oracle compares it: line endings taken as LF."""
    return data.replace(b"\r\n", b"\n")


def format_place(
    path: Path, sets: dict[str, Path], format_root: Path
) -> tuple[str | None, str, Path]:
    """The variant (None for the defaults), the set and the path within the set of a source (under a set's root)
    or of a recording (under format_root, or under its settings/<variant>/)."""
    path = path.resolve()
    if path.is_relative_to(format_root.resolve()):
        parts = path.relative_to(format_root.resolve()).parts
        if parts[0] == FORMAT_SETTINGS and len(parts) > 3:
            return parts[1], parts[2], Path(*parts[3:])
        return None, parts[0], Path(*parts[1:])
    for name, root in sets.items():
        if path.is_relative_to(root.resolve()):
            return None, name, path.relative_to(root.resolve())
    raise ValueError(f"not in a set of the format oracle: {path}")


def format_corpus_test(
    path: Path,
    args,
    results: Path,
    qb_root: Path,
    sets: dict[str, Path] | None = None,
    format_root: Path = FORMAT_ROOT,
) -> Result:
    """Records (qb64pe) or compares (any other compiler) the -y output of one program.

    With qb64pe, path is the source; the output goes to format_root/<set>/<path within the set> when it
    differs from what is there other than by CRLF against LF. With another compiler, path is the
    recording; the source is the file at the same path in the set, and the program passes when the
    output equals the recording with line endings taken as LF, or when it differs and the
    recording's <name>.divergences names a row of DIVERGENCES-QB64PE.md.

    Under another setting (path under format_root/settings/<variant>/, design D1 of m5b-format-settings), with
    either compiler, path is the recording, written or not: the source is formatted with that variant's flags,
    the program must be on settings.list and have a default recording, and a compare fails when the recording
    is missing."""
    sets = sets or FORMAT_SETS
    variant, set_name, rel = format_place(path, sets, format_root)
    old = is_old_compiler(args.qb64)
    src = sets[set_name] / rel
    default_rec = format_root / set_name / rel
    rec = (
        default_rec if variant is None else format_root / FORMAT_SETTINGS / variant / set_name / rel
    )
    entry = f"{set_name}/{rel.as_posix()}"
    test = f"{set_name}/{rel.with_suffix('').as_posix()}"
    if variant is not None:
        test = f"{FORMAT_SETTINGS}/{variant}/{test}"
    r = Result("format_corpus", test, "format")
    t0 = time.time()

    def finish(status="PASS", stage="", detail=""):
        return r.end(t0, status, stage, detail)

    if not src.is_file():
        return finish("FAIL", "expected", f"no source for the recording: {repo_relative(src)}")
    try:
        flags = format_flags(variant)
    except ValueError as e:
        return finish("FAIL", "expected", f"{e} (the folder {FORMAT_SETTINGS}/{variant})")
    if variant is not None:
        listed = settings_list(format_root / "settings.list")
        if entry not in listed:
            return finish("FAIL", "expected", f"settings.list does not name {entry}")
        if not default_rec.is_file():
            return finish(
                "FAIL",
                "expected",
                f"settings.list line {listed[entry]}: {entry} has no default recording",
            )
    if not old and not rec.is_file():
        return finish(
            "FAIL", "expected", "not recorded: record it with qb64pe (--suite format-corpus)"
        )
    key = test.replace("/", "-")
    # A corpus program's data files (its included files among them) go beside it, as the corpus suite
    # puts them; any other program is formatted where it is, so that its included files resolve. An
    # upstream program is formatted in the clone's tests/compile_tests, as the compile suite builds it:
    # the copy has the same text files but not the binary ones a metacommand names, nor QB64pe's
    # sources that the qb64pe/ programs include.
    files_dir = src.with_name(src.stem + ".files")
    folder = src.parent
    in_clone = qb_root / "tests" / "compile_tests" / rel
    if set_name == "upstream" and in_clone.is_file():
        folder = in_clone.parent
    elif files_dir.is_dir():
        folder = results / key
        if folder.exists():
            shutil.rmtree(folder)
        folder.mkdir(parents=True)
        shutil.copyfile(src, folder / src.name)
        shutil.copytree(files_dir, folder, dirs_exist_ok=True)
    output = results / f"{key}-output"
    output.unlink(missing_ok=True)
    if not old and set_name == "upstream":
        flags += ["--include-root", str(INCLUDE_ROOT)]
    if old:
        clear_temp(qb_root)
    rc, timed_out = run_proc(
        [
            str(args.qb64),
            "-y",
            "-m",
            *fixes_args(args),
            *flags,
            src.name,
            "-o",
            str(output),
        ],
        folder,
        results / f"{key}-format_result.txt",
        COMPILE_TIMEOUT,
        merge_stderr=True,
    )
    if timed_out or rc != 0:
        return finish("FAIL", "format", "timeout" if timed_out else f"exit code {rc}")
    if not output.is_file():
        return finish("FAIL", "output exists", "no formatted output written")
    got = output.read_bytes()
    if old:
        if rec.is_file() and format_text(rec.read_bytes()) == format_text(got):
            return finish(detail="unchanged")
        rec.parent.mkdir(parents=True, exist_ok=True)
        rec.write_bytes(got)
        return finish(detail="recorded")
    want = rec.read_bytes()
    if format_text(want) == format_text(got):
        return finish()
    rows = allowed_rows(rec.with_suffix(".divergences"))
    if rows:
        return finish(detail=f"differs, takes {', '.join(sorted(rows))}")
    return finish("FAIL", "result", first_difference(format_text(want), format_text(got)))


def load_normalize(path: Path) -> list[tuple[re.Pattern, str]]:
    """Reads a .normalize file (none if it does not exist).

    Lines: <regex><TAB><replacement>; '#' lines and blank lines are skipped."""
    rules: list[tuple[re.Pattern, str]] = []
    if path.is_file():
        for n, line in enumerate(path.read_text(encoding="latin-1").splitlines(), 1):
            if not line.strip() or line.startswith("#"):
                continue
            if "\t" not in line:
                raise ValueError(f"{path.name} line {n}: no tab between pattern and replacement")
            pattern, repl = line.split("\t", 1)
            rules.append((re.compile(pattern), repl))
    return rules


def apply_normalize(data: bytes, rules: list[tuple[re.Pattern, str]]) -> bytes:
    """Applies .normalize rules in order to each line of data.

    A line's CR (CRLF line ends) stays outside the text the rules see, so '$' anchors work and the
    recorded bytes keep their line ends."""
    if not rules:
        return data
    lines = []
    for line in data.split(b"\n"):
        cr = line.endswith(b"\r")
        text = (line[:-1] if cr else line).decode("latin-1")
        for pattern, repl in rules:
            text = pattern.sub(repl, text)
        lines.append(text.encode("latin-1") + (b"\r" if cr else b""))
    return b"\n".join(lines)


# The run-time trace of divergences (m3-divergence-trace): a program built by the new compiler appends a line
# D-0nn to the file this variable names the first time in a run that it takes the path of that row of
# DIVERGENCES-QB64PE.md; the old compiler's programs know nothing of it. Every run of the corpus and compile suites sets
# it, and a row that the program's <name>.divergences does not list fails the run.
TRACE_ENV = "QB64RUST_DIVERGENCES"


def set_trace(env: dict[str, str], trace: Path) -> None:
    """Points a run at a fresh trace file."""
    trace.unlink(missing_ok=True)
    env[TRACE_ENV] = str(trace)


def allowed_rows(path: Path) -> set[str]:
    """The rows of a <name>.divergences file (none if it does not exist): one D-0nn per line; '#' starts a
    comment."""
    rows: set[str] = set()
    if path.is_file():
        for line in path.read_text(encoding="latin-1").splitlines():
            line = line.split("#", 1)[0].strip()
            if line:
                rows.add(line)
    return rows


def divergence_rows(name: str) -> set[str]:
    """The rows that the sidecar of verification program `name` lists (--divergence selects by them)."""
    return allowed_rows(VERIFICATION_LISTS / "divergences" / f"{name}.divergences")


def traced_rows(trace: Path) -> list[str]:
    """The rows a run's trace names, in the order taken."""
    if not trace.is_file():
        return []
    taken = [line.strip() for line in trace.read_text(encoding="latin-1").splitlines()]
    return [row for row in taken if row]


def unexpected_rows(trace: Path, allowed: set[str]) -> list[str]:
    """The rows a run's trace names that are not allowed, in the order taken. D-012 is never asked of a sidecar
    (wanted_exit_code)."""
    return [row for row in traced_rows(trace) if row not in allowed and row != D012]


# DIVERGENCES-QB64PE.md D-012 (OpenSpec change basic-unit-tests, design D2): a program of the new compiler that a
# runtime error ends exits with 1 and traces D-012, where the old compiler's exits 0. One rule for every suite in
# place of a sidecar per program: with D-012 in the trace, a wanted 0 is a wanted 1; without it, the recorded
# code stands. A recording with qb64pe.exe sets the trace but its programs never write to it.
D012 = "D-012"


def wanted_exit_code(want: int, trace: Path) -> int:
    """The exit code a run must end with: `want` (the recording's, the .exitcode's or 0), or 1 for a 0 when
    the run's trace names D-012."""
    return 1 if want == 0 and D012 in traced_rows(trace) else want


def wanted_verification_text(recorded: bytes, trace: Path) -> bytes:
    """A verification recording as a run must match it: its closing `exit=0` read as `exit=1` when the run's
    trace names D-012 (wanted_exit_code). verification_text appends `exit=<code>` right after the output, on the
    output's last line when that has no line end."""
    if D012 not in traced_rows(trace):
        return recorded
    m = re.search(rb"exit=0(\r?\n)?$", recorded)
    if not m:
        return recorded
    return recorded[: m.start()] + m.group(0).replace(b"exit=0", b"exit=1")


def reset_folder(folder: Path, keep: set[str]) -> None:
    """Removes everything a previous run of the program left behind, except the names in keep."""
    for p in folder.iterdir():
        if p.name in keep:
            continue
        if p.is_dir():
            shutil.rmtree(p)
        else:
            p.unlink()


def write_expected(path: Path, data: bytes, other: Path) -> str:
    """Writes a recorded result and removes the other kind of expected file.

    Returns what changed ("" if nothing did)."""
    old = path.read_bytes() if path.is_file() else None
    replaced_other = other.is_file()
    if replaced_other:
        other.unlink()
    if old == data and not replaced_other:
        return ""
    path.write_bytes(data)
    if old is None and not replaced_other:
        return f"recorded new {path.name}"
    if old is not None:
        return f"warning: {path.name} changed"
    return f"warning: {other.name} replaced by {path.name}"


def platform_expected(out_file: Path, err_file: Path, platform: str) -> tuple[Path, Path]:
    """The .output and .err a program is judged by on platform (spec testing/golden-corpus, "Recordings
    per platform"): on Linux a Linux sidecar of either kind stands for the program's recording, so
    that the shared file of the other kind is not read; on macOS a macOS sidecar of either kind, else a Linux one;
    else the shared files. The wasm target is judged as Linux (judged_as)."""
    out_side, err_side = judged_pair(out_file, err_file, platform)
    assert err_side is not None
    return out_side, err_side


def same_as_recorded(path: Path, data: bytes) -> bool:
    """Whether data is what the recording at path holds, as a run is judged against it: .output by
    norm_output (.out.txt too), .err by norm_text, any other file byte for byte."""
    if not path.is_file():
        return False
    old = path.read_bytes()
    if path.name.endswith(".output"):
        return norm_output(old) == norm_output(data)
    if path.name.endswith(".err"):
        return norm_text(old) == norm_text(data)
    if path.name.endswith(".out.txt"):
        # As verification_test compares them, CRLF as LF: a file git keeps byte for byte (one with a NUL) is
        # stored with Windows' CRLF, and the same text with LF adds nothing for the judge.
        return norm_output(old) == norm_output(data)
    return old == data


def write_platform_expected(
    path: Path, data: bytes, other: Path | None = None, platform: str = "linux"
) -> str:
    """--record --platform linux or macos (spec testing/golden-corpus, "Recording on Linux", "Recording on
    macOS"): the platform's sidecar of the shared recording path holds data only where data is not what would be
    read without it (on Linux path, on macOS what Linux reads); a sidecar the result no longer needs is removed,
    and so is the other kind's sidecar. The shared files and Linux's are never written on macOS, nor the shared
    ones on Linux. Returns what changed ("" if nothing did)."""
    changes = []
    other_side = platform_sidecar(other, platform) if other else None
    if other_side and other_side.is_file():
        other_side.unlink()
        changes.append(f"removed {other_side.name}")
    sidecar = platform_sidecar(path, platform)
    if same_as_recorded(judged_pair(path, other, BELOW[platform])[0], data):
        if sidecar.is_file():
            sidecar.unlink()
            changes.append(f"removed {sidecar.name}")
    else:
        old = sidecar.read_bytes() if sidecar.is_file() else None
        if old != data:
            sidecar.write_bytes(data)
            changes.append(
                f"recorded new {sidecar.name}"
                if old is None
                else f"warning: {sidecar.name} changed"
            )
    return "; ".join(changes)


PASSED_BEFORE = "not run: passed before with these build inputs and these expected files"
# A program whose result depends on the clock, a device, the network, sound or the desktop: <name>.external beside
# its .bas, one line saying which (tools/legacy_tests/README.md). The pass cache never serves it.
EXTERNAL = ".external"
# A program that must not run beside others, such as one that needs gigabytes of memory: <name>.alone beside its
# .bas, one line saying why (tools/legacy_tests/README.md). With --jobs it runs after the others, one at a time.
ALONE = ".alone"


def pass_key(build: bytes, parts: list[bytes | None]) -> str:
    """The key of a program's run for --pass-cache (design D1 of the OpenSpec change testing-reset): what its
    build reads (`build`, from build_inputs) and everything else the run and its comparison read (`parts`; None
    for a file that is not there). A program whose key equals one that passed gives the same output again, so it
    is neither built nor run."""
    h = hashlib.sha256()
    framed(
        h, *(b"\0" if part is None else b"\1" + part for part in (b"pass cache 2", build, *parts))
    )
    return h.hexdigest()


def coverage_part(args) -> list[bytes]:
    """The part a pass key takes with --coverage, so that a coverage build and an ordinary build of one program
    never share a pass; none without it, so that the ordinary keys stay as they were (OpenSpec change
    merge-pass-cache, design D2)."""
    return [b"coverage"] if getattr(args, "coverage", None) else []


def serve(args, path: Path) -> bool:
    """Serves a program's remembered pass, if there is one and the run is not under --pass-cache-refresh, which runs
    every program (design D3). With --coverage its coverage record goes to the --coverage file in one append, as the
    run's would. Returns whether it was served."""
    if getattr(args, "pass_cache_refresh", False):
        return False
    try:
        record = path.read_bytes()
    except OSError:
        return False
    if record and getattr(args, "coverage", None):
        with COVERAGE_LOCK, open(args.coverage, "ab") as f:
            f.write(record)
    return True


def remember(args, path: Path | None, counts: Path) -> None:
    """Remembers a program's pass: a file named by its key, holding the coverage record its run wrote (`counts`)
    under --coverage, else empty. A run that wrote no record is remembered with none, which is what the --coverage
    file got. Written to a temporary file and renamed, so that a run cut short leaves no half record."""
    if path is None:
        return
    record = counts.read_bytes() if getattr(args, "coverage", None) and counts.is_file() else b""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(f"{path.name}.{os.getpid()}-{threading.get_ident()}.tmp")
    tmp.write_bytes(record)
    os.replace(tmp, path)


def forget(args, path: Path | None) -> None:
    """Under --pass-cache-refresh, removes the remembered pass of a program that did not pass, so that a later run
    with the cache builds and runs it (design D3)."""
    if path is not None and getattr(args, "pass_cache_refresh", False):
        path.unlink(missing_ok=True)


def toolchain_stamp(qb64: Path) -> bytes:
    """The C++ toolchain the compiler builds with (`qb64rust toolchain path`): its folder and its executables'
    names, sizes and times (the files are hundreds of megabytes; a new release changes them all)."""
    try:
        out = subprocess.run(
            [str(qb64), "toolchain", "path"], capture_output=True, text=True, timeout=60
        )
    except OSError:
        return b"toolchain: the compiler did not start"
    except subprocess.TimeoutExpired:
        return b"toolchain: the compiler did not answer"
    lines = out.stdout.splitlines()
    folder = Path(lines[0].strip()) if out.returncode == 0 and lines else None
    stamps = [f"toolchain {folder}"]
    if folder and (folder / "bin").is_dir():
        for p in sorted((folder / "bin").iterdir()):
            if p.is_file():
                st = p.stat()
                stamps.append(f"{p.name} {st.st_size} {st.st_mtime_ns}")
    if len(lines) > 1 and lines[1].startswith("system:"):
        # The system's toolchain is a folder such as /usr/bin with no bin/ of its own: its tools' versions stand
        # for it, so that an upgrade of the compiler, make or the C library runs every program again (OpenSpec
        # change merge-pass-cache, design D6).
        stamps += system_tool_versions(
            SYSTEM_TOOLS_MACOS if sys.platform == "darwin" else SYSTEM_TOOLS
        )
    return "\n".join(stamps).encode()


# The tools of a system toolchain whose versions are a part of the pass key: the C++ compiler, make and, on Linux,
# the C library (`ldd --version` names glibc's).
SYSTEM_TOOLS = ("g++", "make", "ldd")
SYSTEM_TOOLS_MACOS = ("clang++", "make")


def system_tool_versions(tools: tuple[str, ...]) -> list[str]:
    """The first line each tool prints for `--version`, or why there is none."""
    out = []
    for tool in tools:
        try:
            r = subprocess.run([tool, "--version"], capture_output=True, text=True, timeout=60)
        except OSError:
            out.append(f"{tool}: did not start")
            continue
        except subprocess.TimeoutExpired:
            out.append(f"{tool}: did not answer")
            continue
        first = (r.stdout or r.stderr).strip().splitlines()[:1]
        out.append(f"{tool}: {first[0] if first else f'no version, exit code {r.returncode}'}")
    return out


# The runner's part of every program's pass key. Raise it with a change to how a program is built, run or judged
# (a comparison, a normalization, a sidecar's meaning), so that no pass the old runner gave is served. An edit
# that changes none of these leaves it. The runner's bytes are not in the key, since then each of its edits
# would make every program of every suite build and run again. A pass served by mistake is still caught by the
# uncached run, `just merge --force`, whose --pass-cache-refresh runs every program and removes a failure's pass.
# 2: the key takes the compiled libqb the program links, not libqb's sources (design D6 of own-libqb).
RUNNER_PASS_VERSION = b"runner 2"


@functools.cache
def run_inputs(qb64: Path) -> bytes:
    """What every program's pass key takes, read once per run: the toolchain and RUNNER_PASS_VERSION. libqb is in
    each program's build_inputs, by the objects it links."""
    h = hashlib.sha256()
    framed(h, toolchain_stamp(qb64), RUNNER_PASS_VERSION)
    return h.digest()


HEX_KEY = re.compile(rb"[0-9a-f]{32}")


def build_inputs(qb64: Path, compile_cmd: list[str], cwd: Path, out: Path) -> bytes | None:
    """What the build of a program reads, without building it: the compile command run with
    `--print-build-inputs`, whose last two lines are the program's half of the driver's build key (its C++, its
    make flags, its resource, embedded and library files) and the libqb half (the bytes of the libqb objects and
    archives it links, of the libqb headers its qbx.cpp includes, and of the makefiles; design D6 of own-libqb),
    and run_inputs. None when there is none: a program the compiler rejects, one whose executable holds its build
    time (`uncached`), or the old compiler."""
    if is_old_compiler(qb64):
        return None
    rc, timed_out = run_proc([*compile_cmd, "--print-build-inputs"], cwd, out, COMPILE_TIMEOUT)
    if timed_out or rc != 0:
        return None
    words = out.read_bytes().split()
    if len(words) < 2 or not all(HEX_KEY.fullmatch(w) for w in words[-2:]):
        return None
    return words[-2] + words[-1] + run_inputs(qb64)


def data_files(folder: Path) -> bytes | None:
    """What a program's <name>.files folder holds, for pass_key: every file by its path in the
    folder and its bytes, in the order of the paths. None when there is no such folder."""
    if not folder.is_dir():
        return None
    h = hashlib.sha256()
    for p in sorted(q for q in folder.rglob("*") if q.is_file()):
        framed(h, p.relative_to(folder).as_posix().encode(), p.read_bytes())
    return h.digest()


def only_sources(folder: Path) -> bool:
    """Whether every file of a <name>.files folder is a BASIC source (.bas, .bi, .bm), which the compile reads
    (a module, an included file), so that it may stand beside .norun or .err."""
    return all(p.suffix.lower() in (".bas", ".bi", ".bm") for p in folder.rglob("*") if p.is_file())


def script_of(bas: Path) -> tuple[Path, str] | None:
    """For the test of a script, <name>.<script>.bas (no such file), the program <name>.bas and the
    script's name; None for a program."""
    prog, dot, script = bas.stem.partition(".")
    if not dot or "." in script or bas.is_file():
        return None
    src = bas.with_name(f"{prog}.bas")
    return (src, script) if src.is_file() else None


def scripts(bas: Path) -> list[Path]:
    """The tests of the scripts of program bas: <name>.<script>.bas for each <name>.<script>.keys
    beside it (a script name holds no dot)."""
    found = []
    for keys in bas.parent.glob(f"{glob.escape(bas.stem)}.*.keys"):
        script = keys.name[len(bas.stem) + 1 : -len(".keys")]
        if script and "." not in script:
            found.append(bas.with_name(f"{bas.stem}.{script}.bas"))
    return sorted(found)


def corpus_tests(root: Path, pattern: str) -> list[Path]:
    """The tests of the corpus folder root whose names match pattern: each program, and each
    script of a program (scripts)."""
    tests = []
    for bas in root.rglob("*.bas"):
        tests += [t for t in [bas, *scripts(bas)] if fnmatch.fnmatch(t.name, pattern)]
    return sorted(tests)


class SharedBuilds:
    """The builds a run makes once for all the tests of a program with scripts: (rc, timed out,
    executable, compiler output) by build folder, the first test of the program builds and the
    others wait for it."""

    def __init__(self):
        """Start with no builds and no build folder locked."""
        self.lock = threading.Lock()
        self.locks: dict[Path, threading.Lock] = {}
        self.done: dict[Path, tuple] = {}

    def get(self, folder: Path, build):
        """The build of the folder: made by `build()` for the first caller, which the others wait
        for."""
        with self.lock:
            lock = self.locks.setdefault(folder, threading.Lock())
        with lock:
            if folder not in self.done:
                self.done[folder] = build()
            return self.done[folder]


# One append at a time to the --coverage file and to the --trace-values file: each run's record
# goes in whole.
COVERAGE_LOCK = threading.Lock()


def instrument_flags(args) -> list[str]:
    """The compiler's options of --coverage, --trace-values, --call-trace and --sanitize, for a compile line."""
    flags = []
    if getattr(args, "coverage", None):
        flags.append("--coverage")
    if getattr(args, "libqb_coverage", None):
        flags.append("--libqb-coverage")
    if getattr(args, "trace_values", None):
        flags.append("--trace-values")
    if getattr(args, "call_trace", False):
        flags.append("--call-trace")
    if getattr(args, "sanitize", None):
        flags += ["--sanitize", args.sanitize]
    return flags


# The name, before `.<process>`, of the files in the results folder that hold a --sanitize run's reports.
SANITIZER_LOG = "sanitizer"


def toolchain_bin(qb64: Path) -> Path | None:
    """The `bin` folder of the C++ toolchain the compiler builds with (`qb64rust toolchain path`); None when it
    has none (the system's toolchain) or the compiler does not say."""
    try:
        out = subprocess.run(
            [str(qb64), "toolchain", "path"], capture_output=True, text=True, timeout=60
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    lines = out.stdout.splitlines()
    folder = Path(lines[0].strip()) / "bin" if out.returncode == 0 and lines else None
    return folder if folder and folder.is_dir() else None


def sanitizer_setup(results: Path, tools: Path | None, environ) -> None:
    """Prepares `environ`, which every program of the run inherits, for a --sanitize run. Each report goes to a
    file SANITIZER_LOG.<process> in `results`, whose earlier ones are removed. Leaks are not looked for: libqb
    frees little at exit. `tools`, the toolchain's `bin`, goes first on PATH: on Windows a program built with
    the sanitizer loads its runtime from there."""
    results.mkdir(parents=True, exist_ok=True)
    for old in results.glob(f"{SANITIZER_LOG}.*"):
        old.unlink()
    # In quotes: a Windows path holds a colon, which separates the options.
    environ["ASAN_OPTIONS"] = f"detect_leaks=0:log_path='{results / SANITIZER_LOG}'"
    if tools is not None:
        environ["PATH"] = f"{tools}{os.pathsep}{environ.get('PATH', '')}"


def sanitizer_reports(results: Path) -> list[tuple[str, str]]:
    """Each report of a --sanitize run: a line with its file's name and the error it names, and its whole text."""
    found = []
    for path in sorted(results.glob(f"{SANITIZER_LOG}.*")):
        # ASCII, so that any console or log can print it.
        text = path.read_text(encoding="ascii", errors="backslashreplace")
        first = next((line for line in text.splitlines() if "ERROR: " in line), "")
        error = first.split("ERROR: ", 1)[-1].strip() or "a report with no ERROR line"
        found.append((f"{path.name}: {error}", text))
    return found


CALL_STACK_LINE = b"Call stack:"
# A row of the block: two spaces, then a procedure's kind or one of the block's own names (spec
# compiler/call-trace). A line the program prints with two spaces of its own (`  then`) is not one.
CALL_STACK_ROW = re.compile(rb"  (SUB |FUNCTION |Main module|Error handler|\.\.\. )")


def without_call_stacks(args, data: bytes) -> bytes:
    """With --call-trace, `data` without the `Call stack:` block of each runtime error: that line and
    the rows after it (CALL_STACK_ROW). Otherwise `data`."""
    if not getattr(args, "call_trace", False):
        return data
    out, in_block = [], False
    for line in data.splitlines(keepends=True):
        bare = line.rstrip(b"\r\n")
        if bare == CALL_STACK_LINE:
            in_block = True
            continue
        if in_block and CALL_STACK_ROW.match(bare):
            continue
        in_block = False
        out.append(line)
    return b"".join(out)


def values_file(counts: Path) -> Path:
    """The file of a run's value-trace record, beside the file of its counts."""
    return counts.with_name(counts.name.removesuffix("-coverage.txt") + "-values.txt")


def coverage_env(args, env: dict, counts: Path) -> None:
    """With --coverage, the run writes its counts to `counts` (removed first). With --trace-values,
    it writes its record of values to the file beside it (values_file)."""
    if getattr(args, "coverage", None):
        counts.unlink(missing_ok=True)
        env["QB64RUST_COVERAGE"] = str(counts)
    if getattr(args, "trace_values", None):
        values_file(counts).unlink(missing_ok=True)
        env["QB64RUST_TRACE"] = str(values_file(counts))
    if getattr(args, "libqb_coverage", None):
        for raw in libqb_raw_files(counts):
            raw.unlink(missing_ok=True)
        # %p: each process of the run, a program and any it starts, writes a file of its own.
        env["LLVM_PROFILE_FILE"] = str(counts.with_name(libqb_raw_stem(counts) + "%p.profraw"))


def append_counts(args, counts: Path, timed_out: bool) -> None:
    """With --coverage, a run's counts go to the --coverage file in one append. A run cut short may
    have left half a record: its counts are left out, and the timeout fails the test. The same
    for the record of values and the --trace-values file."""
    for to, record in (
        (getattr(args, "coverage", None), counts),
        (getattr(args, "trace_values", None), values_file(counts)),
    ):
        if to and record.is_file() and not timed_out:
            with COVERAGE_LOCK, open(to, "ab") as f:
                f.write(record.read_bytes())


@dataclass
class LibqbCoverage:
    """What --libqb-coverage needs, found once per run of the runner (OpenSpec change libqb-coverage)."""

    out: Path
    """The records file."""
    root: Path
    """The copy of libqb the coverage builds build in, which the lcov's paths are cut from."""
    profdata: Path
    """The toolchain's llvm-profdata."""
    cov: Path
    """The toolchain's llvm-cov."""
    seen: set[str]
    """The sets of counted lines already written to `out` by this run (libqb_lcov.record)."""


# Seconds the conversion of one run's counts may take: about 1 s measured (design D3 of libqb-coverage).
LIBQB_CONVERT_TIMEOUT = 300


def libqb_raw_stem(counts: Path) -> str:
    """The start of the names of a run's raw libqb counts files, beside its --coverage counts file."""
    return counts.name.removesuffix("-coverage.txt") + "-libqb-"


def libqb_raw_files(counts: Path) -> list[Path]:
    """The raw libqb counts files a run wrote, one per process."""
    return sorted(counts.parent.glob(glob.escape(libqb_raw_stem(counts)) + "*.profraw"))


def libqb_coverage_setup(qb64: Path, out: Path) -> LibqbCoverage | str:
    """The tools and the copy of libqb of a --libqb-coverage run, or why it cannot run. The copy is the
    one the compiler builds from, libqb/ unless QB64RUST_LIBQB_ROOT names another; its coverage objects go
    into a folder of their own (OpenSpec change libqb-build-folder, design D4)."""
    try:
        found = subprocess.run(
            [str(qb64), "toolchain", "path"], capture_output=True, text=True, timeout=60
        )
    except OSError as e:
        return f"--libqb-coverage: the compiler did not start: {e}"
    except subprocess.TimeoutExpired:
        return "--libqb-coverage: the compiler did not answer"
    lines = found.stdout.splitlines()
    if found.returncode != 0 or not lines:
        return f"--libqb-coverage: no toolchain: {found.stdout}{found.stderr}".strip()
    bin_dir = Path(lines[0].strip()) / "bin"
    profdata, cov = bin_dir / "llvm-profdata.exe", bin_dir / "llvm-cov.exe"
    for tool in (profdata, cov):
        if not tool.is_file():
            return f"--libqb-coverage: the toolchain has no {tool.name}"
    root = Path(os.environ.get("QB64RUST_LIBQB_ROOT") or REPO / "libqb").resolve()
    return LibqbCoverage(out.resolve(), root, profdata, cov, set())


def append_libqb_counts(args, counts: Path, exe: Path, program: str, timed_out: bool) -> None:
    """With --libqb-coverage, turns a run's raw libqb counts into one record (libqb_lcov) and appends it
    to the records file; a run that wrote none, or whose counts cannot be read, gives a record saying
    why. The raw files are removed."""
    lc: LibqbCoverage | None = getattr(args, "libqb_coverage", None)
    if not lc:
        return
    raws = libqb_raw_files(counts)
    files = None
    if not raws:
        why = "timeout" if timed_out else "no counts written"
    else:
        try:
            files = libqb_lcov.counts_of_run(
                lc.profdata, lc.cov, raws, exe, str(lc.root), LIBQB_CONVERT_TIMEOUT
            )
        except subprocess.CalledProcessError as e:
            why = f"counts not read: {Path(e.cmd[0]).name} exit code {e.returncode}"
        except subprocess.TimeoutExpired as e:
            why = f"counts not read: {Path(e.cmd[0]).name} took more than {LIBQB_CONVERT_TIMEOUT} s"
        except libqb_lcov.RecordError as e:
            why = f"counts not read: {e}"
        except OSError as e:
            # A tool that did not start, or a file it could not write: a record, not a lost run.
            why = f"counts not read: {e}"
        finally:
            for p in raws:
                p.unlink(missing_ok=True)
    with COVERAGE_LOCK:
        if files is not None:
            rec = libqb_lcov.record(program, files, lc.seen)
        else:
            rec = libqb_lcov.no_counts_record(program, why)
        with open(lc.out, "a", encoding="utf-8", newline="\n") as f:
            f.write(json.dumps(rec, separators=(",", ":")) + "\n")


def corpus_test(
    bas: Path, args, results: Path, qb_root: Path, corpus_root: Path, known: dict[str, str]
) -> Result:
    """Runs (or with --record, records) one program of the corpus suite, or one script of a
    program (module docstring)."""
    group = bas.parent.relative_to(corpus_root).as_posix()
    name = bas.stem
    tdir = bas.parent
    key = f"{group.replace('/', '-')}-{name}"
    # A script's test runs its program's source, with the program's data files.
    script = script_of(bas)
    src = script[0] if script else bas
    prog = src.stem
    platform = platform_of(args)
    # The shared recordings, which a recording on Linux or macOS never writes, and the ones the program is
    # judged by on this platform (its sidecars where there are some).
    shared_err, shared_out = tdir / f"{name}.err", tdir / f"{name}.output"
    out_file, err_file = platform_expected(shared_out, shared_err, platform)
    linux_record = args.record and platform in BELOW
    wasm = platform == WASM
    norun = (tdir / f"{name}.norun").is_file()
    present = [p.suffix for p in (out_file, err_file) if p.is_file()]
    if norun:
        present.append(".norun")
    kind = "compile-only" if norun else ("error" if err_file.is_file() else "output")
    r = Result("corpus", f"{group}/{name}", kind)
    t0 = time.time()

    def finish(status="PASS", stage="", detail=""):
        return r.end(t0, status, stage, detail)

    # The program's pass in the cache, once its key is known: a failure removes it under --pass-cache-refresh.
    remembered: Path | None = None

    def fail(stage, detail=""):
        forget(args, remembered)
        return finish("FAIL", stage, detail)

    # A known failure without an expected file (it hangs, or loops forever) cannot pass: compile it,
    # never run it.
    skip_run = not present and f"corpus:{group}/{name}" in known
    if len(present) > 1:
        return fail("expected", f"more than one of .output, .err, .norun: {', '.join(present)}")
    # A screen program (<name>.screen, empty before its first recording): the state of the screen
    # it leaves is compared as well as its output.
    screen_file = tdir / f"{name}.screen"
    screen = screen_file.is_file()
    if script and not screen_file.is_file():
        if not args.record:
            return fail("expected", f"no {screen_file.name} (record it with --record)")
        screen = True
    if screen and (norun or err_file.is_file()):
        return fail("expected", f".screen beside {present[0]}: a screen program runs")
    keys_file = tdir / f"{name}.keys"
    if keys_file.is_file() and not screen:
        return fail("expected", ".keys without .screen: only a screen program is given keys")
    # <name>.files: the data files the program reads, copied beside it before it is compiled. Only BASIC sources
    # (an included file, a module) may stand beside .norun or .err: the compile reads them.
    files_dir = tdir / f"{prog}.files"
    if files_dir.is_dir() and (norun or err_file.is_file()) and not only_sources(files_dir):
        return fail("expected", f".files beside {present[0]}: a program with data files runs")
    exitcode_file = tdir / f"{name}.exitcode"
    if exitcode_file.is_file() and (norun or err_file.is_file()):
        return fail("expected", f".exitcode beside {present[0]}: only a program that runs has one")
    if screen and any(c.isspace() for c in SCREEN_STATE_SOURCE.as_posix()):
        return fail("screen", f"a blank in the path of {SCREEN_STATE_SOURCE.name}: make splits it")
    if not present and not args.record and not skip_run:
        return fail("expected", "no .output, .err or .norun (record it with --record)")
    rules = load_normalize(tdir / f"{name}.normalize")

    # A fresh folder per program: files it creates stay out of the repo and out of other tests.
    work = results / key
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    shutil.copyfile(src, work / src.name)
    if files_dir.is_dir():
        shutil.copytree(files_dir, work, dirs_exist_ok=True)
    exe = exe_path(work, name, platform)

    old = is_old_compiler(args.qb64)
    flags = ["-f:OptimizeCppProgram=true"] if args.cpp_opt else []
    if screen:
        flags.append(f"-f:ExtraLinkerFlags={SCREEN_STATE_SOURCE.as_posix()}")
    flags.extend(instrument_flags(args))

    def compile_cmd(qb64: Path, out: Path) -> list[str]:
        return [
            str(qb64),
            *flags,
            "-q",
            "-m",
            "-x",
            *target_args(platform),
            *include_root_args(args.qb64),
            *fixes_args(args),
            src.name,
            "-o",
            str(out),
        ]

    def build(folder: Path, out: Path, build_key: str) -> tuple[int | None, bool, Path]:
        """Compiles the program in folder (which holds it and its data files) into out."""
        compile_out = results / f"{build_key}-compile_result.txt"
        with contextlib.ExitStack() as stack:
            # Only qb64pe builds in its own internal/temp: the clone's, or with --jobs this worker's
            # private copy's (CompilerCopies).
            qb64, build_root = args.qb64, qb_root
            if old and args.copies:
                build_root = stack.enter_context(args.copies.lease())
                qb64 = build_root / QB64PE
            if old:
                clear_temp(build_root)
            rc, timed_out = run_proc(compile_cmd(qb64, out), folder, compile_out, COMPILE_TIMEOUT)
            if old:
                copy_if_exists(
                    build_root / "internal" / "temp" / "compilelog.txt",
                    results / f"{build_key}-compilelog.txt",
                )
        return rc, timed_out, compile_out

    def passed(detail=""):
        shutil.rmtree(work, ignore_errors=True)
        return finish(detail=detail)

    noprompt = noprompt_of(tdir, name)
    stdin_file = tdir / f"{name}.stdin"
    # <name>.exitcode: the exit code the program must end with (END n, SYSTEM n), as the process
    # reports it (Python's returncode: on Windows the unsigned 32-bit value, on Linux its low 8 bits,
    # exit_code_on); without it, 0.
    want_rc = exit_code_on(
        platform,
        int(exitcode_file.read_text(encoding="latin-1").strip()) if exitcode_file.is_file() else 0,
    )
    # --pass-cache: a program that passed with these build inputs (design D1 of testing-reset), this source and
    # these expected and input files is neither built nor run again. Never with --record, which is what makes the
    # expected files; never for a program marked .external, one that does not run or the old compiler's.
    pass_cache = getattr(args, "pass_cache", None)
    if (
        pass_cache
        and not args.record
        and not old
        and kind == "output"
        and not skip_run
        and not (tdir / f"{prog}{EXTERNAL}").is_file()
    ):
        build_in = build_inputs(
            args.qb64, compile_cmd(args.qb64, exe), work, results / f"{key}-inputs.txt"
        )
        if build_in is not None:
            parts = [
                src.read_bytes(),
                read_if_file(out_file),
                read_if_file(screen_file),
                read_if_file(keys_file),
                read_if_file(stdin_file),
                read_if_file(tdir / f"{name}.normalize"),
                read_if_file(exitcode_file),
                read_if_file(tdir / f"{name}.divergences"),
                data_files(files_dir),
                noprompt.encode(),
                Path(__file__).with_name("press_any_key.py").read_bytes()
                if os.name == "nt"
                else None,
                *coverage_part(args),
            ]
            remembered = pass_cache / pass_key(build_in, parts)
            if serve(args, remembered):
                return passed(PASSED_BEFORE)

    # The tests of a program with scripts share one build in a run: in a folder of its own, from
    # which each copies the executable.
    builds = getattr(args, "builds", None)
    if builds is not None and (script or scripts(bas)):
        prog_key = f"{group.replace('/', '-')}-{prog}"
        folder = results / f"{prog_key}-build"

        def build_once():
            if folder.exists():
                shutil.rmtree(folder)
            folder.mkdir(parents=True)
            shutil.copyfile(src, folder / src.name)
            if files_dir.is_dir():
                shutil.copytree(files_dir, folder, dirs_exist_ok=True)
            return build(folder, folder / f"{prog}{EXE}", prog_key)

        rc, timed_out, compile_out = builds.get(folder, build_once)
        if (folder / f"{prog}{EXE}").is_file():
            shutil.copy2(folder / f"{prog}{EXE}", exe)
    else:
        rc, timed_out, compile_out = build(work, exe, key)
    if timed_out:
        return fail("compile", "timeout")

    if rc != 0:
        if exe.exists():
            return fail("exe exists", "exe produced although the compile failed")
        got = apply_normalize(compile_out.read_bytes(), rules)
        if skip_run or screen:
            return fail("compile", f"exit code {rc}")
        if args.record and not norun:
            r.kind = "error"
            if not is_old_compiler(args.qb64):
                # A crash or a failed C++ build is not a rejection of the program: record only a
                # summary with a real error.
                why = new_compiler_rejection(rc, compile_out.read_bytes())
                if why:
                    return fail("record", f"not recorded: {why}")
            if linux_record:
                return passed(write_platform_expected(shared_err, got, shared_out, platform))
            return passed(write_expected(err_file, got, out_file))
        if kind != "error":
            return fail("compile", f"exit code {rc}")
        if not is_old_compiler(args.qb64):
            why = new_compiler_rejection(rc, compile_out.read_bytes())
            return fail("error result", why) if why else passed()
        if norm_text(err_file.read_bytes()) != norm_text(got):
            return fail("error result", "compiler output differs from .err")
        return passed()

    if kind == "error" and not args.record:
        return fail("compile", "compiled successfully, expected an error")
    if not exe.exists():
        return fail("exe exists", "no executable produced")
    if norun:
        return passed()
    if skip_run:
        shutil.rmtree(work, ignore_errors=True)
        return fail("run", "not run: known failure with no expected file")

    r.kind = "output"
    env = run_env(noprompt, results / f"{key}-log.txt")
    # <name>.stdin: the program's standard input is a copy of that file, kept beside the results so
    # that the program's own folder holds only what the program finds without the sidecar.
    stdin_copy = None
    if stdin_file.is_file():
        stdin_copy = results / f"{key}-stdin.txt"
        shutil.copyfile(stdin_file, stdin_copy)
    # <name>.keys: the keys a screen program is given (tools/screen), copied like .stdin.
    if keys_file.is_file():
        keys_copy = results / f"{key}-keys.txt"
        shutil.copyfile(keys_file, keys_copy)
        env["QB64_SCREEN_KEYS"] = str(keys_copy)
    # --full-states: this test's digests are full states, to look at.
    full_states = getattr(args, "full_states", None) == f"{group}/{name}"
    if full_states:
        env["QB64_SCREEN_DIGEST_AS_STATE"] = "1"
    if browser_skipped(exe, platform):
        shutil.rmtree(work, ignore_errors=True)
        r.kind = "skipped"
        return finish("SKIP", "skipped", BROWSER_SKIP)
    if wasm:
        # Node reads its standard input as a Linux program does: END's prompt reads it, never a console key.
        cmd = run_line(exe, platform)
        flags = subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0
    elif os.name == "nt":
        # END waits for a console key event, which the null device never sends (press_any_key.py).
        cmd = [sys.executable, str(Path(__file__).with_name("press_any_key.py"))]
        # A screen program's window goes on a desktop that is never shown (press_any_key.py).
        if screen and os.environ.get("QB64RUST_SHOW_WINDOWS") != "1":
            cmd.append("--hidden-desktop")
        cmd.append(str(exe))
        if stdin_copy:
            cmd.append(str(stdin_copy))
        flags = subprocess.CREATE_NO_WINDOW
    else:
        cmd, flags = [str(exe)], 0
    outputs: list[bytes] = []
    states: list[bytes] = []
    codes: list[int] = []
    for run in range(1, 3 if args.record else 2):
        reset_folder(work, {src.name} | built_files(exe, platform))
        if files_dir.is_dir():
            # Fresh for every run: the first one may have changed or removed a data file.
            shutil.copytree(files_dir, work, dirs_exist_ok=True)
        run_out = results / f"{key}-run{run}-output.txt"
        state_out = results / f"{key}-run{run}-screen.txt"
        trace = results / f"{key}-run{run}-divergences.txt"
        set_trace(env, trace)
        if screen:
            state_out.unlink(missing_ok=True)
            env["QB64_SCREEN_STATE"] = str(state_out)
        counts = results / f"{key}-run{run}-coverage.txt"
        coverage_env(args, env, counts)
        link_opengl(exe)
        rc, timed_out = run_proc(
            cmd,
            work,
            run_out,
            CORPUS_RUN_TIMEOUT,
            env=env,
            merge_stderr=True,
            creationflags=flags,
            stdin_path=stdin_copy if os.name != "nt" or wasm else None,
        )
        append_counts(args, counts, timed_out)
        append_libqb_counts(args, counts, exe, f"{key}-run{run}", timed_out)
        if timed_out:
            return fail("run", "timeout")
        # A recording takes any code (two runs must agree); a check wants the .exitcode's, or 0, or 1 for a
        # 0 when the trace names D-012.
        want = wanted_exit_code(want_rc, trace)
        if rc != want and not args.record:
            return fail("run", f"exit code {rc}" + (f", expected {want}" if want else ""))
        codes.append(rc)
        run_bytes = without_call_stacks(args, run_out.read_bytes())
        outputs.append(apply_normalize(platform_neutral(run_bytes, platform), rules))
        if screen:
            # A build that lost the state file, or a program killed before exit(), must not pass.
            if not state_out.is_file():
                return fail("screen", "no screen state written")
            states.append(state_out.read_bytes())

    if args.record:
        if outputs[0] != outputs[1]:
            return fail("record", "non-deterministic: the two runs differ after normalisation")
        if screen and states[0] != states[1]:
            return fail("record", "non-deterministic: the screen states of the two runs differ")
        if codes[0] != codes[1]:
            return fail("record", f"non-deterministic: exit codes {codes[0]} and {codes[1]}")
        if linux_record:
            # Only the output has a Linux or macOS sidecar: an exit code or a screen state of its own would need
            # a sidecar the runner does not read.
            on = "macOS" if platform == MACOS else "Linux"
            if codes[0] != want_rc:
                return fail(
                    "record", f"exit code {codes[0]} on {on}, {want_rc} recorded: no sidecar for it"
                )
            if (
                screen
                and screen_file.is_file()
                and norm_output(screen_file.read_bytes()) != norm_output(states[0])
            ):
                return fail("record", f"the screen state differs on {on}: no sidecar for it")
            return passed(write_platform_expected(shared_out, outputs[0], shared_err, platform))
        changes = [write_expected(out_file, outputs[0], err_file)]
        # The exit code: a file only for one that is not 0.
        if codes[0] != 0:
            changes.append(write_recorded(exitcode_file, f"{codes[0]}\n".encode()))
        elif exitcode_file.is_file():
            exitcode_file.unlink()
            changes.append(f"removed {exitcode_file.name}")
        if screen:
            # The empty file that marks a new screen program, or none for a new script.
            first = not screen_file.is_file() or screen_file.stat().st_size == 0
            change = write_recorded(screen_file, states[0])
            changes.append(f"recorded new {screen_file.name}" if first and change else change)
        return passed("; ".join(c for c in changes if c))
    if norm_output(out_file.read_bytes()) != norm_output(outputs[0]):
        return fail("result", "program output differs from .output")
    odd = unexpected_rows(trace, allowed_rows(tdir / f"{name}.divergences"))
    if odd:
        return fail("divergences", "took " + ", ".join(odd) + " of DIVERGENCES-QB64PE.md")
    if full_states:
        return fail("screen", f"--full-states: the states are in {state_out.name}, not compared")
    if screen and norm_output(screen_file.read_bytes()) != norm_output(states[0]):
        return fail("screen", "screen state differs from .screen")
    remember(args, remembered, results / f"{key}-run1-coverage.txt")
    return passed()


def bash_exit_code(rc: int) -> int:
    """A Windows exit code as Git Bash's $? reports it (measured 2026-10-10 with ExitProcess).

    The verification files were recorded by a shell script, so their "exit=" lines hold these
    values: the low byte of an ordinary code; 139, 132 and 130 for an access violation, an illegal
    instruction and Ctrl+C; 127 for every other code from 0xC0000000 (e.g. an integer division
    overflow, a stack overflow)."""
    rc &= 0xFFFFFFFF
    if rc < 0xC0000000:
        return rc & 0xFF
    return {0xC0000005: 139, 0xC000001D: 132, 0xC000013A: 130}.get(rc, 127)


def git_sees_text(data: bytes) -> bool:
    """Git's test for text=auto (convert.c, gather_stats and convert_is_binary): no NUL, no CR
    without LF, and at most one control character per 128 other characters."""
    if b"\0" in data or b"\r" in data.replace(b"\r\n", b""):
        return False
    body = data[:-1] if data.endswith(b"\x1a") else data  # a final Ctrl+Z is not counted
    odd = sum(1 for c in body if c == 127 or (c < 32 and c not in b"\b\t\n\r\f\x1b"))
    printable = len(body) - odd - body.count(b"\r") - body.count(b"\n")
    return (printable >> 7) >= odd


def write_recorded(path: Path, data: bytes) -> str:
    """Writes a recorded verification file unless it already holds data.

    A text file that differs only by CRLF against LF is left alone: the compiler and the programs
    write CRLF, and git stores these files with LF (.gitattributes: text=auto). A file git takes
    for binary is stored as it is, so it is compared byte for byte. Returns what changed ("" if
    nothing did)."""
    old = path.read_bytes() if path.is_file() else None
    if old == data:
        return ""
    if (
        old is not None
        and git_sees_text(old)
        and git_sees_text(data)
        and old.replace(b"\r\n", b"\n") == data.replace(b"\r\n", b"\n")
    ):
        return ""
    path.write_bytes(data)
    return f"recorded new {path.name}" if old is None else f"warning: {path.name} changed"


def verification_test(bas: Path, args, results: Path, qb_root: Path) -> Result:
    """Records one program of the verification suite (module docstring)."""
    name = bas.stem
    tdir = bas.parent
    r = Result("verification", name, "recorded")
    t0 = time.time()
    exe = tdir / f"{name}{EXE}"
    exe.unlink(missing_ok=True)
    # On Linux only <name>.linux.out.txt is written, where the result differs from <name>.out.txt (spec
    # testing/golden-corpus, "Recording on Linux"); the shared files are Windows' recordings. On macOS only
    # <name>.macos.out.txt, where the result differs from what Linux reads ("Recording on macOS").
    linux = platform_of(args) in BELOW
    clear_temp(qb_root)
    env = program_env()
    env["QB64PE_NOPROMPT"] = "y"
    # Both go to the results folder first: a compile that times out leaves the recorded files alone.
    compile_out = results / f"{name}-compile.txt"
    # A folder of the sidecar is the compiler's folder: a copy of the release with it (module docstring).
    compiler, compiler_root = args.qb64, qb_root
    try:
        folder = root_folder(tdir, name)
        if folder is not None:
            copies = getattr(args, "root_copies", None) or results.parent / "qb64pe-root"
            compiler_root = root_copy(qb_root, tdir / folder, copies / folder)
            compiler = compiler_root / QB64PE
        placed = place_root_files(tdir, name, compiler_root)
    except (OSError, ValueError) as e:
        r.status, r.stage, r.detail = "FAIL", "expected", f"{e}; nothing recorded"
        return r
    try:
        rc, timed_out = run_proc(
            [str(compiler), "-x", "-q", "-m", bas.name, "-o", str(exe)],
            tdir,
            compile_out,
            COMPILE_TIMEOUT,
            env=env,
            merge_stderr=True,
        )
    finally:
        remove_placed(placed)
    if timed_out:
        return r.end(t0, "FAIL", "compile", "timeout; nothing recorded")

    changes = (
        []
        if linux
        else [
            write_recorded(
                tdir / f"{name}.compile.txt",
                mask_folder(compile_out.read_bytes(), tdir)
                + f"exit={bash_exit_code(rc)}\n".encode(),
            )
        ]
    )
    if exe.is_file():
        env["QB64PE_NOPROMPT"] = noprompt_of(tdir, name)
        stdin_file = tdir / f"{name}.stdin"
        run_out = results / f"{name}-out.txt"
        log = results / f"{name}-log.txt"
        log_env(env, log)
        # A hung program (e.g. screen PRINT with a comma under a redirected $CONSOLE) would block
        # forever.
        link_opengl(exe)
        rc, timed_out = run_proc(
            [str(exe)],
            tdir,
            run_out,
            VERIFICATION_RUN_TIMEOUT,
            env=env,
            merge_stderr=True,
            stdin_path=stdin_file if stdin_file.is_file() else None,
            ask_first=True,  # as `timeout` did under run.sh: the pending prompt is recorded
        )
        out = verification_text(
            platform_neutral(run_out.read_bytes(), platform_of(args)), rc, timed_out, tdir
        )
        logged = program_log(log, tdir, platform_of(args))
    else:
        out = NOT_COMPILED
        logged = b""
    if linux:
        unrecorded = (
            load_known_list(VERIFICATION_LISTS / MACOS_UNRECORDED)
            if platform_of(args) == MACOS
            else {}
        )
        cause = unrecorded.get(f"verification:{name}")
        if cause is not None:
            r.detail = f"not recorded on macOS ({MACOS_UNRECORDED}: {cause})"
            return r.timed(t0)
        changes.append(
            write_platform_expected(tdir / f"{name}.out.txt", out, platform=platform_of(args))
        )
        r.detail = "; ".join(c for c in changes if c)
        return r.timed(t0)
    changes.append(write_recorded(tdir / f"{name}.out.txt", out))
    # <name>.log.txt: only for a program that logged entries of its own.
    log_file = tdir / f"{name}.log.txt"
    if logged:
        changes.append(write_recorded(log_file, logged))
    elif log_file.is_file():
        log_file.unlink()
        changes.append(f"removed {log_file.name}")
    r.detail = "; ".join(c for c in changes if c)
    return r.timed(t0)


NOT_COMPILED = b"(not compiled)\n"


def root_lines(root: Path, name: str) -> list[str]:
    """The paths <name>.root lists (module docstring), relative to root."""
    sidecar = root / f"{name}.root"
    if not sidecar.is_file():
        return []
    lines = (line.split("#", 1)[0].strip() for line in sidecar.read_text("latin-1").splitlines())
    return [line for line in lines if line]


def root_files(root: Path, name: str) -> list[str]:
    """The lines of <name>.root that name no folder of root: files named relative to the compiler's folder
    (a missing file is among them, for place_root_files to report)."""
    return [line for line in root_lines(root, name) if not (root / line).is_dir()]


def root_folder(root: Path, name: str) -> str | None:
    """The line of <name>.root that names a folder of root (the compiler's folder, module docstring), or
    None; two such lines are an error."""
    folders = [line for line in root_lines(root, name) if (root / line).is_dir()]
    if len(folders) > 1:
        raise ValueError(f"{name}.root names two folders: {', '.join(folders)}")
    return folders[0].rstrip("/\\") if folders else None


def place_root_folder(root: Path, name: str, compiler_root: Path) -> bool:
    """Copies the contents of the folder <name>.root names (root_folder) under compiler_root; False when
    there is none."""
    folder = root_folder(root, name)
    if folder is None:
        return False
    shutil.copytree(root / folder, compiler_root, dirs_exist_ok=True)
    return True


# The stamp of a copy of the release made for a folder of a .root sidecar (root_copy).
ROOT_STAMP = "root-stamp.txt"


def root_copy(qb_root: Path, folder: Path, root: Path) -> Path:
    """Makes root a copy of the release whose own folder holds folder's contents (module docstring): the
    clone's qb64pe.exe, Makefile (qb64pe.exe runs make with it from its own folder) and settings/, a
    directory junction `internal` to the clone's internal/ (qb64pe.exe finds internal/ and the folder's
    libraries/ beside itself, and writes only into internal/temp, which the clone's lock guards), and the
    folder's files. A copy whose stamp (the clone's qb64pe.exe and Makefile by size and time, its settings
    by content, the folder by content) is current is kept; else it is made again.
    Raises OSError when the junction cannot be made (no fallback copies the toolchain)."""
    settings = clone_settings(qb_root)
    h = hashlib.sha256()
    stamp_by_time(h, qb_root, [qb_root / QB64PE, qb_root / "Makefile"])
    stamp_settings(h, settings)
    h.update(tree_digest([folder]))
    stamp = h.hexdigest()
    stamp_file = root / ROOT_STAMP
    if stamp_file.is_file() and stamp_file.read_text(encoding="ascii").strip() == stamp:
        return root
    remove_root_copy(root)
    root.mkdir(parents=True)
    copy_release(qb_root, root, settings)
    make_junction(qb_root / "internal", root / "internal")
    shutil.copytree(folder, root, dirs_exist_ok=True)
    # Written last: a copy that was interrupted has no stamp and is made again.
    stamp_file.write_text(stamp, encoding="ascii")
    return root


def is_junction(path: Path) -> bool:
    """Whether path is a directory junction (Windows) or a symbolic link."""
    try:
        st = os.lstat(path)
    except OSError:
        return False
    if os.name == "nt":
        return bool(getattr(st, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT)
    return os.path.islink(path)


def make_junction(target: Path, link: Path) -> None:
    """Makes link a directory junction to target (a symbolic link outside Windows)."""
    if os.name == "nt":
        import _winapi  # pylint: disable=import-outside-toplevel

        try:
            _winapi.CreateJunction(str(target), str(link))
        except OSError as e:
            raise OSError(f"could not make the junction {link} to {target}: {e}") from e
    else:
        os.symlink(target, link, target_is_directory=True)


def remove_root_copy(root: Path) -> None:
    """Removes a copy made by root_copy, the junction first and as a junction, so that nothing of the
    clone's internal/ is touched. A real internal/ folder there is not the runner's: an error."""
    if not root.exists():
        return
    internal = root / "internal"
    if internal.exists() or is_junction(internal):
        if not is_junction(internal):
            raise OSError(
                f"{internal} is a real folder, not the runner's junction; not removing it"
            )
        # A junction is removed as a folder, a symbolic link (outside Windows) as a file.
        if os.name == "nt":
            os.rmdir(internal)
        else:
            os.unlink(internal)
    shutil.rmtree(root)


def place_root_files(root: Path, name: str, compiler_root: Path) -> list[Path]:
    """Copies the files of <name>.root from root to the same paths under compiler_root; returns what it
    made (files, then the folders it made, innermost first) for remove_placed. A file already there, or
    a listed file missing from root, is an error, raised before anything is copied; a copy that fails
    after that removes what was made before the error goes on."""
    paths = root_files(root, name)
    for rel in paths:
        if not (root / rel).is_file():
            raise FileNotFoundError(f"{rel}, listed in {name}.root, is not there")
        if (compiler_root / rel).exists():
            raise FileExistsError(f"{rel} is already under the compiler's folder")
    made: list[Path] = []
    folders: list[Path] = []
    try:
        for rel in paths:
            dst = compiler_root / rel
            missing = [p for p in reversed(dst.parents) if not p.exists()]
            dst.parent.mkdir(parents=True, exist_ok=True)
            folders[:0] = reversed(missing)
            shutil.copyfile(root / rel, dst)
            made.append(dst)
    except BaseException:
        remove_placed(made + folders)
        raise
    return made + folders


def remove_placed(placed: list[Path]) -> None:
    """Removes what place_root_files made."""
    for p in placed:
        if p.is_dir():
            with contextlib.suppress(OSError):
                p.rmdir()
        else:
            p.unlink(missing_ok=True)


def verification_text(
    out: bytes, rc: int | None, timed_out: bool, folder: Path, platform: str = ""
) -> bytes:
    """The text of <name>.out.txt for a run that printed out in folder and ended with rc (or timed
    out): written by the recorder, and built the same way by the compare to set against it."""
    text = mask_folder(out, folder)
    if timed_out:
        return text + f"(timed out after {VERIFICATION_RUN_TIMEOUT} s)\nexit=124\n".encode()
    return (
        text + f"exit={node_exit_code(rc) if platform == WASM else bash_exit_code(rc)}\n".encode()
    )


def node_exit_code(rc: int) -> int:
    """A wasm program's exit code under Node on a Windows host, as Linux reports it. Node exits with the program's
    own code, so `SYSTEM -1` gives 0xFFFFFFFF, where Git Bash would say 127: its low byte, 255, as on Linux. A
    code below 0xFFFFFF00 is Node's own (a crash of Node itself), as Git Bash reports it."""
    rc &= 0xFFFFFFFF
    return rc & 0xFF if rc >= 0xFFFFFF00 else bash_exit_code(rc)


LOG_ENTRY = re.compile(rb"^\[[^\]]*\] (\S+ (\S+) .*)$")
LOG_FRAME = re.compile(rb"^(#\d+\s+)\[0x[^\]]*\] (in .*)$")
# A stack frame as program_log keeps it, its address dropped.
LOG_KEPT_FRAME = re.compile(rb"^#\d+\s+in ")


def log_env(env: dict, log: Path) -> None:
    """Sends the runtime's log of the run to log, cleared first: libqb appends to it. Not in a --sanitize run
    (sanitizing)."""
    log.unlink(missing_ok=True)
    if sanitizing(env):
        return
    env["QB64PE_LOG_HANDLERS"] = "file"
    env["QB64PE_LOG_FILE_PATH"] = str(log)


def program_log(log: Path, folder: Path, platform: str | None = None) -> bytes:
    """The text of <name>.log.txt for a run that wrote log in folder: the entries of scope QB64 (the
    program's own) with the stack frames that follow them, without each entry's timestamp and each
    frame's address, the folder masked, LF line ends; b"" when the program logged nothing. On Linux the
    separator after the masked folder is written as Windows' (an entry names the source file by its path),
    so that one recording holds for both (m7-linux task 5.4, verification/v50_b_log)."""
    if not log.is_file():
        return b""
    kept: list[bytes] = []
    keep_frames = False
    for line in log.read_bytes().replace(b"\r\n", b"\n").split(b"\n"):
        entry = LOG_ENTRY.match(line)
        if entry:
            keep_frames = entry.group(2) == b"QB64"
            if keep_frames:
                kept.append(entry.group(1))
            continue
        frame = LOG_FRAME.match(line)
        if frame and keep_frames:
            kept.append(frame.group(1) + frame.group(2))
    text = mask_folder(b"".join(k + b"\n" for k in kept), folder)
    if is_unix(platform or HOST_PLATFORM):
        text = text.replace(b"<verification>/", b"<verification>\\")
    return text


def log_without_frames_on(platform: str, text: bytes) -> bytes:
    """A recorded <name>.log.txt as the program's log is on platform: on Linux without its stack frames, which
    libqb's Linux build does not write (QB64pe's too; m7-linux task 5.4, verification/v50_b_log), so that one
    recording holds for both. The wasm target is judged as Linux (judged_as). macOS keeps the frames: libqb's Unix
    `dladdr` finds the executable's own functions there (m8-macos task 6.3, verification/v50_b_log on the runner)."""
    if judged_as(platform) != "linux":
        return text
    return b"".join(
        line for line in text.splitlines(keepends=True) if not LOG_KEPT_FRAME.match(line)
    )


def family(name: str) -> str | None:
    """The family number of a verification program or support file: v16 for v16_m8_a, v16_inc and
    v16_y.bi, v37 for v37c.a (and Linux's libv37c.a), v02 for v02b_idiv_zero; None for a name that has none."""
    m = re.match(r"(?:lib)?(v\d+)", name, re.IGNORECASE)
    return m.group(1).lower() if m else None


# What the verification folder holds besides support files: programs, recorded files (.txt), executables
# and their build folders (.exe.qb64rust), the scripts that write recorded files, documents, the sidecars a
# program takes as its own, and the recorded resource files of v40.
SUPPORT_SKIP_SUFFIXES = (
    ".bas",
    ".txt",
    ".exe",
    ".qb64rust",
    ".py",
    ".md",
    ".sh",
    ".stdin",
    ".noprompt",
    ".root",
    EXTERNAL,
    ALONE,
)
# qb45\ holds the QB 4.5 programs (verification\README.md): taken as a support folder of no family it was copied
# to every program and its digest was a part of every pass-cache key, so a new QB 4.5 program ran all again.
SUPPORT_SKIP_NAMES = frozenset({"__pycache__", "v40_rc", "qb45"})


@functools.cache
def support_items(root: Path) -> tuple[Path, ...]:
    """The support files and folders of a verification folder (taken once per run)."""
    return tuple(
        sorted(
            p
            for p in root.iterdir()
            if p.name not in SUPPORT_SKIP_NAMES
            and not p.name.lower().endswith(SUPPORT_SKIP_SUFFIXES)
        )
    )


def verification_support(root: Path, name: str) -> list[Path]:
    """The support items a compared program gets in its folder: those of its own family (v16_inc\\ and
    v16_y.bi for v16_m8_a; v37c.a and v37_lib\\ for v37_x01), those of no family (cp437_all_bytes.bin),
    and those of another family that its source names (v29_inc\\ for $EXEICON:'./v29_inc/icon.ico' in
    v40_f_with_icon)."""
    own = family(name)
    source = (
        (root / f"{name}.bas").read_bytes().lower() if (root / f"{name}.bas").is_file() else b""
    )
    return [
        p
        for p in support_items(root)
        if family(p.name) in (own, None) or p.name.lower().encode() in source
    ]


# Built by verification/v37_lib/build_libs.py (git-ignored); the v37 programs name them. On Linux under the names
# the old compiler's Linux build looks for (OpenSpec change m7-linux, task 3.5); on macOS the same, with the DLL a
# .dylib (OpenSpec change m8-macos, task 4.3).
V37_LIBRARIES = (
    ("v37c.a", "v37s.a", "v37o.o", "v37cpp.a", "v37dll.dll")
    if os.name == "nt"
    else (
        "libv37c.a",
        "libv37s.a",
        "libv37o.o",
        "libv37cpp.a",
        "libv37dll.dylib" if sys.platform == "darwin" else "libv37dll.so",
    )
)


def tree_digest(paths: list[Path]) -> bytes:
    """What a set of files and folders holds, for pass_key: every file by its path and bytes."""
    h = hashlib.sha256()
    for top in paths:
        files = [top] if top.is_file() else sorted(q for q in top.rglob("*") if q.is_file())
        for p in files:
            framed(h, p.relative_to(top.parent).as_posix().encode(), p.read_bytes())
    return h.digest()


def first_difference(want: bytes, got: bytes) -> str:
    """The first line where two outputs differ, for a failure's detail."""
    a, b = want.split(b"\n"), got.split(b"\n")
    for n, (x, y) in enumerate(zip(a, b), 1):
        if x != y:
            return f"line {n}: recorded {x[:60]!r}, got {y[:60]!r}"
    n = min(len(a), len(b)) + 1
    return f"line {n}: " + ("the recording goes on" if len(a) > len(b) else "the run goes on")


def fixed_sidecar(name: str) -> Path:
    """The output a verification program gives with the fixes on, written by hand from the fixes' specified
    behaviour (tests/verification/README.md; OpenSpec change fixes-switch, design D4)."""
    return VERIFICATION_LISTS / "fixed" / f"{name}.out.txt"


def diverged_sidecar(name: str, kind: str = "out") -> Path:
    """The output (kind "out") or log (kind "log") our compiler gives for a program that differs from QB64pe on
    purpose, by a row of DIVERGENCES-QB64PE.md. Written by hand after a review, never by a run. When it exists,
    the compare judges the program by it in place of QB64pe's recording (OpenSpec change known-output, design
    D1)."""
    return VERIFICATION_LISTS / "diverged" / f"{name}.{kind}.txt"


def verification_compare(
    bas: Path, args, results: Path, qb_root: Path, fixed: bool = False
) -> Result:
    """Compares the new compiler with one recorded verification program (module docstring). With `fixed`, the
    program is built with `--fixes on` in a folder of its own and compared with its fixed\\ sidecar, as the result
    `<name> [fixes on]`."""
    name = bas.stem
    root = bas.parent
    # A diverged\ sidecar stands for QB64pe's recording, and its log for the recorded log (design D1). On Linux,
    # diverged\<name>.linux.out.txt stands for it when our output differs there, as a recording's Linux sidecar does.
    diverged = not fixed and diverged_sidecar(name).is_file()
    if fixed:
        recorded_file = fixed_sidecar(name)
    elif diverged:
        recorded_file = expected_file(diverged_sidecar(name), platform_of(args))
    else:
        recorded_file = expected_file(root / f"{name}.out.txt", platform_of(args))
    recorded = recorded_file.read_bytes() if recorded_file.is_file() else None
    rejected = recorded is not None and recorded.replace(b"\r\n", b"\n") == NOT_COMPILED
    test = f"{name} [fixes on]" if fixed else name
    r = Result("verification", test, "error" if rejected else "output")
    # The files and the folder of the run, apart from the run with the fixes off.
    tag = f"{name}.fixed" if fixed else name
    t0 = time.time()

    def finish(status="PASS", stage="", detail=""):
        return r.end(t0, status, stage, detail)

    # The program's pass in the cache, once its key is known: a failure removes it under --pass-cache-refresh.
    remembered: Path | None = None

    def fail(stage, detail=""):
        forget(args, remembered)
        return finish("FAIL", stage, detail)

    if recorded is None:
        return fail("expected", f"nothing recorded to compare: no {recorded_file.name}")
    log_file = root / f"{name}.log.txt"
    if diverged and diverged_sidecar(name, "log").is_file():
        log_file = diverged_sidecar(name, "log")
    recorded_log = log_without_frames_on(
        platform_of(args),
        log_file.read_bytes().replace(b"\r\n", b"\n") if log_file.is_file() else b"",
    )
    if family(name) == "v37":
        missing = [lib for lib in V37_LIBRARIES if not (root / lib).is_file()]
        if missing:
            return fail(
                "expected",
                f"no {', '.join(missing)}: run verification/v37_lib/build_libs.py first",
            )

    # A fresh folder per program, with the family's support files: nothing written in the verification
    # folder, nothing shared between programs run side by side.
    work = results / tag
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    shutil.copyfile(bas, work / bas.name)
    stdin_file = root / f"{name}.stdin"
    np_file = root / f"{name}.noprompt"
    for sidecar in (stdin_file, np_file):
        copy_if_exists(sidecar, work / sidecar.name)
    support = verification_support(root, name)
    for item in support:
        if item.is_dir():
            shutil.copytree(item, work / item.name, ignore=shutil.ignore_patterns("__pycache__"))
        else:
            shutil.copyfile(item, work / item.name)
    platform = platform_of(args)
    wasm = platform == WASM
    exe = exe_path(work, name, platform)
    compile_out = results / f"{tag}-compile.txt"
    env = program_env()
    # The folder and the files the old compiler found in its own folder, under a root of their own, in
    # the recording's order: a listed file the folder holds already is the same error as there.
    root_args = []
    try:
        has_folder = place_root_folder(root, name, work / "root")
        placed_files = place_root_files(root, name, work / "root")
    except (OSError, ValueError) as e:
        return fail("expected", str(e))
    if has_folder or placed_files:
        root_args = ["--include-root", str(work / "root")]
    coverage_flag = instrument_flags(args)
    compile_cmd = [
        str(args.qb64),
        "-x",
        "-q",
        "-m",
        *target_args(platform),
        *(["--fixes", "on", "--no-settings"] if fixed else fixes_args(args)),
        *coverage_flag,
        *root_args,
        bas.name,
        "-o",
        str(exe),
    ]

    def passed(detail=""):
        shutil.rmtree(work, ignore_errors=True)
        return finish(detail=detail)

    env["QB64PE_NOPROMPT"] = noprompt_of(root, name)
    normalize = VERIFICATION_LISTS / "normalize" / f"{name}.normalize"
    divergences = VERIFICATION_LISTS / "divergences" / f"{name}.divergences"
    helper = Path(__file__).with_name("press_any_key.py")
    # --pass-cache: looked up before the build, from what the build reads (design D1 of testing-reset). Never for
    # a program the old compiler rejected (no build to key) or one marked .external.
    pass_cache = getattr(args, "pass_cache", None)
    if pass_cache and not rejected and not (root / f"{name}{EXTERNAL}").is_file():
        build = build_inputs(args.qb64, compile_cmd, work, results / f"{tag}-inputs.txt")
        if build is not None:
            parts = [
                bas.read_bytes(),
                recorded,
                read_if_file(log_file),
                read_if_file(stdin_file),
                env["QB64PE_NOPROMPT"].encode(),
                read_if_file(normalize),
                read_if_file(divergences),
                read_if_file(root / f"{name}.root"),
                tree_digest(support),
                tree_digest([root / f for f in [root_folder(root, name)] if f]),
                helper.read_bytes() if os.name == "nt" else None,
                b"fixes on" if fixed else None,
                # The compiler's --coverage, which keeps a coverage build's pass apart (coverage_part's role here).
                " ".join(coverage_flag).encode() if coverage_flag else None,
            ]
            remembered = pass_cache / pass_key(build, parts)
            if serve(args, remembered):
                return passed(PASSED_BEFORE)

    rc, timed_out = run_proc(
        compile_cmd,
        work,
        compile_out,
        COMPILE_TIMEOUT,
        env=env,
        merge_stderr=True,
    )
    if timed_out:
        return fail("compile", "timeout")

    if rejected:
        if rc == 0:
            return fail("compile", "compiled successfully; the old compiler rejected it")
        if exe.exists():
            return fail("exe exists", "exe produced although the compile failed")
        output = compile_out.read_bytes()
        why = new_compiler_rejection(rc, output)
        if why:
            return fail("error result", why)
        if fixed:  # a sidecar of output by hand records no line
            return passed()
        rows = getattr(args, "lines_list", None)  # read once by main; a lone compare reads it here
        if rows is None:
            rows = load_lines_list(VERIFICATION_LISTS / LINES_LIST)
        exception = rows.get(name)
        why, note = rejection_line(
            root / f"{name}.compile.txt",
            output,
            bas.name,
            exception[0] if exception else None,
            diverged,
        )
        return fail("error line", why) if why else passed(note)
    if rc != 0:
        return fail("compile", f"exit code {rc}; the old compiler built it")
    if not exe.exists():
        return fail("exe exists", "no executable produced")

    # Run as recorded (stdin from the null device or the .stdin copy, no key presses: a program waiting
    # at END times out as it did), with its window on a desktop that is never shown (press_any_key.py
    # --no-keys). The helper shares this runner's console, as the recorded program did, so that
    # run_proc's Ctrl+Break reaches the program and it writes out a pending prompt before the timeout.
    run_stdin = work / stdin_file.name if stdin_file.is_file() else None
    run_flags = 0
    if browser_skipped(exe, platform):
        shutil.rmtree(work, ignore_errors=True)
        r.kind = "skipped"
        return finish("SKIP", "skipped", BROWSER_SKIP)
    if wasm:
        cmd = run_line(exe, platform)
        run_flags = subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0
    elif os.name == "nt":
        cmd = [sys.executable, str(helper), "--no-keys"]
        if os.environ.get("QB64RUST_SHOW_WINDOWS") != "1":
            cmd.append("--hidden-desktop")
        cmd.append(str(exe))
        if run_stdin:
            cmd.append(str(run_stdin))
    else:
        cmd = [str(exe)]
    run_out = results / f"{tag}-out.txt"
    trace = results / f"{tag}-divergences.txt"
    set_trace(env, trace)
    log = results / f"{tag}-log.txt"
    log_env(env, log)
    counts = results / f"{tag}-coverage.txt"
    coverage_env(args, env, counts)
    link_opengl(exe)
    rc, timed_out = run_proc(
        cmd,
        work,
        run_out,
        VERIFICATION_RUN_TIMEOUT,
        env=env,
        merge_stderr=True,
        stdin_path=run_stdin if os.name != "nt" or wasm else None,
        ask_first=True,
        creationflags=run_flags,
    )
    append_counts(args, counts, timed_out)
    append_libqb_counts(args, counts, exe, tag, timed_out)
    actual = verification_text(
        platform_neutral(without_call_stacks(args, run_out.read_bytes()), platform_of(args)),
        rc,
        timed_out,
        work,
        platform_of(args),
    )
    rules = load_normalize(normalize)
    want = norm_output(apply_normalize(wanted_verification_text(recorded, trace), rules))
    got = norm_output(apply_normalize(actual, rules))
    if want != got:
        return fail("result", f"differs from {recorded_file.name}, {first_difference(want, got)}")
    got_log = program_log(log, work, platform_of(args))
    if recorded_log != got_log:
        return fail(
            "log", f"differs from {log_file.name}, {first_difference(recorded_log, got_log)}"
        )
    odd = unexpected_rows(trace, allowed_rows(divergences))
    if odd:
        return fail("divergences", "took " + ", ".join(odd) + " of DIVERGENCES-QB64PE.md")
    remember(args, remembered, counts)
    return passed()


def load_known_list(path: Path) -> dict[str, str]:
    """Reads tests/verification/known.list into {"verification:<name>": reason} (empty if it does not
    exist). Lines: <name><TAB><reason>; '#' lines and blank lines are skipped."""
    known: dict[str, str] = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            if not line.strip() or line.startswith("#"):
                continue
            name, _, reason = line.partition("\t")
            known[f"verification:{name.strip()}"] = reason.strip()
    return known


def pass_is_news(key: str, reason: str, origin: Path | None = None) -> bool:
    """Whether a pass of a program listed as a known failure is named at the end of the run. A
    verification program listed as `varies` passes on some runs and not on others: its pass is no
    reason to move it to pass.list. So does a program of any suite that a platform's list (`origin`:
    known.linux.list, known.macos.list or known.wasm.list) gives as `varies`."""
    if reason.split(":", 1)[0].strip() != "varies":
        return True
    platform_list = origin is not None and origin.name in (LINUX_KNOWN, MACOS_KNOWN, WASM_KNOWN)
    return not (key.startswith("verification:") or platform_list)


def load_list(path: Path, root: Path) -> set[Path]:
    """Reads a --list file into the resolved paths of the programs it names.

    Lines: <group>/<name> (no .bas) relative to root (the corpus, or the compile suite's
    tests/compile_tests); '#' starts a comment. Every named program must exist (ValueError)."""
    wanted: set[Path] = set()
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        bas = (root / f"{line}.bas").resolve()
        # A script of a corpus program: <group>/<name>.<script>, with its .keys.
        script = script_of(bas)
        if script and not bas.with_suffix(".keys").is_file():
            script = None
        if not bas.is_file() and not script:
            raise ValueError(f"{path.name} line {n}: no program {line}.bas in {root.name}")
        wanted.add(bas)
    return wanted


REPO = Path(__file__).resolve().parents[2]
# The format of the "run" record of a results file (check_list reads it).
RUN_RECORD_VERSION = 1


def repo_relative(path: Path) -> str:
    """A path as a results file records it, so it reveals no local absolute path: relative to this
    repo when it lies inside the repo's parent folder, else its name only (a longer relative path
    could still name user folders)."""
    try:
        rel = Path(os.path.relpath(path, REPO))
        return rel.as_posix() if rel.parts.count("..") <= 1 else path.name
    except ValueError:  # different drive
        return path.name


# tools/clean/clean.py prunes to the same limit (user, 2026-12-01: 10 GB).
BUILD_CACHE_LIMIT_GB = 10.0
# A `.part` file older than this is left by a build that was stopped (crates/driver/src/build.rs).
STALE_PART_SECONDS = 86_400


def prune_build_cache(folder: Path, limit_bytes: int) -> tuple[int, int, int]:
    """Keeps a --build-cache folder under limit_bytes: removes the entries used longest ago (an entry's
    modification time is set when a build reuses it, crates/driver/src/build.rs `touch`), each with
    its licence file, and `.part` files left by stopped builds. Nothing in the cache was ever pruned
    before, and it reached 154 GB (2026-10-31). An entry another run is copying cannot be removed and
    is skipped; a removed entry is only a slower build later. Returns (removed, bytes removed, bytes
    kept)."""
    now = time.time()
    entries: list[tuple[float, int, Path]] = []
    removed = removed_bytes = 0
    try:
        files = list(folder.iterdir())
    except OSError:
        return 0, 0, 0
    for f in files:
        try:
            st = f.stat()
        except OSError:
            continue
        if f.name.endswith(".part"):
            if now - st.st_mtime > STALE_PART_SECONDS:
                try:
                    f.unlink()
                    removed_bytes += st.st_size
                except OSError:
                    pass
            continue
        if f.name.endswith(".exe"):  # also on Linux
            size = st.st_size
            lic = license_of_entry(f)
            if lic.is_file():
                size += lic.stat().st_size
            entries.append((st.st_mtime, size, f))
    entries.sort(key=lambda e: e[0], reverse=True)
    kept = 0
    for _, size, f in entries:
        if kept + size <= limit_bytes:
            kept += size
            continue
        try:
            f.unlink()
        except OSError:
            kept += size
            continue
        try:
            license_of_entry(f).unlink()
        except OSError:
            pass
        removed += 1
        removed_bytes += size
    return removed, removed_bytes, kept


def license_of_entry(entry: Path) -> Path:
    """The licence file kept beside a cache entry (crates/driver/src/build.rs `license_path`)."""
    return entry.with_name(entry.name + ".license.txt")


def fold_is_off() -> bool:
    """QB64RUST_NO_FOLD=1 turns the compiler's constant folding off (crates/driver/src/lib.rs)."""
    return os.environ.get("QB64RUST_NO_FOLD") == "1"


def result_key(suite: str, bas: Path, root: Path) -> tuple[str, str]:
    """(suite, test) as a corpus, compile-suite or verification result names the program."""
    if suite == "corpus":
        return "corpus", bas.relative_to(root).with_suffix("").as_posix()
    if suite == "verification":
        return "verification", bas.stem
    return "compile_tests", f"{bas.parent.name}/{bas.stem}"


def program_inputs(suite: str, bas: Path, names: list[str] | None = None) -> list[Path]:
    """The files of a program that decide its result besides the compiler and the runner: the
    program, every file beside it named <name>.<anything> (expected output, keys, sidecars; for a
    verification program not its .exe, which a recording writes), the files of <name>.files/, and the
    sidecars kept elsewhere (a compile-suite program's .divergences, a verification program's
    .divergences and .normalize). An included file is not among them. `names`: the sorted names of the
    files of the program's folder, when the caller has listed it once for many programs (--list-only)."""
    if names is None:
        found = [p for p in bas.parent.glob(f"{glob.escape(bas.stem)}.*") if p.is_file()]
    else:
        prefix = f"{bas.stem}."
        i = bisect.bisect_left(names, prefix)
        found = []
        while i < len(names) and names[i].startswith(prefix):
            found.append(bas.parent / names[i])
            i += 1
    # A script's test: also the program it runs.
    script = script_of(bas) if suite == "corpus" else None
    if script:
        found.append(script[0])
        bas = script[0]
    data = bas.with_name(bas.stem + ".files")
    if data.is_dir():
        found += [p for p in data.rglob("*") if p.is_file()]
    if suite == "compile":
        for sidecar in (
            compile_sidecar(bas.parent.name, bas.stem),
            compile_external(bas.parent.name, bas.stem),
        ):
            if sidecar.is_file():
                found.append(sidecar)
    if suite == "verification":
        found = [p for p in found if p.suffix.lower() != ".exe"]
        for kind in ("divergences", "normalize"):
            sidecar = VERIFICATION_LISTS / kind / f"{bas.stem}.{kind}"
            if sidecar.is_file():
                found.append(sidecar)
        diverged = diverged_sidecar(bas.stem)
        for sidecar in (
            fixed_sidecar(bas.stem),
            diverged,
            linux_sidecar(diverged),
            platform_sidecar(diverged, MACOS),
            diverged_sidecar(bas.stem, "log"),
        ):
            if sidecar.is_file():
                found.append(sidecar)
    return found


def folder_names() -> Callable[[Path], list[str]]:
    """The sorted file names of a folder, each folder listed once: `program_inputs`' `names` for a caller that
    takes many programs of one folder (a glob per program lists `verification\\` thousands of times)."""
    listings: dict[Path, list[str]] = {}

    def names_of(folder: Path) -> list[str]:
        if folder not in listings:
            listings[folder] = sorted(e.name for e in os.scandir(folder) if e.is_file())
        return listings[folder]

    return names_of


def read_by_runs(selected: list[tuple[str, Path, list[Path]]], args) -> list[str]:
    """--list-only: the files inside the repository that the selected programs' runs read, repo-relative and
    sorted: the runner and its modules, the lists, each program's inputs (program_inputs), a verification
    program's support items and .root folder, and the include root of a corpus or compile-suite build. Files outside the repository
    (the clone's compile tests) are left out: tools/check/steps.py takes the clone as one input."""
    repo = Path(__file__).resolve().parents[2]
    found: set[Path] = set(Path(__file__).resolve().parent.glob("*.py"))
    found.add(args.known_failures.resolve())
    if args.list:
        found.add(args.list.resolve())

    walked: set[Path] = set()
    names_of = folder_names()

    def tree(p: Path) -> None:
        if p in walked:
            return
        walked.add(p)
        if p.is_file():
            found.add(p.resolve())
        elif p.is_dir():
            found.update(
                q.resolve() for q in p.rglob("*") if q.is_file() and "__pycache__" not in q.parts
            )

    for suite, _, tests in selected:
        if suite in ("corpus", "compile"):
            # Their builds take --include-root (include_root_args); a verification compare does not.
            tree(INCLUDE_ROOT)
        if suite == "corpus":
            tree(SCREEN_STATE_SOURCE)
            tree(args.corpus_root / LINUX_KNOWN)
        if suite == "verification":
            for kind in ("known.list", LINUX_KNOWN, LINES_LIST):
                tree(VERIFICATION_LISTS / kind)
        if suite == "compile":
            tree(UPSTREAM_ROOT / LINUX_KNOWN)
        for bas in tests:
            if suite not in ("corpus", "compile", "verification"):
                continue
            for p in program_inputs(suite, bas, names_of(bas.parent)):
                found.add(p.resolve())
            if suite == "verification":
                root = bas.parent
                for item in verification_support(root, bas.stem):
                    tree(item)
                folder = root_folder(root, bas.stem)
                if folder:
                    tree(root / folder)
    return sorted(p.relative_to(repo).as_posix() for p in found if p.is_relative_to(repo))


def check_list(
    suite: str, wanted: set[Path], root: Path, data: dict, compiler: Path
) -> tuple[list[str], list[tuple[str, str]], int]:
    """Judges a pass list from the results of a full run of its suite instead of running it again
    (--check-list, studies/archive/31 item 3). Returns (the run's problems, the failures as (key, why), the
    number passed). A problem of the run (another compiler build or runner, another root, folding,
    a partial run, no run record) fails every program; so does a program with no result, a known
    failure (a pass list needs a pass), any failure, or an input changed after the run started. A
    program the pass cache served passed with the same build inputs and expected files, so it counts
    as passed (OpenSpec change merge-pass-cache, design D4)."""
    run = data.get("run")
    if not isinstance(run, dict) or run.get("version") != RUN_RECORD_VERSION:
        return ["the results hold no run record of this runner: run the suite again"], [], 0
    problems = []
    if run.get("suite") != suite or run.get("selection"):
        problems.append(
            f"not a full run of suite {suite}: {run.get('suite')} {run.get('selection')}"
        )
    if run.get("roots", {}).get(suite) != repo_relative(root):
        problems.append(
            f"another root: {run.get('roots', {}).get(suite)}, not {repo_relative(root)}"
        )
    if run.get("compiler_sha256") != file_sha256(compiler):
        problems.append("the results are from another build of the compiler")
    if run.get("runner_sha256") != file_sha256(Path(__file__).resolve()):
        problems.append("the runner has changed since the run")
    if run.get("no_fold") != fold_is_off():
        problems.append(f"the run had QB64RUST_NO_FOLD={'1' if run.get('no_fold') else 'unset'}")
    # A run with --coverage stands for one (its counters change no value; the full suites at a merge
    # run with it, m4-coverage-review design D7).
    if any(run.get(k) for k in ("record", "cpp_opt", "full_states")):
        problems.append(
            "a run with --record, --cpp-opt or --full-states cannot stand for a run of the list"
        )
    # A run with --trace-values is a check of that build (OpenSpec change value-trace, task 2.6), not
    # of the build the lists are about.
    if run.get("trace_values"):
        problems.append("a run with --trace-values cannot stand for a run of the list")
    # A libqb coverage build links another build of libqb (OpenSpec change libqb-coverage).
    if run.get("libqb_coverage"):
        problems.append("a run with --libqb-coverage cannot stand for a run of the list")
    # The same for a call-trace build (OpenSpec change call-trace): its output is compared with a
    # block cut out.
    if run.get("call_trace"):
        problems.append("a run with --call-trace cannot stand for a run of the list")
    # A sanitizer build is another build of the program.
    if run.get("sanitize"):
        problems.append("a run with --sanitize cannot stand for a run of the list")
    if problems:
        return problems, [], 0
    results = {(r["suite"], r["test"]): r for r in data.get("results", [])}
    started = float(run.get("started", 0))
    failures: list[tuple[str, str]] = []
    passed = 0
    names_of = folder_names()
    for bas in sorted(wanted):
        key = result_key(suite, bas, root)
        name = f"{key[0]}:{key[1]}"
        r = results.get(key)
        changed = [
            p.name
            for p in program_inputs(suite, bas, names_of(bas.parent))
            if p.stat().st_mtime > started
        ]
        if r is None:
            failures.append((name, "no result in the full run"))
        elif changed:
            failures.append((name, f"changed after the run started: {', '.join(sorted(changed))}"))
        elif r["status"] == "KFAIL":
            failures.append(
                (name, f"a known failure in the full run; a pass list needs a pass ({r['detail']})")
            )
        elif r["status"] == "SKIP" and r["detail"] in HOST_SKIPS:
            # Neither passed nor failed: a network or clipboard program a Windows host's run skips (host_skip).
            # The caller reports it as skipped.
            pass
        elif r["status"] != "PASS":
            failures.append((name, f"{r['stage']}: {r['detail']}"))
        elif why := fixed_failure(suite, bas, key, results):
            failures.append((name, why))
        else:
            passed += 1
    return [], failures, passed


def fixed_failure(suite: str, bas: Path, key: tuple[str, str], results: dict) -> str | None:
    """Why a verification program with a fixed\\ sidecar fails its line by its run with the fixes on (design D4 of
    fixes-switch: the line passes only when both halves pass), or None."""
    if suite != "verification" or not fixed_sidecar(bas.stem).is_file():
        return None
    f = results.get((key[0], f"{key[1]} [fixes on]"))
    if f is None:
        return "[fixes on]: no result in the full run"
    if f["status"] != "PASS":
        return f"[fixes on] {f['stage']}: {f['detail']}"
    return None


def load_known_failures(path: Path) -> dict[str, str]:
    """Reads known_failures.txt into {"<suite>:<test>": reason} (empty if it does not exist).

    Lines: <suite>:<test>  <reason...>; '#' starts a comment."""
    known: dict[str, str] = {}
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            line = line.split("#", 1)[0].strip()
            if line:
                key, _, reason = line.partition(" ")
                known[key] = reason.strip()
    return known


# The verification suite's list of known differences (a run of the suite with a compiler other than qb64pe reads it).
VERIFICATION_KNOWN = VERIFICATION_LISTS / "known.list"


def known_lists(
    args, verification: bool, origins: dict[str, Path] | None = None
) -> tuple[dict[str, str], list[Path]]:
    """The failures that are known, {"<suite>:<test>": reason}, and the list files they were read from: the
    `--known-failures` file, with `--platform linux` each suite's known.linux.list, and with `verification`
    tests/verification/known.list. A run and --rejudge read them here alone (OpenSpec change check-rejudge,
    design D1), so that tools/check/steps.py's JUDGE_LISTS can name every one. `origins`, when given, gets the
    file each entry was read from, the last one for an entry two files hold."""
    files = [args.known_failures]
    known: dict[str, str] = {}

    def add(path: Path, entries: dict[str, str]) -> None:
        known.update(entries)
        if origins is not None:
            origins.update(dict.fromkeys(entries, path))

    add(args.known_failures, load_known_failures(args.known_failures))
    # The shared verification list first, so that a platform's reason for the same program wins: a "windows" or
    # "target" reason there skips a program that known.list lists as "not recorded" or "varies".
    if verification:
        files.append(VERIFICATION_KNOWN)
        add(VERIFICATION_KNOWN, load_known_list(VERIFICATION_KNOWN))
    if is_unix(platform_of(args)):
        # What cannot pass on Linux, beside each suite (LINUX_KNOWN): it adds to the shared lists. The wasm target
        # is judged as Linux, and its own list (WASM_KNOWN) adds to those; so does macOS's (MACOS_KNOWN).
        for root, suite in (
            (args.corpus_root, "corpus"),
            (UPSTREAM_ROOT, "compile_tests"),
            (VERIFICATION_LISTS, "verification"),
        ):
            files.append(root / LINUX_KNOWN)
            add(root / LINUX_KNOWN, load_linux_list(root / LINUX_KNOWN, suite))
            if platform_of(args) == WASM:
                files.append(root / WASM_KNOWN)
                add(root / WASM_KNOWN, load_wasm_list(root / WASM_KNOWN, suite))
            if platform_of(args) == MACOS:
                files.append(root / MACOS_KNOWN)
                add(root / MACOS_KNOWN, load_linux_list(root / MACOS_KNOWN, suite))
    return known, files


# A pass after a retry alone that still fails the run (run_again_alone), as its detail records it.
RETRIED_PASS = re.compile(r"^passed alone( in the clone)?; failed with --jobs \(")


def rejudge(
    suite: str, root: Path, data: dict, compiler: Path, known: dict[str, str], platform: str
) -> list[str]:
    """--rejudge (OpenSpec change check-rejudge, design D1): the suite's last full results judged again under the
    known lists as they are now, without building or running a program. A known failure goes back to a failure
    and the lists then make it known again or not; a program the lists now skip is skipped. Returns the problems
    that refuse it, with `data` left as it was, or [] with `data`'s results, summary and run record rewritten. A
    program added since the run is not seen: tools/check/steps.py plans a run when any file of a suite changes."""
    run = data.get("run")
    if not isinstance(run, dict) or run.get("version") != RUN_RECORD_VERSION:
        return ["the results hold no run record of this runner: run the suite again"]
    problems = []
    if run.get("suite") != suite or run.get("selection"):
        problems.append(
            f"not a full run of suite {suite}: {run.get('suite')} {run.get('selection')}"
        )
    if run.get("roots", {}).get(suite) != repo_relative(root):
        problems.append(
            f"another root: {run.get('roots', {}).get(suite)}, not {repo_relative(root)}"
        )
    if run.get("compiler_sha256") != file_sha256(compiler):
        problems.append("the results are from another build of the compiler")
    if run.get("runner_sha256") != file_sha256(Path(__file__).resolve()):
        problems.append("the runner has changed since the run")
    if run.get("platform", "windows") != platform:
        problems.append(f"the run was judged for {run.get('platform', 'windows')}, not {platform}")
    if run.get("record"):
        problems.append("a recording is not judged again")
    if problems:
        return problems
    started = float(run.get("started", 0))
    names_of = folder_names()
    results = [dict(r) for r in data.get("results", [])]
    for r in results:
        key = f"{r['suite']}:{r['test']}"
        # The program's path as the run took it: a script's test is <name>.<script>.bas, which is no file.
        bas = root / f"{r['test'].removesuffix(' [fixes on]')}.bas"
        if not bas.is_file() and not (suite == "corpus" and script_of(bas)):
            problems.append(f"{key}: no longer a program")
            continue
        changed = [
            p.name
            for p in program_inputs(suite, bas, names_of(bas.parent))
            if p.stat().st_mtime > started
        ]
        if changed:
            problems.append(f"{key}: changed after the run started: {', '.join(sorted(changed))}")
            continue
        reason = known.get(key, "")
        if skipped_on(platform, reason):
            r.update(kind="skipped", status="SKIP", stage="skipped", detail=reason)
            continue
        if (
            r["status"] == "SKIP"
            and r["detail"] in HOST_SKIPS
            and host_skip(suite, bas) == r["detail"]
        ):
            # A network or clipboard program the host's run skipped (host_skip): the known lists do not change
            # that.
            continue
        if r["status"] == "SKIP" and r["detail"] == BROWSER_SKIP:
            # A window program of the wasm target built where no Chrome was found: the lists do not change that.
            continue
        if r["status"] == "SKIP":
            problems.append(f"{key}: no longer skipped, and never run")
            continue
        if r["status"] == "KFAIL":
            r["status"] = "FAIL"
            cut = r["detail"].rfind(" (known: ")
            if cut >= 0:
                r["detail"] = r["detail"][:cut]
        if r["status"] == "FAIL" and key in known:
            r["status"] = "KFAIL"
            r["detail"] += f" (known: {known[key]})"
    if problems:
        return problems
    summary: dict = {}
    for r in results:
        s = summary.setdefault(r["suite"], {"PASS": 0, "FAIL": 0, "KFAIL": 0})
        s[r["status"]] = s.get(r["status"], 0) + 1
    data["results"] = results
    data["summary"] = summary
    return []


def qbasic_sources(qb_root: Path) -> list[Path]:
    """The programs of the qbasic suite.

    Same file set as qbasic_tests.sh: recursive for n54, pete, qb45com, thebob; top level only for
    open_gl and misc."""
    base = qb_root / "tests" / "qbasic_testcases"
    files: list[Path] = []
    for d in ("n54", "pete", "qb45com", "thebob"):
        files += sorted((base / d).rglob("*.bas"))
    for d in ("open_gl", "misc"):
        files += sorted((base / d).glob("*.bas"))
    return files


def run_suite_test(
    suite: str,
    bas: Path,
    *,
    args,
    results: Path,
    qb_root: Path,
    corpus_root: Path,
    known: dict[str, str],
) -> list[Result]:
    """Runs one program of a suite; an exception in the runner becomes a FAIL result. A program that a
    Linux list names with the reason "windows" is skipped on Linux (SKIP), not run; so is a network or clipboard
    program on a Windows host (host_skip)."""
    if suite in ("corpus", "compile", "verification"):
        root = (
            corpus_root
            if suite == "corpus"
            else bas.parent
            if suite == "verification"
            else bas.parent.parent
        )
        key = ":".join(result_key(suite, bas, root))
        reason = known.get(key, "")
        if skipped_on(platform_of(args), reason):
            return [
                Result(
                    key.split(":", 1)[0], key.split(":", 1)[1], "skipped", "SKIP", "skipped", reason
                )
            ]
        why = host_skip(suite, bas)
        if why:
            return [
                Result(
                    key.split(":", 1)[0], key.split(":", 1)[1], "skipped", "SKIP", "skipped", why
                )
            ]
    try:
        if suite == "compile":
            return [compile_test(bas, args, results, qb_root, args.os_tag)]
        if suite == "format":
            return format_tests(bas, args, results, qb_root)
        if suite == "addprefix":
            return [addprefix_test(bas, args, results, qb_root)]
        if suite == "format-corpus":
            return [format_corpus_test(bas, args, results, qb_root)]
        if suite == "corpus":
            return [corpus_test(bas, args, results, qb_root, corpus_root, known)]
        if suite == "verification":
            if is_old_compiler(args.qb64):
                return [verification_test(bas, args, results, qb_root)]
            out = [verification_compare(bas, args, results, qb_root)]
            if fixed_sidecar(bas.stem).is_file():
                out.append(verification_compare(bas, args, results, qb_root, fixed=True))
            return out
        return [qbasic_test(bas, args, results, qb_root)]
    # One broken test must not lose a long run's results. Named like the suite's own results, so
    # that known_failures.txt entries match.
    except Exception as e:  # noqa: BLE001  # pylint: disable=broad-exception-caught
        if suite == "corpus":
            name = ("corpus", bas.relative_to(corpus_root).with_suffix("").as_posix())
        elif suite == "compile":
            name = ("compile_tests", f"{bas.parent.name}/{bas.stem}")
        elif suite == "format":
            # Per program, not per variant: the variants are unknown when the runner fails.
            name = ("format_tests", f"{bas.parent.name}/{bas.stem}")
        elif suite == "verification":
            name = ("verification", bas.stem)
        elif suite == "format-corpus":
            name = ("format_corpus", repo_relative(bas.with_suffix("")))
        elif suite == "addprefix":
            name = ("addprefix", "AddPREFIX")
        else:
            name = (
                "qbasic_testcases",
                bas.relative_to(qb_root / "tests" / "qbasic_testcases").as_posix(),
            )
        return [Result(*name, "?", "FAIL", "runner", f"{type(e).__name__}: {e}")]


TIMES = Path(__file__).resolve().parents[2] / "target" / "check" / "times"


def read_times(suite: str) -> dict[str, list]:
    """{"<suite>:<test>": [seconds, status]} of each program's last run (target/check/times/<suite>.json)."""
    try:
        return json.loads((TIMES / f"{suite}.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}


def write_times(suite: str, results: list[Result]) -> None:
    """Adds this run's programs to the times file of the suite (a partial run changes only its own); a program
    served by the pass cache keeps the time of the run that ran it, and is a pass."""
    times = read_times(suite)
    for r in results:
        key = f"{r.suite}:{r.test}"
        if r.detail == PASSED_BEFORE:
            times[key] = [times.get(key, [r.seconds])[0], "PASS"]
        else:
            times[key] = [r.seconds, r.status]
    try:
        TIMES.mkdir(parents=True, exist_ok=True)
        tmp = TIMES / f"{suite}.json.tmp"
        tmp.write_text(json.dumps(times, indent=0, sort_keys=True), encoding="utf-8")
        tmp.replace(TIMES / f"{suite}.json")
    except OSError:
        pass


def start_order(keys: list[str | None], times: dict[str, list]) -> list[int]:
    """The order to start programs in (design D8 of testing-reset): those that failed last time, then those with
    no time yet (new ones fail most), then the rest, longest first; ties by their place in the list."""

    def rank(i: int) -> tuple[int, float, int]:
        last = times.get(keys[i]) if keys[i] else None
        if last is None:
            return (1, 0.0, i)
        failed = last[1] not in ("PASS", "KFAIL")
        return (0 if failed else 2, -float(last[0]), i)

    return sorted(range(len(keys)), key=rank)


def run_all(tests: list[Path], run_one, jobs: int, order: list[int] | None = None):
    """Yields (index in tests, run_one's results): in `order` (default: the list's) with one job; with more, as
    they finish (the first program alone, so that a libqb object the clone lacks is built once, not by several
    `make`s at a time). A program with an ALONE sidecar runs after all the others, one at a time."""
    order = list(range(len(tests))) if order is None else order
    if jobs == 1 or len(tests) == 1:
        for i in order:
            yield i, run_one(tests[i])
        return
    last = [i for i in order if tests[i].with_suffix(ALONE).is_file()]
    order = [i for i in order if i not in last]
    if order:
        yield order[0], run_one(tests[order[0]])
        pool = concurrent.futures.ThreadPoolExecutor(max_workers=jobs)
        try:
            futures = {pool.submit(run_one, tests[i]): i for i in order[1:]}
            for f in concurrent.futures.as_completed(futures):
                yield futures[f], f.result()
        finally:
            # On Ctrl+C (or the caller stopping early) drop the programs not yet started; only the
            # running ones finish.
            pool.shutdown(wait=True, cancel_futures=True)
    for i in last:
        yield i, run_one(tests[i])


# What a program names when its result may change with the load of the machine: it waits in real
# time, reads the clock, plays sound or reads the keyboard or the mouse while it runs (the failures
# seen under --jobs: m10_screen_10, u02_mouse_text, the sound programs). Every failure runs again
# alone; a match only keeps a pass alone from failing the run. A word in a comment counts too, and
# so does RANDOMIZE TIMER, which errs towards not failing the run: about a sixth of the corpus and
# a twelfth of the upstream programs match (2026-10-17).
TIMING_WORDS = re.compile(
    r"\b(?:SOUND|PLAY|BEEP|_SND\w*|TIMER|_DELAY|SLEEP|_LIMIT|_MOUSE\w*|INKEY\$|_KEYHIT|_KEYDOWN"
    r"|ON\s+KEY|KEY\s*\()(?!\w)",
    re.IGNORECASE,
)


def timing_sensitive(bas: Path) -> bool:
    """True for a program whose result may depend on time or load: a screen program (it has a
    window and is given its keys in time) or one whose source names a word of TIMING_WORDS."""
    if bas.with_suffix(".screen").is_file():
        return True
    try:
        return TIMING_WORDS.search(bas.read_text(encoding="latin-1")) is not None
    except OSError:
        return False


# Stages at which a qb64rust program cannot pass alone, so that it is not run again: its expected
# files are wrong, or a program expected to be rejected was not rejected with a real error
# (new_compiler_rejection). The latter can come from a failed C++ build, when the compiler wrongly
# accepted the program; alone it then fails with "compiled successfully, expected an error", so only
# the kept detail differs: it may name the build, not the accepted program. A "compile" failure
# stays out: its exit code is also the C++ build's, and alone it may pass. An "error line" failure is the
# front end's line of a rejection (rejection_line), the same alone.
SETTLED_STAGES = frozenset({"expected", "error result", "error line"})


def run_again_alone(
    tests: list[Path], by_test: dict[int, list[Result]], run_one, old_compiler: bool
) -> tuple[list[str], list[str]]:
    """Runs each program of by_test that failed beside other builds once more, alone, after them,
    replaces its result by the new one and prints it; both outcomes are in its detail. Returns the
    keys that passed alone and fail the run, and those that passed alone and do not: with qb64rust,
    a timing-sensitive program (timing_sensitive). With qb64pe every one fails the run: its copies
    gave another answer than the clone (alone in the clone: the caller holds the clone's lock).
    With qb64rust a failure at a stage of SETTLED_STAGES is left as it is: alone it fails too.
    "Alone" is alone in this run: another run that shares the clone's lock may still be building."""
    where = "alone in the clone" if old_compiler else "alone"
    failing: list[str] = []
    timing: list[str] = []
    for idx in sorted(by_test):
        if len(by_test[idx]) != 1 or by_test[idx][0].status != "FAIL":
            continue
        if not old_compiler and by_test[idx][0].stage in SETTLED_STAGES:
            continue
        before = by_test[idx][0]
        after = run_one(tests[idx])[0]
        first = f"{before.stage}: {before.detail}"
        key = f"{after.suite}:{after.test}"
        if after.status == "PASS":
            after.detail = f"passed {where}; failed with --jobs ({first})"
            if not old_compiler and timing_sensitive(tests[idx]):
                after.detail += " (timing-sensitive)"
                timing.append(key)
            else:
                failing.append(key)
        else:
            after.detail += f" ({where}; with --jobs: {first})"
        by_test[idx] = [after]
        print(
            f"[again] {after.status} {key} ({after.kind}, {after.seconds}s)  "
            f"{after.stage + ': ' if after.stage else ''}{after.detail}",
            flush=True,
        )
    return failing, timing


def known_on_pass_list(results: list[Result]) -> list[str]:
    """The known failures of a run of a pass list (--pass-list), which holds programs that pass (D-052)."""
    return sorted(f"{r.suite}:{r.test}" for r in results if r.status == "KFAIL")


def rejudge_main(args, qb_root: Path) -> int:
    """--rejudge: rejudge() on the suite's results file, rewritten with the time and the lists it was judged by."""
    if args.suite == "corpus":
        root = args.corpus_root.resolve()
    elif args.suite == "verification":
        root = args.verification_root.resolve()
    else:
        root = (args.compile_tests or qb_root / "tests" / "compile_tests").resolve()
    source = args.results.resolve() / f"results-{args.suite}.json"
    if not source.is_file():
        print(f"no full run of suite {args.suite} to judge again: {source}", file=sys.stderr)
        return 2
    data = json.loads(source.read_text(encoding="utf-8"))
    known, files = known_lists(args, verification=args.suite == "verification")
    problems = rejudge(args.suite, root, data, args.qb64, known, platform_of(args))
    if problems:
        for p in problems:
            print(f"{source.name}: {p}", file=sys.stderr)
        print("--rejudge refused: run the suite", file=sys.stderr)
        return 2
    data["run"]["rejudged"] = {
        "at": round(time.time(), 3),
        "lists": {
            repo_relative(f.resolve()): file_sha256(f) if f.is_file() else None for f in files
        },
    }
    source.write_text(json.dumps(data, indent=1))
    retried = []
    for r in data["results"]:
        key = f"{r['suite']}:{r['test']}"
        if r["status"] != "PASS":
            print(
                f"[rejudge] {r['status']} {key}  {r['stage'] + ': ' if r['stage'] else ''}{r['detail']}"
            )
        elif RETRIED_PASS.match(r["detail"]) and not r["detail"].endswith("(timing-sensitive)"):
            retried.append(key)
            print(f"note: {key} failed with --jobs and passed alone; find out why")
    print(json.dumps(data["summary"]))
    print(f"results: {source}")
    return 0 if all(s["FAIL"] == 0 for s in data["summary"].values()) and not retried else 1


def main() -> int:
    """Runs the selected suites and writes the results file.

    Returns 0 if no test failed (KFAIL does not count but with --pass-list), 1 if one did, one passed only alone after
    failing with --jobs, or the copies for --jobs could not be made, 2 for a usage error, 3 when another run holds the results folder, the
    clone or the copies (BUSY_EXIT)."""
    here = Path(__file__).resolve()
    default_qb_root = here.parents[3] / "QB64pe"
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument(
        "--qb-root",
        type=Path,
        default=default_qb_root,
        help="QB64pe checkout holding tests/ and internal/ (default: %(default)s)",
    )
    ap.add_argument("--qb64", type=Path, help="compiler executable (default: <qb-root>/qb64pe.exe)")
    ap.add_argument(
        "--suite",
        choices=[
            "compile",
            "qbasic",
            "format",
            "addprefix",
            "format-corpus",
            "corpus",
            "verification",
            "all",
        ],
        default="compile",
        help="'all' is the five test suites; verification and format-corpus (each on its own) record with "
        "qb64pe and compare with any other compiler",
    )
    ap.add_argument(
        "names",
        nargs="*",
        help="verification: the programs to record or compare, without .bas (default: all, or --glob)",
    )
    ap.add_argument(
        "--verification-root",
        type=Path,
        default=here.parents[2] / "verification",
        help="folder of the verification programs (default: %(default)s)",
    )
    ap.add_argument(
        "--category",
        help="only this category (compile and format suites), group (corpus) or set (format-corpus)",
    )
    ap.add_argument("--glob", default="*.bas", help="file-name pattern within the category")
    ap.add_argument(
        "--results",
        type=Path,
        default=here.parents[2] / "target" / "legacy-tests",
        help="where exes, logs and results.json go (default: %(default)s)",
    )
    ap.add_argument(
        "--platform",
        choices=["windows", "linux", MACOS, WASM],
        default=HOST_PLATFORM,
        help="the platform whose recordings the programs are judged by (on Linux the <name>.linux.* sidecars and "
        "the suites' known.linux.list; on macOS the <name>.macos.* sidecars, then Linux's, and known.macos.list "
        "with known.linux.list; with --record, the platform's sidecars only); never the compile line, but for "
        "wasm: built with --target wasm, run by the Node of QB64RUST_EMSDK_ROOT, judged as Linux and by the "
        "suites' known.wasm.list too (default: the host, %(default)s)",
    )
    ap.add_argument(
        "--os-tag",
        help="OS tag for .<os>.license files (default: win for --platform windows, osx for macos, lnx for linux)",
    )
    ap.add_argument(
        "--known-failures",
        type=Path,
        default=here.parent / "known_failures.txt",
        help="tests whose failure does not fail the run (default: %(default)s)",
    )
    ap.add_argument(
        "--corpus-root",
        type=Path,
        default=here.parents[2] / "tests" / "corpus",
        help="golden corpus for --suite corpus (default: %(default)s)",
    )
    ap.add_argument(
        "--record",
        action="store_true",
        help="corpus: write .output/.err from this compiler instead of comparing",
    )
    ap.add_argument(
        "--cpp-opt",
        action="store_true",
        help="corpus: build with -f:OptimizeCppProgram=true (the -O2 report)",
    )
    ap.add_argument(
        "--edition",
        choices=("next",),
        help="with qb64rust: build every program in this edition, with its fixes on, in place of "
        "--fixes off (the guide's topic programs, tests/guide/README.md)",
    )
    ap.add_argument(
        "--compile-tests",
        type=Path,
        help="compile suite's test folder (default: <qb-root>/tests/compile_tests, as "
        "CI runs it; the copy tests/upstream/compile_tests has no binary assets, so "
        "programs that need one fail from it)",
    )
    ap.add_argument(
        "--list",
        type=Path,
        help="corpus, compile and a verification compare: run only the programs named in this "
        "file (<group>/<name> per line; <name> for verification)",
    )
    ap.add_argument(
        "--pass-list",
        action="store_true",
        help="with --list: the list is a pass list, which holds no known failure (D-052): a KFAIL fails the run",
    )
    ap.add_argument(
        "--list-only",
        action="store_true",
        help="corpus, compile and verification: run nothing; print every file the selected programs' runs read "
        "(repo-relative, one per line), for the check of tools/check/steps.py's globs",
    )
    ap.add_argument(
        "--rejudge",
        action="store_true",
        help="corpus, compile and verification: run nothing; judge the suite's last full run "
        "(results-<suite>.json under --results) again under the known lists as they are now, rewrite it and "
        "exit as the run would; refused when the run is of another compiler build or runner, or a program "
        "changed after it started",
    )
    ap.add_argument(
        "--check-list",
        type=Path,
        help="corpus, compile and verification: run nothing; judge the programs of this pass list from the "
        "suite's last full run (results-<suite>.json under --results), which must be of this "
        "compiler build, runner, root and folding, and newer than every listed program's files",
    )
    ap.add_argument(
        "--jobs",
        type=int,
        default=1,
        help="corpus, compile, a verification or format-corpus compare, and qbasic with a compiler other "
        "than qb64pe: run this many programs at a time. With "
        "qb64pe: corpus "
        "only, each worker compiling with a private copy of the compiler (--copies-dir)",
    )
    ap.add_argument(
        "--copies-dir",
        type=Path,
        default=here.parents[2] / "target" / "qb64pe-copies",
        help="where --jobs keeps the private copies of qb64pe, about 800 MB each "
        "(default: %(default)s)",
    )
    ap.add_argument(
        "--wait",
        action="store_true",
        help="when another run is using the results folder, building in the reference clone or "
        "using the copies, wait for it to end instead of stopping with exit code 3",
    )
    ap.add_argument(
        "--build-cache",
        type=Path,
        help="with qb64rust: a folder of built executables to reuse when a program's "
        "C++ build is the same as an earlier one's (QB64RUST_BUILD_CACHE; the "
        "program is still compiled, run and compared). Not for CI, which builds "
        "every program",
    )
    ap.add_argument(
        "--build-cache-limit",
        type=float,
        default=BUILD_CACHE_LIMIT_GB,
        metavar="GB",
        help="with --build-cache: at the end of the run, remove the entries used longest ago until "
        "the folder holds at most this many GB (default: %(default)s; 0 keeps nothing)",
    )
    ap.add_argument(
        "--full-states",
        metavar="TEST",
        help="corpus, not with --record: the digests of this screen test (<group>/<name> or "
        "<group>/<name>.<script>) are written as full states, kept in the results folder; the "
        "test fails, as its states are not compared",
    )
    ap.add_argument(
        "--coverage",
        type=Path,
        metavar="FILE",
        help="corpus, verification or compile with qb64rust, not with --record: build each program with "
        "--coverage and append the counts of each run to FILE (tools/coverage); with --pass-cache a "
        "program not run adds the counts its pass was remembered with",
    )
    ap.add_argument(
        "--libqb-coverage",
        type=Path,
        metavar="FILE",
        help="corpus, verification or compile with qb64rust on Windows, not with --record or "
        "--pass-cache: build each program with --libqb-coverage and append a record of the libqb "
        "code each run ran to FILE (tools/coverage/libqb_lcov.py)",
    )
    ap.add_argument(
        "--trace-values",
        type=Path,
        metavar="FILE",
        help="corpus, verification or compile with qb64rust, not with --record or --pass-cache: "
        "build each program with --trace-values and append each run's record of its variables' "
        "values to FILE (tools/trace)",
    )
    ap.add_argument(
        "--call-trace",
        action="store_true",
        help="corpus, verification or compile with qb64rust, not with --record or --pass-cache: "
        "build each program with --call-trace and compare its output with the block of each "
        "runtime error's call stack cut out",
    )
    ap.add_argument(
        "--divergence",
        metavar="ROW",
        help="a verification compare: only the programs whose .divergences sidecar lists this row of "
        "DIVERGENCES-QB64PE.md; D-085 selects every program that runs with a language extension on",
    )
    ap.add_argument(
        "--sanitize",
        choices=["address"],
        help="corpus, verification or compile with qb64rust, not with --record or --pass-cache: build each "
        "program with --sanitize address; the run fails when AddressSanitizer reports anything",
    )
    ap.add_argument(
        "--pass-cache",
        type=Path,
        help="corpus, compile and a verification compare: a folder that remembers which programs passed, by "
        "what their build reads, their source and their expected files; such a program is translated, and "
        "neither built nor run again. With --coverage a pass keeps the run's coverage record, which a program "
        "served from the folder adds to the --coverage file. A program marked .external always runs. "
        "Not with --record",
    )
    ap.add_argument(
        "--pass-cache-refresh",
        action="store_true",
        help="with --pass-cache: serve nothing from the folder, run every program, remember each pass and "
        "remove the remembered pass of each program that fails (`check --force`)",
    )
    args = ap.parse_args()
    if args.pass_cache_refresh and not args.pass_cache:
        print("--pass-cache-refresh applies with --pass-cache", file=sys.stderr)
        return 2
    if args.pass_cache and (args.suite not in ("corpus", "compile", "verification") or args.record):
        print(
            "--pass-cache applies to --suite corpus, compile or verification without --record",
            file=sys.stderr,
        )
        return 2
    if args.jobs < 1:
        print("--jobs must be 1 or more", file=sys.stderr)
        return 2
    if args.full_states and (args.suite != "corpus" or args.record):
        print("--full-states applies to --suite corpus without --record", file=sys.stderr)
        return 2
    if args.coverage and (args.suite not in ("corpus", "verification", "compile") or args.record):
        print(
            "--coverage applies to --suite corpus, verification or compile without --record",
            file=sys.stderr,
        )
        return 2
    if args.libqb_coverage and (
        args.suite not in ("corpus", "verification", "compile")
        or args.record
        or args.pass_cache
        or args.platform != "windows"
        or os.name != "nt"
    ):
        print(
            "--libqb-coverage applies to --suite corpus, verification or compile on Windows, without "
            "--record or --pass-cache",
            file=sys.stderr,
        )
        return 2
    if args.trace_values and (
        args.suite not in ("corpus", "verification", "compile") or args.record or args.pass_cache
    ):
        print(
            "--trace-values applies to --suite corpus, verification or compile without --record or "
            "--pass-cache",
            file=sys.stderr,
        )
        return 2
    if args.sanitize and (
        args.suite not in ("corpus", "verification", "compile") or args.record or args.pass_cache
    ):
        print(
            "--sanitize applies to --suite corpus, verification or compile without --record or "
            "--pass-cache",
            file=sys.stderr,
        )
        return 2
    if args.call_trace and (
        args.suite not in ("corpus", "verification", "compile") or args.record or args.pass_cache
    ):
        print(
            "--call-trace applies to --suite corpus, verification or compile without --record or "
            "--pass-cache",
            file=sys.stderr,
        )
        return 2
    if args.category and args.suite in ("qbasic", "addprefix", "verification", "all"):
        print(
            "--category applies to the compile, format, format-corpus and corpus suites only",
            file=sys.stderr,
        )
        return 2
    if args.names and args.suite != "verification":
        print("program names apply to --suite verification only", file=sys.stderr)
        return 2
    if args.names and args.glob != "*.bas":
        print("give program names or --glob, not both", file=sys.stderr)
        return 2
    if args.divergence and (args.suite != "verification" or args.record):
        print("--divergence applies to --suite verification without --record", file=sys.stderr)
        return 2
    if (args.record or args.cpp_opt) and args.suite != "corpus":
        print("--record and --cpp-opt apply to --suite corpus only", file=sys.stderr)
        return 2
    if args.list and args.suite not in ("corpus", "compile", "verification"):
        print("--list applies to --suite corpus, compile and verification only", file=sys.stderr)
        return 2
    if args.list and args.names:
        print("give program names or --list, not both", file=sys.stderr)
        return 2
    if args.record and args.cpp_opt:
        print(
            "--record uses the default build; it cannot be combined with --cpp-opt", file=sys.stderr
        )
        return 2
    if args.pass_list and not args.list:
        print("--pass-list takes --list", file=sys.stderr)
        return 2
    if args.rejudge and (
        args.suite not in ("corpus", "compile", "verification")
        or args.check_list
        or args.list
        or args.names
        or args.category
        or args.glob != "*.bas"
        or args.record
    ):
        print(
            "--rejudge takes --suite corpus, compile or verification, and no --check-list, --list, program "
            "names, --category, --glob or --record",
            file=sys.stderr,
        )
        return 2
    if args.check_list and (
        args.suite not in ("corpus", "compile", "verification")
        or args.list
        or args.names
        or args.category
        or args.glob != "*.bas"
        or args.record
        or args.cpp_opt
        or args.pass_cache
    ):
        print(
            "--check-list takes --suite corpus, compile or verification, and no --list, program "
            "names, --category, --glob, --record, --cpp-opt or --pass-cache",
            file=sys.stderr,
        )
        return 2
    if args.os_tag is None:
        args.os_tag = {"windows": "win", MACOS: "osx"}.get(args.platform, "lnx")
    if args.record and args.platform == WASM:
        # Spec testing/golden-corpus, "The runner for the wasm target": no QB64pe build to record from.
        print(
            "--record --platform wasm: the wasm target has no recordings of its own; it is judged by Linux's",
            file=sys.stderr,
        )
        return 2
    if args.platform == WASM and args.suite not in ("corpus", "verification"):
        print(
            "--platform wasm takes --suite corpus or verification (OpenSpec change wasm-console)",
            file=sys.stderr,
        )
        return 2
    if args.record and args.platform != HOST_PLATFORM:
        print("--record runs the programs: its --platform must be the host's", file=sys.stderr)
        return 2
    # The file each known failure comes from, for the note of one that passed.
    known_origin: dict[str, Path] = {}
    known, _ = known_lists(args, verification=False, origins=known_origin)
    # The check of the recordings: a Linux or macOS sidecar equal to the file read without it is one to delete.
    for sidecar in equal_sidecars([args.corpus_root, UPSTREAM_ROOT, args.verification_root]):
        print(
            f"{repo_relative(sidecar.resolve())} equals the file read without it: delete it",
            file=sys.stderr,
        )
        return 1

    qb_root = args.qb_root.resolve()
    args.qb64 = (args.qb64 or qb_root / QB64PE).resolve()
    if not args.qb64.is_file():
        print(f"compiler not found: {args.qb64}", file=sys.stderr)
        return 2
    if args.rejudge:
        return rejudge_main(args, qb_root)
    if args.check_list:
        if args.suite == "corpus":
            root = args.corpus_root.resolve()
        elif args.suite == "verification":
            root = args.verification_root.resolve()
        else:
            root = (args.compile_tests or qb_root / "tests" / "compile_tests").resolve()
        try:
            wanted = load_list(args.check_list, root)
        except (ValueError, OSError) as e:
            print(e, file=sys.stderr)
            return 2
        source = args.results.resolve() / f"results-{args.suite}.json"
        if not source.is_file():
            print(f"no full run of suite {args.suite} to check against: {source}", file=sys.stderr)
            return 1
        data = json.loads(source.read_text(encoding="utf-8"))
        problems, failures, passed = check_list(args.suite, wanted, root, data, args.qb64)
        for p in problems:
            print(f"{source.name}: {p}", flush=True)
        for key, why in failures:
            print(f"[check] FAIL {key}  {why}", flush=True)
        name = "compile_tests" if args.suite == "compile" else args.suite
        failed = len(wanted) if problems else len(failures)
        skipped = len(wanted) - passed - failed
        counted = {"PASS": passed, "FAIL": failed, "KFAIL": 0}
        if skipped:
            counted["SKIP"] = skipped
        print(json.dumps({name: counted}))
        print(
            f"{args.check_list.name}: {passed} of {len(wanted)} passed in {source.name}"
            + (f"; {skipped} network programs skipped on this Windows host" if skipped else "")
        )
        return 0 if failed == 0 else 1
    # --suite verification records with qb64pe and compares with any other compiler (verification_compare).
    recording_verification = args.suite == "verification" and is_old_compiler(args.qb64)
    if recording_verification and (args.pass_cache or args.list):
        print(
            "--pass-cache and --list compare the verification programs: they need a compiler other "
            "than qb64pe",
            file=sys.stderr,
        )
        return 2
    recording_format = args.suite == "format-corpus" and is_old_compiler(args.qb64)
    problem = jobs_problem(args.jobs, args.suite, args.record, args.qb64, qb_root)
    if problem:
        print(problem, file=sys.stderr)
        return 2
    args.copies = None  # set per suite below
    args.builds = SharedBuilds()
    if args.coverage:
        if is_old_compiler(args.qb64):
            print("--coverage applies to qb64rust only", file=sys.stderr)
            return 2
        args.coverage = args.coverage.resolve()
    if args.libqb_coverage:
        if is_old_compiler(args.qb64):
            print("--libqb-coverage applies to qb64rust only", file=sys.stderr)
            return 2
        found = libqb_coverage_setup(args.qb64, args.libqb_coverage)
        if isinstance(found, str):
            print(found, file=sys.stderr)
            return 2
        args.libqb_coverage = found
    if args.trace_values:
        if is_old_compiler(args.qb64):
            print("--trace-values applies to qb64rust only", file=sys.stderr)
            return 2
        args.trace_values = args.trace_values.resolve()
    if args.call_trace and is_old_compiler(args.qb64):
        print("--call-trace applies to qb64rust only", file=sys.stderr)
        return 2
    if args.sanitize:
        if is_old_compiler(args.qb64):
            print("--sanitize applies to qb64rust only", file=sys.stderr)
            return 2
        # Inherited by every program this run starts (program_env).
        sanitizer_setup(args.results.resolve(), toolchain_bin(args.qb64), os.environ)
    if args.edition and is_old_compiler(args.qb64):
        print("--edition applies to qb64rust only", file=sys.stderr)
        return 2
    args.build_cache = build_cache_given(args.build_cache)
    if args.build_cache:
        if is_old_compiler(args.qb64):
            print("--build-cache applies to qb64rust only", file=sys.stderr)
            return 2
        # Inherited by every compile this run starts (crates/driver/src/build.rs).
        os.environ["QB64RUST_BUILD_CACHE"] = str(args.build_cache.resolve())
    if args.pass_cache:
        args.pass_cache = args.pass_cache.resolve()

    compile_root = (args.compile_tests or qb_root / "tests" / "compile_tests").resolve()
    all_results: list[Result] = []
    known_passed: list[str] = []
    retried_passed: list[str] = []
    timing_passed: list[str] = []
    corpus_root = args.corpus_root.resolve()
    # Where a verification recording keeps its copies of the release for the folders of .root sidecars.
    args.root_copies = args.results.resolve().parent / "qb64pe-root"
    suites = (
        ["compile", "qbasic", "format", "addprefix", "corpus"]
        if args.suite == "all"
        else [args.suite]
    )
    # The tests of every suite are selected before any lock is taken: a usage error is reported at
    # once, not after waiting for another run (--wait).
    selected: list[tuple[str, Path, list[Path]]] = []  # suite, its results folder, its tests
    for suite in suites:
        results = (args.results / (suite + ("-cpp-opt" if args.cpp_opt else ""))).resolve()
        wanted = None
        if suite == "corpus":
            root = corpus_root / args.category if args.category else corpus_root
            if not root.is_dir():
                print(f"no such corpus folder: {root}", file=sys.stderr)
                return 2
            tests = corpus_tests(root, args.glob)
            if args.list:
                try:
                    wanted = load_list(args.list, corpus_root)
                except (ValueError, OSError) as e:
                    print(e, file=sys.stderr)
                    return 2
                tests = [p for p in tests if p in wanted]
        elif suite in ("compile", "format"):
            if suite == "compile":
                root = compile_root
            else:
                root = qb_root / "tests" / "format_tests"
            if args.category:
                root = root / args.category
            if not root.is_dir():
                print(f"no such test folder: {root}", file=sys.stderr)
                return 2
            tests = sorted(p for p in root.rglob("*.bas") if fnmatch.fnmatch(p.name, args.glob))
            if args.list and suite == "compile":
                try:
                    wanted = load_list(args.list, compile_root)
                except (ValueError, OSError) as e:
                    print(e, file=sys.stderr)
                    return 2
                tests = [p for p in tests if p.resolve() in wanted]
        elif suite == "format-corpus":
            # A recording formats the sources; a compare runs the recordings (format_corpus_test).
            # Under the other settings, both take the recordings settings.list asks for, after the defaults.
            if args.category and args.category not in FORMAT_SETS:
                print(f"no such set of the format oracle: {args.category}", file=sys.stderr)
                return 2
            if recording_format:
                tests = format_sources()
                if args.category:
                    tests = format_sources({args.category: FORMAT_SETS[args.category]})
                tests += format_variant_targets(FORMAT_ROOT, args.category)
            else:
                tests = format_recordings()
                tests += sorted(set(format_variant_targets()) - set(tests))
                if args.category:
                    tests = [
                        t
                        for t in tests
                        if format_place(t, FORMAT_SETS, FORMAT_ROOT)[1] == args.category
                    ]
            tests = [t for t in tests if fnmatch.fnmatch(t.name, args.glob)]
        elif suite == "verification":
            root = args.verification_root.resolve()
            if args.names:
                tests = [root / f"{n.removesuffix('.bas')}.bas" for n in args.names]
                missing = [p.name for p in tests if not p.is_file()]
                if missing:
                    print(f"no such verification program: {', '.join(missing)}", file=sys.stderr)
                    return 2
            else:
                tests = sorted(p for p in root.glob("*.bas") if fnmatch.fnmatch(p.name, args.glob))
            if args.list:
                try:
                    wanted = load_list(args.list, root)
                except (ValueError, OSError) as e:
                    print(e, file=sys.stderr)
                    return 2
                tests = [p for p in tests if p.resolve() in wanted]
            if args.divergence:
                tests = [p for p in tests if args.divergence in divergence_rows(p.stem)]
            if not recording_verification:
                # A failure of a program that tests/verification/known.list names is a known one. The lists are
                # read again as --rejudge reads them: known.list before the platform's, so the platform's wins.
                known_origin.clear()
                known, _ = known_lists(args, verification=True, origins=known_origin)
                # The exceptions to the line of a rejection, read once for every compare.
                try:
                    args.lines_list = load_lines_list(VERIFICATION_LISTS / LINES_LIST)
                except (ValueError, OSError) as e:
                    print(e, file=sys.stderr)
                    return 2
        elif suite == "addprefix":
            tests = addprefix_sources(qb_root)
        else:
            tests = qbasic_sources(qb_root)
        if not tests and wanted is not None and not wanted:
            # A pass list may start empty (tests/differential/pass.list grows as the compiler
            # catches up). Only a list that names nothing passes: one whose programs --category or
            # --glob filtered out is an error below.
            print(f"{args.list.name} names no program in suite {suite}: nothing to run", flush=True)
            continue
        if not tests:
            print(f"no tests selected in suite {suite}", file=sys.stderr)
            return 2
        selected.append((suite, results, tests))

    if args.list_only:
        for path in read_by_runs(selected, args):
            print(path)
        return 0

    # One run at a time per results folder: a program is built and run in <results>/<its key>, which
    # the runner removes first, so two runs there would delete each other's folders and run each
    # other's executables. Taken before the clone's lock by every run, so no two runs wait for each
    # other. Held until the process ends.
    results_locks = []
    for _, results, _ in selected:
        lock = lock_folder(results, args.wait, f"waiting for another run to leave {results}")
        if lock is None:
            print(
                f"another run is using the results in {results}; start again when it has ended, "
                "pass --wait, or give this run its own --results",
                file=sys.stderr,
            )
            return BUSY_EXIT
        results_locks.append(lock)
    # The clone's lock (clone_lock.py, clone_lock_kind): a run of qb64pe has it alone, as qb64pe
    # builds in the clone's internal/temp and internal/c. A run of qb64rust builds against the copy of
    # libqb and reads only the clone's toolchain, so it takes the lock only to run programs in the
    # clone's own test folders, shared; its builds take the objects' lock around each make. Only a
    # qb64pe run with --jobs starts without it: it compiles in its copies and takes the lock when it
    # comes back to the clone.
    clone_lock = None
    if not is_old_compiler(args.qb64):
        name_objects_lock()
    in_clone = any(
        t.resolve().is_relative_to(qb_root.resolve()) for _, _, ts in selected for t in ts
    ) or any(s == "format-corpus" for s, _, _ in selected)  # upstream is formatted in the clone
    kind = clone_lock_kind(is_old_compiler(args.qb64), args.jobs, in_clone) if selected else None
    if kind is not None:
        clone_lock = lock_clone(args.wait, shared=kind == "shared")
        if clone_lock is None:
            print(CLONE_BUSY, file=sys.stderr)
            return BUSY_EXIT

    started = time.time()
    # The compiler as given, for the results file; the run compiles with a copy (compiler_copy.py).
    named = args.qb64
    if selected and not is_old_compiler(args.qb64):
        try:
            args.qb64, digest = run_copy(named)
        except OSError as e:
            print(
                f"could not copy {repo_relative(named)} for the run: {e.strerror or type(e).__name__}",
                file=sys.stderr,
            )
            return 1
        print(header(repo_relative(named), digest, started, args.edition), flush=True)
    for suite, results, tests in selected:
        run_one = functools.partial(
            run_suite_test,
            suite,
            args=args,
            results=results,
            qb_root=qb_root,
            corpus_root=corpus_root,
            known=known,
        )
        # Printed as they finish, written in the order of tests: with --jobs the files of two runs
        # stay comparable.
        by_test: dict[int, list[Result]] = {}
        if args.jobs > 1 and len(tests) > 1 and is_old_compiler(args.qb64):
            try:
                args.copies = CompilerCopies(
                    qb_root, args.copies_dir.resolve(), min(args.jobs, len(tests)), args.wait
                )
            except CopiesInUse as e:
                print(e, file=sys.stderr)
                return BUSY_EXIT
            except (OSError, shutil.Error) as e:
                # Without its stamp the copy is made again by the next run. Not a usage error (2):
                # the command was right and the run failed.
                print(f"could not copy qb64pe to {args.copies_dir}: {e}", file=sys.stderr)
                return 1
        elif is_old_compiler(args.qb64) and clone_lock is None:  # --jobs with a single program
            clone_lock = lock_clone(args.wait)
            if clone_lock is None:
                print(CLONE_BUSY, file=sys.stderr)
                return BUSY_EXIT
        roots = {
            "corpus": corpus_root,
            "compile": compile_root,
            "verification": args.verification_root.resolve(),
        }
        keys = [
            ":".join(result_key(suite, t, roots[suite])) if suite in roots else None for t in tests
        ]
        order = start_order(keys, read_times(suite))
        for i, (idx, rs) in enumerate(run_all(tests, run_one, args.jobs, order), 1):
            by_test[idx] = rs
            for r in rs:
                key = f"{r.suite}:{r.test}"
                if r.status == "FAIL" and key in known:
                    r.status = "KFAIL"
                    r.detail += f" (known: {known[key]})"
                elif (
                    r.status == "PASS"
                    and key in known
                    and pass_is_news(key, known[key], known_origin.get(key))
                ):
                    known_passed.append(key)
                line = f"[{i}/{len(tests)}] {r.status} {key} ({r.kind}, {r.seconds}s)"
                if r.status != "PASS":
                    line += f"  {r.stage}: {r.detail}"
                elif r.detail:  # corpus --record: what was written
                    line += f"  {r.detail}"
                print(line, flush=True)
                if recording_verification and r.status == "PASS":
                    # What was recorded, for reading along: the program's bytes as they are, from the file the
                    # platform reads (a macOS or Linux sidecar may stand without a shared .out.txt).
                    recorded = expected_file(tests[idx].with_suffix(".out.txt"), args.platform)
                    if recorded.is_file():
                        sys.stdout.buffer.write(recorded.read_bytes())
                        sys.stdout.buffer.flush()
        if args.copies:
            # A failure beside other builds, in a copy, is not yet the old compiler's answer: each
            # one runs again alone in the clone, as with one job, and both outcomes are reported.
            args.copies.close()
            args.copies = None
            if clone_lock is None and any(rs[0].status == "FAIL" for rs in by_test.values()):
                # This late in a long run, wait for the clone (also without --wait).
                clone_lock = lock_clone(wait=True)
            failed_alone, _ = run_again_alone(tests, by_test, run_one, old_compiler=True)
            retried_passed += failed_alone
        elif args.jobs > 1 and len(tests) > 1 and not is_old_compiler(args.qb64):
            failed_alone, timing = run_again_alone(tests, by_test, run_one, old_compiler=False)
            retried_passed += failed_alone
            timing_passed += timing
        for idx in sorted(by_test):
            all_results.extend(by_test[idx])
        if not args.record:
            write_times(suite, [r for idx in sorted(by_test) for r in by_test[idx]])

    summary: dict = {}
    for r in all_results:
        s = summary.setdefault(r.suite, {"PASS": 0, "FAIL": 0, "KFAIL": 0})
        # SKIP only where a program was skipped (a Linux run, or a network program on a Windows host), so that
        # other summaries stay as they were.
        s[r.status] = s.get(r.status, 0) + 1
    if args.pass_cache_refresh:
        print(f"--pass-cache-refresh: every program of {len(all_results)} run, the cache refreshed")
    elif args.pass_cache:
        kept = sum(1 for r in all_results if r.detail == PASSED_BEFORE)
        print(f"--pass-cache: {kept} of {len(all_results)} programs not run (passed before)")
    # A partial run must not overwrite the results of a fuller one.
    if args.category or args.glob != "*.bas" or args.list or args.names or args.divergence:
        name = "results-partial.json"
    else:
        mode = "-record" if args.record else ("-cpp-opt" if args.cpp_opt else "")
        name = "results.json" if args.suite == "all" else f"results-{args.suite}{mode}.json"
    out = args.results.resolve() / name
    out.parent.mkdir(parents=True, exist_ok=True)
    # What the run was, so that a pass list can be judged from it (check_list) and two results files
    # compared: the selection, the roots, the settings that change a result, and the identity of the
    # compiler and of this runner. Paths relative to this repo (repo_relative).
    selection = {
        k: v
        for k, v in {
            "list": repo_relative(args.list.resolve()) if args.list else None,
            "category": args.category,
            "glob": None if args.glob == "*.bas" else args.glob,
            "names": args.names or None,
            "divergence": args.divergence,
        }.items()
        if v
    }
    run = {
        "version": RUN_RECORD_VERSION,
        "suite": args.suite,
        "selection": selection,
        "roots": {
            "corpus": repo_relative(corpus_root),
            "compile": repo_relative(compile_root),
            "verification": repo_relative(args.verification_root.resolve()),
        },
        "no_fold": fold_is_off(),
        "cpp_opt": args.cpp_opt,
        "record": args.record,
        "jobs": args.jobs,
        # Only on Linux, so that a Windows run's record is as before.
        **({"platform": args.platform} if args.platform != "windows" else {}),
        "build_cache": bool(args.build_cache),
        "pass_cache": bool(args.pass_cache),
        # Only when given, so that the record of any other run is as before.
        **({"pass_cache_refresh": True} if args.pass_cache_refresh else {}),
        "coverage": bool(args.coverage),
        # Only when given, so that the record of any other run is as before.
        **({"trace_values": True} if args.trace_values else {}),
        **({"libqb_coverage": True} if args.libqb_coverage else {}),
        **({"call_trace": True} if args.call_trace else {}),
        **({"sanitize": args.sanitize} if args.sanitize else {}),
        "full_states": args.full_states,
        "compiler_sha256": file_sha256(args.qb64),
        "runner_sha256": file_sha256(Path(__file__).resolve()),
        "started": round(started, 3),
        "ended": round(time.time(), 3),
    }
    out.write_text(
        json.dumps(
            {
                "compiler": repo_relative(named),
                "run": run,
                "summary": summary,
                "results": [asdict(r) for r in all_results],
            },
            indent=1,
        )
    )
    print(json.dumps(summary))
    if args.build_cache:
        removed, gone, kept = prune_build_cache(
            args.build_cache.resolve(), int(args.build_cache_limit * 2**30)
        )
        if removed or gone:
            print(
                f"--build-cache: removed {removed} entries used longest ago ({gone / 2**30:.1f} GB), "
                f"{kept / 2**30:.1f} GB kept (--build-cache-limit {args.build_cache_limit:g})"
            )
    for key in known_passed:
        if key.startswith("verification:"):
            print(f"note: {key} passed but is listed in known.list; move it to pass.list")
        else:
            listed = known_origin.get(key, args.known_failures)
            print(
                f"note: {key} passed but is listed in {repo_relative(listed.resolve())}; remove the entry"
            )
    for r in all_results:
        if r.suite == "verification" and r.detail == LINES_NOT_NEEDED:
            print(
                f"note: verification:{r.test}'s {LINES_LIST} row is not needed (rejected on QB64pe's line, "
                f"or QB64pe names no line); remove it"
            )
    known_on_list = known_on_pass_list(all_results) if args.pass_list else []
    for key in known_on_list:
        print(f"[pass list] KFAIL {key}: a pass list holds no known failure (D-052)")
    for key in retried_passed:
        print(f"note: {key} failed with --jobs and passed alone; find out why")
    for key in timing_passed:
        print(f"note: {key} failed with --jobs and passed alone (timing-sensitive, run not failed)")
    print(f"results: {out}")
    # A report fails the run also when the program's output was as recorded.
    reports = sanitizer_reports(args.results.resolve()) if args.sanitize else []
    for line, text in reports:
        # The whole report, with its stack trace: a run in the suites VM does not copy the file out.
        print(f"[sanitizer] {line}\n{text.rstrip()}")
    if args.sanitize:
        print(
            f"--sanitize {args.sanitize}: {len(reports)} report(s) for {len(all_results)} programs"
        )
    # A program that passed only alone counts as passed in the results, and still fails the run: the
    # copies gave another answer than the clone, or a program whose result should not depend on load
    # did, which nobody reading only the exit code may miss. A timing-sensitive one does not
    # (test-parallel-runs, design D3).
    return (
        0
        if all(s["FAIL"] == 0 for s in summary.values())
        and not retried_passed
        and not known_on_list
        and not reports
        else 1
    )


if __name__ == "__main__":
    sys.exit(main())

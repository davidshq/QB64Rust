"""Builds and runs libqb's C++ unit tests (tests/libqb/): each test program with the libqb sources it tests.

    python tools/libqb/unit_tests.py [--qb64 <exe>] [--toolchain <folder>] [--jobs <n>] [--libqb-coverage <file>]

On Windows the toolchain is the compiler's own (`qb64rust toolchain path`, or --toolchain); elsewhere g++ on PATH.
Each test program is built into target/libqb-tests/ and run there; its output is printed. Exit status 0 when every
test passes, 1 when one fails or does not build, 2 for an error (no toolchain). With --jobs that many programs are
built at a time; they always run one after another, since a window test needs the keyboard focus.

The tests of single files are QB64pe's (its tests/c), taken when libqb became this project's code. QB64pe's http.cpp
is not taken: it downloads www.example.com and compares the page byte for byte, so it fails when the network or the
page does.

The tests in tests/libqb/whole/ link the whole libqb: each is a BASIC program whose DECLARE LIBRARY header holds the
tests, built by the compiler (--qb64) as any program is, and its exit code is the number of failed checks.

With --libqb-coverage <file> (Windows; tools/coverage/README.md) every test program is built to count the libqb
code it runs, into target/libqb-tests/coverage/, and each run appends one record to <file>, removed first, as the
test runner's --libqb-coverage does (tools/coverage/libqb_lcov.py). A record's program is `unit/<name>`.
"""

import argparse
import glob
import json
import os
import re
import shutil
import subprocess
import sys
from concurrent.futures import Future, ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parents[1] / "coverage"))
sys.path.append(str(Path(__file__).resolve().parents[1] / "legacy_tests"))
import libqb_lcov  # pylint: disable=wrong-import-position,import-error
from mesa_dlls import link_opengl  # pylint: disable=wrong-import-position,import-error

REPO = Path(__file__).resolve().parents[2]
TESTS = Path("tests/libqb")
INCLUDE = Path("libqb/internal/c/libqb/include")
SRC = Path("libqb/internal/c/libqb/src")
OUT = Path("target/libqb-tests")
# Each test program: the libqb sources it is linked with, beside the harness test.cpp. A program with none tests a
# header of the code generator's that it includes itself, such as ref_rt.cpp (OpenSpec change ref-type).
PROGRAMS = {
    "buffer": [SRC / "buffer.cpp"],
    "utf8": [SRC / "qb64rust-utf8.cpp"],
    "demangle": [SRC / "qb64rust-demangle.cpp"],
    "ref_rt": [],
}
WHOLE = TESTS / "whole"
# The test programs that link the whole libqb (tests/libqb/whole/README.md). network and network_stub run the same
# tests with libqb's sockets and without them. Each names the libqb file it tests, relative to libqb/, which the
# summary of the unit tests' coverage gives a row (tools/coverage/libqb_coverage.py --unit).
WHOLE_PROGRAMS = {
    "print_using": "internal/c/libqb/src/print-using.cpp",
    "x86_emulator": "internal/c/libqb/src/x86-emulator.cpp",
    "x86_emulator_exit": "internal/c/libqb/src/x86-emulator.cpp",
    "network": "internal/c/libqb/src/network.cpp",
    "network_stub": "internal/c/libqb/src/network.cpp",
    "draw": "internal/c/libqb/src/draw.cpp",
    "graphics_get_put": "internal/c/libqb/src/graphics-get-put.cpp",
    "putimage": "internal/c/libqb/src/putimage.cpp",
    "colors": "internal/c/libqb/src/colors.cpp",
    "images": "internal/c/libqb/src/images.cpp",
    "fonts": "internal/c/libqb/src/fonts.cpp",
    "image_api": "internal/c/libqb/src/image-api.cpp",
    "display": "internal/c/libqb/src/display.cpp",
    "drawing": "internal/c/libqb/src/drawing.cpp",
    "file_get_put": "internal/c/libqb/src/file-get-put.cpp",
    "input": "internal/c/libqb/src/input.cpp",
    "text_output": "internal/c/libqb/src/text-output.cpp",
    "files": "internal/c/libqb/src/files.cpp",
    "screen": "internal/c/libqb/src/screen.cpp",
    "hardware_rendering": "internal/c/libqb/src/hardware-rendering.cpp",
    "hardware_rendering_window": "internal/c/libqb/src/hardware-rendering.cpp",
    "glut_console": "internal/c/libqb/src/qb64rust-glut-console.cpp",
    "printimage": "internal/c/libqb/src/printimage.cpp",
    "printimage_stub": "internal/c/libqb/src/printimage-stub.cpp",
    "screenimage": "internal/c/libqb/src/screenimage.cpp",
    "icon": "internal/c/libqb/src/icon.cpp",
    "icon_window": "internal/c/libqb/src/icon.cpp",
    "hexoctbin": "internal/c/libqb/src/hexoctbin.cpp",
    "qbs": "internal/c/libqb/src/qbs.cpp",
    "qbs_str": "internal/c/libqb/src/qbs_str.cpp",
    "qbs_tostr": "internal/c/libqb/src/qbs__tostr.cpp",
    "qbs_cmem": "internal/c/libqb/src/qbs_cmem.cpp",
    "string_functions": "internal/c/libqb/src/string_functions.cpp",
    "command": "internal/c/libqb/src/command.cpp",
    "datetime": "internal/c/libqb/src/datetime.cpp",
    "memblock": "internal/c/libqb/src/memblock.cpp",
    "gfs_calls": "internal/c/libqb/src/gfs.cpp",
    "file_fields": "internal/c/libqb/src/file-fields.cpp",
    "error_handle": "internal/c/libqb/src/error_handle.cpp",
    "keyboard": "internal/c/libqb/src/keyboard.cpp",
    "keyboard_window": "internal/c/libqb/src/keyboard.cpp",
    "mouse_window": "internal/c/libqb/src/mouse.cpp",
    "sound_files": "internal/c/parts/audio/audio.cpp",
    "sound_exit": "internal/c/parts/audio/audio.cpp",
    "shell_calls": "internal/c/libqb/src/shell.cpp",
    "maptriangle": "internal/c/libqb/src/graphics.cpp",
    "hardware_drawing": "internal/c/libqb/src/hardware-rendering.cpp",
    "libqb_core": "internal/c/libqb.cpp",
    "libqb_end_window": "internal/c/libqb.cpp",
    "qbx_calls": "internal/c/qbx.cpp",
}
# What a build with --libqb-coverage adds to the C++ compiler's flags: clang's source-based coverage.
COVERAGE_FLAGS = ["-fprofile-instr-generate", "-fcoverage-mapping"]
# Seconds the conversion of one run's counts may take, as the test runner allows.
CONVERT_TIMEOUT = 300
# Seconds a build and a run of one test program may take before it counts as failed: a test that hangs must fail
# the step, not stall `check quick`. A build takes a few seconds and a run well under one, except the network
# tests, which wait about 2 s for a refused connection.
BUILD_TIMEOUT = 120
RUN_TIMEOUT = 60
# A whole-libqb program's build also builds libqb's objects for its set of flags when none are built yet: minutes.
WHOLE_BUILD_TIMEOUT = 900
# The line a whole-libqb program prints when every check ran and passed (check.h, finish). Its exit status alone is
# not enough: libqb may end the program early with status 0, as the x86 emulator's exit(cmem[0]) does.
ALL_PASSED = re.compile(r"^\S+: \d+ checks, 0 failed$", re.MULTILINE)
# The whole-libqb programs that test libqb ending the program itself: each passes with this exit status, which only
# that end gives, and prints no summary line.
EXIT_STATUS = {"x86_emulator_exit": 37, "libqb_end_window": 37, "sound_exit": 37}
# On Windows a whole-libqb program runs through this helper on a desktop that is never shown, as the runner runs
# programs, so that a message box libqb opens on an error does not appear on the user's desktop.
PRESS_ANY_KEY = Path("tools/legacy_tests/press_any_key.py")


class Failed(Exception):
    """An error that ends the run with status 2."""


@dataclass
class Coverage:
    """What --libqb-coverage needs, found once."""

    records: Path
    """The records file."""
    root: Path
    """The copy of libqb the compiler's coverage builds build from, which a whole-libqb program's lcov names."""
    profdata: Path
    """The toolchain's llvm-profdata."""
    cov: Path
    """The toolchain's llvm-cov."""
    seen: set[str] = field(default_factory=set)
    """The sets of counted lines already written to `records` (libqb_lcov.record)."""


def tested_files() -> dict[str, list[str]]:
    """The libqb files the test programs test, relative to libqb/, each with the programs that test it."""
    out: dict[str, list[str]] = {}
    for name, sources in PROGRAMS.items():
        if sources:
            out.setdefault(sources[0].relative_to("libqb").as_posix(), []).append(name)
    for name, rel in WHOLE_PROGRAMS.items():
        out.setdefault(rel, []).append(name)
    return out


def toolchain_of(qb64: Path) -> Path:
    """The folder of the compiler's own toolchain (`qb64rust toolchain path`)."""
    try:
        out = subprocess.run(
            [str(qb64), "toolchain", "path"], capture_output=True, text=True, timeout=60
        )
    except (OSError, subprocess.TimeoutExpired) as e:
        raise Failed(f"cannot run {qb64}: {e}") from e
    lines = out.stdout.splitlines()
    if out.returncode != 0 or not lines:
        raise Failed(f"{qb64} toolchain path: {out.stdout}{out.stderr}".strip())
    return Path(lines[0].strip())


def coverage_setup(toolchain: Path, records: Path) -> Coverage:
    """The tools and the copy of libqb of a --libqb-coverage run; the records file is removed. The copy is the
    one the compiler builds from, libqb/ unless QB64RUST_LIBQB_ROOT names another; its coverage objects go into a
    folder of their own (OpenSpec change libqb-build-folder, design D4)."""
    if os.name != "nt":
        raise Failed("--libqb-coverage is for Windows only")
    profdata, cov = (toolchain / "bin" / f"{tool}.exe" for tool in ("llvm-profdata", "llvm-cov"))
    for tool in (profdata, cov):
        if not tool.is_file():
            raise Failed(f"--libqb-coverage: the toolchain has no {tool.name}")
    root = Path(os.environ.get("QB64RUST_LIBQB_ROOT") or REPO / "libqb").resolve()
    records = records.resolve()
    records.parent.mkdir(parents=True, exist_ok=True)
    records.unlink(missing_ok=True)
    return Coverage(records, root, profdata, cov)


def append_record(coverage: Coverage, name: str, exe: Path, raws: list[Path], root: Path) -> None:
    """Appends the record of one test program's run, from the raw counts files its processes wrote, which are
    removed; a run that wrote none, or whose counts cannot be read, gives a record saying why."""
    if not raws:
        rec = libqb_lcov.no_counts_record(f"unit/{name}", "no counts written")
    else:
        try:
            files = libqb_lcov.counts_of_run(
                coverage.profdata, coverage.cov, raws, exe, str(root), CONVERT_TIMEOUT
            )
            rec = libqb_lcov.record(f"unit/{name}", files, coverage.seen)
        except (subprocess.SubprocessError, OSError, libqb_lcov.RecordError) as e:
            rec = libqb_lcov.no_counts_record(f"unit/{name}", f"counts not read: {e}")
        finally:
            for raw in raws:
                raw.unlink(missing_ok=True)
    with open(coverage.records, "a", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(rec, separators=(",", ":")) + "\n")


def compiler(qb64: Path, toolchain: Path | None) -> list[str]:
    """The C++ compiler and the flags every test is built with, for this system."""
    if os.name != "nt":
        if not shutil.which("g++"):
            raise Failed("no g++ on PATH")
        return ["g++", "-std=gnu++20", "-pthread"]
    if toolchain is None:
        toolchain = toolchain_of(qb64)
    cxx = toolchain / "bin" / "clang++.exe"
    if not cxx.is_file():
        raise Failed(f"no toolchain in {toolchain}")
    # Static, so that the test runs without the toolchain's DLLs on PATH.
    return [str(cxx), "-std=gnu++20", "-static", "-mconsole"]


def build_command(cxx: list[str], name: str, sources: list[Path], exe: Path) -> list[str]:
    """The command that builds test program `name` from its test file, the harness and its libqb sources."""
    files = [TESTS / f"{name}.cpp", TESTS / "test.cpp", *sources]
    return [
        *cxx,
        f"-I{TESTS.as_posix()}",
        f"-I{INCLUDE.as_posix()}",
        *(f.as_posix() for f in files),
        "-o",
        str(exe),
    ]


def whole_build_command(qb64: Path, name: str, exe: Path, coverage: bool = False) -> list[str]:
    """The command that builds whole-libqb test program `name` with the compiler, without a qb64rust.toml's
    settings; with `coverage`, against the copy of libqb that counts what runs."""
    return [
        str(qb64),
        "-x",
        *(["--libqb-coverage"] if coverage else []),
        (WHOLE / f"{name}.bas").as_posix(),
        "-o",
        str(exe),
        "--no-settings",
    ]


def run_command(exe: Path, hidden: bool) -> list[str]:
    """The command that runs a test program: on Windows with `hidden`, through press_any_key.py on a desktop
    that is never shown; otherwise the program itself."""
    if hidden and os.name == "nt":
        return [
            sys.executable,
            str(REPO / PRESS_ANY_KEY),
            "--hidden-desktop",
            "--no-keys",
            str(exe.resolve()),
        ]
    return [str(exe.resolve())]


def stop_tree(proc: subprocess.Popen) -> None:
    """Ends a process and every process it started: the program under press_any_key.py too."""
    if os.name == "nt":
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(proc.pid)], capture_output=True)
    proc.kill()
    proc.communicate()


def passed(returncode: int, output: str, whole: bool, ends: int | None = None) -> bool:
    """Whether a test program's run passed: status 0, and for a whole-libqb program its line saying every check
    ran and passed. A program that tests libqb ending it passes with the exit status `ends` alone."""
    if ends is not None:
        return returncode == ends
    return returncode == 0 and (not whole or ALL_PASSED.search(output) is not None)


def build_program(build: list[str], timeout: int) -> str | None:
    """Builds one test program; what went wrong, or None when it built."""
    try:
        built = subprocess.run(
            build, capture_output=True, encoding="utf-8", errors="replace", timeout=timeout
        )
    except subprocess.TimeoutExpired:
        return f"the build took more than {timeout} s"
    if built.returncode != 0:
        return f"does not build\n{built.stdout}{built.stderr}"
    return None


def run_built(
    name: str,
    built: "Future[str | None]",
    exe: Path,
    out: Path,
    whole: bool = False,
    coverage: Coverage | None = None,
) -> bool:
    """Waits for one test program's build and runs it in `out`, printing its output; whether it built and passed. A
    whole-libqb program (`whole`) runs on a hidden desktop on Windows and must print its summary line. With
    `coverage`, the run's counts of libqb become one record."""
    problem = built.result()
    if problem:
        print(f"{name}: {problem}")
        return False
    env = None
    stem = name.rsplit("/", 1)[-1]
    if coverage:
        # %p: each process of the run writes a file of its own.
        env = {**os.environ, "LLVM_PROFILE_FILE": str(out.resolve() / f"{stem}-%p.profraw")}
    # In the suites VM, Mesa's software OpenGL beside the program, as the test runner puts it beside each of its
    # programs: Hyper-V's own OpenGL 1.1 cannot make a window ("Failed to initialize window").
    link_opengl(exe)
    proc = subprocess.Popen(
        run_command(exe, whole),
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        # UTF-8, not the locale's encoding: the utf8 test prints UTF-8, and under the suites VM's Python 3.12 the
        # locale's cp1252 failed on it, so the reader thread died and the run waited out its timeout.
        encoding="utf-8",
        errors="replace",
        cwd=out,
        env=env,
    )
    try:
        output, _ = proc.communicate(timeout=RUN_TIMEOUT)
    except subprocess.TimeoutExpired:
        stop_tree(proc)
        output = None
    if coverage:
        raws = sorted(out.glob(glob.escape(stem) + "-*.profraw"))
        append_record(coverage, stem, exe, raws, coverage.root if whole else REPO / "libqb")
    if output is None:
        print(f"{name}: the test ran more than {RUN_TIMEOUT} s, so it was stopped")
        return False
    print(output, end="")
    ends = EXIT_STATUS.get(stem) if whole else None
    if ends is not None:
        verdict = "as it must" if proc.returncode == ends else f"but it must be {ends}"
        print(f"{name}: exit status {proc.returncode}, {verdict}")
    elif proc.returncode != 0:
        print(f"{name}: exit status {proc.returncode}")
    elif not passed(proc.returncode, output, whole):
        print(f"{name}: exit status 0, but no line saying every check ran and passed")
    return passed(proc.returncode, output, whole, ends)


def main() -> int:
    """Builds and runs every test program; the exit status says whether all passed."""
    # A test's output is printed as read; a character the console's encoding lacks is escaped, not an error.
    sys.stdout.reconfigure(errors="backslashreplace")
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--qb64",
        default="target/release/qb64rust.exe",
        help="the compiler that names the toolchain and builds the whole-libqb tests",
    )
    parser.add_argument("--toolchain", type=Path, help="the C++ toolchain's folder (Windows)")
    parser.add_argument("--jobs", type=int, default=1, help="how many programs to build at a time")
    parser.add_argument(
        "--libqb-coverage",
        type=Path,
        metavar="FILE",
        help="build the tests to count the libqb code they run, and write one record per run to FILE",
    )
    args = parser.parse_args()
    # A test's output may hold characters the console's code page lacks: print them as `?`, not as a crash.
    sys.stdout.reconfigure(errors="replace")
    os.chdir(REPO)
    coverage = None
    try:
        cxx = compiler(Path(args.qb64), args.toolchain)
        if args.libqb_coverage:
            toolchain = args.toolchain or toolchain_of(Path(args.qb64))
            coverage = coverage_setup(toolchain, args.libqb_coverage)
            cxx += COVERAGE_FLAGS
    except Failed as e:
        print(f"unit_tests: {e}", file=sys.stderr)
        return 2
    suffix = ".exe" if os.name == "nt" else ""
    # The coverage builds have a folder of their own, so that the ordinary ones stay as they are.
    out = OUT / "coverage" if coverage else OUT
    out.mkdir(parents=True, exist_ok=True)
    failed = []
    whole_out = out / "whole"
    whole_out.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(max(1, args.jobs)) as pool:
        tests = []
        for name, sources in PROGRAMS.items():
            exe = out / (name + suffix)
            build = build_command(cxx, name, sources, exe)
            tests.append((name, pool.submit(build_program, build, BUILD_TIMEOUT), exe, out, False))
        for name in WHOLE_PROGRAMS:
            exe = whole_out / (name + suffix)
            build = whole_build_command(Path(args.qb64), name, exe, coverage is not None)
            built = pool.submit(build_program, build, WHOLE_BUILD_TIMEOUT)
            tests.append((f"whole/{name}", built, exe, whole_out, True))
        for name, built, exe, folder, whole in tests:
            if not run_built(name, built, exe, folder, whole, coverage):
                failed.append(name)
    total = len(PROGRAMS) + len(WHOLE_PROGRAMS)
    summary = f"libqb unit tests: {total - len(failed)} of {total} pass"
    print(summary + (f"; failed: {', '.join(failed)}" if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

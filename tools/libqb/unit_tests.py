"""Builds and runs libqb's C++ unit tests (tests/libqb/): each test program with the libqb sources it tests.

    python tools/libqb/unit_tests.py [--qb64 <exe>] [--toolchain <folder>]

On Windows the toolchain is the compiler's own (`qb64rust toolchain path`, or --toolchain); elsewhere g++ on PATH.
Each test program is built into target/libqb-tests/ and run there; its output is printed. Exit status 0 when every
test passes, 1 when one fails or does not build, 2 for an error (no toolchain).

The tests of single files are QB64pe's (its tests/c), taken when libqb became this project's code. QB64pe's http.cpp
is not taken: it downloads www.example.com and compares the page byte for byte, so it fails when the network or the
page does.

The tests in tests/libqb/whole/ link the whole libqb: each is a BASIC program whose DECLARE LIBRARY header holds the
tests, built by the compiler (--qb64) as any program is, and its exit code is the number of failed checks.
"""

import argparse
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
TESTS = Path("tests/libqb")
INCLUDE = Path("libqb/internal/c/libqb/include")
SRC = Path("libqb/internal/c/libqb/src")
OUT = Path("target/libqb-tests")
# Each test program: the libqb sources it is linked with, beside the harness test.cpp.
PROGRAMS = {
    "buffer": [SRC / "buffer.cpp"],
}
WHOLE = TESTS / "whole"
# The test programs that link the whole libqb (tests/libqb/whole/README.md). network and network_stub run the same
# tests with libqb's sockets and without them.
WHOLE_PROGRAMS = ["print_using", "x86_emulator", "network", "network_stub"]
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
# On Windows a whole-libqb program runs through this helper on a desktop that is never shown, as the runner runs
# programs, so that a message box libqb opens on an error does not appear on the user's desktop.
PRESS_ANY_KEY = Path("tools/legacy_tests/press_any_key.py")


class Failed(Exception):
    """An error that ends the run with status 2."""


def compiler(qb64: Path, toolchain: Path | None) -> list[str]:
    """The C++ compiler and the flags every test is built with, for this system."""
    if os.name != "nt":
        if not shutil.which("g++"):
            raise Failed("no g++ on PATH")
        return ["g++", "-std=gnu++20", "-pthread"]
    if toolchain is None:
        try:
            out = subprocess.run(
                [str(qb64), "toolchain", "path"], capture_output=True, text=True, timeout=60
            )
        except (OSError, subprocess.TimeoutExpired) as e:
            raise Failed(f"cannot run {qb64}: {e}") from e
        lines = out.stdout.splitlines()
        if out.returncode != 0 or not lines:
            raise Failed(f"{qb64} toolchain path: {out.stdout}{out.stderr}".strip())
        toolchain = Path(lines[0].strip())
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


def whole_build_command(qb64: Path, name: str, exe: Path) -> list[str]:
    """The command that builds whole-libqb test program `name` with the compiler, without a qb64rust.toml's
    settings."""
    return [str(qb64), "-x", (WHOLE / f"{name}.bas").as_posix(), "-o", str(exe), "--no-settings"]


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


def passed(returncode: int, output: str, whole: bool) -> bool:
    """Whether a test program's run passed: status 0, and for a whole-libqb program its line saying every check
    ran and passed."""
    return returncode == 0 and (not whole or ALL_PASSED.search(output) is not None)


def build_and_run(
    name: str, build: list[str], build_timeout: int, exe: Path, out: Path, whole: bool = False
) -> bool:
    """Builds one test program and runs it in `out`, printing its output; whether it built and passed. A
    whole-libqb program (`whole`) runs on a hidden desktop on Windows and must print its summary line."""
    try:
        built = subprocess.run(build, capture_output=True, text=True, timeout=build_timeout)
    except subprocess.TimeoutExpired:
        print(f"{name}: the build took more than {build_timeout} s")
        return False
    if built.returncode != 0:
        print(f"{name}: does not build\n{built.stdout}{built.stderr}")
        return False
    proc = subprocess.Popen(
        run_command(exe, whole),
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        cwd=out,
    )
    try:
        output, _ = proc.communicate(timeout=RUN_TIMEOUT)
    except subprocess.TimeoutExpired:
        stop_tree(proc)
        print(f"{name}: the test ran more than {RUN_TIMEOUT} s, so it was stopped")
        return False
    print(output, end="")
    if proc.returncode != 0:
        print(f"{name}: exit status {proc.returncode}")
    elif not passed(proc.returncode, output, whole):
        print(f"{name}: exit status 0, but no line saying every check ran and passed")
    return passed(proc.returncode, output, whole)


def main() -> int:
    """Builds and runs every test program; the exit status says whether all passed."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--qb64",
        default="target/release/qb64rust.exe",
        help="the compiler that names the toolchain and builds the whole-libqb tests",
    )
    parser.add_argument("--toolchain", type=Path, help="the C++ toolchain's folder (Windows)")
    args = parser.parse_args()
    os.chdir(REPO)
    try:
        cxx = compiler(Path(args.qb64), args.toolchain)
    except Failed as e:
        print(f"unit_tests: {e}", file=sys.stderr)
        return 2
    suffix = ".exe" if os.name == "nt" else ""
    OUT.mkdir(parents=True, exist_ok=True)
    failed = []
    for name, sources in PROGRAMS.items():
        exe = OUT / (name + suffix)
        if not build_and_run(name, build_command(cxx, name, sources, exe), BUILD_TIMEOUT, exe, OUT):
            failed.append(name)
    whole_out = OUT / "whole"
    whole_out.mkdir(parents=True, exist_ok=True)
    for name in WHOLE_PROGRAMS:
        exe = whole_out / (name + suffix)
        build = whole_build_command(Path(args.qb64), name, exe)
        if not build_and_run(
            f"whole/{name}", build, WHOLE_BUILD_TIMEOUT, exe, whole_out, whole=True
        ):
            failed.append(f"whole/{name}")
    total = len(PROGRAMS) + len(WHOLE_PROGRAMS)
    summary = f"libqb unit tests: {total - len(failed)} of {total} pass"
    print(summary + (f"; failed: {', '.join(failed)}" if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

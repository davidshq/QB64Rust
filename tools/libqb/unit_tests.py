"""Builds and runs libqb's C++ unit tests (tests/libqb/): each test program with the libqb sources it tests.

    python tools/libqb/unit_tests.py [--qb64 <exe>] [--toolchain <folder>]

On Windows the toolchain is the compiler's own (`qb64rust toolchain path`, or --toolchain); elsewhere g++ on PATH.
Each test program is built into target/libqb-tests/ and run there; its output is printed. Exit status 0 when every
test passes, 1 when one fails or does not build, 2 for an error (no toolchain).

The tests are QB64pe's (its tests/c), taken when libqb became this project's code. QB64pe's http.cpp is not taken:
it downloads www.example.com and compares the page byte for byte, so it fails when the network or the page does.
"""

import argparse
import os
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
# Seconds a build and a run of one test program may take before it counts as failed: a test that hangs must fail
# the step, not stall `check quick`. A build takes a few seconds and a run well under one.
BUILD_TIMEOUT = 120
RUN_TIMEOUT = 60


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


def main() -> int:
    """Builds and runs every test program; the exit status says whether all passed."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--qb64",
        default="target/release/qb64rust.exe",
        help="the compiler that names the toolchain",
    )
    parser.add_argument("--toolchain", type=Path, help="the C++ toolchain's folder (Windows)")
    args = parser.parse_args()
    os.chdir(REPO)
    try:
        cxx = compiler(Path(args.qb64), args.toolchain)
    except Failed as e:
        print(f"unit_tests: {e}", file=sys.stderr)
        return 2
    OUT.mkdir(parents=True, exist_ok=True)
    failed = []
    for name, sources in PROGRAMS.items():
        exe = OUT / (name + (".exe" if os.name == "nt" else ""))
        try:
            built = subprocess.run(
                build_command(cxx, name, sources, exe),
                capture_output=True,
                text=True,
                timeout=BUILD_TIMEOUT,
            )
        except subprocess.TimeoutExpired:
            print(f"{name}: the build took more than {BUILD_TIMEOUT} s")
            failed.append(name)
            continue
        if built.returncode != 0:
            print(f"{name}: does not build\n{built.stdout}{built.stderr}")
            failed.append(name)
            continue
        try:
            ran = subprocess.run(
                [str(exe.resolve())], capture_output=True, text=True, cwd=OUT, timeout=RUN_TIMEOUT
            )
        except subprocess.TimeoutExpired:
            print(f"{name}: the test ran more than {RUN_TIMEOUT} s, so it was stopped")
            failed.append(name)
            continue
        print(ran.stdout + ran.stderr, end="")
        if ran.returncode != 0:
            failed.append(name)
    summary = f"libqb unit tests: {len(PROGRAMS) - len(failed)} of {len(PROGRAMS)} pass"
    print(summary + (f"; failed: {', '.join(failed)}" if failed else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

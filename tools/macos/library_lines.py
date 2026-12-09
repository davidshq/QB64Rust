#!/usr/bin/env python3
"""Compares the library lines of the C++ that QB64pe and qb64rust write for the same programs (OpenSpec change
m8-macos, task 4.3).

The library lines are what a DECLARE LIBRARY block puts into the program's C++: the headers and prototypes in
regsf.txt, the declarations in global.txt, and the loading of a DYNAMIC library (dlopen, dlsym) or the pointers
of a CUSTOMTYPE block in maindata.txt. Each compiler is run with -z, which writes these files and stops before
the C++ compiler: QB64pe into its own internal/temp, qb64rust into the folder it prints on its last line.

A program that either compiler rejects is skipped, with the reason. For the others the lines are equal, equal
but for `extern "C"` (QB64pe adds it only in a build, after nm; the m7-linux design names the same on Linux),
or they differ, and the difference is printed.

It runs on the macOS runner (macos-suites.yml, mode library-lines), after verification/v37_lib/build_libs.py,
but works on any host with both compilers.

Usage: library_lines.py --qb64pe <qb64pe executable> --qb64rust <qb64rust executable> <file.bas>...
Exit status: 1 when a program's lines differ, else 0.
"""

import argparse
import difflib
import re
import shutil
import subprocess
import sys
from pathlib import Path

# The fragments that hold a library's lines (crates/codegen-cpp/src/library.rs).
FILES = ("regsf.txt", "global.txt", "maindata.txt")
# A line of global.txt or maindata.txt that a library block wrote.
LIBRARY = re.compile(
    r"^extern |DLLCALL_|CUSTOMCALL_|\bDLL_|dlopen|dlsym|dlerror|LoadLibrary|GetProcAddress|error\(2(59|60)\)|^#include"
)
# QB64pe's include of the file its build writes the `extern "C"` lines into.
EXTERNTYPE = re.compile(r'#include "externtype[0-9]+\.txt"')
# A prototype of the program's own SUB or FUNCTION in regsf.txt, which is not a library's.
OWN_PROC = re.compile(r"\b(SUB|FUNC)_[A-Z0-9_]")


def library_lines(temp: Path) -> list[str]:
    """The library lines of the fragments in `temp`, each prefixed by its file's name."""
    lines = []
    for name in FILES:
        path = temp / name
        if not path.is_file():
            continue
        in_extern_c = False
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            line = line.strip()
            if not line:
                continue
            # The lines of an `extern "C"{ ... }` block, its closing brace with them.
            if in_extern_c:
                lines.append(f"{name}: {line}")
                in_extern_c = line != "}"
            elif LIBRARY.search(line) or (name == "regsf.txt" and not OWN_PROC.search(line)):
                lines.append(f"{name}: {line}")
                in_extern_c = line.startswith('extern "C"{') and not line.endswith("}")
    return lines


def without_extern_c(lines: list[str]) -> list[str]:
    """The lines with `extern "C" ` taken off a prototype, and each `extern "C"{ ... }` block dropped whole: QB64pe
    writes that block of global.txt only in a build, from nm. So is its `#include "externtype<n>.txt"` line, the
    file its build fills with `extern "C"` after nm (run 47548404211: v37_x68, v37_x70)."""
    out = []
    in_block = False
    for line in lines:
        name, _, text = line.partition(": ")
        if in_block:
            in_block = text != "}"
            continue
        if text.startswith('extern "C"{'):
            in_block = not text.endswith("}")
            continue
        if EXTERNTYPE.fullmatch(text):
            continue
        out.append(name + ": " + text.replace('extern "C" ', ""))
    return out


def run(cmd: list[str], cwd: Path) -> subprocess.CompletedProcess:
    """Runs the command in `cwd` and captures its output, with a timeout of 300 seconds."""
    return subprocess.run(
        cmd, check=False, cwd=cwd, capture_output=True, text=True, errors="replace", timeout=300
    )


def main() -> int:
    """Compiles each program with both compilers using -z and compares their library lines; prints
    the differences and the counts."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--qb64pe", type=Path, required=True)
    ap.add_argument("--qb64rust", type=Path, required=True)
    ap.add_argument("programs", nargs="+", type=Path)
    args = ap.parse_args()
    qb_temp = args.qb64pe.resolve().parent / "internal" / "temp"
    counts = {"equal": 0, "extern-c": 0, "differ": 0, "skipped": 0}
    for bas in args.programs:
        bas = bas.resolve()
        # Each compiler from the program's folder, with its full path: QB64pe finds a library named "./name" beside
        # the source.
        shutil.rmtree(qb_temp, ignore_errors=True)
        qb_temp.mkdir(parents=True)
        old = run([str(args.qb64pe.resolve()), "-q", "-z", str(bas)], bas.parent)
        if old.returncode != 0:
            counts["skipped"] += 1
            print(f"SKIP {bas.name}: QB64pe rejects it (exit {old.returncode})")
            continue
        new = run([str(args.qb64rust.resolve()), "--no-settings", "-q", "-z", str(bas)], bas.parent)
        if new.returncode != 0:
            counts["skipped"] += 1
            print(f"SKIP {bas.name}: qb64rust rejects it (exit {new.returncode})")
            continue
        new_temp = Path(new.stdout.strip().splitlines()[-1])
        if not new_temp.is_absolute():
            new_temp = bas.parent / new_temp
        a, b = library_lines(qb_temp), library_lines(new_temp)
        # qb64rust's build folder, <name>.qb64rust beside the program (build.rs, build_dir); nothing else.
        if new_temp.parent.name.endswith(".qb64rust"):
            shutil.rmtree(new_temp.parent, ignore_errors=True)
        if not a and not b:
            counts["skipped"] += 1
            print(f"SKIP {bas.name}: no library lines")
        elif a == b:
            counts["equal"] += 1
            print(f"EQUAL {bas.name} ({len(a)} lines)")
        elif without_extern_c(a) == without_extern_c(b):
            counts["extern-c"] += 1
            print(f'EXTERN-C {bas.name}: equal but for extern "C"')
        else:
            counts["differ"] += 1
            print(f"DIFFER {bas.name}:")
            for line in difflib.unified_diff(a, b, "qb64pe", "qb64rust", lineterm="", n=1):
                print(f"    {line}")
    print(" ".join(f"{k}={v}" for k, v in counts.items()))
    return 1 if counts["differ"] else 0


if __name__ == "__main__":
    sys.exit(main())

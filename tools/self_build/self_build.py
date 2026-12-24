#!/usr/bin/env python3
"""The self-build check: qb64rust compiles QB64pe's own compiler, and the result has to work as the original does
(spec testing/self-build-check; README.md beside this file).

1. qb64rust builds the clone's source/qb64pe.bas to an executable.
2. That executable and the clone's own qb64pe.exe each translate source/qb64pe.bas to C++ (`-z`, nothing built).
3. Every file the two write in internal/temp has to be the same, byte for byte.

Each QB64pe runs in a copy of the clone of its own, in a scratch folder removed at the end, because QB64pe writes
beside itself. So the clone is only read, its lock (tools/legacy_tests/clone_lock.py) is not needed, and the
original translates while qb64rust builds.

Usage:
    python tools/self_build/self_build.py [--qb-root DIR] [--qb64rust EXE] [--keep]

Exit code: 0 when every file is the same, 1 otherwise; 2 when a compiler or the clone's source is missing.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]

sys.path.insert(0, str(REPO / "tools" / "legacy_tests"))
from compiler_copy import RELEASE, run_copy  # pylint: disable=wrong-import-position,import-error

SOURCE = "source/qb64pe.bas"
# What QB64pe reads when it translates a program. The rest of the clone (1.2 GB with its C++ toolchain) stays out.
FOLDERS = ("source", "internal/c", "internal/support")
# In those folders, what a translation does not read: the toolchain, and the objects that builds write in the clone.
LEFT_OUT = shutil.ignore_patterns("c_compiler", "*.o", "*.a", "*.exe")
# The C++ files the original writes for its own source: 2,069 on 2026-12-24. Far fewer means that a translation
# stopped early or wrote elsewhere, and two empty folders would compare equal.
LEAST_FILES = 1000
# Seconds a step may take: about ten times what the slowest took on 2026-12-24.
LIMIT = 400
# What separates folders in a path; C++ writes it twice in a string.
SEP = os.sep
# Differing files named in the report.
SHOWN = 10


class Failed(Exception):
    """A step that did not do its work; the text says which and why."""


def make_tree(clone: Path, tree: Path) -> None:
    """Copies what QB64pe needs to translate a program from the clone to `tree`, with an empty internal/temp."""
    for folder in FOLDERS:
        shutil.copytree(clone / folder, tree / folder, ignore=LEFT_OUT)
    (tree / "internal" / "temp").mkdir()


def run(what: str, command: list[str], cwd: Path) -> float:
    """Runs a command to its end and returns its seconds. A failure or a timeout raises `Failed` with the last
    lines it wrote."""
    started = time.monotonic()
    try:
        r = subprocess.run(
            command,
            cwd=cwd,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            errors="replace",
            timeout=LIMIT,
            check=False,
        )
    except subprocess.TimeoutExpired:
        raise Failed(f"{what}: not done after {LIMIT} s") from None
    if r.returncode != 0:
        lines = [ln for ln in (r.stdout + r.stderr).splitlines() if ln.strip()]
        errors = [ln for ln in lines if "error" in ln.lower()]
        shown = "\n    ".join((errors or lines)[-SHOWN:]) or "no output"
        raise Failed(f"{what}: exit code {r.returncode}\n    {shown}")
    return time.monotonic() - started


def build_command(qb64rust: Path, exe: Path) -> list[str]:
    """The command that builds QB64pe to `exe`, run in the clone. As the suites' runner builds a program: the
    settings of no user or project, and no fix that changes behavior."""
    options = ["-x", "--edition", "qb64pe", "--fixes", "off", "--no-settings"]
    return [str(qb64rust), *options, SOURCE, "-o", str(exe)]


def translate(what: str, tree: Path) -> float:
    """Has the QB64pe in `tree` translate its own source; returns the seconds."""
    return run(what, [str(tree / "qb64pe.exe"), "-z", "-q", "-m", SOURCE], tree)


def written(tree: Path) -> dict[str, bytes]:
    """The C++ files a translation left in the tree's internal/temp, by name. The tree's own path reads as
    `<tree>`, in a C string (log statements) and plain (the lists of included files): it is the one text that
    differs by where a copy lies."""
    plain = str(tree).encode()
    in_c = str(tree).replace(SEP, SEP * 2).encode()
    files = list((tree / "internal" / "temp").glob("*.txt"))

    def read(path: Path) -> bytes:
        """One file's bytes, without the tree's path."""
        return path.read_bytes().replace(in_c, b"<tree>").replace(plain, b"<tree>")

    # Several at a time: one after the other, the 2,069 new files of a side took about 11 s to read.
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        return dict(zip((p.name for p in files), pool.map(read, files)))


def first_difference(old: bytes, new: bytes) -> str:
    """The first line where two files differ, with both texts."""
    a, b = old.splitlines(), new.splitlines()
    n = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))

    def line(lines: list[bytes]) -> str:
        """Line `n` as text, cut to a readable length."""
        return lines[n].decode("latin-1")[:200] if n < len(lines) else "<end of file>"

    return f"line {n + 1}\n        original: {line(a)}\n        ours:     {line(b)}"


def differences(old: dict[str, bytes], new: dict[str, bytes]) -> list[str]:
    """One text per file that is missing on a side or not the same on both; empty when all are the same."""
    out = []
    for name in sorted(old.keys() | new.keys()):
        if name not in new:
            out.append(f"{name}: only the original writes it")
        elif name not in old:
            out.append(f"{name}: only ours writes it")
        elif old[name] != new[name]:
            out.append(f"{name}: {first_difference(old[name], new[name])}")
    return out


def verdict(old: dict[str, bytes], new: dict[str, bytes]) -> tuple[bool, str]:
    """Whether the two translations are the same and whole, and the report's text."""
    if len(old) < LEAST_FILES:
        return (
            False,
            f"the original wrote {len(old)} files, fewer than {LEAST_FILES}: not a whole translation",
        )
    found = differences(old, new)
    if not found:
        return True, f"{len(old)} files of C++, all the same"
    more = [f"... and {len(found) - SHOWN} more"] if len(found) > SHOWN else []
    text = "\n    ".join([*found[:SHOWN], *more])
    return False, f"{len(found)} of {len(old.keys() | new.keys())} files differ\n    {text}"


def check(clone: Path, qb64rust: Path, work: Path) -> tuple[bool, str]:
    """The whole check in the scratch folder `work`: its verdict and the report's text."""
    old, new = work / "old", work / "new"
    exe = work / "ours.exe"

    def original() -> tuple[float, dict[str, bytes]]:
        """The original's side: its copy, then its translation. The seconds that took, and its files."""
        make_tree(clone, old)
        shutil.copy2(clone / "qb64pe.exe", old / "qb64pe.exe")
        seconds = translate("the original translating its source", old)
        return seconds, written(old)

    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        theirs = pool.submit(original)
        copied = pool.submit(make_tree, clone, new)
        built = run("qb64rust building QB64pe", build_command(qb64rust, exe), clone)
        print(f"qb64rust built QB64pe in {built:.0f} s", flush=True)
        copied.result()
        shutil.copy2(exe, new / "qb64pe.exe")
        ours = translate("our build of QB64pe translating its source", new)
        print(f"our build translated QB64pe in {ours:.0f} s", flush=True)
        seconds, files = theirs.result()
        print(f"the original translated QB64pe in {seconds:.0f} s", flush=True)
    return verdict(files, written(new))


def main(argv: list[str] | None = None) -> int:
    """Runs the check and prints its report; see the module's text for the exit codes."""
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    ap.add_argument("--qb-root", type=Path, default=REPO.parent / "QB64pe", help="the QB64pe clone")
    ap.add_argument("--qb64rust", type=Path, default=RELEASE)
    ap.add_argument("--keep", action="store_true", help="keep the scratch folder, and print it")
    args = ap.parse_args(argv)
    clone = args.qb_root.resolve()
    needed = {
        "qb64rust": args.qb64rust,
        "qb64pe.exe": clone / "qb64pe.exe",
        SOURCE: clone / SOURCE,
    }
    for name, path in needed.items():
        if not path.is_file():
            print(f"self-build check: {name} not found", file=sys.stderr)
            return 2
    qb64rust, digest = run_copy(args.qb64rust.resolve())
    print(f"[compiler] qb64rust sha256 {digest}", flush=True)
    work = Path(tempfile.mkdtemp(prefix="qb64rust-self-build-")).resolve()
    try:
        same, text = check(clone, qb64rust, work)
    except Failed as e:
        same, text = False, str(e)
    finally:
        if args.keep:
            print(f"kept: {work}")
        else:
            shutil.rmtree(work, ignore_errors=True)
    # No local path in a report (AGENTS.md, human rule 2).
    print(f"{'ok' if same else 'FAIL'}: {text.replace(str(work) + os.sep, '')}")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""The IDE check: QB64pe's IDE, built by qb64rust, driven by keys and mouse in the test VM (spec
testing/self-build-check; README.md beside this file).

1. qb64rust builds the clone's source/qb64pe.bas, which is the IDE too. Meanwhile the clone's tree is packed.
2. tools/winvm/run.ps1 runs ide_inside.ps1 on the desktop of the VM `qb64rust-desktop`. It drives the IDE and holds
   each step's window to the picture recorded from the original qb64pe.exe (ide_shots/).
3. The text it copied and saved, and the output of the program F5 ran, are compared here.

The clone is only read. The run's folder, target/self-build-ide/run, keeps the results of the last run.

Usage:
    python tools/self_build/ide.py [--qb-root DIR] [--qb64rust EXE]
    python tools/self_build/ide.py --record     # drive the original, and write its pictures to ide_shots/

Exit code: 0 when every step passed, 1 otherwise; 2 when the VM cannot be used, or a compiler or the clone is missing.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import os
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]

sys.path[:0] = [str(HERE), str(REPO / "tools" / "sandbox"), str(REPO / "tools" / "legacy_tests")]
import run as vm  # pylint: disable=wrong-import-position
import self_build  # pylint: disable=wrong-import-position
from compiler_copy import RELEASE, run_copy  # pylint: disable=wrong-import-position,import-error

RUN = REPO / "target" / "self-build-ide" / "run"
SHOTS = HERE / "ide_shots"
INSIDE = HERE / "ide_inside.ps1"
# Windows' own tar, which knows zstd; the PATH's may be Git's, which does not.
TAR = Path(os.environ.get("SystemRoot", r"C:\Windows")) / "System32" / "tar.exe"
# What the IDE needs to build a program: libqb's objects come along, so that F5 does not build libqb.
PACKED = ("Makefile", "internal", "source", "licenses")
# The rest of the clone's `internal`: earlier translations, and the toolchain's parts for other processors, its
# debugger and its editor tools. They are half of what the VM would unpack.
NOT_PACKED = (
    "internal/temp*/*",
    "internal/c/c_compiler/python",
    "internal/c/c_compiler/aarch64-w64-mingw32",
    "internal/c/c_compiler/armv7-w64-mingw32",
    "internal/c/c_compiler/i686-w64-mingw32",
    "internal/c/c_compiler/bin/liblldb.dll",
    "internal/c/c_compiler/bin/clangd.exe",
    "internal/c/c_compiler/bin/clang-tidy.exe",
)
# The program as it is typed, and as the IDE lays it out.
TYPED = (
    'open "result.txt" for output as #1',
    "for i = 1 to 3",
    'print #1, "line"; i * 2',
    "next",
    "close #1",
    'print "hello from the IDE"',
)
PROGRAM = (
    'Open "result.txt" For Output As #1',
    "For i = 1 To 3",
    '    Print #1, "line"; i * 2',
    "Next",
    "Close #1",
    'Print "hello from the IDE"',
)
# The texts the VM's run leaves, by file: the clipboard, the saved source, and what the program wrote.
TEXTS = {
    "copied.txt": PROGRAM,
    "saved.bas": PROGRAM,
    "result.txt": ("line 2", "line 4", "line 6"),
}
# The step a run ends with. Without it the run stopped early, whatever its log says before.
LAST = "exit"
# Seconds the run may take in the VM, its start not counted: unpacking (89 s on a loaded host, 2026-12-24), the steps
# (about 90 s) and the driver's own limit of 150 s for the build that F5 starts, with room to spare.
LIMIT = 420


def pack(clone: Path, archive: Path) -> None:
    """Packs what the IDE needs of the clone."""
    leave = [arg for name in NOT_PACKED for arg in ("--exclude", name)]
    command = [str(TAR), "--zstd", "-cf", str(archive), *leave, *PACKED]
    self_build.run("packing the clone", command, clone)


def prepare(run: Path, shots: Path | None) -> Path:
    """Writes the run's folder but for the tree and the IDE, as tools/winvm/run.ps1 copies it in; returns its bin/.
    `shots` holds the pictures to compare with; None for a recording."""
    if run.exists():
        shutil.rmtree(run)
    binaries = run / "bin"
    binaries.mkdir(parents=True)
    (run / "results").mkdir()
    (run / "answers").mkdir()
    shutil.copy2(INSIDE, run / "inside.ps1")
    # The desktop family's files, which run.ps1 copies in every run; ide_inside.ps1 reads none of them.
    for name in ("list.txt", "timeout.txt", "answer.ps1"):
        (run / name).write_text("", encoding="ascii")
    (binaries / "typed.txt").write_text("\n".join(TYPED) + "\n", encoding="ascii")
    if shots is not None:
        shutil.copytree(shots, binaries / "shots")
    return binaries


def lines_of(path: Path) -> tuple[str, ...]:
    """A text file's lines without blanks at their ends and without empty lines at the end."""
    lines = [ln.rstrip() for ln in path.read_text(encoding="latin-1").splitlines()]
    while lines and not lines[-1]:
        lines.pop()
    return tuple(lines)


def judge(results: Path, pictures: set[str]) -> list[str]:
    """What is wrong with a run, one text each; empty when it passed. `pictures` are the steps that have a recorded
    picture, each of which the run must have passed."""
    log = results / "log.txt"
    if not log.is_file():
        return ["the VM's run left no log"]
    lines = log.read_text(encoding="latin-1").splitlines()
    wrong = [ln.removeprefix("FAIL ") for ln in lines if not ln.startswith("ok ")]
    passed = {ln.split()[1] for ln in lines if ln.startswith("ok ")}
    if not wrong:
        wrong = [f"{name}: the step did not run" for name in sorted((pictures | {LAST}) - passed)]
    for name, want in TEXTS.items():
        path = results / name
        if not path.is_file():
            # A run that stopped before it is reported by its failed step.
            if not wrong:
                wrong.append(f"{name}: not written")
        elif (got := lines_of(path)) != want:
            wrong.append(f"{name}: {' | '.join(got)!r}, not {' | '.join(want)!r}")
    return wrong


def record(results: Path, shots: Path) -> int:
    """Replaces the recorded pictures by a run's; returns their number."""
    found = sorted(p for p in results.glob("*.png") if p.stem != "failed")
    if shots.exists():
        shutil.rmtree(shots)
    shots.mkdir()
    for picture in found:
        shutil.copy2(picture, shots / picture.name)
    return len(found)


def drive(clone: Path, qb64rust: Path | None) -> int:
    """One run in the VM, of the IDE that `qb64rust` builds, or of the original when it is None. run.ps1's exit."""
    binaries = prepare(RUN, None if qb64rust is None else SHOTS)
    ide = binaries / "ide.exe"
    with concurrent.futures.ThreadPoolExecutor(max_workers=1) as pool:
        packed = pool.submit(pack, clone, binaries / "tree.tar.zst")
        if qb64rust is None:
            shutil.copy2(clone / "qb64pe.exe", ide)
        else:
            command = self_build.build_command(qb64rust, ide)
            seconds = self_build.run("qb64rust building QB64pe", command, clone)
            print(f"qb64rust built QB64pe in {seconds:.0f} s", flush=True)
        packed.result()
    code = vm.vm_run(RUN, LIMIT)
    # 100 MB that only the VM reads.
    (binaries / "tree.tar.zst").unlink()
    return code


def main(argv: list[str] | None = None) -> int:
    """Runs the check or the recording and prints its report; see the module's text for the exit codes."""
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    ap.add_argument("--qb-root", type=Path, default=REPO.parent / "QB64pe", help="the QB64pe clone")
    ap.add_argument("--qb64rust", type=Path, default=RELEASE)
    ap.add_argument("--record", action="store_true", help="write the original's pictures")
    args = ap.parse_args(argv)
    clone = args.qb_root.resolve()
    needed = {
        "qb64pe.exe": clone / "qb64pe.exe",
        self_build.SOURCE: clone / self_build.SOURCE,
    }
    if not args.record:
        needed["qb64rust"] = args.qb64rust
    for name, path in needed.items():
        if not path.is_file():
            print(f"IDE check: {name} not found", file=sys.stderr)
            return 2
    if vm.vm_check() != vm.VM_DONE:
        return 2
    qb64rust = None
    if not args.record:
        qb64rust, digest = run_copy(args.qb64rust.resolve())
        print(f"[compiler] qb64rust sha256 {digest}", flush=True)
    results = RUN / "results" / "ide"
    try:
        if drive(clone, qb64rust) == vm.VM_REFUSED:
            return 2
        wrong = judge(results, set() if args.record else {p.stem for p in SHOTS.glob("*.png")})
    except self_build.Failed as e:
        wrong = [str(e)]
    if wrong:
        print("FAIL: " + "\n    ".join(wrong))
        if any(results.glob("*.png")):
            print(f"the window's pictures: {results.relative_to(REPO).as_posix()}")
        return 1
    if args.record:
        print(f"ok: {record(results, SHOTS)} pictures recorded in tools/self_build/{SHOTS.name}")
    else:
        log = (results / "log.txt").read_text(encoding="latin-1")
        print(f"ok: {len(log.splitlines())} steps of the IDE as recorded")
    return 0


if __name__ == "__main__":
    sys.exit(main())

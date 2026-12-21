"""Whether libqb reads a local variable before setting it (OpenSpec change libqb-static-locals, design D4).

    python tools/libqb/uninitialized.py [--qb64 <exe>] [--toolchain <folder>]

Compiles each of libqb's own sources, `libqb.cpp` and the files of `libqb/internal/c/libqb/src/`, with
`-fsyntax-only` and every warning off except clang's three for a variable that may be read before it is set
(WARNINGS), which are errors. Each unit's command is the one `make -n -B` gives for it (tools/libqb/same.py), with
every feature on and with every one off, so that each object of a pair (`network.cpp` and its stub) is compiled
with its own defines. Only the warning flags are added; the build's own flags are not changed, so the check changes
no object and no pass key.

Prints "clean", or each warning with its file and line. Exit status 0 when clean, 1 when a warning is found, 2 for
an error (no toolchain, a unit that does not compile). The `check` step `libqb-uninitialized` runs it. Windows
only: the warnings are clang's, and GCC's `-Wmaybe-uninitialized` depends on its optimizer (design D4).
"""

import argparse
import concurrent.futures
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import same  # pylint: disable=wrong-import-position,import-error

REPO = Path(__file__).resolve().parents[2]
WORK = REPO / "target" / "libqb-uninitialized"
WARNINGS = ["-Wuninitialized", "-Wsometimes-uninitialized", "-Wconditional-uninitialized"]
# The build's flags that would hide or change warnings: every one is dropped, then WARNINGS are added as errors.
DROPPED = re.compile(r"^-(w|W.*)$")
OWN = re.compile(r"^internal/c/(libqb\.cpp|libqb/src/[^/]+\.cpp)$")
WARNING_LINE = re.compile(
    r"^(.*?):(\d+):(\d+): (?:error|warning): (.*) \[(?:-Werror,)?-W([\w-]*uninitialized)\]$"
)


def check_command(cmd: list[str]) -> list[str]:
    """A unit's build command turned into the check's: no output, every warning off but WARNINGS, as errors."""
    return [
        *(w for w in cmd if not DROPPED.match(w)),
        "-fsyntax-only",
        "-Wno-everything",
        *(f"-Werror={w.removeprefix('-W')}" for w in WARNINGS),
    ]


def units(tree: Path, make: list[str], work: Path) -> dict[tuple[str, str], list[str]]:
    """The check's command of each of libqb's own units, by (unit, label of the feature set). A unit whose command
    is the same with every feature on and off is checked once."""
    build = empty_program(work / "program")
    found: dict[tuple[str, str], list[str]] = {}
    seen: set[tuple[str, ...]] = set()
    for label, features in (("features on", same.FEATURES), ("features off", [])):
        for unit, cmd in sorted(same.commands(make, tree, build, features, work).items()):
            if not OWN.match(unit) or tuple(cmd) in seen:
                continue
            seen.add(tuple(cmd))
            found[(unit, label)] = check_command(cmd)
    return found


def empty_program(dest: Path) -> Path:
    """A build folder that `make -n` accepts for the program's `qbx.cpp`: an empty one, and an empty `temp`. The
    check compiles none of it."""
    (dest / "c").mkdir(parents=True, exist_ok=True)
    (dest / "temp").mkdir(parents=True, exist_ok=True)
    (dest / "c" / "qbx.cpp").touch()
    return dest


def warnings_of(stderr: str, tree: Path) -> list[str]:
    """The warning lines of clang's output, each as `<file relative to libqb>:<line>: <message>`."""
    found = []
    for line in stderr.splitlines():
        if m := WARNING_LINE.match(line.strip()):
            path = Path(m.group(1))
            try:
                name = (
                    (path if path.is_absolute() else tree / path)
                    .resolve()
                    .relative_to(tree.resolve())
                )
                shown = name.as_posix()
            except ValueError:
                shown = path.as_posix()
            found.append(f"{shown}:{m.group(2)}: {m.group(4)} [-W{m.group(5)}]")
    return found


def check_unit(cmd: list[str], tree: Path) -> tuple[int, str]:
    """Runs one unit's check: its return code and clang's output."""
    run = subprocess.run(cmd, cwd=tree, capture_output=True, text=True)
    return run.returncode, run.stderr


def check(tree: Path, make: list[str], work: Path) -> list[str]:
    """The warnings of every unit, sorted and without repeats; raises Failed when a unit fails for another
    reason."""
    todo = units(tree, make, work)
    if not todo:
        raise same.Failed(f"make -n in {tree} named none of libqb's own units")
    found: set[str] = set()
    with concurrent.futures.ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        results = {key: pool.submit(check_unit, cmd, tree) for key, cmd in todo.items()}
        for (unit, label), future in results.items():
            code, stderr = future.result()
            these = warnings_of(stderr, tree)
            if code != 0 and not these:
                raise same.Failed(f"{unit} ({label}) does not compile:\n{stderr.strip()}")
            found.update(these)
    return sorted(found)


def main(argv: list[str] | None = None) -> int:
    """Runs the check on the working tree's libqb; see the module's docstring."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--qb64", type=Path, default=REPO / "target" / "release" / "qb64rust.exe")
    parser.add_argument("--toolchain", type=Path, help="the C++ toolchain's folder")
    args = parser.parse_args(argv)
    if os.name != "nt":
        print("uninitialized.py: Windows only (clang's warnings; design D4)", file=sys.stderr)
        return 2
    try:
        folder = args.toolchain or same.toolchain_folder(args.qb64)
        WORK.mkdir(parents=True, exist_ok=True)
        found = check(REPO / "libqb", same.make_args(folder), WORK)
    except same.Failed as e:
        print(f"uninitialized.py: {e}", file=sys.stderr)
        return 2
    if not found:
        print("clean")
        return 0
    for line in found:
        print(line)
    print(f"{len(found)} reads of a variable that may not be set")
    return 1


if __name__ == "__main__":
    sys.exit(main())

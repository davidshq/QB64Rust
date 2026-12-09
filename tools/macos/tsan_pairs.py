#!/usr/bin/env python3
"""Groups the ThreadSanitizer reports of a `tsan` run of macos-suites.yml (OpenSpec change m8-macos, task 6.5).

A tsan run builds libqb and each program with -fsanitize=thread and writes each program's reports to a file of its
own (TSAN_OPTIONS log_path), in the artifact's tsan/ folder. One race shows in many programs, so this prints each
distinct data race once: the two places that touch the memory (each access's first frame), the variable (a global's
name, or "heap"), how many reports name it and in how many programs. Thread leaks are counted apart: libqb's
threads are not joined when a program ends.

Usage: tsan_pairs.py <tsan folder>
"""

import collections
import re
import sys
from pathlib import Path

FRAME = re.compile(r"#0 (.+?) (<null>|\S+:\d+)")
LOCATION = re.compile(r"Location is (global '([^']+)'|heap block)")
PROGRAM = re.compile(r"\(([^:() ]+):arm64\+")


def main() -> int:
    """Prints each distinct data race of the tsan folder once, with how many reports and programs
    name it, and the count of thread leaks."""
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    reports = collections.Counter()
    programs = collections.defaultdict(set)
    leaks = 0
    for path in sorted(Path(sys.argv[1]).iterdir()):
        for block in path.read_text(errors="replace").split("==================\n"):
            if "WARNING: ThreadSanitizer: thread leak" in block:
                leaks += 1
            if "WARNING: ThreadSanitizer: data race" not in block:
                continue
            # The first frame of each of the two accesses, in a fixed order.
            frames = tuple(sorted([m.group(1) for m in FRAME.finditer(block)][:2]))
            loc = LOCATION.search(block)
            var = (loc.group(2) or "heap") if loc else "?"
            key = (var, " | ".join(frames))
            reports[key] += 1
            prog = PROGRAM.search(block)
            programs[key].add(prog.group(1) if prog else "?")
    print(f"{'reports':>7} {'programs':>8}  {'variable':32} accesses")
    for (var, frames), n in reports.most_common():
        print(f"{n:7} {len(programs[(var, frames)]):8}  {var:32} {frames}")
    print(
        f"{len(reports)} distinct data races in {sum(reports.values())} reports; {leaks} thread leaks"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

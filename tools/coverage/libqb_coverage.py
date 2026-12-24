"""The report of libqb's coverage: which of libqb's own lines, branches and functions the test runs ran.

    python tools/coverage/libqb_coverage.py <records>... [--out <folder>] [--summary <file>] [--failed <suite>]...
        [--qb64 <exe>]
    python tools/coverage/libqb_coverage.py --run [--list <file>] [--qb64 <exe>]
    python tools/coverage/libqb_coverage.py --unit [--qb64 <exe>]

With --run (the `check` steps libqb-coverage and libqb-coverage-rerun), it first runs the corpus, compile
(upstream) and verification suites whole with --libqb-coverage, one after another, into
target/coverage/libqb/records/<suite>.txt, then reports on them and writes the summary tests/libqb/coverage.md.
With --list, only the programs the file names, one per line as `<suite> <program>` (the program as the runner's
--list takes it), and no summary; a list with no program runs nothing. The exit status is then 1 when a suite's
run failed, also when the report and the summary were written; the summary names the suites that failed, since
their counts may be partial. --failed names them when the summary is written again from the records.

With --unit (the `check` step libqb-unit-coverage), it runs libqb's unit tests instead (tools/libqb/unit_tests.py
--libqb-coverage) into target/coverage/libqb-unit/, and writes the summary tests/libqb/unit-coverage.md: one row
for each libqb file that a test program is written for, with what those programs run of it. The suites' counts
are not in it. The exit status is 1 when a test failed, or when a file of the table has no line counts.

Merges the records the test runner wrote with --libqb-coverage (tools/coverage/libqb_lcov.py; OpenSpec change
libqb-coverage, design D4). A line, branch or function counts as run when any record has it run; what a file
counts is what any of libqb's variants counts. Third-party code is left out (libqb_lcov.THIRD_PARTY).

Writes the per-file report to <folder>/report.txt (default target/coverage/libqb): each file's totals, the
functions no run reached, demangled with the toolchain's llvm-cxxfilt when it is found, and the lines not run, as
ranges. With --summary, writes the summary to commit (tests/libqb/coverage.md): the commit, the runs, and one row
per file. Exit status 0, or 1 when a record cannot be read. How much ran never fails it.
"""

import argparse
import os
import subprocess
import sys
from pathlib import Path

import libqb_lcov as lc

sys.path.append(str(Path(__file__).resolve().parents[1] / "libqb"))
import unit_tests  # pylint: disable=wrong-import-position,import-error

REPO = Path(__file__).resolve().parents[2]
OUT = REPO / "target" / "coverage" / "libqb"
# The unit tests' report and records, apart from the suites'.
UNIT_OUT = REPO / "target" / "coverage" / "libqb-unit"
UNIT_SUMMARY = REPO / "tests" / "libqb" / "unit-coverage.md"
UNIT_TESTS = REPO / "tools" / "libqb" / "unit_tests.py"
RELEASE = REPO / "target" / "release" / ("qb64rust.exe" if sys.platform == "win32" else "qb64rust")
RUNNER = REPO / "tools" / "legacy_tests" / "run_legacy_tests.py"
SUMMARY = REPO / "tests" / "libqb" / "coverage.md"
# The runner's suites, as a merge runs them whole (tools/check/steps.py, WHOLE): compile is the upstream suite.
SUITES = ("corpus", "compile", "verification")
# The coverage builds' own cache: their keys differ from ordinary builds', and the merge's cache keeps its room.
BUILD_CACHE = REPO / "target" / "build-cache-libqb-coverage"


def ranges(numbers) -> str:
    """Line numbers as ranges: `3-5, 9`."""
    out: list[str] = []
    run: list[int] = []
    for n in sorted(numbers):
        if run and n == run[-1] + 1:
            run.append(n)
            continue
        if run:
            out.append(f"{run[0]}-{run[-1]}" if len(run) > 1 else str(run[0]))
        run = [n]
    if run:
        out.append(f"{run[0]}-{run[-1]}" if len(run) > 1 else str(run[0]))
    return ", ".join(out)


def share(run: int, counted: int) -> str:
    """`run / counted (percent)`, or a dash when nothing is counted."""
    if not counted:
        return "-"
    return f"{run} / {counted} ({100 * run / counted:.1f}%)"


def own_files(merged: lc.Merged) -> dict[str, lc.FileCounts]:
    """The merged files that are libqb's own code, by path."""
    return {rel: f for rel, f in merged.files.items() if lc.is_own(rel)}


def demangler(qb64: Path):
    """A function that demangles names with the toolchain's llvm-cxxfilt, or leaves them as they are."""
    try:
        found = subprocess.run(
            [str(qb64), "toolchain", "path"], capture_output=True, text=True, timeout=60
        )
        tool = Path(found.stdout.splitlines()[0].strip()) / "bin" / "llvm-cxxfilt.exe"
    except (OSError, IndexError, subprocess.TimeoutExpired):
        return lambda names: names
    if found.returncode != 0 or not tool.is_file():
        return lambda names: names

    def demangle(names: list[str]) -> list[str]:
        """The names demangled, in order."""
        out = subprocess.run(
            [str(tool)], input="\n".join(names) + "\n", capture_output=True, text=True
        )
        lines = out.stdout.splitlines()
        return lines if out.returncode == 0 and len(lines) == len(names) else names

    return demangle


def report(merged: lc.Merged, demangle=lambda names: names) -> str:
    """The per-file report: totals, functions not run, lines not run."""
    files = own_files(merged)
    out = [f"libqb coverage: {merged.runs} runs, {len(merged.without_counts)} without counts", ""]
    for program, why in merged.without_counts:
        out.append(f"no counts: {program} ({why})")
    if merged.without_counts:
        out.append("")
    for rel in sorted(files):
        f = files[rel]
        out.append(rel)
        out.append(f"  lines {share(len(f.lines_run & f.lines), len(f.lines))}")
        out.append(f"  branches {share(len(f.branches_run & f.branches), len(f.branches))}")
        names = {name for _, name in f.functions}
        out.append(f"  functions {share(len(f.functions_run & names), len(names))}")
        unrun = sorted((n, name) for n, name in f.functions if name not in f.functions_run)
        if unrun:
            shown = demangle([name for _, name in unrun])
            out.append("  functions not run:")
            out.extend(f"    {n}: {name}" for (n, _), name in zip(unrun, shown, strict=True))
        missed = f.lines - f.lines_run
        if missed:
            out.append(f"  lines not run: {ranges(missed)}")
        out.append("")
    return "\n".join(out)


def row(name: str, f: lc.FileCounts) -> tuple[str, tuple[int, ...]]:
    """A summary's row for one file, starting with `name`, and its six counts: run and counted lines, branches
    and functions."""
    names = {fn for _, fn in f.functions}
    counts = (
        len(f.lines_run & f.lines),
        len(f.lines),
        len(f.branches_run & f.branches),
        len(f.branches),
        len(f.functions_run & names),
        len(names),
    )
    text = (
        f"| {name} | {share(counts[0], counts[1])} | {share(counts[2], counts[3])} "
        f"| {share(counts[4], counts[5])} |"
    )
    return text, counts


def unit_summary(
    merged: lc.Merged,
    commit: str,
    tested: dict[str, list[str]],
    network: bool,
    failed: bool = False,
) -> str:
    """The summary of the unit tests' coverage to commit: one row for each libqb file in `tested`, with the test
    programs written for it. `network` says whether the network tests' loopback checks ran."""
    loopback = (
        "The network tests' loopback checks ran."
        if network
        else "The network tests' loopback checks did not run: they run only in the suites VM."
    )
    out = [
        "# libqb's coverage by its unit tests",
        "",
        "Written by `tools\\coverage\\libqb_coverage.py --unit` from the `check` step `libqb-unit-coverage`: which",
        "lines, branches and functions of each libqb file its unit tests run on Windows (`tests\\libqb\\README.md`).",
        "Only the files a test program is written for have a row. What the suites run is in `coverage.md`. Do not",
        "edit by hand.",
        "",
        f"Commit `{commit}`; {merged.runs} test programs, {len(merged.without_counts)} of them without counts.",
        loopback,
        "",
        *(["**A test failed, so the counts may be partial.**", ""] if failed else []),
        "| File | Test programs | Lines | Branches | Functions |",
        "|---|---|---|---|---|",
    ]
    for rel in sorted(tested):
        programs = ", ".join(f"`{p}`" for p in tested[rel])
        out.append(row(f"`{rel}` | {programs}", merged.files.get(rel, lc.FileCounts()))[0])
    return "\n".join(out) + "\n"


# Compiled from a copy in the program's own build folder, which is not counted as libqb's.
NEVER_COUNTED = "internal/c/qbx.cpp"


def uncounted(merged: lc.Merged, tested: dict[str, list[str]]) -> list[str]:
    """The files of `tested`, but NEVER_COUNTED, that no record has a line count for. A test program links the
    file it is written for, so the build lost its counts, as when the linker leaves out clang's coverage
    records."""
    counted = {rel for rel, f in merged.files.items() if f.lines}
    return sorted(set(tested) - counted - {NEVER_COUNTED})


def summary(merged: lc.Merged, commit: str, failed: tuple[str, ...] = ()) -> str:
    """The summary to commit: the commit, the runs, the suites whose run failed, one row per file and the totals."""
    files = own_files(merged)
    # A suite that failed may have stopped short, so its counts may be partial: the summary says so.
    failed_line = (
        [
            f"**The run of these suites failed, so their counts may be partial: {', '.join(failed)}.**",
            "",
        ]
        if failed
        else []
    )
    out = [
        "# libqb's coverage",
        "",
        "Written by `tools\\coverage\\libqb_coverage.py` from the `check` step `libqb-coverage` (OpenSpec change",
        "`libqb-coverage`): which of libqb's own lines, branches and functions the corpus, verification and",
        "upstream suites run on Windows. Third-party code is left out. Do not edit by hand.",
        "",
        f"Commit `{commit}`; {merged.runs} runs, {len(merged.without_counts)} of them without counts.",
        "",
        *failed_line,
        "| File | Lines | Branches | Functions |",
        "|---|---|---|---|",
    ]
    totals = [0, 0, 0, 0, 0, 0]
    for rel in sorted(files):
        text, counts = row(f"`{rel}`", files[rel])
        totals = [t + c for t, c in zip(totals, counts, strict=True)]
        out.append(text)
    out.append(
        f"| all | {share(totals[0], totals[1])} | {share(totals[2], totals[3])} | {share(totals[4], totals[5])} |"
    )
    return "\n".join(out) + "\n"


def commit_of() -> str:
    """The checkout's commit, with `+ changes` when its tracked files differ from it. In the suites VM, whose copy
    of the tree has no .git, `check` gives it as QB64RUST_TREE_COMMIT."""
    if os.environ.get("QB64RUST_TREE_COMMIT"):
        return os.environ["QB64RUST_TREE_COMMIT"]
    head = subprocess.run(
        ["git", "rev-parse", "--short", "HEAD"], capture_output=True, text=True, cwd=REPO
    )
    # Untracked files count as changes: the suites read them as the VM's copy of the tree does.
    status = subprocess.run(
        ["git", "status", "--porcelain"], capture_output=True, text=True, cwd=REPO
    )
    dirty = status.returncode != 0 or bool(status.stdout.strip())
    return head.stdout.strip() + (" + changes" if dirty else "")


def read_list(path: Path) -> dict[str, list[str]]:
    """The programs a --list file names, by suite: `<suite> <program>` per line; `#` starts a comment."""
    wanted: dict[str, list[str]] = {}
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        suite, _, program = line.partition(" ")
        if suite not in SUITES or not program.strip():
            raise ValueError(
                f"{path}:{number}: not `<suite> <program>` with a suite of {', '.join(SUITES)}"
            )
        wanted.setdefault(suite, []).append(program.strip())
    return wanted


def run_suites(
    qb64: Path, out: Path, wanted: dict[str, list[str]] | None
) -> tuple[list[Path], tuple[str, ...]]:
    """Runs each suite with --libqb-coverage (only the programs of `wanted`, when given) into its own records
    file under `out`, removed first. Returns the records files written and the suites whose run failed."""
    records_dir = out / "records"
    records_dir.mkdir(parents=True, exist_ok=True)
    for old in records_dir.glob("*.txt"):
        old.unlink()
    files: list[Path] = []
    failed: list[str] = []
    for suite in SUITES:
        extra: list[str] = []
        if wanted is not None:
            if not wanted.get(suite):
                continue
            programs = records_dir / f"{suite}.list"
            programs.write_text("\n".join(wanted[suite]) + "\n", encoding="utf-8", newline="\n")
            extra = ["--list", str(programs)]
        records = records_dir / f"{suite}.txt"
        cmd = [
            sys.executable,
            str(RUNNER),
            "--suite",
            suite,
            "--qb64",
            str(qb64),
            "--jobs",
            "8",
            "--build-cache",
            str(BUILD_CACHE),
            "--results",
            str(out / "results" / suite),
            "--libqb-coverage",
            str(records),
            *extra,
        ]
        print(f"libqb_coverage: {suite}", flush=True)
        if subprocess.run(cmd, cwd=REPO).returncode != 0:
            print(f"libqb_coverage: the {suite} suite's run failed", flush=True)
            failed.append(suite)
        if records.is_file():
            files.append(records)
    return files, tuple(failed)


def run_unit(qb64: Path) -> int:
    """Runs libqb's unit tests with --libqb-coverage, and writes their report and their summary. The exit status
    is 1 when a test failed, a record cannot be read or a tested file has no line counts."""
    records = UNIT_OUT / "records" / "unit.txt"
    cmd = [sys.executable, str(UNIT_TESTS), "--qb64", str(qb64), "--libqb-coverage", str(records)]
    status = subprocess.run(cmd, cwd=REPO).returncode
    if status == 2 or not records.is_file():
        return 1
    try:
        merged = lc.read_records([records])
    except (OSError, lc.RecordError) as e:
        print(f"libqb_coverage: {e}", file=sys.stderr)
        return 1
    text = report(merged, demangler(qb64))
    (UNIT_OUT / "report.txt").write_text(text, encoding="utf-8", newline="\n")
    network = os.environ.get("QB64RUST_ALLOW_NETWORK") == "1"
    tested = unit_tests.tested_files()
    UNIT_SUMMARY.write_text(
        unit_summary(merged, commit_of(), tested, network, status != 0),
        encoding="utf-8",
        newline="\n",
    )
    print(text.split("\n", 1)[0])
    print(f"report: {UNIT_OUT / 'report.txt'}")
    missing = uncounted(merged, tested)
    if missing:
        print(f"libqb_coverage: no line counts for {', '.join(missing)}", file=sys.stderr)
    return 1 if status or missing else 0


def main() -> int:
    """Runs the suites when asked, merges the records and writes the report, and the summary when asked."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument(
        "records",
        nargs="*",
        type=Path,
        help="files of records (run_legacy_tests.py --libqb-coverage)",
    )
    ap.add_argument("--run", action="store_true", help="run the suites with --libqb-coverage first")
    ap.add_argument("--list", type=Path, help="with --run: only the programs this file names")
    ap.add_argument(
        "--out", type=Path, default=OUT, help="the report's folder (default: %(default)s)"
    )
    ap.add_argument(
        "--summary", type=Path, help="write the summary to commit here (tests/libqb/coverage.md)"
    )
    ap.add_argument(
        "--qb64", type=Path, default=RELEASE, help="the compiler that names the toolchain"
    )
    ap.add_argument(
        "--failed",
        action="append",
        choices=SUITES,
        default=[],
        help="without --run: a suite whose run failed, for the summary (records of an earlier --run)",
    )
    ap.add_argument(
        "--unit", action="store_true", help="run libqb's unit tests with --libqb-coverage"
    )
    args = ap.parse_args()
    if args.unit:
        if args.run or args.records or args.list or args.failed or args.summary:
            ap.error("--unit takes only --qb64")
        return run_unit(args.qb64)
    if args.run == bool(args.records) or (args.list and not args.run) or (args.failed and args.run):
        ap.error("give records files (with --failed or not), or --run (with --list or not)")
    failed: tuple[str, ...] = tuple(args.failed)
    records = args.records
    if args.run:
        try:
            wanted = read_list(args.list) if args.list else None
        except (OSError, ValueError) as e:
            print(f"libqb_coverage: {e}", file=sys.stderr)
            return 1
        if wanted == {}:
            print("libqb_coverage: the list names no program; nothing to run")
            return 0
        records, failed = run_suites(args.qb64, args.out, wanted)
        if wanted is None and not args.summary:
            args.summary = SUMMARY
    try:
        merged = lc.read_records(records)
    except (OSError, lc.RecordError) as e:
        print(f"libqb_coverage: {e}", file=sys.stderr)
        return 1
    args.out.mkdir(parents=True, exist_ok=True)
    text = report(merged, demangler(args.qb64))
    (args.out / "report.txt").write_text(text, encoding="utf-8", newline="\n")
    if args.summary:
        args.summary.parent.mkdir(parents=True, exist_ok=True)
        args.summary.write_text(
            summary(merged, commit_of(), failed), encoding="utf-8", newline="\n"
        )
    print(text.split("\n", 1)[0])
    print(f"report: {args.out / 'report.txt'}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

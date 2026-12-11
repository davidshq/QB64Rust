"""libqb's coverage records: lcov from llvm-cov read into what ran, and the records the runner writes.

OpenSpec change libqb-coverage, design D3 and D4. The test runner (tools/legacy_tests/run_legacy_tests.py, with
--libqb-coverage) turns each run's counts into lcov with llvm-cov, reads it here, and appends one record to its
file. tools/coverage/libqb_coverage.py merges the records into the report.

A record is one line of JSON:

    {"program": "<name>", "counts": true,
     "files": {"internal/c/<path>": {"set": "<hash>", "lines": [run], "branches": [[line, block, branch], ...],
                                     "functions": [run names]}},
     "sets": {"<hash>": {"lines": [counted], "branches": [counted], "functions": [[line, name], ...]}}}

Each file names the set of what it counts: its lines, branches and functions. A set is written once per file of
records, in the first record that uses it, since libqb's variants (one per set of DEPENDENCY_* flags) count the
same few sets over and over. A run that wrote no counts gives {"program": "<name>", "counts": false, "why": "..."}.
Paths start at internal/c/, relative to the copy of libqb, so no folder of the machine is written.
"""

import hashlib
import json
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

# The code under internal/c that other projects wrote and libqb vendors: from libqb/licenses/README.md, with
# glad (the OpenGL loader), gl_header_for_parsing (read by a tool, never compiled) and jo_gif, which it does not
# list. A folder ends with "/"; any other entry is one file. The rest of parts/ is QB64pe's own code, such as
# parts/video/font/font.cpp and parts/video/image/sg_pcx/, and is counted.
THIRD_PARTY = (
    "internal/c/parts/audio/extras/foo_midi/",
    "internal/c/parts/audio/extras/hivelytracker/",
    "internal/c/parts/audio/extras/libmidi/",
    "internal/c/parts/audio/extras/libxmp-lite/",
    "internal/c/parts/audio/extras/primesynth/",
    "internal/c/parts/audio/extras/qoa/",
    "internal/c/parts/audio/extras/radv2/",
    "internal/c/parts/audio/extras/stb/",
    "internal/c/parts/audio/extras/tinysoundfont/",
    "internal/c/parts/audio/extras/ymfmidi/",
    "internal/c/parts/audio/miniaudio/",
    "internal/c/parts/core/gl_header_for_parsing/",
    "internal/c/parts/core/glad/",
    "internal/c/parts/core/glfw/",
    "internal/c/parts/data/miniz.c",
    "internal/c/parts/data/miniz.h",
    "internal/c/parts/data/modp_b64.cpp",
    "internal/c/parts/data/modp_b64.h",
    "internal/c/parts/data/modp_b64_data.h",
    "internal/c/parts/gui/tinyfiledialogs.c",
    "internal/c/parts/gui/tinyfiledialogs.h",
    "internal/c/parts/input/game_controller/libstem_gamepad/",
    "internal/c/parts/network/http/curl/",
    "internal/c/parts/os/clipboard/clip/",
    "internal/c/parts/video/font/freetype/",
    "internal/c/parts/video/image/jo_gif/",
    "internal/c/parts/video/image/nanosvg/",
    "internal/c/parts/video/image/pixelscalers/",
    "internal/c/parts/video/image/qoi/",
    "internal/c/parts/video/image/stb/",
    "internal/c/parts/video/image/tiny_webp/",
)

OWN_PREFIX = "internal/c/"


class RecordError(Exception):
    """A record or an lcov file that cannot be read."""


def is_own(rel: str) -> bool:
    """Whether a path relative to the copy of libqb is libqb's own code: under internal/c, not third-party."""
    if not rel.startswith(OWN_PREFIX):
        return False
    return not any(rel.startswith(t) if t.endswith("/") else rel == t for t in THIRD_PARTY)


def relative(source: str, root: str) -> str | None:
    """The path of an lcov source file relative to the copy of libqb at `root`, with "/", or None outside it.

    llvm-cov writes the drive letter in lower case and "/", so the prefix is compared without case.
    """
    src = source.replace("\\", "/")
    base = root.replace("\\", "/").rstrip("/") + "/"
    if src.lower().startswith(base.lower()):
        return src[len(base) :]
    return None


@dataclass
class FileCounts:
    """What one run's lcov says of one source file: what it counts, and what of that ran."""

    lines: set[int] = field(default_factory=set)
    lines_run: set[int] = field(default_factory=set)
    branches: set[tuple[int, int, int]] = field(default_factory=set)
    branches_run: set[tuple[int, int, int]] = field(default_factory=set)
    functions: set[tuple[int, str]] = field(default_factory=set)
    functions_run: set[str] = field(default_factory=set)


def parse_lcov(text: str, root: str) -> dict[str, FileCounts]:
    """libqb's own files in an lcov export (llvm-cov export -format=lcov), by path relative to `root`."""
    files: dict[str, FileCounts] = {}
    current: FileCounts | None = None
    for line in text.splitlines():
        if line.startswith("SF:"):
            rel = relative(line[3:], root)
            current = FileCounts() if rel is not None and is_own(rel) else None
            if current is not None:
                files[rel] = current
            continue
        if current is None or ":" not in line:
            continue
        tag, _, value = line.partition(":")
        try:
            if tag == "DA":
                number, count = value.split(",")[:2]
                current.lines.add(int(number))
                if int(count) > 0:
                    current.lines_run.add(int(number))
            elif tag == "BRDA":
                number, block, branch, taken = value.split(",")
                key = (int(number), int(block), int(branch))
                current.branches.add(key)
                if taken not in ("-", "0"):
                    current.branches_run.add(key)
            elif tag == "FN":
                number, name = value.split(",", 1)
                current.functions.add((int(number), name))
            elif tag == "FNDA":
                count, name = value.split(",", 1)
                if int(count) > 0:
                    current.functions_run.add(name)
        except ValueError as e:
            raise RecordError(f"cannot read the lcov line `{line}`: {e}") from e
    return files


def counts_of_run(
    profdata_tool: Path, cov_tool: Path, raws: list[Path], exe: Path, root: str, timeout: int
) -> dict[str, FileCounts]:
    """What one run of `exe` ran of libqb's own files, from the raw counts files its processes wrote.

    Merges them with llvm-profdata into a file beside the first, removed again, and reads llvm-cov's lcov
    export. Raises what subprocess raises for a tool that fails, takes more than `timeout` seconds or does not
    start, and RecordError for lcov that cannot be read."""
    profdata = raws[0].with_suffix(".profdata")
    try:
        subprocess.run(
            [str(profdata_tool), "merge", "-sparse", *map(str, raws), "-o", str(profdata)],
            capture_output=True,
            check=True,
            timeout=timeout,
        )
        lcov = subprocess.run(
            [str(cov_tool), "export", "-format=lcov", f"-instr-profile={profdata}", str(exe)],
            capture_output=True,
            text=True,
            check=True,
            timeout=timeout,
        )
    finally:
        profdata.unlink(missing_ok=True)
    return parse_lcov(lcov.stdout, root)


def set_of(counts: FileCounts) -> dict:
    """What a file counts, as written in a record's "sets"."""
    return {
        "lines": sorted(counts.lines),
        "branches": [list(b) for b in sorted(counts.branches)],
        "functions": [[n, name] for n, name in sorted(counts.functions)],
    }


def set_hash(rel: str, counted: dict) -> str:
    """The name of a file's set: a hash of the file's path and what it counts."""
    text = json.dumps([rel, counted], separators=(",", ":"))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def record(program: str, files: dict[str, FileCounts], seen: set[str]) -> dict:
    """The record of one run that wrote counts. The sets not in `seen` are written in it and added to `seen`."""
    out: dict = {"program": program, "counts": True, "files": {}, "sets": {}}
    for rel in sorted(files):
        counts = files[rel]
        counted = set_of(counts)
        name = set_hash(rel, counted)
        if name not in seen:
            seen.add(name)
            out["sets"][name] = counted
        out["files"][rel] = {
            "set": name,
            "lines": sorted(counts.lines_run),
            "branches": [list(b) for b in sorted(counts.branches_run)],
            "functions": sorted(counts.functions_run),
        }
    return out


def no_counts_record(program: str, why: str) -> dict:
    """The record of a run that wrote no counts (cut short at its timeout, or a crash)."""
    return {"program": program, "counts": False, "why": why}


@dataclass
class Merged:
    """Records merged: per file what any variant counts and what any run ran, and the runs without counts."""

    files: dict[str, FileCounts] = field(default_factory=dict)
    runs: int = 0
    without_counts: list[tuple[str, str]] = field(default_factory=list)


def merge(lines, merged: Merged | None = None) -> Merged:
    """Merges records, given as lines of JSON, into `merged` (a new one when None).

    A record's files are added as it is read: the runner writes a set in the first record that uses it, so a set
    is nearly always known by then, and a whole run's thousands of records are never all held at once. A file
    whose set comes later waits until the end."""
    m = merged if merged is not None else Merged()
    sets: dict[str, dict] = {}
    # (path, set, what ran) whose set was not known yet when read.
    pending: list[tuple[str, str, dict]] = []

    def add(rel: str, counted: dict, ran: dict) -> None:
        """Adds what one file counts and what of it ran."""
        f = m.files.setdefault(rel, FileCounts())
        f.lines.update(counted["lines"])
        f.branches.update(tuple(b) for b in counted["branches"])
        f.functions.update((n, fn) for n, fn in counted["functions"])
        f.lines_run.update(ran["lines"])
        f.branches_run.update(tuple(b) for b in ran["branches"])
        f.functions_run.update(ran["functions"])

    for number, line in enumerate(lines, 1):
        if not line.strip():
            continue
        try:
            r = json.loads(line)
            program = r["program"]
            m.runs += 1
            if not r["counts"]:
                m.without_counts.append((program, r.get("why", "")))
                continue
            sets.update(r.get("sets", {}))
            for rel, ran in r["files"].items():
                if ran["set"] in sets:
                    add(rel, sets[ran["set"]], ran)
                else:
                    pending.append((rel, ran["set"], ran))
        except (ValueError, KeyError, TypeError) as e:
            raise RecordError(f"record {number} cannot be read: {e}") from e
    for rel, set_name, ran in pending:
        if set_name not in sets:
            raise RecordError(f"{rel}: its set {set_name} is in no record")
        try:
            add(rel, sets[set_name], ran)
        except (KeyError, TypeError, ValueError) as e:
            raise RecordError(f"{rel}: its record cannot be read: {e}") from e
    return m


def read_records(paths: list[Path]) -> Merged:
    """Merges the records of the files `paths`."""
    merged = Merged()
    for p in paths:
        with p.open(encoding="utf-8") as f:
            merge(f, merged)
    return merged

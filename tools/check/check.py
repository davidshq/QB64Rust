#!/usr/bin/env python3
"""The one entry point for testing (spec testing/check-workflow; tools/check/README.md).

    python tools/check/check.py quick          # fmt, lints, the Rust tests, the tool tests, the slice list
    python tools/check/check.py full           # every suite; in a worktree of a commit (`git worktree add`)
    python tools/check/check.py merge          # the merge into main: the whole suites with the pass cache, the
                                               # lists, tables and records regenerated; in a worktree too
    python tools/check/check.py status         # each step: standing, to run, or failed, with its last run
    python tools/check/check.py history        # per day: runs, steps run and standing, wall time (--days N)
    python tools/check/check.py <target>       # a step, a crate folder, a suite folder or list, or one program
    ... --force                                # run again what stands, and every program (pass cache refreshed)
    ... --plan                                 # print the plan and run nothing
    ... --wait                                 # stay in the foreground, however long the run

A step (tools/check/steps.py) records its result in target/check/<step>.json with the fingerprint of every file
its inputs match (SHA-256 over paths and bytes) and of the inputs outside the repository. A passing result stands
while the fingerprint is unchanged, whatever the commit or branch; a failed one never stands. A plan longer than a
minute (by the steps' last times) goes to the background, its report in target/check/run.log. Nothing here
refuses a command or holds a session: `check` runs tests, it gates nothing.

A change a step can be narrowed for runs only its programs (`narrow`): a suite's new or changed programs and the
ones added to its list, or, for a change of libqb alone run with `--builtins "<names>"`, the
programs whose coverage records hold those built-ins (target/coverage/merge/*.txt, written at a merge). In the
quick layer the full layer's program suites run when, and only when, a change narrows to their programs.
"""

from __future__ import annotations

import argparse
import bisect
import hashlib
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import time
from dataclasses import dataclass, field
from functools import cache
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from steps import (
    BY_NAME,
    COUNTS,
    EXE,
    FALLBACK,
    FULL,
    IN_COPY,
    JUDGE_LISTS,
    MERGE,
    MERGE_REPLACES,
    NAMED,
    QUICK,
    REFRESH,
    REFRESHED,
    RUNNER,
    STEPS,
    WHOLE,
    Step,
)

# The step whose `forced` form a merge takes when no earlier merge's run of it passed in this tree (`Planned.exact`).
EXACT_AT_FIRST_MERGE = "linux-sync"
# The steps that run every program of a suite, whose last uncached runs `uncached_line` reports (OpenSpec change
# merge-pass-cache, design D5), and the days after which it says that an uncached run is due.
UNCACHED_STEPS = tuple(f"{name}-whole" for name, _, _ in WHOLE) + tuple(
    f"linux-{name}" for name, _, _ in WHOLE
)
UNCACHED_DAYS = 30
# The line of the runner that gives the runner's part of every pass key (`runner_note`).
RUNNER_VERSION_LINE = re.compile(rb"^RUNNER_PASS_VERSION = (.+?)[ \t]*\r?$", re.MULTILINE)

ROOT = Path(__file__).resolve().parents[2]
# A plan expected to take longer than this many seconds goes to the background.
BACKGROUND_SECONDS = 60
# The time a step with no earlier run is taken to need, for that choice and for the order.
UNKNOWN_SECONDS = 120
# How many changed inputs a report names before "and N more".
SHOWN = 3
# The folders whose uncommitted changes make `full` and `merge` refuse to start: their results are to describe one
# commit.
FULL_CLEAN = ("crates", "libqb", "tests")
# Windows finds System32's bash.exe (WSL's) before Git's: the steps given as a str are Git's bash's (`pwd -W`).
# bin/bash.exe first: it is Git's launcher, which puts Git's usr/bin on the PATH. usr/bin/bash.exe started from a
# PATH without it, as from PowerShell, finds no `basename` or `tr` (tools/linux/copy.sh).
GIT_BASH = ("bin/bash.exe", "usr/bin/bash.exe")

# Where a step runs (OpenSpec change vm-suites, design D9): on the host, or in the suites VM (tools/winvm/README.md,
# "The suites VM"), which only a step marked `vm` may.
HOST, VM = "host", "vm"
# GitHub's hosted runner (OpenSpec change merge-on-github, design D3): every step of a run there has this place, so
# that a pass there never stands for the host or the VM, nor the other way. Chosen when GITHUB_ACTIONS is set.
GITHUB = "github"
SUITES_PS1 = "tools/winvm/suites.ps1"
STEP_PS1 = "tools/winvm/step.ps1"
# What a step in the VM is run through: inputs of each VM step besides its own. Only the files that take part in a
# step, not create.ps1, run.ps1, the README or the tests: a new file that does must be added here.
VM_INPUTS = (
    "tools/winvm/suites.ps1",
    "tools/winvm/ready.ps1",
    "tools/winvm/step.ps1",
    "tools/winvm/outputs.py",
)
# How long `suites.ps1 -Check` may take (Hyper-V's cmdlets hung), and `-Start` (a new clone copied in: about 4 min).
VM_CHECK_SECONDS = 120
VM_START_SECONDS = 1800
# A VM step's limit: three times its last time, at least this (design D6). An hour: `verification` took 26.5 min in
# the VM with a cold pass cache (task 6.3), and a pass served by the cache sets a far shorter last time.
VM_LIMIT_FLOOR = 3600
# How much longer than a step's limit step.ps1 may take as a whole: the copies in and out, the session, the cleanup.
VM_STEP_SLACK = 600
# The CLI tests' binary as check.py builds it for the VM (design D9): cargo's command and the target's name.
CLI_BUILD = (
    "cargo",
    "test",
    "-p",
    "qb64rust-driver",
    "--locked",
    "--test",
    "it",
    "--no-run",
    "--message-format=json",
)
CLI_TARGET = "it"
CLI_DIR = "crates/driver"
# The debug build that the CLI tests' binary runs (CARGO_BIN_EXE_qb64rust), copied into the VM beside it.
CLI_COMPILER = "target/debug/qb64rust.exe"


def state(root: Path) -> Path:
    """The folder where `check` keeps its records, logs and hashes."""
    return root / "target" / "check"


# --- The files and their hashes -------------------------------------------------------------------------------


def repo_files(root: Path) -> list[str]:
    """Every file git tracks or would track (untracked but not ignored), repo-relative with `/`. A tracked file
    deleted from the working tree is among them; hashing leaves it out (`Hashes.of`)."""
    out = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--deduplicate"],
        cwd=root,
        capture_output=True,
        check=True,
    ).stdout
    return sorted({p for p in out.decode("utf-8", "surrogateescape").split("\0") if p})


def glob_regex(pattern: str) -> re.Pattern[str]:
    """A step's glob as a regular expression: `**` crosses folders, `*` and `?` do not."""
    out, i = [], 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out.append("(?:.*/)?")
            i += 3
        elif pattern.startswith("**", i):
            out.append(".*")
            i += 2
        elif pattern[i] == "*":
            out.append("[^/]*")
            i += 1
        elif pattern[i] == "?":
            out.append("[^/]")
            i += 1
        else:
            out.append(re.escape(pattern[i]))
            i += 1
    return re.compile("".join(out) + r"\Z")


def literal_prefix(pattern: str) -> str:
    """The part of a glob pattern before its first `*` or `?`."""
    return re.split(r"[*?]", pattern, maxsplit=1)[0]


def matching(globs: tuple[str, ...], files: list[str]) -> list[str]:
    """The files (sorted) the globs take, in order: a `!glob` takes back what an earlier one took. Each glob looks
    only at the files that start with its literal prefix, found by bisection."""
    taken: set[str] = set()
    for g in globs:
        negative = g.startswith("!")
        pattern = g.lstrip("!")
        prefix, rx = literal_prefix(pattern), glob_regex(pattern)
        lo = bisect.bisect_left(files, prefix)
        hi = bisect.bisect_left(files, prefix + "\U0010ffff")
        hit = {f for f in files[lo:hi] if rx.match(f)}
        taken = taken - hit if negative else taken | hit
    return sorted(taken)


class Hashes:
    """SHA-256 of files, remembered by size and modification time in target/check/hashes.json (as git's index
    does), so that a plan reads only the files changed since the last one."""

    def __init__(self, root: Path):
        """Reads the remembered hashes of the repo at `root`; none when the file is missing or
        cannot be read."""
        self.root = root
        self.path = state(root) / "hashes.json"
        try:
            self.known: dict[str, list] = json.loads(self.path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            self.known = {}
        self.dirty = False
        self.base = str(root) + os.sep
        # The hashes of this run: each file is looked at once, however many steps read it.
        self.now: dict[str, str | None] = {}

    def of(self, rel: str) -> str | None:
        """The file's hash, or None when it is not there (a tracked file deleted, or a folder)."""
        if rel in self.now:
            return self.now[rel]
        path = self.base + rel
        try:
            st = os.stat(path)
        except OSError:
            self.now[rel] = None
            return None
        if not stat.S_ISREG(st.st_mode):
            self.now[rel] = None
            return None
        known = self.known.get(rel)
        if known and known[0] == st.st_size and known[1] == st.st_mtime_ns:
            digest = known[2]
        else:
            with open(path, "rb") as f:
                digest = hashlib.sha256(f.read()).hexdigest()
            self.known[rel] = [st.st_size, st.st_mtime_ns, digest]
            self.dirty = True
        self.now[rel] = digest
        return digest

    def save(self) -> None:
        """Writes the remembered hashes back when this run added any, through a temporary file."""
        if self.dirty:
            self.path.parent.mkdir(parents=True, exist_ok=True)
            tmp = self.path.with_suffix(".tmp")
            tmp.write_text(json.dumps(self.known), encoding="utf-8")
            tmp.replace(self.path)


def toolchain_dir(root: Path) -> Path | None:
    """The C++ toolchain the driver finds without options (crates/README.md): the environment's, the installed
    one, else the reference clone's."""
    env = os.environ.get("QB64RUST_TOOLCHAIN_ROOT")
    if env:
        return Path(env)
    home = os.environ.get("QB64RUST_TOOLCHAIN_HOME") or (
        os.path.join(os.environ["LOCALAPPDATA"], "qb64rust", "toolchain")
        if os.environ.get("LOCALAPPDATA")
        else ""
    )
    if home and Path(home).is_dir():
        return Path(home)
    clone = root.parent / "QB64pe" / "internal" / "c" / "c_compiler"
    return clone if clone.is_dir() else None


@cache
def external(name: str, root: Path) -> str:
    """The fingerprint of an input outside the repository: the toolchain by its executables' names, sizes and
    times; the reference clone by its commit and its uncommitted changes; the community clones by their commits."""
    if name == "toolchain":
        d = toolchain_dir(root)
        if d is None:
            return "toolchain: none"
        stamps = []
        for p in sorted((d / "bin").glob("*")) if (d / "bin").is_dir() else []:
            if p.is_file():
                st = p.stat()
                stamps.append(f"{p.name} {st.st_size} {st.st_mtime_ns}")
        return f"toolchain: {d.as_posix()}\n" + "\n".join(stamps)
    if name == "clone":
        clone = root.parent / "QB64pe"
        r = subprocess.run(
            ["git", "-C", str(clone), "rev-parse", "HEAD"], capture_output=True, text=True
        )
        s = subprocess.run(
            ["git", "-C", str(clone), "status", "--porcelain"], capture_output=True, text=True
        )
        return f"clone: {r.stdout.strip() or 'none'}\n{s.stdout}"
    if name == "emsdk":
        # The Emscripten SDK of the wasm steps: its folder and its release (emscripten-version.txt).
        sdk = emsdk_root(root)
        version = sdk / "upstream" / "emscripten" / "emscripten-version.txt"
        text = (
            version.read_text(encoding="utf-8", errors="replace").strip()
            if version.is_file()
            else "none"
        )
        return f"emsdk: {sdk.as_posix()} {text}"
    if name == "community":
        # The commit each community clone is at, from the heads.txt that `community.py fetch` writes
        # (tools/community/community.py): a clone fetched to another commit runs the step again.
        env = os.environ.get("QB64RUST_COMMUNITY")
        heads = (Path(env) if env else root.parent / "community") / "heads.txt"
        text = heads.read_text(encoding="utf-8", errors="replace") if heads.is_file() else "none\n"
        return f"community:\n{text}"
    raise ValueError(f"no external input {name!r}")


EMSDK_ENV = "QB64RUST_EMSDK_ROOT"


def emsdk_root(root: Path) -> Path:
    """The Emscripten SDK of the wasm steps (OpenSpec change wasm-console, design D8): QB64RUST_EMSDK_ROOT, else
    `emsdk` beside the checkout, where docs/LAYOUT.md says it is installed. The suites VM gets a copy at the same path."""
    env = os.environ.get(EMSDK_ENV)
    return Path(env) if env else root.parent / "emsdk"


def emsdk_missing(step: Step, root: Path) -> str | None:
    """Why a step that needs the Emscripten SDK cannot run, or None (spec testing/check-workflow, "A wasm step
    without the SDK"). In the VM the SDK is the host's, copied in, so one lookup serves both places."""
    if "emsdk" not in step.external:
        return None
    sdk = emsdk_root(root)
    if not (sdk / "upstream" / "emscripten" / "emscripten-version.txt").is_file():
        return f"no Emscripten SDK at {sdk} (set {EMSDK_ENV}; tools/check/README.md)"
    return None


# --- Fingerprints, records and the plan -----------------------------------------------------------------------


@dataclass
class Inputs:
    """What a step's run depends on: the fingerprint, the hash of each input file, and the entries
    of each list it reads."""

    fingerprint: str
    files: dict[str, str]
    lists: dict[str, list[str]] = field(default_factory=dict)
    # The fingerprint without the lists that only judge a run (JUDGE_LISTS) and with the needs' run fingerprints:
    # equal to a record's while only those lists changed, so that the step's stored results can be judged again.
    run: str = ""


def list_entries(root: Path, rel: str) -> list[str]:
    """The lines of a list file that are neither blank nor comments, or none when there is no such
    file."""
    p = root / rel
    if not p.is_file():
        return []
    return [
        line.strip()
        for line in p.read_text(encoding="utf-8", errors="replace").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def place_of(step: Step, where: str) -> str:
    """Where a step of a run asking for `where` runs: in the VM only when it may (design D9); every step on GitHub's
    runner when the run is there."""
    if where == GITHUB:
        return GITHUB
    return VM if step.vm and where == VM else HOST


def inputs_of(
    step: Step,
    root: Path,
    files: list[str],
    hashes: Hashes,
    done: dict[str, Inputs],
    place: str = HOST,
) -> Inputs:
    """A step's fingerprint: its command, every input file by path and hash, its external inputs, the fingerprints
    of the steps it needs (not of those it only runs `after`), and its place when that is the VM or GitHub's runner
    (design D10: a pass in one place never stands for another; the host adds nothing, so that the host's records from
    before the VM still stand)."""
    h = hashlib.sha256()
    run = hashlib.sha256()
    for x in (h, run):
        x.update(repr((step.name, step.command, sorted(step.env.items()))).encode())
        if place in (VM, GITHUB):
            x.update(f"where: {place}\n".encode())
    globs = step.inputs + (VM_INPUTS if place == VM else ())
    taken = {f: d for f in matching(globs, files) if (d := hashes.of(f)) is not None}
    judge = set(matching(JUDGE_LISTS, list(taken)))
    for f, digest in taken.items():
        line = f"{f}\0{digest}\n".encode("utf-8", "surrogateescape")
        h.update(line)
        if f not in judge:
            run.update(line)
    for name in step.external:
        ext = external(name, root).encode("utf-8", "surrogateescape")
        h.update(ext)
        run.update(ext)
    for need in step.needs:
        if need in done:
            h.update(done[need].fingerprint.encode())
            run.update(done[need].run.encode())
    lists = {p: list_entries(root, p) for p in (step.program_list, *step.side_lists) if p}
    return Inputs(h.hexdigest(), taken, lists, run.hexdigest())


def record_path(root: Path, name: str) -> Path:
    """The file of a step's record of its last run."""
    return state(root) / f"{name}.json"


def read_record(root: Path, name: str) -> dict | None:
    """A step's record of its last run, or None when there is none or it cannot be read."""
    try:
        return json.loads(record_path(root, name).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


def write_record(root: Path, name: str, record: dict) -> None:
    """Writes a step's record of its last run, through a temporary file."""
    p = record_path(root, name)
    p.parent.mkdir(parents=True, exist_ok=True)
    tmp = p.with_suffix(".tmp")
    tmp.write_text(json.dumps(record), encoding="utf-8")
    tmp.replace(p)


def changed_files(old: dict[str, str], new: dict[str, str]) -> list[str]:
    """The inputs added, changed or removed since `old`."""
    return sorted(f for f in set(old) | set(new) if old.get(f) != new.get(f))


def program_of(step: Step, path: str, root: Path) -> str | None:
    """The program of the step's suite that a file belongs to, as its list names it, or None when the file is
    not one program's (a list, the runner, a support folder or file of several)."""
    parts = path.split("/")
    if step.suite == "verification":
        if len(parts) == 2 and parts[0] == "verification":
            # A file beside no program of its name is a support item (v16_inc_a.bi for every v16 program,
            # cp437_all_bytes.bin for all: the runner's verification_support), or a program's deleted file.
            stem = parts[1].split(".")[0]
            return stem if (root / "verification" / f"{stem}.bas").is_file() else None
        if (
            len(parts) == 4
            and parts[:2] == ["tests", "verification"]
            and parts[2] in ("normalize", "divergences", "fixed")
        ):
            return parts[3].split(".")[0]
        return None
    if step.suite == "corpus" and parts[:2] == ["tests", "corpus"] and len(parts) >= 4:
        # <group>/<name>.<anything>, or a file of <group>/<name>.files/.
        for i in range(3, len(parts)):
            if parts[i - 1].endswith(".files"):
                return "/".join(parts[2 : i - 1] + [parts[i - 1][: -len(".files")]])
        return "/".join(parts[2:-1] + [parts[-1].split(".")[0]])
    if (
        step.suite == "compile"
        and parts[:3] == ["tests", "upstream", "compile_tests"]
        and len(parts) == 5
    ):
        # Every file of a category's folder is an input of each of its programs (the runner's data_files).
        return parts[3] + "/*"
    if (
        step.suite == "compile"
        and parts[:2] == ["tests", "upstream"]
        and len(parts) == 5
        and parts[2] in ("external", "divergences")
    ):
        return f"{parts[3]}/{parts[4].split('.')[0]}"
    return None


def program_files_only(step: Step, changed: list[str], root: Path) -> set[str] | None:
    """The programs a change of the step's inputs comes to when every changed file is one program's or the
    step's list; None when one is not."""
    progs = set()
    for f in changed:
        if f == step.program_list or f in step.side_lists:
            continue
        p = program_of(step, f, root)
        if p is None:
            return None
        progs.add(p)
    return progs


def libqb_builtins(changed: list[str], builtins: tuple[str, ...]) -> set[str] | None:
    """The built-ins a libqb change reaches, as `--builtins` names them, when the change is libqb's alone; None
    otherwise, or when the option names none."""
    if not builtins or not changed or not all(f.startswith("libqb/") for f in changed):
        return None
    return set(builtins)


def programs_holding(root: Path, builtins: set[str]) -> set[str] | None:
    """The file names (`v01_numeric.bas`) of the programs whose coverage records hold any of the built-ins,
    from the counts of the last merge; None when there are none to read."""
    counts = sorted((root / COUNTS).glob("*.txt"))
    if not counts:
        return None
    sys.path.insert(0, str(ROOT / "tools" / "coverage"))
    from builtin_runs import Builtins  # pylint: disable=import-outside-toplevel

    b = Builtins()
    for p in counts:
        b.add(p)
    out: set[str] = set()
    for name in builtins:
        out |= b.held.get(name.upper(), set())
    return out


def select(step: Step, root: Path, programs: set[str] | None, held: set[str] | None) -> list[str]:
    """The entries of the step's list that the narrowed change reaches: the programs by name (a `<category>/*`
    for every program of a category), or by file name from the coverage records."""
    entries = list_entries(root, step.program_list) if step.program_list else []
    out = []
    for e in entries:
        stem = e.split("/")[-1]
        group = "/".join(e.split("/")[:-1])
        if (
            programs is not None
            and (
                e in programs
                or f"{group}/*" in programs
                # A script's test (<name>.<script>) is its program's.
                or ("/".join(filter(None, [group, stem.split(".")[0]])) in programs)
            )
            or held is not None
            and f"{stem.split('.')[0]}.bas" in held
        ):
            out.append(e)
    return out


@dataclass
class Planned:
    """A step the plan runs, with its inputs, the reason it runs and how. The comments on the fields
    say what each one does."""

    step: Step
    inputs: Inputs
    reason: str
    # The list entries of a narrowed run, or None for the whole step.
    only: list[str] | None = None
    # "coverage" when this run, or one since the step last ran whole, was narrowed by the coverage records: a guess
    # (records of the last merge, without the programs added since), which stands for `quick`, never for `full`.
    narrowed: str | None = None
    # The step's stored results judged again (its `rejudge` command), not a run: only the known lists changed.
    rejudge: bool = False
    # Planned by `check merge`: its record says so, and only such a pass stands for a later merge.
    merge: bool = False
    # Run in its `forced` form though the run is not forced: the Linux sync at a merge with no earlier merge's
    # passed sync in this tree. After one, the copy was checked by content and has followed git since (check-rejudge,
    # design D6; merge-pass-cache, design D1).
    exact: bool = False
    # HOST or VM (design D9).
    where: str = HOST
    # Arguments added to the step's command: the `--only` of each repository of `check community/<names>`.
    extra: tuple[str, ...] = ()
    # Run on a build kept by `--keep-build`, not on the tree's sources: its record is not written, so its result
    # never stands for the tree.
    unrecorded: bool = False


@dataclass
class Plan:
    """A run's plan: the steps to run, those whose last pass stands, and those left for `check
    full`."""

    run: list[Planned]
    standing: list[tuple[Step, dict]]
    left: list[tuple[Step, str]]
    # Why the suites VM cannot be used, when the run asked for it with `--where vm`: its VM steps then fail with
    # this, and the host's run (design D9).
    vm_refusal: str | None = None
    # `--keep-build`: the build's last pass that the run keeps in place of a new build, with the files changed since
    # it; or why it cannot keep one, which refuses the run.
    kept: tuple[dict, str] | None = None
    keep_refusal: str | None = None


# The parts of a merge on GitHub's runners, one job each (OpenSpec change merge-on-github, design D2): the writers
# first, then the Windows steps and the Linux steps side by side, each on its own runner with its own checkout.
WRITERS, WINDOWS, LINUX = "writers", "windows", "linux"
PARTS = (WRITERS, WINDOWS, LINUX)


def part_of(step: Step) -> str | None:
    """The part of a merge a step belongs to (`--part`), or None for the Linux sync: the Linux part runs on Linux's
    own checkout, which needs no copy."""
    if step.first:
        return WRITERS
    if step.name == "linux-sync":
        return None
    return LINUX if step.name.startswith("linux-") else WINDOWS


def keep_part(plan: Plan, part: str | None) -> Plan:
    """The plan with only the steps of `part`, or the plan as it is when no part was asked for."""
    if part is not None:
        plan.run = [p for p in plan.run if part_of(p.step) == part]
        plan.standing = [(s, r) for s, r in plan.standing if part_of(s) == part]
    return plan


def describe(changed: list[str]) -> str:
    """The first changed files, and how many more there are."""
    more = f" and {len(changed) - SHOWN} more" if len(changed) > SHOWN else ""
    return ", ".join(changed[:SHOWN]) + more


def before(step: Step) -> tuple[str, ...]:
    """The steps a step runs after: those it needs and those it only runs `after`."""
    return step.needs + step.after


def with_needs(names: list[str]) -> list[str]:
    """The named steps and every step they need or run after, in the steps' order (those come before it)."""
    wanted = set()
    todo = list(names)
    while todo:
        n = todo.pop()
        if n not in wanted:
            wanted.add(n)
            todo.extend(before(BY_NAME[n]))
    return [s.name for s in STEPS if s.name in wanted]


REJUDGE_REASON = "re-judge: only the known lists changed"


def can_rejudge(step: Step, record: dict | None, inputs: Inputs) -> bool:
    """The step's stored results can be judged again instead of run (OpenSpec change check-rejudge, design D2): it
    has a re-judge, and since its last run, passed or failed, only the lists that judge it changed. With nothing
    changed it runs: a failure may have been the machine's, and a refused re-judge needs a run."""
    return (
        step.rejudge is not None
        and bool(record)
        and record.get("run_fingerprint") == inputs.run
        and record.get("fingerprint") != inputs.fingerprint
    )


def merge_reason(record: dict | None, inputs: Inputs) -> str:
    """Why a merge runs the step again: no pass of an earlier merge, a failure, or what changed."""
    if not record or not record.get("merge"):
        return "no pass of an earlier merge"
    if record.get("result") != "pass":
        return "failed last time"
    return f"changed: {describe(changed_files(record.get('files', {}), inputs.files)) or 'its command or a step it needs'}"


def make_plan(
    root: Path,
    layer: str,
    force: bool = False,
    names: list[str] | None = None,
    asked: tuple[str, ...] = (),
    merge: bool = False,
    where: str = HOST,
    builtins: tuple[str, ...] = (),
    keep_build: bool = False,
) -> Plan:
    """Which steps of the layer (or the named ones) run, which stand, and which the quick layer leaves to the full
    one, with why. `names` must hold the steps the named ones need (with_needs): a step's fingerprint takes theirs,
    so that it is the same whether the step was named or run in its layer. A step in `asked` runs even when it
    stands; the others by the usual rule. `merge` (and the merge layer): a step stands only on a pass of an earlier
    merge with the same fingerprint (design D3 of check-rejudge). `where`: VM puts the steps that may run in the
    suites VM there (`place_of`), which their fingerprints hold. `builtins` (`--builtins`): the built-ins a
    libqb change reaches, which narrow the quick layer's program steps (`narrowed`). `keep_build` (`--keep-build`):
    the build's last pass is kept when the build would run, and the steps that need it run unrecorded."""
    external.cache_clear()
    files = repo_files(root)
    hashes = Hashes(root)
    done: dict[str, Inputs] = {}
    plan = Plan([], [], [])
    if names:
        wanted = [BY_NAME[n] for n in names]
    elif layer == MERGE:
        # A result of the merge describes the merge's commit alone: only an earlier merge's pass stands. The writers
        # (`first`) are a plan of their own, run before this one is made (`main`), so that every fingerprint here
        # is of the files they wrote.
        wanted = [
            s for s in STEPS if s.name not in MERGE_REPLACES and not s.first and s.layer != NAMED
        ]
        merge = True
    else:
        wanted = [
            s
            for s in STEPS
            if s.layer == QUICK
            or (s.layer == FULL and (layer == FULL or s.suite in ("compile", "verification")))
        ]
    for step in wanted:
        inputs = inputs_of(step, root, files, hashes, done, place_of(step, where))
        done[step.name] = inputs
        record = read_record(root, step.name)
        if (
            keep_build
            and step.name == BUILD
            and not (
                record
                and record.get("result") == "pass"
                and record.get("fingerprint") == inputs.fingerprint
            )
        ):
            last, why = kept_build(root, record)
            if last is None:
                plan.keep_refusal = f"--keep-build refused: {why}"
                return plan
            changed = changed_files(last.get("files") or {}, inputs.files)
            plan.kept = (last, describe(changed) or "its command or a step it needs")
            continue
        if force:
            plan.run.append(Planned(step, inputs, "--force", merge=merge))
            continue
        if merge:
            if (
                record
                and record.get("merge")
                and record.get("result") == "pass"
                and record.get("fingerprint") == inputs.fingerprint
            ):
                plan.standing.append((step, record))
            elif record and record.get("merge") and can_rejudge(step, record, inputs):
                plan.run.append(Planned(step, inputs, REJUDGE_REASON, rejudge=True, merge=True))
            else:
                exact = step.name == EXACT_AT_FIRST_MERGE and not (
                    record and record.get("merge") and record.get("result") == "pass"
                )
                reason = merge_reason(record, inputs) + (
                    "; its exact form: no earlier merge's passed" if exact else ""
                )
                plan.run.append(Planned(step, inputs, reason, merge=True, exact=exact))
            continue
        if can_rejudge(step, record, inputs):
            plan.run.append(Planned(step, inputs, REJUDGE_REASON, rejudge=True))
            continue
        if step.name in asked:
            plan.run.append(Planned(step, inputs, "asked for"))
            continue
        guessed = bool(record and record.get("narrowed") == "coverage")
        if guessed and layer == FULL and record.get("result") == "pass":
            plan.run.append(
                Planned(step, inputs, "its last pass ran only the programs of the coverage records")
            )
            continue
        if (
            record
            and record.get("result") == "pass"
            and record.get("fingerprint") == inputs.fingerprint
        ):
            plan.standing.append((step, record))
            continue
        quick_only = layer == QUICK and step.layer == FULL and not names
        if not record:
            if quick_only:
                plan.left.append((step, "no earlier run"))
            else:
                plan.run.append(Planned(step, inputs, "no earlier run"))
            continue
        if record.get("result") != "pass":
            if quick_only:
                plan.left.append((step, "failed last time"))
            else:
                plan.run.append(Planned(step, inputs, "failed last time"))
            continue
        changed = changed_files(record.get("files", {}), inputs.files)
        reason = (
            f"changed: {describe(changed)}"
            if changed
            else "changed: its command, a step it needs or an input outside the repository"
        )
        only, how = (
            narrowed(step, root, changed, record, inputs, builtins)
            if changed and step.suite and layer == QUICK
            else (None, None)
        )
        # A narrowed run on top of a guessed one is still a guess: the mark goes when the step next runs whole.
        mark = "coverage" if only is not None and (how == "coverage" or guessed) else None
        if quick_only and only is None:
            plan.left.append((step, reason))
        elif only == []:
            # Nothing of the list is reached: the result stands for the new fingerprint.
            plan.run.append(
                Planned(step, inputs, reason + " (no program of its list reached)", [], mark)
            )
        else:
            plan.run.append(Planned(step, inputs, reason, only, mark))
    for p in plan.run:
        p.where = place_of(p.step, where)
        # On a kept build, a step that needs it tests that build, not the tree: its result is not recorded.
        if plan.kept and BUILD in with_needs([p.step.name]):
            p.unrecorded = True
    hashes.save()
    return plan


def narrowed(
    step: Step,
    root: Path,
    changed: list[str],
    record: dict,
    inputs: Inputs,
    builtins: tuple[str, ...] = (),
) -> tuple[list[str] | None, str | None]:
    """The list entries a change narrows the step to and how ("files" or "coverage"), or (None, None) when it
    cannot be narrowed: the programs whose files changed, the entries added to its list, and the programs of the
    rows of its side lists that changed; for a libqb change run with `--builtins`, the programs the coverage
    records of the last merge show running those built-ins."""
    old = record.get("lists", {})
    added = set(inputs.lists.get(step.program_list, [])) - set(old.get(step.program_list, []))
    for side in step.side_lists:
        rows = set(inputs.lists.get(side, [])) ^ set(old.get(side, []))
        added |= {row.split("\t")[0].strip() for row in rows}
    programs = program_files_only(step, changed, root)
    if programs is not None:
        return sorted(select(step, root, programs | added, None)), "files"
    own_lists = {step.program_list, *step.side_lists}
    names = libqb_builtins(
        [f for f in changed if program_of(step, f, root) is None and f not in own_lists], builtins
    )
    if names:
        held = programs_holding(root, names)
        if held is not None:
            extra = program_files_only(
                step, [f for f in changed if program_of(step, f, root) is not None], root
            )
            return sorted(select(step, root, (extra or set()) | added, held)), "coverage"
    return None, None


def order(planned: list[Planned], root: Path) -> list[Planned]:
    """Failures first, then the longest by their last time, each after the steps it needs; a step that runs
    alone after the others, the sandbox family last of all. (The merge's writers are a plan of their own, `main`.)"""

    def last(p: Planned) -> tuple[int, float]:
        r = read_record(root, p.step.name) or {}
        return (0 if r.get("result") == "fail" else 1, -float(r.get("seconds", UNKNOWN_SECONDS)))

    pending = sorted(planned, key=lambda p: (p.step.name == "sandbox", p.step.alone, last(p)))
    names = {p.step.name for p in planned}
    out: list[Planned] = []
    while pending:
        for p in pending:
            if all(n not in names or n in {q.step.name for q in out} for n in before(p.step)):
                out.append(p)
                pending.remove(p)
                break
        else:
            out += pending
            break
    return out


# --- Running ----------------------------------------------------------------------------------------------------


def have_nextest() -> bool:
    """Whether `cargo nextest` is installed."""
    try:
        return (
            subprocess.run(["cargo", "nextest", "--version"], capture_output=True).returncode == 0
        )
    except OSError:
        return False


INSTALL = {
    "nextest": "cargo install cargo-nextest --locked",
    "just": "cargo install just --locked",
}


# On GitHub's Ubuntu runner the checkout is the Linux tree, with no WSL and no copy: a Linux step's command runs in it
# on an X display of its own, as tools/linux/run.sh runs it in the copy (OpenSpec change merge-on-github, design D3).
GITHUB_LINUX = 'QB64RUST_TREE="$PWD" xvfb-run -a bash -c '


# The sandbox family's runner, which runs in the test VM unless told otherwise (tools/sandbox/run.py).
SANDBOX_RUNNER = "tools/sandbox/run.py"


def placed(cmd: list[str] | str, where: str) -> list[str] | str:
    """A step's command for its place: on GitHub's runner a Linux step's command without the WSL prefix, and the
    sandbox family on the runner's own desktop (`--where here`, design D4) in place of the test VM."""
    if where != GITHUB:
        return cmd
    if isinstance(cmd, str):
        return GITHUB_LINUX + cmd[len(IN_COPY) :] if cmd.startswith(IN_COPY) else cmd
    if SANDBOX_RUNNER in cmd:
        return [*cmd, "--where", "here"]
    return cmd


def command_of(p: Planned, root: Path, force: bool, nextest: bool) -> tuple[list[str] | str, str]:
    """The command of a planned step and a note on how it differs from the step's own."""
    step, note = p.step, ""
    cmd = step.command
    if p.rejudge and step.rejudge is not None:
        return placed(step.rejudge, p.where), "re-judged: no program ran"
    if step.forced is not None and (force or p.exact):
        cmd, note = step.forced, "forced: the exact form"
    if step.name in FALLBACK and not nextest:
        cmd = FALLBACK[step.name]
        note = f"cargo-nextest not found, ran `cargo test` (install: {INSTALL['nextest']})"
    if isinstance(cmd, str):
        return placed(cmd, p.where), note
    args = list(placed(list(cmd), p.where))
    if force and "--pass-cache" in args:
        # Every program runs, and the cache keeps what this run found: a failure removes the program's pass, so that
        # a later run with the cache cannot serve it (OpenSpec change merge-pass-cache, design D3).
        i = args.index("--pass-cache")
        args.insert(i + 2, REFRESH)
        note = (note + "; " if note else "") + "every program run, the pass cache refreshed"
    if p.only is not None and "--list" in args:
        lst = state(root) / "lists" / f"{step.name}.list"
        lst.parent.mkdir(parents=True, exist_ok=True)
        lst.write_text("".join(f"{e}\n" for e in p.only), encoding="utf-8")
        args[args.index("--list") + 1] = lst.relative_to(root).as_posix()
        note = (note + "; " if note else "") + f"{len(p.only)} program(s) of {step.program_list}"
    if p.extra:
        args += p.extra
    return args, note


@cache
def bash() -> str | None:
    """Git's bash on Windows (found from `git --exec-path`, <git>/mingw64/libexec/git-core), else None: the PATH's
    `bash` there may be WSL's. `bash` elsewhere."""
    if os.name != "nt":
        return "bash"
    try:
        exec_path = subprocess.run(
            ["git", "--exec-path"], capture_output=True, text=True
        ).stdout.strip()
    except OSError:
        exec_path = ""
    parents = Path(exec_path).parents if exec_path else []
    if len(parents) > 2:
        top = parents[2]
        for rel in GIT_BASH:
            if (top / rel).is_file():
                return str(top / rel)
    return None


# --- The suites VM (OpenSpec change vm-suites, design D6, D8, D9, D11) -------------------------------------------


def powershell(root: Path, script: str, *args: str) -> list[str]:
    """A script of tools/winvm with `args`, under Windows PowerShell, as tools/sandbox/run.py starts run.ps1."""
    return [
        "powershell.exe",
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        str(root / script),
        *args,
    ]


def last_line(text: str) -> str:
    """The last line of the text that is not blank, or an empty string."""
    lines = [ln.strip() for ln in text.splitlines() if ln.strip()]
    return lines[-1] if lines else ""


def vm_refusal(root: Path) -> str | None:
    """Why the suites VM cannot be used here, or None: not Windows, a CI run, or `suites.ps1 -Check`'s refusal (no
    Hyper-V, no VM, the VM running, ...), which leaves the VM as it is."""
    if os.name != "nt":
        return "not Windows"
    if os.environ.get("CI") or os.environ.get("GITHUB_ACTIONS"):
        return "a CI run"
    try:
        r = subprocess.run(
            powershell(root, SUITES_PS1, "-Check"),
            cwd=root,
            capture_output=True,
            text=True,
            timeout=VM_CHECK_SECONDS,
        )
    except (OSError, subprocess.TimeoutExpired) as e:
        return f"{SUITES_PS1} -Check did not run: {e}"
    if r.returncode == 0:
        return None
    why = last_line(r.stdout + r.stderr).removeprefix("suites-vm: refused: ").rstrip(".")
    return why or f"{SUITES_PS1} -Check: exit {r.returncode}"


class SuitesVM:
    """The suites VM for one `check` run (design D6): restored and filled (`suites.ps1 -Start`) before the first VM
    step, turned off (`-Stop`) after the last one and at the end of the run whatever happened. A refusal known when
    the run was planned, or a failed start, fails every VM step with its reason."""

    def __init__(
        self, root: Path, refusal: str | None = None, community: bool = False, emsdk: bool = False
    ):
        """The VM of a run, not yet started. `refusal` fails every VM step; `community` and `emsdk`
        say what `-Start` copies in besides the tree."""
        self.root = root
        self.refusal = refusal
        # The run has the step `community`: `-Start` also copies the community clones in (design D7).
        self.community = community
        # The run has a wasm step in the VM: `-Start` also copies the Emscripten SDK in (wasm-console, design D8).
        self.emsdk = emsdk
        self.started = False
        self.tried = False

    def start(self) -> str | None:
        """None when the VM is ready, else why it is not."""
        if self.refusal or self.started:
            return self.refusal
        self.tried = True
        print(f"suites VM: starting ({SUITES_PS1} -Start)", flush=True)
        try:
            r = subprocess.run(
                powershell(
                    self.root,
                    SUITES_PS1,
                    "-Start",
                    "-Tree",
                    str(self.root),
                    *(["-Community"] if self.community else []),
                    *(["-Emsdk", str(emsdk_root(self.root))] if self.emsdk else []),
                ),
                cwd=self.root,
                capture_output=True,
                text=True,
                timeout=VM_START_SECONDS,
            )
            out, code = r.stdout + r.stderr, r.returncode
        except (OSError, subprocess.TimeoutExpired) as e:
            out, code = str(e), 1
        for line in out.splitlines():
            if line.strip():
                print(f"  {line.rstrip()}", flush=True)
        if code != 0:
            self.refusal = (
                last_line(out).removeprefix("suites-vm: refused: ") or f"-Start: exit {code}"
            )
            self.stop()
            return self.refusal
        self.started = True
        return None

    def stop(self) -> None:
        """Turns the VM off when this run tried to start it."""
        if not self.tried:
            return
        self.tried = self.started = False
        try:
            r = subprocess.run(
                powershell(self.root, SUITES_PS1, "-Stop"),
                cwd=self.root,
                capture_output=True,
                text=True,
                timeout=VM_CHECK_SECONDS,
            )
            said = last_line(r.stdout + r.stderr).removeprefix("suites-vm: ")
            print(f"suites VM: {said or 'turned off'}", flush=True)
        except (OSError, subprocess.TimeoutExpired) as e:
            print(
                f"suites VM: {SUITES_PS1} -Stop did not run ({e}); the VM may still be on",
                flush=True,
            )


def cli_binary(root: Path, out) -> str | None:
    """The CLI tests' binary, built on the host (`cargo test --no-run`, its output to the step's log): its path
    relative to the tree, from cargo's messages, or None when it was not built."""
    free_running_builds_for(CLI_BUILD, root, out)
    r = subprocess.run(CLI_BUILD, cwd=root, stdout=subprocess.PIPE, stderr=out)
    found = None
    for line in r.stdout.decode("utf-8", "replace").splitlines():
        try:
            msg = json.loads(line)
        except ValueError:
            continue
        if (
            msg.get("reason") == "compiler-artifact"
            and msg.get("target", {}).get("name") == CLI_TARGET
        ):
            found = msg.get("executable") or found
    if r.returncode != 0 or not found:
        return None
    return Path(os.path.relpath(found, root)).as_posix()


# Set in every VM step (design D4): the runner then ignores --build-cache, also where a tool starts it
# (coverage.py), and the pass cache serves what passed while the rest builds cold.
NO_BUILD_CACHE = {"QB64RUST_NO_BUILD_CACHE": "1"}
# Also set in every VM step: the runner skips network programs on a Windows host, where Windows Defender Firewall
# asks the user about a program that opens a port (AGENTS.md working rule 6, 2026-11-05). The VM asks no one.
ALLOW_NETWORK = {"QB64RUST_ALLOW_NETWORK": "1"}
# And the clipboard programs, which the runner skips on a Windows host so that they do not overwrite the user's
# clipboard (DECISIONS.md 2026-11-07). No one uses the VM's clipboard.
ALLOW_CLIPBOARD = {"QB64RUST_ALLOW_CLIPBOARD": "1"}


def tree_commit(root: Path) -> dict[str, str]:
    """The tree's commit for a VM step, whose copy of the tree has no .git: `QB64RUST_TREE_COMMIT`, the short
    commit with ` + changes` when the tree differs from it, untracked files included, since the VM's copy holds them
    (tools/coverage/libqb_coverage.py names it in its summary; OpenSpec change libqb-coverage)."""
    head = subprocess.run(
        ["git", "-C", str(root), "rev-parse", "--short", "HEAD"], capture_output=True, text=True
    )
    if head.returncode != 0 or not head.stdout.strip():
        return {}
    status = subprocess.run(
        ["git", "-C", str(root), "status", "--porcelain"], capture_output=True, text=True
    )
    dirty = status.returncode != 0 or bool(status.stdout.strip())
    return {"QB64RUST_TREE_COMMIT": head.stdout.strip() + (" + changes" if dirty else "")}


def passed_seconds(record: dict | None) -> float:
    """The time of a step's last whole pass, from its record: `passed_seconds`, or for a record written before that
    field, its `seconds` when it passed. 0 when unknown."""
    if not record:
        return 0.0
    if "passed_seconds" in record:
        return float(record["passed_seconds"] or 0)
    return float(record.get("seconds", 0)) if record.get("result") == "pass" else 0.0


def vm_limit(root: Path, name: str) -> int:
    """Three times the step's last whole pass in the VM, else its last whole pass anywhere, at least VM_LIMIT_FLOOR
    (design D6). The VM's time first: the VM keeps no build cache, so a pass on the host can be far quicker."""
    record = read_record(root, name) or {}
    seconds = float(record.get("vm_passed_seconds") or 0) or passed_seconds(record)
    step = BY_NAME.get(name)
    return max(VM_LIMIT_FLOOR, step.vm_limit_floor if step else 0, int(3 * seconds))


def run_in_vm(p: Planned, root: Path, cmd: list[str], out, vm: SuitesVM | None) -> tuple[int, str]:
    """A step in the suites VM through step.ps1 (design D6), which prints the guest's log as it grows: the exit code
    and the note of the record."""
    why = vm.start() if vm else "no VM session in this run"
    if why:
        out.write(f"the suites VM cannot be used: {why}\n".encode())
        return 1, f"the suites VM cannot be used: {why}"
    copy = [EXE] if (root / EXE).is_file() else []
    cwd = ""
    if p.step.name == "cli":
        out.write(f"$ {' '.join(CLI_BUILD)}\n".encode())
        out.flush()
        binary = cli_binary(root, out)
        if binary is None:
            return 1, "the CLI tests' binary was not built"
        # The test binary takes the arguments after cargo's `--`: `--ignored` and the `--skip` of the formatter's
        # rewrites, which has a step of its own and starves the tests with deadlines beside it.
        cmd, cwd = [binary, *cmd[cmd.index("--") + 1 :]], CLI_DIR
        copy += [binary, CLI_COMPILER]
    # A file under target\ that the command names, such as a narrowed run's list (target/check/lists): git ignores
    # target\, so the tree's copy in the VM has none.
    copy += [a for a in cmd if a.startswith("target/") and a not in copy and (root / a).is_file()]
    job = {
        "step": p.step.name,
        "command": list(cmd),
        "first": list(p.step.vm_first) if p.step.vm_first else None,
        "cwd": cwd,
        "env": {
            **p.step.env,
            **emsdk_env(p.step, root),
            **NO_BUILD_CACHE,
            **ALLOW_NETWORK,
            **ALLOW_CLIPBOARD,
            **tree_commit(root),
        },
        "copy": copy,
        "outputs": list(p.step.outputs),
        "clears": list(p.step.clears),
        "limit": vm_limit(root, p.step.name),
    }
    path = state(root) / "vm" / f"{p.step.name}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(job, indent=1), encoding="utf-8")
    out.write(f"$ (in the suites VM, {cwd or '.'}) {' '.join(job['command'])}\n".encode())
    out.flush()
    try:
        rc = subprocess.run(
            powershell(root, STEP_PS1, "-Tree", str(root), "-Job", str(path)),
            cwd=root,
            stdout=out,
            stderr=subprocess.STDOUT,
            timeout=job["limit"] + VM_STEP_SLACK,
        ).returncode
    except subprocess.TimeoutExpired:
        # step.ps1 stops the step at its limit itself; this is for Hyper-V's cmdlets hanging around it.
        out.write(
            f"\nstep.ps1 did not end within {job['limit'] + VM_STEP_SLACK} s; it was stopped\n".encode()
        )
        return 1, f"in the suites VM; step.ps1 hung past {job['limit'] + VM_STEP_SLACK} s"
    return rc, "in the suites VM"


def clear(root: Path, files: tuple[str, ...]) -> None:
    """Removes the files, making their folders, so that a step writes them afresh."""
    for rel in files:
        p = root / rel
        p.unlink(missing_ok=True)
        p.parent.mkdir(parents=True, exist_ok=True)


def toolchain_path(root: Path) -> str:
    """What `qb64rust toolchain path` prints on the host, or "" when the release build is not there."""
    exe = root / EXE
    if not exe.is_file():
        return ""
    try:
        return subprocess.run(
            [str(exe), "toolchain", "path"], capture_output=True, text=True, timeout=60
        ).stdout
    except (OSError, subprocess.TimeoutExpired):
        return ""


def toolchain_note(root: Path) -> str | None:
    """The report's line when the host's builds use the QB64pe clone's toolchain, qb64rust's fallback, rather than an
    installed one (design D11): nothing noticed that until 2026-11-03."""
    lines = toolchain_path(root).splitlines()
    if len(lines) > 1 and lines[1].startswith("clone:"):
        return (
            "the programs built on the host use the QB64pe clone's C++ toolchain, qb64rust's fallback "
            "(`qb64rust toolchain path`); install one with `qb64rust toolchain install`"
        )
    return None


KEPT_FAILED_LOGS = 5


def keep_failed_log(root: Path, step: str, log: Path) -> str | None:
    """A copy of a failed step's log in target/check/logs/failed/<step>-<date>_<time>.log, since the step's own log is
    made again by its next run: it names what failed (on 2026-11-18 the names of the failures of a run were lost that
    way). The last KEPT_FAILED_LOGS of each step are kept. Returns the copy's path, relative to the root."""
    folder = log.parent / "failed"
    try:
        folder.mkdir(parents=True, exist_ok=True)
        copy = folder / f"{step}-{time.strftime('%Y-%m-%d_%H%M%S')}.log"
        shutil.copyfile(log, copy)
        # The names sort by time. The glob also matches a longer step's name (`clippy-linux-…` for `clippy`), so
        # each stem is checked whole.
        stem = re.compile(re.escape(step) + r"-\d{4}-\d\d-\d\d_\d{6}")
        mine = sorted(f for f in folder.glob(f"{step}-*.log") if stem.fullmatch(f.stem))
        for old in mine[:-KEPT_FAILED_LOGS]:
            old.unlink()
        return copy.relative_to(root).as_posix()
    except OSError:
        return None


# The folders cargo writes its executables to. A program left running from one of them (a `qb64rust serve` a
# session started in the background) holds its .exe, and on Windows cargo cannot replace it: the build fails with
# "failed to remove file … Access is denied" (2026-11-29, `nextest` and `lists`).
BUILD_FOLDERS = ("target/debug", "target/release")
IN_USE = ".in-use-"


def in_use(exe: Path) -> bool:
    """Whether a program runs from `exe`: Windows refuses to open a running executable for writing."""
    try:
        with exe.open("r+b"):
            return False
    except PermissionError:
        return True
    except OSError:
        return False


def free_running_builds(root: Path) -> list[str]:
    """Moves each executable of BUILD_FOLDERS that a running program holds to `<name>.in-use-<n>` beside it, and copies
    it back to its own name, so that cargo can replace the copy; Windows renames a running executable but does not
    delete it, and the program goes on from the renamed file. The copy keeps the file's bytes and time, so a command
    that builds nothing (`cargo fmt`, `cargo clippy`) leaves the path as it was, for the programs started from it next.
    The files moved aside earlier are deleted first, those whose program has ended. Returns the paths moved, relative
    to the root. Nothing is done elsewhere than on Windows, which deletes a running executable."""
    if os.name != "nt":
        return []
    moved = []
    for rel in BUILD_FOLDERS:
        folder = root / rel
        if not folder.is_dir():
            continue
        for old in folder.glob(f"*.exe{IN_USE}*"):
            try:
                old.unlink()
            except OSError:
                pass  # its program still runs
        for exe in folder.glob("*.exe"):
            if not in_use(exe):
                continue
            aside = exe.with_name(f"{exe.name}{IN_USE}{time.time_ns()}")
            try:
                exe.rename(aside)
            except OSError:
                continue  # cargo then reports the file, as before
            try:
                shutil.copy2(aside, exe)
            except OSError:
                pass  # the path stays empty until cargo writes it
            moved.append(aside.relative_to(root).as_posix())
    return moved


def free_running_builds_for(cmd, root: Path, out) -> None:
    """free_running_builds before a cargo command, each file moved named in the log `out` (bytes) or printed."""
    if not (isinstance(cmd, (list, tuple)) and cmd and cmd[0] == "cargo"):
        return
    for aside in free_running_builds(root):
        line = f"check: a running program holds its executable; moved it aside to {aside}, a copy in its place\n"
        if out is None:
            print(line, end="", flush=True)
        else:
            out.write(line.encode())
            out.flush()


def emsdk_env(step: Step, root: Path) -> dict[str, str]:
    """QB64RUST_EMSDK_ROOT for a step that needs the SDK: the same path on the host and in the VM (emsdk_root)."""
    return {EMSDK_ENV: str(emsdk_root(root))} if "emsdk" in step.external else {}


def run_step(
    p: Planned, root: Path, force: bool, nextest: bool, vm: SuitesVM | None = None
) -> dict:
    """Runs one planned step on the host or in the VM, writes its log and record, and returns the
    record."""
    logs = state(root) / "logs"
    logs.mkdir(parents=True, exist_ok=True)
    log = logs / f"{p.step.name}.log"
    started = time.time()
    # The runner as the run starts: a run in the VM reads its own copy, and the file may be edited meanwhile.
    runner_at_start = runner_state(root)
    again: list[str] = []
    if p.only == []:
        log.write_text("nothing of the list reached by the change\n", encoding="utf-8")
        rc, note = 0, "no program reached"
    else:
        cmd, note = command_of(p, root, force, nextest)
        env = {**os.environ, **p.step.env, **emsdk_env(p.step, root)}
        if p.where == GITHUB and p.step.vm:
            # As in the VM: GitHub's runner has no user whom a firewall question or a lost clipboard would reach.
            env.update({**ALLOW_NETWORK, **ALLOW_CLIPBOARD})
        shell = bash() if isinstance(cmd, str) else ""
        # A re-judge reads the stored results on the host, wherever they were made.
        in_vm = p.where == VM and not p.rejudge
        with log.open("wb") as out:
            if in_vm and isinstance(cmd, list):
                # The host's copies go first: a VM step that brings nothing back must not leave the last run's
                # counts or results for the steps after it (`builtins`, the `-list` steps) to read.
                clear(root, p.step.clears + tuple(o for o in p.step.outputs if o.endswith(".json")))
                rc, where_note = run_in_vm(p, root, cmd, out, vm)
                note = f"{note}; {where_note}" if note else where_note
            else:
                if not p.rejudge:
                    clear(root, p.step.clears)
                out.write(f"$ {cmd if isinstance(cmd, str) else ' '.join(cmd)}\n".encode())
                out.flush()
                if shell is None:
                    out.write(
                        b"Git's bash not found (from `git --exec-path`): the step is a bash line\n"
                    )
                    rc, note = 1, "Git's bash not found"
                else:
                    rc = run_on_host(cmd, shell, root, out, env)
        if rc != 0 and p.step.retry_failed and isinstance(cmd, list) and "--" in cmd:
            names = failed_tests(log.read_text(encoding="utf-8", errors="replace"))
            if 0 < len(names) <= p.step.retry_failed:
                rc, again = run_again(p, root, cmd, names, log, env, vm, in_vm)
                note = (f"{note}; " if note else "") + (
                    f"{'passed' if rc == 0 else 'failed again'}; run again: {', '.join(again)}"
                )
    record = {
        "fingerprint": p.inputs.fingerprint,
        "run_fingerprint": p.inputs.run,
        "merge": p.merge,
        "rejudged": p.rejudge,
        "where": p.where,
        "result": "pass" if rc == 0 else "fail",
        "started": started,
        "seconds": round(time.time() - started, 1),
        "log": log.relative_to(root).as_posix(),
        "note": note,
        "files": p.inputs.files,
        "lists": p.inputs.lists,
    }
    if p.narrowed:
        record["narrowed"] = p.narrowed
    if again:
        record["run_again"] = again
    if rc != 0:
        kept = keep_failed_log(root, p.step.name, log)
        if kept:
            record["kept"] = kept
    # The time of the step's last whole pass, anywhere and in the VM, which a VM step's limit is taken from
    # (`vm_limit`). A failure or a narrowed run keeps the earlier ones: a step that failed in a second must not cut
    # the next run's limit.
    previous = read_record(root, p.step.name)
    whole_pass = rc == 0 and p.only is None and not p.rejudge
    record["passed_seconds"] = record["seconds"] if whole_pass else passed_seconds(previous)
    in_vm_time = (
        record["seconds"]
        if whole_pass and p.where == VM
        else (previous or {}).get("vm_passed_seconds")
    )
    if in_vm_time:
        record["vm_passed_seconds"] = in_vm_time
    # The start of the step's last whole run with every program run, which only a forced run gives (`--force`
    # refreshes the pass cache). It counts with failures too, whose passes left the cache, but not when it was cut
    # short: the runner's line at the end tells. Any other run keeps the earlier date (design D5).
    every_program = (
        force and p.only is None and REFRESHED in log.read_text(encoding="utf-8", errors="replace")
    )
    uncached = started if every_program else (previous or {}).get("uncached")
    if uncached:
        record["uncached"] = uncached
    # The runner as that run had it, which `runner_note` compares with today's.
    runner = runner_at_start if every_program else (previous or {}).get("uncached_runner")
    if runner:
        record["uncached_runner"] = runner
    if p.step.name == BUILD:
        if rc == 0:
            # What `--keep-build` checks the binary against, so that it keeps only a build this step made.
            record["binary_sha256"] = binary_sha256(root)
        else:
            # A failed build leaves the last binary that built: its pass is kept for `--keep-build`.
            last = last_build_pass(previous)
            if last:
                record["last_pass"] = last
    if p.unrecorded:
        print("          not recorded: run on the build kept by --keep-build", flush=True)
    else:
        write_record(root, p.step.name, record)
    return record


# The step that builds the compiler, and the binary it makes, which `--keep-build` keeps.
BUILD = "build"
BUILT_BINARY = "target/release/qb64rust" + (".exe" if os.name == "nt" else "")


def binary_sha256(root: Path) -> str | None:
    """SHA-256 of the built compiler, or None when there is none."""
    try:
        return hashlib.sha256((root / BUILT_BINARY).read_bytes()).hexdigest()
    except OSError:
        return None


def last_build_pass(record: dict | None) -> dict | None:
    """The build's last pass as `--keep-build` needs it: when it started, its fingerprint, files and binary. From
    the record itself when it passed, else from the pass it kept."""
    if not record:
        return None
    if record.get("result") == "pass":
        if not record.get("binary_sha256"):
            return None
        return {k: record.get(k) for k in ("started", "fingerprint", "files", "binary_sha256")}
    return record.get("last_pass")


def kept_build(root: Path, record: dict | None) -> tuple[dict | None, str]:
    """The build's last pass that `--keep-build` may keep, or None and why not: there must be one, recorded with
    its binary, and the binary must be the one it made."""
    last = last_build_pass(record)
    if not last:
        return None, (
            "no passing build recorded with its binary (a build that passed after --keep-build was added records "
            "one)"
        )
    if binary_sha256(root) != last["binary_sha256"]:
        return None, (
            f"{BUILT_BINARY} is not the binary the build of {when(last['started'])} made (built since by something "
            "else, or removed)"
        )
    return last, ""


def uncached_line(root: Path, now: float | None = None) -> str:
    """The line of `check merge` and `check status` on the last uncached run: the oldest of the whole suites' last
    runs of every program, and that one is due when a suite has none or it is more than UNCACHED_DAYS old
    (design D5). It changes nothing that is planned."""
    now = time.time() if now is None else now
    dates = {n: (read_record(root, n) or {}).get("uncached") for n in UNCACHED_STEPS}
    due = "; an uncached run is due: `just merge --force`"
    missing = [n for n, t in dates.items() if not t]
    if missing:
        return f"last uncached run: none for {describe(missing)}{due}"
    oldest = min(dates, key=lambda n: dates[n])
    days = (now - dates[oldest]) / 86400
    return (
        f"last uncached run: {when(dates[oldest])}, {days:.0f} days ago ({oldest})"
        f"{due if days > UNCACHED_DAYS else ''}{runner_note(root)}"
    )


def runner_state(root: Path) -> dict[str, str] | None:
    """The runner's file as it is in the tree: its hash, and the value its RUNNER_PASS_VERSION line gives (empty
    when the line is not found). None when the file cannot be read."""
    try:
        data = (root / RUNNER).read_bytes()
    except OSError:
        return None
    m = RUNNER_VERSION_LINE.search(data)
    return {
        "sha256": hashlib.sha256(data).hexdigest(),
        "version": m.group(1).decode(errors="replace") if m else "",
    }


def runner_note(root: Path) -> str:
    """What `uncached_line` adds when the runner's file changed since a whole suite's last uncached run and its
    RUNNER_PASS_VERSION did not: the pass cache may then serve a pass that the old runner gave. A raised version
    runs every program again, so it needs no word. Empty when no record holds the runner, or nothing changed."""
    today = runner_state(root)
    if today is None:
        return ""
    for name in UNCACHED_STEPS:
        then = (read_record(root, name) or {}).get("uncached_runner")
        if then and then["sha256"] != today["sha256"] and then["version"] == today["version"]:
            return (
                f"; {Path(RUNNER).name} changed since, with RUNNER_PASS_VERSION still {today['version']}: "
                "raise it if the change alters how a program is built, run or judged"
            )
    return ""


def run_on_host(cmd: list[str] | str, shell: str, root: Path, out, env: dict[str, str]) -> int:
    """Runs a step's command on the host, a str through bash, its output into the log `out`; returns the exit
    code."""
    argv = [shell, "-c", cmd] if isinstance(cmd, str) else cmd
    free_running_builds_for(cmd, root, out)
    return subprocess.run(argv, cwd=root, stdout=out, stderr=subprocess.STDOUT, env=env).returncode


def failed_tests(log: str) -> list[str]:
    """The tests that libtest names under the log's last `failures:` heading, the list at the end of its report;
    none when there is no such heading (the binary crashed or was not built)."""
    lines = log.splitlines()
    heads = [i for i, line in enumerate(lines) if line.strip() == "failures:"]
    if not heads:
        return []
    names = []
    for line in lines[heads[-1] + 1 :]:
        if line.startswith("    ") and line.strip():
            names.append(line.strip())
        elif line.strip() or names:
            break
    return names


def run_again(
    p: Planned,
    root: Path,
    cmd: list[str],
    names: list[str],
    log: Path,
    env: dict[str, str],
    vm: SuitesVM | None,
    in_vm: bool,
) -> tuple[int, list[str]]:
    """Runs a step's failed tests once more, in the place the step ran, with its command up to `--` and then
    `--ignored --exact` and their names (design D9). The output goes on in the step's log. Returns the exit code
    and the names."""
    again = [*cmd[: cmd.index("--") + 1], "--ignored", "--exact", *names]
    with log.open("ab") as out:
        out.write(
            f"\ncheck: {len(names)} failed test(s) run once more: {', '.join(names)}\n".encode()
        )
        if in_vm:
            # run_in_vm writes the command itself.
            rc, _ = run_in_vm(p, root, again, out, vm)
        else:
            out.write(f"$ {' '.join(again)}\n".encode())
            out.flush()
            rc = run_on_host(again, "", root, out, env)
    return rc, names


def when(t: float) -> str:
    """A time as `YYYY-MM-DD HH:MM`, local time."""
    return time.strftime("%Y-%m-%d %H:%M", time.localtime(t))


def in_vm_word(where: str | None) -> str:
    """The words " in the VM" or " on GitHub" for a step that ran there, else nothing."""
    return {VM: " in the VM", GITHUB: " on GitHub"}.get(where or "", "")


def print_plan(plan: Plan) -> None:
    """Prints the steps that stand, are left and will run."""
    for step, record in plan.standing:
        print(
            f"  standing  {step.name:<18} passed{in_vm_word(record.get('where'))} {when(record['started'])}, "
            f"{record['seconds']:g}s"
        )
    if plan.kept:
        last, changed = plan.kept
        print(
            f"  kept      {BUILD:<18} the build of {when(last['started'])} (--keep-build); its sources differ from "
            f"the tree's: {changed}. The steps that need it run unrecorded."
        )
    for step, why in plan.left:
        print(f"  left      {step.name:<18} for `check full` ({why})")
    for p in plan.run:
        extra = f" [{len(p.only)} program(s)]" if p.only else ""
        print(f"  to run    {p.step.name:<18} {p.reason}{extra}{in_vm_word(p.where)}")
    if not plan.run:
        print("nothing to run")


def uses_vm(p: Planned) -> bool:
    """Whether the planned step runs in the VM."""
    return p.where == VM and not p.rejudge and p.only != []


def execute(root: Path, plan: Plan, force: bool, what: str = "") -> int:
    """Runs the plan's steps in order, skipping those whose needs failed, and starts and stops the
    VM around its VM steps. Writes the history; returns 1 when a step failed."""
    nextest = have_nextest()
    failed = 0
    failed_names: set[str] = set()
    skipped: set[str] = set()
    ran: dict[str, list] = {}
    kept: dict[str, str] = {}
    started = time.time()
    steps_in_order = order(plan.run, root)
    in_vm = [p for p in steps_in_order if uses_vm(p)]
    vm = (
        SuitesVM(
            root,
            plan.vm_refusal,
            any("community" in p.step.external for p in in_vm),
            any("emsdk" in p.step.external for p in in_vm),
        )
        if in_vm
        else None
    )
    told_toolchain = False
    try:
        for p in steps_in_order:
            # A step that reads what its needs wrote runs after a failed one, not after one that did not run.
            broken = [
                n
                for n in before(p.step)
                if n in (skipped if p.step.after_failure else failed_names)
            ]
            missing = emsdk_missing(p.step, root)
            if broken:
                # Run on an older build, its result would say nothing of this one: not run, not recorded.
                why = ", ".join(
                    f"{n} {'did not run' if n in skipped else 'failed'}" for n in broken
                )
                print(f"  SKIP    {p.step.name:<18} not run: {why}", flush=True)
                failed += 1
                failed_names.add(p.step.name)
                skipped.add(p.step.name)
                ran[p.step.name] = ["skip", 0]
            elif missing:
                # A wasm step without the SDK (spec testing/check-workflow): not run, not recorded, and no failure
                # but in a merge, which must hold every step.
                print(f"  SKIP    {p.step.name:<18} not run: {missing}", flush=True)
                skipped.add(p.step.name)
                ran[p.step.name] = ["skip", 0]
                if p.merge:
                    failed += 1
                    failed_names.add(p.step.name)
            else:
                builds_here = (
                    p.where in (HOST, GITHUB)
                    and "toolchain" in p.step.external
                    and p.only != []
                    and not p.rejudge
                )
                if builds_here and not told_toolchain:
                    told_toolchain = True
                    note = toolchain_note(root)
                    if note:
                        print(f"note: {note}", flush=True)
                print(f"run       {p.step.name}{in_vm_word(p.where)} ...", flush=True)
                r = run_step(p, root, force, nextest, vm)
                ran[p.step.name] = [r["result"], r["seconds"]]
                tag = "PASS" if r["result"] == "pass" else "FAIL"
                note = f"  ({r['note']})" if r["note"] else ""
                print(
                    f"  {tag}    {p.step.name:<18} {r['seconds']:g}s  {r['log']}{note}", flush=True
                )
                if r["result"] != "pass":
                    failed += 1
                    failed_names.add(p.step.name)
                    if r.get("kept"):
                        kept[p.step.name] = r["kept"]
                        print(f"          its log kept: {r['kept']}", flush=True)
            # The VM is off before the steps after the last VM step: the sandbox family's VM may start then.
            if vm and p is in_vm[-1]:
                vm.stop()
    finally:
        if vm:
            vm.stop()
    print(f"{len(plan.run) - failed} passed, {failed} failed, {len(plan.standing)} standing")
    log_history(root, what, ran, plan, time.time() - started, kept)
    return 1 if failed else 0


# --- The history of runs ----------------------------------------------------------------------------------------


def history_path(root: Path) -> Path:
    """The file of the history of runs, one JSON line each."""
    return state(root) / "history.jsonl"


def log_history(
    root: Path,
    what: str,
    ran: dict[str, list],
    plan: Plan | None,
    seconds: float,
    kept: dict[str, str] | None = None,
) -> None:
    """One line per `check` run in target/check/history.jsonl: what was asked, each step run with its result and
    seconds, the steps that stood and those left to `full`, the wall time, and the kept copy of each failed step's
    log (`keep_failed_log`). `check history` sums it per day, the
    measure of the time testing takes (the change testing-reset; the record of tools\\testtime, archived, did this
    from the session logs)."""
    line = {
        "date": time.strftime("%Y-%m-%d %H:%M:%S"),
        "what": what,
        "seconds": round(seconds, 1),
        "ran": ran,
        "standing": [s.name for s, _ in plan.standing] if plan else [],
        "left": [s.name for s, _ in plan.left] if plan else [],
    }
    if kept:
        line["kept"] = kept
    try:
        p = history_path(root)
        p.parent.mkdir(parents=True, exist_ok=True)
        with p.open("a", encoding="utf-8") as f:
            f.write(json.dumps(line) + "\n")
    except OSError:
        pass


def read_history(root: Path) -> list[dict]:
    """The runs of the history, skipping lines that cannot be read."""
    try:
        lines = history_path(root).read_text(encoding="utf-8").splitlines()
    except OSError:
        return []
    out = []
    for line in lines:
        try:
            out.append(json.loads(line))
        except ValueError:
            pass
    return out


def history(root: Path, days: int) -> int:
    """Per day: the runs, the steps run and standing, the failures and the wall time; then the steps that took the
    most time over those days."""
    rows = read_history(root)
    if not rows:
        print("no runs recorded yet (target/check/history.jsonl)")
        return 0
    by_day: dict[str, list[dict]] = {}
    for r in rows:
        by_day.setdefault(r["date"][:10], []).append(r)
    shown = sorted(by_day)[-days:]
    print(f"  {'day':<10} {'runs':>4} {'ran':>4} {'stood':>5} {'failed':>6} {'wall':>8}")
    per_step: dict[str, list[float]] = {}
    for day in shown:
        runs = by_day[day]
        ran = sum(len(r["ran"]) for r in runs)
        stood = sum(len(r["standing"]) for r in runs)
        bad = sum(1 for r in runs for res, _ in r["ran"].values() if res != "pass")
        wall = sum(r["seconds"] for r in runs)
        print(f"  {day:<10} {len(runs):>4} {ran:>4} {stood:>5} {bad:>6} {wall / 60:>7.1f}m")
        for r in runs:
            for name, (_, s) in r["ran"].items():
                t = per_step.setdefault(name, [0, 0.0])
                t[0] += 1
                t[1] += s
    print("  the steps that took the most time:")
    for name, (n, s) in sorted(per_step.items(), key=lambda kv: -kv[1][1])[:8]:
        print(f"    {name:<16} {n:>4} runs {s / 60:>7.1f}m")
    return 0


def estimate(root: Path, plan: Plan) -> float:
    """The seconds the plan's steps took last time, with a default for a step that never ran."""
    return sum(
        float((read_record(root, p.step.name) or {}).get("seconds", UNKNOWN_SECONDS))
        for p in plan.run
        if p.only != []
    )


def to_background(root: Path, argv: list[str]) -> int:
    """Starts this run again in the background with `--wait`, hands it the lock and its log, and
    returns at once."""
    log = state(root) / "run.log"
    log.parent.mkdir(parents=True, exist_ok=True)
    out = log.open("wb")
    # The run in the background holds the lock this one took (`take_lock`).
    env = {**os.environ, HANDED_LOCK: "1"}
    kw: dict = {
        "cwd": root,
        "stdout": out,
        "stderr": subprocess.STDOUT,
        "stdin": subprocess.DEVNULL,
        "env": env,
    }
    if os.name == "nt":
        # A console of its own that is never shown, which every program the run starts shares. With no console at
        # all (DETACHED_PROCESS), Windows opened a new window for each console program a step started.
        kw["creationflags"] = subprocess.CREATE_NO_WINDOW | subprocess.CREATE_NEW_PROCESS_GROUP
    else:
        kw["start_new_session"] = True
    child = subprocess.Popen([sys.executable, str(Path(__file__).resolve()), *argv, "--wait"], **kw)
    hand_lock(root, child.pid)
    print(
        f"running in the background; report: {log.relative_to(root).as_posix()} (`check status` for each step)"
    )
    return 0


# --- One run at a time --------------------------------------------------------------------------------------------

# Set by `to_background` for the run it starts, which then holds the lock without taking it.
HANDED_LOCK = "QB64RUST_CHECK_HANDED_LOCK"


def lock_path(root: Path) -> Path:
    """The lock file that lets one run at a time."""
    return state(root) / "run.lock"


def process_started(pid: int) -> float | None:
    """When the process `pid` started (seconds since the epoch), or None when no such process is running."""
    if os.name == "nt":
        import ctypes
        from ctypes import wintypes

        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
        kernel.GetProcessTimes.argtypes = [wintypes.HANDLE] + [
            ctypes.POINTER(wintypes.FILETIME)
        ] * 4
        kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        handle = kernel.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
        if not handle:
            # Access denied: a process that runs but may not be read, so counted as running (it started long ago).
            return 0.0 if ctypes.get_last_error() == 5 else None
        try:
            code = wintypes.DWORD()
            if (
                not kernel.GetExitCodeProcess(handle, ctypes.byref(code)) or code.value != 259
            ):  # STILL_ACTIVE
                return None
            times = [wintypes.FILETIME() for _ in range(4)]
            if not kernel.GetProcessTimes(handle, *(ctypes.byref(t) for t in times)):
                return None
            ticks = (times[0].dwHighDateTime << 32) | times[0].dwLowDateTime
            return ticks / 1e7 - 11644473600  # 100 ns ticks since 1601
        finally:
            kernel.CloseHandle(handle)
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return None
    except PermissionError:
        pass
    return 0.0  # running; its start time is not needed off Windows, where process IDs are not soon reused


FRESH_LOCK_SECONDS = 10


def lock_holder(root: Path) -> dict | None:
    """The run holding the lock, or None when there is no lock or its process has ended. A process ID that
    started after the lock was written is another program's, given the ID of a run that ended. A lock that cannot
    be read is held while it is new: a run is writing it."""
    lock = lock_path(root)
    try:
        text = lock.read_text(encoding="utf-8")
        age = time.time() - lock.stat().st_mtime
    except OSError:
        return None
    try:
        held = json.loads(text)
        pid, written = int(held["pid"]), float(held["written"])
    except (ValueError, KeyError, TypeError):
        return (
            {"pid": "?", "what": "?", "started": time.time() - age}
            if age < FRESH_LOCK_SECONDS
            else None
        )
    started = process_started(pid)
    if started is None or started > written + 1:
        return None
    # 0.0: running, but when it started could not be read (another account's or a protected process, or not on
    # Windows), so it may be a process that took the ID of a run that ended.
    return {**held, "unknown": True} if started == 0.0 else held


def write_lock(root: Path, pid: int, what: str, exclusive: bool) -> bool:
    """Writes the lock file for the process; with `exclusive`, False when another run holds it."""
    lock = lock_path(root)
    lock.parent.mkdir(parents=True, exist_ok=True)
    text = json.dumps({"pid": pid, "what": what, "started": time.time(), "written": time.time()})
    try:
        with lock.open("x" if exclusive else "w", encoding="utf-8") as f:
            f.write(text)
    except FileExistsError:
        return False
    return True


def take_lock(root: Path, what: str) -> str | None:
    """Takes the lock for this run: None when taken, else why not. A second `check` that would run steps refuses
    while one runs: two runs mixed their reports in run.log, and the test runner's own lock failed the second
    run's suite step (2026-11-18). A lock whose process has ended is taken over, with a line saying so."""
    if os.environ.pop(HANDED_LOCK, None):
        return None
    lock = lock_path(root)
    name = lock.relative_to(root).as_posix()
    # Windows refuses to move a file another process has open for a moment (`check status` reading the lock), so
    # each try that met another process waits a little before the next.
    for _ in range(50):
        if write_lock(root, os.getpid(), what, exclusive=True):
            return None
        try:
            seen = lock.read_bytes()
        except OSError:
            time.sleep(0.02)
            continue
        held = lock_holder(root)
        if held is not None:
            report = " (its report: target/check/run.log)" if held.get("background") else ""
            unknown = (
                f" If process {held['pid']} is not a `check`, it only took the ID of a run that ended: delete {name}."
                if held.get("unknown")
                else ""
            )
            return (
                f"check {what} refused: `check {held.get('what', '?')}` is running, process {held['pid']}, started "
                f"{when(float(held['started']))}{report}. Run it again when that one has ended; `check status` "
                f"shows each step meanwhile.{unknown}"
            )
        # The stale lock is moved aside, not deleted: another run may have taken it over and written its own in
        # the meantime, and that one must not be lost. What was moved is put back unless it is what was judged.
        aside = lock.with_name(f"run.lock.{os.getpid()}")
        try:
            os.replace(lock, aside)
        except OSError:
            time.sleep(0.02)
            continue
        try:
            judged = aside.read_bytes() == seen
        except OSError:
            aside.unlink(missing_ok=True)
            continue
        if judged:
            aside.unlink()
            print(f"note: {name} was left by a run that ended; taken over")
        else:
            try:
                os.link(
                    aside, lock
                )  # fails when a third run has taken the lock meanwhile; that one holds it
            except OSError:
                pass
            aside.unlink()
    return f"check {what} refused: could not take {name}"


def hand_lock(root: Path, pid: int) -> None:
    """The lock passes to the run in the background, which releases it when it ends."""
    try:
        held = json.loads(lock_path(root).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        held = {"what": "?", "started": time.time()}
    held.update(pid=pid, written=time.time(), background=True)
    # Written whole and then swapped in, so that a run reading the lock never finds it empty. Windows refuses the
    # swap while another process has the file open for a moment, so it is tried again.
    new = lock_path(root).with_name(f"run.lock.{os.getpid()}")
    new.write_text(json.dumps(held), encoding="utf-8")
    for attempt in range(50):
        try:
            os.replace(new, lock_path(root))
            return
        except PermissionError:
            if attempt == 49:
                raise
            time.sleep(0.02)


def release_lock(root: Path) -> None:
    """Removes the lock when this process holds it (not once it was handed to a run in the background)."""
    try:
        if int(json.loads(lock_path(root).read_text(encoding="utf-8"))["pid"]) == os.getpid():
            lock_path(root).unlink()
    except (OSError, ValueError, KeyError, TypeError):
        pass


def worktrees(root: Path) -> list[Path]:
    """The folders of the repository's worktrees, the checkout's too (`git worktree list`)."""
    r = subprocess.run(
        ["git", "-C", str(root), "worktree", "list", "--porcelain"], capture_output=True, text=True
    )
    return [
        Path(ln[len("worktree ") :]) for ln in r.stdout.splitlines() if ln.startswith("worktree ")
    ]


def other_runs(root: Path) -> list[str]:
    """A note for each run going in another worktree of the repository. It is a warning, not a refusal: the suites
    VM and WSL share the host's cores, so a run here slows that one and its programs may miss their timeouts
    (docs/rules/testing.md rule 6, 2026-12-09), but the user may want both."""
    notes = []
    here = root.resolve()
    for tree in worktrees(root):
        if tree.resolve() == here:
            continue
        held = lock_holder(tree)
        if held is not None:
            started = f", started {when(float(held['started']))}" if "started" in held else ""
            notes.append(
                f"note: `check {held.get('what', '?')}` is running in the worktree {tree.name} (process "
                f"{held['pid']}{started}): this run slows it, and its programs may miss their timeouts"
            )
    return notes


def dirty(root: Path) -> list[str]:
    """The files of FULL_CLEAN that differ from what git has."""
    out = subprocess.run(
        ["git", "status", "--porcelain", "--", *FULL_CLEAN],
        cwd=root,
        capture_output=True,
        text=True,
    ).stdout
    return [line[3:] for line in out.splitlines() if line.strip()]


# --- Targets ----------------------------------------------------------------------------------------------------

SUITE_FOLDERS = {
    "verification": "verification",
    "tests/verification": "verification",
    "tests/corpus": "slice",
    "tests/upstream": "upstream",
    "tests/callsite": "callsite",
    "tests/sandbox": "sandbox",
    "tests/differential": "differential",
    "tests/format": "format-corpus",
    "tools": "tools",
}


def crate_package(root: Path, folder: Path) -> str | None:
    """The package name in the folder's Cargo.toml, or None."""
    toml = root / folder / "Cargo.toml"
    if not toml.is_file():
        return None
    m = re.search(r'^name\s*=\s*"([^"]+)"', toml.read_text(encoding="utf-8"), re.MULTILINE)
    return m.group(1) if m else None


def find_program(root: Path, name: str) -> tuple[str, list[str]] | None:
    """The runner's suite and selection for a program named alone: a verification program, a corpus program or
    script, or a compile-suite program."""
    base = name.split(".")[0]
    if (root / "verification" / f"{base}.bas").is_file():
        return "verification", [name]
    for bas in sorted((root / "tests" / "corpus").rglob(f"{base}.bas")):
        group = bas.parent.relative_to(root / "tests" / "corpus").as_posix()
        return "corpus", ["--list", f"{group}/{name}"]
    for bas in sorted((root / "tests" / "upstream" / "compile_tests").glob(f"*/{base}.bas")):
        return "compile", ["--list", f"{bas.parent.name}/{name}"]
    return None


def target_command(root: Path, target: str, force: bool) -> tuple[list[str], Path | None] | str:
    """The command for `check <target>` (a step name is run as a step instead), or the reason there is none."""
    t = target.replace("\\", "/").rstrip("/")
    nextest = have_nextest()
    if t.startswith("crates/") and t.count("/") == 1:
        pkg = crate_package(root, Path(t))
        if not pkg:
            return f"{t} is not a crate folder"
        if nextest:
            return ["cargo", "nextest", "run", "-p", pkg, "--no-fail-fast"], None
        return ["cargo", "test", "-p", pkg, "--no-fail-fast"], None
    if t.startswith("tools/") and (root / t).is_dir():
        return ["python", "-m", "unittest", "discover", "-s", t, "-p", "test_*.py"], None
    found = find_program(root, t)
    if found is None:
        return f"no step, crate, suite folder, list or program named {target}"
    suite, selection = found
    tmp = None
    if selection[0] == "--list":
        tmp = state(root) / "lists" / "target.list"
        tmp.parent.mkdir(parents=True, exist_ok=True)
        tmp.write_text(selection[1] + "\n", encoding="utf-8")
        selection = ["--list", tmp.relative_to(root).as_posix()]
    from steps import CACHES, runner  # pylint: disable=import-outside-toplevel

    caches = list(CACHES)
    if force:
        caches = caches[:4]
    return list(runner(suite, *caches, *selection)), tmp


def no_clone(root: Path) -> str | None:
    """Why `full` and `merge` cannot run here, or None: their steps read the reference clone beside the checkout,
    and a worktree made elsewhere has none (it would fail step by step, an hour into the run)."""
    clone = root.parent / "QB64pe"
    if (clone / "internal" / "c").is_dir():
        return None
    return (
        f"no reference clone at {clone.as_posix()}: a worktree goes beside the checkout, so that ../QB64pe and "
        "../qb45 are the same folders (docs/LAYOUT.md, its rows of the folders beside the repo)."
    )


def program_needs(cmd: list[str]) -> list[str]:
    """The steps a runner command of `check <program>` needs first: those of its suite's step (the release build,
    and for a verification program the v37 libraries)."""
    suite = cmd[cmd.index("--suite") + 1]
    own = next((s for s in STEPS if s.suite == suite), None)
    return list(own.needs) if own else ["build"]


COMMUNITY_PARTIAL = "community-partial"


def community_repos(root: Path, target: str) -> list[str] | str | None:
    """The repositories of a target `community/<name>[,<name>...]`, in its order; the reason it is not a good one;
    or None when the target is of another form. Each name must be a repository of tests/community/repos.toml."""
    t = target.replace("\\", "/").rstrip("/")
    if not t.startswith("community/"):
        return None
    names = [n.strip() for n in t.removeprefix("community/").split(",") if n.strip()]
    if not names:
        return "name the repositories: community/<name>[,<name>...]"
    manifest = (root / "tests" / "community" / "repos.toml").read_text(encoding="utf-8")
    known = set(re.findall(r'^name\s*=\s*"([^"]+)"', manifest, re.MULTILINE))
    unknown = [n for n in names if n not in known]
    if unknown:
        return f"no repository named {', '.join(unknown)} in tests/community/repos.toml"
    return list(dict.fromkeys(names))


def step_of_target(target: str) -> str | None:
    """The step a target names: a step's name, a suite folder, or a list a step runs. None when it
    names none."""
    t = target.replace("\\", "/").rstrip("/")
    if t in BY_NAME:
        return t
    if t in SUITE_FOLDERS:
        return SUITE_FOLDERS[t]
    for s in STEPS:
        if s.program_list == t or (
            isinstance(s.command, tuple) and t.endswith(".list") and t in s.command
        ):
            return s.name
    return None


# --- The command line -------------------------------------------------------------------------------------------


def github_line(root: Path, head: str | None = None) -> str | None:
    """The line of `check status` on the merge last fetched from GitHub by tools/check/fetch_merge.py: its run, its
    commit against the checkout's HEAD, and its steps that did not pass. None when no run was fetched."""
    folder = state(root) / "github"
    try:
        run = json.loads((folder / "run.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None
    if head is None:
        r = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "HEAD"], capture_output=True, text=True
        )
        head = r.stdout.strip()
    sha = run.get("headSha", "")
    of = "this commit" if sha and sha == head else f"commit {sha[:10]}, not this one"
    results = {}
    for p in sorted(folder.glob("*.json")):
        if p.name == "run.json":
            continue
        try:
            results[p.stem] = json.loads(p.read_text(encoding="utf-8")).get("result")
        except (OSError, ValueError):
            results[p.stem] = None
    failed = [n for n, r in results.items() if r != "pass"]
    steps = f"failed: {', '.join(failed)}" if failed else f"all {len(results)} steps passed"
    return (
        f"merge on GitHub: run {run.get('run', '?')} of {of}, {run.get('conclusion', '?')}; {steps}"
    )


def status(root: Path) -> int:
    """Prints each step's last run, whether it still stands, and the run going on now."""
    # Each step judged in the place its last run was in.
    # Planned by name: the full layer's steps, and those of no layer, which no layer's plan holds.
    names = [s.name for s in STEPS if s.layer != MERGE]
    stands = {
        place: {s.name for s, _ in make_plan(root, FULL, names=names, where=place).standing}
        for place in (HOST, VM)
    }
    for step in STEPS:
        r = read_record(root, step.name)
        if r is None:
            print(f"  never run {step.name}")
            continue
        where = r.get("where", HOST)
        standing = step.name in stands.get(where, stands[HOST])
        state_word = (
            "standing" if standing else ("FAILED" if r.get("result") != "pass" else "to run")
        )
        print(
            f"  {state_word:<9} {step.name:<18} {r['result']}{in_vm_word(where)} {when(r['started'])}, "
            f"{r['seconds']:g}s  {r['log']}"
        )
    lock = state(root) / "run.log"
    if lock.is_file():
        print(
            f"last background report: {lock.relative_to(root).as_posix()}, {when(lock.stat().st_mtime)}"
        )
    held = lock_holder(root)
    if held:
        print(
            f"running now: `check {held.get('what', '?')}`, process {held['pid']}, started {when(held['started'])}"
        )
    # Only in a tree where a merge ran: the dates are in that tree's records, so another has none to show.
    if any((read_record(root, s.name) or {}).get("merge") for s in STEPS):
        print(uncached_line(root))
    fetched = github_line(root)
    if fetched:
        print(fetched)
    return 0


def main(argv: list[str] | None = None, root: Path = ROOT) -> int:
    """Runs what the command line asks for: a layer, a step or a target, or `status` or `history`.
    Takes the lock so that one run goes at a time."""
    argv = list(sys.argv[1:] if argv is None else argv)
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument(
        "what",
        help="quick, full, merge, status, history, or a step, crate folder, suite folder, list or program",
    )
    ap.add_argument(
        "--force",
        action="store_true",
        help="run again what stands, and every program of a suite, refreshing the pass cache",
    )
    ap.add_argument("--plan", action="store_true", help="print the plan, run nothing")
    ap.add_argument(
        "--wait", action="store_true", help="run in the foreground however long it takes"
    )
    ap.add_argument(
        "--days", type=int, default=14, help="history: how many of the last days with runs to show"
    )
    ap.add_argument(
        "--where",
        choices=(HOST, VM),
        help="where the steps that run programs run: the host, or the suites VM (default: the VM for full and "
        "merge, the host otherwise)",
    )
    ap.add_argument(
        "--builtins",
        default="",
        help='quick: the built-ins a change of libqb alone reaches ("PRINT _PRINTSTRING"); the program steps run '
        "only the programs whose coverage records of the last merge hold them",
    )
    ap.add_argument(
        "--uncommitted",
        action="store_true",
        help="full: run on uncommitted changes rather than refuse (do not edit crates/, libqb/ or tests/ meanwhile)",
    )
    ap.add_argument(
        "--part",
        choices=PARTS,
        help="merge: only the writers, the Windows steps or the Linux steps, one job each of a merge on GitHub's "
        "runners (.github/workflows/merge.yml)",
    )
    ap.add_argument(
        "--keep-build",
        action="store_true",
        help="keep the last build that passed when the compiler's sources changed (another session's unfinished "
        "work); the steps that need it run, and their results are not recorded",
    )
    a = ap.parse_args(argv)
    if a.keep_build and (a.what in (FULL, MERGE) or a.force):
        print(
            "--keep-build refused: with --force, `check full` or `check merge`, whose results are to describe the "
            "tree or a commit"
        )
        return 2
    if a.keep_build and a.what == BUILD:
        print(
            "--keep-build refused: `check build` asks for a build, and --keep-build would run none"
        )
        return 2
    if a.uncommitted and a.what != FULL:
        why = ": a merge's results are to describe the merge commit" if a.what == MERGE else ""
        print(f"--uncommitted applies to `check {FULL}` only{why}")
        return 2
    if a.part and a.what != MERGE:
        print(f"--part applies to `check {MERGE}` only")
        return 2
    if a.what == "status":
        return status(root)
    if a.what == "history":
        return history(root, a.days)
    if a.plan:
        return run_asked(a, argv, root)
    refused = take_lock(root, a.what)
    if refused:
        print(refused)
        return 2
    for note in other_runs(root):
        print(note, flush=True)
    try:
        return run_asked(a, argv, root)
    finally:
        release_lock(root)


def run_asked(a: argparse.Namespace, argv: list[str], root: Path) -> int:
    """What `main` was asked for, other than `status` and `history`: a layer, a step or a target."""
    keep_build = getattr(a, "keep_build", False)
    if a.what in (QUICK, FULL, MERGE):
        if a.what != QUICK and not a.plan:
            changes = dirty(root)
            if changes and a.uncommitted:
                # The user's choice, 2026-11-03: a commit before every full run costs a staging round. The line goes
                # into the report; the results stand by the files' contents, as always.
                print(
                    f"note: running on uncommitted changes under {', '.join(FULL_CLEAN)} ({describe(changes)}), "
                    "--uncommitted; an edit there during the run may leave a pass for files it did not test",
                    flush=True,
                )
            elif changes:
                print(
                    f"check {a.what} refused: uncommitted changes under {', '.join(FULL_CLEAN)} "
                    f"({describe(changes)}). Its results are to describe one commit: commit, then run it in a "
                    f"worktree of the commit (`git worktree add ../qb64rust-full HEAD`, then `just {a.what}` there; "
                    f"or `git checkout <commit>` in the worktree you have: what stands is not run again)."
                )
                return 2
            missing = no_clone(root)
            if missing:
                print(f"check {a.what} refused: {missing}")
                return 2
        where, refusal = choose_place(root, a.what, a.where)
        if a.what == MERGE:
            writers = make_plan(
                root, FULL, a.force, [s.name for s in STEPS if s.first], merge=True, where=where
            )
            # Another part's job applies the writers' changes from the writers' job (design D2).
            print_plan(keep_part(writers, a.part))
        builtins = tuple(a.builtins.split())
        if builtins and a.what == QUICK and not sorted((root / COUNTS).glob("*.txt")):
            print(
                f"--builtins ignored: no coverage records in {COUNTS} (written by `check merge`)",
                flush=True,
            )
        plan = keep_part(
            make_plan(root, a.what, a.force, where=where, builtins=builtins, keep_build=keep_build),
            a.part,
        )
    else:
        repos = community_repos(root, a.what)
        if isinstance(repos, str):
            print(repos)
            return 2
        name = COMMUNITY_PARTIAL if repos else step_of_target(a.what)
        if name is None:
            got = target_command(root, a.what, a.force)
            if isinstance(got, str):
                print(got)
                return 2
            cmd, _ = got
            if a.where == VM:
                print(
                    f"note: a program named alone runs on the host; for the VM name its step with --where {VM}"
                )
            if RUNNER in cmd:
                # A program runs on what its suite's step needs, unless they stand.
                first = make_plan(
                    root, FULL, a.force, with_needs(program_needs(cmd)), keep_build=keep_build
                )
                if first.keep_refusal:
                    print(first.keep_refusal)
                    return 2
                print_plan(first)
                if first.run and execute(root, first, a.force, f"build for {a.what}") != 0:
                    return 1
            print("$ " + " ".join(cmd), flush=True)
            started = time.time()
            free_running_builds_for(cmd, root, None)
            rc = subprocess.run(cmd, cwd=root).returncode
            took = time.time() - started
            log_history(
                root, a.what, {a.what: ["pass" if rc == 0 else "fail", round(took, 1)]}, None, took
            )
            return rc
        # Asked for by name, a step runs even when it stands (its pass cache serves what is unchanged); the steps
        # it needs run first unless they stand.
        where, refusal = choose_place(root, a.what, a.where, BY_NAME[name].vm)
        plan = make_plan(
            root,
            FULL,
            a.force,
            with_needs([name]),
            asked=(name,),
            where=where,
            keep_build=keep_build,
        )
        for p in plan.run:
            if repos and p.step.name == COMMUNITY_PARTIAL:
                p.extra = tuple(x for n in repos for x in ("--only", n))
                p.reason += f": {', '.join(repos)}"
    plan.vm_refusal = refusal
    if plan.keep_refusal:
        print(plan.keep_refusal)
        return 2
    print_plan(plan)
    if a.what == MERGE:
        print(uncached_line(root), flush=True)
    if a.plan:
        return 0
    if a.part == WRITERS:
        # The writers' job runs the writers alone; the other parts' jobs plan the rest on its files.
        return (
            tidy(root, execute(root, writers, a.force, "merge: the writers")) if writers.run else 0
        )
    if not plan.run:
        log_history(root, a.what, {}, plan, 0)
        return 0
    if not a.wait and estimate(root, plan) > BACKGROUND_SECONDS:
        return to_background(root, [x for x in argv if x != "--wait"])
    if a.what == MERGE:
        # The writers first, then the rest planned again: its fingerprints are of the files they wrote.
        # Forced only under --force: a merge's suites use the pass cache, and the Linux sync's exact form is
        # chosen by `Planned.exact` (OpenSpec change merge-pass-cache, design D1).
        bad = execute(root, writers, a.force, "merge: the writers") if writers.run else 0
        plan = keep_part(make_plan(root, MERGE, a.force, where=where), a.part)
        plan.vm_refusal = refusal
        return tidy(root, execute(root, plan, a.force, a.what) or bad)
    return tidy(root, execute(root, plan, a.force, a.what))


def tidy(root: Path, rc: int) -> int:
    """After a run that ran steps, the clean-up of target/ that tools/clean/clean.py does at most once a day (user,
    2026-12-01: run by hand, it never ran). It keeps what lets a run skip what stands (clean.py's PROTECTED). Only
    in the tree this file is in, so that the tests' made-up trees are left alone; a failed clean-up changes nothing
    in the run's result."""
    if root.resolve() != ROOT:
        return rc
    try:
        subprocess.run(
            [sys.executable, str(root / "tools" / "clean" / "clean.py"), "--auto"],
            cwd=root,
            check=False,
        )
    except OSError as e:
        print(f"clean-up of target/ not run: {e}")
    return rc


def choose_place(
    root: Path, what: str, asked: str | None, has_vm_steps: bool = True
) -> tuple[str, str | None]:
    """Where the run's steps that may run in the VM go, and why the VM cannot be used when it was asked for (design
    D9): `--where` as given, else the VM for `full` and `merge` and the host otherwise. When the VM was not asked
    for but is the default and cannot be used, the host, with one line saying why. On GitHub's runner, always the
    place GITHUB."""
    if os.environ.get("GITHUB_ACTIONS"):
        return GITHUB, None
    where = asked or (VM if what in (FULL, MERGE) else HOST)
    if where != VM or not has_vm_steps:
        return where, None
    why = vm_refusal(root)
    if why is None:
        return VM, None
    if asked == VM:
        print(
            f"the suites VM cannot be used: {why}; the steps that run programs fail (`--where {VM}`)",
            flush=True,
        )
        return VM, why
    print(
        f"the suites VM cannot be used ({why}); the steps that run programs run on the host",
        flush=True,
    )
    return HOST, None


if __name__ == "__main__":
    sys.exit(main())

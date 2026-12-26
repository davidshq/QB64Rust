#!/usr/bin/env python3
"""Fetches a merge run on GitHub's runners into this checkout (OpenSpec change merge-on-github, design D7).

    python tools/check/fetch_merge.py <run id>

The run is one of .github/workflows/merge.yml. The script downloads its artifacts with `gh run download`, and refuses
when the run is not finished or is of another commit than the checkout's HEAD. It applies merge.patch, the tracked
files the merge changed (the known lists, the old wording table, the count blocks), with a plain `git apply`, which
stages nothing, and refuses a patch that holds a path, host name or account name of the runner (AGENTS.md, human
rule 2). It puts check's records of the run in target/check/github/, with run.json saying which run and commit they
are of, and the coverage records of the three whole suites in target/coverage/merge/, where `check quick`'s libqb
narrowing reads them.
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Where the run's records go: apart from the local records of target/check, whose fingerprints are of this machine.
GITHUB_RECORDS = Path("target/check/github")
COVERAGE = Path("target/coverage/merge")
PATCH = "merge.patch"

# What of a GitHub runner must not reach the repository: its workspace and temporary folders (D:\a\..., /home/runner),
# its account and its host names (fv-az<n>-<n>).
PRIVATE = (
    re.compile(r"\b[A-Za-z]:[\\/]a[\\/]"),
    re.compile(r"/home/runner\b"),
    re.compile(r"\brunneradmin\b", re.IGNORECASE),
    re.compile(r"[A-Za-z]:[\\/]Users[\\/]", re.IGNORECASE),
    re.compile(r"\bfv-az\d+", re.IGNORECASE),
)


def private_lines(patch: str) -> list[str]:
    """The added lines of the patch that hold something of the runner, each with its line number in the patch."""
    found = []
    for n, line in enumerate(patch.splitlines(), 1):
        if (
            line.startswith("+")
            and not line.startswith("+++")
            and any(p.search(line) for p in PRIVATE)
        ):
            found.append(f"{n}: {line[:120]}")
    return found


def gh_json(args: list[str], runner=subprocess.run) -> dict:
    """The JSON that a `gh` command prints."""
    r = runner(["gh", *args], capture_output=True, text=True, check=True)
    return json.loads(r.stdout)


def head(root: Path, runner=subprocess.run) -> str:
    """The commit of the checkout's HEAD."""
    return runner(
        ["git", "rev-parse", "HEAD"], cwd=root, capture_output=True, text=True, check=True
    ).stdout.strip()


def find_one(folder: Path, name: str) -> Path | None:
    """The file `name` anywhere under `folder`, or None. The artifacts keep their files under the common parent of
    the paths uploaded, which differs between jobs."""
    return next(iter(sorted(folder.rglob(name))), None)


def records(folder: Path) -> list[Path]:
    """check's step records under `folder`: the .json files of a folder named `check`, or at the top of an artifact,
    where the Linux job's are, since it uploads nothing outside target/check. Not hashes.json, check's cache of file
    hashes."""
    return sorted(
        p
        for p in folder.rglob("*.json")
        if (p.parent.name == "check" or p.parent.parent == folder) and p.name != "hashes.json"
    )


def coverage_records(folder: Path) -> list[Path]:
    """The coverage records of the whole suites under `folder`: the .txt files of coverage/merge."""
    return sorted(
        p
        for p in folder.rglob("*.txt")
        if p.parent.name == "merge" and p.parent.parent.name == "coverage"
    )


def apply_patch(root: Path, patch: Path, runner=subprocess.run) -> str:
    """Applies the patch to the working tree with a plain `git apply` (no --index: nothing is staged), after `git
    apply --check`. Returns what was done, or raises SystemExit with why it was not."""
    text = patch.read_text(encoding="utf-8", errors="replace")
    if not text.strip():
        return "the merge changed no tracked file"
    private = private_lines(text)
    if private:
        raise SystemExit(
            "fetch_merge: refused: merge.patch holds what the runner must not put in the repository (AGENTS.md, "
            "human rule 2):\n  " + "\n  ".join(private)
        )
    for check in (True, False):
        r = runner(
            ["git", "apply", *(["--check"] if check else []), str(patch)],
            cwd=root,
            capture_output=True,
            text=True,
        )
        if r.returncode != 0:
            raise SystemExit(f"fetch_merge: git apply failed:\n{r.stderr.strip()}")
    files = sorted({m.group(1) for m in re.finditer(r"^\+\+\+ b/(.+)$", text, re.MULTILINE)})
    return f"applied to the working tree, nothing staged: {', '.join(files)}"


def place(root: Path, folder: Path, run: dict) -> list[str]:
    """Copies the run's step records to target/check/github/ (emptied first) with run.json, and its coverage records
    to target/coverage/merge/. Returns one line for each kind copied."""
    dest = root / GITHUB_RECORDS
    if dest.exists():
        shutil.rmtree(dest)
    dest.mkdir(parents=True)
    found = records(folder)
    for p in found:
        shutil.copy2(p, dest / p.name)
    (dest / "run.json").write_text(json.dumps(run, indent=1) + "\n", encoding="utf-8")
    done = [f"{len(found)} step records in {GITHUB_RECORDS.as_posix()}"]
    counts = coverage_records(folder)
    if counts:
        cov = root / COVERAGE
        cov.mkdir(parents=True, exist_ok=True)
        for p in counts:
            shutil.copy2(p, cov / p.name)
        done.append(f"{len(counts)} coverage records in {COVERAGE.as_posix()}")
    return done


def fetch(run_id: str, root: Path = ROOT, runner=subprocess.run) -> int:
    """Fetches run `run_id` into the checkout at `root`. Returns 0, or raises SystemExit with why not."""
    run = gh_json(
        ["run", "view", run_id, "--json", "headSha,status,conclusion,createdAt,headBranch,url"],
        runner,
    )
    if run.get("status") != "completed":
        raise SystemExit(f"fetch_merge: refused: run {run_id} is {run.get('status')}, not finished")
    mine = head(root, runner)
    if run.get("headSha") != mine:
        raise SystemExit(
            f"fetch_merge: refused: run {run_id} is of commit {run.get('headSha', '?')[:10]}, the checkout is at "
            f"{mine[:10]}; check out that commit first"
        )
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        runner(["gh", "run", "download", run_id, "-D", str(folder)], check=True)
        patch = find_one(folder, PATCH)
        print(
            f"run {run_id} ({run.get('conclusion')}): "
            + (apply_patch(root, patch, runner) if patch else "no merge.patch in its artifacts"),
            flush=True,
        )
        for line in place(root, folder, {"run": run_id, **run}):
            print(line, flush=True)
    return 0


def main(argv: list[str] | None = None) -> int:
    """The command line: one run id."""
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("run", help="the id of a run of .github/workflows/merge.yml")
    return fetch(ap.parse_args(argv).run)


if __name__ == "__main__":
    sys.exit(main())

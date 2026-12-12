"""Moves the line numbers that the language reference cites, after lines of a cited file were added or removed.

    python tools/reference/shift_citations.py [--base <rev>] [--check]

A page of docs/reference cites code in its `<!-- src: … -->` comments, as `read: <file>:<line>` or
`<file>:<first>-<last>`. When lines leave a
cited file (code of libqb.cpp that becomes a unit of its own) or are added above cited ones, the numbers point at
other lines. This rewrites them: it compares each cited file at <rev> (default HEAD) with the working tree's and
moves every citation by the lines added and removed above it. A cited file that was renamed since <rev> gets its
new name; a page renamed since <rev> is compared with its text under the old name, and a page new since <rev> is
left, since it cites the working tree's lines.

A citation is moved only while it is as the base left it; one edited by hand is taken to cite the working tree and
is left. So that it may be run again after more lines change, a run that writes keeps what it wrote in
target/reference/citations.json: the pages it rewrote and the cited files as they were. The next run moves those
pages' citations by the lines changed since then, not since <rev>. That record counts only while HEAD is the
commit it was made at, and only without --base.

It prints each citation it rewrites, and two kinds of notes:

- "read it again": lines inside the cited range changed, or were added or removed. The range was kept around
  them; whether it still shows what the page says, only reading it tells.
- "not moved": the cited file is gone, or a cited first or last line was removed. This one is left as it was.

With --check no page and no record is written. The exit status is 1 when a citation was not moved, or with --check when one
would be rewritten; else 0. Run `reference.py --check` afterward: it holds every cited range to exist.
"""

import argparse
import difflib
import json
import re
import subprocess
import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
PAGES = "docs/reference"
# A page's source comment, as reference.py reads it: items separated by `;`.
SRC = re.compile(r"<!-- src: (.*?) -->", re.DOTALL)
# An item that cites lines, with `read: ` before it or not: the path, the first line and the last.
CITE = re.compile(r"(?:(?<=;)|^)\s*(?:read: )?([A-Za-z0-9_.\\/$-]+):(\d+)(?:-(\d+))?\s*(?=;|$)")
HUNK = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", re.MULTILINE)


@dataclass(frozen=True)
class Hunk:
    """One change of a file: `old_count` lines from `old_start` became `new_count` lines from `new_start`. With
    no old lines, the new ones stand after line `old_start`."""

    old_start: int
    old_count: int
    new_start: int
    new_count: int


@dataclass(frozen=True)
class Cite:
    """A citation: the path as the page writes it, and the first and last line (the same for one line)."""

    path: str
    start: int
    end: int

    def text(self) -> str:
        """The citation as a page writes it, without `read: `."""
        lines = str(self.start) if self.start == self.end else f"{self.start}-{self.end}"
        return f"{self.path}:{lines}"


@dataclass(frozen=True)
class Moved:
    """Where a citation points now: the new citation (None when it cannot be moved) and a note for the user."""

    cite: Cite | None
    note: str = ""


def parse_hunks(diff: str) -> list[Hunk]:
    """The hunks of a `git diff -U0` of one file, in the file's order."""
    return [
        Hunk(int(a), int(b) if b else 1, int(c), int(d) if d else 1)  # no count means one line
        for a, b, c, d in HUNK.findall(diff)
    ]


def map_line(hunks: list[Hunk], line: int) -> int | None:
    """The new number of an old line, or None when the line was removed. A line changed in place, in a hunk that
    kept its number of lines, keeps its place in the hunk."""
    offset = 0
    for h in hunks:
        if h.old_count == 0:
            if line > h.old_start:
                offset += h.new_count
            continue
        if line < h.old_start:
            break
        if line < h.old_start + h.old_count:
            return line - h.old_start + h.new_start if h.old_count == h.new_count else None
        offset += h.new_count - h.old_count
    return line + offset


def changed_inside(hunks: list[Hunk], start: int, end: int) -> bool:
    """Whether a hunk changes, removes or adds lines inside the old range start to end."""
    for h in hunks:
        if h.old_count == 0:
            if start <= h.old_start < end:
                return True
        elif h.old_start <= end and start < h.old_start + h.old_count:
            return True
    return False


def move(cite: Cite, new_path: str | None, hunks: list[Hunk]) -> Moved:
    """Where a citation of a file points after the file's hunks. `new_path` is the file's name now, as the page
    would write it, or None when the file is gone."""
    if new_path is None:
        return Moved(None, "the file is gone")
    start, end = map_line(hunks, cite.start), map_line(hunks, cite.end)
    if start is None or end is None:
        return Moved(None, "a cited first or last line was removed")
    note = (
        "read it again: lines inside it changed"
        if changed_inside(hunks, cite.start, cite.end)
        else ""
    )
    return Moved(Cite(new_path, start, end), note)


def cites(text: str) -> list[tuple[int, int, Cite]]:
    """Every citation with line numbers in a page's source comments: where its path starts and its line numbers
    end in the text, and the citation."""
    found = []
    for comment in SRC.finditer(text):
        at = comment.start(1)
        for m in CITE.finditer(comment.group(1)):
            cite = Cite(m.group(1), int(m.group(2)), int(m.group(3) or m.group(2)))
            found.append((at + m.start(1), at + m.end(3 if m.group(3) else 2), cite))
    return found


def pairs(base: list[Cite], work: list[Cite]) -> list[tuple[int, int]]:
    """Which citation of the page at the base (first index) is which of the page now (second index). With the
    same number of citations they pair in order. Else citations were added or removed, and only the runs of
    citations that are still as at the base pair."""
    if len(base) == len(work):
        return [(i, i) for i in range(len(base))]
    matcher = difflib.SequenceMatcher(None, base, work, autojunk=False)
    return [(b.a + k, b.b + k) for b in matcher.get_matching_blocks() for k in range(b.size)]


def shift_page(
    base_text: str, work_text: str, moved: Callable[[Cite], Moved]
) -> tuple[str, list[str], list[str]]:
    """A page's text with its citations moved, the lines to print, and the citations that were not moved.

    `base_text` is the page at the base, whose citations fit the cited files there. A citation of `work_text`
    that is still as at the base is rewritten; one that already is what `moved` gives is left."""
    base = [c for _, _, c in cites(base_text)]
    work = cites(work_text)
    out: list[str] = []
    failed: list[str] = []
    edits: list[tuple[int, int, str]] = []
    for i, j in pairs(base, [c for _, _, c in work]):
        first, last, now = work[j]
        target = moved(base[i])
        if now != base[i]:
            continue
        if target.cite is None:
            failed.append(f"{now.text()} not moved: {target.note}")
        elif target.cite != now:
            edits.append((first, last, target.cite.text()))
            out.append(
                f"{now.text()} -> {target.cite.text()}"
                + (f"  ({target.note})" if target.note else "")
            )
        elif target.note:
            out.append(f"{now.text()}  ({target.note})")
    for start, end, text in reversed(edits):
        work_text = work_text[:start] + text + work_text[end:]
    return work_text, out, failed


def git_run(*args: str, stdin: str | None = None) -> subprocess.CompletedProcess[str]:
    """A git command in the repository, whatever its exit status."""
    return subprocess.run(
        ["git", "-c", "core.quotepath=off", *args],
        cwd=REPO,
        input=stdin,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )


def git(*args: str) -> str:
    """The output of a git command in the repository; an error ends the run."""
    done = git_run(*args)
    if done.returncode != 0:
        sys.exit(f"shift_citations: git {' '.join(args)}: {done.stderr.strip()}")
    return done.stdout


def stamp_path() -> Path:
    """The record of the last run that wrote: the pages it rewrote and the cited files as they were."""
    return REPO / "target" / "reference" / "citations.json"


def read_stamp(head: str) -> tuple[dict[str, str], dict[str, str]]:
    """The pages and files of the record (path -> blob), or none when it was made at another HEAD or its blobs
    are gone."""
    try:
        stamp = json.loads(stamp_path().read_text(encoding="utf-8"))
        pages, files = dict(stamp["pages"]), dict(stamp["files"])
        if stamp["head"] != head:
            return {}, {}
    except (OSError, ValueError, KeyError, TypeError):
        return {}, {}
    blobs = [*pages.values(), *files.values()]
    found = git_run("cat-file", "--batch-check", stdin="".join(b + "\n" for b in blobs)).stdout
    if "missing" in found or len(found.splitlines()) != len(blobs):
        return {}, {}
    return pages, files


def blob_of(path: str) -> str:
    """A working-tree file stored in git's objects, by its blob id."""
    return git("hash-object", "-w", "--", path).strip()


class Files:
    """The cited files' changes since the base, or since the record of the last run, read once per file."""

    def __init__(self, base: str, snapshot: dict[str, str]) -> None:
        """Reads which files were renamed or deleted since `base`; `snapshot` is the record's files."""
        self.base = base
        self.snapshot = snapshot
        self.renamed: dict[str, str] = {}
        self.deleted: set[str] = set()
        # Every path that differs from the base, under its name there and its name now: a file not in it has no
        # hunks, so that git is asked only about the few files that changed.
        self.changed: set[str] = set()
        self.hunks: dict[str, list[Hunk]] = {}
        for line in git("diff", "-M", "--name-status", base).splitlines():
            status, *names = line.split("\t")
            self.changed.update(names)
            if status.startswith("R"):
                self.renamed[names[0]] = names[1]
            elif status == "D":
                self.deleted.add(names[0])

    def moved(self, cite: Cite, from_snapshot: bool = False) -> Moved:
        """Where a citation points in the working tree: a citation of the base, or with `from_snapshot` one that
        the last run wrote, whose file is measured from the record when the record holds it."""
        path = cite.path.replace("\\", "/")
        if from_snapshot and path in self.snapshot:
            if not (REPO / path).is_file():
                return move(cite, None, [])
            key = "record:" + path
            if key not in self.hunks:
                self.hunks[key] = parse_hunks(
                    git("diff", "-U0", self.snapshot[path], blob_of(path))
                )
            return move(cite, cite.path, self.hunks[key])
        if path in self.deleted:
            return move(cite, None, [])
        new = self.renamed.get(path, path)
        if path not in self.hunks:
            self.hunks[path] = (
                parse_hunks(git("diff", "-M", "-U0", self.base, "--", path, new))
                if path in self.changed
                else []
            )
        separator = "\\" if "\\" in cite.path else "/"
        return move(
            cite, cite.path if new == path else new.replace("/", separator), self.hunks[path]
        )


def write_stamp(head: str, pages: dict[str, str]) -> None:
    """Records the pages rewritten so far (path -> blob of the text written) and every cited file that differs
    from HEAD as it is now; with no page, removes the record."""
    path = stamp_path()
    if not pages:
        path.unlink(missing_ok=True)
        return
    changed = set(git("diff", "--name-only", "HEAD").splitlines())
    cited = {
        c.path.replace("\\", "/")
        for page in (REPO / PAGES).rglob("*.md")
        for _, _, c in cites(page.read_bytes().decode("utf-8"))
    }
    files = {f: blob_of(f) for f in sorted(cited & changed) if (REPO / f).is_file()}
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        json.dumps({"head": head, "pages": pages, "files": files}, indent=1) + "\n",
        encoding="utf-8",
    )


def main() -> int:
    """Moves the citations of every page of the language reference, or with --check says which would move."""
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument(
        "--base", default="HEAD", help="the commit whose pages cite the right lines (default HEAD)"
    )
    ap.add_argument(
        "--check", action="store_true", help="write nothing; exit 1 when a citation would move"
    )
    args = ap.parse_args()
    # The record of the last run counts only against HEAD, as it was made.
    head = git("rev-parse", "HEAD").strip() if args.base == "HEAD" else ""
    recorded, snapshot = read_stamp(head) if head else ({}, {})
    files = Files(args.base, snapshot)
    at_base = set(git("ls-tree", "-r", "--name-only", args.base, "--", PAGES).splitlines())
    # A page renamed since the base is compared with its text under the old name.
    renamed_from = {new: old for old, new in files.renamed.items()}
    # The cited files whose lines may have moved: those changed since the base, and those the record holds.
    watched = files.changed | snapshot.keys()
    rewritten = 0
    not_moved = 0
    for page in sorted((REPO / PAGES).rglob("*.md")):
        rel = page.relative_to(REPO).as_posix()
        work_text = page.read_bytes().decode("utf-8")
        if not any(c.path.replace("\\", "/") in watched for _, _, c in cites(work_text)):
            continue  # it cites no file that changed, so every citation stands
        if rel in recorded:
            base_text, from_snapshot = git("cat-file", "blob", recorded[rel]), True
        elif rel not in files.changed:
            base_text, from_snapshot = work_text, False  # the page is as at the base
        else:
            old = rel if rel in at_base else renamed_from.get(rel)
            if old is None:
                continue  # a new page cites the working tree's lines
            if old != rel:
                print(f"{rel}: renamed from {old}, compared with its text there")
            base_text, from_snapshot = git("show", f"{args.base}:{old}"), False
        new_text, out, failed = shift_page(
            base_text, work_text, lambda c, f=from_snapshot: files.moved(c, f)
        )
        for line in out + failed:
            print(f"{rel}: {line}")
        not_moved += len(failed)
        if new_text != work_text:
            rewritten += 1
            if not args.check:
                page.write_bytes(new_text.encode("utf-8"))
                recorded[rel] = blob_of(rel)
    if head and not args.check:
        write_stamp(head, recorded)
    verb = "would be rewritten" if args.check else "rewritten"
    print(f"shift_citations: {rewritten} pages {verb}, {not_moved} citations not moved")
    return 1 if not_moved or (args.check and rewritten) else 0


if __name__ == "__main__":
    sys.exit(main())

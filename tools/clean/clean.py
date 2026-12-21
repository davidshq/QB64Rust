#!/usr/bin/env python3
"""Keeps target/ a build folder, not a dump. Run by hand.

    python tools/clean/clean.py            # do it, print what was removed and what is left
    python tools/clean/clean.py --dry-run  # print only
    python tools/clean/clean.py --auto     # do it at most once a day; `check` calls this at the end of a run

What it does, in order:

1. target/test-bin/<hash>/: the runner's copies of the compiler, one per build. Keeps the copy of the current
   target/release/qb64rust(.exe) (its hash) and the newest one; removes the rest.
2. The runner's result folders (target/legacy-tests*, full-*, t2-*, t-results*, fs-results*) not written to for
   KEEP_DAYS days: removed.
3. Files directly under target/ (logs, lists, probe programs, scripts: there were 1,595 on 2026-10-31) are moved to
   target/scratch/root-sweep-<date>/, never deleted on the spot. cargo's own files (.rustc_info.json, CACHEDIR.TAG,
   dotfiles) stay. The hooks refuse new ones (tools/hooks/guard_tool.py).
4. target/scratch/<entry> older than KEEP_DAYS days: removed (target/scratch/hooks stays).
5. The build caches (target/build-cache, target/build-cache-nofold) are pruned to the runner's own limit,
   BUILD_CACHE_LIMIT_GB (10 GB), by its prune_build_cache (least recently used first). Before that limit
   existed, one cache reached 154 GB.
6. target/pass-cache/, the pass cache keyed on the executable: removed (superseded by target/pass-cache-2;
   OpenSpec change testing-reset). target/pass-cache-2/ and target/check/ stay. Also removed: the copies of
   libqb's sources that the wasm and coverage builds used, target/wasm/libqb/ and target/libqb-coverage/
   (their objects now go in libqb/build/: OpenSpec change libqb-build-folder).
7. target/claude-*/: the build folders sessions make so as not to lock target/debug (AGENTS.md, rule 6).
   One not written to for SESSION_DAYS days is removed, unless a program in it is running.
8. Any other folder directly under target/ that is not in PROTECTED and not cargo's own: removed when not
   written to for KEEP_DAYS days. These are one-off probes and result folders that nothing reads again.
9. target/qb64pe-copies/: reported, not touched (a qb64pe run uses all eight at --jobs 8).

Nothing in PROTECTED is ever removed. These folders let a run skip what still stands, or hold what cannot
be made again cheaply: target/check/ (each step's result and fingerprint), target/pass-cache-2/, the
coverage records of the last merge, and the QB64pe copies and builds. test_clean.py holds clean.py to it.

Why: studies\\41 §1; the user, 2026-10-31: "You used up tons of disk space"; and 2026-12-01: run by hand,
it never ran, and target/ reached 84 GB.
"""

from __future__ import annotations

import argparse
import os
import shutil
import sys
import time
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TARGET = ROOT / "target"
KEEP_DAYS = 7
SESSION_DAYS = 2
RESULT_PREFIXES = ("legacy-tests", "full-", "t2-", "t-results", "fs-results")
# Paths under target/ that no tool reads any more, removed whatever their age.
SUPERSEDED = ("pass-cache", "wasm/libqb", "libqb-coverage")
ROOT_KEEP = {"CACHEDIR.TAG", ".rustc_info.json", ".cargo-lock"}
EXE = "qb64rust.exe" if os.name == "nt" else "qb64rust"
SESSION_PREFIX = "claude-"
# Never removed, however old (the folders inside test-bin, scratch and the build caches are pruned, the
# folders themselves stay). The result folders of the check steps are here so that the age rule for result
# folders (step 2) leaves them be.
PROTECTED = frozenset(
    {
        # check's own records, and the caches that let a run skip what still stands
        "check",
        "pass-cache-2",
        "pass-cache-nofold",
        "coverage",
        "build-cache",
        "build-cache-nofold",
        "test-bin",
        "scratch",
        # the check steps' results folders
        "legacy-tests",
        "legacy-tests-differential",
        "legacy-tests-guide",
        "legacy-tests-guide-topics",
        "legacy-tests-reference",
        "legacy-tests-nofold",
        "legacy-tests-sanitize",
        # QB64pe: the copies a run uses, the clone, its build and the roots of the v58 and v70 programs
        "qb64pe-copies",
        "qb64pe-clone",
        "qb64pe-root",
        "qb64pe-build",
        # other tools' folders
        "community",
        "sandbox",
        "wasm",
        "linux-docker",
        "callsite-cache",
        "seeds",
        # cargo's own
        "debug",
        "release",
        "doc",
        "tmp",
        "package",
        "nextest",
        # rust-analyzer's build folder when its setting cargo.targetDir is true (rust-analyzer pull
        # request 20920). Its flycheck0 folder is not here: it holds only the logs of its last check.
        "rust-analyzer",
    }
)
# cargo's folders for a target named with --target, such as x86_64-unknown-linux-gnu
TRIPLE_PREFIXES = ("x86_64-", "i686-", "aarch64-", "wasm32-")
TRIPLE_VENDORS = ("-unknown-", "-pc-", "-apple-")
AUTO_STAMP = Path("check") / "clean.stamp"
AUTO_SECONDS = 86400

sys.path.insert(0, str(ROOT / "tools" / "legacy_tests"))
from digest import file_sha256  # pylint: disable=wrong-import-position,import-error


def cache_limit_gb() -> float | None:
    """The runner's limit for a build cache, so that the two never differ again; None when the runner
    cannot be imported."""
    try:
        from run_legacy_tests import BUILD_CACHE_LIMIT_GB
    except ImportError:
        return None
    return BUILD_CACHE_LIMIT_GB


def kept(name: str) -> bool:
    """A folder directly under target/ that the age rules never remove."""
    return name in PROTECTED or (
        name.startswith(TRIPLE_PREFIXES) and any(v in name for v in TRIPLE_VENDORS)
    )


def human(n: int) -> str:
    """A byte count in B, KB, MB, GB or TB."""
    for unit in ("B", "KB", "MB", "GB"):
        if n < 1024:
            return f"{n:.0f} {unit}"
        n /= 1024
    return f"{n:.1f} TB"


def tree_size(p: Path) -> int:
    """The size in bytes of a file, or of all files under a folder."""
    total = 0
    if p.is_file():
        return p.stat().st_size
    for f in p.rglob("*"):
        try:
            if f.is_file():
                total += f.stat().st_size
        except OSError:
            pass
    return total


def newest_mtime(p: Path) -> float:
    """When the folder's files were last written (a folder's own time changes when a child is listed or made)."""
    newest = 0.0
    for f in p.rglob("*"):
        try:
            if f.is_file():
                newest = max(newest, f.stat().st_mtime)
        except OSError:
            pass
    return newest or p.stat().st_mtime


def remove(p: Path, dry: bool) -> int:
    """Removes a file or folder (or only measures it when `dry`); returns its size, or 0 when a file
    could not be removed."""
    size = tree_size(p)
    if not dry:
        if p.is_dir():
            shutil.rmtree(p, ignore_errors=True)
        else:
            try:
                p.unlink()
            except OSError:
                return 0
    return size


def current_hash(target: Path) -> str | None:
    """The SHA-256 of the release compiler, or None when there is none."""
    exe = target / "release" / EXE
    return file_sha256(exe) if exe.is_file() else None


def clean_test_bin(target: Path, dry: bool, out: list[str]) -> int:
    """Removes the old copies of the compiler in target/test-bin, keeping the copy of the current
    release build and the newest one."""
    folder = target / "test-bin"
    if not folder.is_dir():
        return 0
    copies = [d for d in folder.iterdir() if d.is_dir()]
    if len(copies) <= 1:
        return 0
    keep: set[Path] = set()
    cur = current_hash(target)
    for d in copies:
        if cur and cur.startswith(d.name):
            keep.add(d)
    keep.add(max(copies, key=newest_mtime))
    freed = 0
    for d in copies:
        if d not in keep:
            freed += remove(d, dry)
    out.append(f"test-bin: {len(copies) - len(keep)} old compiler copies removed, {len(keep)} kept")
    return freed


def clean_results(target: Path, dry: bool, out: list[str], now: float) -> int:
    """Removes the result folders older than KEEP_DAYS days."""
    freed = n = 0
    for d in target.iterdir():
        if (
            d.is_dir()
            and d.name.startswith(RESULT_PREFIXES)
            and not kept(d.name)
            and now - newest_mtime(d) > KEEP_DAYS * 86400
        ):
            freed += remove(d, dry)
            n += 1
    out.append(f"result folders older than {KEEP_DAYS} days: {n} removed")
    return freed


def sweep_root(target: Path, dry: bool, out: list[str]) -> int:
    """Moves the loose files at the top of target/ into a dated folder under target/scratch; frees
    nothing by itself."""
    files = [
        f
        for f in target.iterdir()
        if f.is_file() and f.name not in ROOT_KEEP and not f.name.startswith(".")
    ]
    if not files:
        return 0
    dest = target / "scratch" / f"root-sweep-{date.today().isoformat()}"
    moved = 0
    if not dry:
        dest.mkdir(parents=True, exist_ok=True)
    for f in files:
        if not dry:
            try:
                shutil.move(str(f), str(dest / f.name))
            except OSError:
                continue
        moved += 1
    out.append(
        f"files at the top of target/: {moved} moved to {dest.relative_to(target).as_posix()}/"
    )
    return 0


def clean_scratch(target: Path, dry: bool, out: list[str], now: float) -> int:
    """Removes the entries of target/scratch older than KEEP_DAYS days, except its hooks folder."""
    folder = target / "scratch"
    if not folder.is_dir():
        return 0
    freed = n = 0
    for e in folder.iterdir():
        if e.name == "hooks":
            continue
        if now - newest_mtime(e) > KEEP_DAYS * 86400:
            freed += remove(e, dry)
            n += 1
    out.append(f"scratch entries older than {KEEP_DAYS} days: {n} removed")
    return freed


def prune_caches(target: Path, dry: bool, out: list[str]) -> int:
    """Prunes the build caches to the runner's size limit; does nothing when the runner cannot be
    imported."""
    gb = cache_limit_gb()
    try:
        from run_legacy_tests import prune_build_cache
    except ImportError:
        gb = None
    if gb is None:
        out.append("build caches: the runner could not be imported; not pruned")
        return 0
    freed = 0
    limit = int(gb * 1024**3)
    for name in ("build-cache", "build-cache-nofold"):
        folder = target / name
        if not folder.is_dir():
            continue
        if dry:
            out.append(f"{name}: {human(tree_size(folder))} now, limit {gb:g} GB")
            continue
        removed, removed_bytes, left = prune_build_cache(folder, limit)
        freed += removed_bytes
        out.append(f"{name}: {removed} entries removed, {human(left)} kept (limit {gb:g} GB)")
    return freed


def in_use(exe: Path) -> bool:
    """Whether a program runs from `exe`: Windows refuses to open a running executable for writing (as
    tools/check/check.py `in_use`). Windows does let the folder around it be renamed, so a rename shows
    nothing: on 2026-12-01 a first version renamed and emptied a folder a server was running from."""
    try:
        with exe.open("r+b"):
            return False
    except PermissionError:
        return True
    except OSError:
        return False


def running_in(p: Path) -> bool:
    """Whether a program runs from an executable anywhere in the folder. Only Windows can tell; elsewhere
    the age rule alone decides."""
    if os.name != "nt":
        return False
    try:
        return any(in_use(f) for f in p.rglob("*.exe") if f.is_file())
    except OSError:
        return True


def remove_unless_running(p: Path, dry: bool) -> int | None:
    """Removes a build folder unless a program in it is running; None when one is."""
    if running_in(p):
        return None
    return remove(p, dry)


def clean_sessions(target: Path, dry: bool, out: list[str], now: float) -> int:
    """Removes the session build folders (target/claude-*) older than SESSION_DAYS days, unless a
    program in one is running."""
    freed = n = busy = 0
    for d in target.iterdir():
        if not d.is_dir() or not d.name.startswith(SESSION_PREFIX):
            continue
        if now - newest_mtime(d) <= SESSION_DAYS * 86400:
            continue
        got = remove_unless_running(d, dry)
        if got is None:
            busy += 1
            continue
        freed += got
        n += 1
    running = f", {busy} kept with a program running" if busy else ""
    out.append(
        f"session build folders ({SESSION_PREFIX}*) older than {SESSION_DAYS} days: {n} removed{running}"
    )
    return freed


def clean_unknown(target: Path, dry: bool, out: list[str], now: float) -> int:
    """The folders directly under target/ that no rule above covers and no tool keeps: one-off probes,
    experiments and result folders of a run given its own --results."""
    freed = n = busy = 0
    for d in target.iterdir():
        name = d.name
        if not d.is_dir() or kept(name) or name.startswith(SESSION_PREFIX):
            continue
        if now - newest_mtime(d) <= KEEP_DAYS * 86400:
            continue
        got = remove_unless_running(d, dry)
        if got is None:
            busy += 1
            continue
        freed += got
        n += 1
    running = f", {busy} kept with a program running" if busy else ""
    out.append(f"other folders older than {KEEP_DAYS} days: {n} removed{running}")
    return freed


def remove_superseded(target: Path, dry: bool, out: list[str]) -> int:
    """The caches no tool reads any more: target/pass-cache, keyed on the executable (its successor,
    target/pass-cache-2, keys on the build's inputs: design D1 of the OpenSpec change testing-reset). The pass
    caches in use and target/check/ (tools/check's results) stay. Also the copies of libqb's sources that the
    wasm and coverage builds used, target/wasm/libqb and target/libqb-coverage (OpenSpec change
    libqb-build-folder)."""
    freed = 0
    for name in SUPERSEDED:
        folder = target / name
        if folder.is_dir():
            freed += remove(folder, dry)
            out.append(f"{name}: superseded, removed")
    return freed


def report_copies(target: Path, out: list[str]) -> None:
    """Reports the copies of QB64pe in target/qb64pe-copies, which are kept."""
    folder = target / "qb64pe-copies"
    if folder.is_dir():
        copies = [d for d in folder.iterdir() if d.is_dir()]
        if copies:
            out.append(
                f"qb64pe-copies: {len(copies)} copies, about {human(tree_size(copies[0]))} each; kept"
            )


def run(target: Path, dry: bool, now: float | None = None) -> tuple[int, list[str]]:
    """Runs every clean-up step on target/; returns the bytes freed (or that would be freed when
    `dry`) and the lines to print."""
    now = time.time() if now is None else now
    out: list[str] = []
    if not target.is_dir():
        return 0, ["no target/ folder"]
    freed = clean_test_bin(target, dry, out)
    freed += clean_results(target, dry, out, now)
    freed += sweep_root(target, dry, out)
    freed += clean_scratch(target, dry, out, now)
    freed += prune_caches(target, dry, out)
    freed += remove_superseded(target, dry, out)
    freed += clean_sessions(target, dry, out, now)
    freed += clean_unknown(target, dry, out, now)
    report_copies(target, out)
    out.append(("would free " if dry else "freed ") + human(freed))
    return freed, out


def auto(target: Path, now: float | None = None) -> str | None:
    """A clean-up at most once every AUTO_SECONDS, marked by target/check/clean.stamp. The one line to print,
    or None when the last one is recent."""
    now = time.time() if now is None else now
    stamp = target / AUTO_STAMP
    try:
        if now - stamp.stat().st_mtime < AUTO_SECONDS:
            return None
    except OSError:
        pass
    if not target.is_dir():
        return None
    stamp.parent.mkdir(parents=True, exist_ok=True)
    stamp.write_text(
        time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(now)) + "\n", encoding="utf-8"
    )
    os.utime(stamp, (now, now))
    freed, _ = run(target, dry=False, now=now)
    return f"clean-up of target/ (once a day, tools/clean/clean.py): freed {human(freed)}"


def main(argv: list[str]) -> int:
    """Cleans target/, or with `--auto` only when the last clean-up was a day ago or more."""
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--dry-run", action="store_true", help="print what would be done")
    ap.add_argument(
        "--auto", action="store_true", help="do it only if the last clean-up was a day ago or more"
    )
    ap.add_argument("--target", type=Path, default=TARGET, help=argparse.SUPPRESS)
    a = ap.parse_args(argv)
    if a.auto:
        line = auto(a.target)
        if line:
            print(line)
        return 0
    _, lines = run(a.target, a.dry_run)
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

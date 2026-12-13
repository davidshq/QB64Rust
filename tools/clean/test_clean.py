#!/usr/bin/env python3
"""Tests of clean.py on a made-up target/ folder.

python -m unittest discover -s tools/clean -p "test_*.py"
"""

from __future__ import annotations

import os
import re
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import clean

OLD = time.time() - 30 * 86400


def touch(p: Path, text: str = "x", mtime: float | None = None) -> Path:
    """Writes a file, making its folders, and sets its modification time when given."""
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text)
    if mtime is not None:
        os.utime(p, (mtime, mtime))
    return p


class Clean(unittest.TestCase):
    """Tests of clean."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.target = Path(self.tmp.name) / "target"
        # Two compiler copies; the release executable matches the first.
        exe = touch(self.target / "release" / clean.EXE, "compiler bytes")
        h = clean.current_hash(self.target)
        touch(self.target / "test-bin" / h[:16] / clean.EXE, "compiler bytes")
        touch(self.target / "test-bin" / "0000000000000000" / clean.EXE, "older", mtime=OLD)
        self.assertTrue(exe.is_file())
        # Result folders: one old, one fresh.
        touch(self.target / "legacy-tests-old" / "results.json", mtime=OLD)
        os.utime(self.target / "legacy-tests-old", (OLD, OLD))
        touch(self.target / "legacy-tests" / "results.json")
        # Scratch at the root and in scratch/.
        touch(self.target / "t1.log")
        touch(self.target / "probe.py")
        touch(self.target / "CACHEDIR.TAG")
        touch(self.target / ".rustc_info.json")
        touch(self.target / "scratch" / "old-day" / "a.log", mtime=OLD)
        os.utime(self.target / "scratch" / "old-day", (OLD, OLD))
        touch(self.target / "scratch" / "hooks" / "stop-x.count", mtime=OLD)
        os.utime(self.target / "scratch" / "hooks", (OLD, OLD))
        (self.target / "qb64pe-copies" / "w1").mkdir(parents=True)
        # The old pass cache goes; the new one and the check tool's results stay, however old.
        touch(self.target / "pass-cache" / "abc", "")
        touch(self.target / "pass-cache-2" / "def", "", mtime=OLD)
        touch(self.target / "check" / "slice.json", mtime=OLD)
        # The old copies of libqb's sources go; the rest of target/wasm stays.
        touch(self.target / "wasm" / "libqb" / "libqb.cpp", "")
        touch(self.target / "wasm" / "s01.js", "")
        touch(self.target / "libqb-coverage" / "libqb.cpp", "")

    def tearDown(self):
        """Remove what setUp made."""
        self.tmp.cleanup()

    def test_dry_run_changes_nothing(self):
        """Dry run changes nothing."""
        _, lines = clean.run(self.target, dry=True)
        self.assertTrue((self.target / "t1.log").is_file())
        self.assertTrue((self.target / "test-bin" / "0000000000000000").is_dir())
        self.assertTrue(any(l.startswith("would free") for l in lines))

    def test_run(self):
        """Run."""
        _, lines = clean.run(self.target, dry=False)
        kept = [d.name for d in (self.target / "test-bin").iterdir()]
        self.assertEqual(len(kept), 1)
        self.assertTrue(clean.current_hash(self.target).startswith(kept[0]))
        self.assertFalse((self.target / "legacy-tests-old").exists())
        self.assertTrue((self.target / "legacy-tests").exists())
        self.assertFalse((self.target / "t1.log").exists())
        self.assertFalse((self.target / "probe.py").exists())
        self.assertTrue((self.target / "CACHEDIR.TAG").exists())
        self.assertTrue((self.target / ".rustc_info.json").exists())
        swept = [d for d in (self.target / "scratch").iterdir() if d.name.startswith("root-sweep-")]
        self.assertEqual(len(swept), 1)
        self.assertTrue((swept[0] / "t1.log").is_file())
        self.assertFalse((self.target / "scratch" / "old-day").exists())
        self.assertTrue((self.target / "scratch" / "hooks" / "stop-x.count").is_file())
        self.assertTrue(any("qb64pe-copies: 1 copies" in l for l in lines))
        self.assertFalse((self.target / "pass-cache").exists())
        self.assertTrue((self.target / "pass-cache-2" / "def").is_file())
        self.assertTrue((self.target / "check" / "slice.json").is_file())
        self.assertFalse((self.target / "wasm" / "libqb").exists())
        self.assertTrue((self.target / "wasm" / "s01.js").is_file())
        self.assertFalse((self.target / "libqb-coverage").exists())

    def test_no_target(self):
        """No target."""
        _, lines = clean.run(self.target / "none", dry=False)
        self.assertEqual(lines, ["no target/ folder"])

    def test_protected_folders_stay_however_old(self):
        # Each holds what lets a run skip what stands, or what cannot be made again cheaply (user,
        # 2026-12-01: "we aren't deleting things that will then make us need to rerun all the tests").
        """Protected folders stay however old."""
        must_stay = {
            "check",
            "pass-cache-2",
            "coverage",
            "qb64pe-copies",
            "qb64pe-clone",
            "qb64pe-root",
            "qb64pe-build",
            "community",
            "release",
            "debug",
            "legacy-tests",
        }
        self.assertLessEqual(must_stay, clean.PROTECTED)
        for name in sorted(clean.PROTECTED) + [
            "x86_64-unknown-linux-gnu",
            "wasm32-unknown-unknown",
        ]:
            touch(self.target / name / "deep" / "file", mtime=OLD)
            os.utime(self.target / name / "deep", (OLD, OLD))
            os.utime(self.target / name, (OLD, OLD))
        clean.run(self.target, dry=False, now=time.time() + 365 * 86400)
        for name in sorted(clean.PROTECTED) + [
            "x86_64-unknown-linux-gnu",
            "wasm32-unknown-unknown",
        ]:
            self.assertTrue((self.target / name).is_dir(), name)
        for name in sorted(
            clean.PROTECTED - {"build-cache", "build-cache-nofold", "scratch", "test-bin"}
        ):
            self.assertTrue((self.target / name / "deep" / "file").is_file(), name)

    def test_every_check_steps_results_folder_is_protected(self):
        # A check step's results folder under target/ starts with a result prefix, so it would go when old.
        """Every check steps results folder is protected."""
        steps = (Path(__file__).resolve().parents[1] / "check" / "steps.py").read_text(
            encoding="utf-8"
        )
        folders = set(re.findall(r'"target/([a-z0-9-]+)"', steps))
        results = {f for f in folders if f.startswith(clean.RESULT_PREFIXES)}
        self.assertIn("legacy-tests-guide", results)
        self.assertLessEqual(results, clean.PROTECTED)

    def test_session_and_other_folders_go_when_old(self):
        """Session and other folders go when old."""
        touch(self.target / "claude-old" / "debug" / "a.rlib", mtime=time.time() - 3 * 86400)
        touch(self.target / "claude-new" / "debug" / "a.rlib")
        touch(self.target / "probe-x" / "a.exe", mtime=OLD)
        touch(self.target / "probe-new" / "a.exe")
        touch(self.target / "m7-cpp-after" / "a.cpp", mtime=OLD)
        _, lines = clean.run(self.target, dry=False)
        self.assertFalse((self.target / "claude-old").exists())
        self.assertTrue((self.target / "claude-new").is_dir())
        self.assertFalse((self.target / "probe-x").exists())
        self.assertFalse((self.target / "m7-cpp-after").exists())
        self.assertTrue((self.target / "probe-new").is_dir())
        self.assertFalse(any(d.name.endswith(".removing") for d in self.target.iterdir()))
        self.assertTrue(any(l.startswith("session build folders") for l in lines))

    @unittest.skipUnless(os.name == "nt", "only Windows tells a running executable")
    def test_a_folder_with_a_running_program_stays(self):
        # On 2026-12-01 a first version renamed and emptied such a folder: Windows lets the folder be renamed.
        """A folder with a running program stays."""
        import shutil
        import subprocess

        exe = self.target / "claude-server" / "debug" / "py.exe"
        exe.parent.mkdir(parents=True)
        shutil.copy2(sys.executable, exe)
        for f in (exe, exe.parent, exe.parent.parent):
            os.utime(f, (OLD, OLD))
        proc = subprocess.Popen([str(exe), "-c", "import time; time.sleep(60)"])
        try:
            time.sleep(0.5)
            _, lines = clean.run(self.target, dry=False)
            self.assertTrue(exe.is_file())
            self.assertTrue(any("1 kept with a program running" in l for l in lines))
        finally:
            proc.kill()
            proc.wait()
        clean.run(self.target, dry=False)
        self.assertFalse((self.target / "claude-server").exists())

    def test_dry_run_keeps_session_and_other_folders(self):
        """Dry run keeps session and other folders."""
        touch(self.target / "claude-old" / "a", mtime=OLD)
        touch(self.target / "probe-x" / "a", mtime=OLD)
        clean.run(self.target, dry=True)
        self.assertTrue((self.target / "claude-old" / "a").is_file())
        self.assertTrue((self.target / "probe-x" / "a").is_file())

    def test_auto_runs_once_a_day(self):
        """Auto runs once a day."""
        now = time.time()
        self.assertIsNotNone(clean.auto(self.target, now))
        self.assertFalse((self.target / "t1.log").exists())
        touch(self.target / "t2.log")
        self.assertIsNone(clean.auto(self.target, now + 3600))
        self.assertTrue((self.target / "t2.log").is_file())
        self.assertIsNotNone(clean.auto(self.target, now + clean.AUTO_SECONDS + 1))
        self.assertFalse((self.target / "t2.log").exists())

    def test_cache_limit_is_the_runners(self):
        """Cache limit is the runners."""
        import run_legacy_tests

        self.assertEqual(clean.cache_limit_gb(), run_legacy_tests.BUILD_CACHE_LIMIT_GB)
        self.assertEqual(run_legacy_tests.BUILD_CACHE_LIMIT_GB, 10.0)


if __name__ == "__main__":
    unittest.main()

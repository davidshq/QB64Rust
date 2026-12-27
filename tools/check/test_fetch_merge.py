#!/usr/bin/env python3
"""Tests of tools/check/fetch_merge.py (OpenSpec change merge-on-github, design D7), without GitHub: `gh` is stood in
for by a fake runner, and the patches are applied to a git repository in a temporary folder.

    python -m unittest discover -s tools/check -p "test_fetch_merge.py"
"""

from __future__ import annotations

import io
import json
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fetch_merge  # pylint: disable=wrong-import-position,import-error

README = "# counts\n\nold count\n"


def git(root: Path, *args: str) -> str:
    """Runs git in `root` and returns its output; raises when it fails."""
    return subprocess.run(
        ["git", *args], cwd=root, check=True, capture_output=True, text=True
    ).stdout


class Fetch(unittest.TestCase):
    """fetch with a fake `gh`: the commit check, the patch applied or refused, and the records placed."""

    def setUp(self):
        """A git repository with one committed file, and a patch of it made in a second copy."""
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name) / "repo"
        self.root.mkdir()
        git(self.root, "init", "-q")
        git(self.root, "config", "user.name", "t")
        git(self.root, "config", "user.email", "t@localhost")
        git(self.root, "config", "core.autocrlf", "false")
        (self.root / "tests").mkdir()
        (self.root / "tests" / "README.md").write_bytes(README.encode())
        git(self.root, "add", "-A")
        git(self.root, "commit", "-q", "-m", "one")
        self.sha = git(self.root, "rev-parse", "HEAD").strip()

    def tearDown(self):
        """Remove what setUp made."""
        self._tmp.cleanup()

    def patch_text(self, new: str) -> str:
        """A patch that turns tests/README.md's text into `new`, made by git in the repository and undone."""
        readme = self.root / "tests" / "README.md"
        readme.write_bytes(new.encode())
        text = git(self.root, "diff", "--binary")
        readme.write_bytes(README.encode())
        return text

    def gh(self, patch: str | None, status="completed", sha=None):
        """A stand-in for subprocess.run that answers `gh run view` and writes the artifacts for `gh run download`,
        and runs git for real."""

        def fake(cmd, **kw):
            if cmd[:3] == ["gh", "run", "view"]:
                out = {"headSha": sha or self.sha, "status": status, "conclusion": "success"}
                return subprocess.CompletedProcess(cmd, 0, json.dumps(out), "")
            if cmd[:3] == ["gh", "run", "download"]:
                folder = Path(cmd[cmd.index("-D") + 1])
                win = folder / "merge-windows"
                (win / "_temp").mkdir(parents=True)
                if patch is not None:
                    (win / "_temp" / "merge.patch").write_bytes(patch.encode())
                check = win / "QB64Rust" / "target" / "check"
                check.mkdir(parents=True)
                (check / "corpus-whole.json").write_text('{"result": "pass"}', encoding="utf-8")
                (check / "logs").mkdir()
                (check / "logs" / "x.json").write_text("{}", encoding="utf-8")
                cov = win / "QB64Rust" / "target" / "coverage" / "merge"
                cov.mkdir(parents=True)
                (cov / "corpus.txt").write_text("coverage 2\n", encoding="utf-8")
                lin = folder / "merge-linux"
                lin.mkdir(parents=True)
                (lin / "linux-corpus.json").write_text('{"result": "pass"}', encoding="utf-8")
                return subprocess.CompletedProcess(cmd, 0, "", "")
            return subprocess.run(cmd, **kw)

        return fake

    def fetch(self, runner) -> str:
        """Runs fetch on run 42 with `runner`; returns what it printed."""
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(fetch_merge.fetch("42", self.root, runner), 0)
        return out.getvalue()

    def test_a_patch_is_applied_and_nothing_staged(self):
        """The count block changes in the working tree, the index stays as it was, and the records are placed."""
        out = self.fetch(self.gh(self.patch_text("# counts\n\nnew count\n")))
        self.assertIn("applied to the working tree, nothing staged: tests/README.md", out)
        self.assertEqual(
            (self.root / "tests" / "README.md").read_bytes(), b"# counts\n\nnew count\n"
        )
        self.assertEqual(git(self.root, "diff", "--cached", "--name-only"), "")
        self.assertEqual(git(self.root, "diff", "--name-only").split(), ["tests/README.md"])
        records = self.root / fetch_merge.GITHUB_RECORDS
        self.assertEqual(
            sorted(p.name for p in records.iterdir()),
            ["corpus-whole.json", "linux-corpus.json", "run.json"],
        )
        self.assertEqual(json.loads((records / "run.json").read_text())["headSha"], self.sha)
        self.assertTrue((self.root / fetch_merge.COVERAGE / "corpus.txt").is_file())

    def test_an_empty_patch_changes_nothing(self):
        """A merge that changed no tracked file leaves the working tree as it was and says so."""
        out = self.fetch(self.gh(""))
        self.assertIn("the merge changed no tracked file", out)
        self.assertEqual(git(self.root, "status", "--porcelain", "--", "tests"), "")

    def test_a_run_of_another_commit_is_refused(self):
        """A run of another commit applies nothing and names both commits."""
        with self.assertRaises(SystemExit) as e:
            fetch_merge.fetch("42", self.root, self.gh("", sha="f" * 40))
        self.assertIn("ffffffffff", str(e.exception))
        self.assertIn(self.sha[:10], str(e.exception))
        self.assertFalse((self.root / fetch_merge.GITHUB_RECORDS).exists())

    def test_a_run_not_finished_is_refused(self):
        """A run still going is refused before anything is downloaded."""
        with self.assertRaises(SystemExit) as e:
            fetch_merge.fetch("42", self.root, self.gh("", status="in_progress"))
        self.assertIn("in_progress", str(e.exception))

    def test_a_patch_with_a_runner_path_is_refused(self):
        """A patch whose added lines hold the runner's workspace path is refused, and the tree is left as it was."""
        bad = self.patch_text("# counts\n\nresults: D:\\a\\QB64Rust\\QB64Rust\\target\n")
        with self.assertRaises(SystemExit) as e:
            fetch_merge.fetch("42", self.root, self.gh(bad))
        self.assertIn("human rule 2", str(e.exception))
        self.assertEqual((self.root / "tests" / "README.md").read_bytes(), README.encode())


class Records(unittest.TestCase):
    """Which files of the artifacts are taken as check's step records."""

    def found(self, *files: str) -> list[str]:
        """The names records() finds when the artifacts hold `files`."""
        with tempfile.TemporaryDirectory() as tmp:
            for f in files:
                path = Path(tmp) / f
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("{}", encoding="utf-8")
            return [p.name for p in fetch_merge.records(Path(tmp))]

    def test_the_file_hashes_are_no_record(self):
        """check's cache of file hashes is left out, in both layouts."""
        self.assertEqual(
            self.found(
                "merge-windows/r/target/check/cli.json",
                "merge-windows/r/target/check/hashes.json",
                "merge-linux/hashes.json",
            ),
            ["cli.json"],
        )

    def test_records_at_the_top_of_an_artifact(self):
        """The Linux job's records, at its artifact's top, are found; logs and test results are not."""
        self.assertEqual(
            self.found(
                "merge-linux/linux-corpus.json",
                "merge-linux/logs/x.json",
                "merge-windows/r/target/check/cli.json",
                "merge-windows/r/target/legacy-tests/results-corpus.json",
            ),
            ["linux-corpus.json", "cli.json"],
        )


class PrivateLines(unittest.TestCase):
    """What private_lines finds, and what it lets pass."""

    def test_the_runners_paths_accounts_and_hosts(self):
        """Each kind of runner detail on an added line is found; removed and context lines are not."""
        lines = [
            "+++ b/tests/README.md",
            "+a D:\\a\\_temp\\x",
            "+b /home/runner/work",
            "+c runneradmin",
            "+d C:/Users/someone/x",
            "+e fv-az123-456",
            "-f D:\\a\\old",
            " g D:\\a\\context",
            "+h tests/corpus/slice.list",
        ]
        patch = "\n".join(lines)
        found = fetch_merge.private_lines(patch)
        self.assertEqual([f.split(":")[0] for f in found], ["2", "3", "4", "5", "6"])


if __name__ == "__main__":
    unittest.main()

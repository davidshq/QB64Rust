#!/usr/bin/env python3
"""Tests of counts.py (studies/archive/31 item 2): a block is replaced and nothing else, and results that are
missing or not of this build are never written as current.

    python -m unittest discover -s tools/legacy_tests -p "test_*.py"
"""

from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import counts
import run_legacy_tests as rlt


class Blocks(unittest.TestCase):
    """Tests of blocks."""

    def test_only_the_block_changes_in_the_text_s_own_line_ends(self):
        """Only the block changes in the text s own line ends."""
        for nl in ("\n", "\r\n"):
            text = nl.join(
                ["# T", "prose", "<!-- counts:x -->", "old", "<!-- /counts:x -->", "after", ""]
            )
            new = counts.replace_block(text, "x", ["a", "b"])
            want = nl.join(
                ["# T", "prose", "<!-- counts:x -->", "a", "b", "<!-- /counts:x -->", "after", ""]
            )
            self.assertEqual(new, want, repr(nl))
            self.assertEqual(counts.replace_block(new, "x", ["a", "b"]), new)

    def test_an_empty_block_is_filled(self):
        """An empty block is filled."""
        text = "<!-- counts:x -->\n<!-- /counts:x -->\n"
        self.assertEqual(
            counts.replace_block(text, "x", ["a"]), "<!-- counts:x -->\na\n<!-- /counts:x -->\n"
        )

    def test_markers_missing_or_twice_are_an_error(self):
        """Markers missing or twice are an error."""
        with self.assertRaises(ValueError):
            counts.replace_block("no markers\n", "x", ["a"])
        twice = "<!-- counts:x -->\n<!-- /counts:x -->\n" * 2
        with self.assertRaises(ValueError):
            counts.replace_block(twice, "x", ["a"])


class VerificationMembership(unittest.TestCase):
    """Tests of verification membership."""

    def test_the_lists_and_the_reasons_of_known_list(self):
        """The lists and the reasons of known list."""
        with tempfile.TemporaryDirectory() as tmp:
            root, lists = Path(tmp, "verification"), Path(tmp, "lists")
            root.mkdir()
            lists.mkdir()
            for name in ("v01_a", "v01_b", "v02_c", "v02_d"):
                (root / f"{name}.bas").write_bytes(b"")
            (lists / "pass.list").write_text("v01_a\n# a comment\n", encoding="utf-8")
            (lists / "known.list").write_text(
                "v01_b\tD-026\nv02_c\tbug: PRINT USING\nv02_d\tbug: LOCATE\n", encoding="utf-8"
            )
            with (
                mock.patch.object(counts, "VERIFICATION_ROOT", root),
                mock.patch.object(counts, "VERIFICATION", lists),
            ):
                lines = counts.verification_membership()
        self.assertEqual(
            lines,
            [
                "Of the 4 programs of `verification\\`, `pass.list` names **1** and `known.list` 3.",
                "",
                "| Reason in `known.list` | Programs |",
                "|---|---|",
                "| `D-026` | 1 |",
                "| `bug` | 2 |",
            ],
        )

    def test_the_programs_judged_by_a_diverged_sidecar(self):
        """The programs judged by a diverged sidecar."""
        with tempfile.TemporaryDirectory() as tmp:
            root, lists = Path(tmp, "verification"), Path(tmp, "lists")
            (lists / "diverged").mkdir(parents=True)
            root.mkdir()
            for name in ("v01_a", "v01_b"):
                (root / f"{name}.bas").write_bytes(b"")
            (lists / "pass.list").write_text("v01_a\nv01_b\n", encoding="utf-8")
            (lists / "diverged" / "v01_b.out.txt").write_bytes(b"exit=0\n")
            (lists / "diverged" / "v01_b.log.txt").write_bytes(b"")
            # The same program's Linux output, not a second program.
            (lists / "diverged" / "v01_b.linux.out.txt").write_bytes(b"exit=0\n")
            with (
                mock.patch.object(counts, "VERIFICATION_ROOT", root),
                mock.patch.object(counts, "VERIFICATION", lists),
            ):
                lines = counts.verification_membership()
        self.assertEqual(
            lines,
            [
                "Of the 2 programs of `verification\\`, `pass.list` names **2** and `known.list` 0.",
                "",
                "Of `pass.list`, 1 differ from QB64pe on purpose and are judged by their `diverged\\` output.",
            ],
        )


class FormatMembership(unittest.TestCase):
    """Tests of format membership."""

    def test_recordings_by_set_and_the_known_differences(self):
        """Recordings by set and the known differences."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for rel in (
                "corpus/g/a.bas",
                "corpus/g/b.bas",
                "programs/x/P.BAS",
                "programs/x/P.divergences",
            ):
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_bytes(b"")
            (root / "known_differences.list").write_text(
                "# comment\ncorpus/g/a\tnot built\n", encoding="utf-8"
            )
            with mock.patch.object(counts, "FORMAT", root):
                lines = counts.format_membership()
        self.assertEqual(
            lines,
            [
                "**3** programs recorded; `known_differences.list` names 1. By set:",
                "",
                "| Set | Recorded |",
                "|---|---|",
                "| `corpus` | 2 |",
                "| `programs` | 1 |",
            ],
        )

    def test_the_other_settings_are_counted_apart_from_the_sets(self):
        """The other settings are counted apart from the sets."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for rel in (
                "corpus/g/a.bas",
                "settings/autoindent=0/corpus/g/a.bas",
                "settings/autoindentsize=2/corpus/g/a.bas",
            ):
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_bytes(b"")
            (root / "settings.list").write_text(
                "# comment\ncorpus/g/a.bas  # why\n", encoding="utf-8"
            )
            with mock.patch.object(counts, "FORMAT", root):
                lines = counts.format_membership()
        self.assertEqual(
            lines[0], "**1** programs recorded; `known_differences.list` names 0. By set:"
        )
        self.assertNotIn("| `settings` |", "\n".join(lines))
        self.assertEqual(
            lines[-2:],
            ["", "Under the other settings: **2** recordings of 1 listed programs, 2 variants."],
        )


class Results(unittest.TestCase):
    """Tests of results."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)
        self.compiler = self.dir / "qb64rust.exe"
        self.compiler.write_bytes(b"build 1")
        for name, value in (("RESULTS", self.dir), ("COMPILER", self.compiler)):
            patcher = mock.patch.object(counts, name, value)
            patcher.start()
            self.addCleanup(patcher.stop)

    def write(self, summary: dict | None = None, **run) -> None:
        """Writes a results file of a full corpus run with the given summary and run fields."""
        record = {
            "version": rlt.RUN_RECORD_VERSION,
            "selection": {},
            "no_fold": False,
            "compiler_sha256": rlt.file_sha256(self.compiler),
            "runner_sha256": rlt.file_sha256(Path(rlt.__file__).resolve()),
        }
        record.update(run)
        data = {"run": record, "summary": {"corpus": summary or {}}, "results": []}
        (self.dir / "results-corpus.json").write_text(json.dumps(data))

    def test_a_run_of_this_build_is_taken(self):
        """A run of this build is taken."""
        self.write()
        data, why = counts.full_run("corpus")
        self.assertEqual(why, "")
        self.assertIsNotNone(data)

    def test_no_results_or_results_of_another_kind_are_refused(self):
        """No results or results of another kind are refused."""
        self.assertIn("no full run", counts.full_run("corpus")[1])
        for run, why in [
            ({"version": 0}, "no run record"),
            ({"compiler_sha256": "0"}, "not of the release build"),
            ({"runner_sha256": "0"}, "another version of the runner"),
            ({"record": True}, "not a plain full run"),
            ({"selection": {"glob": "s1*"}}, "not a plain full run"),
            ({"no_fold": True}, "not a plain full run"),
        ]:
            self.write(**run)
            data, reason = counts.full_run("corpus")
            self.assertIsNone(data, run)
            self.assertIn(why, reason, run)

    def test_the_counts_are_worded_in_the_singular_and_the_plural(self):
        """The counts are worded in the singular and the plural."""
        run = {"started": 0.0, "ended": 60.0, "jobs": 8, "build_cache": True}
        with (
            mock.patch.object(rlt, "load_list", return_value=set()),
            mock.patch.object(rlt, "check_list", return_value=([], [], 0)),
        ):
            for fail, kfail, want in [
                (1, 1, ", 1 does not (a wrong result, "),
                (2, 5, ", 2 do not (a wrong result, "),
                (0, 0, ", 0 do not (a wrong result, "),
            ]:
                self.write({"PASS": 3, "FAIL": fail, "KFAIL": kfail}, **run)
                lines, why = counts.results_block("corpus", self.dir, self.dir / "slice.list")
                self.assertEqual(why, "")
                self.assertIn(want, lines[0])
                self.assertIn(f"{kfail} known failure{'' if kfail == 1 else 's'} (", lines[0])

    def test_a_run_with_the_pass_cache_is_written_with_the_programs_not_run(self):
        # OpenSpec change merge-pass-cache, design D4: a merge's whole suites use the pass cache.
        """A run that served programs from the pass cache is taken, and its block says how many it did not run."""
        run = {"started": 0.0, "ended": 60.0, "jobs": 8, "build_cache": True, "pass_cache": True}
        self.write({"PASS": 3, "FAIL": 0, "KFAIL": 0}, **run)
        data = json.loads((self.dir / "results-corpus.json").read_text())
        data["results"] = [
            {"detail": rlt.PASSED_BEFORE},
            {"detail": rlt.PASSED_BEFORE},
            {"detail": ""},
        ]
        (self.dir / "results-corpus.json").write_text(json.dumps(data))
        with (
            mock.patch.object(rlt, "load_list", return_value=set()),
            mock.patch.object(rlt, "check_list", return_value=([], [], 0)),
        ):
            lines, why = counts.results_block("corpus", self.dir, self.dir / "slice.list")
            self.assertEqual(why, "")
            self.assertIn(", build cache, pass cache (2 not run, passed before), 1 min.", lines[0])
            self.write({"PASS": 3, "FAIL": 0, "KFAIL": 0}, **run, pass_cache_refresh=True)
            lines, _ = counts.results_block("corpus", self.dir, self.dir / "slice.list")
            self.assertNotIn("pass cache", lines[0])


class Strict(unittest.TestCase):
    """`--strict` (the merge's `counts` step, tools/check/steps.py): a block left as it is fails the run."""

    def run_main(self, *argv: str) -> int:
        """Runs `counts.main` on a README whose only block cannot be written; returns its exit
        code."""
        with tempfile.TemporaryDirectory() as d:
            readme = Path(d) / "README.md"
            readme.write_text("<!-- counts:x -->\n<!-- /counts:x -->\n", encoding="utf-8")
            left = [(readme, "x", "results", lambda: (None, "no full run"))]
            with (
                mock.patch.object(counts, "BLOCKS", left),
                mock.patch("sys.argv", ["counts.py", *argv]),
            ):
                return counts.main()

    def test_a_block_left_as_it_is_fails_only_with_strict(self):
        """A block left as it is fails only with strict."""
        self.assertEqual(self.run_main(), 0)
        self.assertEqual(self.run_main("--strict"), 1)


if __name__ == "__main__":
    unittest.main()

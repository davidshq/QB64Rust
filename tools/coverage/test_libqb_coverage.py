"""Tests of libqb_coverage.py: the report, the summary and --run, one per scenario of the spec testing/coverage.

Run:  python -m unittest discover -s tools/coverage -p "test_*.py"
"""

import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

import libqb_coverage as rep
import libqb_lcov as lc


def file_record(
    program: str, rel: str, counted: list[int], run: list[int], functions=(), functions_run=()
) -> dict:
    """A record of one run that ran `run` of the `counted` lines of one file."""
    counts = lc.FileCounts(
        lines=set(counted),
        lines_run=set(run),
        functions=set(functions),
        functions_run=set(functions_run),
    )
    return lc.record(program, {rel: counts}, set())


def merged_of(*records: dict) -> lc.Merged:
    """The records merged, as the report reads them."""
    return lc.merge(io.StringIO("".join(json.dumps(r) + "\n" for r in records)))


PRINT_USING = "internal/c/libqb-cpp/print-using.cpp"


class ReportTest(unittest.TestCase):
    """The report's scenarios."""

    def test_two_programs_merged(self):
        """One program runs line 10, another line 11: the report gives both as run."""
        m = merged_of(
            file_record("a", PRINT_USING, [10, 11, 12], [10]),
            file_record("b", PRINT_USING, [10, 11, 12], [11]),
        )
        text = rep.report(m)
        self.assertIn("lines 2 / 3 (66.7%)", text)
        self.assertIn("lines not run: 12", text)

    def test_third_party_code_left_out(self):
        """A record that holds a third-party file does not bring it into the report."""
        m = merged_of(file_record("a", "internal/c/parts/audio/miniaudio/miniaudio.h", [5], [5]))
        self.assertNotIn("miniaudio", rep.report(m))
        self.assertNotIn("miniaudio", rep.summary(m, "abc"))

    def test_qb64pe_code_under_parts_kept(self):
        """QB64pe's own font.cpp, under parts/, is in the report."""
        m = merged_of(file_record("a", "internal/c/parts/video/font/font.cpp", [10, 11], [10]))
        self.assertIn("internal/c/parts/video/font/font.cpp", rep.report(m))

    def test_a_record_without_counts(self):
        """A run without counts is counted and named."""
        m = merged_of(
            file_record("a", PRINT_USING, [1], [1]), lc.no_counts_record("v01", "timeout")
        )
        text = rep.report(m)
        self.assertIn("2 runs, 1 without counts", text)
        self.assertIn("no counts: v01 (timeout)", text)

    def test_functions_not_run_demangled(self):
        """A function no run reached is listed by its line, with the demangler's name."""
        m = merged_of(
            file_record("a", PRINT_USING, [1, 602], [1], [(1, "_Z1fv"), (602, "_Z1gv")], ["_Z1fv"])
        )
        text = rep.report(m, lambda names: [n.upper() for n in names])
        self.assertIn("functions 1 / 2 (50.0%)", text)
        self.assertIn("    602: _Z1GV", text)
        self.assertNotIn("_Z1FV", text)


class SummaryTest(unittest.TestCase):
    """The summary to commit."""

    def test_a_row_per_file_and_the_commit(self):
        """The summary names the commit and has one row per file and the totals, with no local paths."""
        m = merged_of(
            file_record("a", PRINT_USING, [1, 2], [1]),
            file_record("b", "internal/c/libqb-cpp/x86-emulator.cpp", [1, 2, 3], []),
        )
        text = rep.summary(m, "1234abc")
        self.assertIn("Commit `1234abc`; 2 runs, 0 of them without counts.", text)
        self.assertIn("| `internal/c/libqb-cpp/print-using.cpp` | 1 / 2 (50.0%) | - | - |", text)
        self.assertIn("| `internal/c/libqb-cpp/x86-emulator.cpp` | 0 / 3 (0.0%) | - | - |", text)
        self.assertIn("| all | 1 / 5 (20.0%) | - | - |", text)
        self.assertNotIn("partial", text)

    def test_the_suites_that_failed(self):
        """A suite whose run failed is named, since its counts may be partial."""
        m = merged_of(file_record("a", PRINT_USING, [1, 2], [1]))
        text = rep.summary(m, "1234abc", ("corpus", "verification"))
        self.assertIn("counts may be partial: corpus, verification.", text)

    def test_the_unit_tests_summary_has_only_the_tested_files(self):
        """The unit tests' summary has a row for each file a test program is written for, and no other."""
        m = merged_of(
            file_record("unit/print_using", PRINT_USING, [1, 2], [1]),
            file_record("unit/print_using", "internal/c/libqb.cpp", [1, 2, 3], [1]),
        )
        tested = {PRINT_USING: ["print_using"], "internal/c/libqb-cpp/network.cpp": ["a", "b"]}
        text = rep.unit_summary(m, "1234abc", tested, network=False)
        self.assertIn("Commit `1234abc`; 2 test programs, 0 of them without counts.", text)
        self.assertIn(f"| `{PRINT_USING}` | `print_using` | 1 / 2 (50.0%) | - | - |", text)
        # A tested file no record names has a row that shows nothing ran.
        self.assertIn("| `internal/c/libqb-cpp/network.cpp` | `a`, `b` | - | - | - |", text)
        self.assertNotIn("libqb.cpp", text)
        self.assertIn("loopback checks did not run", text)
        self.assertNotIn("partial", text)
        failed = rep.unit_summary(m, "1234abc", tested, network=True, failed=True)
        self.assertIn("loopback checks ran.", failed)
        self.assertIn("A test failed, so the counts may be partial.", failed)

    def test_a_tested_file_without_line_counts(self):
        """A tested file that no record counts is named, and so is one whose record has no lines; qbx.cpp, which
        is never counted, is not."""
        m = merged_of(
            file_record("unit/print_using", PRINT_USING, [1, 2], [1]),
            file_record("unit/files", "internal/c/libqb/src/files.cpp", [], []),
        )
        tested = {
            PRINT_USING: ["print_using"],
            "internal/c/libqb/src/files.cpp": ["files"],
            "internal/c/libqb.cpp": ["libqb_core"],
            "internal/c/qbx.cpp": ["qbx_calls"],
        }
        self.assertEqual(
            rep.uncounted(m, tested), ["internal/c/libqb.cpp", "internal/c/libqb/src/files.cpp"]
        )

    def test_ranges(self):
        """Line numbers become ranges."""
        self.assertEqual(rep.ranges([9, 3, 4, 5, 11, 12]), "3-5, 9, 11-12")
        self.assertEqual(rep.ranges([]), "")


class RunTest(unittest.TestCase):
    """The --run mode: its list of programs, the suites it runs, and the commit it names."""

    def setUp(self):
        """A temporary folder for lists and records."""
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self):
        """Removes the temporary folder."""
        self.tmp.cleanup()

    def write(self, name: str, text: str) -> Path:
        """Writes a file in the temporary folder and returns its path."""
        path = self.dir / name
        path.write_text(text, encoding="utf-8")
        return path

    def test_a_list_by_suite(self):
        """A list's programs are grouped by suite; comments and blank lines are skipped."""
        path = self.write(
            "a.list",
            "# heading\n\ncorpus screen/s01_cls.bas\nverification v40_a1  # why\ncorpus x.bas\n",
        )
        self.assertEqual(
            rep.read_list(path),
            {"corpus": ["screen/s01_cls.bas", "x.bas"], "verification": ["v40_a1"]},
        )

    def test_a_list_with_a_bad_line(self):
        """A line without a known suite and a program is refused, with its line number."""
        for text in ("upstream foo.bas\n", "corpus\n"):
            with self.subTest(text=text), self.assertRaisesRegex(ValueError, r"a\.list:1:"):
                rep.read_list(self.write("a.list", text))

    def test_a_list_of_comments_runs_nothing(self):
        """A list that names no program, as the repository's is, runs nothing and passes."""
        empty = self.write("empty.list", "# only comments\n\n")
        with (
            mock.patch.object(sys, "argv", ["x", "--run", "--list", str(empty)]),
            mock.patch.object(rep, "run_suites") as run,
            redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(rep.main(), 0)
        run.assert_not_called()

    def test_only_the_suites_of_a_list_run(self):
        """A list runs only its suites, each with its own list and records file, and old records go first."""
        records = self.dir / "records"
        records.mkdir()
        (records / "old.txt").write_text("{}\n", encoding="utf-8")
        calls = []

        def fake(cmd, **_):
            """Records the command and writes its records file."""
            calls.append(cmd)
            Path(cmd[cmd.index("--libqb-coverage") + 1]).write_text("", encoding="utf-8")
            return subprocess.CompletedProcess(cmd, 1 if "corpus" in cmd else 0)

        with (
            mock.patch.object(rep.subprocess, "run", side_effect=fake),
            redirect_stdout(io.StringIO()),
        ):
            files, failed = rep.run_suites(
                Path("q.exe"), self.dir, {"corpus": ["a.bas"], "verification": ["v1"]}
            )
        self.assertEqual([c[c.index("--suite") + 1] for c in calls], ["corpus", "verification"])
        self.assertEqual((records / "corpus.list").read_text(encoding="utf-8"), "a.bas\n")
        self.assertEqual([f.name for f in files], ["corpus.txt", "verification.txt"])
        self.assertEqual(failed, ("corpus",))
        self.assertFalse((records / "old.txt").exists())
        # Each suite its own results folder, so the second's results-partial.json never replaces the first's.
        self.assertEqual(
            [Path(c[c.index("--results") + 1]).name for c in calls], ["corpus", "verification"]
        )

    def test_failed_suites_in_the_summary_written_again(self):
        """--failed names the suites whose run failed when the summary is written again from records."""
        records = self.write("r.txt", json.dumps(file_record("a", PRINT_USING, [1, 2], [1])) + "\n")
        summary = self.dir / "coverage.md"
        argv = ["x", str(records), "--out", str(self.dir / "out"), "--summary", str(summary)]
        with (
            mock.patch.object(sys, "argv", argv + ["--failed", "verification"]),
            mock.patch.object(rep, "demangler", lambda _: lambda names: names),
            mock.patch.object(rep, "commit_of", lambda: "1234abc"),
            redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(rep.main(), 1)
        self.assertIn("partial: verification.", summary.read_text(encoding="utf-8"))

    def test_the_commit_with_untracked_files(self):
        """An untracked file makes the tree differ from its commit, as the suites read it."""

        def fake(cmd, **_):
            """git's answers: the commit, and one untracked file."""
            out = "abc1234\n" if "rev-parse" in cmd else "?? new.bas\n"
            return subprocess.CompletedProcess(cmd, 0, stdout=out)

        with (
            mock.patch.dict(os.environ, {"QB64RUST_TREE_COMMIT": ""}),
            mock.patch.object(rep.subprocess, "run", side_effect=fake),
        ):
            self.assertEqual(rep.commit_of(), "abc1234 + changes")

    def test_the_commit_from_check(self):
        """In the suites VM, whose tree has no .git, the commit comes from check's QB64RUST_TREE_COMMIT."""
        with mock.patch.dict(os.environ, {"QB64RUST_TREE_COMMIT": "abc1234 + changes"}):
            self.assertEqual(rep.commit_of(), "abc1234 + changes")


if __name__ == "__main__":
    unittest.main()

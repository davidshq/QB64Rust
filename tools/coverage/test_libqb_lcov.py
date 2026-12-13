"""Tests of libqb_lcov.py: reading llvm-cov's lcov into libqb's own files, and the records' sets and merge.

Run:  python -m unittest discover -s tools/coverage -p "test_*.py"

The lcov here is in the form llvm-cov export -format=lcov writes it, under a made-up root.
"""

import io
import json
import unittest
from pathlib import Path

import libqb_lcov as lc

ROOT = "/build/libqb-coverage"
REPO = Path(__file__).resolve().parents[2]

LCOV = """SF:/BUILD/libqb-coverage/internal/c/libqb-cpp/print-using.cpp
FN:1,_Z11print_usingP3qbsiS0_S0_
FN:602,_Z21print_using_integer64P3qbsxiS0_
FNDA:3,_Z11print_usingP3qbsiS0_S0_
FNDA:0,_Z21print_using_integer64P3qbsxiS0_
BRDA:3,0,0,2
BRDA:3,0,1,-
DA:1,3
DA:2,0
DA:3,3
end_of_record
SF:/build/libqb-coverage/internal/c/parts/video/font/font.cpp
DA:10,1
end_of_record
SF:/build/libqb-coverage/internal/c/parts/audio/miniaudio/miniaudio.h
DA:5,9
end_of_record
SF:/toolchain/include/c++/v1/vector
DA:7,1
end_of_record
"""


def lines_of(*records: dict) -> io.StringIO:
    """Records as the lines of a record file."""
    return io.StringIO("".join(json.dumps(r) + "\n" for r in records))


class ParseTest(unittest.TestCase):
    """Reading lcov."""

    def test_own_files_only_relative_to_the_copy(self):
        """libqb's own files are kept with paths from internal/c; third-party and toolchain files are not."""
        files = lc.parse_lcov(LCOV, ROOT)
        self.assertEqual(
            sorted(files),
            ["internal/c/libqb-cpp/print-using.cpp", "internal/c/parts/video/font/font.cpp"],
        )

    def test_lines_branches_functions(self):
        """What a file counts and what of it ran."""
        f = lc.parse_lcov(LCOV, ROOT)["internal/c/libqb-cpp/print-using.cpp"]
        self.assertEqual(f.lines, {1, 2, 3})
        self.assertEqual(f.lines_run, {1, 3})
        self.assertEqual(f.branches, {(3, 0, 0), (3, 0, 1)})
        self.assertEqual(f.branches_run, {(3, 0, 0)})
        self.assertEqual(
            f.functions,
            {(1, "_Z11print_usingP3qbsiS0_S0_"), (602, "_Z21print_using_integer64P3qbsxiS0_")},
        )
        self.assertEqual(f.functions_run, {"_Z11print_usingP3qbsiS0_S0_"})

    def test_a_line_that_cannot_be_read(self):
        """A malformed count stops the reading with the line."""
        with self.assertRaisesRegex(lc.RecordError, "DA:x"):
            lc.parse_lcov("SF:" + ROOT + "/internal/c/a.cpp\nDA:x,1\n", ROOT)


class ThirdPartyTest(unittest.TestCase):
    """The list of third-party code."""

    def test_every_entry_exists(self):
        """Each folder or file of the list is in libqb, so a library that moves cannot drop out silently."""
        for entry in lc.THIRD_PARTY:
            with self.subTest(entry=entry):
                self.assertTrue((REPO / "libqb" / entry).exists(), entry)

    def test_qb64pe_code_under_parts_is_own(self):
        """parts/ mixes QB64pe's own files, which count, with vendored libraries, which do not."""
        self.assertTrue(lc.is_own("internal/c/parts/video/font/font.cpp"))
        self.assertTrue(lc.is_own("internal/c/parts/video/image/sg_pcx/sg_pcx.cpp"))
        self.assertTrue(lc.is_own("internal/c/parts/data/compression.cpp"))
        self.assertFalse(lc.is_own("internal/c/parts/data/miniz.c"))
        self.assertFalse(lc.is_own("internal/c/parts/video/font/freetype/src/base/ftbase.c"))
        self.assertFalse(lc.is_own("other/x.cpp"))


class RecordTest(unittest.TestCase):
    """Records and their merge."""

    def test_no_local_paths(self):
        """Every file a record names starts with internal/c/."""
        r = lc.record("s01", lc.parse_lcov(LCOV, ROOT), set())
        self.assertTrue(all(rel.startswith("internal/c/") for rel in r["files"]))
        self.assertNotIn("build", json.dumps(r))

    def test_a_set_is_written_once(self):
        """The second record of the same counted lines names the set without writing it again."""
        seen: set[str] = set()
        first = lc.record("a", lc.parse_lcov(LCOV, ROOT), seen)
        second = lc.record("b", lc.parse_lcov(LCOV, ROOT), seen)
        self.assertEqual(len(first["sets"]), 2)
        self.assertEqual(second["sets"], {})
        merged = lc.merge(lines_of(first, second))
        self.assertEqual(merged.runs, 2)

    def test_two_programs_merged(self):
        """One program runs line 2, another line 3: both are run in the merge."""
        a = lc.parse_lcov(LCOV.replace("DA:2,0", "DA:2,1").replace("DA:3,3", "DA:3,0"), ROOT)
        b = lc.parse_lcov(LCOV.replace("DA:1,3", "DA:1,0"), ROOT)
        seen: set[str] = set()
        merged = lc.merge(lines_of(lc.record("a", a, seen), lc.record("b", b, seen)))
        f = merged.files["internal/c/libqb-cpp/print-using.cpp"]
        self.assertEqual(f.lines_run, {1, 2, 3})

    def test_variants_count_their_own_lines(self):
        """Two variants of a file count different lines; the merge counts both."""
        other = LCOV.replace("DA:3,3", "DA:3,3\nDA:4,0")
        seen: set[str] = set()
        merged = lc.merge(
            lines_of(
                lc.record("a", lc.parse_lcov(LCOV, ROOT), seen),
                lc.record("b", lc.parse_lcov(other, ROOT), seen),
            )
        )
        self.assertEqual(merged.files["internal/c/libqb-cpp/print-using.cpp"].lines, {1, 2, 3, 4})

    def test_a_run_without_counts(self):
        """A run that wrote no counts is counted and named."""
        merged = lc.merge(lines_of(lc.no_counts_record("v01", "timeout")))
        self.assertEqual(merged.runs, 1)
        self.assertEqual(merged.without_counts, [("v01", "timeout")])
        self.assertEqual(merged.files, {})

    def test_a_set_written_after_its_first_use(self):
        """Records out of order (a set in a later record than the first that names it) merge the same."""
        a = lc.parse_lcov(LCOV.replace("DA:2,0", "DA:2,1"), ROOT)
        seen: set[str] = set()
        first, second = lc.record("a", a, seen), lc.record("b", lc.parse_lcov(LCOV, ROOT), seen)
        in_order = lc.merge(lines_of(first, second))
        reversed_ = lc.merge(lines_of(second, first))
        self.assertEqual(in_order.files, reversed_.files)
        self.assertEqual(
            reversed_.files["internal/c/libqb-cpp/print-using.cpp"].lines_run, {1, 2, 3}
        )

    def test_a_set_in_no_record(self):
        """A record that names a set no record holds cannot be read."""
        r = lc.record("a", lc.parse_lcov(LCOV, ROOT), set())
        r["sets"] = {}
        with self.assertRaisesRegex(lc.RecordError, "is in no record"):
            lc.merge(lines_of(r))

    def test_a_record_that_is_not_json(self):
        """A broken line stops the merge with its number."""
        with self.assertRaisesRegex(lc.RecordError, "record 1"):
            lc.merge(io.StringIO("{not json\n"))


if __name__ == "__main__":
    unittest.main()

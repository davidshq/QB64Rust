"""Tests of shift_citations.py: the line map of a diff, the rewriting of a page's citations, and whole runs in a
git repository of their own."""

import contextlib
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import shift_citations as sc

# libqb.cpp's own diff when the network code and PRINT USING left it: lines removed in four places.
DIFF = """diff --git a/x.cpp b/x.cpp
--- a/x.cpp
+++ b/x.cpp
@@ -121,18 +121,2 @@ int64 last = 0;
@@ -141,20 +124,0 @@ list *special_handles = NULL;
@@ -3082,12 +3045,0 @@ void sub_end() {
@@ -3214,2 +3165,0 @@ int32 draw_num_undefined;
"""
FILE = "libqb\\internal\\c\\libqb.cpp"


class LineMap(unittest.TestCase):
    """parse_hunks, map_line and changed_inside."""

    def test_hunks_are_read_with_and_without_counts(self):
        """A hunk header without a count means one line."""
        hunks = sc.parse_hunks("@@ -5 +5,3 @@\n@@ -9,0 +12 @@ x\n@@ -20,2 +23,0 @@\n")
        self.assertEqual(hunks, [sc.Hunk(5, 1, 5, 3), sc.Hunk(9, 0, 12, 1), sc.Hunk(20, 2, 23, 0)])

    def test_lines_move_by_what_was_removed_above_them(self):
        """A line keeps its number above the first hunk and loses each removed line above it."""
        hunks = sc.parse_hunks(DIFF)
        self.assertEqual(sc.map_line(hunks, 100), 100)
        self.assertEqual(sc.map_line(hunks, 140), 124)
        self.assertEqual(sc.map_line(hunks, 490), 454)
        self.assertEqual(sc.map_line(hunks, 3094), 3046)
        self.assertEqual(sc.map_line(hunks, 3216), 3166)

    def test_a_removed_line_has_no_new_number(self):
        """A line inside a hunk that changed its number of lines cannot be placed."""
        hunks = sc.parse_hunks(DIFF)
        self.assertIsNone(sc.map_line(hunks, 121))
        self.assertIsNone(sc.map_line(hunks, 160))
        self.assertIsNone(sc.map_line(hunks, 3093))

    def test_added_lines_move_what_follows(self):
        """Lines added after line 9 move line 10, not line 9."""
        hunks = sc.parse_hunks("@@ -9,0 +10,4 @@\n")
        self.assertEqual(sc.map_line(hunks, 9), 9)
        self.assertEqual(sc.map_line(hunks, 10), 14)

    def test_a_line_changed_in_place_keeps_its_place(self):
        """A hunk with as many new lines as old ones maps line for line."""
        hunks = sc.parse_hunks("@@ -3,2 +3,4 @@\n@@ -10,3 +12,3 @@\n")
        self.assertEqual(sc.map_line(hunks, 11), 13)
        self.assertEqual(sc.map_line(hunks, 13), 15)

    def test_changes_inside_a_range_are_found(self):
        """A removal, a change or an addition inside the range counts; one that only touches its end does not."""
        hunks = sc.parse_hunks("@@ -20,2 +20,0 @@\n@@ -30,0 +29,1 @@\n")
        self.assertTrue(sc.changed_inside(hunks, 15, 20))
        self.assertTrue(sc.changed_inside(hunks, 21, 25))
        self.assertFalse(sc.changed_inside(hunks, 22, 29))
        self.assertTrue(sc.changed_inside(hunks, 29, 31))
        self.assertFalse(sc.changed_inside(hunks, 25, 30))
        self.assertFalse(sc.changed_inside(hunks, 31, 40))


class Move(unittest.TestCase):
    """move: one citation after a file's hunks."""

    def test_a_range_moves_whole(self):
        """Both ends move by the same lines when nothing changed between them."""
        got = sc.move(sc.Cite(FILE, 490, 509), FILE, sc.parse_hunks(DIFF))
        self.assertEqual(got, sc.Moved(sc.Cite(FILE, 454, 473)))

    def test_a_range_around_removed_lines_is_noted(self):
        """A range whose ends stay but whose inside lost lines is kept around them, with a note."""
        got = sc.move(sc.Cite(FILE, 3080, 3100), FILE, sc.parse_hunks(DIFF))
        self.assertEqual(got.cite, sc.Cite(FILE, 3044, 3052))
        self.assertIn("read it again", got.note)

    def test_a_removed_end_is_not_moved(self):
        """A citation whose first line was removed has no new place."""
        got = sc.move(sc.Cite(FILE, 3085, 3100), FILE, sc.parse_hunks(DIFF))
        self.assertIsNone(got.cite)

    def test_a_file_that_is_gone_is_not_moved(self):
        """No new path means the file was deleted."""
        self.assertIsNone(sc.move(sc.Cite(FILE, 1, 2), None, []).cite)

    def test_a_renamed_file_gets_its_new_name(self):
        """The new path replaces the old one, and the lines move as its hunks say."""
        got = sc.move(
            sc.Cite("a\\old.cpp", 10, 12), "b\\new.cpp", sc.parse_hunks("@@ -1,0 +1,5 @@\n")
        )
        self.assertEqual(got.cite, sc.Cite("b\\new.cpp", 15, 17))


def mover(cite: sc.Cite) -> sc.Moved:
    """Where a citation of FILE points after DIFF; other files are unchanged."""
    if cite.path != FILE:
        return sc.Moved(cite)
    return sc.move(cite, FILE, sc.parse_hunks(DIFF))


class Page(unittest.TestCase):
    """shift_page: a page's text at the base and now."""

    BASE = (
        "One.\n<!-- src: read: libqb\\internal\\c\\libqb.cpp:490-509 -->\n\n"
        "Two.\n<!-- src: D-031; read: libqb\\internal\\c\\libqb.cpp:4628; read: crates\\x.rs:5-9 -->\n"
    )

    def test_citations_are_rewritten(self):
        """Each citation of the changed file moves; the other file's and the rest of the text stay."""
        text, out, failed = sc.shift_page(self.BASE, self.BASE, mover)
        self.assertEqual(
            text,
            "One.\n<!-- src: read: libqb\\internal\\c\\libqb.cpp:454-473 -->\n\n"
            "Two.\n<!-- src: D-031; read: libqb\\internal\\c\\libqb.cpp:4578; read: crates\\x.rs:5-9 -->\n",
        )
        self.assertEqual(len(out), 2)
        self.assertEqual(failed, [])

    def test_a_second_run_changes_nothing(self):
        """A page already rewritten is left, also when a moved citation equals another one's old text."""
        once, _, _ = sc.shift_page(self.BASE, self.BASE, mover)
        twice, out, failed = sc.shift_page(self.BASE, once, mover)
        self.assertEqual((twice, out, failed), (once, [], []))
        base = "<!-- src: read: f:10; read: f:20 -->\n"
        chain = {10: 20, 20: 30}
        step = lambda c: sc.Moved(sc.Cite(c.path, chain[c.start], chain[c.end]))
        once, _, _ = sc.shift_page(base, base, step)
        self.assertEqual(once, "<!-- src: read: f:20; read: f:30 -->\n")
        self.assertEqual(sc.shift_page(base, once, step)[0], once)

    def test_an_item_without_read_moves_too(self):
        """A source comment's later items may leave `read: ` out; text outside a comment is no citation."""
        base = (
            "See libqb\\internal\\c\\libqb.cpp:490-509.\n"
            "<!-- src: read: crates\\x.rs:1; libqb\\internal\\c\\libqb.cpp:490-509; tests\\corpus\\slice\\s01 -->\n"
        )
        text, out, _ = sc.shift_page(base, base, mover)
        self.assertEqual(
            text,
            "See libqb\\internal\\c\\libqb.cpp:490-509.\n"
            "<!-- src: read: crates\\x.rs:1; libqb\\internal\\c\\libqb.cpp:454-473; tests\\corpus\\slice\\s01 -->\n",
        )
        self.assertEqual(len(out), 1)

    def test_a_citation_edited_by_hand_is_left(self):
        """A citation that is neither the base's nor the moved one was written for the working tree."""
        now = self.BASE.replace("490-509", "460-470")
        text, out, _ = sc.shift_page(self.BASE, now, mover)
        self.assertIn("libqb.cpp:460-470", text)
        self.assertIn("libqb.cpp:4578", text)
        self.assertEqual(len(out), 1)

    def test_a_page_with_a_new_citation_still_moves_the_old_ones(self):
        """With citations added since the base, those still as at the base are found and moved."""
        now = "New.\n<!-- src: read: crates\\y.rs:1-3 -->\n\n" + self.BASE
        text, _, _ = sc.shift_page(self.BASE, now, mover)
        self.assertIn("libqb.cpp:454-473", text)
        self.assertIn("libqb.cpp:4578", text)
        self.assertIn("crates\\y.rs:1-3", text)

    def test_a_citation_that_cannot_move_is_reported_and_left(self):
        """A removed first line leaves the citation as it was and names it."""
        base = "<!-- src: read: libqb\\internal\\c\\libqb.cpp:3085-3100 -->\n"
        text, out, failed = sc.shift_page(base, base, mover)
        self.assertEqual(text, base)
        self.assertEqual(out, [])
        self.assertEqual(len(failed), 1)
        self.assertIn("not moved", failed[0])


class Runs(unittest.TestCase):
    """main in a git repository of its own: a cited file of 20 lines and a page that cites line 15."""

    PAGE = "docs/reference/entries/word.md"

    def setUp(self):
        """Makes the repository and commits the file and the page."""
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.git("init", "-q")
        self.write("src/code.cpp", "".join(f"line {i}\n" for i in range(1, 21)))
        self.write(self.PAGE, "Text.\n<!-- src: read: src\\code.cpp:15 -->\n")
        self.write("src/other.cpp", "a\nb\n")
        self.write("docs/reference/entries/other.md", "<!-- src: read: src\\other.cpp:2 -->\n")
        self.git("add", ".")
        self.git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "base")
        patch = mock.patch.object(sc, "REPO", self.root)
        patch.start()
        self.addCleanup(patch.stop)
        self.addCleanup(self.tmp.cleanup)

    def git(self, *args):
        """Runs git in the repository."""
        subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)

    def write(self, rel, text):
        """Writes a file of the repository."""
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")

    def remove_lines(self, count):
        """Removes the first `count` lines of the cited file."""
        path = self.root / "src/code.cpp"
        lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
        path.write_text("".join(lines[count:]), encoding="utf-8", newline="\n")

    def run_main(self, *args):
        """Runs main with args; its exit status and what it printed."""
        out = io.StringIO()
        with (
            mock.patch.object(sys, "argv", ["shift_citations.py", *args]),
            contextlib.redirect_stdout(out),
        ):
            status = sc.main()
        return status, out.getvalue()

    def cited(self):
        """The citation the page holds now."""
        return (self.root / self.PAGE).read_text(encoding="utf-8").splitlines()[1]

    def test_check_finds_a_citation_to_move_and_writes_nothing(self):
        """With lines removed above it, --check exits 1 and leaves the page."""
        self.remove_lines(3)
        status, out = self.run_main("--check")
        self.assertEqual(status, 1)
        self.assertIn("src\\code.cpp:15 -> src\\code.cpp:12", out)
        self.assertIn("code.cpp:15 -->", self.cited())
        self.assertFalse(sc.stamp_path().exists())

    def test_a_second_move_after_a_run_is_measured_from_that_run(self):
        """Lines removed after a run move the citation again by those lines alone, and --check then passes."""
        self.remove_lines(3)
        self.assertEqual(self.run_main()[0], 0)
        self.assertIn("code.cpp:12 -->", self.cited())
        self.remove_lines(2)
        self.assertEqual(self.run_main("--check")[0], 1)
        self.assertEqual(self.run_main()[0], 0)
        self.assertIn("code.cpp:10 -->", self.cited())
        self.assertEqual(self.run_main("--check")[0], 0)
        self.assertEqual(self.run_main()[0], 0)
        self.assertIn("code.cpp:10 -->", self.cited())

    def test_the_record_of_another_head_is_not_used(self):
        """After a commit the record no longer counts, and the committed page needs nothing."""
        self.remove_lines(3)
        self.run_main()
        self.git("add", ".")
        self.git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "moved")
        status, out = self.run_main("--check")
        self.assertEqual(status, 0, out)
        self.assertIn("0 pages would be rewritten", out)

    def test_a_page_of_a_file_that_did_not_change_is_left(self):
        """The other page's file is unchanged, so it is not read or rewritten."""
        self.remove_lines(3)
        _, out = self.run_main()
        self.assertNotIn("other.md", out)

    def test_a_renamed_page_is_compared_with_its_old_text(self):
        """A page moved with git mv still has its citation moved, and says it was renamed."""
        self.git("mv", self.PAGE, "docs/reference/entries/renamed.md")
        self.PAGE = "docs/reference/entries/renamed.md"
        self.remove_lines(3)
        status, out = self.run_main()
        self.assertEqual(status, 0)
        self.assertIn("renamed from docs/reference/entries/word.md", out)
        self.assertIn("code.cpp:12 -->", self.cited())


if __name__ == "__main__":
    unittest.main()

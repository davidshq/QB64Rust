"""The self-build check's own tests: what it copies, what counts as the same, how it fails. No compiler is run."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import self_build  # pylint: disable=wrong-import-position


def whole(**changed: bytes) -> dict[str, bytes]:
    """A translation with enough files to count as whole; `changed` replaces or adds files by stem."""
    files = {f"f{i}.txt": b"a\nb\n" for i in range(self_build.LEAST_FILES)}
    return files | {f"{stem}.txt": text for stem, text in changed.items()}


class Verdict(unittest.TestCase):
    """The comparison of two translations."""

    def test_the_same_files_pass(self) -> None:
        """Two equal translations pass, and the report counts the files."""
        same, text = self_build.verdict(whole(), whole())
        self.assertTrue(same)
        self.assertIn(f"{self_build.LEAST_FILES} files", text)

    def test_one_changed_line_fails(self) -> None:
        """A changed line fails, named with its file, its number and both texts."""
        same, text = self_build.verdict(whole(), whole(f7=b"a\nX\n"))
        self.assertFalse(same)
        for part in ("f7.txt: line 2", "original: b", "ours:     X"):
            self.assertIn(part, text)

    def test_a_shorter_file_fails(self) -> None:
        """A file that ends early differs at the first missing line."""
        same, text = self_build.verdict(whole(), whole(f7=b"a\n"))
        self.assertFalse(same)
        self.assertIn("<end of file>", text)

    def test_line_ends_alone_fail(self) -> None:
        """Files that differ in their line ends only are not the same."""
        self.assertFalse(self_build.verdict(whole(), whole(f7=b"a\r\nb\r\n"))[0])

    def test_a_file_on_one_side_fails(self) -> None:
        """A file that only one of the two writes fails, whichever it is."""
        self.assertIn("only ours", self_build.verdict(whole(), whole(extra=b""))[1])
        self.assertIn("only the original", self_build.verdict(whole(extra=b""), whole())[1])

    def test_two_empty_translations_fail(self) -> None:
        """Nothing written on either side is no pass."""
        self.assertFalse(self_build.verdict({}, {})[0])

    def test_a_long_report_is_cut(self) -> None:
        """Only the first differing files are named, and the rest counted."""
        _, text = self_build.verdict(whole(), {})
        self.assertIn(f"and {self_build.LEAST_FILES - self_build.SHOWN} more", text)


class Steps(unittest.TestCase):
    """The scratch trees and the commands."""

    def test_a_tree_leaves_out_the_toolchain_and_old_output(self) -> None:
        """The copy holds the sources and an empty internal/temp, not the toolchain, objects or old C++."""
        with tempfile.TemporaryDirectory() as tmp:
            clone, tree = Path(tmp, "clone"), Path(tmp, "tree")
            for name in (
                "source/qb64pe.bas",
                "internal/c/qbx.cpp",
                "internal/c/qbx.o",
                "internal/c/c_compiler/bin/c++.exe",
                "internal/support/a.bi",
                "internal/temp/main.txt",
            ):
                path = clone / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b"")
            self_build.make_tree(clone, tree)
            files = {p.relative_to(tree).as_posix() for p in tree.rglob("*") if p.is_file()}
            self.assertEqual(
                files, {"source/qb64pe.bas", "internal/c/qbx.cpp", "internal/support/a.bi"}
            )
            self.assertEqual(self_build.written(tree), {})

    def test_a_trees_own_path_is_no_difference(self) -> None:
        """The same C++ written in two folders compares equal, though a log statement holds the full path."""
        with tempfile.TemporaryDirectory() as tmp:
            sides = []
            for side in ("old", "new"):
                tree = Path(tmp, side)
                out = tree / "internal" / "temp"
                out.mkdir(parents=True)
                path = str(tree / "x.bas").replace(self_build.SEP, self_build.SEP * 2)
                (out / "main0.txt").write_bytes(f'log("{path}");'.encode())
                (out / "incone.txt").write_bytes(str(tree / "x.bi").encode())
                sides.append(self_build.written(tree))
            self.assertEqual(sides[0], sides[1])

    def test_a_failed_command_shows_its_errors(self) -> None:
        """A command's exit code and its error lines are in the failure's text."""
        code = "print('x.bas:1:2: error: no'); print('fine'); raise SystemExit(3)"
        with self.assertRaises(self_build.Failed) as caught:
            self_build.run("a step", [sys.executable, "-c", code], Path.cwd())
        text = str(caught.exception)
        self.assertIn("a step: exit code 3", text)
        self.assertIn("x.bas:1:2: error: no", text)
        self.assertNotIn("fine", text)

    def test_a_missing_clone_is_exit_code_2(self) -> None:
        """Without the clone the check says what is missing and does not pass."""
        with tempfile.TemporaryDirectory() as tmp:
            args = ["--qb-root", tmp, "--qb64rust", sys.executable]
            self.assertEqual(self_build.main(args), 2)


if __name__ == "__main__":
    unittest.main()

"""Tests of check_repo.py's findings in one file (no git repository needed)."""

import unittest

import check_repo


class FileFindings(unittest.TestCase):
    """Tests of file_findings."""

    def test_a_private_path_in_libqb_is_found(self):
        """A private path added to a libqb source is a finding: libqb is this project's code."""
        got = check_repo.file_findings(
            "libqb/internal/c/libqb.cpp", b"int a;\n// see C:\\Users\\me\\notes.txt\n", True
        )
        self.assertEqual(got, ["libqb/internal/c/libqb.cpp:2: local path"])

    def test_a_known_libqb_line_is_allowed(self):
        """QB64pe's example path in filesystem.cpp is a known line, not a finding."""
        line = b"/// @param fileSpec This can be a path (i.e. C:/Windows/*.* or /usr/lib/* etc.).\n"
        self.assertEqual(
            check_repo.file_findings("libqb/internal/c/libqb/src/filesystem.cpp", line, True), []
        )

    def test_the_known_line_is_known_in_its_file_only(self):
        """The same example path in another libqb file is a finding."""
        line = b"// (i.e. C:/Windows/*.* or /usr/lib/* etc.)\n"
        got = check_repo.file_findings("libqb/internal/c/libqb/src/other.cpp", line, True)
        self.assertEqual(got, ["libqb/internal/c/libqb/src/other.cpp:1: local path"])

    def test_a_made_up_profile_does_not_allow_another(self):
        """The changelog's made-up profile is allowed there, and no other profile is."""
        known, other = b"such as `C:\\Users\\John Smith`\\x\n", b"such as `C:\\Users\\me\\x`\n"
        self.assertEqual(check_repo.file_findings("CHANGELOG.md", known, False), [])
        self.assertEqual(
            check_repo.file_findings("CHANGELOG.md", other, False), ["CHANGELOG.md:1: local path"]
        )

    def test_control_bytes_are_skipped_in_a_file_marked_not_text(self):
        """A -text file (all of libqb) is not checked for control bytes."""
        self.assertEqual(check_repo.file_findings("libqb/x.c", b"a\x01b\n", True), [])
        self.assertEqual(
            check_repo.file_findings("tools/x.py", b"a\x01b\n", False),
            ["tools/x.py:1: control byte 0x01"],
        )


if __name__ == "__main__":
    unittest.main()

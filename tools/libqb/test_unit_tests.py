"""Tests of unit_tests.py that need no toolchain: what each test program is built from."""

import unittest
from pathlib import Path

import unit_tests


class BuildCommandTest(unittest.TestCase):
    """The build command of a test program."""

    def test_names_the_test_the_harness_and_the_libqb_sources(self):
        """The test file, the harness and the libqb sources are compiled, with both include folders."""
        cmd = unit_tests.build_command(
            ["cxx"], "buffer", [Path("libqb/x.cpp")], Path("out/buffer.exe")
        )
        self.assertEqual(cmd[0], "cxx")
        self.assertIn("-Itests/libqb", cmd)
        self.assertIn("-Ilibqb/internal/c/libqb/include", cmd)
        self.assertEqual(
            cmd[cmd.index("-Ilibqb/internal/c/libqb/include") + 1 :],
            [
                "tests/libqb/buffer.cpp",
                "tests/libqb/test.cpp",
                "libqb/x.cpp",
                "-o",
                str(Path("out/buffer.exe")),
            ],
        )

    def test_every_program_and_source_exists(self):
        """Each test program's file and each libqb source it names is in the repository."""
        for name, sources in unit_tests.PROGRAMS.items():
            with self.subTest(name=name):
                self.assertTrue((unit_tests.REPO / unit_tests.TESTS / f"{name}.cpp").is_file())
                for s in sources:
                    self.assertTrue((unit_tests.REPO / s).is_file(), s)


if __name__ == "__main__":
    unittest.main()

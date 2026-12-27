"""Tests of unit_tests.py that need no toolchain: what each test program is built from."""

import os
import tempfile
import unittest
from concurrent.futures import Future
from pathlib import Path
from unittest import mock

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


class WholeTest(unittest.TestCase):
    """The test programs that link the whole libqb."""

    def test_builds_the_basic_program_without_settings(self):
        """The compiler builds the program's .bas to the given executable, ignoring any qb64rust.toml."""
        cmd = unit_tests.whole_build_command(Path("qb.exe"), "network", Path("out/network.exe"))
        self.assertEqual(
            cmd,
            [
                "qb.exe",
                "-x",
                "tests/libqb/whole/network.bas",
                "-o",
                str(Path("out/network.exe")),
                "--no-settings",
            ],
        )

    def test_a_coverage_build_asks_the_compiler_for_it(self):
        """With coverage, the compiler is given --libqb-coverage."""
        cmd = unit_tests.whole_build_command(Path("qb.exe"), "network", Path("o.exe"), True)
        self.assertEqual(cmd[:3], ["qb.exe", "-x", "--libqb-coverage"])

    def test_the_tested_files_exist(self):
        """Each test program names a libqb file that exists; the two network programs share theirs."""
        tested = unit_tests.tested_files()
        for rel in tested:
            self.assertTrue((unit_tests.REPO / "libqb" / rel).is_file(), rel)
        self.assertEqual(tested["internal/c/libqb/src/buffer.cpp"], ["buffer"])
        self.assertEqual(tested["internal/c/libqb/src/network.cpp"], ["network", "network_stub"])

    def test_status_0_without_the_summary_line_fails(self):
        """A whole-libqb program that ends early with status 0, printing no summary, does not pass."""
        self.assertFalse(unit_tests.passed(0, "network: with the sockets\n", whole=True))
        self.assertFalse(unit_tests.passed(0, "print_using: 9 checks, 1 failed\n", whole=True))
        self.assertTrue(unit_tests.passed(0, "x\nprint_using: 169 checks, 0 failed\n", whole=True))
        self.assertFalse(unit_tests.passed(1, "print_using: 169 checks, 0 failed\n", whole=True))

    def test_a_program_libqb_ends_passes_by_its_exit_status(self):
        """A program that tests libqb ending it passes with that exit status and no summary line, and only so."""
        self.assertTrue(unit_tests.passed(37, "", whole=True, ends=37))
        self.assertFalse(unit_tests.passed(0, "x: 1 checks, 0 failed\n", whole=True, ends=37))
        self.assertFalse(unit_tests.passed(1, "", whole=True, ends=37))
        for name in unit_tests.EXIT_STATUS:
            self.assertIn(name, unit_tests.WHOLE_PROGRAMS)

    def test_a_single_file_test_needs_only_status_0(self):
        """QB64pe's harness prints no summary line of ours, so status 0 is enough for it."""
        self.assertTrue(unit_tests.passed(0, "==== Result: PASS ====\n", whole=False))

    def test_runs_on_a_hidden_desktop_on_windows(self):
        """On Windows a whole-libqb program runs through press_any_key.py on a hidden desktop, with no keys."""
        cmd = unit_tests.run_command(Path("out/t.exe"), hidden=True)
        if os.name == "nt":
            self.assertEqual(cmd[1], str(unit_tests.REPO / unit_tests.PRESS_ANY_KEY))
            self.assertEqual(cmd[2:4], ["--hidden-desktop", "--no-keys"])
        self.assertEqual(cmd[-1], str(Path("out/t.exe").resolve()))
        self.assertEqual(unit_tests.run_command(Path("out/t.exe"), hidden=False), [cmd[-1]])

    def test_mesa_stands_beside_the_program_before_it_starts(self):
        """With QB64RUST_OPENGL_DIR set (the suites VM), Mesa's DLLs are beside the test program when it starts, as
        the test runner puts them beside its programs; a window test fails without them there."""
        with tempfile.TemporaryDirectory() as tmp:
            mesa, out = Path(tmp) / "mesa", Path(tmp) / "out"
            mesa.mkdir()
            out.mkdir()
            for dll in ("opengl32.dll", "libgallium_wgl.dll"):
                (mesa / dll).write_bytes(dll.encode())
            exe = out / "t.exe"
            seen = []

            class Proc:
                """A program that ends at once, passing."""

                returncode = 0

                def communicate(self, timeout=None):
                    """Its output: the summary line of a whole-libqb program."""
                    del timeout
                    return "t: 1 checks, 0 failed\n", None

            def start(*args, **kwargs):
                """Notes which of Mesa's DLLs stand beside the program as it starts."""
                del args, kwargs
                seen.extend(sorted(p.name for p in out.glob("*.dll")))
                return Proc()

            built = Future()
            built.set_result(None)
            with (
                mock.patch.dict(os.environ, {"QB64RUST_OPENGL_DIR": str(mesa)}),
                mock.patch.object(unit_tests.subprocess, "Popen", side_effect=start),
                mock.patch("builtins.print"),
            ):
                self.assertTrue(unit_tests.run_built("t", built, exe, out, whole=True))
            self.assertEqual(seen, ["libgallium_wgl.dll", "opengl32.dll"])

    def test_a_program_that_does_not_build_fails_and_is_not_run(self):
        """A build that fails gives its output, and the program is not started."""
        failed = mock.Mock(returncode=1, stdout="out", stderr="err")
        with mock.patch.object(unit_tests.subprocess, "run", return_value=failed):
            problem = unit_tests.build_program(["build"], 60)
        self.assertEqual(problem, "does not build\nouterr")
        built = Future()
        built.set_result(problem)
        with (
            mock.patch.object(unit_tests.subprocess, "Popen") as start,
            mock.patch("builtins.print") as said,
        ):
            self.assertFalse(unit_tests.run_built("t", built, Path("t"), Path("."), whole=True))
        start.assert_not_called()
        said.assert_called_once_with("t: does not build\nouterr")

    def test_the_list_and_the_folder_agree(self):
        """Every .bas in tests/libqb/whole/ is run, and every program run has its .bas."""
        folder = unit_tests.REPO / unit_tests.WHOLE
        on_disk = sorted(p.stem for p in folder.glob("*.bas"))
        self.assertEqual(sorted(unit_tests.WHOLE_PROGRAMS), on_disk)

    def test_each_program_declares_a_header_that_exists(self):
        """Each program's DECLARE LIBRARY names a header beside it; one that passes by its exit status may have none."""
        folder = unit_tests.REPO / unit_tests.WHOLE
        for name in unit_tests.WHOLE_PROGRAMS:
            with self.subTest(name=name):
                text = (folder / f"{name}.bas").read_text()
                if name in unit_tests.EXIT_STATUS and "DECLARE LIBRARY" not in text:
                    continue
                header = text.split('DECLARE LIBRARY "', 1)[1].split('"', 1)[0]
                self.assertTrue((folder / f"{header}.h").is_file(), header)


if __name__ == "__main__":
    unittest.main()

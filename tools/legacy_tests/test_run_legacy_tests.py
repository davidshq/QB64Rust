#!/usr/bin/env python3
"""Tests of run_legacy_tests.py: the rules that decide what "pass" means and what gets recorded.

Run:  python -m unittest discover -s tools/legacy_tests -p "test_*.py"

The runner judges tier 2 and records every expected output (studies/archive/29 section 5), so its comparison
and recording rules are pinned here. Two kinds of test:
  * the pure functions (normalisation, the new compiler's rejection rule, .normalize files, exit
    codes as Git Bash reports them and as press_any_key.py passes them on, the --list and
    known-failures files, what a copy of the clone leaves out);
  * corpus_test with the compiler and the program replaced by a stand-in for run_proc, so every
    outcome of one corpus program is reached without a compiler, a clone or a C++ build (and
    addprefix_test likewise, with a scratch clone).
Not covered here: the locks and the private copies of qb64pe (they need the clone; the full runs
cover them), and the compile, qbasic, format and verification suites' own functions.
"""

from __future__ import annotations

import hashlib
import io
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

import mask
import mesa_dlls
import run_legacy_tests as rlt

# The tests are written for Windows' rules: those of Linux pass platform="linux" (or --platform linux) themselves.
# Without a platform the runner judges by the host's, so on a Linux host (the CI's linux job) every other test would
# meet the Linux sidecars and known lists; the host is Windows here on every machine.
_host = mock.patch.object(rlt, "HOST_PLATFORM", "windows")


def setUpModule():
    """Prepare what the tests of this module share."""
    _host.start()


def tearDownModule():
    """Remove what setUpModule made."""
    _host.stop()


class Normalisation(unittest.TestCase):
    """Tests of normalisation."""

    def test_output_treats_crlf_as_lf_and_drops_trailing_line_ends(self):
        """Output treats crlf as lf and drops trailing line ends."""
        self.assertEqual(rlt.norm_output(b"a\r\nb\r\n\r\n"), b"a\nb")
        self.assertEqual(rlt.norm_output(b"a\nb"), b"a\nb")
        # A blank line inside the output stays.
        self.assertEqual(rlt.norm_output(b"a\r\n\r\nb\n"), b"a\n\nb")

    def test_output_keeps_a_bare_cr(self):
        """Output keeps a bare cr."""
        self.assertNotEqual(rlt.norm_output(b"a\rb\n"), rlt.norm_output(b"a\nb\n"))
        self.assertEqual(rlt.norm_output(b"a\rb\n"), b"a\rb")

    def test_output_keeps_leading_and_inner_blanks(self):
        """Output keeps leading and inner blanks."""
        self.assertEqual(rlt.norm_output(b" 1 \r\n"), b" 1 ")

    def test_text_ignores_every_cr(self):
        """Text ignores every cr."""
        self.assertEqual(rlt.norm_text(b"x\r\ny\r\n\n"), ["x", "y"])
        self.assertEqual(rlt.norm_text(b"x\ny"), ["x", "y"])

    def test_old_compiler_by_name(self):
        """Old compiler by name."""
        self.assertTrue(rlt.is_old_compiler(Path("somewhere") / "QB64PE.exe"))
        self.assertTrue(rlt.is_old_compiler(Path("qb64pe")))
        self.assertFalse(rlt.is_old_compiler(Path("target") / "release" / "qb64rust.exe"))
        self.assertEqual(rlt.include_root_args(Path("qb64pe.exe")), [])
        self.assertEqual(rlt.include_root_args(Path("qb64rust.exe"))[0], "--include-root")

    def test_the_fixes_off_or_an_edition(self):
        """The new compiler builds with the fixes off, or in the edition --edition names with its fixes on."""
        new, old = Path("qb64rust.exe"), Path("qb64pe.exe")
        self.assertEqual(
            rlt.fixes_args(SimpleNamespace(qb64=new, edition=None)),
            ["--fixes", "off", "--no-settings"],
        )
        self.assertEqual(
            rlt.fixes_args(SimpleNamespace(qb64=new, edition="next")),
            ["--edition", "next", "--no-settings"],
        )
        self.assertEqual(rlt.fixes_args(SimpleNamespace(qb64=old, edition="next")), [])
        # The runner's other callers make a namespace with no edition.
        self.assertEqual(rlt.fixes_args(SimpleNamespace(qb64=new))[:2], ["--fixes", "off"])


class Rejection(unittest.TestCase):
    """new_compiler_rejection: "" when a failed compile counts as rejecting the program."""

    def test_a_real_error_is_a_rejection(self):
        """A real error is a rejection."""
        self.assertEqual(rlt.new_compiler_rejection(1, b"p.bas:1:1: error: x\r\n1 error\r\n"), "")
        self.assertEqual(rlt.new_compiler_rejection(1, b"3 errors (2 not supported yet)\n"), "")

    def test_only_marked_errors_are_no_rejection(self):
        """Only marked errors are no rejection."""
        why = rlt.new_compiler_rejection(1, b"2 errors (2 not supported yet)\n")
        self.assertIn("not supported yet", why)
        self.assertNotEqual(rlt.new_compiler_rejection(1, b"1 error (1 not supported yet)"), "")

    def test_an_internal_error_is_no_rejection(self):
        """An internal error is no rejection."""
        self.assertIn("internal compiler error", rlt.new_compiler_rejection(3, b"1 error\n"))

    def test_a_failed_build_is_no_rejection(self):
        # The C++ compiler's "error:" lines are not the front end's summary.
        """A failed build is no rejection."""
        out = b"qbx.cpp:5:1: error: expected ';'\nC++ build failed\n"
        self.assertIn("without an error summary", rlt.new_compiler_rejection(1, out))
        self.assertIn("without an error summary", rlt.new_compiler_rejection(1, b""))

    def test_the_summary_is_the_last_line(self):
        """The summary is the last line."""
        self.assertNotEqual(rlt.new_compiler_rejection(1, b"1 error\nsomething after\n"), "")
        self.assertEqual(rlt.new_compiler_rejection(1, b"1 error\n\n  \n"), "")


class RejectionLine(unittest.TestCase):
    """recorded_line and earliest_error_line: the two lines a rejection is pinned by (OpenSpec change
    pin-rejection-line)."""

    def test_the_recorded_line_is_the_first(self):
        """The recorded line is the first."""
        txt = b"\r\nToo many variables\r\nCaused by (or after):LINE INPUT # 1 , A\r\nLINE 4:LINE INPUT #1, a\r\nexit=1\r\n"
        self.assertEqual(rlt.recorded_line(txt), 4)
        self.assertEqual(rlt.recorded_line(b"x\nLINE 6:\nLINE 9:\nexit=1\n"), 6)

    def test_no_recorded_line(self):
        """No recorded line."""
        self.assertIsNone(rlt.recorded_line(b"\nC++ compilation failed\nexit=1\n"))
        self.assertIsNone(rlt.recorded_line(b""))
        # QB64pe's line 0, when it knows no line (v37_x13, v16_m6_missing_end).
        self.assertIsNone(
            rlt.recorded_line(
                b"\n$IF without $END IF\nCaused by (or after):[INFORMATION UNAVAILABLE]\nLINE 0:\nexit=1\n"
            )
        )

    def test_an_error_in_an_included_file_gives_no_line(self):
        """An error in an included file gives no line."""
        inc = b"File a.bi not found in line 2 of <verification>\\v16_inc/x2.bi included\nCaused by (or after):\nLINE 5:\n"
        self.assertIsNone(rlt.recorded_line(inc))
        auto = b"IF without END IF in line 3 of internal\\support\\vwatch\\vwatch_stub.bm auto-included\nLINE 3:SUB\n"
        self.assertIsNone(rlt.recorded_line(auto))

    def test_the_earliest_error_whatever_the_order(self):
        """The earliest error whatever the order."""
        out = b"p.bas:7:1: error: x\r\np.bas:3:5: error: y\r\n2 errors\r\n"
        self.assertEqual(rlt.earliest_error_line(out, "p.bas"), 3)

    def test_a_marked_error_is_skipped(self):
        """A marked error is skipped."""
        out = b"p.bas:2:1: error: not supported yet: statement `FOR`\np.bas:5:1: error: x\n2 errors (1 not supported yet)\n"
        self.assertEqual(rlt.earliest_error_line(out, "p.bas"), 5)

    def test_an_error_of_another_file_is_left_out(self):
        """An error of another file is left out."""
        out = b"v16_inc/x.bi:1:1: error: x\nv16_inc\\y.bi:1:1: error: y\n2 errors\n"
        self.assertIsNone(rlt.earliest_error_line(out, "v16_p.bas"))
        self.assertEqual(
            rlt.earliest_error_line(out + b"./v16_p.bas:9:1: error: z\n", "v16_p.bas"), 9
        )

    def test_no_error_line(self):
        """No error line."""
        self.assertIsNone(rlt.earliest_error_line(b"1 error\n", "p.bas"))
        self.assertIsNone(rlt.earliest_error_line(b"", "p.bas"))


class NormalizeFiles(unittest.TestCase):
    """Tests of normalize files."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)

    def rules(self, text: str):
        """The rules of a .normalize file of the given text."""
        path = self.dir / "p.normalize"
        path.write_text(text, encoding="latin-1")
        return rlt.load_normalize(path)

    def test_no_file_no_rules(self):
        """No file no rules."""
        self.assertEqual(rlt.load_normalize(self.dir / "none.normalize"), [])
        self.assertEqual(rlt.apply_normalize(b"a\r\n", []), b"a\r\n")

    def test_rules_apply_in_order_to_each_line(self):
        """Rules apply in order to each line."""
        rules = self.rules("# a comment\n\n\\d+ ms\t<time>\n<time>\tT\n")
        self.assertEqual(len(rules), 2)
        self.assertEqual(rlt.apply_normalize(b"took 12 ms\nand 7 ms\n", rules), b"took T\nand T\n")

    def test_the_line_end_stays_outside_the_rule(self):
        """The line end stays outside the rule."""
        rules = self.rules("x$\tend\n")
        self.assertEqual(rlt.apply_normalize(b"ax\r\nbx\n", rules), b"aend\r\nbend\n")

    def test_a_line_without_a_tab_is_an_error(self):
        """A line without a tab is an error."""
        with self.assertRaises(ValueError):
            self.rules("no tab here\n")


class ProgramEnv(unittest.TestCase):
    """What sound device a program meets on Linux (TODO.md row 8, DECISIONS.md 2026-11-04)."""

    WSL = {"PULSE_SERVER": "unix:/mnt/wslg/PulseServer", "XDG_RUNTIME_DIR": "/run/user/1000"}  # noqa: RUF012

    def test_on_linux_no_pulseaudio_server_is_reachable(self):
        """On linux no pulseaudio server is reachable."""
        with mock.patch.dict(os.environ, self.WSL):
            env = rlt.program_env(linux=True)
        self.assertNotIn("PULSE_SERVER", env)
        runtime = Path(env["XDG_RUNTIME_DIR"])
        self.assertNotEqual(str(runtime), self.WSL["XDG_RUNTIME_DIR"])
        self.assertTrue(runtime.is_dir())
        self.assertEqual(list(runtime.iterdir()), [])
        self.assertEqual(env["ALSA_CONFIG_PATH"], str(rlt.ALSA_NULL))

    def test_every_program_gets_the_same_folder_of_the_run(self):
        """Every program gets the same folder of the run."""
        self.assertEqual(
            rlt.program_env(linux=True)["XDG_RUNTIME_DIR"],
            rlt.program_env(linux=True)["XDG_RUNTIME_DIR"],
        )

    def test_on_windows_the_environment_is_left_as_it_is(self):
        """On windows the environment is left as it is."""
        with mock.patch.dict(os.environ, self.WSL):
            env = rlt.program_env(linux=False)
        self.assertEqual(env["PULSE_SERVER"], self.WSL["PULSE_SERVER"])
        self.assertEqual(env["XDG_RUNTIME_DIR"], self.WSL["XDG_RUNTIME_DIR"])


class ExitCodes(unittest.TestCase):
    """Tests of exit codes."""

    def test_as_git_bash_reports_them(self):
        """As git bash reports them."""
        self.assertEqual(rlt.bash_exit_code(0), 0)
        self.assertEqual(rlt.bash_exit_code(1), 1)
        self.assertEqual(rlt.bash_exit_code(256 + 7), 7)
        self.assertEqual(rlt.bash_exit_code(0xC0000005), 139)
        self.assertEqual(rlt.bash_exit_code(0xC000001D), 132)
        self.assertEqual(rlt.bash_exit_code(0xC000013A), 130)
        self.assertEqual(rlt.bash_exit_code(0xC0000094), 127)
        # Python may hand a Windows status over as a negative number.
        self.assertEqual(rlt.bash_exit_code(0xC0000005 - (1 << 32)), 139)

    def test_a_recorded_code_on_linux_is_its_low_8_bits(self):
        # END -1 ends with 4294967295 on Windows, 255 on Linux (m7-linux task 5.4, slice\s111_end_code).
        """A recorded code on linux is its low 8 bits."""
        self.assertEqual(rlt.exit_code_on("windows", 4294967295), 4294967295)
        self.assertEqual(rlt.exit_code_on("linux", 4294967295), 255)
        self.assertEqual(rlt.exit_code_on("linux", 3), 3)
        self.assertEqual(rlt.exit_code_on("linux", 256 + 7), 7)

    @unittest.skipUnless(os.name == "nt", "press_any_key.py runs on Windows only")
    def test_press_any_key_passes_on_every_32_bit_code(self):
        # A child process ends as the helper does, with sys.exit(exit_status(code)); a code from 2**31
        # up came out as 4294967295 before (sys.exit takes a 32-bit C long on Windows).
        """Press any key passes on every 32 bit code."""
        here = str(Path(__file__).resolve().parent)
        for code in (0, 3, 2**31 - 1, 2**31, 4294967294, 4294967295):
            script = (
                f"import sys; sys.path.insert(0, {here!r}); "
                f"from press_any_key import exit_status; sys.exit(exit_status({code}))"
            )
            p = subprocess.run([sys.executable, "-c", script], check=False, capture_output=True)
            self.assertEqual(p.returncode, code, p.stderr)

    @unittest.skipUnless(os.name == "nt", "press_any_key.py runs on Windows only")
    def test_press_any_key_on_a_hidden_desktop_passes_stdin_stdout_and_the_exit_code(self):
        # As the runner starts it: a console of its own, output to a file. cmd.exe reads its
        # commands from the stdin file and writes to the helper's stdout.
        """Press any key on a hidden desktop passes stdin stdout and the exit code."""
        with tempfile.TemporaryDirectory() as tmp:
            commands, out = Path(tmp, "in.txt"), Path(tmp, "out.txt")
            commands.write_bytes(b"echo from-the-hidden-desktop\r\nexit 7\r\n")
            helper = Path(__file__).with_name("press_any_key.py")
            cmd = os.path.join(os.environ.get("SystemRoot", r"C:\Windows"), "System32", "cmd.exe")
            with open(out, "wb") as f:
                p = subprocess.run(
                    [sys.executable, str(helper), "--hidden-desktop", cmd, str(commands)],
                    stdout=f,
                    stderr=subprocess.STDOUT,
                    stdin=subprocess.DEVNULL,
                    creationflags=subprocess.CREATE_NO_WINDOW,
                    timeout=60,
                    check=False,
                )
            self.assertEqual(p.returncode, 7, out.read_bytes())
            self.assertIn(b"from-the-hidden-desktop", out.read_bytes())


class Recording(unittest.TestCase):
    """Tests of recording."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)

    def test_git_sees_text(self):
        """Git sees text."""
        self.assertTrue(rlt.git_sees_text(b"plain\r\ntext\n"))
        self.assertFalse(rlt.git_sees_text(b"a\0b"))
        self.assertFalse(rlt.git_sees_text(b"bare\rcr"))

    def test_write_recorded_leaves_a_line_end_difference_alone(self):
        """Write recorded leaves a line end difference alone."""
        path = self.dir / "v.out.txt"
        self.assertEqual(rlt.write_recorded(path, b"a\r\nexit=0\n"), "recorded new v.out.txt")
        path.write_bytes(b"a\nexit=0\n")  # as git checks it out
        self.assertEqual(rlt.write_recorded(path, b"a\r\nexit=0\n"), "")
        self.assertEqual(path.read_bytes(), b"a\nexit=0\n")
        self.assertEqual(rlt.write_recorded(path, b"b\r\nexit=0\n"), "warning: v.out.txt changed")
        self.assertEqual(path.read_bytes(), b"b\r\nexit=0\n")

    def test_write_recorded_compares_binary_byte_for_byte(self):
        """Write recorded compares binary byte for byte."""
        path = self.dir / "v.out.txt"
        path.write_bytes(b"\0a\n")
        self.assertEqual(rlt.write_recorded(path, b"\0a\r\n"), "warning: v.out.txt changed")

    def test_write_expected_replaces_the_other_kind(self):
        """Write expected replaces the other kind."""
        out, err = self.dir / "p.output", self.dir / "p.err"
        self.assertEqual(rlt.write_expected(out, b"1\n", err), "recorded new p.output")
        self.assertEqual(rlt.write_expected(out, b"1\n", err), "")
        self.assertEqual(rlt.write_expected(out, b"2\n", err), "warning: p.output changed")
        self.assertEqual(
            rlt.write_expected(err, b"bad\n", out), "warning: p.output replaced by p.err"
        )
        self.assertFalse(out.exists())
        self.assertEqual(err.read_bytes(), b"bad\n")


class DivergenceRows(unittest.TestCase):
    """Tests of divergence rows."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)

    def test_allowed_rows(self):
        """Allowed rows."""
        self.assertEqual(rlt.allowed_rows(self.dir / "none.divergences"), set())
        path = self.dir / "p.divergences"
        path.write_text("# why\n\nD-004\n  D-019 # a member block\n", encoding="latin-1")
        self.assertEqual(rlt.allowed_rows(path), {"D-004", "D-019"})

    def test_unexpected_rows_in_the_order_taken(self):
        """Unexpected rows in the order taken."""
        trace = self.dir / "t.txt"
        self.assertEqual(rlt.unexpected_rows(trace, set()), [])
        trace.write_bytes(b"D-022\r\nD-004\n\n")
        self.assertEqual(rlt.unexpected_rows(trace, set()), ["D-022", "D-004"])
        self.assertEqual(rlt.unexpected_rows(trace, {"D-022"}), ["D-004"])

    def test_d012_is_never_asked_of_a_sidecar(self):
        # testing/golden-corpus "The exit code of D-012" (basic-unit-tests, design D2).
        """D012 is never asked of a sidecar."""
        trace = self.dir / "t.txt"
        trace.write_bytes(b"D-004\nD-012\n")
        self.assertEqual(rlt.unexpected_rows(trace, set()), ["D-004"])

    def test_the_wanted_exit_code_with_d012(self):
        """The wanted exit code with d012."""
        trace = self.dir / "t.txt"
        self.assertEqual(rlt.wanted_exit_code(0, trace), 0)
        trace.write_bytes(b"D-004\n")
        self.assertEqual(rlt.wanted_exit_code(0, trace), 0)
        trace.write_bytes(b"D-004\r\nD-012\r\n")
        self.assertEqual(rlt.wanted_exit_code(0, trace), 1)
        # Only a wanted 0 changes: an .exitcode's own code stands.
        self.assertEqual(rlt.wanted_exit_code(3, trace), 3)

    def test_the_wanted_verification_text_with_d012(self):
        """The wanted verification text with d012."""
        trace = self.dir / "t.txt"
        recorded = b"Runtime error: Line: 3 (in main module)\nIllegal function call\nexit=0\n"
        self.assertEqual(rlt.wanted_verification_text(recorded, trace), recorded)
        trace.write_bytes(b"D-012\n")
        self.assertEqual(
            rlt.wanted_verification_text(recorded, trace),
            b"Runtime error: Line: 3 (in main module)\nIllegal function call\nexit=1\n",
        )
        self.assertEqual(rlt.wanted_verification_text(b"exit=0\r\n", trace), b"exit=1\r\n")
        # After output with no line end, the code is on the output's last line.
        self.assertEqual(
            rlt.wanted_verification_text(b"DIM a(big):exit=0\n", trace), b"DIM a(big):exit=1\n"
        )
        # Only the end, and only an exit=0.
        for other in (
            b"exit=0\nexit=139\n",
            b"(timed out after 60 s)\nexit=124\n",
            b"no exit line\n",
        ):
            self.assertEqual(rlt.wanted_verification_text(other, trace), other)

    def test_a_compile_suite_sidecar_is_outside_the_copied_folder(self):
        """A compile suite sidecar is outside the copied folder."""
        path = rlt.compile_sidecar("arrays", "p")
        self.assertEqual(
            path.parts[-5:], ("tests", "upstream", "divergences", "arrays", "p.divergences")
        )

    def test_set_trace_clears_the_file(self):
        """Set trace clears the file."""
        trace = self.dir / "t.txt"
        trace.write_bytes(b"D-004\n")
        env: dict[str, str] = {}
        rlt.set_trace(env, trace)
        self.assertFalse(trace.exists())
        self.assertEqual(env[rlt.TRACE_ENV], str(trace))


class Lists(unittest.TestCase):
    """Tests of lists."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)

    def test_load_list(self):
        """Load list."""
        (self.dir / "g").mkdir()
        (self.dir / "g" / "one.bas").write_bytes(b"")
        (self.dir / "g" / "two.bas").write_bytes(b"")
        lst = self.dir / "pass.list"
        lst.write_text("# header\n\ng/one  # why\n  g/two\n", encoding="utf-8")
        want = {(self.dir / "g" / n).resolve() for n in ("one.bas", "two.bas")}
        self.assertEqual(rlt.load_list(lst, self.dir), want)

    def test_load_list_names_a_missing_program(self):
        """Load list names a missing program."""
        lst = self.dir / "pass.list"
        lst.write_text("g/none\n", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "line 1: no program g/none.bas"):
            rlt.load_list(lst, self.dir)

    def test_known_failures(self):
        """Known failures."""
        path = self.dir / "known_failures.txt"
        self.assertEqual(rlt.load_known_failures(path), {})
        path.write_text("# c\ncorpus:g/p   hangs  # note\ncompile:a/b\n", encoding="utf-8")
        self.assertEqual(rlt.load_known_failures(path), {"corpus:g/p": "hangs", "compile:a/b": ""})

    def test_what_a_copy_of_the_clone_leaves_out(self):
        """What a copy of the clone leaves out."""
        self.assertTrue(rlt.written_by_builds(("libqb", "src"), "qbs.o"))
        self.assertTrue(rlt.written_by_builds((), "qbx2.cpp"))
        self.assertTrue(rlt.written_by_builds(("parts", "core", "temp"), "gl.h"))
        self.assertFalse(rlt.written_by_builds((), "qbx.cpp"))
        self.assertFalse(rlt.written_by_builds((), "libqb.cpp"))
        self.assertFalse(rlt.written_by_builds(("c_compiler", "lib"), "libm.a"))


class RunAgainAlone(unittest.TestCase):
    """timing_sensitive and run_again_alone (test-parallel-runs, design D3): a program that failed
    beside other builds runs once more alone, and only a timing-sensitive one that then passes
    leaves the run passing."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)

    def program(self, name: str, source: str, screen: bool = False) -> Path:
        """Writes a program, with an empty .screen sidecar when `screen`; returns its path."""
        bas = self.dir / f"{name}.bas"
        bas.write_text(source, encoding="latin-1")
        if screen:
            bas.with_suffix(".screen").write_bytes(b"")
        return bas

    def test_timing_sensitive(self):
        """Timing sensitive."""
        self.assertTrue(rlt.timing_sensitive(self.program("a", "SOUND 440, 2\n")))
        self.assertTrue(rlt.timing_sensitive(self.program("b", "x = _MOUSEX\n")))
        self.assertTrue(rlt.timing_sensitive(self.program("c", "on key(1) gosub h\n")))
        self.assertTrue(rlt.timing_sensitive(self.program("d", "t! = TIMER\n")))
        self.assertTrue(rlt.timing_sensitive(self.program("e", "PRINT 1\n", screen=True)))
        self.assertFalse(rlt.timing_sensitive(self.program("f", "PRINT SOUNDS%\nDISPLAY = 1\n")))
        self.assertFalse(rlt.timing_sensitive(self.dir / "missing.bas"))

    def outcomes(self, tests, first, second, old_compiler=False):
        """Runs `run_again_alone` with the first results, giving each failed test its result from
        `second`. Returns the results by test, the tests run again, and the function's result."""
        by_test = {i: [r] for i, r in enumerate(first)}
        again = dict(zip([t for t, r in zip(tests, first) if r.status == "FAIL"], second))
        ran = []

        def run_one(bas):
            ran.append(bas)
            return [again[bas]]

        with mock.patch("builtins.print"):
            result = rlt.run_again_alone(tests, by_test, run_one, old_compiler)
        return by_test, ran, result

    def test_only_failures_run_again(self):
        """Only failures run again."""
        tests = [self.program("p", "PRINT 1\n"), self.program("q", "PRINT 2\n")]
        known = rlt.Result("corpus", "g/q", "output", "KFAIL", "output", "differs")
        by_test, ran, result = self.outcomes(
            tests, [rlt.Result("corpus", "g/p", "output"), known], []
        )
        self.assertEqual(ran, [])
        self.assertEqual(result, ([], []))
        self.assertIs(by_test[1][0], known)

    def test_a_settled_failure_does_not_run_again(self):
        """A settled failure does not run again."""
        tests = [self.program("p", "PRINT 1\n"), self.program("q", "PRINT 2\n")]
        wrong_err = rlt.Result(
            "corpus", "g/p", "error", "FAIL", "error result", "differs from .err"
        )
        layout = rlt.Result("corpus", "g/q", "output", "FAIL", "expected", "no .output")
        line = rlt.Result("verification", "r", "error", "FAIL", "error line", "QB64pe names line 6")
        tests.append(self.program("r", "PRINT 3\n"))
        by_test, ran, result = self.outcomes(tests, [wrong_err, layout, line], [])
        self.assertEqual(ran, [])
        self.assertEqual(result, ([], []))
        self.assertIs(by_test[0][0], wrong_err)
        self.assertIs(by_test[1][0], layout)
        self.assertIs(by_test[2][0], line)

    def test_with_qb64pe_a_settled_failure_runs_again(self):
        """With qb64pe a settled failure runs again."""
        tests = [self.program("p", "PRINT 1\n")]
        before = rlt.Result("corpus", "g/p", "error", "FAIL", "error result", "differs from .err")
        _, ran, _ = self.outcomes(
            tests, [before], [rlt.Result("corpus", "g/p", "error")], old_compiler=True
        )
        self.assertEqual(ran, tests)

    def test_a_timing_sensitive_pass_alone_does_not_fail_the_run(self):
        """A timing sensitive pass alone does not fail the run."""
        tests = [self.program("s", "BEEP\n")]
        before = rlt.Result("corpus", "g/s", "output", "FAIL", "output", "differs")
        after = rlt.Result("corpus", "g/s", "output")
        by_test, ran, result = self.outcomes(tests, [before], [after])
        self.assertEqual(ran, tests)
        self.assertEqual(result, ([], ["corpus:g/s"]))
        self.assertEqual(by_test[0][0].status, "PASS")
        self.assertIn("failed with --jobs (output: differs)", by_test[0][0].detail)
        self.assertIn("timing-sensitive", by_test[0][0].detail)

    def test_another_pass_alone_fails_the_run(self):
        """Another pass alone fails the run."""
        tests = [self.program("p", "PRINT 1\n")]
        before = rlt.Result("corpus", "g/p", "output", "FAIL", "build", "make")
        _, _, result = self.outcomes(tests, [before], [rlt.Result("corpus", "g/p", "output")])
        self.assertEqual(result, (["corpus:g/p"], []))

    def test_with_qb64pe_every_pass_alone_fails_the_run(self):
        """With qb64pe every pass alone fails the run."""
        tests = [self.program("s", "BEEP\n")]
        before = rlt.Result("corpus", "g/s", "output", "FAIL", "output", "differs")
        by_test, _, result = self.outcomes(
            tests, [before], [rlt.Result("corpus", "g/s", "output")], old_compiler=True
        )
        self.assertEqual(result, (["corpus:g/s"], []))
        self.assertIn("passed alone in the clone", by_test[0][0].detail)

    def test_a_failure_alone_keeps_both_outcomes(self):
        """A failure alone keeps both outcomes."""
        tests = [self.program("s", "BEEP\n")]
        before = rlt.Result("corpus", "g/s", "output", "FAIL", "output", "differs")
        after = rlt.Result("corpus", "g/s", "output", "FAIL", "run", "timed out")
        by_test, _, result = self.outcomes(tests, [before], [after])
        self.assertEqual(result, ([], []))
        self.assertEqual(by_test[0][0].status, "FAIL")
        self.assertEqual(by_test[0][0].detail, "timed out (alone; with --jobs: output: differs)")


class Rejudge(unittest.TestCase):
    """rejudge (--rejudge, OpenSpec change check-rejudge, design D1): stored results judged again under the known
    lists as they are now, without a run."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)
        self.root = (base / "verification").resolve()
        self.root.mkdir()
        for name in ("a", "b", "c"):
            (self.root / f"{name}.bas").write_bytes(b"PRINT 1\n")
            (self.root / f"{name}.out.txt").write_bytes(b"1\n")
            os.utime(self.root / f"{name}.bas", (time.time() - 120, time.time() - 120))
            os.utime(self.root / f"{name}.out.txt", (time.time() - 120, time.time() - 120))
        self.compiler = base / "qb64rust.exe"
        self.compiler.write_bytes(b"compiler build 1")

    def data(self, statuses: dict, **run) -> dict:
        """A results file of a verification run with the given statuses and run fields."""
        record = {
            "version": rlt.RUN_RECORD_VERSION,
            "suite": "verification",
            "selection": {},
            "roots": {"verification": rlt.repo_relative(self.root)},
            "record": False,
            "no_fold": False,
            "compiler_sha256": rlt.file_sha256(self.compiler),
            "runner_sha256": rlt.file_sha256(Path(rlt.__file__).resolve()),
            "started": time.time() - 60,
        }
        record.update(run)
        results = [
            {
                "suite": "verification",
                "test": n,
                "kind": "output",
                "status": s,
                "stage": "result",
                "detail": d,
            }
            for n, (s, d) in statuses.items()
        ]
        return {"run": record, "results": results, "summary": {}}

    def judge(self, data: dict, known: dict, platform: str = "windows") -> list[str]:
        """The problems `rejudge` finds in the data under the known list."""
        return rlt.rejudge("verification", self.root, data, self.compiler, known, platform)

    def test_a_failure_made_known(self):
        """A failure made known."""
        data = self.data({"a": ("PASS", ""), "b": ("FAIL", "differs")})
        self.assertEqual(self.judge(data, {"verification:b": "varies: 8 TB"}), [])
        b = data["results"][1]
        self.assertEqual((b["status"], b["detail"]), ("KFAIL", "differs (known: varies: 8 TB)"))
        self.assertEqual(data["summary"], {"verification": {"PASS": 1, "FAIL": 0, "KFAIL": 1}})

    def test_a_known_failure_taken_off_the_lists(self):
        """A known failure taken off the lists."""
        data = self.data({"a": ("KFAIL", "differs (known: D-004)"), "b": ("PASS", "")})
        self.assertEqual(self.judge(data, {}), [])
        a = data["results"][0]
        self.assertEqual((a["status"], a["detail"]), ("FAIL", "differs"))
        self.assertEqual(data["summary"]["verification"]["FAIL"], 1)

    def test_a_reason_changed_is_the_new_one(self):
        """A reason changed is the new one."""
        data = self.data({"a": ("KFAIL", "differs (known: old)")})
        self.judge(data, {"verification:a": "new"})
        self.assertEqual(data["results"][0]["detail"], "differs (known: new)")

    def test_a_changed_program_refuses(self):
        """A changed program refuses."""
        data = self.data({"a": ("PASS", ""), "b": ("FAIL", "differs")})
        os.utime(self.root / "b.out.txt")
        problems = self.judge(data, {"verification:b": "varies"})
        self.assertEqual(problems, ["verification:b: changed after the run started: b.out.txt"])
        self.assertEqual(data["results"][1]["status"], "FAIL", "refused: nothing rewritten")

    def test_another_build_or_runner_refuses(self):
        """Another build or runner refuses."""
        self.assertIn(
            "the results are from another build of the compiler",
            self.judge(self.data({"a": ("PASS", "")}, compiler_sha256="0"), {}),
        )
        self.assertIn(
            "the runner has changed since the run",
            self.judge(self.data({"a": ("PASS", "")}, runner_sha256="0"), {}),
        )
        self.assertIn(
            "the run was judged for windows, not linux",
            self.judge(self.data({"a": ("PASS", "")}), {}, "linux"),
        )

    def test_skips_follow_the_lists(self):
        """Skips follow the lists."""
        data = self.data({"a": ("FAIL", "x"), "b": ("SKIP", "windows: cmd")}, platform="linux")
        self.assertEqual(
            self.judge(
                data,
                {"verification:a": "windows: PowerShell", "verification:b": "windows: cmd"},
                "linux",
            ),
            [],
        )
        self.assertEqual(data["results"][0]["status"], "SKIP")
        # A program skipped by the run and no longer on the lists was never run: a run is needed.
        data = self.data({"b": ("SKIP", "windows: cmd")}, platform="linux")
        self.assertEqual(
            self.judge(data, {}, "linux"), ["verification:b: no longer skipped, and never run"]
        )

    def test_a_program_a_windows_host_skipped_stays_skipped(self):
        """A program a windows host skipped stays skipped."""
        real = rlt.host_skip
        on_host = mock.patch.object(
            rlt, "host_skip", lambda suite, bas: real(suite, bas, env={}, windows=True)
        )
        for mark, why in (
            ("network: it opens connections\n", rlt.NETWORK_SKIP),
            ("clipboard: it writes it\n", rlt.CLIPBOARD_SKIP),
        ):
            sidecar = self.root / "a.external"
            sidecar.write_text(mark, encoding="utf-8")
            os.utime(sidecar, (time.time() - 120, time.time() - 120))
            with self.subTest(mark), on_host:
                data = self.data({"a": ("SKIP", why), "b": ("PASS", "")})
                self.assertEqual(self.judge(data, {}), [])
                self.assertEqual(data["results"][0]["status"], "SKIP")
                self.assertEqual(
                    data["summary"], {"verification": {"PASS": 1, "FAIL": 0, "KFAIL": 0, "SKIP": 1}}
                )
                # Another SKIP of the same program, the other host skip, or this one after its sidecar is gone,
                # still needs a run.
                data = self.data({"a": ("SKIP", "windows: cmd")})
                self.assertEqual(
                    self.judge(data, {}), ["verification:a: no longer skipped, and never run"]
                )
                other = rlt.CLIPBOARD_SKIP if why == rlt.NETWORK_SKIP else rlt.NETWORK_SKIP
                data = self.data({"a": ("SKIP", other)})
                self.assertEqual(
                    self.judge(data, {}), ["verification:a: no longer skipped, and never run"]
                )
                sidecar.unlink()
                data = self.data({"a": ("SKIP", why)})
                self.assertEqual(
                    self.judge(data, {}), ["verification:a: no longer skipped, and never run"]
                )

    def test_a_removed_program_refuses(self):
        """A removed program refuses."""
        data = self.data({"a": ("PASS", ""), "gone": ("PASS", "")})
        self.assertEqual(self.judge(data, {}), ["verification:gone: no longer a program"])

    def test_the_lists_read_are_named(self):
        """The lists read are named."""
        args = SimpleNamespace(
            known_failures=Path("k.txt"), corpus_root=Path("corpus"), platform="linux"
        )
        _, files = rlt.known_lists(args, verification=True)
        self.assertEqual(
            [f.name for f in files],
            ["k.txt", "known.list", "known.linux.list", "known.linux.list", "known.linux.list"],
        )

    def test_check_list_and_counts_read_a_rejudged_run(self):
        """Check list and counts read a rejudged run."""
        data = self.data({"a": ("PASS", ""), "b": ("FAIL", "differs")}, started=time.time() - 60)
        self.judge(data, {"verification:b": "varies"})
        data["run"]["rejudged"] = {"at": time.time(), "lists": {}}
        problems, failures, passed = rlt.check_list(
            "verification", {self.root / "a.bas"}, self.root, data, self.compiler
        )
        self.assertEqual((problems, failures, passed), ([], [], 1))


class CheckList(unittest.TestCase):
    """check_list (--check-list, studies/archive/31 item 3): a pass list judged from a full run's results."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)
        self.root = base / "corpus"
        (self.root / "g").mkdir(parents=True)
        self.programs = {}
        for name in ("a", "b"):
            bas = self.root / "g" / f"{name}.bas"
            bas.write_bytes(b"PRINT 1\n")
            bas.with_suffix(".output").write_bytes(b"1\n")
            self.programs[name] = bas.resolve()
        self.compiler = base / "qb64rust.exe"
        self.compiler.write_bytes(b"compiler build 1")

    def data(self, statuses: dict, **run) -> dict:
        """A results file of a corpus run with the given statuses and run fields."""
        record = {
            "version": rlt.RUN_RECORD_VERSION,
            "suite": "corpus",
            "selection": {},
            "roots": {"corpus": rlt.repo_relative(self.root.resolve())},
            "no_fold": False,
            "cpp_opt": False,
            "record": False,
            "pass_cache": False,
            "compiler_sha256": rlt.file_sha256(self.compiler),
            "runner_sha256": rlt.file_sha256(Path(rlt.__file__).resolve()),
            "started": time.time() + 60,
        }
        record.update(run)
        results = [
            {
                "suite": "corpus",
                "test": f"g/{n}",
                "kind": kind,
                "status": status,
                "stage": "run",
                "detail": detail,
            }
            for n, (status, kind, detail) in statuses.items()
        ]
        return {"run": record, "results": results}

    def check(self, data: dict, names=("a", "b")):
        """What `check_list` finds when the named programs are wanted."""
        wanted = {self.programs[n] for n in names}
        return rlt.check_list("corpus", wanted, self.root.resolve(), data, self.compiler)

    def test_every_listed_program_passed(self):
        """Every listed program passed."""
        data = self.data(
            {
                "a": ("PASS", "output", ""),
                "b": ("PASS", "compile", ""),
                "c": ("FAIL", "output", "x"),
            }
        )
        # A compile-only program passes as the run judged it; a failure off the list does not count.
        self.assertEqual(self.check(data), ([], [], 2))

    def test_a_program_with_no_result_fails(self):
        """A program with no result fails."""
        problems, failures, passed = self.check(self.data({"a": ("PASS", "output", "")}))
        self.assertEqual((problems, passed), ([], 1))
        self.assertEqual(failures, [("corpus:g/b", "no result in the full run")])

    def test_a_failure_and_a_known_failure_fail_the_list(self):
        """A failure and a known failure fail the list."""
        data = self.data(
            {"a": ("FAIL", "output", "differs"), "b": ("KFAIL", "output", "(known: hangs)")}
        )
        _, failures, passed = self.check(data)
        self.assertEqual(passed, 0)
        self.assertEqual(failures[0], ("corpus:g/a", "run: differs"))
        self.assertIn("a pass list needs a pass", failures[1][1])

    def test_a_program_the_pass_cache_served_counts_as_passed(self):
        # A merge's whole suites run with the pass cache (OpenSpec change merge-pass-cache, design D4).
        """A program the pass cache served counts as passed; a failure beside it still fails."""
        data = self.data(
            {"a": ("PASS", "output", rlt.PASSED_BEFORE), "b": ("PASS", "output", "")},
            pass_cache=True,
        )
        self.assertEqual(self.check(data), ([], [], 2))
        data = self.data(
            {"a": ("PASS", "output", rlt.PASSED_BEFORE), "b": ("FAIL", "output", "x")},
            pass_cache=True,
        )
        self.assertEqual(self.check(data), ([], [("corpus:g/b", "run: x")], 1))

    def test_an_input_changed_after_the_run_started_fails(self):
        """An input changed after the run started fails."""
        data = self.data(
            {"a": ("PASS", "output", ""), "b": ("PASS", "output", "")}, started=time.time() - 60
        )
        for path in (self.root / "g").iterdir():
            os.utime(path, (time.time() - 120, time.time() - 120))
        self.assertEqual(self.check(data, names=("b",))[1], [])
        os.utime(self.programs["b"].with_suffix(".output"))
        self.assertEqual(
            self.check(data, names=("b",))[1],
            [("corpus:g/b", "changed after the run started: b.output")],
        )

    def test_a_folder_listed_once_finds_what_a_glob_finds(self):
        # check_list lists each folder once (folder_names): the same inputs as a glob per program, a `.files`
        # folder's files and not the folder itself.
        """A folder listed once finds what a glob finds."""
        b = self.programs["b"]
        b.with_suffix(".stdin").write_bytes(b"")
        data_dir = b.with_name("b.files")
        data_dir.mkdir()
        (data_dir / "d.dat").write_bytes(b"")
        (self.root / "g" / "bb.output").write_bytes(b"")
        names_of = rlt.folder_names()
        for bas in self.programs.values():
            self.assertEqual(
                sorted(rlt.program_inputs("corpus", bas, names_of(bas.parent))),
                sorted(rlt.program_inputs("corpus", bas)),
            )
        self.assertIn(data_dir / "d.dat", rlt.program_inputs("corpus", b, names_of(b.parent)))

    def test_a_run_of_another_kind_fails_every_program(self):
        """A run of another kind fails every program."""
        ok = {"a": ("PASS", "output", ""), "b": ("PASS", "output", "")}
        for run, why in [
            ({"compiler_sha256": "0"}, "another build of the compiler"),
            ({"runner_sha256": "0"}, "the runner has changed"),
            ({"no_fold": True}, "QB64RUST_NO_FOLD=1"),
            ({"record": True}, "--record"),
            ({"selection": {"list": "tests/corpus/slice.list"}}, "not a full run"),
            ({"suite": "compile"}, "not a full run"),
            ({"roots": {"corpus": "elsewhere"}}, "another root"),
        ]:
            problems, failures, passed = self.check(self.data(ok, **run))
            self.assertEqual((failures, passed), ([], 0), run)
            self.assertTrue(any(why in p for p in problems), (run, problems))

    def test_a_run_with_coverage_stands_for_the_list(self):
        # The full suites at a merge run with --coverage (m4-coverage-review, design D7): the counters
        # change no value, so their results judge the pass lists.
        """A run with coverage stands for the list."""
        ok = {"a": ("PASS", "output", ""), "b": ("PASS", "output", "")}
        problems, failures, passed = self.check(self.data(ok, coverage=True))
        self.assertEqual((problems, failures, passed), ([], [], 2))

    def test_a_run_with_trace_values_does_not_stand_for_the_list(self):
        # A value-trace build is another build than the one the lists are about (value-trace, task 2.6).
        """A run with trace values does not stand for the list."""
        ok = {"a": ("PASS", "output", ""), "b": ("PASS", "output", "")}
        problems, failures, passed = self.check(self.data(ok, trace_values=True))
        self.assertEqual((failures, passed), ([], 0))
        self.assertTrue(any("--trace-values" in p for p in problems), problems)

    def test_a_run_with_libqb_coverage_does_not_stand_for_the_list(self):
        # A libqb coverage build links another build of libqb (OpenSpec change libqb-coverage).
        """A run with libqb coverage does not stand for the list."""
        ok = {"a": ("PASS", "output", ""), "b": ("PASS", "output", "")}
        problems, failures, passed = self.check(self.data(ok, libqb_coverage=True))
        self.assertEqual((failures, passed), ([], 0))
        self.assertTrue(any("--libqb-coverage" in p for p in problems), problems)

    def test_a_run_with_call_trace_does_not_stand_for_the_list(self):
        # A call-trace build's output is compared with its blocks cut out (OpenSpec change call-trace).
        """A run with call trace does not stand for the list."""
        ok = {"a": ("PASS", "output", ""), "b": ("PASS", "output", "")}
        problems, failures, passed = self.check(self.data(ok, call_trace=True))
        self.assertEqual((failures, passed), ([], 0))
        self.assertTrue(any("--call-trace" in p for p in problems), problems)

    def test_results_without_a_run_record_fail(self):
        """Results without a run record fail."""
        problems, _, passed = self.check({"results": []})
        self.assertEqual(passed, 0)
        self.assertIn("no run record", problems[0])


class Tools:
    """Stands in for run_proc: the compiler (a command with -x) and the program built by it."""

    def __init__(
        self,
        rc=0,
        compile_out=b"",
        exe=True,
        runs=(b"",),
        run_rc=0,
        run_times_out=False,
        states=(),
        exe_bytes=b"",
        trace=None,
        counts=None,
        log=None,
        inputs=None,
        values=None,
        libqb_raw=None,
    ):
        """What the fake compiler and program do: the compiler's exit code and output, each run's
        output, exit code and files, and what was called."""
        # What each run writes as its raw libqb counts (the file LLVM_PROFILE_FILE names, %p as 123).
        self.libqb_raw = libqb_raw
        self.exe_bytes = exe_bytes
        self.inputs = inputs
        self.printed = 0
        # What each run appends to the runtime's log (the file QB64PE_LOG_FILE_PATH names).
        self.log = log
        # What each run writes to the coverage counts (the file QB64RUST_COVERAGE names).
        self.counts = counts
        # What each run writes to its record of values (the file QB64RUST_TRACE names).
        self.values = values
        self.compiles = 0
        # What each run writes to the trace of divergences (the file QB64RUST_DIVERGENCES names).
        self.trace = trace
        self.rc, self.compile_out, self.exe = rc, compile_out, exe
        self.runs, self.run_rc, self.run_times_out = list(runs), run_rc, run_times_out
        # The screen state each run writes to the file QB64_SCREEN_STATE names (the last one again
        # for further runs); none, or None for a run, writes no file.
        self.states = list(states)
        self.compile_cmd: list[str] = []
        self.run_cmds: list[list[str]] = []
        self.run_stdin: list[Path | None] = []
        self.run_envs: list[dict] = []
        # The names in the program's folder when each run starts.
        self.run_files: list[set[str]] = []

    def __call__(self, args, cwd, stdout_path, timeout, env=None, stdin_path=None, **_):
        """Answers one call of run_proc: a query of the build inputs, a compile, or a run of the
        built program. Returns (exit code, timed out)."""
        if "--print-build-inputs" in args:
            # The program's build inputs (design D1 of testing-reset): from `inputs`, else as many as there are
            # executables, so a test of "another executable" is one of another build; then the libqb half (design
            # D6 of own-libqb). `uncached` alone as it is.
            self.printed += 1
            seed = self.inputs if self.inputs is not None else self.exe_bytes
            key = (
                seed
                if seed == b"uncached"
                else hashlib.sha256(seed).hexdigest()[:32].encode() + b"\n" + b"0" * 32
            )
            stdout_path.write_bytes(key + b"\n" if self.rc == 0 else self.compile_out)
            return self.rc, False
        if "-x" in args:
            self.compiles += 1
            self.compile_cmd = list(args)
            stdout_path.write_bytes(self.compile_out)
            if self.exe:
                Path(args[args.index("-o") + 1]).write_bytes(self.exe_bytes)
            return self.rc, False
        self.run_stdin.append(stdin_path)
        self.run_cmds.append(list(args))
        self.run_envs.append(dict(env or {}))
        self.run_files.append({p.name for p in Path(cwd).iterdir()})
        stdout_path.write_bytes(self.runs[min(len(self.run_cmds), len(self.runs)) - 1])
        state = self.states[min(len(self.run_cmds), len(self.states)) - 1] if self.states else None
        if state is not None and "QB64_SCREEN_STATE" in (env or {}):
            Path(env["QB64_SCREEN_STATE"]).write_bytes(state)
        if self.trace is not None and rlt.TRACE_ENV in (env or {}):
            Path(env[rlt.TRACE_ENV]).write_bytes(self.trace)
        if self.counts is not None and "QB64RUST_COVERAGE" in (env or {}):
            Path(env["QB64RUST_COVERAGE"]).write_bytes(self.counts)
        if self.values is not None and "QB64RUST_TRACE" in (env or {}):
            Path(env["QB64RUST_TRACE"]).write_bytes(self.values)
        if self.libqb_raw is not None and "LLVM_PROFILE_FILE" in (env or {}):
            Path(env["LLVM_PROFILE_FILE"].replace("%p", "123")).write_bytes(self.libqb_raw)
        if self.log is not None and "QB64PE_LOG_FILE_PATH" in (env or {}):
            with open(env["QB64PE_LOG_FILE_PATH"], "ab") as f:
                f.write(self.log(cwd) if callable(self.log) else self.log)
        if self.run_times_out:
            return None, True
        return self.run_rc, False


class CorpusFixture(unittest.TestCase):
    """One program g/p of a corpus in a scratch folder, and corpus_test run on it."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)
        self.corpus, self.results, self.clone = base / "corpus", base / "results", base / "clone"
        self.group = self.corpus / "g"
        self.group.mkdir(parents=True)
        self.results.mkdir()
        self.clone.mkdir()
        self.bas = self.group / "p.bas"
        self.bas.write_bytes(b"PRINT 1\n")

    def sidecar(self, ext: str, data: bytes) -> Path:
        """Writes a sidecar of the program with the extension."""
        path = self.group / f"p.{ext}"
        path.write_bytes(data)
        return path

    def run_test(
        self,
        tools: Tools,
        qb64="qb64rust.exe",
        record=False,
        cpp_opt=False,
        known=None,
        pass_cache=None,
        bas=None,
        **more,
    ):
        """Runs `corpus_test` on the program (or `bas`) with the fake tools and the given
        options."""
        args = SimpleNamespace(
            qb64=Path(qb64),
            record=record,
            cpp_opt=cpp_opt,
            copies=None,
            pass_cache=pass_cache,
            **more,
        )
        with mock.patch.object(rlt, "run_proc", tools):
            return rlt.corpus_test(
                bas or self.bas, args, self.results, self.clone, self.corpus, known or {}
            )

    def assert_fail(self, r, stage: str, detail: str = ""):
        """Asserts that the result failed at the stage, its detail holding `detail`."""
        self.assertEqual((r.status, r.stage), ("FAIL", stage), r.detail)
        self.assertIn(detail, r.detail)


class CorpusProgram(CorpusFixture):
    """corpus_test: every outcome of one program g/p of a corpus."""

    def test_equal_output_passes_and_the_work_folder_goes(self):
        """Equal output passes and the work folder goes."""
        self.sidecar("output", b"1\n2\n")
        tools = Tools(runs=[b"1\r\n2\r\n"])
        r = self.run_test(tools)
        self.assertEqual((r.status, r.kind, r.test), ("PASS", "output", "g/p"), r.detail)
        self.assertFalse((self.results / "g-p").exists())
        self.assertEqual(len(tools.run_cmds), 1)
        self.assertEqual(tools.compile_cmd[0], "qb64rust.exe")
        self.assertIn("--include-root", tools.compile_cmd)
        self.assertNotIn("-f:OptimizeCppProgram=true", tools.compile_cmd)

    def test_different_output_fails_and_the_work_folder_stays(self):
        """Different output fails and the work folder stays."""
        self.sidecar("output", b"1\n")
        r = self.run_test(Tools(runs=[b"2\r\n"]))
        self.assert_fail(r, "result", "differs from .output")
        self.assertTrue((self.results / "g-p" / "p.bas").is_file())

    def test_call_trace_builds_with_the_option_and_cuts_the_blocks(self):
        # --call-trace (OpenSpec change call-trace): the option on the compile line, and the block of a
        # runtime error's call stack cut from the output, so the recorded output still matches; without
        # the option the block is a difference.
        """Call trace builds with the option and cuts the blocks."""
        self.sidecar("output", b"a\nb\n")
        run = b"a\r\nCall stack:\r\n  SUB f (p.bas:3)\r\n  Main module (p.bas:1)\r\nb\r\n"
        tools = Tools(runs=[run])
        r = self.run_test(tools, call_trace=True)
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertIn("--call-trace", tools.compile_cmd)
        self.assert_fail(self.run_test(Tools(runs=[run])), "result", "differs from .output")

    def test_a_bare_cr_in_the_output_counts(self):
        """A bare cr in the output counts."""
        self.sidecar("output", b"a\nb\n")
        self.assert_fail(self.run_test(Tools(runs=[b"a\rb\r\n"])), "result")

    def test_run_failures(self):
        """Run failures."""
        self.sidecar("output", b"1\n")
        self.assert_fail(self.run_test(Tools(runs=[b"1\n"], run_rc=5)), "run", "exit code 5")
        self.assert_fail(self.run_test(Tools(runs=[b"1\n"], run_times_out=True)), "run", "timeout")

    def test_an_exit_code_is_compared_with_the_exitcode_file(self):
        """An exit code is compared with the exitcode file."""
        self.sidecar("output", b"1\n")
        self.sidecar("exitcode", b"3\n")
        self.assertEqual(self.run_test(Tools(runs=[b"1\n"], run_rc=3)).status, "PASS")
        self.assert_fail(
            self.run_test(Tools(runs=[b"1\n"], run_rc=0)), "run", "exit code 0, expected 3"
        )
        self.assert_fail(self.run_test(Tools(runs=[b"1\n"], run_rc=4)), "run", "expected 3")

    def test_an_exitcode_file_beside_err_or_norun_is_an_error_in_the_test(self):
        """An exitcode file beside err or norun is an error in the test."""
        self.sidecar("exitcode", b"3\n")
        err = self.sidecar("err", b"bad\n")
        self.assert_fail(self.run_test(Tools(rc=1, exe=False)), "expected", ".exitcode beside .err")
        err.unlink()
        self.sidecar("norun", b"why\n")
        self.assert_fail(self.run_test(Tools()), "expected", ".exitcode beside .norun")

    def test_record_writes_an_exit_code_that_is_not_0_and_removes_one_that_is(self):
        """Record writes an exit code that is not 0 and removes one that is."""
        r = self.run_test(Tools(runs=[b"1\r\n"], run_rc=4294967295), record=True)
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertEqual((self.group / "p.exitcode").read_bytes(), b"4294967295\n")
        r = self.run_test(Tools(runs=[b"1\r\n"], run_rc=0), record=True)
        self.assertIn("removed p.exitcode", r.detail)
        self.assertFalse((self.group / "p.exitcode").exists())
        self.run_test(Tools(runs=[b"1\r\n"]), record=True)
        self.assertFalse((self.group / "p.exitcode").exists())

    def test_record_refuses_two_different_exit_codes(self):
        """Record refuses two different exit codes."""
        tools = Tools(runs=[b"1\r\n"], run_rc=3)
        calls = iter([3, 4])
        original = tools.__call__

        def two_codes(args, cwd, stdout_path, timeout, **kw):
            rc, out = original(args, cwd, stdout_path, timeout, **kw)
            return (rc, out) if "-x" in args else (next(calls), out)

        with mock.patch.object(rlt, "run_proc", two_codes):
            args = SimpleNamespace(
                qb64=Path("qb64rust.exe"), record=True, cpp_opt=False, copies=None, pass_cache=None
            )
            r = rlt.corpus_test(self.bas, args, self.results, self.clone, self.corpus, {})
        self.assert_fail(r, "record", "exit codes 3 and 4")

    def test_every_run_has_a_trace_of_divergences(self):
        """Every run has a trace of divergences."""
        self.sidecar("output", b"1\n")
        tools = Tools(runs=[b"1\n"])
        self.assertEqual(self.run_test(tools).status, "PASS")
        self.assertIn(rlt.TRACE_ENV, tools.run_envs[0])

    def test_a_row_the_program_does_not_list_fails(self):
        """A row the program does not list fails."""
        self.sidecar("output", b"1\n")
        r = self.run_test(Tools(runs=[b"1\n"], trace=b"D-004\r\nD-022\r\n"))
        self.assert_fail(r, "divergences", "took D-004, D-022 of DIVERGENCES-QB64PE.md")
        self.sidecar("divergences", b"# the index outside on purpose\nD-004\n")
        r = self.run_test(Tools(runs=[b"1\n"], trace=b"D-004\nD-022\n"))
        self.assert_fail(r, "divergences", "took D-022 of")
        self.sidecar("divergences", b"D-004\nD-022  # and this\n")
        self.assertEqual(self.run_test(Tools(runs=[b"1\n"], trace=b"D-004\n")).status, "PASS")

    def test_d012_in_the_trace_wants_exit_code_1_and_no_sidecar(self):
        # testing/golden-corpus "The exit code of D-012" (basic-unit-tests, design D2).
        """D012 in the trace wants exit code 1 and no sidecar."""
        self.sidecar("output", b"1\n")
        r = self.run_test(Tools(runs=[b"1\n"], run_rc=1, trace=b"D-012\n"))
        self.assertEqual(r.status, "PASS", r.detail)
        # Exit code 1 without the trace, and the trace with exit code 0, fail at the exit code.
        self.assert_fail(self.run_test(Tools(runs=[b"1\n"], run_rc=1)), "run", "exit code 1")
        self.assert_fail(
            self.run_test(Tools(runs=[b"1\n"], run_rc=0, trace=b"D-012\n")),
            "run",
            "exit code 0, expected 1",
        )
        # An .exitcode that is not 0 stands.
        self.sidecar("exitcode", b"3\n")
        self.assert_fail(
            self.run_test(Tools(runs=[b"1\n"], run_rc=1, trace=b"D-012\n")),
            "run",
            "exit code 1, expected 3",
        )

    def test_a_trace_of_an_earlier_run_is_not_read(self):
        """A trace of an earlier run is not read."""
        self.sidecar("output", b"1\n")
        self.run_test(Tools(runs=[b"1\n"], trace=b"D-004\n"))
        self.assertEqual(self.run_test(Tools(runs=[b"1\n"])).status, "PASS")

    def test_compile_failures(self):
        """Compile failures."""
        self.sidecar("output", b"1\n")
        self.assert_fail(self.run_test(Tools(rc=1, exe=False)), "compile", "exit code 1")
        self.assert_fail(self.run_test(Tools(rc=0, exe=False)), "exe exists", "no executable")
        self.assert_fail(self.run_test(Tools(rc=1, exe=True)), "exe exists", "although")

    def test_expected_files(self):
        """Expected files."""
        self.assert_fail(self.run_test(Tools()), "expected", "record it with --record")
        self.sidecar("output", b"1\n")
        self.sidecar("err", b"bad\n")
        self.assert_fail(self.run_test(Tools()), "expected", "more than one")

    def test_the_options_of_the_compile(self):
        """The options of the compile."""
        self.sidecar("output", b"\n")
        tools = Tools()
        self.run_test(tools, qb64="qb64pe.exe", cpp_opt=True)
        self.assertNotIn("--include-root", tools.compile_cmd)
        self.assertEqual(tools.compile_cmd[1], "-f:OptimizeCppProgram=true")
        self.assertEqual(tools.compile_cmd[-3:-1], ["p.bas", "-o"])

    def test_err_with_the_new_compiler_needs_a_real_error(self):
        """Err with the new compiler needs a real error."""
        self.sidecar("err", b"Syntax error\n")
        real = b"p.bas:1:1: error: x\n2 errors (1 not supported yet)\n"
        self.assertEqual(self.run_test(Tools(rc=1, compile_out=real, exe=False)).status, "PASS")
        marked = b"p.bas:1:1: error: not supported yet: x\n1 error (1 not supported yet)\n"
        r = self.run_test(Tools(rc=1, compile_out=marked, exe=False))
        self.assert_fail(r, "error result", "not supported yet")
        r = self.run_test(Tools(rc=3, compile_out=b"internal compiler error\n", exe=False))
        self.assert_fail(r, "error result", "internal compiler error")
        self.assert_fail(self.run_test(Tools()), "compile", "expected an error")

    def test_err_with_the_old_compiler_compares_the_text(self):
        """Err with the old compiler compares the text."""
        self.sidecar("err", b"Syntax error\nLINE 1:x\n")
        same = Tools(rc=1, compile_out=b"Syntax error\r\nLINE 1:x\r\n", exe=False)
        self.assertEqual(self.run_test(same, qb64="qb64pe.exe").status, "PASS")
        other = Tools(rc=1, compile_out=b"Type mismatch\r\nLINE 1:x\r\n", exe=False)
        self.assert_fail(self.run_test(other, qb64="qb64pe.exe"), "error result", "differs")

    def test_norun_compiles_and_never_runs(self):
        """Norun compiles and never runs."""
        self.sidecar("norun", b"waits for a key\n")
        tools = Tools()
        r = self.run_test(tools)
        self.assertEqual((r.status, r.kind), ("PASS", "compile-only"), r.detail)
        self.assertEqual(tools.run_cmds, [])

    def test_a_known_failure_without_an_expected_file_is_compiled_only(self):
        """A known failure without an expected file is compiled only."""
        tools = Tools()
        r = self.run_test(tools, known={"corpus:g/p": "loops for ever"})
        self.assert_fail(r, "run", "not run: known failure")
        self.assertEqual(tools.run_cmds, [])

    def data_file(self, name: str, data: bytes) -> Path:
        """Writes a file into the program's .files folder."""
        path = self.group / "p.files" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path

    def test_data_files_are_copied_beside_the_program(self):
        """Data files are copied beside the program."""
        self.sidecar("output", b"1\n")
        self.data_file("MTN.VGA", b"\xfd\x00\r\n\x01")
        self.data_file("sub/notes.txt", b"a\n")
        # A failing run keeps the folder the program ran in.
        self.assert_fail(self.run_test(Tools(runs=[b"2\n"])), "result")
        work = self.results / "g-p"
        self.assertEqual((work / "MTN.VGA").read_bytes(), b"\xfd\x00\r\n\x01")
        self.assertEqual((work / "sub" / "notes.txt").read_bytes(), b"a\n")
        self.assertTrue((work / "p.bas").is_file())

    def test_data_files_are_copied_for_a_recording_too(self):
        """Data files are copied for a recording too."""
        self.data_file("d.bin", b"x")
        r = self.run_test(Tools(runs=[b"1\n", b"2\n"]), qb64="qb64pe.exe", record=True)
        self.assertEqual(r.status, "FAIL", r.detail)
        self.assertEqual((self.results / "g-p" / "d.bin").read_bytes(), b"x")

    def test_data_files_beside_err_or_norun_are_an_error_in_the_test(self):
        """Data files beside err or norun are an error in the test."""
        self.data_file("d.bin", b"x")
        self.sidecar("norun", b"why\n")
        tools = Tools()
        self.assert_fail(self.run_test(tools), "expected", ".files beside .norun")
        self.assertEqual(tools.compile_cmd, [])
        (self.group / "p.norun").unlink()
        self.sidecar("err", b"Syntax error\n")
        self.assert_fail(self.run_test(Tools(rc=1, exe=False)), "expected", ".files beside .err")

    def test_sources_beside_norun_are_copied_for_the_compile(self):
        # A module or an included file: the compile reads it, so it may stand beside .norun.
        """Sources beside norun are copied for the compile."""
        self.data_file("words.bas", b"MODULE Words\n")
        self.data_file("inc/w.BI", b"x = 1\n")
        self.sidecar("norun", b"why\n")
        tools = Tools()
        self.assertEqual(self.run_test(tools).status, "PASS")
        self.assertNotEqual(tools.compile_cmd, [])
        # A data file among them is still refused.
        self.data_file("d.bin", b"x")
        self.assert_fail(self.run_test(Tools()), "expected", ".files beside .norun")

    def test_stdin_is_a_copy_beside_the_results(self):
        """Stdin is a copy beside the results."""
        self.sidecar("output", b"1\n")
        self.sidecar("stdin", b"42\r\n")
        tools = Tools(runs=[b"1\n"])
        self.assertEqual(self.run_test(tools).status, "PASS")
        copy = self.results / "g-p-stdin.txt"
        self.assertEqual(copy.read_bytes(), b"42\r\n")
        # On Windows the key-press helper is handed the file, elsewhere the program itself.
        given = tools.run_cmds[0][-1] if os.name == "nt" else str(tools.run_stdin[0])
        self.assertEqual(given, str(copy))

    def test_normalize_rules_apply_to_the_actual_output(self):
        """Normalize rules apply to the actual output."""
        self.sidecar("output", b"took <t> ms\n")
        self.sidecar("normalize", b"\\d+ ms\t<t> ms\n")
        self.assertEqual(self.run_test(Tools(runs=[b"took 31 ms\r\n"])).status, "PASS")

    def test_record_writes_the_output_of_two_equal_runs(self):
        """Record writes the output of two equal runs."""
        tools = Tools(runs=[b"1\r\n", b"1\r\n"])
        r = self.run_test(tools, qb64="qb64pe.exe", record=True)
        self.assertEqual((r.status, r.detail), ("PASS", "recorded new p.output"))
        self.assertEqual((self.group / "p.output").read_bytes(), b"1\r\n")
        self.assertEqual(len(tools.run_cmds), 2)

    def test_record_refuses_two_different_runs(self):
        """Record refuses two different runs."""
        r = self.run_test(Tools(runs=[b"1\n", b"2\n"]), qb64="qb64pe.exe", record=True)
        self.assert_fail(r, "record", "non-deterministic")
        self.assertFalse((self.group / "p.output").exists())

    def test_record_normalises_before_comparing_the_runs(self):
        """Record normalises before comparing the runs."""
        self.sidecar("normalize", b"\\d+\tN\n")
        r = self.run_test(Tools(runs=[b"t 1\n", b"t 2\n"]), qb64="qb64pe.exe", record=True)
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertEqual((self.group / "p.output").read_bytes(), b"t N\n")

    def test_record_of_a_rejection_replaces_the_output_file(self):
        """Record of a rejection replaces the output file."""
        self.sidecar("output", b"1\n")
        tools = Tools(rc=1, compile_out=b"Syntax error\r\n", exe=False)
        r = self.run_test(tools, qb64="qb64pe.exe", record=True)
        self.assertEqual((r.status, r.kind), ("PASS", "error"), r.detail)
        self.assertEqual(r.detail, "warning: p.output replaced by p.err")
        self.assertEqual((self.group / "p.err").read_bytes(), b"Syntax error\r\n")
        self.assertFalse((self.group / "p.output").exists())

    def test_record_with_the_new_compiler_takes_only_a_real_rejection(self):
        """Record with the new compiler takes only a real rejection."""
        marked = Tools(rc=1, compile_out=b"1 error (1 not supported yet)\n", exe=False)
        self.assert_fail(self.run_test(marked, record=True), "record", "not recorded")
        self.assertFalse((self.group / "p.err").exists())
        real = Tools(rc=1, compile_out=b"p.bas:1:1: error: x\n1 error\n", exe=False)
        self.assertEqual(self.run_test(real, record=True).status, "PASS")
        self.assertTrue((self.group / "p.err").is_file())


STATE = b"screen-state 1\npages 1 display 0 write 0 read 0\nend\n"


class OpenGLLinks(CorpusFixture):
    """QB64RUST_OPENGL_DIR: Mesa's DLLs linked beside each program before it runs (OpenSpec change vm-suites,
    design D7), and nothing without the variable."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        super().setUp()
        self.mesa = Path(self.tmp.name) / "mesa"
        self.mesa.mkdir()
        for name in mesa_dlls.OPENGL_DLLS:
            (self.mesa / name).write_bytes(name.encode())

    def test_linked_beside_the_program_in_every_run(self):
        """Linked beside the program in every run."""
        self.sidecar("output", b"1\n")
        tools = Tools(runs=[b"1\n"])
        with mock.patch.dict(os.environ, {mesa_dlls.OPENGL_DIR_VAR: str(self.mesa)}):
            r = self.run_test(tools, record=True)
        self.assertEqual(r.status, "PASS", r.detail)
        # Two runs to record, the folder reset between them.
        self.assertEqual(len(tools.run_files), 2)
        for files in tools.run_files:
            self.assertTrue(set(mesa_dlls.OPENGL_DLLS) <= files, files)

    def test_nothing_without_the_variable(self):
        """Nothing without the variable."""
        self.sidecar("output", b"1\n")
        tools = Tools(runs=[b"1\n"])
        with mock.patch.dict(os.environ):
            os.environ.pop(mesa_dlls.OPENGL_DIR_VAR, None)
            self.assertEqual(self.run_test(tools).status, "PASS")
        self.assertFalse(set(mesa_dlls.OPENGL_DLLS) & tools.run_files[0])

    def test_hard_links_and_one_already_there_kept(self):
        """Hard links and one already there kept."""
        folder = Path(self.tmp.name) / "prog"
        folder.mkdir()
        exe = folder / "p.exe"
        exe.write_bytes(b"")
        (folder / "opengl32.dll").write_bytes(b"its own")
        with mock.patch.dict(os.environ, {mesa_dlls.OPENGL_DIR_VAR: str(self.mesa)}):
            mesa_dlls.link_opengl(exe)
            mesa_dlls.link_opengl(exe)
        self.assertEqual((folder / "opengl32.dll").read_bytes(), b"its own")
        self.assertTrue(
            os.path.samefile(folder / "libgallium_wgl.dll", self.mesa / "libgallium_wgl.dll")
        )

    def test_nothing_beside_a_wasm_build(self):
        """Nothing beside a build of the wasm target, whose page would carry the DLLs into its file system."""
        folder = Path(self.tmp.name) / "page"
        folder.mkdir()
        exe = rlt.exe_path(folder, "p", rlt.WASM)
        exe.write_bytes(b"")
        with mock.patch.dict(os.environ, {mesa_dlls.OPENGL_DIR_VAR: str(self.mesa)}):
            mesa_dlls.link_opengl(exe)
        self.assertEqual(sorted(p.name for p in folder.iterdir()), ["p.js"])

    def test_no_build_cache_in_the_vm(self):
        """No build cache in the vm."""
        cache = Path("target/build-cache")
        with mock.patch.dict(os.environ):
            os.environ.pop(rlt.NO_BUILD_CACHE_VAR, None)
            self.assertEqual(rlt.build_cache_given(cache), cache)
        with mock.patch.dict(os.environ, {rlt.NO_BUILD_CACHE_VAR: "1"}):
            self.assertIsNone(rlt.build_cache_given(cache))


class NetworkSkip(unittest.TestCase):
    """A `network:` program is skipped on a Windows host unless QB64RUST_ALLOW_NETWORK=1 (AGENTS.md working rule 6):
    one that opens a port makes Windows Defender Firewall ask the user."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        for name, why in (
            ("net", "network: it opens connections or names hosts\n"),
            ("snd", "sound: audio\n"),
            ("clip", "clipboard: it reads or writes the system clipboard\n"),
            ("desk", "desktop: it reads the desktop or acts on it\n"),
        ):
            (self.dir / f"{name}.bas").write_bytes(b"")
            (self.dir / f"{name}.external").write_text(why, encoding="utf-8")
        (self.dir / "plain.bas").write_bytes(b"")
        (self.dir / "net.keys.keys").write_bytes(b"")

    def skipped(self, name, env=None, windows=True, suite="verification"):
        """Whether the program is skipped as a network program."""
        return self.why(name, env, windows, suite) == rlt.NETWORK_SKIP

    def why(self, name, env=None, windows=True, suite="verification"):
        """Why `host_skip` skips the program, on Windows by default, or None."""
        return rlt.host_skip(
            suite, self.dir / name, env={} if env is None else env, windows=windows
        )

    def test_a_clipboard_program_is_skipped_on_a_windows_host(self):
        # DECISIONS.md 2026-11-07: it would overwrite the user's clipboard. A desktop: program still runs.
        """A clipboard program is skipped on a windows host."""
        self.assertEqual(self.why("clip.bas"), rlt.CLIPBOARD_SKIP)
        self.assertIsNone(self.why("desk.bas"))
        self.assertIsNone(self.why("clip.bas", env={rlt.ALLOW_CLIPBOARD: "1"}))
        self.assertIsNone(self.why("clip.bas", env={"CI": "true"}))
        self.assertIsNone(self.why("clip.bas", windows=False))
        # Each variable lets only its own programs run.
        self.assertEqual(self.why("clip.bas", env={rlt.ALLOW_NETWORK: "1"}), rlt.CLIPBOARD_SKIP)
        self.assertEqual(self.why("net.bas", env={rlt.ALLOW_CLIPBOARD: "1"}), rlt.NETWORK_SKIP)

    def test_only_network_programs_on_a_windows_host(self):
        """Only network programs on a windows host."""
        self.assertTrue(self.skipped("net.bas"))
        self.assertTrue(self.skipped("net.bas", suite="corpus"))
        self.assertFalse(self.skipped("snd.bas"))
        self.assertFalse(self.skipped("plain.bas"))

    def test_a_script_takes_its_programs_sidecar(self):
        """A script takes its programs sidecar."""
        self.assertTrue(self.skipped("net.keys.bas", suite="corpus"))

    def test_run_in_the_vm_and_on_linux(self):
        """Run in the vm and on linux."""
        self.assertFalse(self.skipped("net.bas", env={rlt.ALLOW_NETWORK: "1"}))
        self.assertFalse(self.skipped("net.bas", env={"CI": "true"}))
        self.assertFalse(self.skipped("net.bas", windows=False))

    def test_an_upstream_program_reads_the_external_folder(self):
        """An upstream program reads the external folder."""
        with mock.patch.object(
            rlt, "compile_external", lambda category, name: self.dir / f"{name}.external"
        ):
            self.assertTrue(self.skipped("cat/net.bas", suite="compile"))
            self.assertFalse(self.skipped("cat/snd.bas", suite="compile"))

    def test_other_suites_are_not_looked_at(self):
        """Other suites are not looked at."""
        self.assertFalse(self.skipped("net.bas", suite="format"))


class PassList(unittest.TestCase):
    """--pass-list: a pass list holds programs that pass, so a known failure on it fails the run (D-052)."""

    def test_the_known_failures_are_named(self):
        """The known failures are named."""
        results = [
            rlt.Result("corpus", "g/a", "output"),
            rlt.Result("corpus", "g/b", "output", "KFAIL"),
            rlt.Result("corpus", "g/c", "output", "FAIL"),
        ]
        self.assertEqual(rlt.known_on_pass_list(results), ["corpus:g/b"])
        self.assertEqual(rlt.known_on_pass_list(results[:1]), [])


class StartOrder(unittest.TestCase):
    """Failures first, then new programs, then the longest by their last time (design D8 of testing-reset)."""

    def test_failures_then_new_then_longest(self):
        """Failures then new then longest."""
        times = {
            "c:a": [1.0, "PASS"],
            "c:b": [9.0, "PASS"],
            "c:c": [0.5, "FAIL"],
            "c:e": [2.0, "KFAIL"],
        }
        keys = ["c:a", "c:b", "c:c", "c:d", "c:e", None]
        self.assertEqual(rlt.start_order(keys, times), [2, 3, 5, 1, 4, 0])

    def test_run_all_starts_in_the_order_and_the_times_are_kept(self):
        """Run all starts in the order and the times are kept."""
        started = []
        out = list(
            rlt.run_all(
                [Path("a"), Path("b"), Path("c")],
                lambda p: started.append(p.name) or p.name,
                1,
                [2, 0, 1],
            )
        )
        self.assertEqual((started, out), (["c", "a", "b"], [(2, "c"), (0, "a"), (1, "b")]))
        with tempfile.TemporaryDirectory() as d, mock.patch.object(rlt, "TIMES", Path(d)):
            rlt.write_times(
                "corpus", [rlt.Result("corpus", "g/p", "output", status="FAIL", seconds=3.0)]
            )
            rlt.write_times("corpus", [rlt.Result("corpus", "g/q", "output", seconds=1.0)])
            self.assertEqual(
                rlt.read_times("corpus"), {"corpus:g/p": [3.0, "FAIL"], "corpus:g/q": [1.0, "PASS"]}
            )
            # Served by the pass cache: a pass, with the time of the run that ran it.
            rlt.write_times(
                "corpus",
                [rlt.Result("corpus", "g/p", "output", seconds=0.1, detail=rlt.PASSED_BEFORE)],
            )
            self.assertEqual(rlt.read_times("corpus")["corpus:g/p"], [3.0, "PASS"])

    def test_a_program_marked_alone_runs_after_the_others_one_at_a_time(self):
        """A program marked alone runs after the others one at a time."""
        with tempfile.TemporaryDirectory() as d:
            tests = [Path(d) / f"{n}.bas" for n in "abcde"]
            for n in "bd":
                (Path(d) / f"{n}.alone").write_text("memory: about 4.5 GB\n", encoding="utf-8")
            lock = threading.Lock()
            running, events = [0], []

            def run_one(p):
                with lock:
                    running[0] += 1
                    events.append((p.stem, running[0]))
                time.sleep(0.05)
                with lock:
                    running[0] -= 1
                return p.stem

            out = list(rlt.run_all(tests, run_one, 4, [3, 0, 1, 2, 4]))
            # The others first (a, then c and e side by side), then d and b in their order, each alone.
            self.assertEqual([i for i, _ in out][-2:], [3, 1])
            self.assertEqual(sorted(i for i, _ in out[:3]), [0, 2, 4])
            self.assertEqual([e for e in events if e[0] in "bd"], [("d", 1), ("b", 1)])
            # With one job nothing changes: the order as given.
            self.assertEqual(
                [i for i, _ in rlt.run_all(tests, lambda p: p.stem, 1, [3, 0, 1, 2, 4])],
                [3, 0, 1, 2, 4],
            )


class RunInputs(unittest.TestCase):
    """What every pass key takes once per run (design D1 of testing-reset): the toolchain's executables. libqb is in
    each program's build inputs (design D6 of own-libqb)."""

    def test_build_inputs_take_both_halves(self):
        """The program's half and the libqb half are both in the build inputs; anything else is none."""
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / "inputs.txt"

            def inputs(printed: bytes) -> bytes | None:
                """build_inputs of a compiler that printed `printed`."""
                out.write_bytes(printed)
                with (
                    mock.patch.object(rlt, "run_proc", return_value=(0, False)),
                    mock.patch.object(rlt, "run_inputs", return_value=b"R"),
                    mock.patch.object(rlt, "is_old_compiler", return_value=False),
                ):
                    return rlt.build_inputs(Path("qb64rust.exe"), [], Path(d), out)

            a, b = b"a" * 32, b"b" * 32
            self.assertEqual(inputs(a + b"\n" + b + b"\n"), a + b + b"R")
            self.assertNotEqual(inputs(a + b"\n" + a + b"\n"), inputs(a + b"\n" + b + b"\n"))
            self.assertIsNone(inputs(b"uncached\n"))
            # One half alone is the format of an older compiler: no key, so nothing is served.
            self.assertIsNone(inputs(a + b"\n"))

    def test_a_changed_toolchain_executable_is_another_stamp(self):
        """A changed toolchain executable is another stamp."""
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "bin").mkdir()
            clang = Path(d) / "bin" / "clang.exe"
            clang.write_bytes(b"1")
            done = subprocess.CompletedProcess([], 0, stdout=f"{d}\nclone: x\n", stderr="")
            with mock.patch.object(rlt.subprocess, "run", return_value=done):
                first = rlt.toolchain_stamp(Path("qb64rust.exe"))
                clang.write_bytes(b"22")
                self.assertNotEqual(rlt.toolchain_stamp(Path("qb64rust.exe")), first)

    def test_the_system_toolchain_is_stamped_by_its_versions(self):
        # OpenSpec change merge-pass-cache, design D6: /usr/bin has no bin/ to list.
        """A system toolchain's stamp takes its tools' versions; an upgraded g++ is another stamp."""
        versions = {
            "g++": "g++ (Debian 14.2.0-19) 14.2.0",
            "make": "GNU Make 4.4.1",
            "ldd": "ldd 2.41",
        }

        def run(cmd, **_):
            """The compiler's `toolchain path`, or a tool's `--version`."""
            if cmd[0] == "qb64rust":
                return subprocess.CompletedProcess(
                    cmd, 0, stdout="/usr/bin\nsystem: x\n", stderr=""
                )
            return subprocess.CompletedProcess(
                cmd, 0, stdout=versions[cmd[0]] + "\nmore\n", stderr=""
            )

        with (
            mock.patch.object(rlt.subprocess, "run", side_effect=run),
            mock.patch.object(rlt.sys, "platform", "linux"),
        ):
            first = rlt.toolchain_stamp(Path("qb64rust"))
            versions["g++"] = "g++ (Debian 15.1.0-1) 15.1.0"
            second = rlt.toolchain_stamp(Path("qb64rust"))
        self.assertIn(b"g++: g++ (Debian 14.2.0-19) 14.2.0", first)
        self.assertIn(b"ldd: ldd 2.41", first)
        self.assertNotIn(b"more", first)
        self.assertNotEqual(first, second)

    def test_an_installed_toolchain_is_stamped_as_before(self):
        """A toolchain with a bin/ folder is stamped by its executables alone; no tool is asked its version."""
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "bin").mkdir()
            clang = Path(d) / "bin" / "clang.exe"
            clang.write_bytes(b"1")
            st = clang.stat()
            done = subprocess.CompletedProcess([], 0, stdout=f"{d}\ninstalled: x\n", stderr="")
            with mock.patch.object(rlt.subprocess, "run", return_value=done) as run:
                stamp = rlt.toolchain_stamp(Path("qb64rust.exe"))
            self.assertEqual(run.call_count, 1)
            self.assertEqual(stamp, f"toolchain {d}\nclang.exe 1 {st.st_mtime_ns}".encode())

    def test_the_key_takes_the_build_inputs_and_the_parts(self):
        """The key takes the build inputs and the parts."""
        self.assertEqual(rlt.pass_key(b"a", [b"x"]), rlt.pass_key(b"a", [b"x"]))
        self.assertNotEqual(rlt.pass_key(b"a", [b"x"]), rlt.pass_key(b"b", [b"x"]))
        self.assertNotEqual(rlt.pass_key(b"a", [b"x"]), rlt.pass_key(b"a", [None]))


class CompilePassCache(unittest.TestCase):
    """--pass-cache with the compile suite (test-parallel-runs): the same rule as a corpus program's,
    with every file of the program's category folder counted."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)
        self.category = base / "tests" / "no-such-category-here"
        self.category.mkdir(parents=True)
        self.results, self.cache = base / "results", base / "passes"
        self.results.mkdir()
        self.bas = self.category / "p.bas"
        self.bas.write_bytes(b"PRINT 1\n")
        (self.category / "p.output").write_bytes(b"1\n")

    def go(self, runs=(b"1\n",), exe_bytes=b"exe one", coverage=None, tools=None):
        """Runs `compile_test` with fake tools and the pass cache, unless coverage is asked for.
        Returns the result and how many runs it made."""
        tools = tools or Tools(runs=list(runs), exe_bytes=exe_bytes)
        cache = None if coverage else self.cache
        args = SimpleNamespace(qb64=Path("qb64rust.exe"), pass_cache=cache, coverage=coverage)
        with mock.patch.object(rlt, "run_proc", tools):
            r = rlt.compile_test(self.bas, args, self.results, self.results, "windows")
        return r, len(tools.run_cmds)

    def test_coverage_builds_with_the_option_and_appends_the_runs_counts(self):
        # --coverage for the compile suite (m4-coverage-review, design D3), without the pass cache.
        """Coverage builds with the option and appends the runs counts."""
        counts = Path(self.tmp.name) / "counts.txt"
        tools = Tools(runs=[b"1\n"], counts=b"one\n")
        r, _ = self.go(coverage=counts, tools=tools)
        self.assertEqual(r.status, "PASS")
        self.assertIn("--coverage", tools.compile_cmd)
        self.assertEqual(counts.read_bytes(), b"one\n")
        tools = Tools(runs=[b"1\n"], counts=b"x\n")
        self.go(tools=tools)
        self.assertNotIn("--coverage", tools.compile_cmd)
        self.assertNotIn("QB64RUST_COVERAGE", tools.run_envs[0])

    def test_a_program_that_passed_is_not_run(self):
        """A program that passed is not run."""
        r, ran = self.go()
        self.assertEqual((r.status, r.detail, ran), ("PASS", "", 1))
        r, ran = self.go(runs=[b"wrong\n"])
        self.assertEqual((r.status, r.detail, ran), ("PASS", rlt.PASSED_BEFORE, 0))

    def test_another_executable_or_file_of_the_folder_runs(self):
        """Another executable or file of the folder runs."""
        self.go()
        r, ran = self.go(exe_bytes=b"exe two")
        self.assertEqual((r.status, ran), ("PASS", 1))
        (self.category / "data.txt").write_bytes(b"x")
        r, ran = self.go(exe_bytes=b"exe two")
        self.assertEqual((r.status, ran), ("PASS", 1))

    def test_d012_in_the_trace_wants_exit_code_1(self):
        # testing/golden-corpus "The exit code of D-012" (basic-unit-tests, design D2), in the compile suite.
        """D012 in the trace wants exit code 1."""
        r, _ = self.go(tools=Tools(runs=[b"1\n"], run_rc=1, trace=b"D-012\n", exe_bytes=b"a"))
        self.assertEqual(r.status, "PASS", r.detail)
        r, _ = self.go(tools=Tools(runs=[b"1\n"], run_rc=1, exe_bytes=b"b"))
        self.assertEqual((r.status, r.stage, r.detail), ("FAIL", "run", "exit code 1"))
        r, _ = self.go(tools=Tools(runs=[b"1\n"], run_rc=0, trace=b"D-012\n", exe_bytes=b"c"))
        self.assertEqual((r.status, r.stage, r.detail), ("FAIL", "run", "exit code 0, expected 1"))

    def test_a_failure_is_not_remembered(self):
        """A failure is not remembered."""
        r, _ = self.go(runs=[b"2\n"])
        self.assertEqual(r.status, "FAIL")
        r, ran = self.go()
        self.assertEqual((r.status, r.detail, ran), ("PASS", "", 1))

    def test_coverage_with_the_pass_cache_serves_the_record(self):
        # OpenSpec change merge-pass-cache, design D2, in the compile suite.
        """With both options, a served program adds the record its pass was remembered with."""
        first, second = Path(self.tmp.name) / "c1.txt", Path(self.tmp.name) / "c2.txt"
        args = SimpleNamespace(qb64=Path("qb64rust.exe"), pass_cache=self.cache, coverage=first)
        with mock.patch.object(rlt, "run_proc", Tools(runs=[b"1\n"], counts=b"one\n")):
            self.assertEqual(
                rlt.compile_test(self.bas, args, self.results, self.results, "windows").detail, ""
            )
        args.coverage = second
        tools = Tools(runs=[b"wrong\n"], counts=b"x\n")
        with mock.patch.object(rlt, "run_proc", tools):
            r = rlt.compile_test(self.bas, args, self.results, self.results, "windows")
        self.assertEqual((r.detail, len(tools.run_cmds)), (rlt.PASSED_BEFORE, 0))
        self.assertEqual(second.read_bytes(), b"one\n")


class LibqbCoverageRuns(unittest.TestCase):
    """--libqb-coverage with the compile suite (OpenSpec change libqb-coverage, design D3): each run's raw
    counts become one record in the file, with llvm-profdata and llvm-cov stood in for."""

    LCOV = (
        "SF:{root}/internal/c/libqb.cpp\nFN:3,_Z1fv\nFNDA:1,_Z1fv\nDA:3,1\nDA:4,0\nend_of_record\n"
    )

    def setUp(self):
        """A program of a made-up category, its results folder and the records file."""
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)
        self.category = base / "tests" / "no-such-category-here"
        self.category.mkdir(parents=True)
        self.results = base / "results"
        self.results.mkdir()
        self.bas = self.category / "p.bas"
        self.bas.write_bytes(b"PRINT 1\n")
        (self.category / "p.output").write_bytes(b"1\n")
        self.root = base / "copy"
        self.lc = rlt.LibqbCoverage(
            base / "records.txt", self.root, Path("profdata"), Path("cov"), set()
        )
        self.calls: list[list[str]] = []

    def fake_run(self, cmd, **_):
        """llvm-profdata writes nothing here; llvm-cov prints LCOV for the copy."""
        self.calls.append([str(c) for c in cmd])
        return SimpleNamespace(stdout=self.LCOV.format(root=self.root.as_posix()), returncode=0)

    def go(self, tools):
        """Runs `compile_test` with --libqb-coverage; returns the result and the records written."""
        args = SimpleNamespace(qb64=Path("qb64rust.exe"), pass_cache=None, libqb_coverage=self.lc)
        with (
            mock.patch.object(rlt, "run_proc", tools),
            mock.patch.object(rlt.subprocess, "run", self.fake_run),
        ):
            r = rlt.compile_test(self.bas, args, self.results, self.results, "windows")
        lines = (
            self.lc.out.read_text(encoding="utf-8").splitlines() if self.lc.out.is_file() else []
        )
        return r, [rlt.json.loads(line) for line in lines]

    def test_a_run_gives_one_record_and_its_raw_files_go(self):
        """The compile line asks for the build; the run's counts become a record; the raw file is removed."""
        tools = Tools(runs=[b"1\n"], libqb_raw=b"raw")
        r, records = self.go(tools)
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertIn("--libqb-coverage", tools.compile_cmd)
        self.assertTrue(tools.run_envs[0]["LLVM_PROFILE_FILE"].endswith("-libqb-%p.profraw"))
        self.assertEqual([c[1] for c in self.calls], ["merge", "export"])
        self.assertEqual(len(records), 1)
        self.assertTrue(records[0]["counts"])
        self.assertEqual(records[0]["files"]["internal/c/libqb.cpp"]["lines"], [3])
        self.assertEqual(list(self.results.glob("*.profraw")), [])

    def test_a_program_that_starts_another(self):
        """A program that starts a second process (SHELL): both processes' raw files go into the run's one
        record, through one llvm-profdata merge."""
        tools = Tools(runs=[b"1\n"], libqb_raw=b"raw")

        def with_child(*a, **k):
            """The fake program's run, and a child process that writes its own raw file (%p as 456)."""
            got = tools(*a, **k)
            env = k.get("env") or {}
            if "LLVM_PROFILE_FILE" in env:
                Path(env["LLVM_PROFILE_FILE"].replace("%p", "456")).write_bytes(b"child")
            return got

        r, records = self.go(with_child)
        self.assertEqual(r.status, "PASS", r.detail)
        merge = next(c for c in self.calls if c[1] == "merge")
        self.assertEqual(
            sorted(Path(c).name.rsplit("-", 1)[1] for c in merge if c.endswith(".profraw")),
            ["123.profraw", "456.profraw"],
        )
        self.assertEqual(len(records), 1)
        self.assertTrue(records[0]["counts"])
        self.assertEqual(list(self.results.glob("*.profraw")), [])

    def test_a_run_without_counts_says_so(self):
        """A run that wrote no counts gives a record saying so, and nothing is converted."""
        r, records = self.go(Tools(runs=[b"1\n"]))
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertEqual(self.calls, [])
        self.assertEqual(
            records,
            [{"program": "no-such-category-here-p", "counts": False, "why": "no counts written"}],
        )

    def test_a_run_cut_short(self):
        """A run stopped at its timeout gives a record of a timeout, and fails as it would anyway."""
        r, records = self.go(Tools(runs=[b"1\n"], run_times_out=True))
        self.assertEqual((r.status, r.stage), ("FAIL", "run"))
        self.assertEqual(records[0]["why"], "timeout")

    def test_a_tool_that_does_not_start(self):
        """A coverage tool that cannot start gives a record saying why; the run's result and raw files are as ever."""

        def no_tool(cmd, **_):
            """The tool is missing."""
            raise FileNotFoundError(2, "No such file", str(cmd[0]))

        self.fake_run = no_tool  # type: ignore[method-assign]
        r, records = self.go(Tools(runs=[b"1\n"], libqb_raw=b"raw"))
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertFalse(records[0]["counts"])
        self.assertTrue(records[0]["why"].startswith("counts not read: "), records[0]["why"])
        self.assertEqual(list(self.results.glob("*.profraw")), [])


class PassCache(CorpusFixture):
    """--pass-cache: a program that passed is not run again while its executable, its source and
    its expected and input files are the same; anything else runs it."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        super().setUp()
        self.cache = Path(self.tmp.name) / "passes"
        self.sidecar("output", b"1\n")

    def go(self, tools: Tools, **more):
        """Runs the test with the fixture's pass cache."""
        return self.run_test(tools, pass_cache=self.cache, **more)

    def passes_once(self) -> None:
        """Runs the program once so that the pass cache holds its pass."""
        tools = Tools(runs=[b"1\n"], exe_bytes=b"exe one")
        r = self.go(tools)
        self.assertEqual((r.status, r.detail, len(tools.run_cmds)), ("PASS", "", 1))

    def again(self, exe_bytes=b"exe one", runs=(b"1\n",)):
        """Runs the program again with the pass cache; returns the result and how many runs it
        made."""
        tools = Tools(runs=list(runs), exe_bytes=exe_bytes)
        return self.go(tools), len(tools.run_cmds)

    def test_a_program_that_passed_is_neither_built_nor_run(self):
        """A program that passed is neither built nor run."""
        self.passes_once()
        tools = Tools(runs=[b"wrong\n"], exe_bytes=b"exe one")
        r = self.go(tools)
        self.assertEqual((r.status, r.detail), ("PASS", rlt.PASSED_BEFORE))
        self.assertEqual((len(tools.run_cmds), tools.compiles, tools.printed), (0, 0, 1))
        self.assertFalse((self.results / "g-p").exists())

    def test_the_same_build_inputs_from_another_executable_is_one_key(self):
        # Design D1 of testing-reset: the key is what the build reads, not the executable's bytes.
        """The same build inputs from another executable is one key."""
        tools = Tools(runs=[b"1\n"], exe_bytes=b"exe one", inputs=b"same")
        self.assertEqual(self.go(tools).detail, "")
        tools = Tools(runs=[b"1\n"], exe_bytes=b"exe two", inputs=b"same")
        self.assertEqual((self.go(tools).detail, tools.compiles), (rlt.PASSED_BEFORE, 0))
        tools = Tools(runs=[b"1\n"], exe_bytes=b"exe two", inputs=b"other")
        self.assertEqual((self.go(tools).detail, tools.compiles), ("", 1))

    def test_a_program_with_no_build_inputs_is_built_and_run(self):
        # `uncached` (_COMPILEDATE$): never served.
        """A program with no build inputs is built and run."""
        for _ in range(2):
            tools = Tools(runs=[b"1\n"], inputs=b"uncached")
            self.assertEqual((self.go(tools).detail, len(tools.run_cmds)), ("", 1))

    def test_an_external_program_is_never_served(self):
        """An external program is never served."""
        self.sidecar("external", b"sound: plays through the default device\n")
        for _ in range(2):
            tools = Tools(runs=[b"1\n"], exe_bytes=b"exe one")
            self.assertEqual(
                (self.go(tools).detail, len(tools.run_cmds), tools.printed), ("", 1, 0)
            )

    def test_another_executable_runs(self):
        """Another executable runs."""
        self.passes_once()
        r, runs = self.again(exe_bytes=b"exe two", runs=[b"2\n"])
        self.assertEqual(runs, 1)
        self.assert_fail(r, "result")

    def test_a_changed_expected_or_input_file_runs(self):
        """A changed expected or input file runs."""
        for ext, data in (
            ("output", b"2\n"),
            ("stdin", b"5\n"),
            ("normalize", b"x\ty\n"),
            ("noprompt", b"continue\n"),
        ):
            with self.subTest(ext):
                self.cache = Path(self.tmp.name) / f"passes-{ext}"
                self.sidecar("output", b"1\n")
                self.passes_once()
                self.sidecar(ext, data)
                self.assertEqual(self.again()[1], 1)
                (self.group / f"p.{ext}").unlink()

    def test_a_changed_added_or_renamed_data_file_runs(self):
        """A changed added or renamed data file runs."""
        folder = self.group / "p.files"
        folder.mkdir()
        (folder / "a.bin").write_bytes(b"one")
        self.passes_once()
        self.assertEqual(self.again()[1], 0)
        (folder / "a.bin").write_bytes(b"two")
        self.assertEqual(self.again()[1], 1)
        self.assertEqual(self.again()[1], 0)
        (folder / "b.bin").write_bytes(b"")
        self.assertEqual(self.again()[1], 1)
        (folder / "b.bin").rename(folder / "c.bin")
        self.assertEqual(self.again()[1], 1)
        # The same files under no folder at all are another run.
        shutil.rmtree(folder)
        self.assertEqual(self.again()[1], 1)

    def test_a_changed_source_runs(self):
        """A changed source runs."""
        self.passes_once()
        self.bas.write_bytes(b"PRINT 1 ' the same program, another file\n")
        self.assertEqual(self.again()[1], 1)

    def test_a_changed_screen_state_or_keys_file_runs(self):
        """A changed screen state or keys file runs."""
        self.sidecar("screen", b"state\n")
        tools = Tools(runs=[b"1\n"], states=[b"state\n"], exe_bytes=b"exe one")
        self.assertEqual(self.go(tools).status, "PASS")
        tools = Tools(runs=[b"1\n"], states=[b"state\n"], exe_bytes=b"exe one")
        self.assertEqual((self.go(tools).detail, len(tools.run_cmds)), (rlt.PASSED_BEFORE, 0))
        self.sidecar("keys", b"key enter\n")
        tools = Tools(runs=[b"1\n"], states=[b"state\n"], exe_bytes=b"exe one")
        self.go(tools)
        self.assertEqual(len(tools.run_cmds), 1)
        self.sidecar("screen", b"another\n")
        tools = Tools(runs=[b"1\n"], states=[b"state\n"], exe_bytes=b"exe one")
        self.assert_fail(self.go(tools), "screen")

    def test_a_failure_is_not_remembered(self):
        """A failure is not remembered."""
        r, runs = self.again(runs=[b"2\n"])
        self.assert_fail(r, "result")
        r, runs = self.again(runs=[b"2\n"])
        self.assertEqual(runs, 1)
        self.assert_fail(r, "result")

    def test_record_runs_and_remembers_nothing(self):
        """Record runs and remembers nothing."""
        self.passes_once()
        tools = Tools(runs=[b"1\n", b"1\n"], exe_bytes=b"exe one")
        self.go(tools, record=True)
        self.assertEqual(len(tools.run_cmds), 2)
        self.assertEqual(len(list(self.cache.iterdir())), 1)

    def test_without_the_option_every_program_runs(self):
        """Without the option every program runs."""
        self.passes_once()
        tools = Tools(runs=[b"1\n"], exe_bytes=b"exe one")
        self.run_test(tools)
        self.assertEqual(len(tools.run_cmds), 1)

    def test_a_served_program_adds_the_coverage_record_of_its_pass(self):
        # OpenSpec change merge-pass-cache, design D2: a run with the cache writes the same records.
        """With --coverage a pass keeps its run's record, and a second run serving it writes the same record."""
        first, second = Path(self.tmp.name) / "c1.txt", Path(self.tmp.name) / "c2.txt"
        tools = Tools(runs=[b"1\n"], exe_bytes=b"exe one", counts=b"coverage 2\nrecord\n")
        self.assertEqual(self.go(tools, coverage=first).detail, "")
        tools = Tools(runs=[b"wrong\n"], exe_bytes=b"exe one", counts=b"other\n")
        r = self.go(tools, coverage=second)
        self.assertEqual((r.status, r.detail, len(tools.run_cmds)), ("PASS", rlt.PASSED_BEFORE, 0))
        self.assertEqual(second.read_bytes(), first.read_bytes())
        self.assertEqual(second.read_bytes(), b"coverage 2\nrecord\n")
        self.assertEqual(
            [p.suffix for p in self.cache.iterdir()], [""], "no temporary file is left"
        )

    def test_a_pass_without_coverage_is_not_served_to_a_coverage_run(self):
        """A pass of an ordinary build is not served to a coverage build, nor the other way round."""
        self.passes_once()
        counts = Path(self.tmp.name) / "c.txt"
        tools = Tools(runs=[b"1\n"], exe_bytes=b"exe one", counts=b"record\n")
        self.assertEqual((self.go(tools, coverage=counts).detail, len(tools.run_cmds)), ("", 1))
        self.assertEqual(len(list(self.cache.iterdir())), 2)
        self.assertEqual(self.again()[1], 0)

    def test_an_ordinary_key_is_the_one_it_was(self):
        """Without --coverage the key takes no part more, so the passes of runs without it stay valid."""
        plain = SimpleNamespace(coverage=None)
        self.assertEqual(rlt.coverage_part(plain), [])
        self.assertEqual(
            rlt.pass_key(b"b", [b"x"] + rlt.coverage_part(plain)), rlt.pass_key(b"b", [b"x"])
        )
        self.passes_once()
        self.assertEqual([p.read_bytes() for p in self.cache.iterdir()], [b""])

    def test_a_refresh_serves_nothing_and_remembers_the_pass(self):
        """--pass-cache-refresh runs a program that passed before, and a run with the cache then serves it."""
        self.passes_once()
        tools = Tools(runs=[b"1\n"], exe_bytes=b"exe one")
        self.assertEqual(
            (self.go(tools, pass_cache_refresh=True).detail, len(tools.run_cmds)), ("", 1)
        )
        self.assertEqual(self.again()[1], 0)

    def test_a_refresh_removes_the_pass_of_a_program_that_fails(self):
        """A program that fails under --pass-cache-refresh loses its pass: a later run with the cache runs it."""
        self.passes_once()
        tools = Tools(runs=[b"2\n"], exe_bytes=b"exe one")
        self.assert_fail(self.go(tools, pass_cache_refresh=True), "result")
        self.assertEqual(list(self.cache.iterdir()), [])
        r, runs = self.again(runs=[b"2\n"])
        self.assertEqual(runs, 1)
        self.assert_fail(r, "result")


class ScreenProgram(CorpusFixture):
    """corpus_test for a program with a .screen file (spec testing/screen-state)."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        super().setUp()
        self.sidecar("output", b"")
        self.screen = self.sidecar("screen", STATE)

    def test_equal_state_passes(self):
        """Equal state passes."""
        tools = Tools(states=[STATE.replace(b"\n", b"\r\n")])
        r = self.run_test(tools)
        self.assertEqual(r.status, "PASS", r.detail)
        flag = [a for a in tools.compile_cmd if a.startswith("-f:ExtraLinkerFlags=")]
        self.assertEqual(len(flag), 1, tools.compile_cmd)
        self.assertTrue(flag[0].endswith("/tools/screen/screen_state.cpp"), flag)
        self.assertEqual(
            tools.run_envs[0]["QB64_SCREEN_STATE"], str(self.results / "g-p-run1-screen.txt")
        )
        self.assertNotIn("QB64_SCREEN_KEYS", tools.run_envs[0])

    @unittest.skipUnless(os.name == "nt", "the helper and its desktop are Windows only")
    def test_a_screen_program_runs_on_a_hidden_desktop_unless_windows_are_asked_for(self):
        """A screen program runs on a hidden desktop unless windows are asked for."""
        with mock.patch.dict(os.environ, {"QB64RUST_SHOW_WINDOWS": ""}):
            tools = Tools(states=[STATE])
            self.assertEqual(self.run_test(tools).status, "PASS")
            self.assertIn("--hidden-desktop", tools.run_cmds[0])
        with mock.patch.dict(os.environ, {"QB64RUST_SHOW_WINDOWS": "1"}):
            tools = Tools(states=[STATE])
            self.assertEqual(self.run_test(tools).status, "PASS")
            self.assertNotIn("--hidden-desktop", tools.run_cmds[0])

    def test_a_program_without_screen_gets_neither_the_flag_nor_the_variable(self):
        """A program without screen gets neither the flag nor the variable."""
        self.screen.unlink()
        tools = Tools(states=[STATE])
        self.assertEqual(self.run_test(tools).status, "PASS")
        self.assertFalse([a for a in tools.compile_cmd if "ExtraLinkerFlags" in a])
        self.assertNotIn("QB64_SCREEN_STATE", tools.run_envs[0])
        self.assertNotIn("--hidden-desktop", tools.run_cmds[0])

    def test_a_different_state_fails_and_is_kept(self):
        """A different state fails and is kept."""
        other = STATE.replace(b"display 0", b"display 1")
        r = self.run_test(Tools(states=[other]))
        self.assert_fail(r, "screen", "differs from .screen")
        self.assertEqual((self.results / "g-p-run1-screen.txt").read_bytes(), other)

    def test_the_output_is_still_compared(self):
        """The output is still compared."""
        self.assert_fail(self.run_test(Tools(runs=[b"x\n"], states=[STATE])), "result")

    def test_no_state_written_fails(self):
        """No state written fails."""
        self.assert_fail(self.run_test(Tools()), "screen", "no screen state written")

    def test_a_state_left_by_an_earlier_run_does_not_count(self):
        """A state left by an earlier run does not count."""
        (self.results / "g-p-run1-screen.txt").write_bytes(STATE)
        self.assert_fail(self.run_test(Tools()), "screen", "no screen state written")

    def test_keys_are_a_copy_beside_the_results(self):
        """Keys are a copy beside the results."""
        self.sidecar("keys", b"text a\nkey enter\n")
        tools = Tools(states=[STATE])
        self.assertEqual(self.run_test(tools).status, "PASS")
        copy = self.results / "g-p-keys.txt"
        self.assertEqual(copy.read_bytes(), b"text a\nkey enter\n")
        self.assertEqual(tools.run_envs[0]["QB64_SCREEN_KEYS"], str(copy))

    def test_screen_beside_err_or_norun_is_an_error_in_the_test(self):
        """Screen beside err or norun is an error in the test."""
        (self.group / "p.output").unlink()
        self.sidecar("norun", b"why\n")
        self.assert_fail(self.run_test(Tools()), "expected", ".screen beside .norun")
        (self.group / "p.norun").unlink()
        self.sidecar("err", b"Syntax error\n")
        self.assert_fail(self.run_test(Tools(rc=1, exe=False)), "expected", ".screen beside .err")

    def test_keys_without_screen_is_an_error_in_the_test(self):
        """Keys without screen is an error in the test."""
        self.screen.unlink()
        self.sidecar("keys", b"text a\n")
        tools = Tools()
        self.assert_fail(self.run_test(tools), "expected", ".keys without .screen")
        self.assertEqual(tools.compile_cmd, [])

    def test_a_screen_program_that_does_not_compile_is_never_recorded_as_an_error(self):
        """A screen program that does not compile is never recorded as an error."""
        tools = Tools(rc=1, compile_out=b"Syntax error\r\n", exe=False)
        r = self.run_test(tools, qb64="qb64pe.exe", record=True)
        self.assert_fail(r, "compile", "exit code 1")
        self.assertFalse((self.group / "p.err").exists())

    def test_record_writes_the_state_of_two_equal_runs(self):
        """Record writes the state of two equal runs."""
        self.screen.write_bytes(b"")
        (self.group / "p.output").unlink()
        r = self.run_test(Tools(states=[STATE, STATE]), qb64="qb64pe.exe", record=True)
        self.assertEqual(
            (r.status, r.detail), ("PASS", "recorded new p.output; recorded new p.screen")
        )
        self.assertEqual(self.screen.read_bytes(), STATE)

    def test_record_reports_a_changed_state(self):
        """Record reports a changed state."""
        other = STATE.replace(b"pages 1", b"pages 2")
        r = self.run_test(Tools(states=[other]), qb64="qb64pe.exe", record=True)
        self.assertEqual((r.status, r.detail), ("PASS", "warning: p.screen changed"))
        self.assertEqual(self.screen.read_bytes(), other)

    def test_record_refuses_two_different_states(self):
        """Record refuses two different states."""
        other = STATE.replace(b"pages 1", b"pages 2")
        r = self.run_test(Tools(states=[STATE, other]), qb64="qb64pe.exe", record=True)
        self.assert_fail(r, "record", "screen states of the two runs differ")
        self.assertEqual(self.screen.read_bytes(), STATE)

    def test_record_refuses_a_run_without_a_state(self):
        """Record refuses a run without a state."""
        r = self.run_test(Tools(states=[STATE, None]), qb64="qb64pe.exe", record=True)
        self.assert_fail(r, "screen", "no screen state written")

    def test_a_blank_in_the_path_of_the_state_file_is_refused(self):
        """A blank in the path of the state file is refused."""
        with mock.patch.object(rlt, "SCREEN_STATE_SOURCE", Path("my repo/screen_state.cpp")):
            self.assert_fail(self.run_test(Tools(states=[STATE])), "screen", "a blank in the path")


class Scripts(CorpusFixture):
    """The scripts of a screen program, <name>.<script>.keys (spec testing/screen-state, "Scripts of a
    screen program"), --full-states and --coverage."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        super().setUp()
        self.sidecar("output", b"")
        self.sidecar("screen", STATE)
        self.script = self.group / "p.s1.bas"  # the test of script s1; no such file
        self.sidecar("s1.keys", b"text a\n")
        self.sidecar("s1.output", b"")

    def test_a_script_is_a_test_judged_by_its_own_files(self):
        """A script is a test judged by its own files."""
        self.sidecar("s1.screen", STATE)
        tools = Tools(states=[STATE])
        r = self.run_test(tools, bas=self.script)
        self.assertEqual((r.status, r.test), ("PASS", "g/p.s1"), r.detail)
        self.assertIn("p.bas", tools.compile_cmd)
        self.assertEqual((self.results / "g-p.s1-keys.txt").read_bytes(), b"text a\n")
        other = STATE.replace(b"display 0", b"display 1")
        self.assert_fail(self.run_test(Tools(states=[other]), bas=self.script), "screen")

    def test_a_script_without_its_screen_file(self):
        # The spec's scenario: that test fails at stage "expected", and the program's own test runs.
        """A script without its screen file."""
        r = self.run_test(Tools(states=[STATE]), bas=self.script)
        self.assert_fail(r, "expected", "p.s1.screen")
        self.assertEqual(self.run_test(Tools(states=[STATE])).status, "PASS")

    def test_record_writes_a_new_scripts_screen(self):
        """Record writes a new scripts screen."""
        (self.group / "p.s1.output").unlink()
        r = self.run_test(
            Tools(states=[STATE, STATE]), qb64="qb64pe.exe", record=True, bas=self.script
        )
        self.assertEqual(
            (r.status, r.detail), ("PASS", "recorded new p.s1.output; recorded new p.s1.screen")
        )
        self.assertEqual((self.group / "p.s1.screen").read_bytes(), STATE)

    def test_the_tests_of_a_program_share_one_build(self):
        # The spec's scenario "One build, two scripts".
        """The tests of a program share one build."""
        self.sidecar("s1.screen", STATE)
        self.sidecar("s2.keys", b"text b\n")
        self.sidecar("s2.output", b"")
        self.sidecar("s2.screen", STATE)
        tools = Tools(states=[STATE], exe_bytes=b"exe")
        builds = rlt.SharedBuilds()
        tests = rlt.corpus_tests(self.corpus, "*.bas")
        self.assertEqual([t.name for t in tests], ["p.bas", "p.s1.bas", "p.s2.bas"])
        results = [self.run_test(tools, bas=t, builds=builds) for t in tests]
        self.assertEqual(
            [(r.status, r.test) for r in results],
            [("PASS", "g/p"), ("PASS", "g/p.s1"), ("PASS", "g/p.s2")],
        )
        self.assertEqual(tools.compiles, 1)
        # Without the shared builds (one test alone), each test builds.
        self.run_test(tools, bas=self.script)
        self.assertEqual(tools.compiles, 2)

    def test_glob_and_lists_take_the_test_name(self):
        """Glob and lists take the test name."""

        def names(pattern):
            return [t.name for t in rlt.corpus_tests(self.corpus, pattern)]

        self.assertEqual(names("p.bas"), ["p.bas"])
        self.assertEqual(names("p.s*.bas"), ["p.s1.bas"])
        lst = self.corpus / "pass.list"
        lst.write_text("g/p\ng/p.s1\n", encoding="utf-8")
        self.assertEqual(
            rlt.load_list(lst, self.corpus), {self.bas.resolve(), self.script.resolve()}
        )
        lst.write_text("g/p.s9\n", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "no program g/p.s9.bas"):
            rlt.load_list(lst, self.corpus)
        self.assertEqual(rlt.result_key("corpus", self.script, self.corpus), ("corpus", "g/p.s1"))

    def test_a_scripts_inputs_hold_its_program(self):
        """A scripts inputs hold its program."""
        inputs = {p.name for p in rlt.program_inputs("corpus", self.script)}
        self.assertEqual(inputs, {"p.s1.keys", "p.s1.output", "p.bas"})

    def test_the_pass_cache_reads_the_programs_source(self):
        """The pass cache reads the programs source."""
        self.sidecar("s1.screen", STATE)
        cache = Path(self.tmp.name) / "passes"

        def runs():
            tools = Tools(states=[STATE], exe_bytes=b"exe")
            self.assertEqual(self.run_test(tools, bas=self.script, pass_cache=cache).status, "PASS")
            return len(tools.run_cmds)

        self.assertEqual(runs(), 1)
        self.assertEqual(runs(), 0)
        self.bas.write_bytes(b"PRINT 2\n")
        self.assertEqual(runs(), 1)

    def test_full_states_for_one_test(self):
        """Full states for one test."""
        self.sidecar("s1.screen", STATE)
        tools = Tools(states=[STATE])
        r = self.run_test(tools, bas=self.script, full_states="g/p.s1")
        self.assert_fail(r, "screen", "--full-states: the states are in g-p.s1-run1-screen.txt")
        self.assertEqual(tools.run_envs[0]["QB64_SCREEN_DIGEST_AS_STATE"], "1")
        tools = Tools(states=[STATE])
        self.assertEqual(self.run_test(tools, full_states="g/p.s1").status, "PASS")
        self.assertNotIn("QB64_SCREEN_DIGEST_AS_STATE", tools.run_envs[0])

    def test_coverage_builds_with_the_option_and_appends_each_runs_counts(self):
        """Coverage builds with the option and appends each runs counts."""
        self.sidecar("s1.screen", STATE)
        counts = Path(self.tmp.name) / "counts.txt"
        for bas, record in ((self.bas, b"one\n"), (self.script, b"two\n")):
            tools = Tools(states=[STATE], counts=record)
            self.assertEqual(self.run_test(tools, bas=bas, coverage=counts).status, "PASS")
            self.assertIn("--coverage", tools.compile_cmd)
        self.assertEqual(counts.read_bytes(), b"one\ntwo\n")
        tools = Tools(states=[STATE], counts=b"x\n")
        self.run_test(tools)
        self.assertNotIn("--coverage", tools.compile_cmd)
        self.assertNotIn("QB64RUST_COVERAGE", tools.run_envs[0])

    def test_trace_values_builds_with_the_option_and_appends_each_runs_record(self):
        # --trace-values (OpenSpec change value-trace, task 2.6): as --coverage, and the two combine.
        """Trace values builds with the option and appends each runs record."""
        self.sidecar("s1.screen", STATE)
        counts = Path(self.tmp.name) / "counts.txt"
        values = Path(self.tmp.name) / "values.txt"
        for bas, record in ((self.bas, b"one\n"), (self.script, b"two\n")):
            tools = Tools(states=[STATE], values=record, counts=b"c\n")
            r = self.run_test(tools, bas=bas, trace_values=values, coverage=counts)
            self.assertEqual(r.status, "PASS")
            self.assertIn("--trace-values", tools.compile_cmd)
            self.assertIn("--coverage", tools.compile_cmd)
            self.assertNotEqual(
                tools.run_envs[0]["QB64RUST_TRACE"], tools.run_envs[0]["QB64RUST_COVERAGE"]
            )
        self.assertEqual(values.read_bytes(), b"one\ntwo\n")
        self.assertEqual(counts.read_bytes(), b"c\nc\n")
        tools = Tools(states=[STATE], values=b"x\n")
        self.run_test(tools)
        self.assertNotIn("--trace-values", tools.compile_cmd)
        self.assertNotIn("QB64RUST_TRACE", tools.run_envs[0])

    def test_without_call_stacks(self):
        """Without call stacks."""
        on, off = SimpleNamespace(call_trace=True), SimpleNamespace()
        text = (
            b"x\nCall stack:\n  SUB a (p.bas:2)\n  FUNCTION f& (p.bas:9)\n  ... 978 more ...\n"
            b"  Error handler (p.bas:4)\n  Main module, GOSUB (p.bas:3)\n  Main module (p.bas:1)\n"
            b"  then\ny\n  z\n"
        )
        # The program's own `  then` right after the block stays (`slice\s19_header_errors`).
        self.assertEqual(rlt.without_call_stacks(on, text), b"x\n  then\ny\n  z\n")
        self.assertEqual(rlt.without_call_stacks(off, text), text)
        self.assertEqual(rlt.instrument_flags(on), ["--call-trace"])
        self.assertEqual(rlt.instrument_flags(off), [])

    def test_trace_values_leaves_out_the_record_of_a_run_that_timed_out(self):
        """Trace values leaves out the record of a run that timed out."""
        self.sidecar("s1.screen", STATE)
        values = Path(self.tmp.name) / "values.txt"
        tools = Tools(states=[STATE], values=b"trace 1\nfile", run_times_out=True)
        self.assert_fail(self.run_test(tools, bas=self.bas, trace_values=values), "run", "timeout")
        self.assertFalse(values.exists())

    def test_coverage_leaves_out_the_counts_of_a_run_that_timed_out(self):
        # A run killed by the timeout may have been writing its record: half a record would stop the merge.
        """Coverage leaves out the counts of a run that timed out."""
        self.sidecar("s1.screen", STATE)
        counts = Path(self.tmp.name) / "counts.txt"
        tools = Tools(states=[STATE], counts=b"coverage 1\nfile", run_times_out=True)
        self.assert_fail(self.run_test(tools, bas=self.bas, coverage=counts), "run", "timeout")
        self.assertFalse(counts.exists())


class VerificationText(unittest.TestCase):
    """verification_text: the text of <name>.out.txt, written by the recorder and built by the compare."""

    def test_the_folder_is_masked_in_any_spelling(self):
        """The folder is masked in any spelling."""
        folder = Path("Work/Some Folder/verification")
        out = b"work\\some folder\\VERIFICATION/v.exe and Work/Some Folder//verification x\r\n"
        self.assertEqual(
            rlt.verification_text(out, 0, False, folder),
            b"<verification>/v.exe and <verification> x\r\nexit=0\n",
        )

    def test_exit_codes_as_git_bash_reports_them(self):
        """Exit codes as git bash reports them."""
        self.assertEqual(rlt.verification_text(b"", 0xC0000005, False, Path("x")), b"exit=139\n")
        self.assertEqual(rlt.verification_text(b"a\n", 256 + 3, False, Path("x")), b"a\nexit=3\n")

    def test_a_timeout(self):
        """A timeout."""
        self.assertEqual(
            rlt.verification_text(b"Press", None, True, Path("x")),
            b"Press(timed out after 60 s)\nexit=124\n",
        )


class VerificationSupport(unittest.TestCase):
    """Tests of verification support."""

    def test_family_numbers(self):
        """Family numbers."""
        self.assertEqual(rlt.family("v16_m8_a"), "v16")
        self.assertEqual(rlt.family("v37c.a"), "v37")
        self.assertEqual(rlt.family("v02b_idiv_zero"), "v02")
        self.assertEqual(rlt.family("V44_files"), "v44")
        self.assertIsNone(rlt.family("cp437_all_bytes.bin"))

    def test_the_family_and_no_family_without_programs_records_or_scripts(self):
        """The family and no family without programs records or scripts."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in (
                "v16_inc/a.bi",
                "v16_y.bi",
                "v16_p.bas",
                "v16_p.out.txt",
                "v16_p.exe",
                "v16_p.exe.qb64rust/x.cpp",
                "v16_p.stdin",
                "v16_p.noprompt",
                "v16_names.py",
                "v160_z.bi",
                "v17_z.bi",
                "cp437_all_bytes.bin",
                "README.md",
                "run.sh",
                "__pycache__/x.pyc",
                "qb45/q45_p.bas",
                "qb45/q45_p.qb45.txt",
            ):
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_bytes(b"")
            got = [p.name for p in rlt.verification_support(root, "v16_m8_a")]
            self.assertEqual(got, ["cp437_all_bytes.bin", "v16_inc", "v16_y.bi"])
            # Another family's item that the source names comes too.
            (root / "v16_m8_a.bas").write_bytes(b"$EXEICON:'./V17_Z.bi'\n")
            got = [p.name for p in rlt.verification_support(root, "v16_m8_a")]
            self.assertEqual(got, ["cp437_all_bytes.bin", "v16_inc", "v16_y.bi", "v17_z.bi"])


class VerificationFixture(unittest.TestCase):
    """One program v99_p of a verification folder in a scratch folder, and the compare run on it."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.addCleanup(self.tmp.cleanup)
        self.root, self.results, self.lists = (
            base / "verification",
            base / "results",
            base / "lists",
        )
        for d in (self.root, self.results, self.lists):
            d.mkdir()
        self.bas = self.root / "v99_p.bas"
        self.bas.write_bytes(b"PRINT 1\n")
        patch = mock.patch.object(rlt, "VERIFICATION_LISTS", self.lists)
        patch.start()
        self.addCleanup(patch.stop)
        # The merge on GitHub sets it for the whole job; with it, Mesa's DLLs would land beside the program.
        env = mock.patch.dict(os.environ)
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop(mesa_dlls.OPENGL_DIR_VAR, None)
        rlt.support_items.cache_clear()
        self.addCleanup(rlt.support_items.cache_clear)

    def recorded(self, data: bytes) -> None:
        """Writes the program's recorded output."""
        (self.root / "v99_p.out.txt").write_bytes(data)

    def sidecar(self, kind: str, data: bytes) -> None:
        """Writes a sidecar of the program into the list folder of its kind."""
        path = self.lists / kind / f"v99_p.{kind}"
        path.parent.mkdir(exist_ok=True)
        path.write_bytes(data)

    def run_test(
        self, tools: Tools, pass_cache=None, coverage=None, platform=None, trace_values=None
    ):
        """Runs the program as a verification test with the fake tools and the given options."""
        rlt.support_items.cache_clear()
        args = SimpleNamespace(
            qb64=Path("qb64rust.exe"),
            pass_cache=pass_cache,
            coverage=coverage,
            platform=platform,
            trace_values=trace_values,
        )
        with mock.patch.object(rlt, "run_proc", tools):
            return rlt.run_suite_test(
                "verification",
                self.bas,
                args=args,
                results=self.results,
                qb_root=self.results,
                corpus_root=self.results,
                known={},
            )[0]

    def record(self, tools, clone: Path, platform=None):
        """Records the program with the fake old compiler in the clone."""
        args = SimpleNamespace(qb64=Path("qb64pe.exe"), platform=platform)
        with mock.patch.object(rlt, "run_proc", tools):
            return rlt.run_suite_test(
                "verification",
                self.bas,
                args=args,
                results=self.results,
                qb_root=clone,
                corpus_root=self.results,
                known={},
            )[0]

    def assert_fail(self, r, stage: str, detail: str = ""):
        """Asserts that the result failed at the stage, its detail holding `detail`."""
        self.assertEqual((r.status, r.stage), ("FAIL", stage), r.detail)
        self.assertIn(detail, r.detail)

    def snapshot(self) -> dict:
        """The bytes of every file under the fixture's root, by path."""
        return {p: p.read_bytes() for p in sorted(self.root.rglob("*")) if p.is_file()}


class VerificationCompare(VerificationFixture):
    """verification_compare: every rule of the compare (spec testing/verification-suite)."""

    def test_a_rejection_by_both_passes(self):
        """A rejection by both passes."""
        self.recorded(b"(not compiled)\n")
        r = self.run_test(Tools(rc=1, compile_out=b"p.bas:1:1: error: x\n1 error\n", exe=False))
        self.assertEqual(
            (r.status, r.kind, r.suite, r.test), ("PASS", "error", "verification", "v99_p")
        )
        self.assertFalse((self.results / "v99_p").exists())

    def test_a_rejection_with_only_marked_errors_fails(self):
        """A rejection with only marked errors fails."""
        self.recorded(b"(not compiled)\r\n")
        tools = Tools(rc=1, compile_out=b"2 errors (2 not supported yet)\n", exe=False)
        self.assert_fail(
            self.run_test(tools), "error result", "only errors marked not supported yet"
        )

    def test_a_program_the_old_compiler_rejected_must_not_build(self):
        """A program the old compiler rejected must not build."""
        self.recorded(b"(not compiled)\n")
        self.assert_fail(self.run_test(Tools()), "compile", "the old compiler rejected it")
        tools = Tools(rc=1, compile_out=b"1 error\n", exe=True)
        self.assert_fail(self.run_test(tools), "exe exists")

    def rejected_on(self, line: bytes, out: bytes, lines_list: str | None = None):
        """The compare of a program QB64pe rejected with `line` in its .compile.txt, the new compiler printing `out`."""
        self.recorded(b"(not compiled)\n")
        (self.root / "v99_p.compile.txt").write_bytes(
            b"\nmessage\nCaused by (or after):\n" + line + b"\nexit=1\n"
        )
        if lines_list is not None:
            (self.lists / "lines.list").write_text(lines_list, encoding="utf-8")
        return self.run_test(Tools(rc=1, compile_out=out, exe=False))

    def test_a_rejection_on_qb64pe_s_line_passes(self):
        """A rejection on qb64pe s line passes."""
        r = self.rejected_on(b"LINE 6:PRINT a", b"v99_p.bas:6:8: error: x\n1 error\n")
        self.assertEqual((r.status, r.detail), ("PASS", ""))

    def test_a_rejection_on_another_line_fails(self):
        """A rejection on another line fails."""
        r = self.rejected_on(b"LINE 6:PRINT a", b"v99_p.bas:7:1: error: x\n1 error\n")
        self.assert_fail(r, "error line", "QB64pe names line 6, the earliest error is on line 7")

    def test_an_earlier_error_printed_later_fails(self):
        """An earlier error printed later fails."""
        out = b"v99_p.bas:7:1: error: x\nv99_p.bas:3:1: error: y\n2 errors\n"
        self.assert_fail(
            self.rejected_on(b"LINE 7:", out), "error line", "the earliest error is on line 3"
        )

    def test_a_rejection_only_in_an_included_file_fails(self):
        """A rejection only in an included file fails."""
        r = self.rejected_on(b"LINE 3:", b"v99_inc/a.bi:3:1: error: x\n1 error\n")
        self.assert_fail(r, "error line", "QB64pe names line 3, no unmarked error in v99_p.bas")

    def test_no_line_recorded_passes_on_any_rejection(self):
        """No line recorded passes on any rejection."""
        r = self.rejected_on(b"C++ compilation failed", b"v99_p.bas:9:1: error: x\n1 error\n")
        self.assertEqual(r.status, "PASS", r.detail)

    def test_qb64pe_s_error_in_an_included_file_is_not_compared(self):
        """Qb64pe s error in an included file is not compared."""
        msg = b"File a.bi not found in line 2 of <verification>\\v99_inc/x.bi included\nLINE 5:"
        r = self.rejected_on(msg, b"v99_inc/x.bi:2:1: error: x\n1 error\n")
        self.assertEqual(r.status, "PASS", r.detail)

    def test_an_exception_of_lines_list(self):
        """An exception of lines list."""
        listed = "# exceptions\nv99_p\t3\tthe line the block opens\n"
        kept = self.rejected_on(b"LINE 9:", b"v99_p.bas:3:1: error: x\n1 error\n", listed)
        self.assertEqual((kept.status, kept.detail), ("PASS", ""))
        moved = self.rejected_on(b"LINE 9:", b"v99_p.bas:5:1: error: x\n1 error\n", listed)
        self.assert_fail(
            moved, "error line", "lines.list gives line 3, the earliest error is on line 5"
        )
        unneeded = self.rejected_on(b"LINE 9:", b"v99_p.bas:9:1: error: x\n1 error\n", listed)
        self.assertEqual((unneeded.status, unneeded.detail), ("PASS", rlt.LINES_NOT_NEEDED))
        # A recording that names no line compares none, so the row is never used.
        unused = self.rejected_on(b"LINE 0:", b"v99_p.bas:3:1: error: x\n1 error\n", listed)
        self.assertEqual((unused.status, unused.detail), ("PASS", rlt.LINES_NOT_NEEDED))

    def test_equal_output_passes_and_the_work_folder_goes(self):
        """Equal output passes and the work folder goes."""
        self.recorded(b"1\n\nexit=0\n")
        tools = Tools(runs=[b"1\r\n\r\n"])
        r = self.run_test(tools)
        self.assertEqual((r.status, r.kind), ("PASS", "output"), r.detail)
        self.assertFalse((self.results / "v99_p").exists())
        self.assertEqual(
            tools.compile_cmd[:8],
            ["qb64rust.exe", "-x", "-q", "-m", "--fixes", "off", "--no-settings", "v99_p.bas"],
        )
        self.assertNotIn("--include-root", tools.compile_cmd)

    def test_a_fixed_sidecar_runs_the_program_again_with_the_fixes_on(self):
        # tests/verification/fixed/<name>.out.txt (OpenSpec change fixes-switch, design D4): a second build with
        # --fixes on in a folder of its own, compared with the sidecar, reported as "<name> [fixes on]".
        """A fixed sidecar runs the program again with the fixes on."""
        self.recorded(b"1\nexit=0\n")
        self.sidecar("divergences", b"")
        fixed = self.lists / "fixed" / "v99_p.out.txt"
        fixed.parent.mkdir()
        fixed.write_bytes(b"2\nexit=0\n")
        rlt.support_items.cache_clear()
        args = SimpleNamespace(qb64=Path("qb64rust.exe"), pass_cache=None, coverage=None)

        def run(tools):
            with mock.patch.object(rlt, "run_proc", tools):
                return rlt.run_suite_test(
                    "verification",
                    self.bas,
                    args=args,
                    results=self.results,
                    qb_root=self.results,
                    corpus_root=self.results,
                    known={},
                )

        tools = Tools(runs=[b"1\r\n", b"2\r\n"])
        out = run(tools)
        self.assertEqual(
            [(r.test, r.status) for r in out], [("v99_p", "PASS"), ("v99_p [fixes on]", "PASS")]
        )
        self.assertEqual(tools.compile_cmd[4:6], ["--fixes", "on"])
        self.assertTrue(
            tools.compile_cmd[tools.compile_cmd.index("-o") + 1].endswith(f"v99_p{rlt.EXE}")
        )
        self.assertIn("v99_p.fixed", tools.compile_cmd[tools.compile_cmd.index("-o") + 1])
        out = run(Tools(runs=[b"1\r\n", b"1\r\n"]))
        self.assertEqual([r.status for r in out], ["PASS", "FAIL"])
        self.assertEqual(out[1].stage, "result")

    def test_coverage_builds_with_the_option_and_appends_the_runs_counts(self):
        # --coverage for the verification suite (m4-coverage-review, design D3): as for a corpus program.
        """Coverage builds with the option and appends the runs counts."""
        self.recorded(b"1\n\nexit=0\n")
        counts = Path(self.tmp.name) / "counts.txt"
        tools = Tools(runs=[b"1\r\n\r\n"], counts=b"one\n")
        self.assertEqual(self.run_test(tools, coverage=counts).status, "PASS")
        self.assertIn("--coverage", tools.compile_cmd)
        tools = Tools(runs=[b"1\r\n\r\n"], counts=b"two\n")
        self.run_test(tools, coverage=counts)
        self.assertEqual(counts.read_bytes(), b"one\ntwo\n")
        tools = Tools(runs=[b"1\r\n\r\n"], counts=b"x\n")
        self.run_test(tools)
        self.assertNotIn("--coverage", tools.compile_cmd)
        self.assertNotIn("QB64RUST_COVERAGE", tools.run_envs[0])

    def test_trace_values_builds_with_the_option_and_appends_the_runs_record(self):
        # --trace-values for the verification suite (OpenSpec change value-trace, task 2.6).
        """Trace values builds with the option and appends the runs record."""
        self.recorded(b"1\n\nexit=0\n")
        values = Path(self.tmp.name) / "values.txt"
        for record in (b"one\n", b"two\n"):
            tools = Tools(runs=[b"1\r\n\r\n"], values=record)
            self.assertEqual(self.run_test(tools, trace_values=values).status, "PASS")
            self.assertIn("--trace-values", tools.compile_cmd)
        self.assertEqual(values.read_bytes(), b"one\ntwo\n")
        tools = Tools(runs=[b"1\r\n\r\n"], values=b"x\n")
        self.run_test(tools)
        self.assertNotIn("--trace-values", tools.compile_cmd)
        self.assertNotIn("QB64RUST_TRACE", tools.run_envs[0])

    def test_different_output_fails_and_the_work_folder_stays(self):
        """Different output fails and the work folder stays."""
        self.recorded(b"1\nexit=0\n")
        r = self.run_test(Tools(runs=[b"2\r\n"]))
        self.assert_fail(r, "result", "line 1: recorded b'1', got b'2'")
        self.assertTrue((self.results / "v99_p" / "v99_p.bas").is_file())

    def test_a_different_exit_code_fails(self):
        """A different exit code fails."""
        self.recorded(b"1\nexit=0\n")
        self.assert_fail(self.run_test(Tools(runs=[b"1\n"], run_rc=3)), "result", "exit=3")
        self.recorded(b"exit=139\n")
        self.assertEqual(self.run_test(Tools(runs=[b""], run_rc=0xC0000005)).status, "PASS")

    def test_d012_reads_a_recorded_exit_0_as_1(self):
        # testing/golden-corpus "The exit code of D-012", "A recording of an untrapped error" (basic-unit-tests,
        # design D2): no .divergences sidecar.
        """D012 reads a recorded exit 0 as 1."""
        self.recorded(b"1\nRuntime error\nexit=0\n")
        r = self.run_test(Tools(runs=[b"1\r\nRuntime error\r\n"], run_rc=1, trace=b"D-012\n"))
        self.assertEqual(r.status, "PASS", r.detail)
        self.assert_fail(
            self.run_test(Tools(runs=[b"1\nRuntime error\n"], run_rc=1)), "result", "exit=1"
        )
        self.assert_fail(
            self.run_test(Tools(runs=[b"1\nRuntime error\n"], run_rc=0, trace=b"D-012\n")),
            "result",
            "exit=0",
        )

    def test_a_recording_with_the_old_compiler_keeps_exit_0(self):
        # The same requirement, "Recording with the old compiler".
        """A recording with the old compiler keeps exit 0."""
        clone = self.results / "clone"
        (clone / "internal" / "temp").mkdir(parents=True)
        r = self.record(Tools(runs=[b"Runtime error\r\n"], run_rc=0, trace=b"D-012\n"), clone)
        self.assertEqual((r.status, r.kind), ("PASS", "recorded"), r.detail)
        self.assertTrue((self.root / "v99_p.out.txt").read_bytes().endswith(b"exit=0\n"))

    def test_a_timeout_on_both_sides_passes(self):
        """A timeout on both sides passes."""
        self.recorded(b"Press any key(timed out after 60 s)\nexit=124\n")
        r = self.run_test(Tools(runs=[b"Press any key"], run_times_out=True))
        self.assertEqual(r.status, "PASS", r.detail)
        self.assert_fail(self.run_test(Tools(runs=[b"Press any key"])), "result")
        self.recorded(b"exit=0\n")
        self.assert_fail(self.run_test(Tools(runs=[b""], run_times_out=True)), "result")

    def test_nothing_recorded_fails(self):
        """Nothing recorded fails."""
        tools = Tools()
        self.assert_fail(self.run_test(tools), "expected", "nothing recorded to compare")
        self.assertEqual(tools.compile_cmd, [])

    def test_the_folders_short_spelling_is_masked_too(self):
        # FILES prints the 8.3 form of a folder (verification/v58_s02_files); on a volume without short names
        # there is nothing to mask.
        """The folders short spelling is masked too."""
        folder = self.results / "verification-long-name"
        folder.mkdir()
        short = mask.short_path(folder)
        if short is None:
            self.skipTest("no 8.3 names on this volume")
        self.assertNotEqual(short.lower(), str(folder).lower())
        sep = chr(92)
        text = f"{short}{sep}v58_fil{sep}\nx {folder}{sep}y\n".encode()
        want = f"<verification>{sep}v58_fil{sep}\nx <verification>{sep}y\n".encode()
        self.assertEqual(mask.mask_folder(text, folder), want)

    def test_the_run_folder_is_masked(self):
        """The run folder is masked."""
        self.recorded(b"<verification>/v99_p.exe\nexit=0\n")
        work = str(self.results / "v99_p").upper().replace("\\", "/")
        r = self.run_test(Tools(runs=[f"{work}/v99_p.exe\r\n".encode()]))
        self.assertEqual(r.status, "PASS", r.detail)

    def test_root_files_are_under_an_include_root_of_their_own(self):
        """Root files are under an include root of their own."""
        self.recorded(b"1\nexit=0\n")
        (self.root / "v99_files").mkdir()
        (self.root / "v99_files" / "t.txt").write_bytes(b"t")
        (self.root / "v99_p.root").write_bytes(b"v99_files/t.txt\n")
        tools = Tools(runs=[b"2\n"])
        self.assert_fail(self.run_test(tools), "result")
        work = self.results / "v99_p"
        self.assertEqual((work / "root" / "v99_files" / "t.txt").read_bytes(), b"t")
        i = tools.compile_cmd.index("--include-root")
        self.assertEqual(tools.compile_cmd[i + 1], str(work / "root"))
        self.assertFalse((work / "v99_p.root").exists())

    def test_the_support_files_and_sidecars_are_copied(self):
        """The support files and sidecars are copied."""
        self.recorded(b"1\nexit=0\n")
        for name, data in (
            ("v99_inc/a.bi", b"a"),
            ("v99_y.bi", b"y"),
            ("v98_z.bi", b"z"),
            ("cp437_all_bytes.bin", b"c"),
            ("v99_p.stdin", b"42\r\n"),
            ("v99_p.noprompt", b"continue\n"),
            ("v99_q.stdin", b"q"),
        ):
            (self.root / name).parent.mkdir(exist_ok=True)
            (self.root / name).write_bytes(data)
        tools = Tools(runs=[b"2\n"])
        self.assert_fail(self.run_test(tools), "result")
        work = self.results / "v99_p"
        self.assertEqual(
            sorted(p.relative_to(work).as_posix() for p in work.rglob("*") if p.is_file()),
            sorted(
                [
                    "cp437_all_bytes.bin",
                    "v99_inc/a.bi",
                    "v99_p.bas",
                    f"v99_p{rlt.EXE}",
                    "v99_p.noprompt",
                    "v99_p.stdin",
                    "v99_y.bi",
                ]
            ),
        )
        self.assertEqual(tools.run_envs[0]["QB64PE_NOPROMPT"], "continue")
        given = tools.run_cmds[0][-1] if os.name == "nt" else str(tools.run_stdin[0])
        self.assertEqual(given, str(work / "v99_p.stdin"))

    @unittest.skipUnless(os.name == "nt", "press_any_key.py runs on Windows only")
    def test_the_run_is_out_of_sight_without_key_presses(self):
        """The run is out of sight without key presses."""
        self.recorded(b"exit=0\n")
        tools = Tools(runs=[b""])
        self.run_test(tools)
        self.assertEqual(tools.run_cmds[0][2:4], ["--no-keys", "--hidden-desktop"])
        self.assertEqual(tools.run_cmds[0][-1], str(self.results / "v99_p" / "v99_p.exe"))

    def test_the_verification_folder_is_left_alone(self):
        """The verification folder is left alone."""
        self.recorded(b"1\nexit=0\n")
        (self.root / "v99_inc").mkdir()
        (self.root / "v99_inc" / "a.bi").write_bytes(b"a")
        before = self.snapshot()
        self.run_test(Tools(runs=[b"1\n"]))
        self.run_test(Tools(runs=[b"2\n"]))
        self.recorded(b"(not compiled)\n")
        before[self.root / "v99_p.out.txt"] = b"(not compiled)\n"
        self.run_test(Tools(rc=1, compile_out=b"1 error\n", exe=False))
        self.assertEqual(self.snapshot(), before)

    def test_a_normalize_sidecar_applies_to_both_sides(self):
        """A normalize sidecar applies to both sides."""
        self.recorded(b"took 12 ms\nexit=0\n")
        self.sidecar("normalize", b"\\d+ ms\t<t> ms\n")
        self.assertEqual(self.run_test(Tools(runs=[b"took 31 ms\r\n"])).status, "PASS")

    def test_a_divergence_not_listed_fails(self):
        """A divergence not listed fails."""
        self.recorded(b"1\nexit=0\n")
        tools = Tools(runs=[b"1\n"], trace=b"D-026\n")
        self.assert_fail(self.run_test(tools), "divergences", "took D-026 of DIVERGENCES-QB64PE.md")
        self.assertIn(rlt.TRACE_ENV, tools.run_envs[0])
        self.sidecar("divergences", b"D-026  # the math functions\n")
        self.assertEqual(self.run_test(Tools(runs=[b"1\n"], trace=b"D-026\n")).status, "PASS")

    def test_a_v37_program_needs_its_libraries(self):
        """A v37 program needs its libraries."""
        self.bas = self.root / "v37_x01.bas"
        self.bas.write_bytes(b"")
        (self.root / "v37_x01.out.txt").write_bytes(b"exit=0\n")
        self.assert_fail(
            self.run_test(Tools(runs=[b""])), "expected", "v37_lib/build_libs.py first"
        )
        for lib in rlt.V37_LIBRARIES:
            (self.root / lib).write_bytes(b"")
        self.assertEqual(self.run_test(Tools(runs=[b""])).status, "PASS")
        self.assertFalse((self.results / "v37_x01").exists())

    def test_the_pass_cache(self):
        """The pass cache."""
        cache = Path(self.tmp.name) / "passes"
        self.recorded(b"1\nexit=0\n")
        (self.root / "v99_y.bi").write_bytes(b"y")
        self.assertEqual(self.run_test(Tools(runs=[b"1\n"]), cache).detail, "")
        tools = Tools(runs=[b"wrong\n"])
        r = self.run_test(tools, cache)
        self.assertEqual((r.status, r.detail, len(tools.run_cmds)), ("PASS", rlt.PASSED_BEFORE, 0))
        # A changed support file runs it again.
        (self.root / "v99_y.bi").write_bytes(b"z")
        self.assert_fail(self.run_test(Tools(runs=[b"wrong\n"]), cache), "result")

    def test_the_pass_cache_with_coverage(self):
        # OpenSpec change merge-pass-cache, design D2, in the verification suite.
        """With both options, a served program adds the record its pass was remembered with."""
        cache = Path(self.tmp.name) / "passes"
        first, second = Path(self.tmp.name) / "c1.txt", Path(self.tmp.name) / "c2.txt"
        self.recorded(b"1\nexit=0\n")
        self.assertEqual(
            self.run_test(Tools(runs=[b"1\n"], counts=b"one\n"), cache, first).detail, ""
        )
        tools = Tools(runs=[b"wrong\n"], counts=b"x\n")
        r = self.run_test(tools, cache, second)
        self.assertEqual((r.detail, len(tools.run_cmds)), (rlt.PASSED_BEFORE, 0))
        self.assertEqual(second.read_bytes(), b"one\n")

    def test_the_recorder_still_records_with_qb64pe(self):
        """The recorder still records with qb64pe."""
        tools = Tools(runs=[b"1\r\n"])
        args = SimpleNamespace(qb64=Path("qb64pe.exe"))
        with mock.patch.object(rlt, "run_proc", tools):
            r = rlt.run_suite_test(
                "verification",
                self.bas,
                args=args,
                results=self.results,
                qb_root=self.results,
                corpus_root=self.results,
                known={},
            )[0]
        self.assertEqual((r.status, r.kind), ("PASS", "recorded"), r.detail)
        self.assertEqual((self.root / "v99_p.out.txt").read_bytes(), b"1\r\nexit=0\n")
        self.assertEqual(tools.run_cmds[0], [str(self.root / f"v99_p{rlt.EXE}")])

    def test_root_files_are_under_the_clone_for_the_compile_only(self):
        """Root files are under the clone for the compile only."""
        (self.root / "v99_files").mkdir()
        (self.root / "v99_files" / "i.ico").write_bytes(b"icon")
        (self.root / "v99_p.root").write_bytes(
            b"# what the compiler finds in its folder\nv99_files/i.ico\n"
        )
        clone = self.results / "clone"
        (clone / "internal" / "temp").mkdir(parents=True)
        seen = []

        class Seeing(Tools):
            def __call__(self, args, cwd, stdout_path, timeout, **kw):
                if "-x" in args:
                    seen.append((clone / "v99_files" / "i.ico").read_bytes())
                return super().__call__(args, cwd, stdout_path, timeout, **kw)

        r = self.record(Seeing(runs=[b"ok\r\n"]), clone)
        self.assertEqual((r.status, r.kind), ("PASS", "recorded"), r.detail)
        self.assertEqual(seen, [b"icon"])
        self.assertFalse((clone / "v99_files").exists())

    def test_a_root_file_already_under_the_clone_is_an_error(self):
        """A root file already under the clone is an error."""
        (self.root / "v99_p.root").write_bytes(b"v99_x.ico\n")
        (self.root / "v99_x.ico").write_bytes(b"new")
        clone = self.results / "clone"
        clone.mkdir()
        (clone / "v99_x.ico").write_bytes(b"theirs")
        tools = Tools()
        r = self.record(tools, clone)
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"), r.detail)
        self.assertEqual(tools.compile_cmd, [])
        self.assertEqual((clone / "v99_x.ico").read_bytes(), b"theirs")

    def test_a_root_file_missing_from_verification_is_an_error_before_any_copy(self):
        """A root file missing from verification is an error before any copy."""
        (self.root / "v99_files").mkdir()
        (self.root / "v99_files" / "a.ico").write_bytes(b"a")
        (self.root / "v99_p.root").write_bytes(b"v99_files/a.ico\nv99_files/gone.ico\n")
        clone = self.results / "clone"
        clone.mkdir()
        tools = Tools()
        r = self.record(tools, clone)
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"), r.detail)
        self.assertEqual(tools.compile_cmd, [])
        self.assertFalse((clone / "v99_files").exists())

    def test_a_copy_that_fails_removes_what_it_made(self):
        """A copy that fails removes what it made."""
        (self.root / "v99_files").mkdir()
        (self.root / "v99_files" / "a.ico").write_bytes(b"a")
        (self.root / "v99_files" / "b.ico").write_bytes(b"b")
        (self.root / "v99_p.root").write_bytes(b"v99_files/a.ico\nv99_files/b.ico\n")
        clone = self.results / "clone"
        clone.mkdir()
        real = shutil.copyfile

        def copy_once(src, dst):
            if Path(src).name == "b.ico":
                raise OSError("disk full")
            return real(src, dst)

        with mock.patch.object(rlt.shutil, "copyfile", copy_once), self.assertRaises(OSError):
            rlt.place_root_files(self.root, "v99_p", clone)
        self.assertEqual(list(clone.iterdir()), [])

    # A folder in the sidecar: the compiler's own folder (design D8 of m4-builtins-remaining).

    def a_clone(self) -> Path:
        """A fake QB64pe clone with the files the runner looks for."""
        clone = self.results / "clone"
        (clone / "internal" / "temp").mkdir(parents=True)
        (clone / "settings").mkdir()
        (clone / "settings" / "config.ini").write_bytes(b"[x]\n")
        (clone / rlt.QB64PE).write_bytes(b"old compiler")
        (clone / "Makefile").write_bytes(b"all:\n")
        return clone

    def a_library(self, text: bytes = b"[LIBRARY INCLUDES]\nIncAtTop=a.bi\n") -> Path:
        """A library descriptor in the program's compiler folder, and the .root sidecar that names
        that folder. Returns the descriptor."""
        ini = self.root / "v99_root" / "libraries" / "descriptors" / "t" / "a.ini"
        ini.parent.mkdir(parents=True, exist_ok=True)
        ini.write_bytes(text)
        (self.root / "v99_p.root").write_bytes(b"# the compiler's folder\nv99_root\n")
        return ini

    def test_a_root_folder_is_recorded_with_a_copy_of_the_release(self):
        """A root folder is recorded with a copy of the release."""
        clone = self.a_clone()
        self.a_library()
        tools = Tools(runs=[b"ok\r\n"])
        r = self.record(tools, clone)
        self.assertEqual((r.status, r.kind), ("PASS", "recorded"), r.detail)
        copy = self.results.parent / "qb64pe-root" / "v99_root"
        self.assertEqual(tools.compile_cmd[0], str(copy / rlt.QB64PE))
        self.assertEqual((copy / rlt.QB64PE).read_bytes(), b"old compiler")
        self.assertEqual((copy / "Makefile").read_bytes(), b"all:\n")
        self.assertEqual((copy / "settings" / "config.ini").read_bytes(), b"[x]\n")
        self.assertTrue(rlt.is_junction(copy / "internal"))
        self.assertTrue((copy / "internal" / "temp").is_dir())
        self.assertTrue((copy / "libraries" / "descriptors" / "t" / "a.ini").is_file())
        self.assertTrue((copy / rlt.ROOT_STAMP).is_file())
        self.assertFalse((clone / "libraries").exists())
        self.assertEqual(
            sorted(p.name for p in clone.iterdir()),
            ["Makefile", "internal", rlt.QB64PE, "settings"],
        )

    def test_the_copy_is_kept_while_its_stamp_holds(self):
        """The copy is kept while its stamp holds."""
        clone = self.a_clone()
        ini = self.a_library()
        self.record(Tools(runs=[b"ok\r\n"]), clone)
        copy = self.results.parent / "qb64pe-root" / "v99_root"
        marker = copy / "marker.txt"
        marker.write_bytes(b"m")
        self.record(Tools(runs=[b"ok\r\n"]), clone)
        self.assertTrue(marker.is_file(), "the copy was made again with nothing changed")
        # The folder changed: made again, the junction removed as a junction (the clone's internal stays).
        ini.write_bytes(b"[LIBRARY INCLUDES]\nIncAtBottom=b.bm\n")
        self.record(Tools(runs=[b"ok\r\n"]), clone)
        self.assertFalse(marker.exists())
        self.assertEqual(
            (copy / "libraries" / "descriptors" / "t" / "a.ini").read_bytes(), ini.read_bytes()
        )
        self.assertTrue((clone / "internal" / "temp").is_dir())
        # The clone's compiler changed: made again.
        marker.write_bytes(b"m")
        (clone / rlt.QB64PE).write_bytes(b"newer compiler")
        self.record(Tools(runs=[b"ok\r\n"]), clone)
        self.assertFalse(marker.exists())
        self.assertEqual((copy / rlt.QB64PE).read_bytes(), b"newer compiler")

    def test_a_real_internal_folder_in_a_copy_is_never_removed(self):
        """A real internal folder in a copy is never removed."""
        clone = self.a_clone()
        self.a_library()
        copy = self.results.parent / "qb64pe-root" / "v99_root"
        (copy / "internal").mkdir(parents=True)
        (copy / "internal" / "theirs.txt").write_bytes(b"t")
        tools = Tools()
        r = self.record(tools, clone)
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"), r.detail)
        self.assertIn("not the runner's junction", r.detail)
        self.assertEqual(tools.compile_cmd, [])
        self.assertTrue((copy / "internal" / "theirs.txt").is_file())

    def test_two_folders_in_the_sidecar_are_an_error(self):
        """Two folders in the sidecar are an error."""
        clone = self.a_clone()
        self.a_library()
        (self.root / "v99_other").mkdir()
        (self.root / "v99_p.root").write_bytes(b"v99_root\nv99_other\n")
        tools = Tools()
        r = self.record(tools, clone)
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"), r.detail)
        self.assertIn("names two folders", r.detail)
        self.assertEqual(tools.compile_cmd, [])

    def test_a_root_folder_is_under_the_include_root_of_the_compare(self):
        """A root folder is under the include root of the compare."""
        self.recorded(b"1\nexit=0\n")
        self.a_library()
        tools = Tools(runs=[b"2\n"])
        self.assert_fail(self.run_test(tools), "result")
        work = self.results / "v99_p"
        self.assertTrue((work / "root" / "libraries" / "descriptors" / "t" / "a.ini").is_file())
        i = tools.compile_cmd.index("--include-root")
        self.assertEqual(tools.compile_cmd[i + 1], str(work / "root"))
        self.assertFalse((self.results.parent / "qb64pe-root").exists())

    def test_a_root_file_the_folder_holds_is_an_error_to_the_compare_as_to_the_recording(self):
        # The sidecar names the folder and a file of the same path as one of the folder's: the recording
        # refuses it (place_root_files after root_copy), and so does the compare, before compiling.
        """A root file the folder holds is an error to the compare as to the recording."""
        self.recorded(b"1\nexit=0\n")
        self.a_library()
        rel = "libraries/descriptors/t/a.ini"
        (self.root / rel).parent.mkdir(parents=True)
        (self.root / rel).write_bytes(b"[LIBRARY INCLUDES]\n")
        (self.root / "v99_p.root").write_bytes(f"v99_root\n{rel}\n".encode())
        tools = Tools()
        self.assert_fail(self.run_test(tools), "expected", "is already under the compiler's folder")
        self.assertEqual(tools.compile_cmd, [])
        r = self.record(Tools(), self.a_clone())
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"), r.detail)
        self.assertIn("is already under the compiler's folder", r.detail)


def a_log(seconds: str, address: str, line: int = 3, folder: str = "") -> bytes:
    """A runtime log as libqb writes it: entries of the runtime's scopes around two of the program's,
    the error with its stack frames."""
    return (
        f"[{seconds}] INFO libqb image.cpp: load: 12: loaded\r\n"
        f"[{seconds}] INFO QB64 {folder}v99_p.bas: Main QB64 Code: {line}: hello\r\n"
        f"[{seconds}] ERROR QB64 v99_p.bas: SUB_S: 7: bad\r\n"
        f"#1  [0x{address}] in S (QB64)\r\n"
        f"#2  [0x{address}] in Main QB64 code\r\n"
        f"[{seconds}] ERROR runtime logging.cpp: init: 1: odd\r\n"
        f"#1  [0x{address}] in libqb_init\r\n"
    ).encode()


class VerificationLog(VerificationFixture):
    """The program's log: recorded with qb64pe, compared otherwise (spec testing/verification-suite)."""

    KEPT = (
        b"INFO QB64 v99_p.bas: Main QB64 Code: 3: hello\n"
        b"ERROR QB64 v99_p.bas: SUB_S: 7: bad\n"
        b"#1  in S (QB64)\n"
        b"#2  in Main QB64 code\n"
    )

    def test_the_cut(self):
        """The cut."""
        log = self.results / "log.txt"
        log.write_bytes(a_log("1.25000", "00007FF6A1B2C3D4"))
        self.assertEqual(rlt.program_log(log, self.root), self.KEPT)
        self.assertEqual(rlt.program_log(self.results / "none.txt", self.root), b"")

    def test_on_linux_a_recorded_log_is_read_without_its_frames(self):
        # libqb's Linux build logs no stack frames (verification\v50_b_log).
        """On linux a recorded log is read without its frames."""
        self.assertEqual(rlt.log_without_frames_on("windows", self.KEPT), self.KEPT)
        # libqb's macOS build logs them, as Windows' does (m8-macos task 6.3).
        self.assertEqual(rlt.log_without_frames_on("macos", self.KEPT), self.KEPT)
        self.assertEqual(
            rlt.log_without_frames_on("linux", self.KEPT),
            b"INFO QB64 v99_p.bas: Main QB64 Code: 3: hello\nERROR QB64 v99_p.bas: SUB_S: 7: bad\n",
        )

    def test_on_linux_the_separator_after_the_folder_is_windows(self):
        # The source's path in an entry: <verification>/v99_p.bas on Linux is recorded as on Windows.
        """On linux the separator after the folder is windows."""
        log = self.results / "log.txt"
        log.write_bytes(a_log("1.25000", "00007FF6A1B2C3D4", folder=f"{self.root.as_posix()}/"))
        got = rlt.program_log(log, self.root, "linux")
        self.assertTrue(
            got.startswith(b"INFO QB64 <verification>\\v99_p.bas: Main QB64 Code: 3: hello\n"), got
        )
        self.assertEqual(got.count(b"<verification>/"), 0, got)

    def test_record_writes_the_programs_entries(self):
        """Record writes the programs entries."""
        r = self.record(Tools(runs=[b""], log=a_log("1.25000", "00007FF6A1B2C3D4")), self.results)
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertIn("recorded new v99_p.log.txt", r.detail)
        self.assertEqual((self.root / "v99_p.log.txt").read_bytes(), self.KEPT)

    def test_record_without_entries_writes_none_and_removes_a_stale_one(self):
        """Record without entries writes none and removes a stale one."""
        runtime_only = b"[0.1] INFO libqb x.cpp: f: 1: y\r\n"
        r = self.record(Tools(runs=[b""], log=runtime_only), self.results)
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertNotIn("log", r.detail)
        self.assertFalse((self.root / "v99_p.log.txt").exists())
        (self.root / "v99_p.log.txt").write_bytes(self.KEPT)
        r = self.record(Tools(runs=[b""]), self.results)
        self.assertIn("removed v99_p.log.txt", r.detail)
        self.assertFalse((self.root / "v99_p.log.txt").exists())

    def test_a_log_of_an_earlier_run_is_not_read(self):
        """A log of an earlier run is not read."""
        (self.results / "v99_p-log.txt").write_bytes(a_log("1.0", "1"))
        self.record(Tools(runs=[b""]), self.results)
        self.assertFalse((self.root / "v99_p.log.txt").exists())

    def test_an_equal_log_at_other_times_and_addresses_from_another_folder_passes(self):
        """An equal log at other times and addresses from another folder passes."""
        self.recorded(b"exit=0\n")
        (self.root / "v99_p.log.txt").write_bytes(
            self.KEPT.replace(b"v99_p.bas: Main", b"<verification>/v99_p.bas: Main")
        )

        def log(cwd):
            return a_log("9.87654", "0000000000401000", folder=str(cwd).upper() + "/")

        tools = Tools(runs=[b""], log=log)
        self.assertEqual(self.run_test(tools).status, "PASS")
        self.assertEqual(tools.run_envs[0]["QB64PE_LOG_HANDLERS"], "file")

    def test_a_line_that_differs_fails(self):
        """A line that differs fails."""
        self.recorded(b"exit=0\n")
        (self.root / "v99_p.log.txt").write_bytes(self.KEPT)
        tools = Tools(runs=[b""], log=a_log("1.0", "1", line=6))
        self.assert_fail(self.run_test(tools), "log", "line 1: recorded")

    def test_nothing_recorded_and_nothing_logged_passes_and_a_log_alone_fails(self):
        """Nothing recorded and nothing logged passes and a log alone fails."""
        self.recorded(b"exit=0\n")
        runtime_only = b"[0.1] ERROR runtime x.cpp: f: 1: y\r\n#1  [0x1] in f\r\n"
        self.assertEqual(self.run_test(Tools(runs=[b""], log=runtime_only)).status, "PASS")
        self.assert_fail(self.run_test(Tools(runs=[b""], log=a_log("1.0", "1"))), "log")

    def test_the_pass_cache_reads_the_log_file(self):
        """The pass cache reads the log file."""
        cache = Path(self.tmp.name) / "passes"
        self.recorded(b"exit=0\n")
        self.assertEqual(self.run_test(Tools(runs=[b""]), cache).detail, "")
        (self.root / "v99_p.log.txt").write_bytes(self.KEPT)
        self.assert_fail(self.run_test(Tools(runs=[b""]), cache), "log")


class VerificationDiverged(VerificationFixture):
    """tests/verification/diverged/ (OpenSpec change known-output): our output for a program that differs from
    QB64pe on purpose, judged in place of QB64pe's recording."""

    def diverged(self, data: bytes, kind: str = "out") -> None:
        """Writes the program's diverged output of the kind."""
        path = self.lists / "diverged" / f"v99_p.{kind}.txt"
        path.parent.mkdir(exist_ok=True)
        path.write_bytes(data)

    def test_the_sidecar_stands_for_the_recording(self):
        """The sidecar stands for the recording."""
        self.recorded(b"1\n7\nexit=0\n")
        self.diverged(b"1\n4\nexit=0\n")
        self.assertEqual(self.run_test(Tools(runs=[b"1\r\n4\r\n"])).status, "PASS")
        r = self.run_test(Tools(runs=[b"1\r\n7\r\n"]))
        self.assert_fail(r, "result", "differs from v99_p.out.txt, line 2: recorded b'4', got b'7'")
        # A regression beside the divergence fails too.
        self.assert_fail(
            self.run_test(Tools(runs=[b"2\r\n4\r\n"])), "result", "line 1: recorded b'1', got b'2'"
        )

    def test_a_linux_sidecar_stands_for_it_on_linux_only(self):
        # Where our output on Linux differs (a partial line before libqb's error message, a $IF WIN), its
        # diverged\<name>.linux.out.txt judges the Linux run, and Windows keeps <name>.out.txt.
        """A linux sidecar stands for it on linux only."""
        self.recorded(b"1\n7\nexit=0\n")
        self.diverged(b"1\n4\nexit=0\n")
        self.diverged(b"1\n5\nexit=0\n", "linux.out")
        self.assertEqual(self.run_test(Tools(runs=[b"1\n5\n"]), platform="linux").status, "PASS")
        self.assertEqual(
            self.run_test(Tools(runs=[b"1\r\n4\r\n"]), platform="windows").status, "PASS"
        )
        self.assert_fail(
            self.run_test(Tools(runs=[b"1\n4\n"]), platform="linux"),
            "result",
            "v99_p.linux.out.txt",
        )
        self.assert_fail(self.run_test(Tools(runs=[b"1\r\n5\r\n"]), platform="windows"), "result")

    def test_a_log_sidecar_stands_for_the_recorded_log(self):
        """A log sidecar stands for the recorded log."""
        self.recorded(b"exit=0\n")
        (self.root / "v99_p.log.txt").write_bytes(VerificationLog.KEPT)
        self.diverged(b"exit=0\n")
        logged = a_log("1.0", "1", line=6)
        # Without a log sidecar, QB64pe's log still holds.
        self.assert_fail(self.run_test(Tools(runs=[b""], log=logged)), "log")
        self.diverged(VerificationLog.KEPT.replace(b": 3: hello", b": 6: hello"), "log")
        r = self.run_test(Tools(runs=[b""], log=logged))
        self.assertEqual(r.status, "PASS", r.detail)

    def test_a_changed_sidecar_misses_the_pass_cache(self):
        """A changed sidecar misses the pass cache."""
        cache = Path(self.tmp.name) / "passes"
        self.recorded(b"1\nexit=0\n")
        self.diverged(b"2\nexit=0\n")
        self.assertEqual(self.run_test(Tools(runs=[b"2\n"]), cache).detail, "")
        self.assertEqual(self.run_test(Tools(runs=[b"x\n"]), cache).detail, rlt.PASSED_BEFORE)
        self.diverged(b"3\nexit=0\n")
        self.assert_fail(self.run_test(Tools(runs=[b"2\n"]), cache), "result")

    def test_the_sidecars_are_inputs_of_the_program(self):
        """The sidecars are inputs of the program."""
        self.recorded(b"1\nexit=0\n")
        self.diverged(b"2\nexit=0\n")
        self.diverged(b"", "log")
        self.diverged(b"3\nexit=0\n", "linux.out")
        found = rlt.program_inputs(
            "verification", self.bas, sorted(p.name for p in self.root.iterdir())
        )
        self.assertIn(self.lists / "diverged" / "v99_p.out.txt", found)
        self.assertIn(self.lists / "diverged" / "v99_p.linux.out.txt", found)
        self.assertIn(self.lists / "diverged" / "v99_p.log.txt", found)

    def test_a_diverged_rejection_stands_on_its_lines_list_row(self):
        # QB64pe built it; we reject it on purpose (design D3): the line comes from lines.list alone.
        """A diverged rejection stands on its lines list row."""
        self.recorded(b"1\nexit=0\n")
        (self.root / "v99_p.compile.txt").write_bytes(b"exit=0\n")
        self.diverged(b"(not compiled)\n")

        def rejected(out: bytes):
            return self.run_test(Tools(rc=1, compile_out=out, exe=False))

        on_line_3 = b"v99_p.bas:3:1: error: x\n1 error\n"
        self.assert_fail(
            rejected(on_line_3), "error line", "a diverged rejection needs a row of lines.list"
        )
        (self.lists / "lines.list").write_text(
            "v99_p\t3\tdiverged rejection: D-007\n", encoding="utf-8"
        )
        r = rejected(on_line_3)
        self.assertEqual((r.status, r.kind, r.detail), ("PASS", "error", ""))
        self.assert_fail(
            rejected(b"v99_p.bas:4:1: error: x\n1 error\n"),
            "error line",
            "lines.list gives line 3, the earliest error is on line 4",
        )
        self.assert_fail(self.run_test(Tools()), "compile", "the old compiler rejected it")


class VerificationLists(VerificationFixture):
    """The lists of tests/verification as the runner reads them."""

    def test_known_list(self):
        """Known list."""
        path = self.lists / "known.list"
        path.write_text("# comment\n\nv01_a\tD-026\nv02_b\tbug: PRINT USING ;\n", encoding="utf-8")
        self.assertEqual(
            rlt.load_known_list(path),
            {"verification:v01_a": "D-026", "verification:v02_b": "bug: PRINT USING ;"},
        )
        self.assertEqual(rlt.load_known_list(self.lists / "none.list"), {})

    def test_a_program_of_the_unrecorded_list_is_not_recorded_on_macos(self):
        # unrecorded.macos.list (m8-macos task 6.3): QB64pe's macOS result of these is not kept, so a run there
        # judges by Linux's file, else the shared one, as this compiler's result matches.
        """A program of the unrecorded list is not recorded on macos."""
        self.recorded(b"1\nexit=0\n")
        (self.lists / "unrecorded.macos.list").write_text(
            "# why\nv99_p\tsaturates on arm64\n", encoding="utf-8"
        )
        r = self.record(Tools(runs=[b"2\n"]), self.results, platform="macos")
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertIn("not recorded on macOS (unrecorded.macos.list: saturates on arm64)", r.detail)
        self.assertFalse((self.root / "v99_p.macos.out.txt").exists())
        # Not on the list: recorded.
        (self.lists / "unrecorded.macos.list").write_text(
            "v98_q\tsaturates on arm64\n", encoding="utf-8"
        )
        r = self.record(Tools(runs=[b"2\n"]), self.results, platform="macos")
        self.assertIn("recorded new v99_p.macos.out.txt", r.detail)

    def test_lines_list(self):
        """Lines list."""
        path = self.lists / "lines.list"
        path.write_text("# comment\n\nv01_a\t3\tthe line the block opens\n", encoding="utf-8")
        self.assertEqual(rlt.load_lines_list(path), {"v01_a": (3, "the line the block opens")})
        self.assertEqual(rlt.load_lines_list(self.lists / "none.list"), {})
        path.write_text("v01_a\tthree\tthe line the block opens\n", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "not <name><TAB><line><TAB><reason>: v01_a"):
            rlt.load_lines_list(path)

    def test_a_pass_of_a_program_that_varies_is_no_news(self):
        """A pass of a program that varies is no news."""
        self.assertTrue(rlt.pass_is_news("verification:v01_a", "D-026"))
        self.assertTrue(rlt.pass_is_news("verification:v01_a", "bug: PRINT USING"))
        self.assertFalse(rlt.pass_is_news("verification:v29_b", "varies: SOUND's time"))
        self.assertFalse(rlt.pass_is_news("verification:v29_b", "varies"))
        # known_failures.txt of the other suites keeps its note.
        self.assertTrue(rlt.pass_is_news("corpus:slice/s01", "varies"))
        self.assertTrue(rlt.pass_is_news("corpus:slice/s01", "varies", Path("known_failures.txt")))
        # A platform's list of any suite does not: compile_tests:audio_sound_test/sound_test in
        # tests/upstream/known.linux.list passed on macOS (2026-12-05) and was named.
        key = "compile_tests:audio_sound_test/sound_test"
        for name in ("known.linux.list", "known.macos.list", "known.wasm.list"):
            self.assertFalse(
                rlt.pass_is_news(key, "varies: crashes now and then", Path("tests/upstream") / name)
            )
        self.assertTrue(
            rlt.pass_is_news(key, "arm64: a library", Path("tests/upstream/known.macos.list"))
        )

    def test_the_origin_of_each_known_failure(self):
        """The origin of each known failure."""
        root = Path(self.tmp.name)
        (root / "known_failures.txt").write_text("corpus:g/a bug\n", encoding="utf-8")
        (root / "known.linux.list").write_text("g/b\tvaries: crashes\n", encoding="utf-8")
        (root / "known.macos.list").write_text("g/a\tarm64: a library\n", encoding="utf-8")
        args = SimpleNamespace(
            known_failures=root / "known_failures.txt", corpus_root=root, platform="macos"
        )
        origins = {}
        with (
            mock.patch.object(rlt, "UPSTREAM_ROOT", root / "none"),
            mock.patch.object(rlt, "VERIFICATION_LISTS", root / "none"),
        ):
            known, _ = rlt.known_lists(args, verification=False, origins=origins)
        self.assertEqual(known["corpus:g/a"], "arm64: a library")
        # The last file that holds an entry is its origin.
        self.assertEqual(origins["corpus:g/a"], root / "known.macos.list")
        self.assertEqual(origins["corpus:g/b"], root / "known.linux.list")

    def test_result_key_and_inputs(self):
        """Result key and inputs."""
        self.assertEqual(
            rlt.result_key("verification", self.bas, self.root), ("verification", "v99_p")
        )
        for name in (
            "v99_p.out.txt",
            "v99_p.compile.txt",
            "v99_p.exe",
            "v99_p.stdin",
            "v99_pq.bas",
        ):
            (self.root / name).write_bytes(b"")
        self.sidecar("normalize", b"")
        self.sidecar("divergences", b"")
        got = sorted(p.name for p in rlt.program_inputs("verification", self.bas))
        self.assertEqual(
            got,
            [
                "v99_p.bas",
                "v99_p.compile.txt",
                "v99_p.divergences",
                "v99_p.normalize",
                "v99_p.out.txt",
                "v99_p.stdin",
            ],
        )

    def test_check_list(self):
        """Check list."""
        compiler = Path(self.tmp.name) / "qb64rust.exe"
        compiler.write_bytes(b"build")
        run = {
            "version": rlt.RUN_RECORD_VERSION,
            "suite": "verification",
            "selection": {},
            "roots": {"verification": rlt.repo_relative(self.root.resolve())},
            "no_fold": False,
            "compiler_sha256": rlt.file_sha256(compiler),
            "runner_sha256": rlt.file_sha256(Path(rlt.__file__).resolve()),
            "started": time.time() + 60,
        }
        result = {
            "suite": "verification",
            "test": "v99_p",
            "status": "PASS",
            "detail": "",
            "stage": "",
        }
        data = {"run": run, "results": [result]}
        wanted = {self.bas.resolve()}
        self.assertEqual(
            rlt.check_list("verification", wanted, self.root, data, compiler), ([], [], 1)
        )
        result["status"] = "KFAIL"
        _, failures, _ = rlt.check_list("verification", wanted, self.root, data, compiler)
        self.assertEqual(failures[0][0], "verification:v99_p")
        # A network program a Windows host skipped: neither passed nor failed. Any other SKIP fails.
        result.update(status="SKIP", stage="skipped", detail=rlt.NETWORK_SKIP)
        self.assertEqual(
            rlt.check_list("verification", wanted, self.root, data, compiler), ([], [], 0)
        )
        result["detail"] = "windows"
        _, failures, _ = rlt.check_list("verification", wanted, self.root, data, compiler)
        self.assertEqual(len(failures), 1)

    def test_load_list_takes_plain_names(self):
        """Load list takes plain names."""
        path = self.lists / "pass.list"
        path.write_text("v99_p  # a comment\n", encoding="utf-8")
        self.assertEqual(rlt.load_list(path, self.root), {self.bas.resolve()})


@unittest.skipUnless(os.name == "nt", "press_any_key.py runs on Windows only")
class NoKeys(unittest.TestCase):
    """Tests of no keys."""

    def test_a_program_waiting_for_a_key_times_out(self):
        # The stand-in waits at its "END" for a console key, as a QB64pe program does; with --no-keys no
        # key press comes, so it runs into the timeout, and what it printed before is kept. python.exe
        # runs the script it reads from its stdin file.
        """A program waiting for a key times out."""
        with tempfile.TemporaryDirectory() as tmp:
            script, out = Path(tmp, "wait.py"), Path(tmp, "out.txt")
            script.write_text(
                "import msvcrt, sys, time\n"
                "print('Press any key', flush=True)\n"
                "try:\n"
                "    msvcrt.getch()\n"
                "except OSError:\n"
                "    pass\n"
                "time.sleep(60)\n",  # without a console getch fails at once; the stand-in waits anyway
                encoding="ascii",
            )
            helper = Path(__file__).with_name("press_any_key.py")
            cmd = [sys.executable, str(helper), "--no-keys", "--hidden-desktop", sys.executable]
            t0 = time.time()
            rc, timed_out = rlt.run_proc(
                cmd + [str(script)], tmp, out, 3, merge_stderr=True, ask_first=True
            )
            self.assertEqual((rc, timed_out), (None, True), out.read_bytes())
            self.assertGreaterEqual(time.time() - t0, 3)
            self.assertIn(b"Press any key", out.read_bytes())


class PlatformRecordings(CorpusFixture):
    """Recordings per platform (spec testing/golden-corpus, OpenSpec change m7-linux, design D6): the Linux
    sidecars, the Linux lists and a recording on Linux, with the compiler stood in for."""

    def test_sidecar_names(self):
        """Sidecar names."""
        self.assertEqual(rlt.linux_sidecar(Path("g/p.output")).name, "p.linux.output")
        self.assertEqual(rlt.linux_sidecar(Path("g/p.err")).name, "p.linux.err")
        self.assertEqual(rlt.linux_sidecar(Path("v/v01.out.txt")).name, "v01.linux.out.txt")

    def test_a_comma_on_the_console(self):
        # "A comma on the console": the Windows zones in .output, the Linux spacing in .linux.output.
        """A comma on the console."""
        self.sidecar("output", b" 1            2\n")
        self.sidecar("linux.output", b" 1  2\n")
        linux = self.run_test(Tools(runs=[b" 1  2\n"]), platform="linux")
        self.assertEqual(linux.status, "PASS", linux.detail)
        windows = self.run_test(Tools(runs=[b" 1            2\n"]), platform="windows")
        self.assertEqual(windows.status, "PASS", windows.detail)
        # Each platform reads its own file only.
        self.assert_fail(self.run_test(Tools(runs=[b" 1  2\n"]), platform="windows"), "result")
        self.assert_fail(
            self.run_test(Tools(runs=[b" 1            2\n"]), platform="linux"), "result"
        )

    def test_the_end_prompt_is_libqbs_on_each_platform(self):
        # libqb's words at END differ by platform; the Linux run is judged with Windows' words.
        """The end prompt is libqbs on each platform."""
        self.sidecar("output", b"1\n\nPress any key to continue")
        r = self.run_test(Tools(runs=[b"1\n\nPress enter to continue"]), platform="linux")
        self.assertEqual(r.status, "PASS", r.detail)
        self.assert_fail(
            self.run_test(Tools(runs=[b"1\n\nPress enter to continue"]), platform="windows"),
            "result",
        )

    def test_windows_never_reads_a_linux_file(self):
        """Windows never reads a linux file."""
        self.sidecar("linux.output", b"1\n")
        r = self.run_test(Tools(runs=[b"1\n"]), platform="windows")
        self.assert_fail(r, "expected", "no .output")
        self.assertEqual(self.run_test(Tools(runs=[b"1\n"]), platform="linux").status, "PASS")

    def test_a_linux_error_stands_for_the_recording(self):
        """A linux error stands for the recording."""
        self.sidecar("output", b"1\n")
        self.sidecar("linux.err", b"error\n")
        r = self.run_test(
            Tools(rc=1, exe=False, compile_out=b"x.bas:1:1: error: no\n1 error\n"), platform="linux"
        )
        self.assertEqual((r.status, r.kind), ("PASS", "error"), r.detail)

    def test_a_linux_file_equal_to_the_shared_one(self):
        """A linux file equal to the shared one."""
        self.sidecar("output", b"1\n")
        same = self.sidecar("linux.output", b"1\n")
        self.sidecar("err", b"e\n")
        self.sidecar("linux.err", b"f\n")
        self.assertEqual(rlt.equal_sidecars([self.corpus]), [same])

    def test_same_result_as_windows_records_no_sidecar(self):
        # "Same result as Windows": no .linux.output written, and one an earlier recording left removed.
        """Same result as windows records no sidecar."""
        shared = self.sidecar("output", b"1\n2\n")
        r = self.run_test(Tools(runs=[b"1\r\n2\r\n"]), record=True, platform="linux")
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertFalse((self.group / "p.linux.output").exists())
        self.sidecar("linux.output", b"old\n")
        r = self.run_test(Tools(runs=[b"1\r\n2\r\n"]), record=True, platform="linux")
        self.assertIn("removed p.linux.output", r.detail)
        self.assertFalse((self.group / "p.linux.output").exists())
        self.assertEqual(shared.read_bytes(), b"1\n2\n")

    def test_another_result_on_linux_records_a_sidecar_only(self):
        """Another result on linux records a sidecar only."""
        shared = self.sidecar("output", b" 1            2\n")
        r = self.run_test(Tools(runs=[b" 1  2\n"]), record=True, platform="linux")
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertIn("recorded new p.linux.output", r.detail)
        self.assertEqual((self.group / "p.linux.output").read_bytes(), b" 1  2\n")
        self.assertEqual(shared.read_bytes(), b" 1            2\n")
        # An exit code of its own has no sidecar: the recording fails and writes nothing.
        r = self.run_test(Tools(runs=[b" 1  2\n"], run_rc=3), record=True, platform="linux")
        self.assert_fail(r, "record", "exit code 3 on Linux")
        self.assertFalse((self.group / "p.exitcode").exists())

    def test_a_linux_list_row_needs_its_tab(self):
        # A row whose tab was lost would be one long name with no reason, and its program would not be skipped.
        """A linux list row needs its tab."""
        lst = Path(self.tmp.name) / "known.linux.list"
        for row in ("g/pwindows: kernel32", "g/p\t", "g/p x\twindows: kernel32"):
            lst.write_text(f"# programs\n{row}\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "not <name><TAB><reason>"):
                rlt.load_linux_list(lst, "corpus")

    def test_the_linux_lists_of_the_repo_read(self):
        # The three lists the Linux runs read, checked on every platform.
        """The linux lists of the repo read."""
        for suite, folder in (
            ("corpus", "corpus"),
            ("compile", "upstream"),
            ("verification", "verification"),
        ):
            path = rlt.REPO / "tests" / folder / "known.linux.list"
            self.assertTrue(path.is_file(), path)
            rlt.load_linux_list(path, suite)  # raises for a bad row; a list may be empty

    def test_a_windows_only_program_is_skipped_on_linux(self):
        # "A Windows-only program": listed in the suite's known.linux.list as `windows`.
        """A windows only program is skipped on linux."""
        lst = Path(self.tmp.name) / "known.linux.list"
        lst.write_text(
            "# programs\ng/p\twindows: kernel32\ng/q\tvaries: the sound device\n", encoding="utf-8"
        )
        known = rlt.load_linux_list(lst, "corpus")
        self.assertEqual(
            known, {"corpus:g/p": "windows: kernel32", "corpus:g/q": "varies: the sound device"}
        )
        self.sidecar("output", b"1\n")
        tools = Tools(runs=[b"1\n"])
        args = SimpleNamespace(
            qb64=Path("qb64rust.exe"),
            record=False,
            cpp_opt=False,
            copies=None,
            pass_cache=None,
            platform="linux",
        )
        with mock.patch.object(rlt, "run_proc", tools):
            r = rlt.run_suite_test(
                "corpus",
                self.bas,
                args=args,
                results=self.results,
                qb_root=self.clone,
                corpus_root=self.corpus,
                known=known,
            )
        self.assertEqual(
            (r[0].status, r[0].test, r[0].detail), ("SKIP", "g/p", "windows: kernel32")
        )
        self.assertEqual(tools.compiles, 0)
        args.platform = "windows"
        with mock.patch.object(rlt, "run_proc", tools):
            r = rlt.run_suite_test(
                "corpus",
                self.bas,
                args=args,
                results=self.results,
                qb_root=self.clone,
                corpus_root=self.corpus,
                known=known,
            )
        self.assertEqual(r[0].status, "PASS", r[0].detail)
        self.assertFalse(rlt.skipped_on("linux", "varies: the sound device"))


class MacOsRecordings(CorpusFixture):
    """Recordings on macOS (delta spec testing/golden-corpus of OpenSpec change m8-macos, design D6): the macOS
    sidecars before Linux's, known.macos.list, and a recording on macOS, with the compiler stood in for."""

    OS = b"[MACOSX][LINUX][64BIT][ARM]\n"

    def test_sidecar_names_and_order(self):
        """Sidecar names and order."""
        self.assertEqual(rlt.platform_sidecar(Path("g/p.output"), "macos").name, "p.macos.output")
        self.assertEqual(
            rlt.platform_sidecar(Path("v/v01.out.txt"), "macos").name, "v01.macos.out.txt"
        )
        self.assertEqual(rlt.sidecar_platforms("macos"), ("macos", "linux"))
        self.assertEqual(rlt.sidecar_platforms("linux"), ("linux",))
        self.assertEqual(rlt.sidecar_platforms("windows"), ())
        # Linux's rules: the exit code's low 8 bits, Linux's words at END, a Windows-only program skipped.
        self.assertEqual(rlt.exit_code_on("macos", 4294967295), 255)
        self.assertEqual(
            rlt.platform_neutral(b"Press enter to continue", "macos"), b"Press any key to continue"
        )
        self.assertTrue(rlt.skipped_on("macos", "windows: kernel32"))

    def test_linux_result_holds_on_macos(self):
        # "Linux's result holds on macOS": a .linux.output and no .macos.output.
        """Linux result holds on macos."""
        self.sidecar("output", b" 1            2\n")
        self.sidecar("linux.output", b" 1  2\n")
        r = self.run_test(Tools(runs=[b" 1  2\n"]), platform="macos")
        self.assertEqual(r.status, "PASS", r.detail)
        self.assert_fail(
            self.run_test(Tools(runs=[b" 1            2\n"]), platform="macos"), "result"
        )

    def test_a_result_of_macos_alone(self):
        # "A result of macOS alone": read on macOS, never on Linux or Windows.
        """A result of macos alone."""
        self.sidecar("output", b"[WINDOWS][64BIT]\n")
        self.sidecar("linux.output", b"[LINUX][64BIT]\n")
        self.sidecar("macos.output", self.OS)
        self.assertEqual(self.run_test(Tools(runs=[self.OS]), platform="macos").status, "PASS")
        self.assert_fail(self.run_test(Tools(runs=[self.OS]), platform="linux"), "result")
        self.assert_fail(self.run_test(Tools(runs=[self.OS]), platform="windows"), "result")
        r = self.run_test(Tools(runs=[b"[LINUX][64BIT]\n"]), platform="linux")
        self.assertEqual(r.status, "PASS", r.detail)

    def test_a_macos_error_stands_for_the_linux_output(self):
        # A sidecar of either kind stands for the program's recording, as on Linux.
        """A macos error stands for the linux output."""
        self.sidecar("output", b"1\n")
        self.sidecar("linux.output", b"1\n")
        self.sidecar("macos.err", b"error\n")
        r = self.run_test(
            Tools(rc=1, exe=False, compile_out=b"x.bas:1:1: error: no\n1 error\n"), platform="macos"
        )
        self.assertEqual((r.status, r.kind), ("PASS", "error"), r.detail)

    def test_a_macos_file_that_adds_nothing(self):
        # "A macOS file that adds nothing": equal to the Linux file, or with none to the shared one.
        """A macos file that adds nothing."""
        self.sidecar("output", b"1\n")
        self.sidecar("linux.output", b"2\n")
        same_as_linux = self.sidecar("macos.output", b"2\n")
        self.assertEqual(rlt.equal_sidecars([self.corpus]), [same_as_linux])
        # One that differs from the file read without it is kept, even when it equals the shared one.
        same_as_linux.write_bytes(b"1\n")
        self.assertEqual(rlt.equal_sidecars([self.corpus]), [])
        # With no Linux file, the shared one is what is read without it.
        for p in (self.group / "p.output", self.group / "p.linux.output", same_as_linux):
            p.unlink()
        self.sidecar("err", b"e\n")
        same_as_shared = self.sidecar("macos.err", b"e\n")
        self.assertEqual(rlt.equal_sidecars([self.corpus]), [same_as_shared])

    def test_a_macos_output_beside_a_linux_error_adds_something(self):
        # Linux fails to compile (.linux.err), macOS prints what Windows does: without the .macos.output a run on
        # macOS reads .linux.err, so the file adds something, and the check keeps what --record wrote.
        """A macos output beside a linux error adds something."""
        shared = self.sidecar("output", b"1\n")
        self.sidecar("linux.err", b"error\n")
        r = self.run_test(Tools(runs=[b"1\n"]), record=True, platform="macos")
        self.assertIn("recorded new p.macos.output", r.detail)
        self.assertEqual(rlt.equal_sidecars([self.corpus]), [])
        self.assertEqual(self.run_test(Tools(runs=[b"1\n"]), platform="macos").status, "PASS")
        self.assertEqual(shared.read_bytes(), b"1\n")

    def test_same_result_as_linux_records_no_sidecar(self):
        # "Same result as Linux": no .macos.output written, one left by an earlier recording removed, and neither
        # the Linux file nor the shared one written.
        """Same result as linux records no sidecar."""
        shared = self.sidecar("output", b" 1            2\n")
        linux = self.sidecar("linux.output", b" 1  2\n")
        r = self.run_test(Tools(runs=[b" 1  2\n"]), record=True, platform="macos")
        self.assertEqual((r.status, r.detail), ("PASS", ""))
        self.sidecar("macos.output", b"old\n")
        r = self.run_test(Tools(runs=[b" 1  2\n"]), record=True, platform="macos")
        self.assertIn("removed p.macos.output", r.detail)
        self.assertFalse((self.group / "p.macos.output").exists())
        self.assertEqual(
            (shared.read_bytes(), linux.read_bytes()), (b" 1            2\n", b" 1  2\n")
        )

    def test_another_result_on_macos_records_a_sidecar_only(self):
        """Another result on macos records a sidecar only."""
        shared = self.sidecar("output", b"[WINDOWS]\n")
        r = self.run_test(Tools(runs=[self.OS]), record=True, platform="macos")
        self.assertIn("recorded new p.macos.output", r.detail)
        self.assertEqual((self.group / "p.macos.output").read_bytes(), self.OS)
        self.assertEqual(shared.read_bytes(), b"[WINDOWS]\n")
        self.assertFalse((self.group / "p.linux.output").exists())
        r = self.run_test(Tools(runs=[self.OS], run_rc=3), record=True, platform="macos")
        self.assert_fail(r, "record", "exit code 3 on macOS")

    def test_a_verification_recording_falls_back_to_linux(self):
        """A verification recording falls back to linux."""
        v = Path(self.tmp.name) / "v"
        v.mkdir()
        shared = v / "v01.out.txt"
        shared.write_bytes(b"1\n")
        self.assertEqual(rlt.expected_file(shared, "macos"), shared)
        (v / "v01.linux.out.txt").write_bytes(b"2\n")
        self.assertEqual(rlt.expected_file(shared, "macos"), v / "v01.linux.out.txt")
        self.assertEqual(rlt.write_platform_expected(shared, b"2\n", platform="macos"), "")
        self.assertEqual(
            rlt.write_platform_expected(shared, b"3\n", platform="macos"),
            "recorded new v01.macos.out.txt",
        )
        # A file with a NUL is kept byte for byte, with Windows' CRLF; the same text with LF adds nothing.
        nul = v / "v02.out.txt"
        nul.write_bytes(b"a\0\r\nb\r\n")
        self.assertEqual(rlt.write_platform_expected(nul, b"a\0\nb\n", platform="macos"), "")
        self.assertFalse((v / "v02.macos.out.txt").exists())
        self.assertEqual(rlt.expected_file(shared, "macos"), v / "v01.macos.out.txt")
        self.assertEqual(rlt.expected_file(shared, "linux"), v / "v01.linux.out.txt")

    def test_a_windows_only_program_is_skipped_on_macos(self):
        # "A Windows-only program": listed in the suite's known.macos.list as `windows`; the Linux list adds to it.
        """A windows only program is skipped on macos."""
        corpus = Path(self.tmp.name) / "lists"
        corpus.mkdir()
        (corpus / "known.macos.list").write_text(
            "# programs\ng/p\twindows: kernel32\n", encoding="utf-8"
        )
        (corpus / "known.linux.list").write_text(
            "g/q\tvaries: the sound device\n", encoding="utf-8"
        )
        known_failures = Path(self.tmp.name) / "known_failures.txt"
        known_failures.write_text("", encoding="utf-8")
        args = SimpleNamespace(known_failures=known_failures, corpus_root=corpus, platform="macos")
        known, files = rlt.known_lists(args, verification=False)
        self.assertEqual(known["corpus:g/p"], "windows: kernel32")
        self.assertEqual(known["corpus:g/q"], "varies: the sound device")
        self.assertIn(corpus / "known.macos.list", files)
        args.platform = "linux"
        self.assertNotIn("corpus:g/p", rlt.known_lists(args, verification=False)[0])
        self.sidecar("output", b"1\n")
        tools = Tools(runs=[b"1\n"])
        run = SimpleNamespace(
            qb64=Path("qb64rust.exe"),
            record=False,
            cpp_opt=False,
            copies=None,
            pass_cache=None,
            platform="macos",
        )
        with mock.patch.object(rlt, "run_proc", tools):
            r = rlt.run_suite_test(
                "corpus",
                self.bas,
                args=run,
                results=self.results,
                qb_root=self.clone,
                corpus_root=self.corpus,
                known=known,
            )
        self.assertEqual((r[0].status, r[0].detail), ("SKIP", "windows: kernel32"))
        self.assertEqual(tools.compiles, 0)

    def test_a_platform_reason_wins_over_known_list(self):
        # A program known.list lists as "not recorded" and known.macos.list as `windows` is skipped on macOS: the
        # platform's reason is read after the shared one.
        """A platform reason wins over known list."""
        lists = Path(self.tmp.name) / "vlists"
        lists.mkdir()
        (lists / "known.list").write_text("v1\tnot recorded\n", encoding="utf-8")
        (lists / "known.macos.list").write_text("v1\twindows: PowerShell\n", encoding="utf-8")
        args = SimpleNamespace(
            known_failures=Path("k.txt"), corpus_root=Path(self.tmp.name), platform="macos"
        )
        with (
            mock.patch.object(rlt, "UPSTREAM_ROOT", Path(self.tmp.name)),
            mock.patch.object(rlt, "VERIFICATION_LISTS", lists),
            mock.patch.object(rlt, "VERIFICATION_KNOWN", lists / "known.list"),
        ):
            self.assertEqual(
                rlt.known_lists(args, verification=True)[0]["verification:v1"],
                "windows: PowerShell",
            )
            args.platform = "windows"
            self.assertEqual(
                rlt.known_lists(args, verification=True)[0]["verification:v1"], "not recorded"
            )


if __name__ == "__main__":
    unittest.main()


class FormatCorpus(unittest.TestCase):
    """The format oracle's suite (format_corpus_test): a set with three programs in a scratch folder, its
    recordings in another, and the compiler replaced by a stand-in that writes a chosen output."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        base = Path(self.tmp.name)
        self.set_root, self.format_root, self.results = (
            base / "set",
            base / "format",
            base / "results",
        )
        for d in (self.set_root, self.format_root, self.results):
            d.mkdir()
        (self.set_root / "g").mkdir()
        self.src = self.set_root / "g" / "p.bas"
        self.src.write_bytes(b"print 1\r\n")
        (self.set_root / "g" / "rejected.bas").write_bytes(b"x = \r\n")
        (self.set_root / "g" / "rejected.err").write_bytes(b"error\r\n")
        (self.set_root / "UPPER.BAS").write_bytes(b"print 2\r\n")
        self.sets = {"s": self.set_root}
        self.rec = self.format_root / "s" / "g" / "p.bas"
        self.calls: list[list[str]] = []

    def tool(self, output: bytes | None, rc: int = 0):
        """A fake run_proc that records its calls and writes `output` as the formatted file, unless
        it is None."""

        def run_proc(cmd, cwd, stdout_path, timeout, **_):
            self.calls.append([str(c) for c in cmd])
            Path(stdout_path).write_bytes(b"")
            if output is not None:
                Path(cmd[-1]).write_bytes(output)
            return rc, False

        return run_proc

    def run_test(self, path: Path, qb64: str, output: bytes | None, rc: int = 0):
        """Runs `format_corpus_test` on the file with the fake tool."""
        args = SimpleNamespace(qb64=Path(qb64))
        with (
            mock.patch.object(rlt, "run_proc", self.tool(output, rc)),
            mock.patch.object(rlt, "clear_temp"),
        ):
            return rlt.format_corpus_test(
                path, args, self.results, self.results, sets=self.sets, format_root=self.format_root
            )

    def test_sources_leave_out_rejected_programs_and_take_any_case_of_bas(self):
        """Sources leave out rejected programs and take any case of bas."""
        self.assertEqual(rlt.format_sources(self.sets), [self.set_root / "UPPER.BAS", self.src])

    def test_recording_writes_the_output_with_the_defaults_given(self):
        """Recording writes the output with the defaults given."""
        r = self.run_test(self.src, "qb64pe.exe", b"Print 1\r\n")
        self.assertEqual((r.status, r.test, r.detail), ("PASS", "s/g/p", "recorded"))
        self.assertEqual(self.rec.read_bytes(), b"Print 1\r\n")
        cmd = self.calls[0]
        self.assertEqual(cmd[1:3], ["-y", "-m"])
        for flag in rlt.FORMAT_DEFAULTS:
            self.assertIn(flag, cmd)
        self.assertEqual(cmd[-3], "p.bas")

    def test_recording_leaves_an_output_that_differs_only_by_line_ends(self):
        """Recording leaves an output that differs only by line ends."""
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\n")
        r = self.run_test(self.src, "qb64pe.exe", b"Print 1\r\n")
        self.assertEqual(r.detail, "unchanged")
        self.assertEqual(self.rec.read_bytes(), b"Print 1\n")

    def test_recording_of_a_failed_format_writes_nothing(self):
        """Recording of a failed format writes nothing."""
        r = self.run_test(self.src, "qb64pe.exe", None, rc=1)
        self.assertEqual((r.status, r.stage), ("FAIL", "format"))
        self.assertFalse(self.rec.exists())

    def test_compare_passes_on_equal_text_with_lf_and_never_writes(self):
        """Compare passes on equal text with lf and never writes."""
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\n")
        r = self.run_test(self.rec, "qb64rust.exe", b"Print 1\r\n")
        self.assertEqual((r.status, r.test), ("PASS", "s/g/p"))
        self.assertEqual(self.rec.read_bytes(), b"Print 1\n")
        self.assertEqual(self.calls[0][-3], "p.bas")

    def test_compare_names_the_first_line_that_differs(self):
        """Compare names the first line that differs."""
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print x\r\n")
        r = self.run_test(self.rec, "qb64rust.exe", b"Print  x\r\n")
        self.assertEqual((r.status, r.stage), ("FAIL", "result"))
        self.assertIn("line 1", r.detail)
        self.assertIn("Print  x", r.detail)

    def test_compare_takes_a_row_its_sidecar_names(self):
        """Compare takes a row its sidecar names."""
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print x\r\n")
        self.rec.with_suffix(".divergences").write_bytes(b"D-099  # why\n")
        r = self.run_test(self.rec, "qb64rust.exe", b"Print  x\r\n")
        self.assertEqual((r.status, r.detail), ("PASS", "differs, takes D-099"))

    def test_compare_fails_when_the_compiler_fails(self):
        """Compare fails when the compiler fails."""
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\r\n")
        r = self.run_test(self.rec, "qb64rust.exe", None, rc=1)
        self.assertEqual((r.status, r.stage), ("FAIL", "format"))

    def test_compare_of_upstream_gives_the_include_root(self):
        """Compare of upstream gives the include root."""
        self.sets = {"upstream": self.set_root}
        rec = self.format_root / "upstream" / "g" / "p.bas"
        rec.parent.mkdir(parents=True)
        rec.write_bytes(b"Print 1\r\n")
        self.run_test(rec, "qb64rust.exe", b"Print 1\r\n")
        self.assertIn("--include-root", self.calls[0])

    def test_upstream_is_formatted_in_the_clones_folder(self):
        """Upstream is formatted in the clones folder."""
        self.sets = {"upstream": self.set_root}
        clone = Path(self.tmp.name) / "clone"
        (clone / "tests" / "compile_tests" / "g").mkdir(parents=True)
        (clone / "tests" / "compile_tests" / "g" / "p.bas").write_bytes(b"print 1\r\n")
        cwd: list[Path] = []

        def run_proc(cmd, folder, stdout_path, timeout, **_):
            cwd.append(Path(folder))
            Path(cmd[-1]).write_bytes(b"Print 1\r\n")
            return 0, False

        args = SimpleNamespace(qb64=Path("qb64pe.exe"))
        with mock.patch.object(rlt, "run_proc", run_proc), mock.patch.object(rlt, "clear_temp"):
            r = rlt.format_corpus_test(
                self.src, args, self.results, clone, self.sets, self.format_root
            )
        self.assertEqual(r.test, "upstream/g/p")
        self.assertEqual(cwd[0], clone / "tests" / "compile_tests" / "g")
        self.assertTrue((self.format_root / "upstream" / "g" / "p.bas").is_file())

    def test_data_files_go_beside_the_program(self):
        """Data files go beside the program."""
        files = self.set_root / "g" / "p.files" / "inc"
        files.mkdir(parents=True)
        (files / "a.bi").write_bytes(b"x = 1\r\n")
        cwd: list[Path] = []

        def run_proc(cmd, folder, stdout_path, timeout, **_):
            cwd.append(Path(folder))
            Path(cmd[-1]).write_bytes(b"Print 1\r\n")
            return 0, False

        args = SimpleNamespace(qb64=Path("qb64pe.exe"))
        with mock.patch.object(rlt, "run_proc", run_proc), mock.patch.object(rlt, "clear_temp"):
            rlt.format_corpus_test(
                self.src, args, self.results, self.results, self.sets, self.format_root
            )
        self.assertTrue((cwd[0] / "inc" / "a.bi").is_file())
        self.assertTrue((cwd[0] / "p.bas").is_file())

    # The other layout settings (m5b-format-settings, design D1).

    def listed(self, text: bytes = b"# a comment\ns/g/p.bas  # what it reaches\n"):
        """Writes the format suite's settings.list, the programs that are also formatted under the
        other layout settings."""
        (self.format_root / "settings.list").write_bytes(text)

    def variant_rec(self, variant: str = "autoindentsize=2") -> Path:
        """The recorded file of the program under a variant of the settings."""
        return self.format_root / "settings" / variant / "s" / "g" / "p.bas"

    def test_a_variants_flags_are_the_defaults_with_its_setting_in_place(self):
        """A variants flags are the defaults with its setting in place."""
        flags = rlt.format_flags("autoindentsize=2")
        self.assertEqual(len(flags), len(rlt.FORMAT_DEFAULTS))
        self.assertIn("-f:autoindentsize=2", flags)
        self.assertNotIn("-f:autoindentsize=4", flags)
        self.assertEqual(rlt.format_flags(), rlt.FORMAT_DEFAULTS)
        for variant in rlt.FORMAT_VARIANTS:
            self.assertNotEqual(rlt.format_flags(variant), rlt.FORMAT_DEFAULTS)
        for bad in ("autoindentsize", "tabs=1", "autoindent="):
            with self.assertRaises(ValueError):
                rlt.format_flags(bad)

    def test_the_list_gives_each_program_with_its_line(self):
        """The list gives each program with its line."""
        self.listed()
        self.assertEqual(rlt.settings_list(self.format_root / "settings.list"), {"s/g/p.bas": 2})
        targets = rlt.format_variant_targets(self.format_root)
        self.assertEqual(len(targets), len(rlt.FORMAT_VARIANTS))
        self.assertIn(self.variant_rec(), targets)
        self.assertEqual(rlt.format_variant_targets(self.format_root, "other"), [])

    def test_a_variants_recordings_come_after_the_sets_and_are_not_a_set(self):
        """A variants recordings come after the sets and are not a set."""
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\r\n")
        self.variant_rec().parent.mkdir(parents=True)
        self.variant_rec().write_bytes(b"PRINT 1\r\n")
        (self.format_root / "t").mkdir()
        (self.format_root / "t" / "q.bas").write_bytes(b"Print 2\r\n")
        found = rlt.format_recordings(self.format_root)
        self.assertEqual(found, [self.rec, self.format_root / "t" / "q.bas", self.variant_rec()])
        place = rlt.format_place(self.variant_rec(), self.sets, self.format_root)
        self.assertEqual(place, ("autoindentsize=2", "s", Path("g") / "p.bas"))

    def test_recording_a_variant_passes_its_setting_and_writes_under_its_folder(self):
        """Recording a variant passes its setting and writes under its folder."""
        self.listed()
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\r\n")
        r = self.run_test(self.variant_rec("keywordcapitals=1"), "qb64pe.exe", b"PRINT 1\r\n")
        self.assertEqual(
            (r.status, r.test, r.detail), ("PASS", "settings/keywordcapitals=1/s/g/p", "recorded")
        )
        self.assertEqual(self.variant_rec("keywordcapitals=1").read_bytes(), b"PRINT 1\r\n")
        self.assertIn("-f:keywordcapitals=1", self.calls[0])
        self.assertNotIn("-f:keywordcapitals=0", self.calls[0])
        self.assertEqual(self.calls[0][-3], "p.bas")

    def test_a_listed_program_with_no_default_recording_fails_naming_the_line(self):
        """A listed program with no default recording fails naming the line."""
        self.listed()
        r = self.run_test(self.variant_rec(), "qb64pe.exe", b"Print 1\r\n")
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"))
        self.assertIn("settings.list line 2", r.detail)
        self.assertFalse(self.variant_rec().exists())
        self.assertEqual(self.calls, [])

    def test_a_variant_recording_the_list_does_not_name_fails(self):
        """A variant recording the list does not name fails."""
        self.listed(b"")
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\r\n")
        self.variant_rec().parent.mkdir(parents=True)
        self.variant_rec().write_bytes(b"Print 1\r\n")
        r = self.run_test(self.variant_rec(), "qb64rust.exe", b"Print 1\r\n")
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"))
        self.assertIn("does not name", r.detail)

    def test_a_compare_of_a_variant_not_recorded_fails(self):
        """A compare of a variant not recorded fails."""
        self.listed()
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\r\n")
        r = self.run_test(self.variant_rec(), "qb64rust.exe", b"Print 1\r\n")
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"))
        self.assertIn("not recorded", r.detail)

    def test_a_compare_of_a_variant_names_it_and_the_first_line_that_differs(self):
        """A compare of a variant names it and the first line that differs."""
        self.listed()
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\r\n")
        rec = self.variant_rec("keywordcapitals=1")
        rec.parent.mkdir(parents=True)
        rec.write_bytes(b"PRINT 1\r\n")
        r = self.run_test(rec, "qb64rust.exe", b"Print 1\r\n")
        self.assertEqual(
            (r.status, r.stage, r.test), ("FAIL", "result", "settings/keywordcapitals=1/s/g/p")
        )
        self.assertIn("line 1", r.detail)
        self.assertIn("-f:keywordcapitals=1", self.calls[0])

    def test_an_unknown_variant_folder_fails(self):
        """An unknown variant folder fails."""
        self.listed()
        self.rec.parent.mkdir(parents=True)
        self.rec.write_bytes(b"Print 1\r\n")
        rec = self.variant_rec("tabs=1")
        rec.parent.mkdir(parents=True)
        rec.write_bytes(b"Print 1\r\n")
        r = self.run_test(rec, "qb64rust.exe", b"Print 1\r\n")
        self.assertEqual((r.status, r.stage), ("FAIL", "expected"))
        self.assertIn("not a layout setting", r.detail)


class BuildCacheLimit(unittest.TestCase):
    """--build-cache-limit: the entries used longest ago go first, each with its licence file."""

    def entry(self, d: Path, name: str, size: int, age: float) -> Path:
        """Writes a cache entry of `size` bytes last written `age` seconds ago."""
        p = d / name
        p.write_bytes(b"x" * size)
        t = time.time() - age
        os.utime(p, (t, t))
        return p

    def test_removes_the_entries_used_longest_ago_down_to_the_limit(self):
        """Removes the entries used longest ago down to the limit."""
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            new = self.entry(d, "new.exe", 400, 10)
            mid = self.entry(d, "mid.exe", 400, 100)
            old = self.entry(d, "old.exe", 400, 1000)
            lic = self.entry(d, "old.exe.license.txt", 50, 1000)
            removed, gone, kept = rlt.prune_build_cache(d, 900)
            self.assertEqual((removed, gone, kept), (1, 450, 800))
            self.assertTrue(new.exists() and mid.exists())
            self.assertFalse(old.exists() or lic.exists())

    def test_removes_only_stale_part_files_and_leaves_others_alone(self):
        """Removes only stale part files and leaves others alone."""
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp)
            fresh = self.entry(d, "k.123.part", 10, 60)
            stale = self.entry(d, "k.456.part", 10, rlt.STALE_PART_SECONDS + 60)
            other = self.entry(d, "notes.txt", 10, 10_000_000)
            removed, gone, kept = rlt.prune_build_cache(d, 10**9)
            self.assertEqual((removed, gone, kept), (0, 10, 0))
            self.assertTrue(fresh.exists() and other.exists())
            self.assertFalse(stale.exists())

    def test_a_missing_folder_is_no_error(self):
        """A missing folder is no error."""
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(rlt.prune_build_cache(Path(tmp) / "none", 0), (0, 0, 0))


class AddPrefix(unittest.TestCase):
    """--suite addprefix (add_prefix_test.sh): the converter built from a scratch clone, run on a copy of the
    case, which it rewrites in place, and the copy compared with addprefix.output."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        base = Path(self.tmp.name)
        self.clone, self.results = base / "clone", base / "results"
        self.results.mkdir()
        self.bas = rlt.addprefix_sources(self.clone)[0]
        self.bas.parent.mkdir(parents=True)
        self.bas.write_bytes(b"' the converter\n")
        cases = self.clone / "tests" / "converter_tests"
        cases.mkdir(parents=True)
        (cases / "addprefix.bas").write_bytes(b"$noprefix\nx as integer64\n")
        (cases / "addprefix.output").write_bytes(b"'$noprefix removed here\nx as _integer64\n")

    def go(
        self,
        converted=b"'$noprefix removed here\nx as _integer64\n\n",
        compile_rc=0,
        run_rc=0,
        qb64="qb64rust.exe",
    ):
        """Runs `addprefix_test` with a fake converter and compiler; returns the result and the
        commands called."""
        calls = []

        def run_proc(args, cwd, stdout_path, timeout, **_):
            calls.append(list(args))
            stdout_path.write_bytes(b"")
            if "-x" in args:
                Path(args[args.index("-o") + 1]).write_bytes(b"exe")
                return compile_rc, False
            # The converter moves the file to its backup and writes the converted text in its place.
            target = Path(args[1])
            target.rename(target.with_name("addprefix-noprefix.bas"))
            target.write_bytes(converted)
            return run_rc, False

        args = SimpleNamespace(qb64=Path(qb64))
        with mock.patch.object(rlt, "run_proc", run_proc):
            r = rlt.addprefix_test(self.bas, args, self.results, self.clone)
        return r, calls

    def test_only_qb64pe_clears_and_copies_the_clones_compile_log(self):
        """Only qb64pe clears and copies the clones compile log."""
        temp = self.clone / "internal" / "temp"
        temp.mkdir(parents=True)
        log = self.results / "addprefix-compilelog.txt"
        (temp / "compilelog.txt").write_bytes(b"a log of qb64pe")
        for qb64, old in (("qb64rust.exe", False), ("qb64pe.exe", True)):
            log.write_bytes(b"a log of an earlier qb64pe run")
            with mock.patch.object(rlt, "clear_temp") as clear:
                r, _ = self.go(qb64=qb64)
            self.assertEqual(r.status, "PASS")
            self.assertEqual((clear.called, log.is_file()), (old, old), qb64)

    def test_a_kept_build_folder_of_an_earlier_run_is_removed(self):
        """A kept build folder of an earlier run is removed."""
        kept = self.results / "AddPREFIX.exe.build"
        kept.mkdir()
        (kept / "main.cpp").write_bytes(b"")
        r, _ = self.go()
        self.assertEqual(r.status, "PASS")
        self.assertFalse(kept.exists())

    def test_the_converted_copy_passes_with_trailing_newlines_ignored(self):
        """The converted copy passes with trailing newlines ignored."""
        r, calls = self.go()
        self.assertEqual(r.status, "PASS")
        self.assertEqual(
            calls[1], [str(self.results / "AddPREFIX.exe"), str(self.results / "addprefix.bas")]
        )
        # A second run finds the backup of the first and still converts a fresh copy of the case.
        r, _ = self.go()
        self.assertEqual(r.status, "PASS")
        self.assertEqual(
            (self.clone / "tests" / "converter_tests" / "addprefix.bas").read_bytes()[:9],
            b"$noprefix",
        )

    def test_another_text_fails(self):
        """Another text fails."""
        r, _ = self.go(converted=b"x as integer64\n")
        self.assertEqual((r.status, r.stage), ("FAIL", "result"))

    def test_a_failed_build_or_run_fails(self):
        """A failed build or run fails."""
        r, calls = self.go(compile_rc=1)
        self.assertEqual((r.status, r.stage, len(calls)), ("FAIL", "compile", 1))
        r, _ = self.go(run_rc=1)
        self.assertEqual((r.status, r.stage), ("FAIL", "convert"))


class Qbasic(unittest.TestCase):
    """--suite qbasic: one program compiled; qb64pe's compile log copied only from a qb64pe build."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        base = Path(self.tmp.name)
        self.clone, self.results = base / "clone", base / "results"
        self.results.mkdir()
        self.bas = self.clone / "tests" / "qbasic_testcases" / "misc" / "p.bas"
        self.bas.parent.mkdir(parents=True)
        self.bas.write_bytes(b"PRINT 1\n")
        temp = self.clone / "internal" / "temp"
        temp.mkdir(parents=True)
        (temp / "compilelog.txt").write_bytes(b"a log of qb64pe")

    def go(self, qb64: str):
        """Runs `qbasic_test` with a fake compiler; returns the result and whether the clone's temp
        folder was cleared."""

        def run_proc(args, cwd, stdout_path, timeout, **_):
            stdout_path.write_bytes(b"")
            Path(args[args.index("-o") + 1]).write_bytes(b"exe")
            return 0, False

        args = SimpleNamespace(qb64=Path(qb64))
        with (
            mock.patch.object(rlt, "run_proc", run_proc),
            mock.patch.object(rlt, "clear_temp") as clear,
        ):
            r = rlt.qbasic_test(self.bas, args, self.results, self.clone)
        return r, clear.called

    def test_only_qb64pe_clears_and_copies_the_clones_compile_log(self):
        """Only qb64pe clears and copies the clones compile log."""
        log = self.results / "misc-p-compilelog.txt"
        for qb64, old in (("qb64rust.exe", False), ("qb64pe.exe", True)):
            log.write_bytes(b"a log of an earlier qb64pe run")
            r, cleared = self.go(qb64)
            self.assertEqual(r.status, "PASS")
            self.assertEqual((cleared, log.is_file()), (old, old), qb64)

    def test_a_kept_build_folder_of_an_earlier_run_is_removed(self):
        """A kept build folder of an earlier run is removed."""
        kept = self.results / "misc-p-output.exe.build"
        kept.mkdir()
        r, _ = self.go("qb64rust.exe")
        self.assertEqual(r.status, "PASS")
        self.assertFalse(kept.exists())


class Jobs(unittest.TestCase):
    """jobs_problem: which suites take --jobs above 1, with which compiler."""

    root = Path("clone")
    new, old = Path("qb64rust.exe"), Path("clone") / rlt.QB64PE

    def test_the_qbasic_suite_takes_jobs_with_the_new_compiler_only(self):
        """The qbasic suite takes jobs with the new compiler only."""
        self.assertIsNone(rlt.jobs_problem(8, "qbasic", False, self.new, self.root))
        self.assertIn("--suite qbasic", rlt.jobs_problem(8, "qbasic", False, self.old, self.root))

    def test_the_other_suites_as_before(self):
        """The other suites as before."""
        for suite in ("corpus", "compile", "verification", "format-corpus"):
            self.assertIsNone(rlt.jobs_problem(8, suite, False, self.new, self.root), suite)
        self.assertIsNone(rlt.jobs_problem(8, "corpus", False, self.old, self.root))
        self.assertIsNotNone(rlt.jobs_problem(8, "compile", False, self.old, self.root))
        self.assertIsNotNone(rlt.jobs_problem(8, "verification", False, self.old, self.root))
        self.assertIsNotNone(rlt.jobs_problem(8, "format", False, self.new, self.root))
        self.assertIsNotNone(rlt.jobs_problem(8, "addprefix", False, self.new, self.root))
        self.assertIsNotNone(rlt.jobs_problem(8, "corpus", True, self.new, self.root))
        self.assertIsNone(rlt.jobs_problem(1, "format", True, self.old, self.root))


NODE = Path("emsdk/node/24.19.0_64bit/node.exe")


class WasmCorpus(CorpusFixture):
    """--platform wasm on a corpus program (spec testing/golden-corpus, "The runner for the wasm target" and "What a
    wasm run is judged by"; design D7 of wasm-console)."""

    def run_wasm(self, tools: Tools, **more):
        """Runs the test for the wasm platform with the fake tools."""
        with mock.patch.object(rlt, "wasm_node", lambda: NODE):
            return self.run_test(tools, platform="wasm", **more)

    def test_built_with_the_target_and_run_by_node(self):
        """Built with the target and run by node."""
        self.sidecar("output", b"1\n")
        tools = Tools(runs=[b"1\n"])
        r = self.run_wasm(tools)
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertEqual(
            tools.compile_cmd[
                tools.compile_cmd.index("-x") + 1 : tools.compile_cmd.index("-x") + 3
            ],
            ["--target", "wasm"],
        )
        out = Path(tools.compile_cmd[tools.compile_cmd.index("-o") + 1])
        self.assertEqual(out.name, "p.js")
        # The run line is the SDK's Node on the .js file, never press_any_key.py.
        self.assertEqual(tools.run_cmds, [[str(NODE), str(out)]])

    def test_the_wasm_file_stays_for_the_run(self):
        # reset_folder keeps both files of the build.
        """The wasm file stays for the run."""
        self.sidecar("output", b"1\n")
        tools = Tools(runs=[b"1\n"])

        def compile_and_wasm(args, cwd, stdout_path, timeout, **kw):
            rc = Tools.__call__(tools, args, cwd, stdout_path, timeout, **kw)
            if "-x" in args:
                Path(args[args.index("-o") + 1]).with_suffix(".wasm").write_bytes(b"\0asm")
            return rc

        with (
            mock.patch.object(rlt, "wasm_node", lambda: NODE),
            mock.patch.object(rlt, "run_proc", compile_and_wasm),
        ):
            args = SimpleNamespace(
                qb64=Path("qb64rust.exe"),
                record=False,
                cpp_opt=False,
                copies=None,
                pass_cache=None,
                platform="wasm",
            )
            r = rlt.corpus_test(self.bas, args, self.results, self.clone, self.corpus, {})
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertIn("p.wasm", tools.run_files[0])

    def test_a_window_program_runs_in_the_browser_launcher(self):
        # A build that wrote a page (OpenSpec change wasm-window) is run by tools/wasm/browser.mjs on the page, which
        # stays in the folder of the run with the .js and .wasm files.
        """A window program runs in the browser launcher."""
        self.sidecar("output", b"1\n")
        tools = Tools(runs=[b"1\n"])

        def compile_with_page(args, cwd, stdout_path, timeout, **kw):
            rc = Tools.__call__(tools, args, cwd, stdout_path, timeout, **kw)
            if "-x" in args:
                out = Path(args[args.index("-o") + 1])
                out.with_suffix(".wasm").write_bytes(b"\0asm")
                out.with_suffix(".html").write_bytes(b"<!doctype html>")
            return rc

        with (
            mock.patch.object(rlt, "wasm_node", lambda: NODE),
            mock.patch.object(rlt, "run_proc", compile_with_page),
            mock.patch.object(rlt, "browser_found", lambda: True),
        ):
            args = SimpleNamespace(
                qb64=Path("qb64rust.exe"),
                record=False,
                cpp_opt=False,
                copies=None,
                pass_cache=None,
                platform="wasm",
            )
            r = rlt.corpus_test(self.bas, args, self.results, self.clone, self.corpus, {})
        self.assertEqual(r.status, "PASS", r.detail)
        run = tools.run_cmds[0]
        self.assertEqual(run[:2], [str(NODE), str(rlt.BROWSER_LAUNCHER)])
        self.assertEqual(Path(run[2]).name, "p.html")
        self.assertIn("p.html", tools.run_files[0])

        # Where browser.mjs finds no Chrome or Edge, the page is built and skipped, not run and failed.
        tools.run_cmds.clear()
        with (
            mock.patch.object(rlt, "wasm_node", lambda: NODE),
            mock.patch.object(rlt, "run_proc", compile_with_page),
            mock.patch.object(rlt, "browser_found", lambda: False),
        ):
            r = rlt.corpus_test(self.bas, args, self.results, self.clone, self.corpus, {})
        self.assertEqual((r.status, r.detail), ("SKIP", rlt.BROWSER_SKIP))
        self.assertEqual(tools.run_cmds, [])

    def test_judged_by_the_linux_sidecar(self):
        # A Linux file judges the wasm run; the shared recording judges Windows.
        """Judged by the linux sidecar."""
        self.sidecar("output", b" 1  2\r\n")
        self.sidecar("linux.output", b" 1            2\n")
        self.assertEqual(self.run_wasm(Tools(runs=[b" 1            2\n"])).status, "PASS")
        self.assert_fail(self.run_wasm(Tools(runs=[b" 1  2\n"])), "result")

    def test_linux_words_and_exit_status(self):
        # "Press enter to continue" is Linux's word for libqb's prompt; the exit status counts by its low 8 bits.
        """Linux words and exit status."""
        self.sidecar("output", b"1\n\nPress any key to continue")
        self.sidecar("exitcode", b"4294967295\n")
        r = self.run_wasm(Tools(runs=[b"1\n\nPress enter to continue"], run_rc=255))
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertEqual(rlt.exit_code_on("wasm", 4294967295), 255)

    def test_standard_input_as_on_linux(self):
        """Standard input as on linux."""
        self.sidecar("output", b"hi\n")
        self.sidecar("stdin", b"hi\n")
        tools = Tools(runs=[b"hi\n"])
        self.assertEqual(self.run_wasm(tools).status, "PASS")
        self.assertIsNotNone(tools.run_stdin[0])


class WasmVerification(VerificationFixture):
    """--platform wasm on a verification program: built with the target, run by Node, judged by its Linux file."""

    def test_wasm_built_and_run_as_on_linux(self):
        """Wasm built and run as on linux."""
        self.recorded(b"1\r\n7\r\nexit=0\n")
        (self.root / "v99_p.linux.out.txt").write_bytes(b"1\n5\nexit=0\n")
        tools = Tools(runs=[b"1\n5\n"])
        with mock.patch.object(rlt, "wasm_node", lambda: NODE):
            r = self.run_test(tools, platform="wasm")
        self.assertEqual(r.status, "PASS", r.detail)
        self.assertIn("--target", tools.compile_cmd)
        self.assertEqual(Path(tools.run_cmds[0][1]).name, "v99_p.js")
        self.assertEqual(tools.run_cmds[0][0], str(NODE))

    def test_node_exit_codes(self):
        # SYSTEM -1 under Node on Windows ends with 0xFFFFFFFF: 255 as on Linux, where Git Bash says 127 (v33_c03).
        """Node exit codes."""
        self.assertEqual(rlt.node_exit_code(0xFFFFFFFF), 255)
        self.assertEqual(rlt.node_exit_code(-3), 253)
        self.assertEqual(rlt.node_exit_code(3), 3)
        # A crash of Node itself is reported as Git Bash reports it.
        self.assertEqual(rlt.node_exit_code(0xC0000005), 139)
        self.assertEqual(
            rlt.verification_text(b"x\n", 0xFFFFFFFF, False, self.root, "wasm"), b"x\nexit=255\n"
        )
        self.assertEqual(
            rlt.verification_text(b"x\n", 0xFFFFFFFF, False, self.root), b"x\nexit=127\n"
        )


class WasmLists(unittest.TestCase):
    """known.wasm.list (spec testing/golden-corpus, "The wasm known list")."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.list = Path(self.tmp.name) / "known.wasm.list"

    def test_the_reasons_and_what_is_skipped(self):
        """The reasons and what is skipped."""
        self.list.write_text(
            "# programs\nv1\ttarget: SUB _GL\nv2\ttarget: SHELL\nv4\tfloat: quad\n"
            "v5\topen: a line differs\nv6\twidth: _OS$ is [WASM][32BIT]\n",
            encoding="utf-8",
        )
        known = rlt.load_wasm_list(self.list, "verification")
        self.assertEqual(len(known), 5)
        skipped = [k for k, why in known.items() if rlt.skipped_on("wasm", why)]
        self.assertEqual(skipped, ["verification:v1", "verification:v2"])
        # On the other platforms these reasons skip nothing; Linux's "windows" skips the wasm target too.
        self.assertFalse(
            any(rlt.skipped_on(p, why) for p in ("windows", "linux") for why in known.values())
        )
        self.assertTrue(rlt.skipped_on("wasm", "windows: kernel32"))

    def test_a_reason_outside_the_set(self):
        # Scenario "A reason outside the set": the line is named.
        """A reason outside the set."""
        self.list.write_text("v1\tlater: someday\n", encoding="utf-8")
        with self.assertRaisesRegex(
            ValueError, "the reason of v1 starts with none of target, float"
        ):
            rlt.load_wasm_list(self.list, "verification")
        # `offset` left the set when a pointer's size became the target's (OpenSpec change wasm-pointer-width),
        # and `window` when a window program came to run in a page (OpenSpec change wasm-window).
        for line in ("v3\toffset: _MEM\n", "v3\twindow: no $CONSOLE:ONLY\n"):
            self.list.write_text(line, encoding="utf-8")
            with self.assertRaisesRegex(
                ValueError, "the reason of v3 starts with none of target, float"
            ):
                rlt.load_wasm_list(self.list, "verification")

    def test_a_target_line_is_skipped_without_a_build(self):
        # Scenario "What the reasons mean": a `target` line is counted as skipped with its reason, no build started.
        """A target line is skipped without a build."""
        tools = Tools()
        bas = Path(self.tmp.name) / "v1.bas"
        bas.write_bytes(b"PRINT 1\n")
        args = SimpleNamespace(qb64=Path("qb64rust.exe"), platform="wasm")
        with mock.patch.object(rlt, "run_proc", tools):
            r = rlt.run_suite_test(
                "verification",
                bas,
                args=args,
                results=Path(self.tmp.name),
                qb_root=Path(self.tmp.name),
                corpus_root=Path(self.tmp.name),
                known={"verification:v1": "target: `SUB _GL`"},
            )
        self.assertEqual((r[0].status, r[0].detail), ("SKIP", "target: `SUB _GL`"))
        self.assertEqual(tools.compiles, 0)

    def test_a_listed_program_that_passes_is_news(self):
        # Scenario "A listed program that passes": a new pass, as for the other known lists.
        """A listed program that passes is news."""
        self.assertTrue(rlt.pass_is_news("verification:v4", "float: quad"))

    def test_the_lists_read(self):
        """The lists read."""
        args = SimpleNamespace(
            known_failures=Path("k.txt"), corpus_root=Path(self.tmp.name), platform="wasm"
        )
        with (
            mock.patch.object(rlt, "UPSTREAM_ROOT", Path(self.tmp.name)),
            mock.patch.object(rlt, "VERIFICATION_LISTS", Path(self.tmp.name)),
        ):
            _, files = rlt.known_lists(args, verification=True)
        self.assertEqual(
            [f.name for f in files],
            ["k.txt", "known.list"] + ["known.linux.list", "known.wasm.list"] * 3,
        )

    def test_the_wasm_lists_of_the_repo_read(self):
        """The wasm lists of the repo read."""
        for suite, folder in (("corpus", "corpus"), ("verification", "verification")):
            path = rlt.REPO / "tests" / folder / "known.wasm.list"
            if path.is_file():
                rlt.load_wasm_list(path, suite)


class WasmOptions(unittest.TestCase):
    """Tests of wasm options."""

    def main_with(self, *argv):
        """Runs the runner's `main` with the arguments; returns its exit code and stderr."""
        err = io.StringIO()
        with (
            mock.patch.object(sys, "argv", ["run_legacy_tests.py", *argv]),
            mock.patch.object(sys, "stderr", err),
        ):
            return rlt.main(), err.getvalue()

    def test_record_is_refused(self):
        # Scenario "Recording": there is no QB64pe build for the wasm target to record from.
        """Record is refused."""
        rc, err = self.main_with("--suite", "corpus", "--record", "--platform", "wasm")
        self.assertEqual(rc, 2)
        self.assertIn("the wasm target has no recordings of its own", err)

    def test_the_slice_list_splits_by_suite(self):
        """The slice list splits by suite."""
        import wasm_slice

        with tempfile.TemporaryDirectory() as d:
            lst = Path(d) / "slice.list"
            lst.write_text(
                "# kinds\nverification/v1\ncorpus/slice/s1  # a comment\nverification/v2\n",
                encoding="utf-8",
            )
            self.assertEqual(
                wasm_slice.split(lst), {"verification": ["v1", "v2"], "corpus": ["slice/s1"]}
            )
            lst.write_text("upstream/x\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "not verification/<name> or corpus"):
                wasm_slice.split(lst)
        # The repository's list reads, and names programs of both suites.
        names = wasm_slice.split(rlt.REPO / "tests" / "wasm" / "slice.list")
        self.assertTrue(names["verification"] and names["corpus"])

    def test_other_suites_are_refused(self):
        """Other suites are refused."""
        rc, err = self.main_with("--suite", "compile", "--platform", "wasm")
        self.assertEqual(rc, 2)
        self.assertIn("--platform wasm takes --suite corpus or verification", err)


class Sanitizer(unittest.TestCase):
    """--sanitize address and --divergence (spec testing/check-workflow, "The sanitizer step")."""

    def main_with(self, *argv):
        """Runs the runner's `main` with the arguments; returns its exit code and stderr."""
        err = io.StringIO()
        with (
            mock.patch.object(sys, "argv", ["run_legacy_tests.py", *argv]),
            mock.patch.object(sys, "stderr", err),
        ):
            return rlt.main(), err.getvalue()

    def test_the_compile_line_takes_the_option(self):
        """A --sanitize run builds each program with `--sanitize address`; any other run without it."""
        self.assertEqual(
            rlt.instrument_flags(SimpleNamespace(sanitize="address")), ["--sanitize", "address"]
        )
        self.assertEqual(rlt.instrument_flags(SimpleNamespace(sanitize=None)), [])

    def test_the_environment_sends_reports_to_the_results_folder(self):
        """The reports go to files in the results folder, earlier ones are removed, leaks are not looked for, and
        the toolchain's tools come first on PATH."""
        with tempfile.TemporaryDirectory() as d:
            results = Path(d) / "results"
            results.mkdir()
            (results / f"{rlt.SANITIZER_LOG}.123").write_text("old", encoding="utf-8")
            (results / "other.txt").write_text("kept", encoding="utf-8")
            env = {"PATH": "before"}
            rlt.sanitizer_setup(results, Path(d) / "bin", env)
            self.assertEqual(sorted(p.name for p in results.iterdir()), ["other.txt"])
            self.assertEqual(
                env["ASAN_OPTIONS"], f"detect_leaks=0:log_path='{results / rlt.SANITIZER_LOG}'"
            )
            self.assertEqual(env["PATH"], f"{Path(d) / 'bin'}{os.pathsep}before")
            env = {"PATH": "before"}
            rlt.sanitizer_setup(results, None, env)
            self.assertEqual(env["PATH"], "before")

    def test_a_sanitizer_run_leaves_the_log_off(self):
        """The environment of a --sanitize run does not turn libqb's log on; any other run's does."""
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / "log.txt"
            ours = {"ASAN_OPTIONS": f"detect_leaks=0:log_path='{Path(d) / rlt.SANITIZER_LOG}'"}
            with mock.patch.dict(os.environ, ours):
                self.assertNotIn("QB64PE_LOG_HANDLERS", rlt.run_env("y", log))
                env = rlt.program_env()
                rlt.log_env(env, log)
                self.assertNotIn("QB64PE_LOG_HANDLERS", env)
            with mock.patch.dict(os.environ):
                os.environ.pop("ASAN_OPTIONS", None)
                self.assertEqual(rlt.run_env("y", log)["QB64PE_LOG_HANDLERS"], "file")
                env = rlt.program_env()
                rlt.log_env(env, log)
                self.assertEqual(env["QB64PE_LOG_FILE_PATH"], str(log))

    def test_each_report_is_a_line_and_its_text(self):
        """A report file gives its name with the error it names, and its whole text; no file gives nothing."""
        with tempfile.TemporaryDirectory() as d:
            results = Path(d)
            self.assertEqual(rlt.sanitizer_reports(results), [])
            report = [
                "=====",
                "==7==ERROR: AddressSanitizer: heap-use-after-free on address 0x1",
                "READ",
            ]
            (results / f"{rlt.SANITIZER_LOG}.7").write_text("\n".join(report), encoding="utf-8")
            (results / f"{rlt.SANITIZER_LOG}.9").write_text("cut short", encoding="utf-8")
            self.assertEqual(
                rlt.sanitizer_reports(results),
                [
                    (
                        f"{rlt.SANITIZER_LOG}.7: AddressSanitizer: heap-use-after-free on address 0x1",
                        "\n".join(report),
                    ),
                    (f"{rlt.SANITIZER_LOG}.9: a report with no ERROR line", "cut short"),
                ],
            )

    def test_the_options_that_do_not_combine_are_refused(self):
        """--sanitize takes no --pass-cache; --divergence is the verification suite's."""
        compiler = str(Path(sys.executable).with_name("qb64rust.exe"))
        rc, err = self.main_with(
            "--suite",
            "verification",
            "--qb64",
            compiler,
            "--sanitize",
            "address",
            "--pass-cache",
            "x",
        )
        self.assertEqual(rc, 2)
        self.assertIn("--sanitize applies to --suite corpus, verification or compile", err)
        rc, err = self.main_with("--suite", "corpus", "--qb64", compiler, "--divergence", "D-085")
        self.assertEqual(rc, 2)
        self.assertIn("--divergence applies to --suite verification without --record", err)

    def test_a_row_selects_the_programs_whose_sidecar_lists_it(self):
        """divergence_rows reads the sidecar in tests/verification/divergences; a program without one has none."""
        with tempfile.TemporaryDirectory() as d:
            folder = Path(d) / "divergences"
            folder.mkdir()
            (folder / "p.divergences").write_text("D-085  # an extension", encoding="utf-8")
            with mock.patch.object(rlt, "VERIFICATION_LISTS", Path(d)):
                self.assertEqual(rlt.divergence_rows("p"), {"D-085"})
                self.assertEqual(rlt.divergence_rows("q"), set())

    @unittest.skipUnless(os.name == "nt", "the step runs on Windows")
    def test_a_real_report_reaches_the_results_folder(self):
        """A program built with the sanitizer that reads freed memory, run in the environment sanitizer_setup
        gives, writes its report where sanitizer_reports finds it: ASAN_OPTIONS' quoted log_path holds, with a
        drive's colon and a blank, and the runtime loads from the toolchain's bin. Without this the step could
        pass a use of freed memory. A C program, so no BASIC build is needed."""
        tools = rlt.toolchain_bin(rlt.REPO / "target" / "release" / "qb64rust.exe")
        if tools is None:
            self.skipTest("no release compiler or no installed toolchain")
        with tempfile.TemporaryDirectory() as d:
            source = Path(d) / "freed.c"
            source.write_text(
                "#include <stdlib.h>\nint main(void) {\n    int *volatile p = malloc(16);\n    p[1] = 7;\n"
                "    free(p);\n    return p[1];\n}\n",
                encoding="ascii",
            )
            exe = Path(d) / "freed.exe"
            subprocess.run(
                [str(tools / "clang.exe"), "-fsanitize=address", "-g", str(source), "-o", str(exe)],
                check=True,
                capture_output=True,
                timeout=120,
            )
            results = Path(d) / "results folder"
            env = {k: v for k, v in os.environ.items() if k != "ASAN_OPTIONS"}
            rlt.sanitizer_setup(results, tools, env)
            run = subprocess.run([str(exe)], env=env, capture_output=True, text=True, timeout=60)
            self.assertNotEqual(run.returncode, 0)
            reports = rlt.sanitizer_reports(results)
            self.assertEqual(len(reports), 1, run.stderr)
            self.assertIn("AddressSanitizer: heap-use-after-free", reports[0][0])
            self.assertIn("freed.c:6", reports[0][1])

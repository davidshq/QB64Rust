"""Tests of qb45.py: the source as DOS reads it, the DOSBox configuration and the result text.

Run: python -m unittest discover -s tools/qb45 -p "test_*.py"
"""

import contextlib
import io
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import qb45

BC_CLEAN = """Microsoft (R) QuickBASIC Compiler Version 4.50
(C) Copyright Microsoft Corporation 1982-1988.
All rights reserved.
Simultaneously published in the U.S. and Canada.

44045 Bytes Available
43272 Bytes Free

    0 Warning Error(s)
    0 Severe  Error(s)
"""

BC_ERRORS = """Microsoft (R) QuickBASIC Compiler Version 4.50
(C) Copyright Microsoft Corporation 1982-1988.
All rights reserved.
Simultaneously published in the U.S. and Canada.
 00DC   0038    PRINT #1, a(1)
                          ^\x07 Wrong number of dimensions

44045 Bytes Available
43415 Bytes Free

    0 Warning Error(s)
    1 Severe  Error(s)
"""


class DosTextTest(unittest.TestCase):
    """Tests of dos text."""

    def test_line_ends_become_crlf(self):
        """Line ends become crlf."""
        self.assertEqual(qb45.dos_text("a\nb\n"), b"a\r\nb\r\n")
        self.assertEqual(qb45.dos_text("a\r\nb"), b"a\r\nb\r\n")


class ConfTest(unittest.TestCase):
    """Tests of conf."""

    def test_mounts_builds_and_exits(self):
        """Mounts builds and exits."""
        text = qb45.conf_text(pathlib.Path("Q"), pathlib.Path("W"))
        self.assertIn('mount c "Q"', text)
        self.assertIn('mount d "W"', text)
        self.assertIn("bc P.BAS /O /E /X /D; > P.CMP", text)
        self.assertTrue(text.rstrip().endswith("exit"))


class ResultTest(unittest.TestCase):
    """Tests of result."""

    def test_a_clean_build_shows_only_the_output(self):
        """A clean build shows only the output."""
        self.assertEqual(qb45.compile_messages(BC_CLEAN), [])
        self.assertEqual(qb45.result_text(BC_CLEAN, "x\r\n", False, 60), "x\n")

    def test_errors_are_kept_without_the_banner(self):
        """Errors are kept without the banner."""
        messages = qb45.compile_messages(BC_ERRORS)
        self.assertEqual(messages[0], " 00DC   0038    PRINT #1, a(1)")
        self.assertEqual(messages[1].strip(), "^ Wrong number of dimensions")
        self.assertIn("    1 Severe  Error(s)", messages)
        self.assertFalse(any("Bytes" in m or "Microsoft" in m for m in messages))

    def test_a_failed_link_is_shown_without_its_banner(self):
        """A failed link is shown without its banner."""
        link = (
            "\nMicrosoft (R) Overlay Linker  Version 3.69\n"
            "Copyright (C) Microsoft Corp 1983-1988.  All rights reserved.\n\n"
            "LINK : fatal error L1093: BCOM45.LIB : object not found\n"
        )
        text = qb45.result_text(BC_CLEAN, None, False, 60, link)
        self.assertEqual(
            text,
            "link (no executable):\nLINK : fatal error L1093: BCOM45.LIB : object not found\n"
            "(no OUT.TXT)\n",
        )

    def test_no_output_and_a_timeout_are_said(self):
        """No output and a timeout are said."""
        self.assertEqual(qb45.result_text(BC_CLEAN, None, False, 60), "(no OUT.TXT)\n")
        self.assertIn("timed out after 5 s", qb45.result_text(BC_CLEAN, "", True, 5))


class BcFinishedTest(unittest.TestCase):
    """Tests of bc finished."""

    def test_bc_finished_when_its_summary_is_there(self):
        """Bc finished when its summary is there."""
        self.assertTrue(qb45.bc_finished(BC_CLEAN))
        self.assertTrue(qb45.bc_finished(BC_ERRORS))

    def test_bc_did_not_finish_without_its_summary(self):
        # No P.CMP (read as ""), an empty one, or BC's banner alone: the run of 2026-11-02 that gave
        # neither messages nor OUT.TXT.
        """Bc did not finish without its summary."""
        banner_only = "\n".join(BC_CLEAN.split("\n")[:4]) + "\n"
        for log in ("", "\r\n", banner_only):
            self.assertFalse(qb45.bc_finished(log), repr(log))

    def test_the_message_says_whether_dosbox_hung(self):
        """The message says whether dosbox hung."""
        hung = qb45.Run("", False, True, False)
        ended = qb45.Run("", False, False, False)
        self.assertIn("timed out after 60 s", qb45.no_build_message(hung, 60))
        self.assertIn("DOSBox ended first", qb45.no_build_message(ended, 60))


PDS_CLEAN = """Microsoft (R) BASIC Compiler Version 7.10
Copyright (C) Microsoft Corporation 1982-1990. All rights reserved.

46110 Bytes Available
45529 Bytes Free

    0 Warning Error(s)
    0 Severe  Error(s)
"""


class PdsTest(unittest.TestCase):
    """Tests of pds."""

    def test_pds_banner_is_dropped(self):
        """Pds banner is dropped."""
        self.assertTrue(qb45.bc_finished(PDS_CLEAN))
        self.assertEqual(qb45.compile_messages(PDS_CLEAN), [])

    def test_pds_link_banner_is_dropped(self):
        """Pds link banner is dropped."""
        link = (
            "\nMicrosoft (R) Segmented-Executable Linker  Version 5.10\n"
            "Copyright (C) Microsoft Corp 1984-1990.  All rights reserved.\n\n"
            "LINK : fatal error L1104: BCL71ENR.LIB : not valid library\n"
        )
        text = qb45.result_text(PDS_CLEAN, None, False, 60, link)
        self.assertNotIn("Microsoft", text)
        self.assertIn("L1104", text)


NO_BUILD = qb45.Run("", False, False, False)


class MainTest(unittest.TestCase):
    """Tests of main."""

    def main_with(self, results):
        """Runs main --record on a program with run() giving results; returns (status, record or
        None, stderr, the number of runs)."""
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "BC.EXE").write_bytes(b"")
            dosbox = root / "DOSBox.exe"
            dosbox.write_bytes(b"")
            bas = root / "p.bas"
            bas.write_text("PRINT 1\n", encoding="utf-8")
            err = io.StringIO()
            with (
                mock.patch.object(qb45, "run", side_effect=results) as run,
                contextlib.redirect_stdout(io.StringIO()),
                contextlib.redirect_stderr(err),
            ):
                status = qb45.main(
                    ["--qb45", str(root), "--dosbox", str(dosbox), "--record", str(bas)]
                )
            record = root / "p.qb45.txt"
            text = record.read_text(encoding="utf-8") if record.exists() else None
            return status, text, err.getvalue(), run.call_count

    def test_a_run_with_no_build_is_tried_twice_and_not_recorded(self):
        """A run with no build is tried twice and not recorded."""
        status, record, err, runs = self.main_with([NO_BUILD, NO_BUILD])
        self.assertEqual((status, record, runs), (1, None, 2))
        self.assertIn("nothing recorded", err)

    def test_what_bc_wrote_is_shown_when_it_did_not_finish(self):
        # BC stopped after a message, before its summary: the message goes to stderr, not a record.
        """What bc wrote is shown when it did not finish."""
        stopped = "\n".join(BC_ERRORS.split("\n")[:6]) + "\n"
        self.assertFalse(qb45.bc_finished(stopped))
        result = qb45.Run("", False, False, False, stopped)
        status, record, err, runs = self.main_with([result, result])
        self.assertEqual((status, record, runs), (1, None, 2))
        self.assertIn("^ Wrong number of dimensions", err)
        self.assertNotIn("Microsoft", err)

    def test_the_log_says_when_bc_wrote_nothing_but_its_banner(self):
        """The log says when bc wrote nothing but its banner."""
        banner_only = "\n".join(BC_CLEAN.split("\n")[:4]) + "\n"
        self.assertIn("no messages from BC", qb45.unfinished_log(banner_only))
        self.assertIn("no P.CMP", qb45.unfinished_log(""))

    def test_a_second_run_that_builds_is_recorded(self):
        """A second run that builds is recorded."""
        status, record, err, runs = self.main_with([NO_BUILD, qb45.Run("1\n", True, False, False)])
        self.assertEqual((status, record, runs), (0, "1\n", 2))
        self.assertNotIn("warning", err)

    def test_pds71_records_beside_the_program_as_pds71_txt(self):
        """Pds71 records beside the program as pds71 txt."""
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            for name in ("BC.EXE", "BCL71ENR.LIB", "DOSBox.exe"):
                (root / name).write_bytes(b"")
            bas = root / "p.bas"
            bas.write_text("PRINT 1\n", encoding="utf-8")
            with (
                mock.patch.object(qb45, "run", return_value=qb45.Run("1\n", True, False, False)),
                contextlib.redirect_stdout(io.StringIO()),
            ):
                status = qb45.main(
                    ["--compiler", "pds71", "--pds71", str(root), "--dosbox",
                     str(root / "DOSBox.exe"), "--record", str(bas)]
                )  # fmt: skip
            self.assertEqual(status, 0)
            self.assertEqual((root / "p.pds71.txt").read_text(encoding="utf-8"), "1\n")
            self.assertFalse((root / "p.qb45.txt").exists())

    def test_pds71_without_its_library_is_refused(self):
        """Pds71 without its library is refused."""
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "BC.EXE").write_bytes(b"")
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                status = qb45.main(["--compiler", "pds71", "--pds71", str(root), "p.bas"])
            self.assertEqual(status, 2)
            self.assertIn("BCL71ENR.LIB missing", err.getvalue())

    def test_pds71_folder_alone_picks_pds71(self):
        # --pds71 without --compiler: PDS 7.1 runs, and its record is .pds71.txt, never .qb45.txt.
        """Pds71 folder alone picks pds71."""
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            for name in ("BC.EXE", "BCL71ENR.LIB", "DOSBox.exe"):
                (root / name).write_bytes(b"")
            bas = root / "p.bas"
            bas.write_text("PRINT 1\n", encoding="utf-8")
            with (
                mock.patch.object(qb45, "run", return_value=qb45.Run("1\n", True, False, False)),
                contextlib.redirect_stdout(io.StringIO()),
            ):
                status = qb45.main(
                    ["--pds71", str(root), "--dosbox", str(root / "DOSBox.exe"), "--record",
                     str(bas)]
                )  # fmt: skip
            self.assertEqual(status, 0)
            self.assertTrue((root / "p.pds71.txt").exists())
            self.assertFalse((root / "p.qb45.txt").exists())

    def test_a_folder_of_the_other_compiler_is_refused(self):
        """A folder of the other compiler is refused."""
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            status = qb45.main(["--compiler", "qb45", "--pds71", "x", "p.bas"])
        self.assertEqual(status, 2)
        self.assertIn("--pds71 does not go with --compiler qb45", err.getvalue())

    def test_both_folders_without_a_compiler_are_refused(self):
        """Both folders without a compiler are refused."""
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            status = qb45.main(["--qb45", "x", "--pds71", "y", "p.bas"])
        self.assertEqual(status, 2)
        self.assertIn("give only one of --qb45 and --pds71, or --compiler", err.getvalue())
        self.assertNotIn("does not go with", err.getvalue())

    def test_a_run_with_no_out_txt_is_recorded_with_a_warning(self):
        """A run with no out txt is recorded with a warning."""
        silent = qb45.Run("(no OUT.TXT)\n", True, False, True)
        status, record, err, runs = self.main_with([silent])
        self.assertEqual((status, record, runs), (0, "(no OUT.TXT)\n", 1))
        self.assertIn("wrote no OUT.TXT", err)


if __name__ == "__main__":
    unittest.main()

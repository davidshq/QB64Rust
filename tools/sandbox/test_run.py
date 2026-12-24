"""Tests of tools/sandbox/run.py without a sandbox or the test VM: python -m unittest tools/sandbox/test_run.py"""

from __future__ import annotations

import hashlib
import io
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
import zlib
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import run  # pylint: disable=wrong-import-position,import-error

# No test starts the test VM or runs tools/winvm/run.ps1: both are replaced for the whole module, and a test that
# reaches either fails. The tests of vm_check and vm_run call the originals with a fake runner.
VM_CHECK, VM_RUN_ONCE = run.vm_check, run.vm_run
PROGRAMS, JUDGE = run.programs, run.judge


def _no_vm(*_args, **_kwargs):
    """Stands in for the VM's functions: a test that reaches the VM fails."""
    raise AssertionError("a test reached the test VM")


run.vm_check = _no_vm
run.vm_run = _no_vm


def _no_scale(*_args, **_kwargs):
    """Stands in for the display scale's functions in a VM run: reading or setting the host's scale
    fails the test."""
    raise AssertionError("a run in the test VM read or set the host's display scale")


COUNTS = "coverage 2\nfile\t0\t0123456789abcdef\t{prog}.bas\n0\t3\t1\t{n}\t{names}\nend\n"
LIST_TEXT = (
    "# a comment\n_SCREENMOVE\tsandbox moves the window\n_MOUSEMOVE\tsandbox\nLPRINT\tprinter\n"
)


class Folder(unittest.TestCase):
    """Tests of folder."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        self.family = self.root / "family"
        self.results = self.root / "results"
        self.family.mkdir()
        self.results.mkdir()

    def tearDown(self):
        """Remove what setUp made."""
        self._tmp.cleanup()

    def result(self, name: str, exit_code: str | None, out: str | None = None) -> None:
        """Writes a program's result folder: its exit code and output when given."""
        d = self.results / name
        d.mkdir(parents=True, exist_ok=True)
        if exit_code is not None:
            (d / "exit").write_text(exit_code + "\n", encoding="ascii")
        if out is not None:
            (d / "out.txt").write_bytes(out.encode("latin-1"))


class TestQb64peRejects(Folder):
    """Tests of qb64pe_rejects."""

    def test_strings_and_extensions_lines(self):
        """A $STRINGS or $EXTENSIONS line, in any letter case and after a comment, marks the program; others do not."""
        cases = {
            "utf8": "' typed text\n$STRINGS:UTF8\nPRINT 1\n",
            "ext": "  $extensions:collections\n",
            "plain": '\' $STRINGS in a comment\nPRINT "$STRINGS"\n',
        }
        for name, text in cases.items():
            (self.family / f"{name}.bas").write_text(text, encoding="utf-8")
        self.assertTrue(run.qb64pe_rejects(self.family / "utf8.bas"))
        self.assertTrue(run.qb64pe_rejects(self.family / "ext.bas"))
        self.assertFalse(run.qb64pe_rejects(self.family / "plain.bas"))


class TestWsb(unittest.TestCase):
    """Tests of wsb."""

    def test_nothing_shared_but_the_one_folder(self):
        """Nothing shared but the one folder."""
        host = Path(r"X:\some & where\target\sandbox\run")
        text = run.wsb(host)
        root = ET.fromstring(text)
        for setting in (
            "Networking",
            "ClipboardRedirection",
            "PrinterRedirection",
            "AudioInput",
            "VideoInput",
        ):
            self.assertEqual(root.findtext(setting), "Disable", setting)
        folders = root.findall("MappedFolders/MappedFolder")
        self.assertEqual(len(folders), 1)
        self.assertEqual(folders[0].findtext("HostFolder"), str(host))
        self.assertEqual(folders[0].findtext("SandboxFolder"), r"C:\run")
        self.assertEqual(folders[0].findtext("ReadOnly"), "false")
        self.assertIn(r"C:\run\inside.ps1", root.findtext("LogonCommand/Command"))

    def test_the_sandbox_shuts_itself_down(self):
        # inside.ps1 shuts the machine down only when asked: the sandbox asks, the test VM does not.
        """The sandbox shuts itself down."""
        command = ET.fromstring(run.wsb(Path(r"X:\r"))).findtext("LogonCommand/Command")
        self.assertTrue(command.endswith(r"C:\run\inside.ps1 -Shutdown"), command)

    def test_no_host_path_but_the_one_passed(self):
        """No host path but the one passed."""
        text = run.wsb(Path(r"Q:\only\this"))
        self.assertEqual(text.count(":\\"), text.count(r"Q:\only\this") + text.count(r"C:\run"))
        self.assertNotIn(str(run.REPO), text)


class TestRefusal(unittest.TestCase):
    """Tests of refusal."""

    def test_not_installed(self):
        """Not installed."""
        why = run.refusal(False, [])
        self.assertIn(run.FEATURE, why)

    def test_a_sandbox_running(self):
        """A sandbox running."""
        why = run.refusal(True, ["WindowsSandboxRemoteSession.exe"])
        self.assertIn("a sandbox is running", why)
        self.assertIn("WindowsSandboxRemoteSession.exe", why)

    def test_free_to_run(self):
        """Free to run."""
        self.assertIsNone(run.refusal(True, []))
        self.assertIsNone(run.refusal(True, [], 100))

    def test_a_scaled_display_refuses_a_recording_only(self):
        # 2026-10-30: at 125% qb64pe.exe's _SCREENCLICK lands at 1.25 times its place (D-056); this compiler's does not.
        """A scaled display refuses a recording only."""
        why = run.refusal(True, [], 125, recording=True)
        self.assertIn("display scale is 125%", why)
        self.assertIn("could not be read", run.refusal(True, [], None, recording=True))
        self.assertIsNone(run.refusal(True, [], 125))
        self.assertIsNone(run.refusal(True, [], None))

    def test_the_scale_is_read_or_none(self):
        """The scale is read or none."""
        scale = run.display_scale()
        self.assertTrue(scale is None or 50 <= scale <= 500, scale)

    def test_the_override_for_a_scale(self):
        # 2026-10-30: 125% recommended; 100% is one step below it, 150% one above.
        """The override for a scale."""
        self.assertEqual(run.scale_offset(125, 100), -1)
        self.assertEqual(run.scale_offset(125, 125), 0)
        self.assertEqual(run.scale_offset(125, 150), 1)
        self.assertEqual(run.scale_offset(100, 200), 4)
        self.assertIsNone(run.scale_offset(110, 100))

    def test_setting_the_scale_sets_step_0_then_the_targets(self):
        # The machine is not touched: the API call and the reads are stood in for. A fake monitor recommending 125%.
        """Setting the scale sets step 0 then the targets."""
        calls: list[int] = []
        state = {"step": -1}

        def api(_spi, step, _p, _f):
            calls.append(step)
            state["step"] = step
            return 1

        def read():
            return run.SCALES[run.SCALES.index(125) + state["step"]]

        with mock.patch("ctypes.windll.user32.SystemParametersInfoW", api):
            # At 100% (step -1), asked for 100%: nothing is called.
            self.assertTrue(run.set_display_scale(100, read=read, sleep=lambda s: None))
            self.assertEqual(calls, [])
            # Asked for 125%: step 0 shows it is the recommended scale; done.
            self.assertTrue(run.set_display_scale(125, read=read, sleep=lambda s: None))
            self.assertEqual(calls, [0])
            # Asked for 150%: step 0 again (already there), then +1.
            calls.clear()
            self.assertTrue(run.set_display_scale(150, read=read, sleep=lambda s: None))
            self.assertEqual(calls, [0, 1])
            # Back to 100%: 0, then -1. (The registry was not asked: it said 0 while -1 was in effect, 2026-10-30.)
            calls.clear()
            self.assertTrue(run.set_display_scale(100, read=read, sleep=lambda s: None))
            self.assertEqual(calls, [0, -1])
            # A scale that is not read back: False.
            self.assertFalse(run.set_display_scale(100, read=lambda: 175, sleep=lambda s: None))

    def test_a_recording_sets_the_scale_and_puts_it_back(self):
        """A recording sets the scale and puts it back."""
        readings = iter([125, 100, 100])
        log: list[str] = []
        patches = [
            mock.patch.object(run, "display_scale", lambda: next(readings)),
            mock.patch.object(run, "set_display_scale", lambda t: log.append(f"set {t}") or True),
            mock.patch.object(run, "run_family", lambda a: log.append("ran") or 0),
        ]
        for p in patches:
            p.start()
        try:
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(run.main(["--record", "--where", "sandbox"]), 0)
        finally:
            mock.patch.stopall()
        self.assertEqual(log, ["set 100", "ran", "set 125"])
        self.assertIn("display scale: 125% set to 100% for the run", out.getvalue())
        self.assertIn("display scale: put back to 125%", out.getvalue())

    def test_main_refuses_before_building(self):
        # set_display_scale is stood in for too: on 2026-10-30 this test, without that, set the machine's display
        # to 100% (a recording run sets it before anything else).
        """Main refuses before building."""
        old = (
            run.SANDBOX,
            run.running_processes,
            run.programs,
            run.display_scale,
            run.set_display_scale,
        )
        built = []
        set_to = []
        try:
            run.SANDBOX = Path(r"Z:\no\WindowsSandbox.exe")
            run.running_processes = list
            run.programs = lambda glob: built.append(glob) or []
            run.display_scale = lambda: 100
            run.set_display_scale = lambda t: set_to.append(t) or False
            sandbox = ["--where", "sandbox"]
            self.assertEqual(run.main(sandbox), 2)
            run.SANDBOX = Path(sys.executable)
            run.running_processes = lambda: ["WindowsSandboxRemoteSession.exe"]
            self.assertEqual(run.main(sandbox), 2)
            run.running_processes = list
            run.display_scale = lambda: 150
            self.assertEqual(run.main(["--record", *sandbox]), 2)
        finally:
            (
                run.SANDBOX,
                run.running_processes,
                run.programs,
                run.display_scale,
                run.set_display_scale,
            ) = old
        self.assertEqual(built, [])
        self.assertEqual(set_to, [100])


class TestMain(Folder):
    """Tests of main."""

    def test_builds_all_failed_read_no_earlier_results(self):
        # An earlier run's counts in results/: a run whose builds all fail starts no sandbox and must not read them.
        """Builds all failed read no earlier results."""
        self.result("a", "0", "x\n")
        (self.results / "a" / "counts").write_text(
            COUNTS.format(prog="a", n=1, names="_SCREENMOVE")
        )
        patches = [
            mock.patch.object(run, "SANDBOX", Path(sys.executable)),
            mock.patch.object(run, "running_processes", list),
            mock.patch.object(run, "display_scale", lambda: 100),
            mock.patch.object(run, "programs", lambda glob: [self.family / "a.bas"]),
            mock.patch.object(run, "RUN", self.root),
            mock.patch.object(run, "run_copy", lambda exe: (exe, "ab")),
            mock.patch.object(run, "name_objects_lock", lambda: None),
            mock.patch.object(run, "build_new", lambda *args: False),
            mock.patch.object(run.os, "startfile", None, create=True),
        ]
        out = io.StringIO()
        for p in patches:
            p.start()
        try:
            with redirect_stdout(out):
                self.assertEqual(run.main(["--where", "sandbox"]), 1)
        finally:
            mock.patch.stopall()
        self.assertFalse(self.results.exists(), out.getvalue())
        self.assertIn("FAIL  a: build failed", out.getvalue())
        self.assertIn("display scale: 100%", out.getvalue())


class TestWhere(unittest.TestCase):
    """--where vm (the default) never reads or sets the host's display scale; --scale is refused there."""

    def main(self, argv: list[str]) -> tuple[int, list[str], str]:
        """Runs `main` with the family's run faked; returns its exit code, where each run was asked
        to go, and stderr."""
        ran: list[str] = []
        patches = [
            mock.patch.object(run, "display_scale", _no_scale),
            mock.patch.object(run, "set_display_scale", _no_scale),
            mock.patch.object(run, "run_family", lambda a: ran.append(a.where) or 0),
        ]
        for p in patches:
            p.start()
        err = io.StringIO()
        try:
            with mock.patch.object(sys, "stderr", err):
                code = run.main(argv)
        finally:
            mock.patch.stopall()
        return code, ran, err.getvalue()

    def test_the_vm_by_default(self):
        """The vm by default."""
        self.assertEqual(self.main([]), (0, ["vm"], ""))

    def test_a_recording_in_the_vm_leaves_the_scale(self):
        """A recording in the vm leaves the scale."""
        self.assertEqual(self.main(["--record"]), (0, ["vm"], ""))

    def test_scale_refused_in_the_vm(self):
        """Scale refused in the vm."""
        code, ran, err = self.main(["--scale", "125"])
        self.assertEqual((code, ran), (2, []))
        self.assertIn("--scale", err)
        self.assertIn("--where sandbox", err)

    def test_here_is_refused_off_githubs_runner(self):
        """--where here is refused where GITHUB_ACTIONS is not set, so that it never runs on the user's desktop."""
        with mock.patch.dict(run.os.environ):
            run.os.environ.pop("GITHUB_ACTIONS", None)
            code, ran, err = self.main(["--where", run.HERE])
        self.assertEqual((code, ran), (2, []))
        self.assertIn("only GitHub's runner may do", err)

    def test_here_on_githubs_runner(self):
        """--where here runs the family on GitHub's runner, without reading the display scale; --scale is
        refused there."""
        with mock.patch.dict(run.os.environ, {"GITHUB_ACTIONS": "true"}):
            self.assertEqual(self.main(["--where", run.HERE]), (0, [run.HERE], ""))
            code, ran, err = self.main(["--where", run.HERE, "--scale", "125"])
        self.assertEqual((code, ran), (2, []))
        self.assertIn("--scale", err)

    def test_the_sandbox_when_asked(self):
        """The sandbox when asked."""
        with (
            mock.patch.object(run, "display_scale", lambda: 100),
            mock.patch.object(run, "run_family", lambda a: a.where == "sandbox" and 0),
        ):
            self.assertEqual(run.main(["--where", "sandbox"]), 0)


class TestVmRunner(unittest.TestCase):
    """run.ps1's exits mapped to a run, a timeout and a refusal; run.ps1 itself is never started."""

    def runner(self, code: int | None, calls: list):
        """A fake subprocess.run that records its calls and returns the exit code, or times out when
        `code` is None."""

        def fake(cmd, **kwargs):
            calls.append((cmd, kwargs))
            if code is None:
                raise run.subprocess.TimeoutExpired(cmd, kwargs.get("timeout"))
            return run.subprocess.CompletedProcess(cmd, code)

        return fake

    def test_the_command(self):
        """The command."""
        calls: list = []
        VM_RUN_ONCE(Path(r"X:\run"), 200, self.runner(0, calls))
        cmd, kwargs = calls[0]
        self.assertEqual(cmd[0], "powershell.exe")
        self.assertEqual(cmd[cmd.index("-File") + 1], str(run.VM_RUN))
        self.assertEqual(cmd[cmd.index("-Folder") + 1], r"X:\run")
        self.assertEqual(cmd[cmd.index("-Limit") + 1], "200")
        self.assertGreater(kwargs["timeout"], 200)

    def test_its_exits(self):
        """Its exits."""
        for code, want in (
            (0, run.VM_DONE),
            (1, run.VM_LIMIT),
            (2, run.VM_REFUSED),
            (7, run.VM_LIMIT),
        ):
            self.assertEqual(VM_RUN_ONCE(Path("r"), 10, self.runner(code, [])), want, code)
        with redirect_stdout(io.StringIO()):
            self.assertEqual(VM_RUN_ONCE(Path("r"), 10, self.runner(None, [])), run.VM_LIMIT)

    def test_a_killed_run_turns_the_vm_off(self):
        # Killing run.ps1 skips its finally: run.ps1 -Stop turns the VM off in its place.
        """A killed run turns the vm off."""
        calls: list = []

        def fake(cmd, **kwargs):
            calls.append(cmd)
            if "-Folder" in cmd:
                raise run.subprocess.TimeoutExpired(cmd, kwargs.get("timeout"))
            return run.subprocess.CompletedProcess(cmd, 0)

        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(VM_RUN_ONCE(Path("r"), 10, fake), run.VM_LIMIT)
        self.assertEqual(len(calls), 2)
        self.assertIn("-Stop", calls[1])
        self.assertNotIn("may still be on", out.getvalue())

    def test_a_vm_that_will_not_turn_off_is_said(self):
        """A vm that will not turn off is said."""
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(VM_RUN_ONCE(Path("r"), 10, self.runner(None, [])), run.VM_LIMIT)
        self.assertIn("may still be on", out.getvalue())

    def test_the_check(self):
        """The check."""
        calls: list = []
        self.assertEqual(VM_CHECK(self.runner(0, calls)), run.VM_DONE)
        self.assertIn("-Check", calls[0][0])
        self.assertEqual(calls[0][1]["timeout"], run.VM_CHECK_LIMIT)
        self.assertEqual(VM_CHECK(self.runner(2, [])), run.VM_REFUSED)
        # Anything but 0 is no go.
        self.assertEqual(VM_CHECK(self.runner(1, [])), run.VM_REFUSED)

    def test_a_check_that_hangs_is_a_refusal(self):
        """A check that hangs is a refusal."""
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(VM_CHECK(self.runner(None, [])), run.VM_REFUSED)
        self.assertIn("did not end", out.getvalue())


class TestMainInTheVm(Folder):
    """run_family with --where vm, run.ps1 stood in for by vm_check and vm_run."""

    def main(self, vm_code: int, check: int = 0, results=None, argv=("--timeout", "5")):
        """`results` is one run's {name: (exit, out)}, or a list of them, one for each start of the VM. With
        `--where here` in argv, the same fake stands for here_run, and the VM's is never reached."""
        for n in ("a", "b"):
            (self.family / f"{n}.bas").write_text("", encoding="ascii")
            (self.family / f"{n}.out.txt").write_text("x\n", encoding="ascii")
        runs: list = []
        per_run = results if isinstance(results, list) else [results or {}]

        def build(_compiler, src, out, _log):
            out.write_bytes(b"MZ")
            return True

        def vm_run(folder, limit):
            runs.append((folder, limit))
            listed = (folder / "list.txt").read_text(encoding="ascii").split()
            for name, (code, out) in per_run[min(len(runs), len(per_run)) - 1].items():
                if name in listed:
                    self.result(name, code, out)
            return vm_code

        here = run.HERE in argv
        patches = [
            mock.patch.object(run, "display_scale", _no_scale),
            mock.patch.object(run, "set_display_scale", _no_scale),
            mock.patch.object(run, "vm_check", _no_vm if here else lambda: check),
            mock.patch.object(run, "vm_run", _no_vm if here else vm_run),
            mock.patch.object(run, "here_run", vm_run if here else _no_vm),
            mock.patch.dict(run.os.environ, {"GITHUB_ACTIONS": "true"} if here else {}),
            mock.patch.object(run, "programs", lambda glob: PROGRAMS(glob, self.family)),
            mock.patch.object(run, "RUN", self.root),
            mock.patch.object(
                run,
                "judge",
                lambda name, results, **kw: JUDGE(
                    name, results, self.family, kept=self.root / "kept", **kw
                ),
            ),
            mock.patch.object(run, "FAMILY", self.family),
            mock.patch.object(run, "run_copy", lambda exe: (exe, "ab")),
            mock.patch.object(run, "name_objects_lock", lambda: None),
            mock.patch.object(run, "build_new", build),
            mock.patch.object(
                run, "coverage", lambda *a, **kw: ([], "coverage: not checked (test)")
            ),
            mock.patch.object(run.os, "startfile", _no_vm, create=True),
        ]
        out = io.StringIO()
        for p in patches:
            p.start()
        try:
            with redirect_stdout(out):
                code = run.main(list(argv))
        finally:
            mock.patch.stopall()
        return code, runs, out.getvalue()

    def test_a_run_here_runs_as_in_the_vm_on_this_desktop(self):
        """--where here on GitHub's runner builds, runs on this desktop, retries a timeout and judges, as the VM
        does, without asking for the VM."""
        code, runs, out = self.main(
            run.VM_DONE,
            results=[{"a": ("0", "x\n"), "b": ("timeout", None)}, {"b": ("0", "x\n")}],
            argv=("--where", run.HERE, "--timeout", "5"),
        )
        self.assertEqual(code, 0, out)
        self.assertEqual(runs, [(self.root, 5 * 2 + 60), (self.root, 5 + 60)])
        self.assertIn("where: this machine's own desktop", out)
        self.assertIn("starting the programs on this desktop", out)
        self.assertIn("sandbox: 2 pass, 0 fail", out)

    def test_a_run_here_that_does_not_finish_says_where(self):
        """A run here that does not finish names the programs and the place."""
        code, _, out = self.main(
            run.VM_LIMIT, results={"a": ("0", "x\n")}, argv=("--where", run.HERE)
        )
        self.assertEqual(code, 1)
        self.assertIn("the run on this desktop did not finish", out)
        self.assertIn("without: b", out)

    def test_a_run(self):
        """A run."""
        code, runs, out = self.main(run.VM_DONE, results={"a": ("0", "x\n"), "b": ("0", "x\n")})
        self.assertEqual(code, 0, out)
        self.assertEqual(runs, [(self.root, 5 * 2 + 60)])
        self.assertFalse((self.root / "sandbox.wsb").exists())
        self.assertIn("sandbox: 2 pass, 0 fail", out)

    def test_a_program_that_timed_out_runs_once_more(self):
        """A program that timed out runs once more."""
        code, runs, out = self.main(
            run.VM_DONE,
            results=[{"a": ("0", "x\n"), "b": ("timeout", None)}, {"b": ("0", "x\n")}],
        )
        self.assertEqual(code, 0, out)
        self.assertEqual(runs, [(self.root, 5 * 2 + 60), (self.root, 5 + 60)])
        self.assertIn("timed out, run once more: b", out)
        self.assertIn("PASS  a: pass\n", out)
        self.assertIn("PASS  b: pass (on its second run: the first timed out)", out)
        self.assertFalse((self.root / "results.first").exists())

    def test_a_second_timeout_fails(self):
        """A second timeout fails."""
        code, runs, out = self.main(
            run.VM_DONE, results={"a": ("0", "x\n"), "b": ("timeout", None)}
        )
        self.assertEqual((code, len(runs)), (1, 2), out)
        self.assertIn("PASS  a: pass\n", out)
        self.assertIn("FAIL  b: timed out", out)

    def test_a_wrong_output_is_not_run_again(self):
        """A wrong output is not run again."""
        code, runs, out = self.main(run.VM_DONE, results={"a": ("0", "x\n"), "b": ("0", "y\n")})
        self.assertEqual((code, len(runs)), (1, 1), out)
        self.assertNotIn("run once more", out)

    def test_a_timeout_names_the_programs(self):
        """A timeout names the programs."""
        code, _, out = self.main(run.VM_LIMIT, results={"a": ("0", "x\n")})
        self.assertEqual(code, 1)
        self.assertIn("with results: a", out)
        self.assertIn("without: b", out)

    def test_a_refusal_in_the_vm(self):
        """A refusal in the vm."""
        code, _, out = self.main(run.VM_REFUSED)
        self.assertEqual(code, 2)
        self.assertNotIn("PASS", out)

    def test_a_refusal_before_building(self):
        """A refusal before building."""
        code, runs, out = self.main(run.VM_DONE, check=run.VM_REFUSED)
        self.assertEqual((code, runs), (2, []))
        self.assertFalse((self.root / "bin").exists(), out)


class TestHereRunner(Folder):
    """here_run: the run's files copied to the inside folder, inside.ps1 run there, the results copied back. No
    PowerShell is started: a fake runner stands in."""

    def setUp(self):
        """A run folder as prepare and the build leave it, and an inside folder beside it."""
        super().setUp()
        self.run_dir = self.root / "run"
        self.inside = self.root / "c_run"
        (self.run_dir / "bin").mkdir(parents=True)
        (self.run_dir / "bin" / "a.exe").write_bytes(b"MZ")
        (self.run_dir / "answers").mkdir()
        for name in ("list.txt", "timeout.txt", "inside.ps1", "answer.ps1"):
            (self.run_dir / name).write_text(name, encoding="ascii")
        (self.run_dir / "results").mkdir()
        self.inside.mkdir()
        (self.inside / "left-over").write_text("an earlier run's", encoding="ascii")

    def runner(self, done: bool = True, hang: bool = False):
        """A stand-in for subprocess.run that records its command and writes inside.ps1's results."""
        self.calls: list[tuple[list[str], Path, int]] = []
        self.grants: list[tuple[list[str], Path, int]] = []

        def fake(cmd, cwd, check, timeout):
            if "-Grant" in cmd:
                self.grants.append((cmd, cwd, timeout))
                self.assertEqual(self.calls, [], "the grant comes before the run")
                return
            self.calls.append((cmd, cwd, timeout))
            self.assertTrue((cwd / "bin" / "a.exe").is_file())
            self.assertFalse((cwd / "left-over").exists())
            (cwd / "results" / "a").mkdir(parents=True)
            (cwd / "results" / "a" / "exit").write_text("0\n", encoding="ascii")
            if done:
                (cwd / "results" / "done").write_text("", encoding="ascii")
            if hang:
                raise run.subprocess.TimeoutExpired(cmd, timeout)

        return fake

    def test_a_run_comes_back(self):
        """The results come back to the run folder, and Mesa's folder is passed as in the VM."""
        with mock.patch.dict(run.os.environ, {"QB64RUST_OPENGL_DIR": "D:/mesa"}):
            code = run.here_run(self.run_dir, 70, self.inside, self.runner())
        self.assertEqual(code, run.VM_DONE)
        cmd, cwd, timeout = self.calls[0]
        self.assertEqual((cwd, timeout), (self.inside, 70))
        self.assertEqual(cmd[-3:], [str(self.inside / "inside.ps1"), "-OpenGL", "D:/mesa"])
        self.assertTrue((self.run_dir / "results" / "a" / "exit").is_file())
        self.assertTrue((self.run_dir / "results" / "done").is_file())

    def test_the_printer_is_granted_to_the_jobs_account_first(self):
        """inside.ps1 -Grant runs first, for the job's own account, in the inside folder: it makes C:\\print."""
        with mock.patch.dict(run.os.environ, {"USERNAME": "runneradmin"}):
            run.here_run(self.run_dir, 70, self.inside, self.runner())
        self.assertEqual(len(self.grants), 1)
        cmd, cwd, timeout = self.grants[0]
        self.assertEqual(cmd[-3:], [str(self.inside / "inside.ps1"), "-Grant", "runneradmin"])
        self.assertEqual((cwd, timeout), (self.inside, run.VM_CHECK_LIMIT))
        self.assertEqual(len(self.calls), 1)

    def test_without_mesa_no_opengl_argument(self):
        """Without QB64RUST_OPENGL_DIR, inside.ps1 gets no -OpenGL."""
        with mock.patch.dict(run.os.environ):
            run.os.environ.pop("QB64RUST_OPENGL_DIR", None)
            run.here_run(self.run_dir, 70, self.inside, self.runner())
        self.assertNotIn("-OpenGL", self.calls[0][0])

    def test_no_done_is_the_limit(self):
        """A run that wrote no results/done, or did not end, is VM_LIMIT, with what results it has."""
        self.assertEqual(
            run.here_run(self.run_dir, 70, self.inside, self.runner(done=False)), run.VM_LIMIT
        )
        out = io.StringIO()
        with redirect_stdout(out):
            code = run.here_run(self.run_dir, 70, self.inside, self.runner(done=False, hang=True))
        self.assertEqual(code, run.VM_LIMIT)
        self.assertIn("did not end within 70 s", out.getvalue())
        self.assertTrue((self.run_dir / "results" / "a" / "exit").is_file())


class TestPrepare(Folder):
    """Tests of prepare."""

    def test_no_wsb_for_the_vm(self):
        """No wsb for the vm."""
        (self.root / "sandbox.wsb").write_text("old", encoding="utf-8")
        self.assertIsNone(run.prepare(self.root, ["a"], 5, sandbox=False))
        self.assertFalse((self.root / "sandbox.wsb").exists())
        self.assertEqual((self.root / "list.txt").read_text(encoding="ascii"), "a\n")
        self.assertTrue((self.root / "inside.ps1").is_file())


class TestWait(Folder):
    """Tests of wait."""

    def clock(self):
        """A fake clock: `now` and a `sleep` that moves it forward."""
        t = [0.0]

        def now():
            return t[0]

        def sleep(s):
            t[0] += s

        return now, sleep

    def test_done_and_ended(self):
        """Done and ended."""
        now, sleep = self.clock()
        (self.results / "done").write_text("done", encoding="ascii")
        alive = iter([["WindowsSandboxRemoteSession.exe"], []])
        self.assertTrue(run.wait(self.results, 10, lambda: next(alive), now, sleep))

    def test_past_the_limit(self):
        """Past the limit."""
        now, sleep = self.clock()
        self.assertFalse(
            run.wait(self.results, 5, lambda: ["WindowsSandboxRemoteSession.exe"], now, sleep)
        )


class TestJudge(Folder):
    """Tests of judge."""

    def test_equal(self):
        """Equal."""
        (self.family / "a.out.txt").write_text("x 1\n", encoding="ascii")
        self.result("a", "0", "x 1\n")
        v = run.judge("a", self.results, self.family)
        self.assertTrue(v.ok, v.why)

    def test_crlf_output_against_an_lf_recording(self):
        """Crlf output against an lf recording."""
        (self.family / "a.out.txt").write_bytes(b"x 1\ny 2\n")
        self.result("a", "0", "x 1\r\ny 2\r\n")
        self.assertTrue(run.judge("a", self.results, self.family).ok)

    def test_a_difference_with_its_diff(self):
        """A difference with its diff."""
        (self.family / "a.out.txt").write_text("x 1\ny 2\n", encoding="ascii")
        self.result("a", "0", "x 1\ny 3\n")
        v = run.judge("a", self.results, self.family)
        self.assertFalse(v.ok)
        self.assertIn("output differs", v.why)
        self.assertIn("-y 2", v.diff)
        self.assertIn("+y 3", v.diff)

    def test_exit_code_against_exit_txt(self):
        """Exit code against exit txt."""
        (self.family / "a.out.txt").write_text("x\n", encoding="ascii")
        self.result("a", "1", "x\n")
        self.assertIn("exit 1, recorded 0", run.judge("a", self.results, self.family).why)
        (self.family / "a.exit.txt").write_text("1\n", encoding="ascii")
        self.assertTrue(run.judge("a", self.results, self.family).ok)

    def test_a_missing_recording(self):
        """A missing recording."""
        self.result("a", "0", "x\n")
        v = run.judge("a", self.results, self.family)
        self.assertFalse(v.ok)
        self.assertIn("no recording", v.why)

    def test_a_timeout(self):
        """A timeout."""
        (self.family / "a.out.txt").write_text("x\n", encoding="ascii")
        self.result("a", "timeout", "x\n")
        v = run.judge("a", self.results, self.family)
        self.assertFalse(v.ok)
        self.assertIn("timed out", v.why)

    def test_a_missing_result(self):
        """A missing result."""
        (self.family / "a.out.txt").write_text("x\n", encoding="ascii")
        self.assertIn("no result", run.judge("a", self.results, self.family).why)
        self.result("a", "0")
        self.assertIn("no out.txt", run.judge("a", self.results, self.family).why)


class TestRecord(Folder):
    """Tests of record."""

    def test_writes_the_recording_and_a_nonzero_exit(self):
        """Writes the recording and a nonzero exit."""
        self.result("a", "0", "x\r\n")
        self.result("b", "3", "y\n")
        (self.family / "a.exit.txt").write_text("5\n", encoding="ascii")
        self.assertTrue(run.record("a", self.results, self.family).ok)
        self.assertTrue(run.record("b", self.results, self.family).ok)
        self.assertEqual((self.family / "a.out.txt").read_bytes(), b"x\n")
        self.assertFalse((self.family / "a.exit.txt").exists())
        self.assertEqual((self.family / "b.exit.txt").read_text(encoding="ascii"), "3\n")

    def test_a_timeout_records_nothing(self):
        """A timeout records nothing."""
        self.result("a", "timeout", "x\n")
        self.assertFalse(run.record("a", self.results, self.family).ok)
        self.assertFalse((self.family / "a.out.txt").exists())


class TestCoverage(Folder):
    """Tests of coverage."""

    def counts(self, prog: str, n: int, names: str) -> Path:
        """Writes a program's coverage counts file."""
        path = self.results / prog / "counts"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(COUNTS.format(prog=prog, n=n, names=names), encoding="utf-8")
        return path

    def listing(self) -> Path:
        """Writes the never-run list of the fixture."""
        path = self.root / "never_run.list"
        path.write_text(LIST_TEXT, encoding="utf-8")
        return path

    def test_every_sandbox_row_ran(self):
        """Every sandbox row ran."""
        counts = [self.counts("a", 1, "_SCREENMOVE"), self.counts("b", 2, "_MOUSEMOVE _MOUSEX")]
        self.assertEqual(run.coverage_check(counts, self.listing()), [])

    def test_a_sandbox_row_not_run(self):
        """A sandbox row not run."""
        counts = [self.counts("a", 1, "_SCREENMOVE"), self.counts("b", 0, "_MOUSEMOVE")]
        problems = run.coverage_check(counts, self.listing())
        self.assertEqual(len(problems), 1)
        self.assertIn("`_MOUSEMOVE` is listed for the sandbox but did not run", problems[0])

    def test_a_row_of_another_reason_is_not_asked_for(self):
        """A row of another reason is not asked for."""
        counts = [self.counts("a", 1, "_SCREENMOVE _MOUSEMOVE")]
        self.assertEqual(run.coverage_check(counts, self.listing()), [])

    def test_a_run_reads_the_counts_of_its_results(self):
        """A run reads the counts of its results."""
        self.counts("a", 0, "_SCREENMOVE _MOUSEMOVE")
        problems, summary = run.coverage(False, None, self.results, self.listing())
        self.assertEqual(len(problems), 2)
        self.assertIn("coverage: FAIL (2 problem(s))", summary)

    def test_a_recording_run_skips_it(self):
        """A recording run skips it."""
        self.counts("a", 0, "_SCREENMOVE _MOUSEMOVE")
        problems, summary = run.coverage(True, None, self.results, self.listing())
        self.assertEqual(problems, [])
        self.assertIn("not checked (a recording run", summary)

    def test_a_glob_run_skips_it(self):
        """A glob run skips it."""
        problems, summary = run.coverage(False, "screen*", self.results, self.listing())
        self.assertEqual(problems, [])
        self.assertIn("not checked (--glob", summary)


def make_pdf(pages: list[list[bytes]], early: bool = True, indirect: bool = False) -> bytes:
    """A PDF as "Microsoft Print to PDF" writes it: a catalog, a page tree, and for each page a Flate content stream
    and JPEG images (here any bytes) in an XObject table, with a cross-reference table. `early` gives each offset one
    byte early, as that driver does; `indirect` puts the first content stream's /Length in an object of its own."""
    objs: dict[int, bytes] = {}
    kids = []
    num = 3
    for images in pages:
        page, content = num, num + 1
        num += 2
        refs = []
        for k, img in enumerate(images, 1):
            objs[num] = (
                b"<<\n/Filter /DCTDecode\n/Height 2\n/Length %d\n/Subtype /Image\n/Type /XObject\n/Width 3\n>>\n"
                b"stream\n%b\nendstream" % (len(img), img)
            )
            refs.append(b"/Image%d %d 0 R" % (k, num))
            num += 1
        body = zlib.compress(b"".join(b"/Image%d Do\n" % k for k in range(1, len(images) + 1)))
        if indirect and not kids:
            objs[num] = b"%d" % len(body)
            length = b"%d 0 R" % num
            num += 1
        else:
            length = b"%d" % len(body)
        objs[content] = b"<<\n/Filter /FlateDecode\n/Length %b\n>>\nstream\n%b\nendstream" % (
            length,
            body,
        )
        objs[page] = (
            b"<<\n/Contents [ %d 0 R ]\n/Parent 2 0 R\n/Resources <<\n/XObject <<\n%b\n>>\n>>\n/Type /Page\n>>"
            % (
                content,
                b"\n".join(refs),
            )
        )
        kids.append(b"%d 0 R" % page)
    objs[2] = b"<<\n/Count %d\n/Kids [ %b ]\n/Type /Pages\n>>" % (len(kids), b" ".join(kids))
    objs[1] = b"<<\n/Pages 2 0 R\n/Type /Catalog\n>>"
    out = bytearray(b"%PDF-1.7\n")
    offsets = {}
    for n in sorted(objs):
        offsets[n] = len(out) - (1 if early else 0)
        out += b"%d 0 obj\n%b\nendobj\n" % (n, objs[n])
    xref = len(out)
    out += b"xref\n0 %d\r\n0000000000 65535 f\r\n" % (num)
    for n in range(1, num):
        out += b"%010d 00000 n\r\n" % offsets[n]
    out += b"trailer\n<<\n/Root 1 0 R\n/Size %d\n>>\nstartxref\n%d\n%%%%EOF\n" % (num, xref)
    return bytes(out)


def sha16(data: bytes) -> str:
    """The first 16 hex digits of the SHA-256 of the bytes."""
    return hashlib.sha256(data).hexdigest()[:16]


class TestPdf(Folder):
    """Tests of pdf."""

    def test_a_summary(self):
        """A summary."""
        data = make_pdf([[b"one", b"blank"], [b"two"]])
        lines = run.pdf_summary(data, 1)
        self.assertEqual(lines[0], "job 1 pages 2")
        self.assertEqual(
            lines[1],
            f"job 1 page 1 content {sha16(b'/Image1 Do' + bytes([10]) + b'/Image2 Do' + bytes([10]))}",
        )
        self.assertEqual(lines[2], f"job 1 page 1 image Image1 3x2 {sha16(b'one')}")
        self.assertEqual(lines[3], f"job 1 page 1 image Image2 3x2 {sha16(b'blank')}")
        self.assertEqual(lines[5], f"job 1 page 2 image Image1 3x2 {sha16(b'two')}")

    def test_offsets_exact_or_one_early_and_an_indirect_length(self):
        """Offsets exact or one early and an indirect length."""
        want = run.pdf_summary(make_pdf([[b"one"]]), 1)
        self.assertEqual(run.pdf_summary(make_pdf([[b"one"]], early=False), 1), want)
        self.assertEqual(run.pdf_summary(make_pdf([[b"one"]], indirect=True), 1), want)

    def test_bytes_like_an_object_inside_an_image(self):
        """Bytes like an object inside an image."""
        tricky = b"9 0 obj << /Type /Page >> endobj stream"
        lines = run.pdf_summary(make_pdf([[tricky]]), 1)
        self.assertEqual(lines[0], "job 1 pages 1")
        self.assertIn(sha16(tricky), lines[2])

    def test_files_in_job_order_and_an_unreadable_one(self):
        """Files in job order and an unreadable one."""
        d = self.results / "a"
        d.mkdir()
        for k in (1, 2, 10):
            (d / f"print-{k}.pdf").write_bytes(make_pdf([[b"%d" % k]]))
        (d / "print-x.pdf").write_bytes(b"")
        self.assertEqual(
            [p.name for p in run.printed(d)], ["print-1.pdf", "print-2.pdf", "print-10.pdf"]
        )
        (d / "print-2.pdf").write_bytes(b"%PDF-1.7\nnot a pdf\n")
        summary = run.print_summary(run.printed(d))
        self.assertIn("job 2 unreadable: no startxref", summary)
        self.assertIn("job 3 pages 1", summary)


class TestJudgePrints(Folder):
    """Tests of judge prints."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        super().setUp()
        self.kept = self.root / "kept"
        (self.family / "a.out.txt").write_text("x\n", encoding="ascii")
        self.result("a", "0", "x\n")

    def page(self, k: int, image: bytes) -> Path:
        """Writes the k-th printed page of program `a`, a PDF of the image."""
        path = self.results / "a" / f"print-{k}.pdf"
        path.write_bytes(make_pdf([[image]]))
        return path

    def judge(self, where: str = "vm") -> run.Verdict:
        """The verdict on program `a`'s prints in the given place."""
        return run.judge("a", self.results, self.family, where, self.kept)

    def test_no_page_and_no_recording(self):
        """No page and no recording."""
        self.assertEqual(self.judge(), run.Verdict("a", True, "pass"))

    def test_equal_pages(self):
        """Equal pages."""
        files = [self.page(1, b"one"), self.page(2, b"two")]
        (self.family / "a.print.txt").write_text(run.print_summary(files), encoding="ascii")
        self.assertTrue(self.judge().ok)

    def test_a_difference_keeps_the_pdfs(self):
        """A difference keeps the pdfs."""
        (self.family / "a.print.txt").write_text(
            run.print_summary([self.page(1, b"one")]), encoding="ascii"
        )
        self.page(1, b"ONE")
        v = self.judge()
        self.assertFalse(v.ok)
        self.assertIn("printed pages differ", v.why)
        self.assertIn(f"-job 1 page 1 image Image1 3x2 {sha16(b'one')}", v.diff)
        self.assertIn(f"+job 1 page 1 image Image1 3x2 {sha16(b'ONE')}", v.diff)
        self.assertTrue((self.kept / "qb64rust" / "a" / "print-1.pdf").is_file())

    def test_a_page_with_no_recording(self):
        """A page with no recording."""
        self.page(1, b"one")
        v = self.judge()
        self.assertFalse(v.ok)
        self.assertIn("printed print-1.pdf, but there is no a.print.txt", v.why)

    def test_a_recording_with_no_page(self):
        """A recording with no page."""
        (self.family / "a.print.txt").write_text("job 1 pages 1\n", encoding="ascii")
        v = self.judge()
        self.assertFalse(v.ok)
        self.assertIn("printed nothing, but a.print.txt records a page", v.why)

    def test_an_output_difference_and_a_page_difference_both_named(self):
        """An output difference and a page difference both named."""
        (self.family / "a.out.txt").write_text("y\n", encoding="ascii")
        self.page(1, b"one")
        v = self.judge()
        self.assertIn("output differs", v.why)
        self.assertIn("no a.print.txt", v.why)

    def test_printing_failed(self):
        """Printing failed."""
        (self.results / "a" / "print.fail").write_text(
            "job 2: no file within 30 s\r\n", encoding="ascii"
        )
        v = self.judge()
        self.assertFalse(v.ok)
        self.assertIn("printing failed: job 2: no file within 30 s", v.why)

    def test_no_printer_skips_a_print_program_in_the_sandbox_only(self):
        """No printer skips a print program in the sandbox only."""
        (self.results / "noprinter").write_text(
            "no printer 'Microsoft Print to PDF' here\r\n", encoding="ascii"
        )
        (self.family / "a.print.txt").write_text("job 1 pages 1\n", encoding="ascii")
        v = self.judge("sandbox")
        self.assertTrue(v.skipped)
        self.assertIn(
            "needs the test VM's printer (no printer 'Microsoft Print to PDF' here)", v.why
        )
        v = self.judge("vm")
        self.assertFalse(v.ok or v.skipped)
        self.assertIn("no printer:", v.why)

    def test_no_printer_leaves_other_programs_alone(self):
        """No printer leaves other programs alone."""
        (self.results / "noprinter").write_text("none\n", encoding="ascii")
        self.assertEqual(self.judge("sandbox"), run.Verdict("a", True, "pass"))


class TestRecordPrints(Folder):
    """Tests of record prints."""

    def test_writes_the_summary_and_keeps_the_pdfs(self):
        """Writes the summary and keeps the pdfs."""
        self.result("a", "0", "x\n")
        (self.results / "a" / "print-1.pdf").write_bytes(make_pdf([[b"one"]]))
        v = run.record("a", self.results, self.family, self.root / "kept")
        self.assertEqual(v.why, "recorded, 1 printed file(s)")
        self.assertIn("job 1 pages 1\n", (self.family / "a.print.txt").read_text(encoding="ascii"))
        self.assertTrue((self.root / "kept" / "qb64pe" / "a" / "print-1.pdf").is_file())

    def test_no_page_removes_a_summary(self):
        """No page removes a summary."""
        self.result("a", "0", "x\n")
        (self.family / "a.print.txt").write_text("old\n", encoding="ascii")
        run.record("a", self.results, self.family, self.root / "kept")
        self.assertFalse((self.family / "a.print.txt").exists())

    def test_no_printer_leaves_a_summary(self):
        """No printer leaves a summary."""
        self.result("a", "0", "x\n")
        (self.results / "noprinter").write_text("none\n", encoding="ascii")
        (self.family / "a.print.txt").write_text("old\n", encoding="ascii")
        v = run.record("a", self.results, self.family, self.root / "kept")
        self.assertIn("no printer here, a.print.txt left as it was", v.why)
        self.assertEqual((self.family / "a.print.txt").read_text(encoding="ascii"), "old\n")

    def test_printing_failed_records_nothing(self):
        """Printing failed records nothing."""
        self.result("a", "0", "x\n")
        (self.results / "a" / "print.fail").write_text("job 1: no file\n", encoding="ascii")
        self.assertFalse(run.record("a", self.results, self.family, self.root / "kept").ok)
        self.assertFalse((self.family / "a.out.txt").exists())


class TestAnswers(Folder):
    """Tests of answers."""

    def test_a_step_not_done_fails_naming_it(self):
        """A step not done fails naming it."""
        (self.family / "a.out.txt").write_text("x\n", encoding="ascii")
        self.result("a", "0", "x\n")
        (self.results / "a" / "answers.fail").write_text(
            "press Yes: not done within 20 s\r\n", encoding="ascii"
        )
        v = run.judge("a", self.results, self.family)
        self.assertFalse(v.ok)
        self.assertEqual(v.why, "dialog not answered: press Yes: not done within 20 s")

    def test_a_step_not_done_records_nothing(self):
        """A step not done records nothing."""
        self.result("a", "0", "x\n")
        (self.results / "a" / "answers.fail").write_text(
            "window Box: the program ended\n", encoding="ascii"
        )
        v = run.record("a", self.results, self.family, self.root / "kept")
        self.assertFalse(v.ok)
        self.assertIn("dialog not answered: window Box", v.why)
        self.assertFalse((self.family / "a.out.txt").exists())

    def test_the_answers_files_of_the_programs_run_are_copied(self):
        """The answers files of the programs run are copied."""
        (self.family / "a.answers.txt").write_text("window T\npress OK\n", encoding="ascii")
        (self.family / "c.answers.txt").write_text("window T\n", encoding="ascii")
        run.prepare(self.root, ["a", "b"], 5, sandbox=False, family=self.family)
        self.assertTrue((self.root / "answer.ps1").is_file())
        self.assertEqual(
            sorted(p.name for p in (self.root / "answers").iterdir()), ["a.answers.txt"]
        )

    def test_no_answers_file_leaves_the_run_as_it_was(self):
        """No answers file leaves the run as it was."""
        run.prepare(self.root, ["b"], 5, sandbox=False, family=self.family)
        self.assertEqual(list((self.root / "answers").iterdir()), [])
        (self.family / "b.out.txt").write_text("x\n", encoding="ascii")
        self.result("b", "0", "x\n")
        self.assertEqual(run.judge("b", self.results, self.family), run.Verdict("b", True, "pass"))


class TestLimits(Folder):
    """Tests of limits."""

    def test_own_limits_in_the_list(self):
        """Own limits in the list."""
        (self.family / "p.limit.txt").write_text("45\n", encoding="ascii")
        limits = run.own_limits(["a", "p"], self.family)
        self.assertEqual(limits, {"p": 45})
        run.prepare(self.root, ["a", "p"], 5, sandbox=False, limits=limits)
        self.assertEqual((self.root / "list.txt").read_text(encoding="ascii"), "a\np\t45\n")
        self.assertEqual(run.run_limit(["a", "p"], 5, limits), 5 + 45 + run.PRINT_MARGIN)
        self.assertEqual(run.run_limit(["a"], 5, {}), 5)


class TestLeftOut(Folder):
    """Tests of left out."""

    def test_built_ins_of_skipped_programs(self):
        """Built ins of skipped programs."""
        listing = self.root / "never_run.list"
        listing.write_text(
            "LPRINT\tsandbox printed by tests\\sandbox\\lprint_page\n_MOUSEMOVE\tsandbox\n"
            "_PRINTIMAGE\tsandbox printimage_page\n",
            encoding="utf-8",
        )
        self.assertEqual(run.left_out(["lprint_page"], listing), ["LPRINT"])
        self.assertEqual(run.left_out([], listing), [])
        counts = self.results / "m" / "counts"
        counts.parent.mkdir()
        counts.write_text(COUNTS.format(prog="m", n=1, names="_MOUSEMOVE"), encoding="utf-8")
        problems, summary = run.coverage(
            False, None, self.results, listing, skipped=["lprint_page"]
        )
        self.assertEqual(len(problems), 1)
        self.assertIn("`_PRINTIMAGE` is listed", problems[0])
        self.assertIn("left out with the skipped programs: LPRINT", summary)


class TestPrograms(Folder):
    """Tests of programs."""

    def test_by_name_and_glob(self):
        """By name and glob."""
        for n in ("screenmove_readback", "mousemove_readback", "notes"):
            (self.family / f"{n}.bas").write_text("", encoding="ascii")
        (self.family / "screenmove_readback.out.txt").write_text("", encoding="ascii")
        names = [p.stem for p in run.programs(None, self.family)]
        self.assertEqual(names, ["mousemove_readback", "notes", "screenmove_readback"])
        self.assertEqual(
            [p.stem for p in run.programs("screen*", self.family)], ["screenmove_readback"]
        )


if __name__ == "__main__":
    unittest.main()

"""The IDE check's own tests: how a run is judged, what is copied in and what is recorded. No VM is started."""

from __future__ import annotations

import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ide  # pylint: disable=wrong-import-position


class Judge(unittest.TestCase):
    """What counts as a passed run."""

    def setUp(self) -> None:
        """A results folder of a run that passed: two pictures, the last step and the right texts."""
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.results = Path(tmp.name)
        self.log("ok welcome (1 s)", "ok typed (2 s)", "ok exit (3 s)")
        for name, lines in ide.TEXTS.items():
            (self.results / name).write_text("\n".join(lines) + "\n", encoding="ascii")

    def log(self, *lines: str) -> None:
        """Writes the run's log."""
        (self.results / "log.txt").write_text("\n".join(lines) + "\n", encoding="ascii")

    def wrong(self) -> list[str]:
        """The verdict on the folder."""
        return ide.judge(self.results, {"welcome", "typed"})

    def test_a_whole_run_passes(self) -> None:
        """Every step passed and every text is right."""
        self.assertEqual(self.wrong(), [])

    def test_a_failed_step_is_named_alone(self) -> None:
        """The failure is reported, not the steps and texts that never came after it."""
        self.log("ok welcome (1 s)", "FAIL typed: 9 pixels differ, from 1,1 to 3,3")
        for name in ide.TEXTS:
            (self.results / name).unlink()
        self.assertEqual(self.wrong(), ["typed: 9 pixels differ, from 1,1 to 3,3"])

    def test_a_run_that_stopped_early_fails(self) -> None:
        """A log without a failure and without the last step is no pass."""
        self.log("ok welcome (1 s)", "ok typed (2 s)")
        self.assertEqual(self.wrong(), ["exit: the step did not run"])

    def test_a_recorded_picture_that_was_not_compared_fails(self) -> None:
        """Each recorded picture has to have been compared."""
        self.log("ok welcome (1 s)", "ok exit (3 s)")
        self.assertEqual(self.wrong(), ["typed: the step did not run"])

    def test_wrong_and_missing_texts_fail(self) -> None:
        """A text that differs is shown, and one that is not there is named."""
        (self.results / "result.txt").write_text("line 2\n", encoding="ascii")
        (self.results / "saved.bas").unlink()
        text = "\n".join(self.wrong())
        self.assertIn("result.txt: 'line 2'", text)
        self.assertNotIn("copied.txt", text)

    def test_no_log_fails(self) -> None:
        """A run that wrote nothing is no pass."""
        (self.results / "log.txt").unlink()
        self.assertEqual(len(self.wrong()), 1)


class Files(unittest.TestCase):
    """The run's folder, the recording and the driver's script."""

    def test_only_a_check_gets_the_pictures(self) -> None:
        """A recording has no shots folder, which is how the driver knows that it records."""
        with tempfile.TemporaryDirectory() as tmp:
            shots, run = Path(tmp, "shots"), Path(tmp, "run")
            shots.mkdir()
            (shots / "a.png").write_bytes(b"x")
            self.assertTrue((ide.prepare(run, shots) / "shots" / "a.png").is_file())
            self.assertFalse((ide.prepare(run, None) / "shots").exists())
            for name in ide.vm.RUN_ITEMS:
                self.assertTrue((run / name).exists(), name)

    def test_a_recording_replaces_every_picture(self) -> None:
        """A step that is gone leaves no picture behind, and a failure's picture is not recorded."""
        with tempfile.TemporaryDirectory() as tmp:
            results, shots = Path(tmp, "results"), Path(tmp, "shots")
            for folder, names in ((results, ("new", "failed")), (shots, ("old",))):
                folder.mkdir()
                for name in names:
                    (folder / f"{name}.png").write_bytes(b"x")
            self.assertEqual(ide.record(results, shots), 1)
            self.assertEqual([p.name for p in shots.iterdir()], ["new.png"])

    def test_the_driver_and_the_recording_name_the_same_steps(self) -> None:
        """Each picture the driver compares is recorded, and no other."""
        script = ide.INSIDE.read_text(encoding="utf-8")
        steps = set(re.findall(r"^\s+Confirm-Picture '([^']+)'", script, re.MULTILINE))
        self.assertEqual(steps, {p.stem for p in ide.SHOTS.glob("*.png")})


if __name__ == "__main__":
    unittest.main()

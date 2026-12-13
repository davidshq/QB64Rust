#!/usr/bin/env python3
"""Tests of tools/check: the globs, the fingerprints, what stands, and the cost of a check (spec
testing/check-workflow, "The cost of a check is held by tests").

    python -m unittest discover -s tools/check -p "test_*.py"

The cost tests plan in a fake repository (a git repository in a temporary folder holding one file for each kind of
input), so they assert the plan of the real steps (steps.py) without running anything.
"""

from __future__ import annotations

import argparse
import contextlib
import dataclasses
import io
import itertools
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import check
import steps
from steps import FULL, MERGE, QUICK

REPO = HERE.parents[1]

TREE = {
    "Cargo.toml": "[workspace]\n",
    "Cargo.lock": "",
    "rust-toolchain.toml": "",
    ".cargo/config.toml": "",
    "clippy.toml": "",
    "rustfmt.toml": "",
    ".config/nextest.toml": "",
    "crates/sema/Cargo.toml": 'name = "qb64rust-sema"\n',
    "crates/sema/src/lib.rs": "fn a() {}\n",
    "crates/driver/tests/it/inputs.rs": "",
    "libqb/internal/c/qbx.cpp": "int x;\n",
    "tools/legacy_tests/run_legacy_tests.py": "",
    "tools/check/check.py": "",
    "tests/corpus/slice.list": "g/p1\ng/p2\n",
    "tests/corpus/g/p1.bas": "PRINT 1\n",
    "tests/corpus/g/p1.output": "1\n",
    "tests/corpus/g/p2.bas": "SOUND 1,1\n",
    "tests/corpus/g/p2.output": "\n",
    "tests/frontend/a.bas": "",
    "tests/upstream/pass.list": "c/u1\n",
    "tests/upstream/compile_tests/c/u1.bas": "SOUND 1,1\n",
    "tests/upstream/root/x.bi": "",
    "tests/verification/pass.list": "v1\nv3\n",
    "tests/verification/known.list": "v9\tD-001\n",
    "verification/v1.bas": "PRINT 1\n",
    "verification/v1.out.txt": " 1\n",
    "verification/v3.bas": "SOUND 1,1\n",
    "verification/v3.out.txt": "\n",
    # A support item of the v1 family's programs (the runner's verification_support), no program of its own.
    "verification/v1_inc.bi": "x = 1\n",
    "docs/STATUS.md": "status\n",
}

# The coverage records of a merge: SOUND is held by p2, u1 and v3.
COUNTS = "".join(
    f"coverage 2\nfile\t0\t0\t{name}\n0\t1\t1\t1\t{builtin}\nend\n"
    for name, builtin in (
        ("p1.bas", "PRINT"),
        ("p2.bas", "SOUND"),
        ("u1.bas", "SOUND"),
        ("v1.bas", "PRINT"),
        ("v3.bas", "SOUND"),
    )
)


def git(root: Path, *args: str) -> None:
    """Runs a git command in the repo; raises when it fails."""
    subprocess.run(["git", *args], cwd=root, check=True, capture_output=True)


class FakeRepo:
    """A git repository in a temporary folder holding the files of TREE, with helpers that record
    passes and plan runs without running any step."""

    def __init__(self):
        """Write TREE and a .gitignore into a new folder and make it a git repository."""
        self.tmp = tempfile.TemporaryDirectory()
        # A folder of its own inside the temporary one, so that no reference clone is found beside it.
        self.root = Path(self.tmp.name) / "repo"
        self.root.mkdir()
        for rel, text in TREE.items():
            self.write(rel, text)
        self.write(".gitignore", "target/\n")
        git(self.root, "init", "-q")

    def write(self, rel: str, text: str) -> None:
        """Writes a file of the repo, making its folders."""
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def pass_all(self) -> None:
        """Every step passed on the tree as it is (the last passing check)."""
        plan = check.make_plan(self.root, FULL)
        for p in plan.run:
            check.write_record(
                self.root,
                p.step.name,
                {
                    "fingerprint": p.inputs.fingerprint,
                    "result": "pass",
                    "started": 0,
                    "seconds": 1,
                    "log": "x",
                    "note": "",
                    "files": p.inputs.files,
                    "lists": p.inputs.lists,
                },
            )

    def pass_merge(self, failed: tuple[str, ...] = ()) -> None:
        """Every step of a merge recorded as that merge records it, passed but for `failed`."""
        writers = check.make_plan(
            self.root, FULL, True, [s.name for s in steps.STEPS if s.first], merge=True
        )
        for p in writers.run + check.make_plan(self.root, MERGE).run:
            check.write_record(
                self.root,
                p.step.name,
                {
                    "fingerprint": p.inputs.fingerprint,
                    "run_fingerprint": p.inputs.run,
                    "merge": True,
                    "rejudged": False,
                    "result": "fail" if p.step.name in failed else "pass",
                    "started": 0,
                    "seconds": 1,
                    "log": "x",
                    "note": "",
                    "files": p.inputs.files,
                    "lists": p.inputs.lists,
                },
            )

    def plan_reasons(self, layer: str, force: bool = False) -> dict[str, str]:
        """Why each step of the layer's plan runs, by its name."""
        return {p.step.name: p.reason for p in check.make_plan(self.root, layer, force).run}

    def planned(
        self, layer: str = QUICK, force: bool = False, builtins: tuple[str, ...] = ()
    ) -> dict[str, list[str] | None]:
        """The steps of the layer's plan, each with its narrowed list entries or None for the whole
        step."""
        plan = check.make_plan(self.root, layer, force, builtins=builtins)
        return {p.step.name: p.only for p in plan.run}

    def run_plan(self, layer: str = QUICK, builtins: tuple[str, ...] = ()) -> None:
        """Every planned step passes, recorded as run_step records it, without running anything."""
        for p in check.make_plan(self.root, layer, builtins=builtins).run:
            p.step = steps.Step(
                p.step.name, p.step.layer, (sys.executable, "-c", "pass"), p.step.inputs
            )
            check.run_step(p, self.root, False, True)

    def close(self):
        """Removes the temporary folder."""
        self.tmp.cleanup()


class Globs(unittest.TestCase):
    """Tests of globs."""

    def test_star_stays_in_a_folder(self):
        """Star stays in a folder."""
        self.assertTrue(check.glob_regex("tests/*.list").match("tests/a.list"))
        self.assertFalse(check.glob_regex("tests/*.list").match("tests/x/a.list"))
        self.assertTrue(check.glob_regex("crates/**").match("crates/a/b/c.rs"))
        self.assertTrue(check.glob_regex("tests/corpus/**/*.bas").match("tests/corpus/a.bas"))
        self.assertTrue(check.glob_regex("tests/corpus/**/*.bas").match("tests/corpus/g/h/a.bas"))

    def test_a_negative_glob_takes_back(self):
        """A negative glob takes back."""
        files = sorted(["verification/a.bas", "verification/a.exe", "x/a.exe"])
        self.assertEqual(
            check.matching(("verification/**", "!verification/*.exe"), files),
            ["verification/a.bas"],
        )


class RealSteps(unittest.TestCase):
    """The step list against this repository."""

    @classmethod
    def setUpClass(cls):
        """Prepare what the tests of this class share."""
        cls.files = check.repo_files(REPO)

    def test_every_glob_takes_a_file(self):
        """Every glob takes a file."""
        for step in steps.STEPS:
            for g in step.inputs:
                if g.startswith("!"):
                    continue
                with self.subTest(step=step.name, glob=g):
                    self.assertTrue(
                        check.matching((g,), self.files), f"{step.name}: {g} matches no file"
                    )

    def test_the_two_tools_steps_run_every_tools_tests_once(self):
        """The two tools steps run every tools tests once."""
        import tool_tests  # pylint: disable=import-outside-toplevel

        everything = tool_tests.folders()
        ran = []
        for name in ("tools", "tools-check"):
            command = steps.BY_NAME[name].command
            only = [command[i + 1] for i, a in enumerate(command) if a == "--only"]
            skip = [command[i + 1] for i, a in enumerate(command) if a == "--except"]
            ran += [d.name for d in tool_tests.chosen(everything, only, skip)]
        self.assertEqual(sorted(ran), [d.name for d in everything])
        with self.assertRaises(SystemExit):
            tool_tests.chosen(everything, ["no-such-folder"], [])

    def test_the_sandbox_step_takes_the_vm_scripts(self):
        # The family runs in the test VM: a change of its runner runs the step again.
        """The sandbox step takes the vm scripts."""
        inputs = steps.BY_NAME["sandbox"].inputs
        self.assertIn("tools/winvm/**", inputs)
        self.assertTrue(check.matching(("tools/winvm/**",), ["tools/winvm/run.ps1"]))

    def test_the_v37_libraries_are_built_before_the_verification_programs(self):
        # The quick layer runs the verification programs a change reaches, so it builds them too.
        """The v37 libraries are built before the verification programs."""
        self.assertIn("v37-libs", steps.BY_NAME["verification"].needs)
        self.assertIn("v37-libs", steps.BY_NAME["verification-whole"].needs)
        self.assertEqual(steps.BY_NAME["v37-libs"].layer, QUICK)

    def test_names_are_unique_and_needs_exist(self):
        """Names are unique and needs exist."""
        self.assertEqual(len(steps.BY_NAME), len(steps.STEPS))
        for step in steps.STEPS:
            for need in step.needs:
                self.assertIn(need, steps.BY_NAME, step.name)
                self.assertLess(steps.STEPS.index(steps.BY_NAME[need]), steps.STEPS.index(step))

    def test_every_file_a_suite_reads_is_an_input_of_its_step(self):
        """Every file a suite reads is an input of its step."""
        exe = REPO / steps.EXE
        if not exe.is_file():
            self.skipTest("no release build")
        for suite, step, lst in (
            ("verification", "verification", "tests/verification/pass.list"),
            ("corpus", "slice", "tests/corpus/slice.list"),
            ("compile", "upstream", "tests/upstream/pass.list"),
        ):
            with self.subTest(step=step):
                out = subprocess.run(
                    [
                        sys.executable,
                        steps.RUNNER,
                        "--suite",
                        suite,
                        "--qb64",
                        str(exe),
                        "--list",
                        lst,
                        "--list-only",
                    ],
                    cwd=REPO,
                    capture_output=True,
                    text=True,
                    check=True,
                ).stdout.split()
                taken = set(check.matching(steps.BY_NAME[step].inputs, sorted(out)))
                self.assertEqual(
                    [p for p in out if p not in taken], [], f"read by {suite}, not inputs of {step}"
                )


class Standing(unittest.TestCase):
    """Tests of standing."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.repo = FakeRepo()

    def tearDown(self):
        """Remove what setUp made."""
        self.repo.close()

    def test_nothing_changed_stands_and_a_commit_changes_nothing(self):
        """Nothing changed stands and a commit changes nothing."""
        self.repo.pass_all()
        self.assertEqual(self.repo.planned(FULL), {})
        git(self.repo.root, "add", "-A")
        git(self.repo.root, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "x")
        self.assertEqual(self.repo.planned(FULL), {})

    def test_an_input_change_runs_again_and_says_which(self):
        """An input change runs again and says which."""
        self.repo.pass_all()
        self.repo.write("crates/sema/src/lib.rs", "fn b() {}\n")
        plan = check.make_plan(self.repo.root, QUICK)
        fmt = next(p for p in plan.run if p.step.name == "fmt")
        self.assertIn("crates/sema/src/lib.rs", fmt.reason)

    def test_a_failure_never_stands(self):
        """A failure never stands."""
        self.repo.pass_all()
        r = check.read_record(self.repo.root, "fmt")
        r["result"] = "fail"
        check.write_record(self.repo.root, "fmt", r)
        self.assertIn("fmt", self.repo.planned())

    def test_force_runs_everything(self):
        """Force runs everything."""
        self.repo.pass_all()
        self.assertEqual(
            set(self.repo.planned(FULL, force=True)),
            {s.name for s in steps.STEPS if s.layer not in (MERGE, steps.NAMED)},
        )

    def test_a_run_records_its_result(self):
        """A run records its result."""
        plan = check.make_plan(self.repo.root, QUICK)
        p = next(p for p in plan.run if p.step.name == "fmt")
        p.step = steps.Step("fmt", QUICK, (sys.executable, "-c", "pass"), p.step.inputs)
        r = check.run_step(p, self.repo.root, False, True)
        self.assertEqual(r["result"], "pass")
        self.assertNotIn("fmt", self.repo.planned())


class Cost(unittest.TestCase):
    """What a standard change plans (spec testing/check-workflow); a change that plans more fails here."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.repo = FakeRepo()
        self.repo.pass_all()

    def tearDown(self):
        """Remove what setUp made."""
        self.repo.close()

    def test_documents_only_plan_nothing(self):
        """Documents only plan nothing."""
        self.repo.write("docs/STATUS.md", "changed\n")
        self.repo.write("docs/NEW.md", "new\n")
        self.assertEqual(self.repo.planned(), {})

    def test_recordings_plan_their_programs_and_the_list_check(self):
        """Recordings plan their programs and the list check."""
        self.repo.write("verification/v2.bas", "PRINT 2\n")
        self.repo.write("verification/v2.out.txt", " 2\n")
        self.repo.write("tests/verification/pass.list", "v1\nv2\nv3\n")
        self.repo.write("tests/verification/known.list", "v9\tD-001\nv3\tD-002\n")
        self.assertEqual(self.repo.planned(), {"lists": None, "verification": ["v2", "v3"]})

    def test_a_crate_change_plans_the_quick_layer(self):
        """A crate change plans the quick layer."""
        self.repo.write("crates/sema/src/lib.rs", "fn b() {}\n")
        self.assertEqual(
            set(self.repo.planned()),
            {
                "fmt",
                "build",
                "clippy",
                "clippy-linux",
                "nextest",
                "lists",
                "doc",
                "slice",
                "reference",
                # The reference cites lines of crates/.
                "citations",
                # They ask the built compiler for the toolchain, so they need `build`.
                "libqb-unit",
                "libqb-flags-out",
            },
        )
        self.assertIsNone(self.repo.planned()["slice"])

    def test_a_reference_page_plans_only_the_reference_checks(self):
        """A reference page plans only the reference check and the check of its citations."""
        self.repo.write("docs/reference/entries/left-str.md", "# LEFT$\n")
        self.assertEqual(self.repo.planned(), {"reference": None, "citations": None})

    def test_a_change_of_a_crates_tests_plans_no_build_no_lists_and_no_programs(self):
        """A change of a crates tests plans no build no lists and no programs."""
        self.repo.write("crates/sema/tests/it/symbols.rs", "#[test]\nfn t() {}\n")
        self.repo.write("crates/driver/tests/it/cli.rs", "#[test]\nfn t() {}\n")
        # `citations` too, since the reference cites lines of crates' tests; it takes a few seconds.
        self.assertEqual(
            set(self.repo.planned()),
            {"fmt", "clippy", "clippy-linux", "nextest", "doc", "citations"},
        )

    def test_a_change_of_inputs_rs_plans_lists(self):
        """A change of inputs rs plans lists."""
        self.repo.write("crates/driver/tests/it/inputs.rs", "#[test]\nfn t() {}\n")
        self.assertEqual(
            set(self.repo.planned()),
            {"fmt", "clippy", "clippy-linux", "nextest", "lists", "doc", "citations"},
        )

    def test_a_libqb_change_with_builtins_plans_their_programs(self):
        """A libqb change run with --builtins plans the programs that run those built-ins."""
        self.repo.write(check.COUNTS + "/verification.txt", COUNTS)
        self.repo.write("libqb/internal/c/qbx.cpp", "int y;\n")
        self.assertEqual(
            self.repo.planned(builtins=("SOUND",)),
            {
                "nextest": None,
                "libqb-unit": None,
                "libqb-flags-out": None,
                "citations": None,
                "slice": ["g/p2"],
                "upstream": ["c/u1"],
                "verification": ["v3"],
            },
        )

    def test_a_support_file_of_several_programs_is_not_narrowed(self):
        # v1_inc.bi is no program's own file: the whole list, left to `full`, never a pass of no program.
        """A support file of several programs is not narrowed."""
        self.repo.write("verification/v1_inc.bi", "x = 2\n")
        plan = check.make_plan(self.repo.root, QUICK)
        self.assertNotIn("verification", {p.step.name for p in plan.run})
        self.assertIn("verification", {s.name for s, _ in plan.left})
        self.assertIsNone(self.repo.planned(FULL)["verification"])

    def test_a_pass_narrowed_by_coverage_stands_for_quick_not_full(self):
        """A pass narrowed by coverage stands for quick not full."""
        self.repo.write(check.COUNTS + "/verification.txt", COUNTS)
        self.repo.write("libqb/internal/c/qbx.cpp", "int y;\n")
        self.repo.run_plan(builtins=("SOUND",))
        self.assertEqual(check.read_record(self.repo.root, "verification")["narrowed"], "coverage")
        self.assertEqual(self.repo.planned(), {})
        # A narrowing by files on top keeps the mark; only a whole run takes it away.
        self.repo.write("verification/v1.out.txt", " 1 \n")
        self.repo.run_plan()
        self.assertEqual(check.read_record(self.repo.root, "verification")["narrowed"], "coverage")
        full = self.repo.planned(FULL)
        for name in ("slice", "upstream", "verification"):
            self.assertIsNone(full[name], name)
        self.repo.run_plan(FULL)
        self.assertNotIn("narrowed", check.read_record(self.repo.root, "verification"))
        self.assertEqual(self.repo.planned(FULL), {})

    def test_a_libqb_change_without_builtins_plans_the_whole_slice(self):
        """A libqb change without --builtins plans the whole slice, and leaves verification to full."""
        self.repo.write(check.COUNTS + "/verification.txt", COUNTS)
        self.repo.write("libqb/internal/c/qbx.cpp", "int y;\n")
        got = self.repo.planned()
        self.assertIsNone(got["slice"])
        self.assertNotIn("verification", got)

    def test_builtins_do_not_narrow_a_change_beside_libqb(self):
        """--builtins narrows nothing when files outside libqb changed too."""
        self.repo.write(check.COUNTS + "/verification.txt", COUNTS)
        self.repo.write("libqb/internal/c/qbx.cpp", "int y;\n")
        self.repo.write("tools/legacy_tests/run_legacy_tests.py", "# changed\n")
        got = self.repo.planned(builtins=("SOUND",))
        self.assertIsNone(got["slice"])

    def test_builtins_without_coverage_records_are_ignored_and_said(self):
        """--builtins with no coverage records plans the whole slice, and `check quick` says it is ignored."""
        self.repo.write("libqb/internal/c/qbx.cpp", "int y;\n")
        self.assertIsNone(self.repo.planned(builtins=("SOUND",))["slice"])
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            check.run_asked(
                argparse.Namespace(
                    what=QUICK,
                    plan=True,
                    force=False,
                    where=None,
                    uncommitted=False,
                    builtins="SOUND",
                ),
                [],
                self.repo.root,
            )
        self.assertIn("--builtins ignored: no coverage records", out.getvalue())

    def test_the_tools_plan_their_tests_alone(self):
        """The tools plan their tests alone."""
        self.repo.write("tools/check/check.py", "# changed\n")
        self.assertEqual(self.repo.planned(), {"tools-check": None, "ruff": None})

    def test_another_tool_does_not_plan_checks_own_tests(self):
        """Another tool does not plan checks own tests."""
        self.repo.write("tools/diagnostics/old_wording.py", "# changed\n")
        self.assertEqual(self.repo.planned(), {"tools": None, "ruff": None})

    def test_a_python_file_outside_tools_plans_ruff(self):
        """A python file outside tools plans ruff."""
        self.repo.write("verification/v61_members.py", "# changed\n")
        self.assertIn("ruff", self.repo.planned())

    def test_a_folder_check_reads_plans_both(self):
        """A folder check reads plans both."""
        self.repo.write("tools/coverage/coverage.py", "# changed\n")
        got = self.repo.planned()
        self.assertIn("tools", got)
        self.assertIn("tools-check", got)

    def test_the_runner_of_the_tools_tests_plans_both(self):
        """The runner of the tools tests plans both."""
        self.repo.write("tools/check/tool_tests.py", "# changed\n")
        self.assertEqual(self.repo.planned(), {"tools": None, "tools-check": None, "ruff": None})


class Full(unittest.TestCase):
    """Tests of full."""

    def test_full_refuses_uncommitted_changes(self):
        """Full refuses uncommitted changes."""
        repo = FakeRepo()
        try:
            self.assertEqual(check.main(["full"], root=repo.root), 2)
        finally:
            repo.close()

    def test_full_runs_on_uncommitted_changes_when_asked_and_says_so(self):
        """Full runs on uncommitted changes when asked and says so."""
        repo = FakeRepo()
        try:
            planned = []
            out = io.StringIO()
            with (
                mock.patch.object(check, "no_clone", lambda root: None),
                mock.patch.object(
                    check, "choose_place", lambda root, what, asked, *a: (check.HOST, None)
                ),
                mock.patch.object(
                    check, "execute", lambda root, plan, force, what="": planned.append(plan) or 0
                ),
                contextlib.redirect_stdout(out),
            ):
                self.assertEqual(check.main(["full", "--wait"], root=repo.root), 2)
                self.assertEqual(planned, [])
                self.assertEqual(check.main(["full", "--uncommitted", "--wait"], root=repo.root), 0)
                self.assertEqual(
                    check.main(["merge", "--uncommitted", "--wait"], root=repo.root), 2
                )
            self.assertEqual(len(planned), 1)
            self.assertEqual(out.getvalue().count("running on uncommitted changes"), 1)
            self.assertIn(
                "--uncommitted applies to `check full` only: a merge's results", out.getvalue()
            )
            # Elsewhere the refusal gives no merge's reason.
            quick = io.StringIO()
            with contextlib.redirect_stdout(quick):
                self.assertEqual(check.main(["quick", "--uncommitted"], root=repo.root), 2)
            self.assertEqual(quick.getvalue().strip(), "--uncommitted applies to `check full` only")
        finally:
            repo.close()

    def test_full_refuses_a_tree_without_the_reference_clone_beside_it(self):
        """Full refuses a tree without the reference clone beside it."""
        repo = FakeRepo()
        try:
            self.assertIn("worktree goes beside the checkout", check.no_clone(repo.root))
            with (
                mock.patch.object(check, "dirty", lambda root: []),
                mock.patch.object(check, "execute") as run,
            ):
                self.assertEqual(check.main(["full", "--wait"], root=repo.root), 2)
            run.assert_not_called()
            # A clone beside the tree is found. Made here, not read from the real checkout's parent: a CI runner
            # has no clone beside its checkout.
            (repo.root.parent / "QB64pe" / "internal" / "c").mkdir(parents=True)
            self.assertIsNone(check.no_clone(repo.root))
        finally:
            repo.close()

    def test_order_failures_first_then_longest_with_needs(self):
        """Order failures first then longest with needs."""
        repo = FakeRepo()
        try:
            for name, result, seconds in (
                ("fmt", "pass", 1),
                ("clippy", "pass", 50),
                ("slice", "fail", 5),
            ):
                check.write_record(
                    repo.root, name, {"result": result, "seconds": seconds, "started": 0}
                )
            plan = check.make_plan(repo.root, QUICK, force=True)
            names = [p.step.name for p in check.order(plan.run, repo.root)]
            self.assertLess(names.index("build"), names.index("slice"))
            self.assertLess(names.index("slice"), names.index("clippy"))
            self.assertLess(names.index("clippy"), names.index("fmt"))
            full = [
                p.step.name
                for p in check.order(check.make_plan(repo.root, FULL, force=True).run, repo.root)
            ]
            self.assertEqual(full[-1], "sandbox")
        finally:
            repo.close()


class Merge(unittest.TestCase):
    """The merge into main: every step again but those its whole suites stand for, and its own."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.repo = FakeRepo()
        self.repo.pass_all()

    def tearDown(self):
        """Remove what setUp made."""
        self.repo.close()

    def test_merge_runs_everything_again_but_the_lists_its_whole_suites_stand_for(self):
        # The writers are a plan of their own, run before this one is made (check.main).
        """Merge runs everything again but the lists its whole suites stand for."""
        writers = {s.name for s in steps.STEPS if s.first}
        self.assertEqual(writers, {"update-lists", "wording"})
        got = self.repo.planned(MERGE)
        self.assertEqual(
            set(got), {s.name for s in steps.STEPS} - steps.MERGE_REPLACES - writers - NAMED_STEPS
        )
        self.assertTrue(all(only is None for only in got.values()))
        self.assertFalse(
            {s.name for s in steps.STEPS if s.layer == MERGE}
            & set(self.repo.planned(FULL, force=True))
        )

    def test_merge_refuses_uncommitted_changes(self):
        """Merge refuses uncommitted changes."""
        self.assertEqual(check.main(["merge"], root=self.repo.root), 2)

    def test_merge_plans_after_the_writers_wrote(self):
        # Every fingerprint of the merge's plan is of the files the writers wrote, not of those before them.
        """Merge plans after the writers wrote."""
        ran = []

        def execute(root, plan, force, what=""):
            ran.append((what, [p.step.name for p in plan.run]))
            if what == "merge: the writers":
                self.repo.write("crates/sema/src/lib.rs", "fn written() {}\n")
            return 0

        planned = []
        real = check.make_plan

        def make_plan(root, layer, *a, **kw):
            plan = real(root, layer, *a, **kw)
            if layer == MERGE:
                planned.append(
                    next(p for p in plan.run if p.step.name == "fmt").inputs.files[
                        "crates/sema/src/lib.rs"
                    ]
                )
            return plan

        with (
            mock.patch.object(check, "dirty", lambda root: []),
            mock.patch.object(check, "no_clone", lambda root: None),
            mock.patch.object(check, "execute", execute),
            mock.patch.object(check, "make_plan", make_plan),
        ):
            self.assertEqual(check.main(["merge", "--wait"], root=self.repo.root), 0)
        self.assertEqual([w for w, _ in ran], ["merge: the writers", "merge"])
        self.assertEqual(sorted(ran[0][1]), ["update-lists", "wording"])
        self.assertNotEqual(planned[0], planned[-1])
        self.assertEqual(planned[-1], check.Hashes(self.repo.root).of("crates/sema/src/lib.rs"))

    def test_the_pass_lists_hold_no_known_failure(self):
        """The pass lists hold no known failure."""
        for name in ("slice", "upstream", "verification", "differential", "nofold"):
            self.assertIn("--pass-list", steps.BY_NAME[name].command, name)

    def test_merge_order_readers_after_the_whole_suites(self):
        """Merge order readers after the whole suites."""
        names = [
            p.step.name
            for p in check.order(check.make_plan(self.repo.root, MERGE).run, self.repo.root)
        ]
        self.assertEqual(names[-1], "sandbox")
        for name, _, _ in steps.WHOLE:
            self.assertLess(names.index("build"), names.index(f"{name}-whole"))
            for reader in (f"{name}-list", "builtins", "counts"):
                self.assertLess(names.index(f"{name}-whole"), names.index(reader))

    def test_a_merge_again_lets_the_earlier_merges_passes_stand(self):
        # OpenSpec change check-rejudge, design D3: a pass of an earlier merge with the same fingerprint stands.
        """A merge again lets the earlier merges passes stand."""
        self.repo.pass_merge(failed=("upstream-whole",))
        # Nothing changed: the failed suite runs again (a failure may be the machine's); its readers stand.
        self.assertEqual(self.repo.plan_reasons(MERGE), {"upstream-whole": "failed last time"})

    def test_just_merge_again_lets_the_earlier_merges_passes_stand(self):
        # Through check.main, not make_plan alone: until 2026-11-13 main forced every merge, so that nothing stood
        # and each `just merge` after a fix ran all its steps again.
        """Just merge again lets the earlier merges passes stand."""
        self.repo.pass_merge(failed=("upstream-whole",))
        ran = {}

        def execute(root, plan, force, what=""):
            ran[what] = [p.step.name for p in plan.run]
            return 0

        with (
            mock.patch.object(check, "dirty", lambda root: []),
            mock.patch.object(check, "no_clone", lambda root: None),
            mock.patch.object(check, "execute", execute),
        ):
            self.assertEqual(check.main(["merge", "--wait"], root=self.repo.root), 0)
        self.assertEqual(ran.get("merge"), ["upstream-whole"])
        self.assertNotIn("merge: the writers", ran, "the writers' passes stand too")

    def test_the_count_blocks_a_merge_writes_leave_its_passes_standing(self):
        """The count blocks a merge writes leave its passes standing."""
        self.repo.pass_merge()
        self.repo.write(
            "tests/corpus/README.md",
            "<!-- counts:corpus-results -->\nnew\n<!-- /counts:corpus-results -->\n",
        )
        self.assertEqual(set(self.repo.plan_reasons(MERGE)), {"counts"})

    def test_the_families_notes_are_an_input_of_reference_alone(self):
        """The families notes are an input of reference alone."""
        self.repo.pass_merge()
        self.repo.write("verification/README.md", "- `v99*`: a new family.\n")
        self.assertEqual(set(self.repo.plan_reasons(MERGE)), {"reference"})

    def test_a_merge_again_after_a_known_list_fix_re_judges(self):
        """A merge again after a known list fix re judges."""
        self.repo.pass_merge(failed=("upstream-whole", "linux-verification"))
        self.repo.write("tools/legacy_tests/known_failures.txt", "compile_tests:c/u1  D-052\n")
        self.repo.write("tests/verification/known.linux.list", "v3\tvaries\n")
        got = self.repo.plan_reasons(MERGE)
        self.assertEqual(got["upstream-whole"], check.REJUDGE_REASON)
        self.assertEqual(got["linux-verification"], check.REJUDGE_REASON)
        # Every whole suite that reads a changed list is judged again, none run; what needs them runs (it reads their
        # results), and the sync that copies the lists.
        for name, step in ((n, steps.BY_NAME[n]) for n in got):
            if step.rejudge is not None:
                self.assertEqual(got[name], check.REJUDGE_REASON, name)
        for name in ("upstream-list", "counts", "linux-sync"):
            self.assertIn(name, got)
        for name in ("build", "nextest", "callsite", "fmt"):
            self.assertNotIn(name, got, f"{name} does not read the lists that changed")

    def test_the_sync_checks_by_content_at_the_first_merge_and_under_force_only(self):
        # design D6: after an earlier merge's sync passed, the copy follows git; the first merge and --force check
        # every file by content.
        """The sync checks by content at the first merge and under force only."""

        def sync(force: bool = False) -> str:
            p = next(
                p
                for p in check.make_plan(self.repo.root, MERGE, force).run
                if p.step.name == "linux-sync"
            )
            return check.command_of(p, self.repo.root, True, True)[0]

        self.repo.write("tests/verification/known.linux.list", "v3\tvaries\n")
        self.assertIn("--checksum", sync(), "pass_all: no earlier merge")
        self.repo.pass_merge()
        self.repo.write("tests/verification/known.linux.list", "v3\tvaries: now\n")
        self.assertNotIn("--checksum", sync())
        self.assertIn("--checksum", sync(force=True))

    def test_a_pass_outside_a_merge_does_not_stand_for_one(self):
        # pass_all records `check full`'s passes: none stands for a merge.
        """A pass outside a merge does not stand for one."""
        self.assertEqual(self.repo.plan_reasons(MERGE)["build"], "no pass of an earlier merge")

    def test_force_still_runs_every_step_of_the_merge(self):
        """Force still runs every step of the merge."""
        self.repo.pass_merge()
        self.repo.write("tools/legacy_tests/known_failures.txt", "compile_tests:c/u1  D-052\n")
        got = self.repo.plan_reasons(MERGE, force=True)
        self.assertEqual(
            set(got),
            {s.name for s in steps.STEPS}
            - steps.MERGE_REPLACES
            - {"update-lists", "wording"}
            - NAMED_STEPS,
        )
        self.assertNotIn(check.REJUDGE_REASON, got.values())

    def test_a_str_step_runs_in_gits_bash(self):
        # `pwd -W` is Git's bash's alone: WSL's bash.exe, which Windows finds first in System32, has no -W.
        """A str step runs in gits bash."""
        if os.name != "nt":
            self.skipTest("Windows only")
        out = subprocess.run([check.bash(), "-c", "pwd -W"], capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stderr)


class Rejudge(unittest.TestCase):
    """A whole suite whose inputs changed only in the known lists is judged again, not run (OpenSpec change
    check-rejudge, design D2)."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.repo = FakeRepo()
        self.repo.pass_merge(failed=("upstream-whole",))

    def tearDown(self):
        """Remove what setUp made."""
        self.repo.close()

    def named(self, name: str) -> dict[str, check.Planned]:
        """The plan of `check <name>` under `full`, by step name."""
        plan = check.make_plan(self.repo.root, FULL, False, check.with_needs([name]), asked=(name,))
        return {p.step.name: p for p in plan.run}

    def test_a_known_list_row_after_a_failure_plans_a_re_judge(self):
        """A known list row after a failure plans a re judge."""
        self.repo.write("tools/legacy_tests/known_failures.txt", "compile_tests:c/u1  D-052\n")
        got = self.named("upstream-whole")
        self.assertEqual(list(got), ["upstream-whole"])
        p = got["upstream-whole"]
        self.assertTrue(p.rejudge)
        cmd, note = check.command_of(p, self.repo.root, False, True)
        self.assertIn("--rejudge", cmd)
        self.assertNotIn("--coverage", cmd)
        self.assertEqual(note, "re-judged: no program ran")

    def test_a_list_row_and_a_crate_change_plan_a_run(self):
        """A list row and a crate change plan a run."""
        self.repo.write("tools/legacy_tests/known_failures.txt", "compile_tests:c/u1  D-052\n")
        self.repo.write("crates/sema/src/lib.rs", "fn b() {}\n")
        got = self.named("upstream-whole")
        self.assertFalse(got["upstream-whole"].rejudge)

    def test_a_re_judge_is_recorded_as_one(self):
        """A re judge is recorded as one."""
        self.repo.write("tools/legacy_tests/known_failures.txt", "compile_tests:c/u1  D-052\n")
        p = self.named("upstream-whole")["upstream-whole"]
        p.step = steps.Step(
            p.step.name,
            p.step.layer,
            p.step.command,
            p.step.inputs,
            rejudge=(sys.executable, "-c", "pass"),
        )
        r = check.run_step(p, self.repo.root, False, True)
        self.assertEqual(
            (r["result"], r["rejudged"], r["run_fingerprint"]), ("pass", True, p.inputs.run)
        )
        # It now stands: nothing changed since.
        self.assertFalse(
            check.can_rejudge(p.step, check.read_record(self.repo.root, "upstream-whole"), p.inputs)
        )

    def test_the_judge_lists_name_every_list_the_runner_reads(self):
        """The judge lists name every list the runner reads."""
        sys.path.insert(0, str(REPO / "tools" / "legacy_tests"))
        import run_legacy_tests as rlt

        args = mock.Mock(
            known_failures=REPO / "tools" / "legacy_tests" / "known_failures.txt",
            corpus_root=REPO / "tests" / "corpus",
            platform="linux",
        )
        _, files = rlt.known_lists(args, verification=True)
        rels = sorted(Path(os.path.relpath(f, REPO)).as_posix() for f in files)
        self.assertEqual(len(rels), 5)
        self.assertEqual(check.matching(steps.JUDGE_LISTS, rels), rels)


class Named(unittest.TestCase):
    """A step asked for by name (`check slice`): its needs first, its fingerprint the same as in its layer."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.repo = FakeRepo()

    def tearDown(self):
        """Remove what setUp made."""
        self.repo.close()

    def named(self, name: str) -> check.Plan:
        """The plan of `check <name>` under `full`."""
        return check.make_plan(self.repo.root, FULL, False, check.with_needs([name]), asked=(name,))

    def test_the_fingerprint_is_the_layers(self):
        """The fingerprint is the layers."""
        named = next(p for p in self.named("slice").run if p.step.name == "slice")
        layer = next(
            p for p in check.make_plan(self.repo.root, QUICK).run if p.step.name == "slice"
        )
        self.assertEqual(named.inputs.fingerprint, layer.inputs.fingerprint)

    def test_its_needs_run_first_unless_they_stand(self):
        """Its needs run first unless they stand."""
        self.assertEqual(check.with_needs(["slice"]), ["build", "slice"])
        self.assertEqual([p.step.name for p in self.named("slice").run], ["build", "slice"])
        self.repo.pass_all()
        self.assertEqual([p.step.name for p in self.named("slice").run], ["slice"])
        self.repo.write("crates/sema/src/lib.rs", "fn b() {}\n")
        self.assertEqual([p.step.name for p in self.named("slice").run], ["build", "slice"])


class Execute(unittest.TestCase):
    """Tests of execute."""

    def test_a_step_whose_need_failed_is_not_run_nor_recorded(self):
        """A step whose need failed is not run nor recorded."""
        repo = FakeRepo()
        try:
            plan = check.make_plan(repo.root, QUICK)
            plan.run = [p for p in plan.run if p.step.name in ("build", "slice")]
            for p in plan.run:
                code = "raise SystemExit(1)" if p.step.name == "build" else "pass"
                p.step = steps.Step(
                    p.step.name,
                    QUICK,
                    (sys.executable, "-c", code),
                    p.step.inputs,
                    needs=p.step.needs,
                )
            self.assertEqual(check.execute(repo.root, plan, False), 1)
            self.assertEqual(check.read_record(repo.root, "build")["result"], "fail")
            self.assertIsNone(check.read_record(repo.root, "slice"))
        finally:
            repo.close()

    def test_a_reader_of_a_failed_need_runs_and_of_a_skipped_one_does_not(self):
        # corpus-list reads the whole suite's results: it runs after a whole suite with a failure, not after a
        # whole suite that did not run (its build failed).
        """A reader of a failed need runs and of a skipped one does not."""
        repo = FakeRepo()
        try:
            for failing, want in (("corpus-whole", "pass"), ("build", None)):
                shutil.rmtree(repo.root / "target", ignore_errors=True)
                plan = check.make_plan(repo.root, FULL, True, check.with_needs(["corpus-list"]))
                for p in plan.run:
                    code = "raise SystemExit(1)" if p.step.name == failing else "pass"
                    p.step = steps.Step(
                        p.step.name,
                        p.step.layer,
                        (sys.executable, "-c", code),
                        p.step.inputs,
                        needs=p.step.needs,
                        after_failure=p.step.after_failure,
                    )
                self.assertEqual(check.execute(repo.root, plan, True), 1)
                got = check.read_record(repo.root, "corpus-list")
                self.assertEqual(got and got["result"], want, failing)
        finally:
            repo.close()

    def test_a_bash_line_without_gits_bash_fails_and_says_so(self):
        """A bash line without gits bash fails and says so."""
        repo = FakeRepo()
        try:
            plan = check.make_plan(repo.root, FULL, True, ["linux-sync"])
            with mock.patch.object(check, "bash", lambda: None):
                r = check.run_step(plan.run[0], repo.root, True, True)
            self.assertEqual((r["result"], r["note"]), ("fail", "Git's bash not found"))
        finally:
            repo.close()

    def test_the_sync_checks_by_content_only_when_forced(self):
        # linux-sync's usual form lets rsync compare sizes and times (one copy per tree, design D2 of
        # linux-sync-per-tree); --force and the merge, which forces every step, ask for the exact copy.
        """The sync checks by content only when forced."""
        repo = FakeRepo()
        try:
            plan = check.make_plan(repo.root, FULL, True, ["linux-sync"])
            usual, note = check.command_of(plan.run[0], repo.root, False, True)
            forced, forced_note = check.command_of(plan.run[0], repo.root, True, True)
            self.assertNotIn("--checksum", usual)
            self.assertEqual(note, "")
            self.assertEqual(forced, usual + " --checksum")
            self.assertEqual(forced_note, "forced: the exact form")
        finally:
            repo.close()

    def test_the_linux_steps_run_in_the_trees_own_copy(self):
        # No step names a copy itself: each runs through tools/linux/run.sh, which takes the copy from the tree it is
        # run from (copy.sh), so a worktree's steps never run in the checkout's copy.
        """The linux steps run in the trees own copy."""
        for s in steps.STEPS:
            if s.name.startswith("linux-") and s.name != "linux-sync":
                self.assertTrue(s.command.startswith(steps.IN_COPY), s.name)
                self.assertNotIn("~/qb64rust", s.command, s.name)
                for script in steps.LINUX_SCRIPTS:
                    self.assertTrue(
                        check.matching(s.inputs, [script]) == [script], (s.name, script)
                    )

    def test_the_copy_is_named_from_the_trees_folder(self):
        """The copy is named from the trees folder."""
        sh = check.bash()
        if sh is None:
            self.skipTest("Git's bash not found")
        rule = REPO / "tools/linux/copy.sh"
        for tree, want in (
            ("/x/QB64Rust", "qb64rust"),
            ("/x/QB64Rust-full", "qb64rust-full"),
            ("/x/Q/", "q"),
        ):
            out = subprocess.run(
                [sh, "-c", f"HOME=/h; source '{rule.as_posix()}' && linux_copy '{tree}'"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(out.stdout.strip(), f"/h/{want}", (tree, out.stderr))

    def test_each_run_adds_a_line_to_the_history(self):
        """Each run adds a line to the history."""
        repo = FakeRepo()
        try:
            repo.pass_all()
            # Not a .py file, which would plan `ruff` too.
            repo.write("tools/check/notes.txt", "changed\n")
            plan = check.make_plan(repo.root, QUICK)
            name = plan.run[0].step.name
            self.assertEqual(name, "tools-check")
            plan.run[0].step = steps.Step(
                name, QUICK, (sys.executable, "-c", "pass"), plan.run[0].step.inputs
            )
            self.assertEqual(check.execute(repo.root, plan, False, "quick"), 0)
            self.assertEqual(
                check.main(["quick"], root=repo.root), 0
            )  # nothing to run: a line all the same
            first, second = check.read_history(repo.root)
            self.assertEqual(
                (first["what"], list(first["ran"]), first["ran"][name][0]),
                ("quick", [name], "pass"),
            )
            self.assertIn("fmt", first["standing"])
            self.assertEqual(second["ran"], {})
            self.assertEqual(check.history(repo.root, 14), 0)
        finally:
            repo.close()

    def test_a_failed_steps_log_is_kept_and_named_in_the_history(self):
        """A failed steps log is kept and named in the history."""
        repo = FakeRepo()
        try:
            repo.pass_all()
            # Not a .py file, which would plan `ruff` too.
            repo.write("tools/check/notes.txt", "changed\n")
            plan = check.make_plan(repo.root, QUICK)
            name = plan.run[0].step.name
            fail = (sys.executable, "-c", "print('broken: p1'); raise SystemExit(1)")
            plan.run[0].step = steps.Step(name, QUICK, fail, plan.run[0].step.inputs)
            self.assertEqual(check.execute(repo.root, plan, False, "quick"), 1)
            kept = check.read_history(repo.root)[-1]["kept"][name]
            self.assertIn("broken: p1", (repo.root / kept).read_text(encoding="utf-8"))
            # The next run makes the step's own log again; the copy stays.
            self.assertTrue((repo.root / kept).is_file())
        finally:
            repo.close()

    def test_only_the_last_failed_logs_of_a_step_are_kept(self):
        """Only the last failed logs of a step are kept."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            logs = root / "target/check/logs"
            (logs / "failed").mkdir(parents=True)
            log = logs / "clippy.log"
            log.write_text("now\n", encoding="utf-8")
            for i in range(check.KEPT_FAILED_LOGS + 2):
                (logs / "failed" / f"clippy-2026-01-0{i + 1}_000000.log").write_text(
                    "old\n", encoding="utf-8"
                )
            other = logs / "failed" / "clippy-linux-2026-01-01_000000.log"
            other.write_text("other step\n", encoding="utf-8")
            kept = check.keep_failed_log(root, "clippy", log)
            left = sorted(f.name for f in (logs / "failed").glob("clippy-2*.log"))
            self.assertEqual(len(left), check.KEPT_FAILED_LOGS)
            self.assertEqual(left[-1], Path(kept).name)
            self.assertTrue(other.is_file())


class OneRunAtATime(unittest.TestCase):
    """The lock target/check/run.lock (2026-11-18)."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.repo = FakeRepo()
        self.repo.pass_all()

    def tearDown(self):
        """Remove what setUp made."""
        self.repo.close()

    def hold(self, pid: int, written: float | None = None) -> None:
        """Writes the lock as if the process held it, last written at `written` (now by default)."""
        lock = check.lock_path(self.repo.root)
        lock.parent.mkdir(parents=True, exist_ok=True)
        t = time.time() if written is None else written
        lock.write_text(
            json.dumps({"pid": pid, "what": "full", "started": t, "written": t}), encoding="utf-8"
        )

    def test_a_second_run_refuses_while_one_runs(self):
        """A second run refuses while one runs."""
        self.hold(os.getpid())
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(check.main(["quick", "--wait"], root=self.repo.root), 2)
        self.assertIn("`check full` is running", out.getvalue())
        self.assertTrue(check.lock_path(self.repo.root).is_file())  # still the other run's
        # Reading is not refused.
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(check.main(["status"], root=self.repo.root), 0)
            self.assertEqual(check.main(["quick", "--plan"], root=self.repo.root), 0)

    def test_a_lock_left_by_a_run_that_ended_is_taken_over_and_released(self):
        """A lock left by a run that ended is taken over and released."""
        ended = subprocess.Popen([sys.executable, "-c", "pass"])
        ended.wait()
        self.hold(ended.pid)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(check.main(["quick", "--wait"], root=self.repo.root), 0)
        self.assertIn("was left by a run that ended; taken over", out.getvalue())
        self.assertFalse(check.lock_path(self.repo.root).is_file())

    def test_a_lock_being_written_is_held_and_an_old_unreadable_one_is_not(self):
        """A lock being written is held and an old unreadable one is not."""
        lock = check.lock_path(self.repo.root)
        lock.parent.mkdir(parents=True, exist_ok=True)
        lock.write_text("", encoding="utf-8")  # created, not yet written
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(check.main(["quick", "--wait"], root=self.repo.root), 2)
        self.assertIn("refused", out.getvalue())
        self.assertTrue(lock.is_file())
        old = time.time() - check.FRESH_LOCK_SECONDS - 5
        os.utime(lock, (old, old))
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(check.main(["quick", "--wait"], root=self.repo.root), 0)
        self.assertFalse(lock.is_file())

    def test_a_stale_lock_replaced_meanwhile_is_put_back(self):
        # Between reading the stale lock and moving it aside, another run took it over: its lock stays.
        """A stale lock replaced meanwhile is put back."""
        ended = subprocess.Popen([sys.executable, "-c", "pass"])
        ended.wait()
        self.hold(ended.pid)
        lock = check.lock_path(self.repo.root)
        theirs = json.dumps(
            {"pid": os.getpid(), "what": "full", "started": time.time(), "written": time.time()}
        )
        real_replace = os.replace

        def replace(src, dst):
            if Path(src) == lock:
                lock.write_text(theirs, encoding="utf-8")
            return real_replace(src, dst)

        out = io.StringIO()
        with mock.patch.object(check.os, "replace", replace), contextlib.redirect_stdout(out):
            refused = check.take_lock(self.repo.root, "quick")
        self.assertIn("is running", refused or "")
        self.assertEqual(lock.read_text(encoding="utf-8"), theirs)
        self.assertEqual(list(lock.parent.glob("run.lock.*")), [])

    def test_a_holder_whose_start_cannot_be_read_is_held_with_a_hint(self):
        """A holder whose start cannot be read is held with a hint."""
        self.hold(4242)
        with mock.patch.object(check, "process_started", lambda pid: 0.0):
            refused = check.take_lock(self.repo.root, "quick")
        self.assertIn("If process 4242 is not a `check`", refused or "")
        self.assertIn("delete target/check/run.lock", refused or "")

    def test_a_stale_lock_busy_for_a_moment_is_still_taken_over(self):
        """A stale lock busy for a moment is still taken over."""
        ended = subprocess.Popen([sys.executable, "-c", "pass"])
        ended.wait()
        self.hold(ended.pid)
        lock = check.lock_path(self.repo.root)
        real_replace, busy = os.replace, [2]

        def replace(src, dst):
            if Path(src) == lock and busy[0]:
                busy[0] -= 1
                raise PermissionError("in use")
            return real_replace(src, dst)

        with (
            mock.patch.object(check.os, "replace", replace),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            self.assertIsNone(check.take_lock(self.repo.root, "quick"))
        self.assertEqual(json.loads(lock.read_text(encoding="utf-8"))["pid"], os.getpid())

    def test_a_run_in_another_worktree_is_named_not_refused(self):
        """A run in another worktree is named not refused."""
        other = Path(self.repo.tmp.name) / "repo-full"
        lock = check.lock_path(other)
        lock.parent.mkdir(parents=True)
        t = time.time()
        lock.write_text(
            json.dumps({"pid": os.getpid(), "what": "merge", "started": t, "written": t}),
            encoding="utf-8",
        )
        with mock.patch.object(check, "worktrees", lambda root: [self.repo.root, other]):
            notes = check.other_runs(self.repo.root)
            self.assertEqual(len(notes), 1)
            self.assertIn("`check merge` is running in the worktree repo-full", notes[0])
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                check.main(["quick", "--wait"], root=self.repo.root)
            self.assertIn("is running in the worktree repo-full", out.getvalue())
            # A lock whose process has ended is no run.
            ended = subprocess.Popen([sys.executable, "-c", "pass"])
            ended.wait()
            lock.write_text(
                json.dumps({"pid": ended.pid, "what": "merge", "started": t, "written": t}),
                encoding="utf-8",
            )
            self.assertEqual(check.other_runs(self.repo.root), [])

    def test_a_process_id_that_started_after_the_lock_is_not_its_run(self):
        """A process id that started after the lock is not its run."""
        self.hold(os.getpid(), written=time.time() - 3600 * 24 * 365)
        if os.name != "nt":
            self.skipTest("the start time is read on Windows only")
        self.assertIsNone(check.lock_holder(self.repo.root))

    def test_the_run_in_the_background_holds_the_handed_lock(self):
        """The run in the background holds the handed lock."""
        self.hold(os.getpid())
        with mock.patch.dict(os.environ, {check.HANDED_LOCK: "1"}):
            self.assertIsNone(check.take_lock(self.repo.root, "quick"))
            # Taken once: a program it starts sees no handed lock.
            self.assertNotIn(check.HANDED_LOCK, os.environ)
        check.hand_lock(self.repo.root, 4242)
        held = json.loads(check.lock_path(self.repo.root).read_text(encoding="utf-8"))
        self.assertEqual((held["pid"], held["background"], held["what"]), (4242, True, "full"))
        check.release_lock(self.repo.root)  # not this process's any more
        self.assertTrue(check.lock_path(self.repo.root).is_file())


class CommunityStep(unittest.TestCase):
    """The step `community` and its external input (OpenSpec change community-programs, design D6)."""

    def test_the_step_rests_on_the_build_the_tool_the_manifest_and_the_clones(self):
        """The step rests on the build the tool the manifest and the clones."""
        s = steps.BY_NAME["community"]
        self.assertEqual(s.layer, FULL)
        self.assertTrue(s.vm)
        self.assertEqual(s.external, ("community",))
        self.assertIn("build", s.needs)
        for glob in ("tests/community/**", "tools/community/**"):
            self.assertIn(glob, s.inputs)
        self.assertEqual(s.outputs, ("target/community/results.json",))
        self.assertIsInstance(s.command, tuple)

    def test_the_external_input_follows_the_clones_heads(self):
        """The external input follows the clones heads."""
        check.external.cache_clear()
        with tempfile.TemporaryDirectory() as d:
            root = Path(d) / "tree"
            root.mkdir()
            with mock.patch.dict(os.environ, {}, clear=False):
                os.environ.pop("QB64RUST_COMMUNITY", None)
                none = check.external("community", root)
                (Path(d) / "community").mkdir()
                (Path(d) / "community" / "heads.txt").write_text("draw " + "a" * 40 + "\n")
                check.external.cache_clear()
                first = check.external("community", root)
                (Path(d) / "community" / "heads.txt").write_text("draw " + "b" * 40 + "\n")
                check.external.cache_clear()
                second = check.external("community", root)
        check.external.cache_clear()
        self.assertEqual(len({none, first, second}), 3)
        self.assertIn("a" * 40, first)

    def test_only_a_run_with_the_step_asks_the_vm_to_copy_the_clones(self):
        """Only a run with the step asks the vm to copy the clones."""
        seen = []

        def fake_run(cmd, **kw):
            seen.append(cmd)
            return subprocess.CompletedProcess(cmd, 0, stdout="", stderr="")

        for community in (False, True):
            seen.clear()
            vm = check.SuitesVM(REPO, community=community)
            with (
                mock.patch.object(check.subprocess, "run", fake_run),
                contextlib.redirect_stdout(io.StringIO()),
            ):
                self.assertIsNone(vm.start())
                vm.stop()
            self.assertEqual("-Community" in seen[0], community, seen[0])

    def test_the_partial_step_runs_only_when_named_and_keeps_its_own_results(self):
        """The partial step runs only when named and keeps its own results."""
        whole, part = steps.BY_NAME["community"], steps.BY_NAME["community-partial"]
        self.assertEqual(part.layer, steps.NAMED)
        self.assertTrue(part.vm)
        # The same inputs, so it reads what the whole step reads; its own results file, so results.json stays.
        self.assertEqual(
            (part.inputs, part.needs, part.external), (whole.inputs, whole.needs, whole.external)
        )
        self.assertEqual(part.outputs, ("target/community/results-partial.json",))
        self.assertEqual(part.command[part.command.index("--results") + 1], part.outputs[0])

    def test_a_community_target_names_repositories_of_the_manifest(self):
        """A community target names repositories of the manifest."""
        self.assertIsNone(check.community_repos(REPO, "community"))
        self.assertIsNone(check.community_repos(REPO, "crates/sema"))
        self.assertEqual(check.community_repos(REPO, "community/draw"), ["draw"])
        self.assertEqual(check.community_repos(REPO, "community\\gx, draw,gx/"), ["gx", "draw"])
        # A trailing slash is stripped, so `community/` is the whole step, as before.
        self.assertIsNone(check.community_repos(REPO, "community/"))
        self.assertIn("name the repositories", check.community_repos(REPO, "community/,"))
        why = check.community_repos(REPO, "community/draw,nothere")
        self.assertIsInstance(why, str)
        self.assertIn("nothere", why)
        self.assertNotIn("draw", why)

    def test_the_partial_command_takes_one_only_per_repository(self):
        """The partial command takes one only per repository."""
        step = steps.BY_NAME["community-partial"]
        p = check.Planned(
            step, check.Inputs("f", {}), "asked", extra=("--only", "draw", "--only", "gx")
        )
        cmd, _ = check.command_of(p, REPO, False, True)
        self.assertEqual(cmd, [*step.command, "--only", "draw", "--only", "gx"])

    def test_the_environment_names_another_place(self):
        """The environment names another place."""
        check.external.cache_clear()
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "heads.txt").write_text("x " + "c" * 40 + "\n")
            with mock.patch.dict(os.environ, {"QB64RUST_COMMUNITY": d}):
                text = check.external("community", Path(d) / "tree")
        check.external.cache_clear()
        self.assertIn("c" * 40, text)


# The steps in no layer, which run only when named (DECISIONS.md 2026-11-20).
NAMED_STEPS = {s.name for s in steps.STEPS if s.layer == steps.NAMED}


class WasmSteps(unittest.TestCase):
    """The wasm steps (OpenSpec change wasm-console, design D8; spec testing/check-workflow)."""

    def test_the_slice_in_full_and_the_family_only_when_named(self):
        """The slice in full and the family only when named."""
        self.assertEqual(
            NAMED_STEPS,
            {
                "wasm-verification",
                "wasm-rerun",
                "community-partial",
                "libqb-coverage",
                "libqb-coverage-rerun",
                "libqb-unit-coverage",
            },
        )
        self.assertEqual(steps.BY_NAME["wasm-slice"].layer, FULL)
        self.assertFalse(steps.BY_NAME["wasm-slice"].vm)
        family = steps.BY_NAME["wasm-verification"]
        self.assertTrue(family.vm)
        self.assertIn("--platform", family.command)
        # Its own results folder: never the Windows family's results-verification.json.
        self.assertEqual(family.outputs, ("target/legacy-tests/wasm/results-verification.json",))
        # The slice writes there too, never over a Windows run's results-partial.json.
        slice_cmd = steps.BY_NAME["wasm-slice"].command
        self.assertEqual(slice_cmd[slice_cmd.index("--results") + 1], steps.WASM_RESULTS)
        rerun = steps.BY_NAME["wasm-rerun"]
        self.assertTrue(rerun.vm)
        self.assertEqual(rerun.command[rerun.command.index("--list") + 1], "tests/wasm/rerun.list")
        self.assertEqual(rerun.outputs, ("target/legacy-tests/wasm/results-partial.json",))
        for s in ("wasm-slice", "wasm-verification", "wasm-rerun"):
            self.assertIn("emsdk", steps.BY_NAME[s].external, s)
            self.assertIn("libqb/**", steps.BY_NAME[s].inputs, s)

    def test_the_vm_limit_of_the_family_is_its_floor(self):
        """The vm limit of the family is its floor."""
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(check.vm_limit(Path(d), "wasm-verification"), 6 * 3600)
            self.assertEqual(check.vm_limit(Path(d), "wasm-slice"), check.VM_LIMIT_FLOOR)

    def test_the_sdk_is_found_beside_the_checkout_or_by_the_variable(self):
        """The sdk is found beside the checkout or by the variable."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d) / "tree"
            with mock.patch.dict(os.environ, {}, clear=False):
                os.environ.pop(check.EMSDK_ENV, None)
                self.assertEqual(check.emsdk_root(root), Path(d) / "emsdk")
                self.assertIn(
                    "no Emscripten SDK", check.emsdk_missing(steps.BY_NAME["wasm-slice"], root)
                )
                self.assertIsNone(check.emsdk_missing(steps.BY_NAME["fmt"], root))
                version = Path(d) / "emsdk" / "upstream" / "emscripten" / "emscripten-version.txt"
                version.parent.mkdir(parents=True)
                version.write_text('"7.0.0"\n')
                self.assertIsNone(check.emsdk_missing(steps.BY_NAME["wasm-slice"], root))
                check.external.cache_clear()
                self.assertIn("7.0.0", check.external("emsdk", root))
                check.external.cache_clear()
                self.assertEqual(
                    check.emsdk_env(steps.BY_NAME["wasm-slice"], root),
                    {check.EMSDK_ENV: str(Path(d) / "emsdk")},
                )
                self.assertEqual(check.emsdk_env(steps.BY_NAME["fmt"], root), {})
            with mock.patch.dict(os.environ, {check.EMSDK_ENV: str(Path(d) / "other")}):
                self.assertEqual(check.emsdk_root(root), Path(d) / "other")

    def test_the_vm_job_has_the_command_and_the_sdk(self):
        # Scenario "The whole family goes to the VM": step.ps1's job holds the runner's line for the wasm platform
        # and QB64RUST_EMSDK_ROOT at the path the VM has the SDK at, the host's.
        """The vm job has the command and the sdk."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d) / "tree"
            root.mkdir()
            step = steps.BY_NAME["wasm-verification"]
            p = check.Planned(step, check.Inputs("f", {}), "asked", where=check.VM)
            vm = SimpleNamespace(start=lambda: None)
            with (
                mock.patch.dict(os.environ, {}, clear=False),
                mock.patch.object(
                    check.subprocess,
                    "run",
                    # git's answers: the commit, and a clean tree.
                    lambda *a, **k: SimpleNamespace(
                        returncode=0, stdout="abc1234\n" if "rev-parse" in a[0] else ""
                    ),
                ),
            ):
                os.environ.pop(check.EMSDK_ENV, None)
                check.run_in_vm(p, root, list(step.command), io.BytesIO(), vm)
            job = json.loads(
                (check.state(root) / "vm" / "wasm-verification.json").read_text(encoding="utf-8")
            )
        self.assertEqual(job["command"], list(step.command))
        self.assertIn("wasm", job["command"])
        self.assertEqual(job["env"][check.EMSDK_ENV], str(Path(d) / "emsdk"))
        self.assertEqual(job["limit"], 6 * 3600)
        # The VM's copy of the tree has no .git: the job names the host's commit (libqb_coverage.py's summary).
        self.assertEqual(job["env"]["QB64RUST_TREE_COMMIT"], "abc1234")

    def test_without_the_sdk_not_run_and_a_failure_only_in_a_merge(self):
        # Scenarios "A full run on a machine without the SDK" and "A merge without the SDK".
        """Without the sdk not run and a failure only in a merge."""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d) / "tree"
            (root / "target").mkdir(parents=True)
            step = steps.BY_NAME["wasm-slice"]
            inputs = check.Inputs("f", {})
            for merge, want in ((False, 0), (True, 1)):
                plan = check.Plan([check.Planned(step, inputs, "changed", merge=merge)], [], [])
                out = io.StringIO()
                with (
                    mock.patch.dict(os.environ, {check.EMSDK_ENV: str(Path(d) / "none")}),
                    mock.patch.object(
                        check, "run_step", lambda *a, **k: self.fail("a step without its SDK ran")
                    ),
                    mock.patch.object(check, "log_history", lambda *a, **k: None),
                    contextlib.redirect_stdout(out),
                ):
                    self.assertEqual(check.execute(root, plan, False), want, merge)
                self.assertIn("wasm-slice", out.getvalue())
                self.assertIn("not run: no Emscripten SDK", out.getvalue())


class LibqbCoverageSteps(unittest.TestCase):
    """The libqb-coverage steps (OpenSpec change libqb-coverage, design D5)."""

    def test_they_run_in_the_vm_on_what_the_whole_suites_read(self):
        """Both run in the VM, read the whole suites' inputs and the coverage tools, and bring the report back."""
        for name in ("libqb-coverage", "libqb-coverage-rerun"):
            s = steps.BY_NAME[name]
            self.assertTrue(s.vm, name)
            self.assertEqual(s.layer, steps.NAMED, name)
            self.assertEqual(s.vm_first, steps.V37_LIBS, name)
            for whole in ("corpus-whole", "upstream-whole", "verification-whole"):
                self.assertTrue(set(steps.BY_NAME[whole].inputs) <= set(s.inputs), (name, whole))
            self.assertIn("tools/coverage/**", s.inputs, name)
            self.assertIn("target/coverage/libqb/report.txt", s.outputs, name)
        whole = steps.BY_NAME["libqb-coverage"]
        self.assertNotIn("--list", whole.command)
        self.assertIn("tests/libqb/coverage.md", whole.outputs)
        rerun = steps.BY_NAME["libqb-coverage-rerun"]
        self.assertEqual(
            rerun.command[rerun.command.index("--list") + 1], "tests/libqb/coverage-rerun.list"
        )
        self.assertNotIn("tests/libqb/coverage.md", rerun.outputs)

    def test_the_unit_tests_coverage_reads_what_the_unit_tests_read(self):
        """libqb-unit-coverage runs only when named, on the unit tests' inputs, and brings its summary back."""
        s = steps.BY_NAME["libqb-unit-coverage"]
        self.assertTrue(s.vm)
        self.assertEqual(s.layer, steps.NAMED)
        self.assertIn("--unit", s.command)
        self.assertTrue(set(steps.BY_NAME["libqb-unit"].inputs) <= set(s.inputs))
        self.assertIn("tools/coverage/**", s.inputs)
        self.assertIn("tests/libqb/unit-coverage.md", s.outputs)


class VmSteps(unittest.TestCase):
    """steps.py's marks for the suites VM (OpenSpec change vm-suites, design D8, D9)."""

    def test_each_vm_step_is_a_list_and_a_runner_step_names_its_results_file(self):
        """Each vm step is a list and a runner step names its results file."""
        vm = [s for s in steps.STEPS if s.vm]
        self.assertEqual(
            {s.name for s in vm},
            {
                "slice",
                "upstream",
                "verification",
                "callsite",
                "cli",
                "qbasic",
                "addprefix",
                "format",
                "format-corpus",
                "differential",
                "reference-examples",
                "guide-recipes",
                "guide-topics",
                "nofold",
                "coverage",
                "community",
                "community-partial",
                "corpus-whole",
                "upstream-whole",
                "verification-whole",
                "wasm-verification",
                "wasm-rerun",
                "libqb-unit",
                "libqb-coverage",
                "libqb-coverage-rerun",
                "libqb-unit-coverage",
            },
        )
        for s in vm:
            self.assertIsInstance(s.command, tuple, s.name)
            if steps.RUNNER not in s.command:
                continue
            folder = (
                s.command[s.command.index("--results") + 1]
                if "--results" in s.command
                else steps.RESULTS
            )
            named = [o for o in s.outputs if o.endswith(".json")]
            self.assertEqual(len(named), 1, s.name)
            self.assertTrue(named[0].startswith(folder + "/results-"), (s.name, named))
            partial = "--list" in s.command or "--glob" in s.command
            self.assertEqual(named[0].endswith("/results-partial.json"), partial, s.name)
        self.assertEqual(
            steps.BY_NAME["coverage"].outputs, ("target/coverage/runs/results-partial.json",)
        )

    def test_the_whole_suites_are_lists_that_clear_their_counts(self):
        """The whole suites are lists that clear their counts."""
        for name, suite, _ in steps.WHOLE:
            s = steps.BY_NAME[f"{name}-whole"]
            counts = f"{steps.COUNTS}/{name}.txt"
            self.assertIsInstance(s.command, tuple)
            self.assertEqual(s.clears, (counts,))
            self.assertIn(counts, s.outputs)
            self.assertIn(f"{steps.RESULTS}/results-{suite}.json", s.outputs)
            self.assertEqual(s.command[s.command.index("--coverage") + 1], counts)
        self.assertEqual(steps.BY_NAME["verification-whole"].vm_first, steps.V37_LIBS)
        self.assertEqual(steps.BY_NAME["verification"].vm_first, steps.V37_LIBS)

    def test_a_cleared_record_goes_before_a_run_on_the_host(self):
        """A cleared record goes before a run on the host."""
        repo = FakeRepo()
        try:
            counts = repo.root / steps.COUNTS / "corpus.txt"
            repo.write(f"{steps.COUNTS}/corpus.txt", "old\n")
            plan = check.make_plan(repo.root, FULL, True, ["corpus-whole"])
            p = plan.run[0]
            p.step = dataclasses.replace(p.step, command=(sys.executable, "-c", "pass"))
            check.run_step(p, repo.root, True, True)
            self.assertFalse(counts.exists())
            self.assertTrue(counts.parent.is_dir())
        finally:
            repo.close()


# Stands in for tools/winvm/suites.ps1 and step.ps1: each call is a line of the log FAKE_VM_LOG, and a step runs the
# job's command on the host.
FAKE_VM = """
import json, os, subprocess, sys, time
from pathlib import Path
which, args = Path(sys.argv[1]).stem, sys.argv[2:]
with open(os.environ["FAKE_VM_LOG"], "a", encoding="utf-8") as f:
    f.write(" ".join([which] + [a for a in args if a.startswith("-")]) + "\\n")
if which == "step" and os.environ.get("FAKE_VM_HANG"):
    time.sleep(float(os.environ["FAKE_VM_HANG"]))
if which == "step":
    job = json.loads(Path(args[args.index("-Job") + 1]).read_text(encoding="utf-8"))
    sys.exit(subprocess.run(job["command"]).returncode)
sys.exit(int(os.environ.get("FAKE_VM_EXIT_" + which.upper(), "0")))
"""


class VmPlace(unittest.TestCase):
    """`--where`, the suites VM's session of a run, and the place in a result (spec testing/check-workflow; design
    D6, D9, D10, D11)."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.repo = FakeRepo()
        base = Path(self.repo.tmp.name)
        self.fake = base / "fake_vm.py"
        self.fake.write_text(FAKE_VM, encoding="utf-8")
        self.calls = base / "calls.txt"
        patches = (
            mock.patch.dict(os.environ, {"FAKE_VM_LOG": str(self.calls)}),
            mock.patch.object(
                check,
                "powershell",
                lambda root, script, *a: [sys.executable, str(self.fake), script, *a],
            ),
            mock.patch.object(check, "toolchain_path", lambda root: ""),
        )
        for p in patches:
            p.start()
            self.addCleanup(p.stop)

    def tearDown(self):
        """Remove what setUp made."""
        self.repo.close()

    def log(self) -> list[str]:
        """The calls the fake VM script recorded, one per line."""
        return self.calls.read_text(encoding="utf-8").splitlines() if self.calls.is_file() else []

    def plan_of(self, names, where=check.VM, codes=None) -> check.Plan:
        """The forced plan of the named steps, each step's command replaced by `python -c` with its
        code from `codes`, or `pass` when it has none."""
        plan = check.make_plan(self.repo.root, FULL, True, names, where=where)
        for p in plan.run:
            code = (codes or {}).get(p.step.name, "pass")
            p.step = dataclasses.replace(p.step, command=(sys.executable, "-c", code))
        return plan

    def test_three_steps_restore_the_vm_once_and_it_is_off_after_a_failing_last_one(self):
        """Three steps restore the vm once and it is off after a failing last one."""
        plan = self.plan_of(
            ["build", "slice", "verification", "differential"],
            codes={"verification": "raise SystemExit(1)"},
        )
        # verification last of the three in the order: the longest by its last time.
        check.write_record(
            self.repo.root, "verification", {"result": "pass", "seconds": 999, "started": 0}
        )
        check.write_record(self.repo.root, "slice", {"result": "pass", "seconds": 5, "started": 0})
        check.write_record(
            self.repo.root, "differential", {"result": "pass", "seconds": 6, "started": 0}
        )
        with mock.patch.object(
            check,
            "order",
            lambda run, root: sorted(run, key=lambda p: p.step.name == "verification"),
        ):
            self.assertEqual(check.execute(self.repo.root, plan, True), 1)
        self.assertEqual(
            self.log(),
            [
                "suites -Start -Tree",
                "step -Tree -Job",
                "step -Tree -Job",
                "step -Tree -Job",
                "suites -Stop",
            ],
        )
        got = {
            n: check.read_record(self.repo.root, n)
            for n in ("build", "slice", "verification", "differential")
        }
        self.assertEqual(
            {n: (r["result"], r["where"]) for n, r in got.items()},
            {
                "build": ("pass", "host"),
                "slice": ("pass", "vm"),
                "verification": ("fail", "vm"),
                "differential": ("pass", "vm"),
            },
        )

    def test_a_failed_start_fails_the_vm_steps_and_turns_the_vm_off(self):
        """A failed start fails the vm steps and turns the vm off."""
        plan = self.plan_of(["build", "slice", "differential"])
        with mock.patch.dict(os.environ, {"FAKE_VM_EXIT_SUITES": "1"}):
            self.assertEqual(check.execute(self.repo.root, plan, True), 1)
        self.assertEqual(self.log(), ["suites -Start -Tree", "suites -Stop"])
        self.assertEqual(check.read_record(self.repo.root, "build")["result"], "pass")
        for name in ("slice", "differential"):
            self.assertIn(
                "the suites VM cannot be used", check.read_record(self.repo.root, name)["note"]
            )

    def test_without_hyper_v_a_full_run_falls_back_to_the_host_saying_so_once(self):
        """Without hyper v a full run falls back to the host saying so once."""
        why = "Hyper-V cannot be used: the module Hyper-V was not loaded"
        out = io.StringIO()
        with (
            mock.patch.object(check, "dirty", lambda root: []),
            mock.patch.object(check, "no_clone", lambda root: None),
            mock.patch.object(check, "vm_refusal", lambda root: why),
            mock.patch.object(
                check, "execute", lambda root, plan, force, what="": self.planned.append(plan) or 0
            ),
            contextlib.redirect_stdout(out),
        ):
            self.planned = []
            self.assertEqual(check.main(["full", "--wait"], root=self.repo.root), 0)
        self.assertEqual(out.getvalue().count("the suites VM cannot be used"), 1)
        self.assertIn(why, out.getvalue())
        self.assertTrue(all(p.where == check.HOST for p in self.planned[0].run))
        self.assertIsNone(self.planned[0].vm_refusal)

    def test_the_vm_asked_for_but_missing_fails_its_steps_and_the_host_steps_run(self):
        """The vm asked for but missing fails its steps and the host steps run."""
        why = "there is no VM named qb64rust-suites: make it with tools\\winvm\\create.ps1 -Shape Suites"
        out = io.StringIO()
        with (
            mock.patch.object(check, "dirty", lambda root: []),
            mock.patch.object(check, "no_clone", lambda root: None),
            mock.patch.object(check, "vm_refusal", lambda root: why),
            contextlib.redirect_stdout(out),
        ):
            self.assertEqual(
                check.main(["full", "--where", "vm", "--plan"], root=self.repo.root), 0
            )
        self.assertIn("the steps that run programs fail", out.getvalue())
        plan = self.plan_of(["build", "slice"])
        plan.vm_refusal = why
        self.assertEqual(check.execute(self.repo.root, plan, True), 1)
        self.assertEqual(self.log(), [], "the VM is never started")
        self.assertEqual(check.read_record(self.repo.root, "build")["result"], "pass")
        slice_ = check.read_record(self.repo.root, "slice")
        self.assertEqual((slice_["result"], slice_["where"]), ("fail", "vm"))
        self.assertIn("create.ps1", slice_["note"])

    def test_a_host_pass_does_not_stand_for_a_vm_run(self):
        """A host pass does not stand for a vm run."""
        self.repo.pass_all()
        host = check.make_plan(self.repo.root, FULL)
        self.assertEqual(host.run, [])
        vm = check.make_plan(self.repo.root, FULL, where=check.VM)
        planned = {p.step.name: p.where for p in vm.run}
        self.assertEqual(
            planned, {s.name: check.VM for s in steps.STEPS if s.vm and s.layer in (QUICK, FULL)}
        )
        self.assertIn("build", {s.name for s, _ in vm.standing})

    def test_the_status_of_a_step_says_its_pass_was_in_the_vm(self):
        """The status of a step says its pass was in the vm."""
        plan = self.plan_of(["build", "slice"])
        check.execute(self.repo.root, plan, True)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            check.status(self.repo.root)
        line = next(ln for ln in out.getvalue().splitlines() if " slice " in ln)
        self.assertIn("pass in the VM", line)
        build = next(ln for ln in out.getvalue().splitlines() if " build " in ln)
        self.assertNotIn("in the VM", build)

    def test_quick_plans_as_before_and_asks_nothing_of_the_vm(self):
        """Quick plans as before and asks nothing of the vm."""

        def no_vm(root):
            raise AssertionError("quick must not look for the VM")

        before = {
            p.step.name: p.inputs.fingerprint for p in check.make_plan(self.repo.root, QUICK).run
        }
        with (
            mock.patch.object(check, "vm_refusal", no_vm),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(check.main(["quick", "--plan"], root=self.repo.root), 0)
        self.assertEqual(check.choose_place(self.repo.root, QUICK, None), (check.HOST, None))
        hosted = check.make_plan(self.repo.root, QUICK, where=check.HOST)
        self.assertEqual({p.step.name: p.inputs.fingerprint for p in hosted.run}, before)
        self.assertTrue(all(p.where == check.HOST for p in hosted.run))

    def test_quick_where_vm_puts_only_the_slice_and_libqb_unit_in_the_vm(self):
        """Quick where vm puts only the slice and libqb's unit tests in the vm."""
        plan = check.make_plan(self.repo.root, QUICK, where=check.VM)
        got = {p.step.name: p.where for p in plan.run}
        self.assertEqual(got.pop("slice"), check.VM)
        self.assertEqual(got.pop("libqb-unit"), check.VM)
        self.assertTrue(
            {"fmt", "build", "clippy", "nextest", "lists", "doc", "tools", "tools-check"}
            <= set(got)
        )
        self.assertEqual(set(got.values()), {check.HOST})

    def test_the_clones_toolchain_on_the_host_is_one_line_of_the_report(self):
        """The clones toolchain on the host is one line of the report."""
        for second, want in (
            ("clone: the toolchain of the QB64pe clone next to the repository", 1),
            ("installed: x", 0),
        ):
            plan = self.plan_of(["build", "slice", "upstream"], where=check.HOST)
            out = io.StringIO()
            with (
                mock.patch.object(
                    check, "toolchain_path", lambda root, second=second: f"somewhere\n{second}\n"
                ),
                contextlib.redirect_stdout(out),
            ):
                self.assertEqual(check.execute(self.repo.root, plan, True), 0)
            self.assertEqual(out.getvalue().count("qb64rust toolchain install"), want, second)

    def test_the_cli_tests_in_the_vm_run_the_binary_built_on_the_host(self):
        """The cli tests in the vm run the binary built on the host."""
        plan = check.make_plan(self.repo.root, FULL, True, ["cli"], where=check.VM)
        p = plan.run[0]
        binary = "target/debug/deps/it-0123.exe"
        with (
            mock.patch.object(check, "cli_binary", lambda root, out: binary),
            mock.patch.object(check, "vm_limit", lambda root, name: 1800),
        ):
            vm = check.SuitesVM(self.repo.root)
            with open(self.repo.root / "log.txt", "wb") as out:
                check.run_in_vm(p, self.repo.root, list(p.step.command), out, vm)
            vm.stop()
        job = json.loads(
            (check.state(self.repo.root) / "vm" / "cli.json").read_text(encoding="utf-8")
        )
        self.assertEqual(
            (job["command"], job["cwd"]),
            ([binary, "--ignored", "--skip", steps.REWRITES], "crates/driver"),
        )
        self.assertIn(binary, job["copy"])
        self.assertIn(check.CLI_COMPILER, job["copy"])

    def test_a_vm_step_keeps_no_build_cache_and_gets_its_outputs_and_first_command(self):
        """A vm step keeps no build cache and gets its outputs and first command."""
        plan = check.make_plan(self.repo.root, FULL, True, ["verification"], where=check.VM)
        p = plan.run[0]
        vm = check.SuitesVM(self.repo.root)
        with open(self.repo.root / "log.txt", "wb") as out:
            check.run_in_vm(p, self.repo.root, list(p.step.command), out, vm)
        vm.stop()
        job = json.loads(
            (check.state(self.repo.root) / "vm" / "verification.json").read_text(encoding="utf-8")
        )
        self.assertEqual(
            job["env"],
            {
                "QB64RUST_NO_BUILD_CACHE": "1",
                "QB64RUST_ALLOW_NETWORK": "1",
                "QB64RUST_ALLOW_CLIPBOARD": "1",
            },
        )
        self.assertIn("--pass-cache", job["command"])
        self.assertEqual(job["outputs"], list(p.step.outputs))
        self.assertEqual(job["first"], list(steps.V37_LIBS))
        self.assertGreaterEqual(job["limit"], check.VM_LIMIT_FLOOR)

    def test_a_narrowed_list_goes_into_the_vm_with_the_step(self):
        """A narrowed list goes into the vm with the step."""
        plan = check.make_plan(self.repo.root, FULL, True, ["slice"], where=check.VM)
        p = plan.run[0]
        p.only = ["g/p1"]
        cmd, _ = check.command_of(p, self.repo.root, False, True)
        vm = check.SuitesVM(self.repo.root)
        with open(self.repo.root / "log.txt", "wb") as out:
            check.run_in_vm(p, self.repo.root, cmd, out, vm)
        vm.stop()
        job = json.loads(
            (check.state(self.repo.root) / "vm" / "slice.json").read_text(encoding="utf-8")
        )
        self.assertIn("target/check/lists/slice.list", job["copy"])

    def test_a_whole_suite_that_brings_nothing_back_leaves_no_old_counts_or_results(self):
        """A whole suite that brings nothing back leaves no old counts or results."""
        counts = f"{steps.COUNTS}/corpus.txt"
        results = f"{steps.RESULTS}/results-corpus.json"
        for rel in (counts, results):
            self.repo.write(rel, "the last merge's\n")
        plan = self.plan_of(["corpus-whole"])
        with mock.patch.dict(os.environ, {"FAKE_VM_EXIT_SUITES": "1"}):
            self.assertEqual(check.execute(self.repo.root, plan, True), 1)
        self.assertEqual(check.read_record(self.repo.root, "corpus-whole")["where"], check.VM)
        self.assertFalse((self.repo.root / counts).exists())
        self.assertFalse((self.repo.root / results).exists())

    def test_a_quick_failure_does_not_cut_the_next_limit(self):
        """A quick failure does not cut the next limit."""
        check.write_record(
            self.repo.root, "slice", {"result": "pass", "seconds": 2000, "started": 0}
        )
        self.assertEqual(check.vm_limit(self.repo.root, "slice"), 6000)
        plan = self.plan_of(["slice"], codes={"slice": "raise SystemExit(1)"})
        self.assertEqual(check.execute(self.repo.root, plan, True), 1)
        record = check.read_record(self.repo.root, "slice")
        self.assertEqual((record["result"], record["passed_seconds"]), ("fail", 2000))
        self.assertEqual(check.vm_limit(self.repo.root, "slice"), 6000)
        # A record of before the field: its time counts only when it passed.
        check.write_record(
            self.repo.root, "slice", {"result": "fail", "seconds": 5000, "started": 0}
        )
        self.assertEqual(check.vm_limit(self.repo.root, "slice"), check.VM_LIMIT_FLOOR)

    def test_the_limit_follows_the_last_whole_pass_in_the_vm(self):
        """The limit follows the last whole pass in the vm."""

        def run(where, only=None, code="pass", seconds=None):
            plan = self.plan_of(["slice"], where=where, codes={"slice": code})
            plan.run[0].only = only
            # The step's start at 0 and every later reading at `seconds`, so that its time is that.
            clock = itertools.chain([0.0], itertools.repeat(float(seconds or 0)))
            with mock.patch.object(check.time, "time", lambda: next(clock)):
                check.run_step(
                    plan.run[0], self.repo.root, True, True, check.SuitesVM(self.repo.root)
                )
            return check.read_record(self.repo.root, "slice")

        # A whole pass records its own time, in the VM also as the VM's.
        r = run(check.VM, seconds=2000)
        self.assertEqual((r["passed_seconds"], r["vm_passed_seconds"]), (2000, 2000))
        # A pass on the host, quicker with its build cache, does not set the VM's limit.
        r = run(check.HOST, seconds=100)
        self.assertEqual((r["passed_seconds"], r["vm_passed_seconds"]), (100, 2000))
        self.assertEqual(check.vm_limit(self.repo.root, "slice"), 6000)
        # A narrowed pass and a failure keep the earlier times.
        for r in (
            run(check.VM, only=["g/p1"], seconds=5),
            run(check.VM, code="raise SystemExit(1)", seconds=2),
        ):
            self.assertEqual((r["passed_seconds"], r["vm_passed_seconds"]), (100, 2000))
        # Never passed in the VM: the last whole pass anywhere.
        check.write_record(
            self.repo.root, "slice", {"result": "pass", "seconds": 1500, "passed_seconds": 1500}
        )
        self.assertEqual(check.vm_limit(self.repo.root, "slice"), 4500)

    def test_a_hung_step_ps1_is_stopped_and_fails_the_step(self):
        """A hung step ps1 is stopped and fails the step."""
        plan = self.plan_of(["slice"])
        with (
            mock.patch.dict(os.environ, {"FAKE_VM_HANG": "30"}),
            mock.patch.object(check, "vm_limit", lambda root, name: 0),
            mock.patch.object(check, "VM_STEP_SLACK", 2),
        ):
            self.assertEqual(check.execute(self.repo.root, plan, True), 1)
        record = check.read_record(self.repo.root, "slice")
        self.assertIn("hung", record["note"])
        self.assertEqual(self.log()[-1], "suites -Stop")

    def test_the_vm_fingerprint_takes_only_the_winvm_files_of_a_step(self):
        """The vm fingerprint takes only the winvm files of a step."""

        def fingerprint():
            return {
                p.step.name: p.inputs.fingerprint
                for p in check.make_plan(
                    self.repo.root, FULL, True, ["build", "slice"], where=check.VM
                ).run
            }["slice"]

        others = ("README.md", "create.ps1", "run.ps1", "test_outputs.py")
        for rel in ("step.ps1",) + others:
            self.repo.write(f"tools/winvm/{rel}", "1\n")
        before = fingerprint()
        for rel in others:
            self.repo.write(f"tools/winvm/{rel}", "2\n")
        self.assertEqual(fingerprint(), before)
        self.repo.write("tools/winvm/step.ps1", "2\n")
        self.assertNotEqual(fingerprint(), before)


class GitBash(unittest.TestCase):
    """Tests of git bash."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        check.bash.cache_clear()
        self.addCleanup(check.bash.cache_clear)

    def found(self, files: list[str]) -> str | None:
        """What bash() finds in a fake Git folder that holds `files`."""
        with tempfile.TemporaryDirectory() as tmp:
            top = Path(tmp)
            for rel in files:
                (top / rel).parent.mkdir(parents=True, exist_ok=True)
                (top / rel).write_bytes(b"")
            exec_path = top / "mingw64" / "libexec" / "git-core"
            git = subprocess.CompletedProcess([], 0, stdout=f"{exec_path}\n")
            with (
                mock.patch.object(check.os, "name", "nt"),
                mock.patch.object(check.subprocess, "run", return_value=git),
            ):
                got = check.bash()
            return None if got is None else Path(got).relative_to(top).as_posix()

    def test_the_launcher_comes_first(self):
        # bin/bash.exe puts Git's usr/bin on the PATH. usr/bin/bash.exe started from PowerShell finds no
        # `basename` or `tr`, and tools/linux/copy.sh fails.
        """The launcher comes first."""
        self.assertEqual(self.found(["bin/bash.exe", "usr/bin/bash.exe"]), "bin/bash.exe")

    def test_usr_bin_when_there_is_no_launcher(self):
        """Usr bin when there is no launcher."""
        self.assertEqual(self.found(["usr/bin/bash.exe"]), "usr/bin/bash.exe")

    def test_none_when_git_has_no_bash(self):
        """None when git has no bash."""
        self.assertIsNone(self.found([]))


class Background(unittest.TestCase):
    """Tests of background."""

    @unittest.skipUnless(os.name == "nt", "the console flags are Windows'")
    def test_the_background_run_has_a_hidden_console(self):
        # With no console (DETACHED_PROCESS), each console program a step starts opened a window of its own.
        """The background run has a hidden console."""
        with (
            tempfile.TemporaryDirectory() as tmp,
            mock.patch.object(check.subprocess, "Popen") as popen,
        ):
            popen.return_value.pid = 4242
            with contextlib.redirect_stdout(io.StringIO()):
                check.to_background(Path(tmp), ["quick"])
            # Close the log the call opened, so that the folder can be removed.
            popen.call_args.kwargs["stdout"].close()
            # The run in the background holds the lock.
            self.assertEqual(
                json.loads(check.lock_path(Path(tmp)).read_text(encoding="utf-8"))["pid"], 4242
            )
        flags = popen.call_args.kwargs["creationflags"]
        self.assertTrue(flags & subprocess.CREATE_NO_WINDOW)
        self.assertFalse(flags & subprocess.DETACHED_PROCESS)
        self.assertEqual(popen.call_args.args[0][-2:], ["quick", "--wait"])
        self.assertEqual(popen.call_args.kwargs["env"][check.HANDED_LOCK], "1")


class Targets(unittest.TestCase):
    """Tests of targets."""

    def test_a_program_by_name(self):
        """A program by name."""
        repo = FakeRepo()
        try:
            self.assertEqual(check.find_program(repo.root, "v1"), ("verification", ["v1"]))
            self.assertEqual(check.find_program(repo.root, "p1"), ("corpus", ["--list", "g/p1"]))
            self.assertEqual(check.find_program(repo.root, "u1"), ("compile", ["--list", "c/u1"]))
            self.assertIsNone(check.find_program(repo.root, "nothing"))
        finally:
            repo.close()

    def test_a_program_runs_after_what_its_suites_step_needs(self):
        # A verification program links the v37 libraries, which a fresh worktree does not have.
        """A program runs after what its suites step needs."""
        self.assertEqual(
            check.program_needs(list(steps.runner("verification", "v1"))), ["build", "v37-libs"]
        )
        self.assertEqual(
            check.program_needs(list(steps.runner("corpus", "--list", "g/p1"))), ["build"]
        )

    def test_without_nextest_the_tests_run_under_cargo_test_and_it_says_so(self):
        """Without nextest the tests run under cargo test and it says so."""
        repo = FakeRepo()
        try:
            plan = check.make_plan(repo.root, QUICK)
            p = next(p for p in plan.run if p.step.name == "nextest")
            cmd, note = check.command_of(p, repo.root, False, nextest=False)
            self.assertEqual(cmd, list(steps.FALLBACK["nextest"]))
            self.assertIn(check.INSTALL["nextest"], note)
            self.assertEqual(
                check.command_of(p, repo.root, False, nextest=True)[0], list(p.step.command)
            )
        finally:
            repo.close()

    def test_a_crate_folder_runs_that_crate(self):
        """A crate folder runs that crate."""
        repo = FakeRepo()
        try:
            cmd, _ = check.target_command(repo.root, "crates/sema", False)
            self.assertIn("qb64rust-sema", cmd)
            self.assertIn(
                "not a crate folder", check.target_command(repo.root, "crates/none", False)
            )
        finally:
            repo.close()

    def test_folders_and_lists_name_steps(self):
        """Folders and lists name steps."""
        self.assertEqual(check.step_of_target("tests/corpus/slice.list"), "slice")
        self.assertEqual(check.step_of_target("verification"), "verification")
        self.assertEqual(check.step_of_target("tests\\upstream\\"), "upstream")
        self.assertEqual(check.step_of_target("clippy"), "clippy")
        self.assertIsNone(check.step_of_target("crates/sema"))


@contextlib.contextmanager
def running(exe: Path):
    """`exe`, a copy of the compiler, running as `qb64rust lsp`, which waits for its input: Windows then holds the
    file as for any running program (it renames it, but neither writes nor deletes it)."""
    child = subprocess.Popen(
        [str(exe), "lsp"],
        stdin=subprocess.PIPE,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    try:
        deadline = time.time() + 10
        while not check.in_use(exe) and time.time() < deadline and child.poll() is None:
            time.sleep(0.05)
        yield child
    finally:
        child.kill()
        child.wait()
        child.stdin.close()


RELEASE = REPO / steps.EXE


def released(exe: Path, seconds: float = 10) -> bool:
    """Whether `exe` is free within `seconds`: a new executable is held for a moment after it is written, by the
    virus scan it seems (the copy failed the test at once in 2 runs of 8, 2026-11-29)."""
    deadline = time.time() + seconds
    while check.in_use(exe):
        if time.time() > deadline:
            return False
        time.sleep(0.05)
    return True


@unittest.skipUnless(os.name == "nt", "only Windows keeps a running executable from being replaced")
@unittest.skipUnless(
    RELEASE.is_file(), "needs the release build, run as a program that holds its file"
)
class RunningBuilds(unittest.TestCase):
    """An executable of target/debug or target/release held by a running program is moved aside before cargo runs."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        self.root = Path(tempfile.mkdtemp())
        debug = self.root / "target" / "debug"
        debug.mkdir(parents=True)
        self.exe = debug / "qb64rust.exe"
        shutil.copyfile(RELEASE, self.exe)

    def tearDown(self):
        """Remove what setUp made."""
        shutil.rmtree(self.root, ignore_errors=True)

    def test_a_free_executable_stays(self):
        """A free executable stays."""
        self.assertEqual(check.free_running_builds(self.root), [])
        self.assertTrue(self.exe.is_file())

    def test_a_running_executable_is_moved_aside_and_a_new_one_can_be_written(self):
        """A running executable is moved aside and a new one can be written."""
        with running(self.exe):
            self.assertTrue(check.in_use(self.exe))
            moved = check.free_running_builds(self.root)
            self.assertEqual(len(moved), 1)
            self.assertTrue(moved[0].startswith("target/debug/qb64rust.exe.in-use-"), moved)
            # A copy that nothing holds stands in its place, the same bytes and time, for a command that builds
            # nothing (`cargo clippy`) and for the programs started from the path next.
            self.assertTrue(released(self.exe))
            self.assertEqual(self.exe.read_bytes(), RELEASE.read_bytes())
            self.assertEqual(self.exe.stat().st_mtime_ns, (self.root / moved[0]).stat().st_mtime_ns)
            self.exe.write_bytes(b"new build")
            # Still running: the next run leaves it.
            check.free_running_builds(self.root)
            self.assertTrue((self.root / moved[0]).exists())
        # Its program ended: the next run deletes it.
        check.free_running_builds(self.root)
        self.assertFalse((self.root / moved[0]).exists())
        self.assertEqual(self.exe.read_bytes(), b"new build")

    def test_only_a_cargo_command_frees_and_the_log_names_the_file(self):
        """Only a cargo command frees and the log names the file."""
        log = io.BytesIO()
        with running(self.exe):
            check.free_running_builds_for(["python", "x.py"], self.root, log)
            self.assertTrue(check.in_use(self.exe))
            self.assertEqual(log.getvalue(), b"")
            check.free_running_builds_for(["cargo", "test"], self.root, log)
            self.assertTrue(released(self.exe))
        self.assertIn(b"moved it aside to target/debug/qb64rust.exe.in-use-", log.getvalue())


class Tidy(unittest.TestCase):
    """The daily clean-up after a run (tools/clean/clean.py --auto)."""

    def test_leaves_other_trees_alone_and_keeps_the_result(self):
        """Leaves other trees alone and keeps the result."""
        with (
            tempfile.TemporaryDirectory() as tmp,
            mock.patch.object(check.subprocess, "run") as run,
        ):
            self.assertEqual(check.tidy(Path(tmp), 1), 1)
            run.assert_not_called()

    def test_runs_clean_in_its_own_tree(self):
        """Runs clean in its own tree."""
        with mock.patch.object(check.subprocess, "run") as run:
            self.assertEqual(check.tidy(check.ROOT, 0), 0)
        cmd = run.call_args.args[0]
        self.assertEqual(cmd[1:], [str(check.ROOT / "tools" / "clean" / "clean.py"), "--auto"])

    def test_a_failed_clean_up_keeps_the_result(self):
        """A failed clean up keeps the result."""
        with (
            mock.patch.object(check.subprocess, "run", side_effect=OSError("no python")),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(check.tidy(check.ROOT, 3), 3)


if __name__ == "__main__":
    os.environ.pop("QB64RUST_TOOLCHAIN_ROOT", None)
    unittest.main()

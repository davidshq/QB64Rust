# Tasks

Standing rules: AGENTS.md. Starts after release 0.8.0, on a branch of its own from `main`. The large run is task
5.1 alone; groups 1 to 4 are checked with the tools' unit tests and a few named programs.

## 1. Steps that a change cannot reach

- [x] 1.1 Add `after` to `Step` and use it in `with_needs`, `order` and `execute`, not in `inputs_of` (design D7).
  Move `linux-sync` to it in the five Linux steps. Verify: new tests in `test_check.py` hold that such a step runs
  after its need, is skipped when the need fails, and keeps its fingerprint when only the need's changed.
- [x] 1.2 Give `linux-tier1` the inputs of `lists`, and `linux-sync` `docs/divergences/DIVERGENCES-QB64PE.md`.
  Verify: `test_the_sync_takes_every_input_of_the_linux_steps` passes, and fails with that file taken out of the
  sync's inputs.
- [x] 1.3 Take the snapshots back from `cli` and `format-rewrites` (design D8). Verify: the test of the `source:`
  lines passes on the 681 snapshots, and fails on one that names `cli.rs` or has no such line.
- [x] 1.4 Add a test of `make_plan` with the change set of the 0.7.0 rerun: the snapshot, `strings_in_if_errors.bas`
  and `known.linux.list`. Verify: `linux-verification` is re-judged, `cli`, `format-rewrites`, `linux-corpus` and
  `linux-upstream` stand, and a failed step with nothing changed still runs.
- [x] 1.5 Update "What stands" in `tools\check\README.md`, and remove the item from `TODO.md`. Verify:
  `just check tools-check` passes.

## 2. The runner's pass cache

- [x] 2.1 Add `remember` and `serve`, and use them in the corpus, compile and verification suites in place of the
  `touch` and the lookup (design D2). Allow `--coverage` with `--pass-cache`, with its part of the key. Verify:
  tests in `test_run_legacy_tests.py` hold that a second run gives the same records, that a pass without
  coverage is not served to a coverage run, and that an ordinary key is the one it was.
- [x] 2.2 Add `--pass-cache-refresh` (design D3). Verify: tests hold that it serves nothing, remembers passes, and
  removes the pass of a program that fails.
- [x] 2.3 Accept a cached run in `check_list` and in `counts.py`, with the count of programs not run (design D4).
  Verify: their tests, with a served pass, a failure and a run of another compiler build.
- [x] 2.4 Stamp the system's toolchain by its versions (design D6). Verify: a test with two `g++` versions gives two
  stamps; the Windows stamp is unchanged.
- [x] 2.5 Update `tools\legacy_tests\README.md` (`--pass-cache`, `--coverage`, `--check-list`) and the option's help
  text. Verify: run five slice programs twice on the host with `--coverage` and `--pass-cache`, and compare the two
  counts files.

## 3. The merge

- [x] 3.1 Replace `usual` with `exact`, pass `a.force` to `execute`, and add `--pass-cache-refresh` in `command_of`
  (designs D1 and D3). Verify: tests hold that a merge's commands keep `--pass-cache`, that `--force` refreshes, and
  that the sync's form is as before in its three cases.
- [x] 3.2 Give `whole` and `linux_whole` the pass cache, and the four Linux steps their `forced` form. Verify: a test
  holds that no forced command of any step serves from the cache, bash lines included.
- [x] 3.3 Record `uncached` and print the line in `check merge` and `status` (design D5). Verify: tests with no date,
  a date 34 days old, a date 3 days old, and a cached pass that leaves the date alone.

- [x] 3.4 Add `retry_failed` to `Step`, set it to 3 for `cli`, and run the failed tests once more in
  `run_step` (design D9). Verify: tests in `test_check.py` with recorded logs hold that one failed test runs
  again with `--ignored --exact`, that the step passes when it passes and names it, that a test that fails
  twice fails the step, and that a log with four failures or with no `failures:` list runs nothing again.
  Then on the host, `just check cli` with one test made to fail once (a scratch edit, not kept).

## 4. The rules

- [x] 4.1 Update `tools\check\README.md`, `docs\rules\testing.md` rule 6 and the skill `release` section 6: what a
  merge runs, when the uncached run is due, and that Claude proposes it for after the release. Keep section
  4.3 of the skill (the review before the merge). `tools\check\README.md` also says that a failed test of
  `cli` runs once more (design D9). Verify: a search for
  "without the pass cache" and "without it" finds no line that says the old rule.
- [x] 4.2 Add the `DECISIONS.md` row: merges use the pass cache, which replaces the part of the 2026-12-09 row that
  says they do not. Verify: the row names this change.

## 5. The run

- [ ] 5.1 At the next merge into `main`, run its `just merge` as `just merge --force` in the worktree: about 3 h
  10 min by the run of 2026-12-16, no more than a plain first merge, whose whole suites in the VM have no cache yet.
  It fills the cache and sets the first uncached date. Verify: it passes, or each failure is explained, and
  `just status` names the date.
- [ ] 5.2 At the merge after that, the first that uses the cache, read the times of `verification-whole` and
  `linux-verification` from its records; no run of its own. Verify: the programs not run are all but the
  `.external` and rejected ones, and the two times are written into `design.md` in place of the estimate.
- [ ] 5.3 Update "Next" in `STATUS.md`. Verify: `openspec validate merge-pass-cache --strict` passes.

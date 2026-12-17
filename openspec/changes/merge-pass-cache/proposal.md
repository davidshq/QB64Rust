# Proposal

## Why

`just merge` took 3 h 10 min on 2026-12-16. Its whole suites, on Windows and Linux, and its program lists took
103 minutes of that. They build and run every program again, also the programs whose C++, libqb objects and
expected files are what they were at the last merge. A second run after a fix repeats nearly all of it, because
any change under `crates\` reaches every suite. Large runs should be rare (user, 2026-12-16).

## What Changes

- **`just merge` uses the pass cache.** Every program is still translated. It is built and run only when
  something its result rests on changed. Programs with an `.external` sidecar run every time, as now.
- **The coverage records stay whole.** The cache keeps each program's coverage record with its pass, so a
  program that is not run still adds its record. The built-ins' check and `--builtins` read the same records as
  today.
- **An uncached run, on its own schedule.** `just merge --force` runs every program, replaces what the cache
  holds, and forgets the pass of a program that fails. `check` names the date of the last one, and says when it
  is more than 30 days old. It refuses nothing.
- **`--force` reaches the Linux steps.** Today `just full --force` still serves the Linux slice from its cache.
- **A compiler upgrade in WSL runs the Linux programs again.** Today the Linux pass key does not change with it.
- **A failed test of `cli` runs once more** (user, 2026-12-16). Up to three failed tests run again; the step
  passes if they pass, and the report names them. `cli` failed in five runs on tests that time or drive the
  debugger, and each passed alone.
- **`check` stops running steps that a change cannot reach** (`TODO.md`, user, 2026-12-13):
  - a snapshot (`.snap`) no longer runs `cli` and `format-rewrites`, which read none;
  - the Linux steps run after the sync, but only when a file they read changed.

This replaces the rule that a merge runs without the pass cache. The rule was confirmed on 2026-12-09, when the
user accepted a review's recommendations.

Not in this change: the standard library's own folder and test step, and the steps that have no pass cache
(`community` 34 min, `format-rewrites` 12 min, `cli` 8 min on 2026-12-16).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `testing/check-workflow`: the merge uses the pass cache; the uncached run and its date; what `--force` does;
  a need that only orders steps; the snapshots.
- `testing/golden-corpus`: the runner's pass cache keeps coverage records and can be refreshed; a pass list may
  be judged from a run that used the cache; the toolchain part of the key on Linux.

## Impact

- `tools\check\steps.py`, `tools\check\check.py`, `tools\check\test_check.py`.
- `tools\legacy_tests\run_legacy_tests.py`, `tools\legacy_tests\counts.py` and their tests.
- `tools\check\README.md`, `tools\legacy_tests\README.md`, `docs\rules\testing.md`, the skill `release`.
- No change to the compiler, libqb or any built program.
- The first merge after this change fills the cache, so it takes as long as today's.
- Built after release 0.8.0, on a branch of its own.

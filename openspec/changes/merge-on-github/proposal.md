# Proposal

## Why

`just merge` takes the development machine for about 3 hours 10 minutes (uncached, 2026-12-16). While it runs, the
suites VM and WSL share the host's 8 cores, so only small runs are allowed beside it and no `just quick`. The user
wants to keep developing during a merge (user, 2026-12-20: "run just merge but not on this computer").

The repository is public, so GitHub's standard hosted runners cost nothing for it. A runner is a machine that is
thrown away after the job, so the reasons for the two Hyper-V VMs (nothing on the user's screen, nothing left
behind, no firewall question to the user) do not apply there (user, 2026-12-20).

## What Changes

- A workflow, started by hand, runs the steps of `check merge` on GitHub's runners at a commit of a pushed
  branch: the Windows steps on a Windows runner, the Linux steps on an Ubuntu runner in place of WSL.
- `check` gets a third place for a step, GitHub's runner, beside the host and the suites VM. A pass there is
  recorded as such and stands only for a later run there.
- On the runner, the steps that go to the suites VM locally run on the runner itself, with network programs
  allowed. The sandbox family runs on the runner's own desktop, if the trial shows the runner has one.
- The workflow provides what the steps read from outside the repository: the QB64pe clone and `qb64pe.exe` at
  the reference commit, the pinned C++ toolchain, the Emscripten SDK, the community repositories and Mesa's
  software OpenGL.
- The files the merge writes into the tree (the known lists, the old wording table, the count blocks) come back
  as a patch in the run's artifact, with the logs, the step records and the coverage records of the whole
  suites. A script on the development machine fetches the artifact and applies the patch to the working tree.
- The pass cache and the build cache are kept between runs with GitHub's cache.
- The skill `release` asks whether the merge runs on GitHub or locally, and takes GitHub when no answer comes
  within 60 seconds. `just merge` on the development machine stays as it is.
- The first task is a trial: one whole suite in one job, to measure what the design does not know yet (see
  `design.md`, "Open Questions").

## Capabilities

### New Capabilities
- `testing/github-merge`: the merge's steps run on GitHub's hosted runners: what runs where, what the workflow
  provides, what comes back to the development machine, and what a pass there stands for.

### Modified Capabilities

None. `testing/check-workflow` already says that `check full` and `check merge` leave the suites VM in a CI run.

## Impact

- New: `.github\workflows\merge.yml`, a script under `tools\check\` that fetches a run's artifact.
- Changed: `tools\check\check.py` and `steps.py` (the place, the Linux steps without WSL), `tools\sandbox\run.py`
  (a run on the machine's own desktop), `tools\check\README.md`, `.claude\skills\release\SKILL.md`,
  `docs\rules\testing.md`, `docs\LAYOUT.md`, `docs\DECISIONS.md`.
- Outside the repository: runs on GitHub Actions under the user's account, and its cache storage.
- A merge can then be started only from a pushed branch.

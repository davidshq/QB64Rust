# Design

## Context

`check merge` plans 52 steps (`python tools/check/check.py merge --plan`, 2026-12-20). Locally they run in three
places: the host, the Hyper-V VM `qb64rust-suites` (the steps that build and run programs), and WSL (the Linux
steps, in a copy of the tree that `linux-sync` keeps). The sandbox family runs in a second VM, `qb64rust-desktop`.
An uncached merge took about 3 h 10 min on 2026-12-16.

What the VMs are for (`tools\winvm\README.md`): a run puts nothing on the user's screen, never changes the host's
display scale, leaves nothing behind, and passes on a clean Windows. Network programs run only in the VM because
on the host Windows Defender Firewall asks the user a question. On a hosted runner there is no user and the
machine is thrown away, so only "a clean Windows" is lost (see Risks).

What `check` already does for a CI run: `vm_refusal` in `tools\check\check.py` answers "a CI run" when `CI` or
`GITHUB_ACTIONS` is set, so the VM steps go to the host.

What `rust.yml` already has: a `tier2` job that fetches the QB64pe clone and `qb64pe.exe` at the reference commit
and keeps them with `actions/cache`, and a `linux` job with the package list and `xvfb-run`.

Facts about GitHub, each from its documentation on 2026-12-20:

- Standard hosted runners are free and unlimited for a public repository
  (docs.github.com, "GitHub Actions billing").
- A job may run 6 hours; 20 jobs may run at once on the Free plan (docs.github.com, "Actions limits").
- Nested virtualization on hosted runners is not supported (docs.github.com, "GitHub-hosted runners reference").
- A cache entry not read for 7 days is removed; the repository's caches may total 10 GB by default; a public
  repository may raise the 7 days to 90 in its settings (docs.github.com, "Dependency caching reference").
- A workflow started by hand must be in the default branch; `gh workflow run --ref <branch>` then runs the
  branch's version of the file (docs.github.com, "Manually running a workflow"; cli.github.com, `gh workflow run`).

GitHub's documentation does not say whether a Windows runner has a desktop or an OpenGL a window can use. The trial
measured it (run 50704807232, `windows-latest`, 2026-12-21):

- Windows Server 2025 Datacenter, 4 cores, 16 GB. The job runs in session 2, user-interactive, with Explorer
  running: an interactive desktop. The display is "Microsoft Hyper-V Video", and `Set-DisplayResolution` set it to
  1920 × 1080. The printer "Microsoft Print to PDF" is installed.
- With Mesa's software OpenGL linked beside each program, as in the suites VM, `check corpus-whole` passed: 527
  programs, 520 passed, 0 failed, and 7 known failures (D-011, D-052), the same as in every run. All 94 `screen/`
  programs passed, and so did the network program `s141_tcp_loopback`. No program timed out.
- It took 468 s with no pass cache, after a build of 125 s. In the suites VM the same step took 600 to 2,080 s in
  the last four merges, with the pass cache.
- Without Mesa, on 2026-10-16, every windowed program of the slice list timed out (run 38923356942): the runner's
  own OpenGL cannot make a QB64 window, as in the VM.

An earlier ruling this change meets: "CI is not a gate" (user, 2026-10-12, `DECISIONS.md`). That row is about
runs on each push. This workflow starts only by hand, at a merge, and replaces a local run the rules already ask
for. It gets a `DECISIONS.md` row of its own (user, 2026-12-20).

## Goals / Non-Goals

**Goals:**

- A merge into `main` can be checked without a run on the development machine.
- The run on GitHub runs the same steps, with the same commands, as `check merge` plans locally.
- What the merge writes into the tree reaches the working tree, for the user to stage.

**Non-Goals:**

- No run on a push or a pull request.
- `just quick` and `just full` stay local. So does `just merge`, unchanged.
- No self-hosted runner. GitHub's documentation says they "should almost never be used for public repositories".
- The clean-machine check of a release (skill `release`, section 5.3) is not moved.
- The suites are not split into shards across jobs, unless the trial shows one job cannot hold them (D2).

## Decisions

### D1. The steps stay in `check`; the workflow only calls it

The workflow's jobs call `python tools/check/check.py merge --part <name> --wait`. Without `--wait`, `check`
starts the run in the background and returns, so the job ends at once (the first trial run, 2026-12-21). The step list, the order, the
fingerprints and the pass cache stay in `tools\check\steps.py` and `check.py`. The alternative, the steps written
out again in YAML as `rust.yml`'s `tier2` does, would be a second list to keep equal to the first.

Code: `tools\check\check.py`, `main` (the `--part` argument and the plan's filter).

### D2. Three jobs: the writers, then Windows and Linux side by side

`check merge` runs its writers first (`update-lists`, `wording`: `first=True` in `steps.py`), since they write
files the other steps read. Locally `linux-sync` then copies the tree to WSL. On GitHub the Linux runner has its
own checkout, so the writers' files must reach it:

1. `writers` (Windows): the writers, then `git diff` as the artifact `writers.patch`.
2. `windows` (Windows) and `linux` (Ubuntu), both after `writers`: each applies `writers.patch`, then runs its
   part. `windows` runs every step but the writers and the Linux steps. `linux` runs `linux-tier1`,
   `linux-corpus`, `linux-upstream` and `linux-verification`. `linux-sync` runs nowhere.

`windows` builds the compiler a second time; `Swatinem/rust-cache` holds the build, as in `rust.yml`.

The trial ran `corpus-whole` faster than the suites VM. The last four local merges took 2.9 to 3.5 hours with the
Linux steps and the sandbox in them, so `windows` should end well inside its 6 hours. If a run shows otherwise, the
three whole suites become jobs of their own, and the steps that read their results (`*-list`, `builtins`,
`counts`) a job after them. That is a change to `--part` only.

Code: `.github\workflows\merge.yml`; `check.py`, `main`.

### D3. A third place, `github`

A step's place is part of its result (spec `testing/check-workflow`, "The place is part of a result"). A step run
on a runner is recorded with the place `github`, set when `GITHUB_ACTIONS` is set. So a pass there never stands
for the host or the VM, nor the other way.

On a Windows runner with that place, the steps marked `vm=True` run on the runner with
`QB64RUST_ALLOW_NETWORK=1`, as in the VM. On the Ubuntu runner the Linux steps run their command directly: the
`wsl --cd … run.sh` prefix (`IN_COPY` in `steps.py`) is left off, and window programs run under `xvfb-run`.

Code: `check.py`, `vm_refusal` and where a step's place is chosen and recorded; `steps.py`, `linux_whole` and
`IN_COPY`.

### D4. The sandbox family on the runner's own desktop

`tools\sandbox\run.py` gets `--where here`: the programs run on the desktop of the machine it is started on. It
refuses unless `GITHUB_ACTIONS` is set, so that it can never run on the user's desktop. The runner has the
interactive desktop the family needs, and the printer its two print programs use, "Microsoft Print to PDF"
(`tools\sandbox\README.md`, "The printer"). The job's account is an administrator, which `inside.ps1 -Grant` needs.

If a program of the family fails there in a way the VM does not, the family stays local: `check sandbox` in the
desktop VM, 298 s on 2026-12-02, with nothing on the screen. The release skill then names it as the one local step
of a merge.

Code: `tools\sandbox\run.py`.

### D5. What the workflow fetches

| Input | From | Kept between runs |
|---|---|---|
| The QB64pe clone and `qb64pe.exe` at `16f629784e` | as `rust.yml`'s `tier2` job | `actions/cache`, the same key |
| The C++ toolchain | `qb64rust toolchain install`, the pinned release with its SHA-256 | `actions/cache` |
| The Emscripten SDK | the release in `tools\winvm\pins.psd1`, installed with `emsdk` | `actions/cache` |
| The community repositories | cloned at the commits of `heads.txt` | no |
| Mesa's software OpenGL | the URL and SHA-256 in `tools\winvm\create.ps1`, its two DLLs put where the VM has them | `actions/cache` |

Mesa's version and SHA-256 move from `create.ps1` to `pins.psd1`, so that the VM and the workflow read one pin.

Code: `.github\workflows\merge.yml`; `tools\winvm\pins.psd1`, `create.ps1`.

### D6. The caches

`target\build-cache` and `target\pass-cache-2` (`CACHES` in `steps.py`) and the step records of `target\check`
are saved with `actions/cache` at the end of each job, also a failed one, under a key with the run's number, and
restored by the newest key. The Linux job has its own.

Merges are often more than 7 days apart, so the repository's cache retention is raised to 90 days in its settings
(done with `gh api` on 2026-12-20, with the user's yes). A run that restores nothing is an uncached run, which
`check` already handles and dates. After `corpus-whole` alone the build cache held 827 MB and the pass cache less
than 1 MB, so the three suites should fit in GitHub's 10 GB. If the caches exceed 10 GB, the build cache is
dropped first: the pass cache is what saves the time.

Code: `.github\workflows\merge.yml`.

### D7. What comes back, and how

Each job uploads an artifact: the steps' logs, `target\check\*.json`, and for `windows` also
`target\coverage\merge` and `merge.patch`, the `git diff` of the tracked files at the end (the writers' changes
and the count blocks).

`tools\check\fetch_merge.py <run>` on the development machine:

1. downloads the artifacts with `gh run download`;
2. refuses when the run's commit is not the checkout's head;
3. scans `merge.patch` for the runner's paths, host name and account name, and refuses when it finds one (human
   rule 2);
4. applies it with a plain `git apply`, which stages nothing;
5. copies the records to `target\check\github\` and the coverage records to `target\coverage\merge`, where
   `check quick`'s libqb narrowing reads them.

`just status` then says, from those records, that the merge of that commit passed on GitHub and when.

Code: `tools\check\fetch_merge.py`, with unit tests in `tools\check\`; `check.py`, the status report.

### D8. Started by hand, by Claude, at a merge

`gh workflow run merge.yml --ref <branch> [-f force=true]`, then `gh run watch`. `docs\rules\testing.md` says
that a merge on GitHub lifts the limit on host runs beside it.

**The skill `release` asks where the merge runs, and takes GitHub after 60 seconds** (user, 2026-12-20). In
section 6, before the run, Claude asks in a plain message: "Run the merge on GitHub or locally? I start it on
GitHub in 60 seconds unless you say otherwise", with how long each takes. It then waits 60 seconds with one timed
command and, if no answer came, starts the workflow. An answer of "locally" starts `just merge` in a worktree as
today. The question is a message, not the `AskUserQuestion` tool, which waits without a limit. When GitHub cannot
be used (the branch is not pushed, `gh` fails), Claude never starts the local
run by itself. It reports what failed and asks whether to continue locally or to stop, and waits for the answer
without a time limit (user, 2026-12-20). The same holds when the run on GitHub could not start or broke off for
a reason that is GitHub's, not a failed step.

`gh workflow run` starts only a workflow whose file is on `main`. Until `merge.yml` is there, `rust.yml`, which
is, calls it: `gh workflow run rust.yml --ref <branch> -f merge=true [-f merge_force=true]` runs the branch's
`rust.yml`, whose job `merge` calls `./.github/workflows/merge.yml` (`on: workflow_call`), read at the same
commit as the caller (docs.github.com, "Reuse workflows"). Its other jobs are then skipped. So this change's own
merge already runs on GitHub, as `--force`, which `STATUS.md` planned for it (user, 2026-12-20: "I want it to
happen now"). Once `merge.yml` is on `main`, the call in `rust.yml` may stay or go.

## Risks / Trade-offs

- **A runner is not a clean Windows.** Its image holds compilers and SDKs, so a program could pass because of
  what the runner has. → The workflow puts only the pinned toolchain on `PATH` for the build steps. The release's
  clean-machine check stays.
- **A slower machine may miss the programs' timeouts.** → No program timed out in the trial's `corpus-whole`, and
  the runner was faster than the VM. If programs time out in the other suites, the runner's timeouts get a factor
  under the place `github`, as a setting in one place.
- **Software OpenGL on the runner may differ from the VM's.** → The same Mesa version from the same pin.
- **A result on GitHub's Windows Server image differs from one on Windows 11.** → Recorded as its own place. A
  failure seen only there is looked at as any failure; no known list for GitHub is added before one is needed.
- **The branch must be pushed, and logs are public.** → The logs hold only the runner's paths. Nothing private is
  in the tree (human rule 2).
- **GitHub is down or changes its limits.** → `just merge` stays.

## The panel's view

- **Pragmatic engineer:** build it. Keep `just merge` so nothing depends on GitHub.
- **Test engineer:** the place `github` is right; a pass there must not hide a failure in the VM. Run a local
  `just merge --force` when the 30-day rule asks for an uncached run, so the two places are compared now and then.
- **QB64 engineer:** the window programs under Mesa on the runner are the unknown. The trial should be the
  corpus suite, which has the most of them.
- **Rust engineer:** `--part` as a filter of the plan keeps `check` the one list of steps.
- **Compiler engineer:** no view beyond these.
- **Security (added, since a public workflow runs code):** started by hand only, `permissions: contents: read`,
  no secret used, every download pinned by SHA-256.

## Open Questions

The trial's five questions are answered in "Context". One question is the user's: should the uncached run that is due every 30 days also move to GitHub, or stay local
as the comparison the test engineer asks for? The panel recommends local.

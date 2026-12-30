# check: the one entry point for testing

Spec `testing/check-workflow`; the OpenSpec change `testing-reset` (its `design.md` has the measurements). Run it
through `just` (the `justfile` at the top of the repository) or as `python tools/check/check.py`:

| Command | Runs |
|---|---|
| `just quick` | the quick layer: `fmt`, `build` (release), `clippy`, `clippy-linux` (the same lints for the Linux target, checked from Windows with no linking), `nextest` (the workspace's Rust tests), `lists` (`inputs.rs`: the lists and recordings), `doc`, `tools` (the Python tools' tests, `tool_tests.py`, all but `tools\check`'s), `tools-check` (`tools\check`'s own tests, about 80 s, run when `tools\check` or a folder its tests read changes), `libqb-unit` (libqb's C++ unit tests in `tests\libqb\`, built and run by `tools\libqb\unit_tests.py`), `libqb-flags-out` (that `libqb.cpp`, one object for every program, preprocesses to the same text with every program flag and with none: `tools\libqb\same.py --flags-out`, a few seconds), `libqb-uninitialized` (that libqb's own sources compile without clang's warnings for a variable read before it is set: `tools\libqb\uninitialized.py`, about 12 seconds), `ruff` (ruff's lint and format check of the repository's Python, at the version pinned in `steps.py`, run through `uvx`), `repo-check` (no local path and no stray control byte in any file git tracks or would track, new files included: `tools\repo_check\check_repo.py --untracked`, 15 to 30 s, run after nearly every change), `reference` (the language reference's pages against their sources, `tools\reference\README.md`), `citations` (the line numbers the pages cite, against the cited files' changes since `HEAD`: `tools\reference\shift_citations.py --check`, a few seconds), `v37-libs` (the libraries of the `v37` verification programs, `verification\v37_lib\build_libs.py`, git-ignored; `verification` needs it, so a fresh worktree builds them), `slice` (the slice list); and the upstream and verification lists narrowed to the programs a change reaches, when it reaches only programs |
| `just full` | every step: the quick layer and the upstream and verification lists, the call-site check, QB64pe itself built by qb64rust (`self-build`, `tools\self_build\README.md`), the CLI tests that build (`--ignored`), the C++ of the formatter's rewrites, qbasic, addprefix, the format runs, the differential list, the language reference's examples, the slice without folding, the coverage check, the Linux family in WSL (with libqb's C++ unit tests, `linux-libqb-unit`), the sandbox family last |
| `just merge` | the merge into `main`, in a worktree of the merge commit: every step again with the pass cache (but what passed in an earlier merge with the same fingerprint, below), but the slice, upstream and verification lists and the Linux slice, which its whole suites stand for; and its own steps (`steps.py`, layer `merge`, from the old `close.py`'s merge set): the known lists and the old wording table regenerated first (`update-lists`, `wording`, a plan of their own, so that the rest is planned on the files they wrote), then the wording check, the three whole suites with `--coverage` (`target\coverage\merge\*.txt`, the records narrowing reads; a program the pass cache serves adds the record its pass was remembered with), the pass lists held to their results (`--check-list`), the built-ins' list (`builtins`), the two demand reports, the count blocks (`counts.py --strict`; these three and the `--check-list` runs run after a whole suite with a failure too, `after_failure`, since they read its results, not its verdict) and the Linux whole suites, after a `linux-sync --checksum` (the exact copy; a step's `forced` form, used by `--force` too) at the tree's first merge, and the usual sync from git's list once an earlier merge's sync passed (`check-rejudge` design D6). Files it rewrites are for the user to stage |
| `just check <target>` | a step by name, after the steps it needs unless they stand (`build` before a list); a crate folder (`crates/sema`: that crate's tests); a suite folder or list (`verification`, `tests/corpus/slice.list`); one program by name (`v66_a01_varptr_dynamic_owner`, a corpus or upstream program's name), after the steps its suite's step needs (`build`; for a verification program `v37-libs` too) unless they stand; some community repositories (`community/draw,gx`, the step `community-partial`) |
| `just status` | each step: standing, to run, or failed, with its last run and log |
| `just history [days]` | per day (the last 14 with runs by default): the runs, the steps run and standing, the failures and the wall time; then the steps that took the most time. Every `check` run, one with nothing to run too, adds a line to `target\check\history.jsonl` |
| `just force [quick\|full]` | the layer again, what stands too, and every program: the pass cache is refreshed (`--pass-cache-refresh`), not read |

A step given as a string (the WSL steps, the merge's shell lines) runs in Git's bash, found from `git
--exec-path`: on Windows `System32\bash.exe`, WSL's, comes first otherwise. `--plan` prints what would run;
`--wait` stays in the foreground. A plan longer than a minute (by the steps' last
times) goes to the background, its report in `target\check\run.log` and each step's output in
`target\check\logs\<step>.log`. That log is made again by the step's next run, so a failed step's log is also
copied to `target\check\logs\failed\<step>-<date>_<time>.log`, the last 5 of each step, and the run's line in
`history.jsonl` names the copy under `kept`. One run of steps goes at a time: a run holds
`target\check\run.lock` (its process, what it runs, when it started), a run in the background takes it over from
the command that started it, and a second `check` that would run steps refuses with a line naming the first.
`status`, `history` and `--plan` are not refused, and `status` names the run going. A lock whose process has
ended is taken over. A run in another worktree of the repository is not refused but named, in a note at the
start: the suites VM and WSL share the host's cores, so a run here slows that one (`docs\rules\testing.md`). Nothing in the project refuses a command or holds a session because a run has not
happened.

At the end of a run that ran steps, `check` runs `tools\clean\clean.py --auto`, which cleans up `target\` at most
once a day (`target\check\clean.stamp`) and prints one line. It never removes what lets a run skip what stands:
`target\check\`, the pass cache and the coverage records are in its `PROTECTED` list.

**A run in a worktree.** `full` and `merge` run in a worktree of a commit, made beside the checkout
(`git worktree add ../qb64rust-full HEAD`), where `..\QB64pe` and `..\qb45` are the same folders
(`AGENTS.md`, "Where things live"); elsewhere `check` refuses. For the next commit, `git checkout <commit>` in that
worktree: what stands is not run again, where a new worktree builds from cold and runs every step. Its first plan
hashes every file (some minutes); later plans read only what changed. The Linux steps run in the tree's own WSL
copy (`~/qb64rust` for the checkout, `~/qb64rust-full` for the worktree; `tools\linux\copy.sh`), so each copy
follows one tree and `linux-sync` copies only the files git reports changed since the last sync, not every file
by content, except under `--force`. Claude runs it as `just full --wait` in the
background, the report kept in `target\scratch\<date>\full.log`.

**`just full --uncommitted`** runs `full` in spite of uncommitted changes under `crates\`, `libqb\` and `tests\`,
where it would refuse, so that a change can be tested whole before it is committed (user, 2026-11-03). The report
says so in one line. Its results stand by the files' contents, as always, so nobody may edit those folders in that
tree while it runs: a step could then pass on files other than those its record names. `merge` refuses the switch,
since a merge's results are to describe the merge commit.

**`--keep-build`** runs on the last build that passed when the compiler's sources changed since, so that a check of
something else does not wait on unfinished work in `crates\` (user, 2026-12-21). An example is a community
manifest change while another session's code does not compile. The steps that need the build run, but their
results are not recorded, since they tested that build and not the tree. The plan's `kept` line names the build's
date and the files changed since. A passing build records the SHA-256 of `target\release\qb64rust.exe`, and a
failed build keeps that pass in its record. The switch keeps only a binary with that hash: it refuses when there
is no such pass or the binary was built since by something else. `full`, `merge`, `--force` and `check build`
refuse it.

**After a fix to a failed `just merge`**, check out the fix's commit in the worktree and run `just merge` again: a
step that passed in an earlier merge with the same fingerprint stands (only a merge's pass does), so only what the
fix reaches runs. `just merge --force` runs every step (OpenSpec change `check-rejudge`, design D3; user,
2026-11-02).

**The pass cache in a merge, and the uncached run** (OpenSpec change `merge-pass-cache`). A merge's whole suites
and program lists use the runner's pass cache: every program is translated, and built and run only when something
its result rests on changed (its C++, the libqb objects it links, the toolchain, its source and expected files).
A program with an `.external` sidecar runs every time. `--force` runs every program and refreshes the cache: each
pass is remembered again and the pass of a program that fails is removed, so that no later run serves it. Each
whole suite's record keeps `uncached`, the start of its last such run. A run with failures counts, one cut short
does not. `just merge`, and `just status` in a tree where a merge ran, print the oldest of those dates, and say
that an uncached run is due when a suite has none or it is more than 30 days old (`UNCACHED_DAYS`). The record
keeps the runner's hash and its `RUNNER_PASS_VERSION` with the date (`uncached_runner`). When
`run_legacy_tests.py` changed since and the version is the same, the line says so: raise the version if the
change alters how a program is built, run or judged. The line
refuses nothing. Claude proposes the run, `just merge --force` (about 3 h 10 min on 2026-12-16), for after the
release, at a time the user does not need the machine. When no whole suite has a date, no uncached run is on
record, and the merge itself is run with `--force`.

**The step `sanitize`** (spec `testing/check-workflow`, "The sanitizer step"). In the full layer, in the suites
VM: the verification programs that run with a language extension on, each built with `qb64rust --sanitize
address`, so the C++ the compiler writes for lists, maps, shared records and copied arguments runs under
AddressSanitizer. The runner picks them with `--divergence D-085`, the row every such program's sidecar names: 96
programs on 2026-12-20, 7 min 45 s in the VM with its start. A program must give its expected output, and any report fails
the step. The step's log holds each report whole; its file, `sanitizer.<process>` in
`target\legacy-tests-sanitize`, stays in the VM. libqb itself is not
instrumented, and its log is off in such a run (`sanitizing` in `run_legacy_tests.py` says why).

**A failed test of `cli` runs once more.** When `cli` fails and its log names at most three failed tests under
libtest's last `failures:` heading, `check` runs them again in the same place, with `--ignored --exact` and their
names, the output going on in the same log. The step passes when they pass. Its record (`run_again`) and its report
line name them. More than three failures, or a log that names none (the binary crashed or was not built), fail the
step with nothing run again (`steps.py`, `retry_failed`; design D9).

**A re-judge instead of a run.** A whole suite (`corpus-whole`, `upstream-whole`, `verification-whole` and their
`linux-` steps) whose inputs changed since its last run, passed or failed, only in the lists that mark failures
known (`steps.py`'s `JUDGE_LISTS`: `known_failures.txt`, `tests\*\known.list`, `tests\*\known.linux.list`) is
planned as "re-judge: only the known lists changed": the runner's `--rejudge` applies today's lists to the stored
results in under a second, with no program built or run, and the steps that read the results run after it. Each
record keeps a `run_fingerprint`, the fingerprint without those lists, to tell. A failure with nothing changed runs
again, as before; `--force` runs.

## Where a step runs

A step that builds and runs programs can run on the host or in the suites VM, the Hyper-V VM `qb64rust-suites`
(`tools\winvm\README.md`, "The suites VM"; OpenSpec change `vm-suites`). These steps are marked `vm` in
`steps.py`: `slice`, `upstream`, `verification`, `callsite`, `self-build`, `cli`, `qbasic`, `addprefix`, `format`,
`format-corpus`, `differential`, `reference-examples`, `guide-recipes`, `guide-topics`, `nofold`, `sanitize`, `coverage`, `community`, `community-partial`, `wasm-verification`, `wasm-rerun`, `libqb-unit`, `libqb-coverage`, `libqb-coverage-rerun`, `libqb-unit-coverage`, and the merge's `corpus-whole`, `upstream-whole` and
`verification-whole`. Every other step runs on the host: `fmt`, `build`, `clippy`, `clippy-linux`, `nextest`, `lists`, `doc`,
`tools`, `tools-check`, `repo-check`, `libqb-flags-out`, `libqb-uninitialized`, `format-rewrites` (alone: a thread on every core), the Linux steps, the merge's own readers.

| Run | Where the `vm` steps go |
|---|---|
| `just quick`, `just check <step>`, a program named alone | the host |
| `just full`, `just merge` | the VM. When it cannot be used (no Hyper-V, no VM, the VM running, a CI run, Linux), the host, and the report says why in one line |
| any of them with `--where host` | the host |
| any of them with `--where vm` | the VM. When it cannot be used, those steps fail with the reason, and the host's steps run |

```
just full --where host
just check slice --where vm
```

A program named alone (`just check v01_numeric`) always runs on the host; name its step to run it in the VM.

**What a run in the VM does.** The host builds `target\release\qb64rust.exe` as usual. Before the first VM step,
`tools\winvm\suites.ps1 -Start` restores the VM's checkpoint, attaches its cache disk at the parent folder of the
tree, and copies in the tree (the files git tracks or would track) and, when it changed, the QB64pe clone without
`.git`. The tree's copy is then at the same path in the VM as on the host. Each VM step runs through
`tools\winvm\step.ps1`, from a job file `check.py` writes (`target\check\vm\<step>.json`): it copies the release
build in, checks that the VM's `qb64rust` builds with the toolchain installed there, not the clone's, and runs the
step's command in the test account's session. Its log shows the guest's output as it comes, about every 10 s.
After the last VM step, and at the end of the run whatever happened, `suites.ps1 -Stop` turns the VM off. One
restore per run, however many VM steps.

- The runner keeps no build cache in the VM (`QB64RUST_NO_BUILD_CACHE`). Its pass caches are kept, on the cache
  disk, apart from the host's.
- Network programs run only in the VM. Their `.external` sidecar starts with `network:`. On a Windows host the
  runner skips them (SKIP), because a program that opens a port makes Windows Defender Firewall ask the user. A
  VM step sets `QB64RUST_ALLOW_NETWORK=1`, which runs them. So `just quick` and `--where host` do not test them.
- Clipboard programs run only in the VM too. Their sidecar starts with `clipboard:`, and a VM step sets
  `QB64RUST_ALLOW_CLIPBOARD=1`. On the host they would overwrite the user's clipboard (`DECISIONS.md` 2026-11-07).
- `community` checks the front end over the community repositories (`tests\community\README.md`). Their pinned
  clones are in `..\community`, fetched on the host with `tools\community\community.py fetch`. A run with the step
  also copies them to the VM (`suites.ps1 -Community`), only the clones whose lines in `heads.txt` changed. It
  fails when a program on `tests\community\pass.list` fails, and it is a large run (`AGENTS.md` working rule 6),
  so it goes to the VM.
- `community-partial` is the same check over some repositories only, run as `check community/<name>[,<name>...]
  --where vm`: one `--only` per name, each a repository of `tests\community\repos.toml`. It runs only when named.
  Its results go to `target\community\results-partial.json`, so the whole run's `results.json` stays, and its
  record is its own, so a pass never stands for `community`. To add its new passes to the pass list, run
  `community.py check --from-results target\community\results-partial.json --only <name> --update-list` on the
  host.
- `cli` builds the CLI tests' binary on the host (`cargo test --no-run`), and the binary runs in the VM with
  `--ignored`, in `crates\driver`.
- `verification` and `verification-whole` build the `v37` libraries in the VM first, since git ignores them.
- The wasm target's two steps (OpenSpec change `wasm-console`) need the Emscripten SDK, `QB64RUST_EMSDK_ROOT` or
  `..\emsdk` beside the checkout. `wasm-slice` runs `tests\wasm\slice.list` on the host (225 s on 2026-12-11)
  in `full` and `merge`. `wasm-verification`, every program of `tests\verification` (about 2 to 4.5 hours), is
  in no layer: it runs only when named, `just check wasm-verification --where vm` (user, `DECISIONS.md`
  2026-11-20). A window program runs in the VM's Microsoft Edge, in headless mode (OpenSpec change
  `wasm-window`; `tools\wasm\README.md`). The time above is from before `wasm-window`: a run now also builds
  and runs about 265 window programs, which adds time not yet measured and may pass the step's 6-hour limit.
  Run the first such run at a quiet time, such as overnight, and read its timings. If pages miss the runner's
  60 s limit there, run them with fewer jobs before anything else.
  `wasm-rerun` runs only the programs named in `tests\wasm\rerun.list`, the same way (`just check wasm-rerun
  --where vm`). It is for a change that touches part of the family; the list is empty in the repository.
  Its results go to `target\legacy-tests\wasm\`, apart from the Windows family's. A run with it in the VM copies
  the SDK there (`suites.ps1 -Emsdk`), about 2.2 GB, again only when the SDK changed; the SDK must be beside the
  tree, so that the guest has it at the same path. Without the SDK, either step is reported "not run" with the
  reason, and fails only in a merge.
- `libqb-coverage` measures which of libqb's own lines, branches and functions the tests run (OpenSpec change
  `libqb-coverage`, `tools\coverage\README.md`). It runs the merge's three whole suites again, built against a
  copy of libqb compiled for clang's coverage, and writes `tests\libqb\coverage.md` and
  `target\coverage\libqb\report.txt`. It runs only when named: `just check libqb-coverage --where vm`.
  `libqb-coverage-rerun` runs only the programs named in `tests\libqb\coverage-rerun.list` (`<suite> <program>`
  per line), with no summary; the list is empty in the repository. The VM's copy of the tree has no `.git`, so
  every VM job names the host's commit in `QB64RUST_TREE_COMMIT`, which the summary shows.
- `self-build-ide` drives QB64pe's IDE, built by qb64rust, in the desktop VM (`tools\self_build\README.md`, "The IDE
  check"). It runs only when named, `just check self-build-ide`, and `just status` lists it as "to run" after a change
  to the part of libqb that a window program uses. A compiler change alone does not. It has no `--where`: the VM is
  `qb64rust-desktop`, as for `sandbox`.
- `libqb-unit-coverage` measures what libqb's unit tests run of the files they are written for
  (`tools\coverage\README.md`). It builds the tests of `libqb-unit` to count libqb's code, runs them, and writes
  `tests\libqb\unit-coverage.md` and `target\coverage\libqb-unit\report.txt`. It runs only when named:
  `just check libqb-unit-coverage`, about a minute on the host, or with `--where vm`, where the network tests'
  loopback checks run too.
- **What comes back to the host**: each step's `outputs` in `steps.py`, its results file (`results-partial.json` or
  `results-<suite>.json`), and the files of the programs that did not pass in it, but no executable; for the
  whole suites, their coverage record `target\coverage\merge\<name>.txt` too. The steps after them, such as
  `corpus-list`, `builtins` and `counts`, read those on the host. A re-judge runs on the host.

**The place is part of a result.** A step's record holds `"where"`, and its fingerprint holds the VM when it ran
there, with the files of `tools\winvm\` that take part in a step: `suites.ps1`, `ready.ps1`, `step.ps1` and `outputs.py`. So a pass on the host never stands for a run in the VM, and the other way
round. `just status` says "in the VM" for such a pass.

**On GitHub's runners** (OpenSpec change `merge-on-github`). When `GITHUB_ACTIONS` is set, every step has the
place `github`, which a result records and its fingerprint holds, as the VM's does. There is no VM: the steps
marked for the VM run on the runner with `QB64RUST_ALLOW_NETWORK=1`, the Linux steps run in the checkout under
`xvfb-run` instead of WSL, and the sandbox family runs on the runner's own desktop (`tools\sandbox\run.py
--where here`, refused anywhere else). `check merge --part writers|windows|linux` runs one of the three parts
of the merge: the steps that write tracked files, the Windows steps, and the Linux steps. The workflow
`.github\workflows\merge.yml` runs them as three jobs, started by hand (`gh workflow run merge.yml --ref
<branch>`, `-f force=true` for an uncached run). `.github\actions\qb64pe\` fetches and builds the QB64pe clone.
`python tools/check/fetch_merge.py <run id>` brings a run back into a checkout at the same commit: it applies
the tracked files the merge changed with a plain `git apply`, staging nothing, and refuses a patch that holds
a runner's path, account or host name. It puts the step records in `target\check\github\` and the coverage
records in `target\coverage\merge\`. `just status` then prints a line on that run.

**The toolchain on the host.** When a step on the host builds programs and `qb64rust toolchain path` names the QB64pe
clone's toolchain, `qb64rust`'s fallback, the report has one line saying so, with `qb64rust toolchain install`.
The run goes on: the two are the same release.

**A program still running from a build folder.** On Windows cargo cannot replace an `.exe` that a running program
holds, such as a `qb64rust serve` left in the background, and the build fails with "failed to remove file … Access
is denied". So before each cargo command on the host, `check` renames each such `.exe` of `target\debug` and
`target\release` to `<name>.in-use-<n>`, which Windows allows, and says so in the step's log. Then it copies the
file back to its own name, with its time, so that a command that builds nothing (`cargo fmt`, `cargo clippy`) does
not leave the path empty for the programs started from it next. Cargo can replace the copy. The program goes on
running from the renamed file. The next run deletes the renamed files whose program has ended. A bare `cargo test` does none of this
(`AGENTS.md` working rule 6, "A program left running comes from a build folder of its own").

## What stands

Each step records its result in `target\check\<step>.json` with a fingerprint: SHA-256 over its command and over
the path and bytes of every file its inputs match (`steps.py`: globs over the repository, `!` taking back), the
inputs outside the repository (`toolchain`: the C++ toolchain's executables; `clone`: the reference clone's commit
and uncommitted changes; `community`: the commits of the community clones, from their `heads.txt`; `emsdk`: the
Emscripten SDK's folder and release) and the fingerprints of the steps it needs. A step runs after the steps it
names in `after` too, and not when one failed, but their fingerprints are not part of its own: the Linux steps run
after `linux-sync`, each by its own inputs, so a file only one of them reads runs that one. The sync's inputs must
hold every input of theirs, which `test_check.py` holds. A passing result **stands** while its
fingerprint is unchanged, whatever the commit, branch or working tree: committing changes nothing. A failure never
stands. `--force` runs everything again. The hashes are remembered by size and time in `target\check\hashes.json`,
so a plan reads only the files changed since the last; a plan of the quick layer takes about 2 s.

`steps.py` is the specification of what each result rests on: a file a step reads and its globs miss makes a stale
pass stand. `test_check.py` holds every glob to some file and each runner suite's step to every file its
`--list-only` run names (`tools\legacy_tests\README.md`). The suites' `tests\*\README.md` files are an input of
`counts` alone: it writes their count blocks at each merge, and as inputs of the other steps they changed the
whole suites' fingerprints every time, so that no pass could stand at the next merge (2026-11-13). The snapshots of
the Rust tests (`crates\*\tests\it\snapshots\`) are no input of `cli` and `format-rewrites`, which run only ignored
tests: `test_check.py` reads each snapshot's `source:` line and fails when it is missing or names a file with an
ignored test.

Now and then, such as before a large release, run `just merge --force`: it also catches an input that the
narrowed inputs above missed.

## Narrowing

When the inputs a step's last pass had and the present ones differ only in one suite's programs (`verification\
<name>.*`, the sidecars of `tests\verification\`, `tests\corpus\<group>\<name>.*` and `.files\`, an upstream
category's folder), in the rows added to its list or changed in its `known.list`, the step runs only those programs.
A file directly under `verification\` beside no `.bas` of its name (`v16_inc_a.bi`, `cp437_all_bytes.bin`) is a
support item of several programs, so a change to it is not narrowed.
A change of libqb alone, run with `check quick --builtins "PRINT _PRINTSTRING"`, narrows the
program steps to the programs whose coverage records hold those built-ins (`target\coverage\merge\*.txt`, written by the
merge's full suites with `--coverage`); without those records the steps run whole. That narrowing is a guess (the
records are the last merge's, without the programs added since): its pass is marked `"narrowed": "coverage"`,
stands for `quick` and never for `full`, and the mark stays through later narrowed runs until the step runs whole.

The steps that run a pass list (slice, upstream, verification, differential, reference-examples, guide-recipes, guide-topics, nofold) pass `--pass-list`: a pass
list holds programs that pass (D-052), so a known failure on one fails the run.

Inside a step the runner's pass cache (`target\pass-cache-2`) serves what passed with the same build inputs
(design D1; `tools\legacy_tests\README.md`, `--pass-cache`), and starts the programs that failed last time first,
then new ones, then the longest (`target\check\times\<suite>.json`). A program with an `.external` sidecar (the
desktop, sound, the clock, the network) is never served.

## The cost tests

`test_check.py` plans in a fake repository and holds what standard changes plan (spec `testing/check-workflow`,
"The cost of a check is held by tests"): documents alone plan `repo-check`, which every change below plans too; new verification programs, their
recordings and list rows plan `lists` and those programs; a change under one crate plans `fmt`, `build`, `clippy`,
`clippy-linux`, `nextest`, `lists`, `doc` and `slice`, and one of its tests alone (other than `inputs.rs`) the same but `build`, `lists` and `slice`; a libqb change run with `--builtins` plans `nextest` and the
programs that hold them, a pass that `full` runs again; a change to a shared verification support file plans the
whole list; a change to a tool plans `tools`, and a change under `tools\check` plans `tools-check` (with `tools` too for `tool_tests.py`, and for a folder both read). A step named alone has the fingerprint it has in its layer. A glob
widened so that one of them plans more fails.

    python -m unittest discover -s tools/check -p "test_*.py"

## Tools to install

`cargo install just --locked` and `cargo install cargo-nextest --locked`. Without nextest the `nextest` step runs
`cargo test` and its report says so, with the install line. `bacon` is optional (`crates\README.md`).

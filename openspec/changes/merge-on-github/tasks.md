# Tasks

Standing rules: AGENTS.md. What this change does differently: its runs are on GitHub's runners, so they need the
branch pushed and are started with `gh workflow run`. Each push is asked of the user first.

## 1. The trial: one whole suite in one job

- [x] 1.1 Add a job `merge-trial` to `.github\workflows\rust.yml`, behind a new input `trial`. On
  `windows-latest` it fetches the QB64pe clone and the toolchain as the `tier2` job does, puts Mesa's two DLLs in
  place (the URL and SHA-256 of `tools\winvm\create.ps1`), builds the release compiler and runs
  `python tools/check/check.py corpus-whole` with `QB64RUST_ALLOW_NETWORK=1`. It uploads the step's log, its
  record and the sizes of `target\build-cache` and `target\pass-cache-2`. It also prints the runner's cores and
  memory, whether the session is interactive, and the printers Windows lists. Check: `actionlint` if installed,
  else read the YAML.
- [x] 1.2 With the user's yes, push the branch and start it:
  `gh workflow run rust.yml --ref <branch> -f trial=true`. Read the result from the run's log and artifact.
- [x] 1.3 Write the answers to the five open questions into `design.md`, in the decisions they shape (D2's job
  split, D4's sandbox, D6's caches, the timeout factor of Risks), and remove the questions. If window programs do
  not run on the runner, stop and put that to the user with the panel's view before group 2.
- [x] 1.4 Add the `DECISIONS.md` row: the merge's steps run on GitHub's hosted runners, started by hand (user,
  2026-12-20), with what the trial measured.

## 2. `check`: the place `github` and the parts

- [x] 2.1 `tools\check\check.py`: the place `github` when `GITHUB_ACTIONS` is set, recorded with each result; a
  pass stands only for the same place. Unit tests in `tools\check\test_check.py`: a VM pass does not stand on
  GitHub, a GitHub pass stands for a later GitHub run.
- [x] 2.2 `check.py`, `main`: `merge --part writers|windows|linux` filters the plan as design D2 says. Unit
  tests: the three parts together hold every step of `merge --plan` but `linux-sync`, each once.
- [x] 2.3 `tools\check\steps.py`: with the place `github` on Linux, the Linux steps run without the WSL prefix
  and under `xvfb-run`. With it on Windows, the `vm=True` steps run on the runner with
  `QB64RUST_ALLOW_NETWORK=1`. Unit tests for both command forms.
- [x] 2.4 `tools\sandbox\run.py`: `--where here`, refused unless `GITHUB_ACTIONS` is set (design D4). Unit tests
  in `tools\sandbox\test_run.py`. Skip this task if task 1.3 found no interactive desktop.
- [x] 2.5 Check for the group: `python -m unittest` on `tools\check` and `tools\sandbox`, and
  `python tools/check/check.py merge --plan` unchanged on the development machine.

## 3. The workflow

- [x] 3.1 Move Mesa's version, URL and SHA-256 from `tools\winvm\create.ps1` to `tools\winvm\pins.psd1`;
  `create.ps1` reads them there.
- [x] 3.2 Write `.github\workflows\merge.yml`: started by hand only, inputs `force`, `permissions: contents:
  read`, the jobs `writers`, `windows` and `linux` of design D2, the fetches of D5, the caches of D6 and the
  artifacts of D7. Remove the `merge-trial` job and its input from `rust.yml`.
- [x] 3.3 With the user's yes, raise the repository's cache retention to 90 days. (Done 2026-12-20 with
  `gh api -X PUT repos/{owner}/{repo}/actions/cache/retention-limit`; it was 7.)

## 4. The results back on the development machine

- [x] 4.1 Write `tools\check\fetch_merge.py` (design D7) with its unit tests: a patch applied and nothing staged,
  an empty patch, a run of another commit refused, a patch with a runner path refused.
- [x] 4.2 `check.py`, the status report: the merge of a commit passed on GitHub, from the fetched records. Unit
  test.
- [x] 4.3 Add `fetch_merge.py` to the `tools` step's test list if it is not found by its pattern.

## 5. The rules and documents

- [x] 5.1 `.claude\skills\release\SKILL.md`, section 6: Claude asks whether the merge runs on GitHub or locally,
  waits 60 seconds and takes GitHub when no answer came (design D8). When GitHub cannot be used, Claude reports
  why and asks whether to continue locally or to stop; it never starts the local run by itself. On GitHub it is started with
  `gh workflow run merge.yml` and fetched with `fetch_merge.py`; locally it is `just merge` in a worktree as
  today; the local sandbox step if D4's fallback holds. Add the `DECISIONS.md` row for the question and its
  default (user, 2026-12-20).
- [x] 5.2 `docs\rules\testing.md`: a merge on GitHub puts no limit on host runs; the uncached run every 30 days
  as the user answers the design's last question. (The second half waits for that answer; until then the
  uncached run stays local, as the rule says today.)
- [x] 5.3 `tools\check\README.md`: the place `github`, `--part`, the workflow and `fetch_merge.py`.
  `docs\LAYOUT.md`: rows for `merge.yml` and `fetch_merge.py`.
- [x] 5.4 `STATUS.md`, "Next": the first merge after this change reaches `main` runs on GitHub; record its time
  beside the local 3 h 10 min.
- [ ] 5.5 `just quick` before handing the files over.

## 6. The first merge on GitHub

- [ ] 6.1 At this change's own merge into `main` (user, 2026-12-20): start the workflow through `rust.yml`
  (`gh workflow run rust.yml --ref <branch> -f merge=true -f merge_force=true`, design D8), fetch the run, and
  compare its failures with the last local merge. A program that fails only on
  GitHub is put to the user, not added to a list.
  First full run, 2026-12-21 (run 50718623216, commit `d6d57704`, `merge_force`): it failed, so it is not yet a
  merge's record. It took 1 h 43 min against the local 3 h 10 min: the writers 6 min, then Windows 1 h 37 min
  and Linux 20 min side by side. The last local merge (2026-12-16) passed every step. What failed only here:
  - `tools`, `ruff` and `cli` (Windows): fixed on the branch `merge-github-fixes`. The Mesa variable that the job
    sets leaked into a unit test of `run_legacy_tests.py`, the runner has no `uvx`, and a test program of
    `guide_transcripts.rs` lacked `RETURNS`, which the edition `next` now asks for.
  - `verification-whole` (Windows): `v40_g7_utf8_in_name`, also alone. Its file description is `café` encoded
    twice, here as in QB64pe's recording. Its script `show_version.ps1` prints the `Ã©` in UTF-8 on the runner
    (`caf\xc3\x83\xc2\xa9`), and as `cafAc` at home, most likely the console's code page (not checked).
  - `linux-verification`: `v49_b_files` and `v58_s02_files` (the files listed in another order),
    `v53_c_system` (`localappdata`) and `v82_k1_uprint_arguments` (`invalid UTF-8: 0` for 8), all also alone.
  - `sandbox` (Windows): `lprint_page` and `printimage_page` time out with no printer, because the folder
    `C:\print` that `inside.ps1 -Grant` makes is missing on the runner.
  - `wasm-slice` (Windows): `v31_b_images` failed with `--jobs` ("EBUSY: resource busy or locked" in
    `browser.mjs`) and passed alone. That fails the step by design.
  Second full run, 2026-12-21 (run 50804362705, commit `74fb11a4`): `tools`, `ruff` and `cli` passed; the others
  failed again, in `wasm-slice` another program (`v31_d_fonts`, the same EBUSY). What was done about them is in
  `8e71c6fd`, which the third run tested:
  - `v40_g7_utf8_in_name`: `merge.yml` set the console's code page to 437, which did not help (third run).
  - `v49_b_files`, `v58_s02_files` and `v53_c_system`: rows of `known.linux.list`, since the runner's folder order
    and folders differ.
  - `v82_k1_uprint_arguments`: the runner was right. The recorded Linux output was older than D-107, which gives an
    invalid UTF-8 sequence the width 0 on every platform; WSL gives 0 too (2026-12-23). The output is corrected.
  - `lprint_page` and `printimage_page`: `tools/sandbox/run.py` grants the printer first.
  - `wasm-slice`: which file was locked is not known. The test runner cuts the message at 60 bytes, before the
    call and the file, so `browser.mjs` now names them first. It also tries every file call again for 20 s,
    where only reads were tried again, for 6 s (2026-12-23).
  Third full run, 2026-12-23 (run 51460223994, commit `aec940fd`, uncached, through `merge.yml`), the one for this
  change's own merge into `main`: 1 h 11 min, the writers 5 min, then Windows 1 h 6 min and Linux 16 min side by side.
  Every Linux step passed, and so did `sandbox` and `wasm-slice`. Three Windows steps failed, and the user merged and
  released with them (`DECISIONS-SMALL.md` 2026-12-23), so this task stays open until a run passes:
  - `verification-whole` and `verification-list`: `v40_g7_utf8_in_name` again. The code page set in `merge.yml` had no
    effect, and is gone. The same output came at home from a console of code page 65001, so `show_version.ps1` now
    sets 437 itself.
  - `cli`: `a_program_in_any_folder_builds`, new since the second run, counted Mesa's two DLLs, which the tests put
    beside each program they run on GitHub. It now leaves them out.
  Fourth full run, 2026-12-26 (run 52038190501, commit `cf7a748f`, the merge of 0.11.0): 1 h 23 min. Both programs
  above passed. Four steps failed, `verification-whole` and `verification-list` on Windows, `linux-corpus` and
  `linux-verification` on Linux, on 9 programs. None is a fault of GitHub's: each recorded output was older than a
  change made on purpose (D-121, D-123, D-130, D-132). The user merged and released with them
  (`DECISIONS-SMALL.md` 2026-12-26).

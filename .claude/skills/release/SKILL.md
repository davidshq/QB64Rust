---
name: release
description: The merge of a branch into main in QB64Rust, and the release it brings - the version question, the review of QB64pe's new commits, the pull request, the release candidate, the clean-machine check, just merge, the tag and the website. Use when the user wants to merge a branch into main, open the pull request for a merge, make a release, or says "release" or "merge to main".
---

# The merge into `main` and its release

The steps of a merge into `main`, in order. They are project rules, with the same standing as `AGENTS.md`
(working rule 7 points here). Each rule names who made it and when; a rule's longer reason is its row in
`docs\DECISIONS.md`.

All of `AGENTS.md` still holds. In particular: the user stages and commits (human rule 1, Claude may ask
through the permission prompt), no Claude attribution in a commit or pull request (human rule 3), check what
is staged every time (`docs\rules\git.md` rule 13), and large runs go in the suites VM
(`docs\rules\testing.md`).

## 1. Ask which version the merge brings

**First, before anything else** (user, 2026-11-30). Ask the user which version the merge brings, with the
panel's view (`docs\rules\panel.md`): what the branch holds since the last tag (`git log v<last>..HEAD`,
the "Unreleased" sections of `CHANGELOG.md` and `vscode\CHANGELOG.md`) and a recommendation. "No new
version" is one of the answers; it skips sections 5 and 7 below. Versions go on past 0.9 as 0.10.0, 0.11.0
and so on; never propose 1.0.0, which waits for the user's word after a review of its own (user,
2026-12-20; `AGENTS.md` working rule 24).

Then, without being asked again, set the version:

- `version` under `[workspace.package]` in `Cargo.toml`;
- `"version"` in `vscode\package.json` and the two in `vscode\package-lock.json`;
- `cargo update --workspace --offline`, here and in `fuzz\`, so that `Cargo.lock` and `fuzz\Cargo.lock`
  change only this project's own crates (check the diff);
- the heading "Unreleased" in `CHANGELOG.md` and `vscode\CHANGELOG.md` becomes `## <version>`;
- a `DECISIONS.md` row for the release (user's answer, what it holds).

Search the documents for text that names the coming version ("next release") and fix it. Then say so, and
the user stages.

*Why:* on 2026-11-30 the merge of 0.4.0 left `package.json` at 0.3.0, because the plan put the change at a
later step and Claude waited (user: "you need to ask about the version, it should occur when we are starting
the merge process (before merge begins)").

## 2. Review QB64pe's new commits

At each merge into `main` (user, 2026-11-12):

1. Pull `..\QB64pe-latest` (`git pull --ff-only`; change nothing else there).
2. Read every commit since the one `docs\todo\STATUS.md` names as last reviewed, merges included. Read the
   diff or the tests of each commit that touches the language or libqb, not only its title.
3. Give each commit one result, as `docs\todo\UPSTREAM-REVIEW.md` defines them: same here, wanted (a
   `SOMEDAY.md` row that names the commit), or not relevant.
4. Write the review as a new section above the older reviews in
   `docs\archived\UPSTREAM-REVIEW-completed.md`, in the form of the sections below it. Add the wanted commits to the table of `UPSTREAM-REVIEW.md`.
5. Update the commit named in `STATUS.md`.

When a wanted commit is taken or turned down later, its row leaves that table (user, 2026-11-29) for the
archive's table "Wanted commits taken or turned down".

## 3. The paperwork of the merge

Once per merge, not per change (`docs\rules\documents.md`, user, 2026-10-18): the reviews, and the edits
of `STATUS.md` beyond "Next" and its known bugs. Bring "Where we are" up to date: the last merge into
`main` (read `origin/main`, not the local `main`), and what the branch brings. A question left open in
"Waiting on the user" is put to the user again.

No `just quick` here: it runs before `just merge` starts (section 6). Give the user the files to stage and a commit message (`docs\rules\writing.md` rule 10, read
from `git diff --cached`).

## 4. Bring `main` in and open the pull request

After the user commits and pushes:

1. `git fetch origin`. If `origin/main` has commits the branch lacks, check for conflicts first
   (`git merge-tree --write-tree HEAD origin/main`), then merge `origin/main` into the branch. A conflict
   is resolved by reading both sides; marking a file resolved is `git add`, which needs the user's yes in
   the permission prompt. Push.
2. Open the pull request with `gh pr create --base main`. Its description says what the release brings
   (from the changelogs), the records of the merge, and the steps still to come. No Claude attribution.
3. **The review comes before `just merge`** (user, 2026-12-16). Wait for the pull request's review
   (CodeRabbit's, and any other the user asks for), and fix what it finds that is real. The user commits
   the fixes and pushes. Only then is the code final for section 6. If no review has come an hour after
   the pull request opened, ask the user whether to wait. Sections 2 and 3 can be done while the review
   is awaited. The release candidate (5.1) waits for the final code, so that it need not be built again.

   *Why:* for 0.8.0, `just merge` ran for 3¼ hours, and then the review's fixes changed the compiler, so
   every step ran again for another 3¼ hours. None of the first run's three failures was in the code.
4. **When no review will come, never hold the merge run to ask about it** (user, 2026-12-26). CodeRabbit
   skips a pull request of more than 100 files, or says that its rate limit is reached. Then the code counts
   as final. Once `just quick` has passed, start the merge run on GitHub and the release candidate at once.
   Say in the same message that both run and that the review was skipped, and offer a review by Claude
   beside them. Section 6's question (GitHub or locally) keeps its 60 seconds and never waits longer.

   *Why:* for 0.11.0, CodeRabbit skipped the review (966 files). Claude ended its turn with a question
   about a review of its own, and no merge run had been started.

## 5. The release candidate and its files

Skipped when the answer was "no new version". Otherwise (user, 2026-12-01):

1. **The candidate, while `just merge` runs.** With the version committed and the branch pushed, start
   `gh workflow run release-vsix.yml --ref <branch>`. Started so, it publishes nothing and keeps the six
   files as the run's artifacts. Watch it in the background.
2. **Check the six files.** Download the artifacts into a new empty folder under `target\scratch\<date>\`.
   Scan each for private paths (human rule 2) and run `tools\licenses\check.py`. A fault is fixed on the
   branch, and the candidate is built again.
3. **The clean-machine check**, after `just merge` has ended (section 6), only when packaging, installing
   or the toolchain download changed since the last release (`git diff --stat v<last> HEAD --
   .github/workflows/release-vsix.yml vscode/scripts crates/driver/src/toolchain.rs`). On a Windows VM and a Linux VM with no QB64pe and no toolchain,
   install the `.vsix` and the compiler download, then build, run and debug a program. Claude does all of
   it, the VS Code part too: `code --install-extension` with the candidate's `.vsix`, then the extension's
   integration tests against it (`npm run test:integration:first-run` for the toolchain offer and
   download). A download runs where downloads work: Windows Sandbox, not a Hyper-V VM
   (`docs\rules\testing.md`). Claude asks the user only for what no test shows, and says what that is
   (user, 2026-12-06). On macOS, which the project has no machine for, a person with a Mac on Apple
   silicon does the same (OpenSpec change `m8-macos`, design D9). When a check is skipped, the release
   notes say so.
4. **The tests on Linux and macOS**, started with the candidate and green before the tag (user, 2026-12-29):
   `gh workflow run rust.yml --ref <branch>`. `just merge` never runs on macOS, and skips the tests of the
   real debugger on Linux.

## 6. `just merge`, then the merge

**First ask where the merge runs: on GitHub or locally** (user, 2026-12-20). Ask in a plain message, not
with the `AskUserQuestion` tool, which waits without a limit: "Run the merge on GitHub or locally? I start it
on GitHub in 60 seconds unless you say otherwise", with how long each took last. Then wait 60 seconds with one
timed command (`sleep 60`). With no answer, run it on GitHub.

- **On GitHub.** The branch must be pushed, with the commit that will be tagged at its head. Start
  `gh workflow run merge.yml --ref <branch>` (`-f force=true` for an uncached run; while `merge.yml` is not
  on `main`, `gh workflow run rust.yml --ref <branch> -f merge=true [-f merge_force=true]`) and watch it with
  `gh run watch <id>` in the background. When it has ended, fetch it in the repo's own checkout, at that
  commit: `python tools/check/fetch_merge.py <id>`. That applies the tracked files the merge changed, staging
  nothing, and puts the records in `target\check\github\`; `check status` prints their line. A merge on
  GitHub puts no limit on runs on the host beside it.
- **When GitHub cannot be used**, never start the local run on your own (user, 2026-12-20). This covers
  a branch not pushed, `gh` failing, and a run that could not start or broke
  off for a reason of GitHub's rather than a failed step. Say what failed and ask whether to run the merge
  locally or to stop. Wait for the answer without a time limit.
- **Locally**, as below: `just merge` in a worktree.

Claude starts `just merge` in a worktree of the commit that will be tagged, after saying how long it will
take: read the durations of the last runs from `python tools/check/check.py status` (user, 2026-12-06). No
`just full` comes before it (`docs\rules\testing.md`).

The merge uses the pass cache: a program is built and run only when what its result rests on changed
(OpenSpec change `merge-pass-cache`). `just merge` and `just status` print the date of the last uncached
run. When that line says one is due (a whole suite with none, or more than 30 days ago), the merge still
uses the cache. Claude proposes `just merge --force` for after the release, at a time the user does not
need the machine, such as overnight: about 3 h 10 min on 2026-12-16. One exception: when the line says
none for all six whole suites, no uncached run is on record, and the merge itself is run as
`just merge --force`. At a first merge, that takes about as long as a plain one.

**Start it as soon as the code is final**: the version of section 1 committed, and the review's fixes
committed and pushed (section 4.3, user, 2026-12-16). Do what is left of sections 2 to 5.2 while it runs
(user, 2026-12-09). The clean-machine check (5.3) waits until the merge has ended: its
VMs would slow the merge, and its Windows Sandbox would make the merge's `sandbox` step refuse to start. Just before, run `just quick` in the background, read its result from
`target\check\run.log`, and say what ran, what stood and why. None after: the merge runs every step of it,
and a run on the host beside the merge makes the merge's programs miss their timeouts
(`docs\rules\testing.md`, user, 2026-12-09). The paperwork does not wait for it. The merge's documents
(`STATUS.md`, `DECISIONS.md`, the QB64pe review, the changelogs) are read by no step, so committing them
afterwards plans nothing. An edit of `DIVERGENCES-*.md` or `docs\reference\` plans only `reference`,
and of `DIVERGENCES-QB64PE.md` also `lists` (about a minute each). For the commit that will be tagged, check out the last commit in the worktree and run
`just merge` again: what passed in the first run with the same fingerprint stands. A fix to code found in
the meantime is committed the same way, and only what it reaches runs again.

Read the result from its log; a failure is run again alone before it is treated as real
(`docs\rules\testing.md`). Fill in "Numbers at the last full runs" in `STATUS.md` from it.

Then the merge of the pull request into `main`. Never merge it without the user's word.

## 7. The tag, the release and the website

Skipped when the answer was "no new version".

1. **The tag.** Claude asks the user before pushing the tag, and pushes if the user says yes (user,
   2026-12-06). It goes on the merge commit
   on `main`, annotated `QB64Rust <version>`, as `v0.4.0` and `v0.5.0` are, and only once `just merge`
   has passed, since `release-vsix.yml` does not repeat the integration tests on a tag. Pushing a tag
   publishes the release.
2. **Check the release.** Check that the GitHub release has its six files and its notes.
3. **The website.** Publish `..\qb64rust-website` at the tag (`gh workflow run pages.yml -f
   qb64rust_ref=v<version>`, in that repo), so that the site describes what people download.
4. **Update the local install to the release** (user, 2026-12-07). Download the release's
   `qb64rust-win32-x64-<version>.vsix` into a new empty folder under `target\scratch\<date>\` and install
   it with `code --install-extension <file> --force`. The `.vsix` carries the compiler, so this updates
   both. Check with `code --list-extensions --show-versions` that `qb64rust.qb64rust` shows the new
   version. If the user's settings set `qb64rust.path`, say so: that binary is used in place of the
   bundled one, and the release does not update it.

# Rules: git hygiene

Part of the project rules. `AGENTS.md` imports this file; the numbers are its working rules' numbers. What
Claude may do with the index (stage, unstage, stash) only when the user allows it is human rule 1, in `AGENTS.md` itself.

12. **A new branch tracks itself, never `main`** (2026-11-07).
    - **Nothing is committed directly to `main`** (user, 2026-12-27). This holds in every repo. When a repo is on
      `main` and work is about to start, Claude makes a branch first. Before giving a commit message or asking for a
      push, it checks the branch, and says so if it is `main`.

      *Why:* on 2026-12-27 Claude handed over four rounds of work on the IDE's installer while `qb64rust-ide` was on
      `main`.
13. **Check what is staged every time; never rely on memory of it** (user, 2026-11-09).
    - Before a review of the staged changes, a commit message, or any statement about what is staged, run
      `git status --short` and `git diff --cached --stat` in that turn. Read the result.
    - The user may commit, stage or unstage between turns. An earlier listing, snapshot or summary is out of date.
    - Base the review or message on that output.
    - **`--stat` is not the change.** It lists files and line counts only. Before writing a commit message or
      reviewing staged changes, also read the content: run `git diff --cached` (in pieces if it is long) and
      read it. Never write a message from file names, a diffstat or recent commit titles. If the diff is too
      long to read in full, say which parts were read and which were not.
    - A commit message body names the specific behaviors, files or fixes that changed (rule 10), not "match
      the code" or "update specs".
      *Why:* on 2026-11-09 a message for 8 staged spec files was written from the diffstat alone and came out
      vague; the diff held a list of specific measured behaviors (user, 2026-11-09).

18. **Work is handed over in the repo's own checkout, one branch at a time** (user, 2026-11-18). This
    holds for every repo: this one, the game repos and `..\qbjs`.
    - The user stages and commits in the repo's main folder, never in a worktree.
    - Work Claude did in a worktree (such as `..\qbjs-wt\<name>`, made while another branch waited) is
      brought into the main folder only after the work before it is committed. Move the changes over with a
      plain `git apply` (never `-3` or `--index`, which stage), and remove the worktree. Then say it is ready,
      and bring in the next one only after it is committed.
    - **It goes onto the branch the main folder is on, the one in progress that is not merged yet** (user,
      2026-12-18). "On a separate worktree" does not ask for a separate branch: the worktree's own branch is
      scaffolding, deleted once the work is over. A branch of its own is only for when the user asks, and for
      `..\qbjs`, where each pull request needs one.
    - Before switching the main folder to another branch, check that no run is about to copy it.
      `tools\winvm\game.ps1` copies the game and each `-With` folder at the start of each run.
    - This is about handing work over. A worktree the user makes to test a commit (`just full`) is not
      affected.

    *Why:* on 2026-11-18 three QBJS fixes waited in three worktrees, where the user could not stage
    and commit them one by one. And on 2026-12-17 and 2026-12-18 `qbx-pch`, `libqb-statics` and `ref-type`
    were each handed over on a branch of their own (user: "you should have been merging into the same
    branch we've been working on").

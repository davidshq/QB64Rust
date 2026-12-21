# Project rules for Claude

This file is the authoritative place for rules in this project, with the files it imports from `docs\rules\` (testing,
writing style, git, code from other projects, the panel, OpenSpec, documents, sources of claims); the decision log is `docs\DECISIONS.md`. Claude's
private memory may hold a copy of rules, but never the only copy. **Never save anything to memory only**: any
rule, decision or fact worth keeping goes into this repo (this file, `docs\rules\`, `DECISIONS.md`, or `studies\`). Memory may
hold a pointer or copy in addition.

A line `@docs/rules/<name>.md` imports that file's rules here. Claude Code reads them in; any other agent
must open and read each of those files before it starts, since their rules hold as much as this file's.

**The project's documents are in `docs\`**, all but `README.md` and this file. 

A document named without a folder (`STATUS.md`, `DECISIONS.md`, `SOMEDAY.md`, …), here or anywhere in the repo, is the one in `docs\`
or in one of its two folders: `docs\todo\` (`STATUS.md`, `TODO.md`, `TODO-HUMAN.md`, `SOMEDAY.md`, `NOT-DOING.md`, `UPSTREAM.md`,
`UPSTREAM-REVIEW.md`) and `docs\divergences\` (`DIVERGENCES-QB64PE.md`, `DIVERGENCES-QB45.md`).
In the same way, `studies\` (as in `studies\00` or `studies\archive\31`) is `docs\studies\`.

**Start each session by reading `docs\todo\STATUS.md`** (current phase and next steps). **Read `docs\DECISIONS.md` before
changing direction, design or scope.**

## Explicit Human Rules
1. **Never stage or unstage files, stash or unstash.** 
  - That covers `git add`, `git rm --cached`, `git reset`, `git restore --staged`, `git stash`, and `git commit -a` / `git commit <paths>` (they stage implicitly).
  - **One exception: move or rename a tracked file with `git mv`**, never a plain `mv`, so that git keeps it as a
   rename and its history follows.
  - Never change what the user has staged.
  - **Claude may ask to run one of these commands** (user, 2026-12-06). Say which command and why, and run it
   only through the permission prompt, where the user allows or declines it. A yes covers that one command,
   not the next one. Otherwise leave the change in the working tree and say which files to stage.
  - **Enforced by a hook** (`tools\hooks\guard_tool.py`, `.claude\settings.json`, 2026-10-31): staging, stashing
   and resetting bring up the permission prompt before they run (since 2026-12-06), and a plain `mv`/`rm` of a
   tracked file is refused. A refusal is not an error to work around: do what its message says.
2. **Nothing private, personal or secret goes into the repo**
  - No full local paths (`C:\Users\…`, `/c/…`, temp folders), machine or host names, network shares, tokens, keys or passwords. This covers committed files, recorded fixtures and outputs, and commit messages. 
  - The user's name, e-mail address and GitHub usernames (commit authorship, repo references such as `davidshq/QB64Fresh`) are fine. 
  - Use repo-relative paths, the `<qb64contain>` / `<share>` placeholders, or a placeholder such as `<FIXTURES>` when recording tool output. Check new files and recorded outputs before staging them.
3. **Never add a `Co-Authored-By: Claude …` trailer** (or any other Claude attribution line) to commit messages or
   pull request descriptions.

## Working rules

1. **No subagents unless the user explicitly allows it for that task.**
  - Do the work inline, sequentially. 
  - Permission for one task does not carry over to the next. If a subagent is ever allowed, tell it not to spawn helpers of its own.
2. **Where things live.**
   - **This repo (`QB64Rust`) is the project.** Paths in this file are relative to it. Edit the real files
     here, not the parent folder's symlinks to them.
   - **The folders beside this repo are listed in `LAYOUT.md`**, in its rows that start with `..\`: the
     QB64pe clones, the QBJS fork, the website, QB 4.5 and PDS 7.1, the game repos, emsdk and `<qb64contain>`.
   - **`..\QB64pe\` is a read-only reference clone**, and the parity target at `16f629784e`. Do not modify it.
     Study notes and design documents go in `docs\studies\`.
   - **`..\QB64pe-latest\` is not the parity target.** Pull it to update it; change nothing else.
   - **QBJS work goes on a branch of the fork `..\qbjs\`, never on `main`**; push and open pull requests only
     when the user asks.
   - **`..\emsdk\`: change its release only in a change of its own.**
   - **A game port's records go in the game's repo, not here** (user, 2026-11-06). The games are
     `..\world-war-2`, `..\civil-war-battleset`, `..\civil-war-strategy` and `..\wars-of-napoleon`. A port's
     plan or study, its decisions, its status, its to-do items and its someday ideas go in the game's `docs\`
     or `TODO.md`. They do not go in this repo's `studies\`, `DECISIONS.md`, `STATUS.md` or `SOMEDAY.md`. What
     a port finds about the compiler still comes here: a bug, a corpus or verification program, a
     `DIVERGENCES-QB45.md` or `DIVERGENCES-QB64PE.md` row, a lesson for `PORTING-PDS.md`. Civil War Strategy
     as this repo's own test target (`tests\programs\civil-war-strategy`, `screen\g01`–`g12`) stays here.
3. **Code from other projects**: in `docs\rules\other-projects.md`, imported here:

@docs/rules/other-projects.md

4. **The panel, and how effort is counted**: in `docs\rules\panel.md`, imported here:

@docs/rules/panel.md

5. **Text with backslashes goes through the Edit/Write tools or a script file, never through the shell.** That
   covers Windows paths (`studies\archive\19`), C or Python escapes (`\\`, `\n`) and anything else containing `\`. Do not
   pass it in a heredoc, inline `python -c`/`python - <<EOF`, `sed` or `printf` in the Bash tool, which collapses
   `\\` to `\`. Python then reads `\1`, `\v` or `\r` as control characters. If a shell edit with backslashes
   happened anyway, scan the touched files for bytes 0x00–0x1F (other than tab, LF and the CR of CRLF) before
   moving on.
   **Enforced by a hook** (`tools\hooks\guard_tool.py`, 2026-11-09). It refuses a Bash command with a backslash
   in a heredoc's body, or in a command that runs `python -c`, `perl -e`, `printf` or `echo -e`, or a `sed` or
   `awk` that writes a file. A `sed` or `awk` that only reads may take a backslash.
6. **Testing**: in `docs\rules\testing.md`, imported here:

@docs/rules/testing.md

7. **Documents: what is read when, and when the paperwork is done**: in `docs\rules\documents.md`, imported
   here. **When a merge into `main` starts, use the skill `release`** (`.claude\skills\release\SKILL.md`):
   it holds the version question, the review of QB64pe's new commits, and the release, in order (user,
   2026-12-06).

@docs/rules/documents.md

8. **Where QB64pe's own result depends on the machine, do not build to match it bit for bit** (`studies\35` §3
    item 4, user, 2026-10-18). When the old compiler's value comes from the CPU or the libraries `qb64pe.exe` was
    built with (x87 instructions, the C runtime's math), take a well-defined value (correctly rounded, as D-026)
    with a `DIVERGENCES-QB64PE.md` row, and say so in the design in a paragraph, not a module. The fidelity already built
    (the software `_FLOAT`, the certification of the math constants) stays; this rule does not remove it.
9. **American English spelling in new text**, 10. **write plainly and specifically**, 14. **keep diffs
    small**, and 19. **no profanity**: in `docs\rules\writing.md`, imported here:

@docs/rules/writing.md

11. **OpenSpec is for changes that need a design**: in `docs\rules\openspec.md`, imported here:

@docs/rules/openspec.md

12. **A new branch tracks itself, never `main`**, 13. **check what is staged every time**, and 18. **work is
    handed over in the repo's own checkout**: in `docs\rules\git.md`, imported here:

@docs/rules/git.md

14. **Keep diffs small; do not churn**: in `docs\rules\writing.md`, with rules 9 and 10.
15. **What Claude wrote is not the user's ruling**, and 17. **check outside facts**: in `docs\rules\sources.md`,
    imported here:

@docs/rules/sources.md

16. **A code change updates the language reference in the same change** (user, 2026-11-14). This holds for a
    direct change, an OpenSpec change and a bug fix alike.
    - When the change alters what the reference says, edit the hand-written page: the word's page in
      `docs\reference\entries\`, or a chapter in `docs\reference\chapters\`. A new word gets its page from
      `tools\reference\reference.py skeleton <WORD>`.
    - Then run `reference.py render` and `reference.py --check` (`tools\reference\README.md`). The files that
      say "do not edit" are written by `render`.
    - `--check` (the `reference` step of `just quick`) finds stale generated blocks and missing sources. It does
      not find prose that the change made wrong. So read the page of each word the change touches;
      `reference.py evidence <WORD>` lists what the repository knows about it.
    - An OpenSpec change's tasks name the pages it edits.

    *Why:* rule 11 asked for the page only in a direct change (user, 2026-11-14).
17. **Check outside facts that a recommendation rests on**: in `docs\rules\sources.md`, with rule 15.
18. **Work is handed over in the repo's own checkout, one branch at a time**: in `docs\rules\git.md`, with
    rules 12 and 13.
19. **No profanity, and profanity found in the repo is removed**: in `docs\rules\writing.md`, with rules 9,
    10 and 14.
20. **New functionality is not held to QB64pe compatibility** (user, 2026-12-08). QB64pe parity is reached.
    Old programs keep it: one QB64pe 4.7.0 accepts, built without the modern settings, behaves as there. New
    features, tools and libraries use extensions freely. Never count "QB64pe rejects it" or "it no longer
    builds with QB64pe" as a cost or a reason against a design, in a study, a panel or a reply. Compatibility
    that comes for free may be mentioned as a plus. This holds in every repo (`DECISIONS.md`, 2026-12-08).
    *Why:* Claude kept pushing QB64pe compatibility for new work, for example in the form builder study (user:
    "you are annoying about this always pushing QB64pe compatibility for new functionality").
    **Nor is the design of the edition `next` shaped by moving old programs over** (user, 2026-12-13). Design
    `next` as the modern language should be. Never count "existing programs would have to change" as a cost
    there, and never add a rule or a word to `next` only to ease the move. A tool that moves a program over
    may be offered beside the design, not inside it.
    *Why:* Claude proposed `BYVAL` and read-only parameters for `next` to protect programs written for
    by-reference parameters (user: "I don't care about migration when we are doing next").
21. **Python code gets docstrings** (user, 2026-12-09). Every Python module, class, function and method
    that Claude writes or edits gets a docstring: tests, nested helpers and names starting with `_`
    included. One line saying what it does is enough. This holds in every repo.
    *Why:* the editor's Pylint kept flagging missing docstrings (`missing-module-docstring`,
    `missing-class-docstring`, `missing-function-docstring`) in new code, for example in the website's
    `tests\test_build.py`.
22. **Where this project's own runtime code goes** (user, 2026-12-10).
    - Code that libqb's own functions call goes in libqb, in files named `qb64rust-*`, never into QB64pe's
      files. Example: the UTF-8 decoder `qb64rust-utf8.cpp`, which the screen code calls.
    - Code that only generated programs call goes in `crates\codegen-cpp\src\<feature>_rt.h`, which the code
      generator writes into a program only when the program uses the feature. Examples: `enum_rt.h`,
      `collections_rt.h`, `text_rt.h`.
    - Code both need goes in libqb, and the `_rt.h` header calls it, as `text_rt.h` calls the decoder. Never
      two copies.

    *Why:* a program that does not use a feature then gets none of its code, and a change to an `_rt.h` header
    leaves libqb's objects, and so every other program's pass key, as they were.
23. **A review is of the repo the conversation is working in** (user, 2026-12-12). "Review changes" and
    the like mean the changes of the repo the session has been working in. A file the editor shows as
    open or selected is attached by the editor on its own, and does not say which repo to review. When
    in doubt, ask. This holds in every repo.
    *Why:* on 2026-12-12, after work on Civil War Strategy, Claude reviewed QB64Rust's staged changes
    because a QB64Rust file was open in the editor.
24. **No talk of 1.0 until the user starts it** (user, 2026-12-20). Versions stay 0.x and go on as 0.10.0,
    0.11.0 and so on; dozens more releases are expected before 1.0.0.
    - Never propose, plan toward or promise 1.0.0: not at a release, nor in a study, `STATUS.md`, a
      changelog, a README or the website.
    - Never call the project stable or production-ready.
    - 1.0.0 comes only after a review of its own, which the user starts.

    *Why:* the user: "we should make super duper sure before releasing 1.0.0, I expect us to go through
    dozens more releases, e.g. 0.50.0, etc. before we are ready for 1.0".

## Project decisions

The decision log is **`docs\DECISIONS.md`** (one dated row per decision, oldest first; moved out of this file on
2026-10-07). When the user decides something, add a row there and put the details in the document it names; a minor
row (document arrangement, a change archived, a one-time exception) goes to `DECISIONS-SMALL.md` instead.
The first expert panel's recommendations R1–R13: `studies\00` §2 (the panel itself archived in `studies\archive\07-expert-panel.md`). Open questions: `STATUS.md`.

## Layout

Where things are: **`docs\LAYOUT.md`**, one row per file or folder. Read it when looking for something; update its row
when a file or folder is added, moved or changes purpose.

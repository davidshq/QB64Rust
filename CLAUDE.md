# Project rules for Claude

This file is the authoritative place for rules in this project; the decision log is `docs\DECISIONS.md`. Claude's
private memory may hold a copy of rules, but never the only copy.

**The project's documents are in `docs\`**, all but `README.md` and this file. 

A document named without a folder (`STATUS.md`, `DECISIONS.md`, `SOMEDAY.md`, …), here or anywhere in the repo, is the one in `docs\`.
In the same way, `studies\` (as in `studies\00` or `studies\archive\31`) is `docs\studies\`.

**Start each session by reading `docs\STATUS.md`** (current phase and next steps). **Read `docs\DECISIONS.md` before
changing direction, design or scope.**

## Explicit Human Rules
1. **Never stage or unstage files, stash or unstash.** 
  - That covers `git add`, `git rm --cached`, `git reset`, `git restore --staged`, `git stash`, and `git commit -a` / `git commit <paths>` (they stage implicitly).
  - **One exception: move or rename a tracked file with `git mv`**, never a plain `mv`, so that git keeps it as a
   rename and its history follows.
  - Never change what the user has staged.
  - **Enforced by a hook** (`tools\hooks\guard_tool.py`, `.claude\settings.json`, 2026-10-31): staging, stashing,
   resetting and a plain `mv`/`rm` of a tracked file are refused before they run. A refusal is not an error to work
   around: do what its message says.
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
   - **This repo (`QB64Rust`) is the project.** Paths in this file are relative to it. The parent folder (`..`)
     has symlinks `CLAUDE.md`, `SOMEDAY.md` (to `docs\SOMEDAY.md`) and `studies` (to `docs\studies`) pointing here, so sessions started
     in the parent see the same files; edit the real files here, not copies.
   - **`<qb64contain>` is `..\..\qb64contain`**, beside the parent folder, not the parent itself.
   - **QB 4.5 is in `..\qb45\install`**, in the parent folder beside `pds71`. `tools\qb45\qb45.py` finds it
     there by default (`tools\qb45\README.md`).
   - **`..\QB64pe\` is a read-only reference clone.** Do not modify it. Study notes and design documents go in
     `docs\studies\`.
   - **`..\QB64pe-latest\` is a second clone, of upstream's `main`** (`QB64-Phoenix-Edition/QB64pe`, cloned
     2026-11-02 at `8070eebd2`). It shows what upstream has fixed since the reference. It is not the parity
     target: tools and recordings use `..\QB64pe\` at `16f629784e`. Pull it to update it; change nothing else.
   - **`..\qbjs\` is our fork of QBJS** (`davidshq-contribute/qbjs`, forked from `boxgaming/qbjs` on
     2026-11-16 at `1589a46`). Its remote `origin` is the fork and `upstream` is `boxgaming/qbjs`. Work goes on a
     branch of the fork, never on `main`; push and open pull requests only when the user asks.
   - **`..\qb64rust-website\` is the website's source**, a repo of its own (user, 2026-11-26;
     `DECISIONS.md`). Its build reads this repo's `docs\` at a release tag.
   - **`..\emsdk\` is the Emscripten SDK** for the wasm target. Release
     7.0.0 was installed there with `emsdk install` and `emsdk activate`. Builds find it through `QB64RUST_EMSDK_ROOT` or `--emsdk-root`.
     Change its release only in a change of its own.
   - **Never save anything to memory only.** Any rule, decision or fact worth keeping goes into this repo (this
     file, `DECISIONS.md`, or `studies\`). Memory may hold a pointer or copy in addition.
   - **A game port's records go in the game's repo, not here** (user, 2026-11-06). The games are
     `..\world-war-2`, `..\civil-war-battleset`, `..\civil-war-strategy` and `..\wars-of-napoleon`. A port's
     plan or study, its decisions, its status, its to-do items and its someday ideas go in the game's `docs\`
     or `TODO.md`. They do not go in this repo's `studies\`, `DECISIONS.md`, `STATUS.md` or `SOMEDAY.md`. What
     a port finds about the compiler still comes here: a bug, a corpus or verification program, a
     `DIVERGENCES-QB45.md` or `DIVERGENCES-QB64PE.md` row, a lesson for `PORTING-PDS.md`. Civil War Strategy
     as this repo's own test target (`tests\programs\civil-war-strategy`, `screen\g01`–`g12`) stays here.
3. **Code from other projects.** Three tiers:
   - **`qb64pe-vscode` (community extension): reference only, nothing copied.** No code, grammar, snippets,
     language configuration, help text or fixtures. Reading it to see how a problem was approached is fine.
     *Why:* not ours; licence of parts of its pipeline unchecked; its regex-based checks follow a different design
     from ours (they can flag code the compiler accepts).
   - **FreeBASIC (`..\FreeBASIC`): reference only, nothing copied.** Same terms as `qb64pe-vscode`; this covers
     its compiler, runtime, tests and manual. *Why:* compiler GPL v2+, runtime LGPL v2+, manual FDL (user,
     2026-10-03).
   - **`vscode-qb64fresh` and QB64Fresh (the user's own MIT code): not a base, but small pieces may be taken.**
     Neither is imported or built on (decisions in `DECISIONS.md`: the extension is written fresh; QB64Fresh's
     front end and IR are unsound). A self-contained helper, test, grammar fragment or fixture may be copied when
     it saves time, provided it is read in full, fits the design here, and anything it asserts about QB64pe is
     checked against `qb64pe.exe`. QB64Fresh's `runtime_comparison` BASIC programs are taken as test inputs.
   - **QBJS (`..\qbjs`, MIT): a fork we change and contribute back.** Changes are made in the fork, in QBJS's
     own style, and offered upstream. No QBJS code is copied into this repo. Whether a QBJS target may fetch or
     ship QBJS is not decided (`studies\51`); `studies\52` §4 question 2 asks the same about libraries.
4. **The panel, and how effort is counted.**
   - **"The panel"** means a review by these roles: a pragmatic engineer, a QB64 engineer, a compiler/languages
     engineer, a Rust engineer, a test engineer, and any other role Claude thinks fits the topic (name the extra
     roles and say why). The panel is role-played inline; it is not a set of subagents (rule 1) (user,
     2026-10-03). **When a decision is put to the user, the panel's view comes with it**, unasked, with its
     recommendation (user: "always give the panel thoughts", 2026-10-26).
   - **Count effort in Claude's time, not a person's**, in the panel and everywhere else. When weighing whether
     something is worth doing (a recommendation, a plan, a panel review, "now or later"), estimate how long Claude
     takes to write and check it, not how long an engineer would. Work that is a day for a person is often minutes
     here, so "not worth the effort", "not used often enough to repay the work" and "wait until it next needs a
     change" are not reasons by themselves. What still counts: a risk to correctness, a cost that stays (more code
     to maintain, disk, CI time), machine time of a run, the user's time (reading, deciding, staging), and scope
     the user has not asked for. Say which of these applies, or recommend doing it.
   - **A run's machine time is the user's time** (user, 2026-11-18). The user waits for its result, and
     the suites VM can do nothing else meanwhile. So never call a run cheap because only a machine runs it.
     Size each run to what the change can touch: the smallest set that would show what could break,
     never the size of the last run by habit. Before a run of more than a few minutes, say how long it
     will take and why that size.
5. **Text with backslashes goes through the Edit/Write tools or a script file, never through the shell.** That
   covers Windows paths (`studies\archive\19`), C or Python escapes (`\\`, `\n`) and anything else containing `\`. Do not
   pass it in a heredoc, inline `python -c`/`python - <<EOF`, `sed` or `printf` in the Bash tool, which collapses
   `\\` to `\`. Python then reads `\1`, `\v` or `\r` as control characters. If a shell edit with backslashes
   happened anyway, scan the touched files for bytes 0x00–0x1F (other than tab, LF and the CR of CRLF) before
   moving on.
   **Enforced by a hook** (`tools\hooks\guard_tool.py`, 2026-11-09). It refuses a Bash command with a backslash
   in a heredoc's body, or in a command that runs `python -c`, `perl -e`, `printf` or `echo -e`, or a `sed` or
   `awk` that writes a file. A `sed` or `awk` that only reads may take a backslash.
6. **Testing.** Run `cargo test -p <crate>` on what you touched while working. Run `just quick` in the background
   before handing over files to stage, and say what ran, what stood and why. `just full` runs in a worktree of the
   commit, started by the user; `just merge` there before a merge into `main`. Read a run's output from its log; never start a run again to read it.
   - **Large runs go in the suites VM, not on the host** (user, 2026-11-05). A large run is a whole suite, a
     whole verification family, or more than about 20 programs, by `check` or by calling
     `tools\legacy_tests\run_legacy_tests.py` directly. Run it with `check full` or `check <step> --where vm`, so
     that `suites.ps1` takes it to `qb64rust-suites`. A step named alone without `--where vm` runs on the host.
     If the run cannot be done there (an option `check` does not pass, such as `--trace-values`), ask the user
     first. On the host stay `cargo test -p`, `just quick` and a few programs named one by one.
     One exception: runs in a browser of the wasm target (`tools\wasm\browser.mjs`) may be large on the host,
     since the VM has no Chrome and the launcher opens no window and no port (user, 2026-11-21).
   - **Never run a program on the host that can make Windows ask the user something.** This covers network
     programs: one that opens a port makes Windows Defender Firewall ask for permission, and every new build is a
     new executable, so it asks again. These are the programs whose `.external` sidecar starts with `network:`
     (for example `s141_tcp_loopback` and `v63_d1_statuscode_closed`). The runner skips them on a Windows host
     and runs them in the suites VM (`QB64RUST_ALLOW_NETWORK=1`, set by `check`). Claude never sets that
     variable on the host; the user may, for example to record network programs with `qb64pe`. A new program
     that calls `_OPENHOST` or `_OPENCLIENT` needs the sidecar; `inputs::network_programs_are_marked` checks it.
     One exception: a program that listens on `127.0.0.1` only, such as `qb64rust serve` and its test
     `serve_answers_on_the_loopback_address`, may run on the host: Windows asked nothing when one did (user's
     answer, 2026-11-25; `DECISIONS.md`).
   - **A game port's own `tests\play.py` is not such a run** (user, 2026-11-06; D7 of Civil War Battleset's `docs\port-study.md`). The scripts of
     World War 2 and Civil War Battleset run on the host, on a desktop of their own that the user never sees,
     with `--jobs 4`. They open no window and run no network program.
   - **The hidden desktop does not hide `SHELL`.** A program that runs `SHELL` starts a `cmd.exe`, and its
     console window shows on the user's desktop. So a game port's scripts may run on the host only when no
     `SHELL` can run under them (a hook in the port's `SCRIPT.BM`, or `SHELL _HIDE`). Before a long run, check
     it with one script on the host that reaches a `SHELL`. The same check goes for any other program run on
     the host that may start a child process.
     *Why:* on 2026-11-06 Civil War Battleset's `make_scripts.py` and `play.py record` ran for about two and a
     half hours on the host. Nearly every battle ends in `SHELL "copy maxskors temp.$$$"`, and each one flashed a
     terminal window at the user while they worked (user: "they seem to [open terminal windows]").
   - **A program left running comes from a build folder of its own** (user, 2026-11-29). A session that
     leaves `qb64rust serve`, `qb64rust lsp` or any other build of this repo running in the background builds
     it with `CARGO_TARGET_DIR=target/claude-<name>`, or runs a copy, never from `target\debug` or
     `target\release`. Windows does not let cargo replace a running `.exe`, so the build of every other
     session and of `check` fails ("failed to remove file … Access is denied"). `check` moves such a file
     aside before cargo runs (`free_running_builds` in `tools\check\check.py`), but a bare `cargo test` does not.
     *Why:* on 2026-11-29 a session's `target\debug\qb64rust.exe serve cws.bas --open` stayed running, and
     `nextest` and `lists` failed in two runs of `just quick`.
   *Why:* on 2026-11-05 a session ran the whole corpus and two verification families on the host with
   `--trace-values`, eight jobs at once, while the user was working; network programs ask the user to allow them
   through the firewall (user: "that seems stupid").

7. **Documents: what is read when, and when the paperwork is done.**
   - **`studies\archive\` is read only when needed**: when a live document points there for a fact or a reason the
     task in hand needs, or when the user asks. It is not read to get oriented, and its files are never edited
     (paths inside them may be out of date). A study keeps its number when it is archived: a `studies\NN` that is
     not in `studies\` is in `studies\archive\`. A study is archived once its recommendations are all
     decided and built, so that what came of it lives in `DECISIONS.md` or this file; a study of the
     old system stays active while a milestone still needs it, and a review stays active while the user has not
     answered it. *Why:* by 2026-10-18 `studies\` held 32 documents, two thirds of them reviews whose outcomes were
     already recorded elsewhere (user, 2026-10-18).
   - **What is completed moves to the archive when it is completed** (user, 2026-11-13). This holds for every
     document in this repo and in the game repos. The archive is `studies\archive\` for a study here, and
     `docs\archived\` elsewhere (a game's repo, or this repo's `docs\`).
     - **A game's repo has one archive file, `docs\archived\devnotes-completed.md`** (user, 2026-11-27). No
       new file is made in the archive. A finished document, or the finished part of one, becomes a section
       of it: `## <title>`, its own headings one level down, and a line saying where it came from.
     - **This repo's `docs\archived\` keeps its `<name>-completed.md` files** (`SOMEDAY-completed.md`,
       `UPSTREAM-completed.md`) until the user decides whether it follows the one-file rule (`DECISIONS.md`
       2026-11-27). A finished part of a document here goes to its own `<name>-completed.md`.
     - A document that is all completed moves into its section whole, and its file is deleted.
     - When only part is completed, that part moves to its section, under the same headings. Example:
       `docs\code-smells-review.md` keeps its open items, and the section "Code smells review: completed
       items" holds the done ones. Each names the other at its top.
     - Only what is still valuable is kept: what was wrong, why, and what was done, with its commit or its
       record row. Text that only repeats another record is cut.
     - A numbered study still moves whole to `studies\archive\`, with `git mv`.
     - What stays out is what is still open or still in use: a step not done, a question not answered, a rule
       that new work still follows, a reference that describes the code as it is now.
     - What moves: a step or phase that is done, an answered question, a finished review's findings and its
       record of what was built, a survey or measurement that only served a step now done.
     - A `TODO.md` item that is done is still removed, not archived, as a `TODO.md` says at its top; its
       record is the commit.

     *Why:* only what is relevant should be out and about, and everything else in the archive (user,
     2026-11-13). One file, because a file per finished document multiplied the files (user, 2026-11-27).
   - **The paperwork around a change goes at the merge cadence, not per change** (`studies\35` §3 item 3, user,
     2026-10-18). The end of a change asks the user nothing about the behaviours it kept QB64pe's way: each is a row
     in `SOMEDAY.md`'s "QB64pe behaviours to review" and stays silent until the user asks for them. Reviews, and
     the edits of `STATUS.md` beyond its "Next" and known bugs, come once per merge into
     `main`. `studies\00` §5 takes no new facts: a fact measured from now on lives in its family's recorded output,
     with the family's line in `verification\README.md` saying what it shows; a change's `design.md` names the
     programs it rests on. *Why:* every change ended with rulings to ask for, and `studies\00` §5 had grown to about
     3,000 lines that no session reads whole (`studies\35` §2).
   - **Upstream's new commits are reviewed at each merge into `main`** (user, 2026-11-12). Pull
     `..\QB64pe-latest` and read every commit since the one `STATUS.md` names as last reviewed. Give each commit
     one result: already the same here, wanted (a `SOMEDAY.md` row that names the commit), or not relevant.
     Then update the commit named in `STATUS.md`. Add the wanted commits to the table of `UPSTREAM-REVIEW.md`,
     and move the finished review to `docs\archived\UPSTREAM-REVIEW-completed.md`. When a wanted commit is
     taken, remove its row from that table (user, 2026-11-29).
   - **The version is asked about and set when a merge into `main` starts, before the merge itself** (user,
     2026-11-30). When the merge process begins, before `just merge`, Claude asks the user which version the
     merge brings. Then, without being asked again, Claude sets the version in `Cargo.toml`,
     `vscode\package.json` and `vscode\package-lock.json`, and
     refreshes `Cargo.lock` and `fuzz\Cargo.lock`. The "Unreleased" section of `CHANGELOG.md` and of
     `vscode\CHANGELOG.md` gets the version's heading. Then Claude says so, and the user stages. *Why:* on
     2026-11-30 the user decided on 0.4.0 and the merge into `main` was done, and `package.json` still said
     0.3.0, because the plan put the change at a later step and Claude waited (user: "you should be auto doing
     this", then "you need to ask about the version, it should occur when we are starting the merge process
     (before merge begins)").
8. **Where QB64pe's own result depends on the machine, do not build to match it bit for bit** (`studies\35` §3
    item 4, user, 2026-10-18). When the old compiler's value comes from the CPU or the libraries `qb64pe.exe` was
    built with (x87 instructions, the C runtime's math), take a well-defined value (correctly rounded, as D-026)
    with a `DIVERGENCES-QB64PE.md` row, and say so in the design in a paragraph, not a module. The fidelity already built
    (the software `_FLOAT`, the certification of the math constants) stays; this rule does not remove it.
9. **American English spelling in new text** (user, 2026-10-28): "license", "behavior", "color", "-ize". This
    covers new prose, comments, identifiers, messages and file names, and any line already being edited for
    another reason. Existing text is not swept to change its spelling; that is a `SOMEDAY.md` row. Text copied
    from elsewhere (upstream files, licenses, recorded outputs) keeps its own spelling.
10. **Write plainly and specifically** (user, 2026-11-02). The reader is technical but may not have the context.
    - Use short sentences with one idea each. About 25 words at most is a rule of thumb, not a limit.
    - Say what happened or what is meant first. Put references (`D7`, a `DECISIONS.md` row, a study number) after
      it, never in place of it.
    - Keep the specifics: file names, program names, line numbers, counts, exact messages. Plain means clear, not
      general. "18 programs where we report the error at the SUB line" beats both "some exceptions" and
      "18 rows (D5)".
    - Use normal word order and common words. Avoid chains of parentheses and semicolons.
    - Never write "upstream" alone: name the project, such as "QB64pe's new commits" or "upstream QBJS"
      (user, 2026-11-21). Several projects here have an upstream.
    - Commit messages: a subject of about 50 characters that completes "If applied, this commit will …", and a
      body wrapped at 72 characters that says what changed and why.

    This covers new text: documents, comments, commit messages and replies. Existing text is rewritten when it
    is next edited for another reason, not in a sweep (only the sentence being fixed, rule 14).
    *Why:* the project's documents grew dense and hard to read, and each session copied that style (user,
    2026-11-02). The rule asks for specifics so that plain writing does not turn vague (plain-language guidance:
    clarity and precision go together).
11. **OpenSpec is for changes that need a design** (user, 2026-11-02). Use an OpenSpec change when a change has
    an open design question, spans several crates or sessions, or adds a mechanism (a tool, a test kind, a
    runtime part). Otherwise build directly: one measured behavior, small code, no open question. A direct change
    still gets its usual records:
    - a `DECISIONS.md` row, and a `DIVERGENCES-QB64PE.md` row if it differs from QB64pe;
    - the merged spec under `openspec\specs\` edited in place, so that it never says the opposite of the code;
    - the word's page of the language reference (`docs\reference\entries\`) edited with the spec, then
      `tools\reference\reference.py render` (`tools\reference\README.md`);
    - its tests, including recorded programs for the behavior, not only unit tests.

    *Why:* a change's proposal, design and tasks cost the user reading time, and for a small change the
    `DECISIONS.md` row and the spec edit carry the same facts. Examples built directly: the 40-character limit on
    names and `_BIT` parameters (2026-11-02).
12. **A new branch tracks itself, never `main`** (2026-11-07).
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
14. **Keep diffs small; do not churn** (user, 2026-11-09). Updating a document means fixing what is wrong or
    missing. Correct text stays as it is, even if it could be worded better. The goal is the smallest diff that
    makes the document right.
    - This limits rules 9 and 10: "rewritten when next edited" covers only the sentence being fixed, not its
      paragraph or section.
    - The same goes for code: change what the task needs, not the code around it.
    *Why:* small diffs cost the user less time to read and stage (user: "don't change prose for the fun of it.
    smaller diffs are desired", 2026-11-09).
15. **What Claude wrote is not the user's ruling, and a rule in the way is asked about** (user, 2026-11-13).
    - Before giving a record as a reason, check who decided it. A line marked `(user, date)` is the user's.
      A recommendation, a panel view, an "as built" or a README sentence that Claude wrote is not. Say
      "I wrote this on <date>", never "it was decided".
    - Check that the record is current. Read the repo it describes, its branch and its latest commits, not
      a copy or a summary of it.
    - When a rule or an earlier decision stands against what the user now asks, or against the better
      design, follow the rule and ask. Name the rule, its date and who made it, and say why it may not
      fit. Do not drop the option without saying so, and do not override the rule.
    - Meanwhile do the work that is the same under either answer.

    *Why:* on 2026-11-13 Claude advised building a scenario menu in `pretzel-wargames` because the Civil War
    Strategy port "changes as little as possible" and "decided to keep `ALTMAP.BAT`". Both were Claude's own
    words: a README sentence and a study's recommendation. Claude had read a copy of 2026-11-10, while the
    port had been under modernization since 2026-11-11 (user: "You write shit and then assume its fact").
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
17. **Check outside facts that a recommendation rests on; do not rely on memory alone** (user, 2026-11-16).
    - This covers claims about other languages, libraries, tools, standards and their history, when they
      are given as reasons or comparisons. Examples: what a Rust crate's attribute is called, when C++ adopted
      a feature, what Go's standard library does.
    - Check them in the official documentation, the source, or a proposal or release note, with a web search
      or fetch. Name the source beside the claim.
    - Facts about this project's code are checked in the code (rule 15), not here.
    - Not every passing remark needs a source. A well-known basic fact that no recommendation depends on
      may stand. When in doubt, check.
    - A claim that could not be checked is marked as unchecked, and the reply says why.

    *Why:* on 2026-11-16 a comparison of Rust's and Go's reflection and macros named crates, attributes and
    a C++26 vote from memory, with only a note that they were unchecked (user: "I don't like when you rely
    only on your own knowledge").
18. **Work is handed over in the repo's own checkout, one branch at a time** (user, 2026-11-18). This
    holds for every repo: this one, the game repos and `..\qbjs`.
    - The user stages and commits in the repo's main folder, never in a worktree.
    - Work Claude did in a worktree (such as `..\qbjs-wt\<name>`, made while another branch waited) is
      brought into the main folder only after the branch before it is committed. Check out its branch
      there, move the changes over with a plain `git apply` (never `-3` or `--index`, which stage), and
      remove the worktree. Then say it is ready, and bring in the next one only after it is committed.
    - Before switching the main folder to another branch, check that no run is about to copy it.
      `tools\winvm\game.ps1` copies the game and each `-With` folder at the start of each run.
    - This is about handing work over. A worktree the user makes to test a commit (`just full`) is not
      affected.

    *Why:* on 2026-11-18 three QBJS fixes waited in three worktrees, where the user could not stage
    and commit them one by one.

## Project decisions

The decision log is **`docs\DECISIONS.md`** (one dated row per decision, oldest first; moved out of this file on
2026-10-07). When the user decides something, add a row there and put the details in the document it names; a minor
row (document arrangement, a change archived, a one-time exception) goes to `DECISIONS-SMALL.md` instead.
The first expert panel's recommendations R1–R13: `studies\00` §2 (the panel itself archived in `studies\archive\07-expert-panel.md`). Open questions: `STATUS.md`.

## Layout

Where things are: **`docs\LAYOUT.md`**, one row per file or folder. Read it when looking for something; update its row
when a file or folder is added, moved or changes purpose.

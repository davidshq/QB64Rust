# Rules: testing

Part of the project rules. `AGENTS.md` imports this file; the number is its working rule's number.

6. **Testing.** Run `cargo test -p <crate>` on what you touched while working. Run `just quick` in the background
   before handing over files to stage, and say what ran, what stood and why. `just full` runs in a worktree of the
   commit, and `just merge` there before a merge into `main`; Claude starts both, after saying how long the
   run will take (user, 2026-12-06). `just merge` needs no `just full` before it: it runs every step of `full`
   again, so the commit a merge tests gets `merge` alone (user, 2026-12-09). A merge uses the pass cache,
   so it builds and runs only the programs a change can affect. The uncached run, `just merge --force`, is
   due when `check` says so: a whole suite with none, or its last one more than 30 days old. Claude then
   proposes it for after the release, at a time the user does not need the machine. When no whole suite has
   a date, no uncached run is on record, and the merge itself is run with `--force` (OpenSpec change
   `merge-pass-cache`). Read a run's output from its log;
   never start a run again to read it.
   - **Large runs go once, at the end of a change, not at each step** (user, 2026-12-12).
     - Within one OpenSpec change, or one branch's series of commits, a large run happens once, in the last
       step. A large run means a whole suite, a run in the suites VM, or `check full`.
     - A step is checked with fast checks aimed at what it changed: `cargo test -p`, the unit tests of the
       code it touched, a CLI test, `llvm-nm`, a few named programs on the host where safe, and `just quick`
       before handover.
     - A large run comes earlier only when one of these holds:
       1. The next step depends on a result that only that run can show.
       2. The step changes what a program does, not just where code lives, and the fast checks cannot see
          the change.
       3. The user asks.
     - When writing a change's tasks, put the large run only in the last group. Each earlier step's check
       lists the fast checks.
     - Before proposing a large run mid-change, say which of 1 to 3 holds. If none does, don't propose it.

     *Why:* on 2026-12-12 Claude proposed a 24-minute verification run in the VM after step 3 of
     `libqb-flags-out`, a move of unchanged code. Its unit tests and link tests had already passed, and step 5
     ran `check full` anyway (user: "it feels silly to run it multiple times during a single spec").
   - **No extra `just merge` or `just full`: a change's large run is the next one that happens anyway**
     (user, 2026-12-16).
     - `just merge` runs at a merge into `main`, and only then. A branch that is not being merged gets no
       `merge` and no `full` of its own. Its large run is the next merge's, and its tasks say "at the next
       merge into `main`", never "after the commit".
     - Before proposing any large run, look at what ran last: the records in `target\check\` and a run in
       another worktree. A run of that size that just ended is not repeated.
     - A task Claude wrote is not a reason to run something (rule 15). Check it against these rules first.
     - A change to the test tools is checked by their unit tests. Running a real step to watch the change
       work (`check cli` with a scratch edit, a five-program run) is extra: propose it with its time, and
       run it only if the user says yes.

     *Why:* on 2026-12-16 Claude proposed `just merge --force` (3 h 10 min) for `merge-pass-cache` right
     after a `just merge` had ended, on a branch not being merged, because its own task list said so. Before
     that it ran a 15-minute `check cli` and a five-program run that the unit tests already covered (user:
     "stop doing this stupid running tests too much").
   - **A failure that passes when run again alone, and did not crash, needs nothing** (user, 2026-12-08): the
     runner already forgives it, so listing or troubleshooting it only costs the user's time. Claude does not list
     it as flaky, propose troubleshooting it, or add it to a known list; it is reported in one line with the run's
     result. What still needs attention: a failure that also fails alone, a crash (even one that passes alone),
     and a failure that makes the run fail.
   - **A merge can run on GitHub's runners instead** (user, 2026-12-20): the workflow `merge.yml`, started
     and fetched as the skill `release` says in section 6, which asks GitHub or local first. A merge on
     GitHub puts no limit on runs on the host, and the rule below does not apply to it (OpenSpec change
     `merge-on-github`).
   - **While `just full` or `just merge` runs, runs on the host stay small** (user, 2026-12-09): `cargo test -p`,
     one tool's unit tests, or one program. No `just quick`. The suites VM and WSL share the host's 8 cores, and
     a run beside them makes their programs miss their timeouts. A `check` started meanwhile prints a note
     naming the run in the other worktree. Files are then handed over to stage without `just quick`: say that
     it has not run, and run it when the merge has ended.
     *Why:* on 2026-12-09 two runs of `just quick` beside a merge doubled `verification-whole` (1,421 s to
     2,870 s) and failed it and `community` on timeouts.
   - **Only one session runs heavy work on the host at a time** (user, 2026-12-22). Heavy work means a whole
     `cargo test`, `just quick`, a release build, an installer's compression, or a Windows Sandbox or other VM.
     This holds across sessions and repos: before starting heavy work, check that no other session's is
     running (`tasklist`, `check status`).
     - **If another session's is running, ask the user whether to stop it; never wait silently** (user,
       2026-12-22). Say what it is (its command, repo and start time), how long it has left if that is known,
       and what it holds up. Stop it only on a yes, which covers that one run. On a no, wait for it to end.
     - Work that does not need the host goes on while the question is open.
     - A script that starts heavy work later checks again when it gets there. If another session's is running
       by then, it ends and says so, and Claude asks.

     *Why:* on 2026-12-21, from about 21:38 to 21:46, two sessions ran `just quick`, a `cargo test` and
     `nextest` beside it, `ISCC.exe` at `lzma2/max` and a Windows Sandbox at once. The host stopped
     responding and had to be powered off.
   - **A run does not stop the work beside it**. While a run goes on, keep working: documents, records, the
     next task's code and its `cargo test -p`. Wait only for two things:
     - **What reads the result**: the numbers the run reports, a task's "Verify", and the host runs that the
       rule above on `just full` and `just merge` holds back.
     - **The files a run still reads or writes.** A run on the host (`cargo test`) reads the
       working tree as it goes, so do not edit the files it builds or reads while it runs, and start no
       cargo build beside it. The next bullet says when to stop the run and when to ask.
       Other files are free. A run in the suites VM reads its own copy of the tree
       once "the tree copied in" is logged, but copies its outputs back when it ends (`outputs` in
       `tools\check\steps.py`): only those files wait. A run in a worktree never touches this checkout.

     Say which steps wait on the run and why. A file edited after the run read it is not covered by its
     result: say so when handing it over.
     *Why:* on 2026-12-10 Claude left `STATUS.md`'s edit until the `libqb-coverage` run ended, though only
     its numbers needed the run (user: "can't we do the docs while the tests run?").
   - **Never wait for `just quick` before the next edit: stop it** (user, 2026-12-22).
     - When more work comes that edits files the run reads, stop the run, make the edits, and start
       `just quick` once at the end, before handing over. When the edits touch none of those files, let it run.
       The step `repo-check` reads every file and does not count here: the next `just quick` runs it again
       after any edit.
     - Stop a `just quick` this conversation started without asking. Check its process id and start time first
       (`check status` names the process), then end it with its children: `taskkill /PID <id> /T /F`.
       When the run is another session's, ask first, as the rule above on heavy work says.
     - **For any other run this conversation started, ask the user whether to stop it** (user, 2026-12-22):
       another `check` step, a `cargo test`, `just full` or `just merge`. Ask when the run holds up the next
       edit or run. Say how long it has left if that is known, and what stopping it loses. Do not wait
       silently.
     - Little is lost: steps that passed keep their result while their inputs are unchanged. The steps whose
       inputs were edited would have to run again anyway.
     - Do not start `just quick` after each small piece when the next piece is already known.

     *Why:* on 2026-12-22 Claude held back a two-line edit of `files.cpp`, and later four small fixes, until
     runs of `just quick` of 10 to 15 minutes ended (user: "don't wait"; "why do we wait? maybe we should just
     end the just quick if it is us").
   - **Measure the unit tests' coverage of libqb now and then, with the short step only** (user, 2026-12-11).
     - When a batch of new libqb unit tests is written, run `check libqb-unit-coverage` on the host. That is
       about a minute once libqb's coverage objects are built. A batch is a new test program in
       `tests\libqb\whole\`, or several new checks for one file. Run it also before a file of libqb moves.
     - Report what changed in `tests\libqb\unit-coverage.md`, and hand the file over with the tests.
     - Never start `libqb-coverage` (the three whole suites, 94 minutes in the VM) for this. Run it only
       when the user asks.
     - Not while `just full` or `just merge` runs (the rule above).
   - **Claude asks to run the IDE check when a change may have broken the IDE** (user, 2026-12-24). No layer
     runs `self-build-ide`, so nobody sees that it is due unless Claude says so.
     - Ask when a change alters what one of these does: a file in `IDE_LIBQB` (`tools\check\steps.py`); the code
       in `libqb.cpp` for the window, keyboard, mouse, text screen, clipboard, dialogs or `SHELL`; or how the
       compiler calls such a built-in. `just status` does not show the last two.
     - Do not ask for a change of comments or a move of unchanged code, nor for other compiler changes, which
       `self-build` covers.
     - Ask once, when the change is finished and before handing it over, not at each step. Say what changed that
       the IDE uses, and that the run takes about 5 minutes in the VM `qb64rust-desktop`. Run
       `just check self-build-ide` only on a yes.
     - On a no, say in the handover that it has not run. Ask again only after a further such change, or at the
       next merge into `main`.
   - **Large runs go in the suites VM, not on the host** (user, 2026-11-05). A large run is a whole suite, a
     whole verification family, or more than about 20 programs, by `check` or by calling
     `tools\legacy_tests\run_legacy_tests.py` directly. Run it with `check full` or `check <step> --where vm`, so
     that `suites.ps1` takes it to `qb64rust-suites`. A step named alone without `--where vm` runs on the host.
     If the run cannot be done there (an option `check` does not pass, such as `--trace-values`), ask the user
     first. On the host stay `cargo test -p`, `just quick` and a few programs named one by one.
     Runs in a browser of the wasm target (`tools\wasm\browser.mjs`) follow this rule too: the suites VM runs a
     page in its Microsoft Edge (user, 2026-12-11).
   - **A script of Claude's that runs beside a check is tried alone first, and never retries without a limit**
     (written by Claude on 2026-12-16, after the user asked whether a rule was needed).
     - It logs in to a test VM at most three times, 15 seconds apart. The VM locks its account for 10 minutes
       after 10 failed logins, and the check uses the same account.
     - When it fails, stop it and find out why before starting it again.

     *Why:* on 2026-12-16 an untested script that watched the suites VM retried its login every second. The
     check's own login was then refused ("The credential is invalid"), most likely because the account was locked.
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
     `tools\clean\clean.py` removes a `target\claude-*` folder two days after it was last written, unless a
     program in it is still running (user, 2026-12-01).
     *Why:* on 2026-11-29 a session's `target\debug\qb64rust.exe serve cws.bas --open` stayed running, and
     `nextest` and `lists` failed in two runs of `just quick`.
   - **A program that turns a language extension on is not a QB64pe program** (written by Claude on
     2026-12-08, after the user asked whether a rule was needed). QB64pe
     rejects every `$EXTENSIONS` line (`DIVERGENCES-QB64PE.md` D-085), and more of the language will be
     like that as extensions are added. Such a program is judged by its `diverged\` output, never by
     QB64pe's recording. When one fails with "the old compiler rejected it", its `diverged\` output or its
     D-085 sidecar is missing: add them, and do not report the rejection as a bug or a divergence to
     decide. The same holds for a program with a `$STRINGS` line, which QB64pe also rejects, with a D-094
     sidecar (OpenSpec change `utf8-strings`).
     `inputs::extension_programs_are_judged_by_their_diverged_output` checks the verification
     programs of `pass.list`.
     *Why:* on 2026-12-08 Claude reported `v85_a1_extensions_collections` as a failure needing a decision
     (user: "we know QB64pe rejects extensions: collections, you should know better").
   - **Downloads inside a Hyper-V VM or WSL on this machine can arrive corrupted: do not troubleshoot the
     network** (user, 2026-12-01). The host's own downloads work.
     - **A Hyper-V VM on the Default Switch always fails**, with `SEC_E_DECRYPT_FAILURE` from curl and from
       `Invoke-WebRequest`: 12 tries on 2026-11-05 (`DECISIONS.md`) and 5 more on 2026-11-30, with the
       adapter's offloads off too. Never download in one. The host downloads, and the file is copied in:
       `Copy-Item -ToSession`, and `qb64rust toolchain install --from-zip` for the toolchain
       (`tools\winvm\README.md`).
     - **A clean Windows that must download uses Windows Sandbox**, whose network works: the toolchain came
       down in 19 seconds there on 2026-12-01.
     - **WSL fails at times**, with `BADSIG` or "Hash Sum mismatch" from `apt-get`: on 2026-10-28 and on
       2026-11-30, while `apt-get` worked in the same distro on 2026-12-01. When it fails, stop and say so.
       Try once more later, or run the check on GitHub. Do not change WSL's network settings.
     - A download that failed for this reason is reported as not tested, never as a fault of the program.

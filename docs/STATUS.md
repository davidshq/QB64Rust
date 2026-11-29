# Status and next steps

Updated 2026-11-28, on branch `after-pr-29` (cut to its own rule by finding 2 of the ninth review,
`studies\archive\30` §2).

**This file holds the current state only**: where we are, what waits on the user, what comes next, the numbers of
the last full runs, known bugs. It holds no history. When a step is done, replace its line; do not add a paragraph
about it. **Nothing outside "Waiting on the user" asks the user anything.** Where everything else lives:

| Kind of information | Home |
|---|---|
| What a change did, task by task, and what was found on the way | the change's `tasks.md` and `design.md` under `openspec\changes\` (archived ones in `archive\`), and `git log` |
| A measured fact about the old compiler | the family's recorded output and its line in `verification\README.md`; the families up to `v45` also in `studies\00` §5 (closed to new facts, `CLAUDE.md` working rule 7) |
| A decision | `DECISIONS.md`; a decided difference from QB64pe: `DIVERGENCES-QB64PE.md` |
| What the compiler supports | the merged specs under `openspec\specs\` (an index by area: `crates\README.md`, "What the compiler supports"); how a change built it: its `design.md` |
| How to build and test it | `crates\README.md`; per test set: `tests\*\README.md` |
| Milestones | `archived\ROADMAP-COMPLETED.md` (none is open; M8, macOS, is postponed in `SOMEDAY.md`; `ROADMAP.md` was deleted on 2026-11-28) |
| History up to 2026-10-09 (what this file held before) | `studies\archive\progress-record.md` (closed) |

## Where we are

M0 to M5 are complete (`ROADMAP-COMPLETED.md`; M3 declared done at the merge of pull request 9, user, 2026-10-18,
tenth review `studies\35` §3 item 1; M4 at the merge of branch `m4-sub-gl`, user, 2026-10-24, `DECISIONS.md`, what
its list left open moved to `SOMEDAY.md`; M5, the debugger, at the merge of pull request 17, user, 2026-10-26;
M5b, the formatter and the language-server features, at the merge of pull request 18, 2026-10-26). M6, rewritten
as "the runtime without QB64pe" (`DECISIONS.md` 2026-10-28), is done, its check on a machine with no
QB64pe postponed to `SOMEDAY.md` (`DECISIONS.md` 2026-10-28): `m6-toolchain`, `m6-compiler-download`,
`fixes-switch` and `libqb-fixes` are archived. Twenty-two M3 steps are built and archived (`ROADMAP-COMPLETED.md`,
M3), the last `m3-constant-evaluation` (`4f647a9`); `test-parallel-runs` and `test-while-building` (the test
cadence of `studies\archive\32` and `studies\archive\34`, not M3 steps, `4a8d06e` and `5d3730f`) are archived too.
Every program of the corpus that the old compiler accepts compiles, and every one that can be compared passes;
Civil War Strategy compiles with no diagnostic, builds, and played for two turns from a keys file shows the same
23 screens as the old compiler's build; its scripts are whole games now, held to line coverage
(`cws-whole-game`). Upstream is at 402 of 404 (the two left are out of scope: `http/read_example`,
`const/math_funcs`); the verification families are a suite of the new compiler, 3890 programs on
`tests\verification\pass.list`. M4's first fourteen changes went into `main` through pull requests 12 to 14
(`ROADMAP-COMPLETED.md`, M4). Pull request 15 (`311c0bb`, 2026-10-25) merged branch `m4-sub-gl`, M4's last three changes (`m4-sub-gl`,
`m4-left-marked`, `m4-coverage-review`). Pull request 17 (`a81180a`, 2026-10-26) merged branch `m5`: M5's three
changes (`m5-debug-build-symbols`, `m5-dap-proxy`, `m5-debug-launch`) and `m5b-formatter`. Pull request 18
(`fa91454`, 2026-10-26) merged branch `mb5`: `m5b-format-settings` and `m5b-language-features`. Pull request 19
(`fa6de03`, 2026-10-28) merged branch `more-stuff`: `qbasic-testcases`, `m6-toolchain`, `m6-compiler-download`,
`fixes-switch`, `libqb-fixes`, the QB 4.5 oracle (`tools\qb45`) and the purpose, on `libqb-fixes`' closing runs
and the full corpus, without the rest of the full set (`DECISIONS-SMALL.md` 2026-10-28). Pull request 21
(`012ed21`, 2026-10-29) merged branch `docs-and-cuts`, the answers to `studies\38`'s last questions (`DECISIONS.md`
2026-10-28); pull request 22 (`bfd2aba`, 2026-11-01) merged branch `misc-updates`: `m7-linux`,
`basic-unit-tests`, `desktop-sandbox` and `testing-reset`. Pull request 23 (`d6d341e`, 2026-11-02) merged
branch `linux-sync-per-tree`. It holds four changes, all archived: `linux-sync-per-tree`, `check-rejudge`,
`pin-rejection-line`, and the 40-character limit on names, which was built without an OpenSpec change. It also
added `TODO.md`. Pull request 24 (`1038e38`, 2026-11-04) merged branch `more-updates`: `known-output`,
`windows-vm`, `vm-suites` and `_BIT` parameters. Pull request 25 (`3bb0d2c`, 2026-11-06) merged branch
`we-like-changes`: `value-trace`, `lints`, `test --coverage`, `toolchain install --from-zip`, the PDS 7.1
oracle, QB64pe's `-c`, `-s`, `-e` and `-p`, and fixes to the Linux steps and `tools\check`. M6 moved to
`ROADMAP-COMPLETED.md` with it. Pull request 26 (`4b1066a5`, 2026-11-07) merged branch `after-pr25`:
`eval-order-left-to-right`, the end of M7 (Linux), `TODO.md` rows 4, 6 and 7, a bare `RETURN` before `ELSE`,
the fixes for CI after pull request 25, a fix to `tools\screen` for a crash when a key is pressed during exit, and
the QB 4.5 rows Q-021 and Q-022. M7, Linux, moved to `ROADMAP-COMPLETED.md` with it. No OpenSpec change is
open. Pull request 27 (`f1a64ac0`, 2026-11-07) merged branch `after-pr26` without a `just merge` (user's choice:
one build flag and documents since pull request 26's run; CI's Rust, extension and release dry run passed). The
extension's last release is `vscode-v0.3.0` (2026-11-07), on that merge commit: the first with Linux, and the
first whose `qb64rust.exe` needs no `VCRUNTIME140.dll` (`DECISIONS.md` 2026-11-07). Pull request 28 merged on
2026-11-10. Pull request 30 (`02f74f00`, 2026-11-14) merged branch `after-pr26`: four archived changes
(`project-settings`, `language-reference`, `fuzz-front-end`, `format-statement-lines`), include files checked,
formatted and built as their program, and `just merge` passing at `02d38879`. Pull request 32 (`48649a84`,
2026-11-21) merged branch `after-pr-27-real`: the changes `wasm-console`, `wasm-pointer-width`, `wasm-window`
(W0 to W1), `vm-game-runs` and `build-output-folder`, and strings past 2 GB and 4 GB (D-066, D-067). Branch
`after-pr-28` holds nine commits since: the archived changes `call-trace` and `utf8-source`, the change
`wasm-publish` (W2, built, not archived), a library SUB and FUNCTION of one name, 18 forms QB64pe rejects now
reported as errors, the lint `pds-function`, and the hover's first sentence of a reference page. Pull request 33
(`c93c492f`) merged them; branch `after-pr-29` follows it. It holds two commits (`d16ee31f` and `bdf721e0`,
2026-11-28): the change `project-init` (built, not archived), six editor rows of `SOMEDAY.md`, key presses and
sound on a wasm page, the lints `never-set` and `single-fraction`, web folders that no longer name the folder
they were built in, and on Windows a window of the screen's size in pixels at any display scale (D-079).

## Waiting on the user

Oldest first. Each line names where the details are. A question is never accepted by default; one left open is
put again at the next merge into `main`. Not on this list: `SOMEDAY.md`'s "QB64pe behaviours to review", the
questionable behaviours each change kept QB64pe's way, which stay silent until the user asks for them (`CLAUDE.md`
working rule 7).

1. **The review of the next big wins** (`studies\47`, 2026-11-09), section 8. "First outside users" is not a
   milestone (`DECISIONS.md` 2026-11-26). Language extensions
   are allowed behind a switch (`DECISIONS.md` 2026-11-11), and its shape is decided: one per feature, with
   groups, declared per file with a default in `qb64rust.toml`, plain keywords (`DECISIONS.md` 2026-11-18). Which extension comes first is still
   open (`studies\48` §5 recommends an order).
2. **QB64 library collections and libraries per project** (`studies\50`, 2026-11-15), section 7: whether
   dependencies per project in `qb64rust.toml` are the next change for libraries, and the syntax for naming a
   library.
3. **A standard library** (`studies\52`, 2026-11-16, split out of `studies\50`), section 4: whether to have one and in
   which form, and whether others' code may be shipped or fetched.
4. **Libraries of other languages** (`studies\53`, 2026-11-17), section 8: whether a built program may need a
   Python folder beside it, whether to build the Python probe (a library over Python's C API), whether stronger
   C interop comes first, and whether a foreign-object type joins the extension order.
5. **`.vscode/settings.json` from `qb64rust init`** (OpenSpec change `project-init`, design D7, 2026-11-27): in an
   empty folder `init` writes it, so that VS Code saves the new project's files as UTF-8. Leaving it out gives a
   terminal user no `.vscode` folder, but a project opened in VS Code later would be saved in code page 437.
6. **"QB64: Set Up Project" in a VS Code window** (OpenSpec change `project-init`, task 4.5, 2026-11-27): follow
   the steps of `vscode\README.md` on a folder with one program. The integration suite runs the command, but
   Claude cannot drive VS Code's pick lists by hand.

The game ports' open questions are kept in the games' own repos (`CLAUDE.md` working rule 2).

## Next

0. **Start the first run of the `Fuzz` workflow** (`fuzz-front-end` archived 2026-11-13): `just fuzz
   <parse|compile|server|all> <minutes>` fuzzes the front end with `cargo-fuzz` in WSL (`tools\fuzz\README.md`),
   and the workflow does the same on GitHub's runner. The first campaign found one bug, now fixed:
   `CONST p = 4 ^ 0.5` never finished compiling.
0. **Review QB64pe's commits at the next merge** (`CLAUDE.md` working rule 7, `DECISIONS.md` 2026-11-12). Last
   commit reviewed: `35f943174` (2026-11-21, 32 commits, `docs\UPSTREAM-REVIEW.md`), for the merge of
   `after-pr-27-real`. QB64pe had no newer commit at the merge of `after-pr-28` (2026-11-26).
0. **The OpenSpec change `build-output-folder`** (`DECISIONS.md` 2026-11-21): a build without `-o` writes into
   `build`, `[build]` names the folder and the data files to copy, and the extension runs the program where
   `qb64rust --print-paths` says. All 16 tasks are built, Civil War Strategy's `[build]` table among them; the
   extension's integration suite has not run yet (CI). Archived 2026-11-21, its specs synced.
0. **The OpenSpec change `call-trace`** (`DECISIONS.md` 2026-11-21): a runtime error's message lists the
   procedures that were running, with the line of each call, in a build with `--call-trace`, with `call_trace =
   true` in `[build]`, or with `--debug` (D-076). All tasks built; `g12_game`'s ten scripts pass with it in the suites
   VM, at no measurable cost. Archived 2026-11-22, its specs synced. A call costs about 7 ns more in the default build on Windows and Linux,
   2 to 5 ns with `-O2` (`docs\MANUAL.md`).
0. **The OpenSpec change `utf8-source`** (`DECISIONS.md` 2026-11-24): a source file declared UTF-8, by
   `'$ENCODING:UTF8` or by `encoding = "utf-8"` under `[project]`, stores each character of its strings as its
   code page 437 byte (D-077). With it: the lint `undeclared-utf8`, `qb64rust convert --to utf8|cp437`, the
   editor's warning for a UTF-8 file open as `cp437`, and a UTF-8 "QB64: New Project". All 18 tasks are built;
   the extension's integration tests for New Project have not run yet (CI). Archived 2026-11-25, its specs
   synced. Converting each game's files is a step in that game's repo.
0. **The OpenSpec change `project-init`** (`DECISIONS.md` 2026-11-27): a build without a settings file writes the
   program beside its source, a program always runs in its own folder, `qb64rust init` writes a folder's
   `qb64rust.toml` from up to three questions, and "QB64: Set Up Project" asks them in VS Code. It is built and
   committed (`d16ee31f`); the extension's suites "set up a project", "build with qb64rust" and the debug suite
   pass on the host. One task is open, 4.5: nobody has followed the README's steps in a VS Code window
   ("Waiting on the user" item 6). Not archived yet; archiving creates the specs `compiler/project-init` and
   `editor/project-setup`.
0. **The editor's side panel is set aside** (`DECISIONS.md` 2026-11-26): the OpenSpec change `editor-side-panel`
   is the commit `409312f7` on the branch `editor-side-panel`, not merged. The user was not happy with the
   direction. Brought into this branch: the hover's first sentence of a word's reference page, the quick start's
   fixed "Fix an error" step, and the list of messages for 20 beginner's mistakes (`studies\55` §9).
1. **M9, the web target, is closed** (`archived\ROADMAP-COMPLETED.md`, `DECISIONS.md` 2026-11-19 and 2026-11-28). Its first step, the OpenSpec change
   `wasm-console`, is built and archived (2026-11-20, specs merged): `--target wasm` builds a
   `$CONSOLE:ONLY` program for Node, and 3,664 of the 3,766 verification programs it runs pass (97.3%, 0 failing,
   2026-11-20). Its second step, W0.5, the OpenSpec change `wasm-pointer-width`, is built (2026-11-20) and archived
   (2026-11-21, specs merged): a pointer is 4 bytes on the wasm target in every pass, so `_OFFSET`, `_MEM` and a member array of
   `STRING` build, and libqb's handshake flags are `std::atomic`. The 270 programs that were on
   `tests\verification\known.wasm.list` as `offset` ran for wasm in the suites VM (`check wasm-rerun`): 230 pass, 15
   are failures known on Linux too, and 25 are listed as `width`, since their recorded output shows an 8-byte
   pointer. The desktop suites (`just full`) have not run on the libqb edits yet. W1, the OpenSpec change
   `wasm-window`, was built overnight on 2026-11-21 and archived the same day: a window program builds to
   a page and runs in a browser (Emscripten's GLFW, its GL emulation on WebGL 2, Web Audio), and
   `tools\wasm\browser.mjs` runs it in headless Chrome for the tests. In a browser, on the host (user,
   2026-11-21): the `screen\` corpus passes, except its listed programs, and of the verification family's 307 window
   programs 261 pass and the rest are listed. A page ships the files of `[build]` `copy` in `qb64rust.toml`, and
   the page keeps what it writes in IndexedDB. Civil War Strategy's port reaches its first turn. W2, the OpenSpec
   change `wasm-publish`, is built (2026-11-25) and archived (2026-11-28, its specs synced): a window program built without `-o` goes into a
   web folder `build\web` that is uploaded whole (`index.html`, `_headers`, a service worker for hosts that send no
   headers), `qb64rust serve` serves it on `127.0.0.1`, `qb64rust toolchain install --target wasm` downloads
   the SDK on Windows (815 MB), and the extension has "QB64: Run in Browser", which the integration suite
   "run in browser" runs in VS Code since 2026-11-28.
   On 2026-11-28 a page took real key presses for the first time (`DECISIONS.md` 2026-11-28): no key had
   reached a page's program before. A page now starts its sound at a key and keeps F3, F7 and the arrows
   from the browser, in headless Chrome and headless Firefox, also from GitHub Pages
   (`https://davidshq.github.io/qb64rust-web-check/`). Not tried: the other hosts, Safari, and key presses in a
   browser's own window (`SOMEDAY.md`, "A web folder on Netlify, Cloudflare Pages and itch.io, and in Safari").
   Phones through the browser and the one-thread build are `SOMEDAY.md` rows too.
   Other candidates for later are in `SOMEDAY.md`:
   deferred QB64pe features, a strict QuickBASIC 4.5 mode, popular PDS 7.1 features, and the VS Code features
   still missing.

The CLI tests in the suites VM failed at three merges in a row, a different test each run, and each passed in the
next run: at pull request 25 four debugger tests and `unit_tests::a_timeout`, at pull request 26
`trace_record_when_the_window_is_closed`, and at this branch's first merge runs the same two again, `a_timeout`
(TestQuick timed out at 2 s) and `trace_record_when_the_window_is_closed` (a window close took 62 s), and, in one
run, `license_file` and `only_used_embedded_files_are_built_in` hung until `step.ps1` stopped the step at 3600 s
(the host then waited 8 hours more, on guest calls with no limit). The cause, found 2026-11-14: `cli` runs the
ignored test `format_oracle::rewrites_give_the_same_cpp`, which starts a thread on every core for 300 to 375 s
(`format-statement-lines`, design D9), beside the tests with deadlines. The test has a step of its own since,
`format-rewrites`, alone on the host, and `cli` skips it. `cli` then took 650 s and passed in full at the merge
of `02d38879`. If a CLI test fails in the VM again, run it alone before treating it as real.
`s75_sound_wait` crashed once under load (`libqb-copy`'s design, "Risks").
`lldb` and `lldb-dap` debug through `lldb-server` since `m5-dap-proxy` (`DECISIONS.md` 2026-10-25): its race after a
single step ends about one session in seventy at once ("lost connection"; 3 in 222 runs of
`debug_next_steps_by_line` under load), so a debugger CLI test can fail so now and then; run it again alone. The
cause is `lldb-server`'s (`openspec\changes\archive\2026-10-25-m5-dap-proxy\design.md`, "Measured").
`screen/g12_game.files` (a script of Civil War Strategy) times out (exit 124 after 30 s, "no prompt in time" at
line 97 of its keys file) in every run of the slice list or the full corpus at `--jobs 8` since 2026-10-21: in
the full set at the merge of pull request 12 the full corpus twice, the slice list and the slice list without
folding (2026-10-22). The game hangs in `SHELL "copy cws.his oldhist.ory"`: libqb starts `cmd /c copy …` through
`ShellExecuteEx` with a console of its own (`libqb\internal\c\libqb\src\shell.cpp`, `sub_shell`), and that
`cmd.exe` neither copies nor ends until the game is killed at the timeout (about 30 s, watched once a second); the
runner's retry, a moment later, still finds the script's folder in use and fails with `PermissionError`. The script passes run alone
(3.1 s), as the first of 61 programs at `--jobs 8`, with its nine sibling scripts at `--jobs 8`, and in the
coverage check; the failure comes only late in a long run, so it is taken as the test environment's, not the
compiler's. Likely cause (2026-10-25, not yet seen in a hang): the game has no console, so libqb's
`ShellExecuteEx` (`SW_SHOW`) gives `cmd.exe` a new one, and with the machine's default terminal on "Let Windows
decide" Windows hands each new console to Windows Terminal over COM (a new `OpenConsole.exe` and
`WindowsTerminal.exe -Embedding` per call, and a window): a `SHELL "copy …"` took 0.67 s on average and up to
1.1 s that way, 0.10 s with Windows Console Host as the default terminal (5 calls, setting put back after). The
`cmd.exe` is taken to wait on that handover under load. With Console Host as the default terminal (Settings, For
developers, Terminal), two full corpus runs at `--jobs 8` passed (513 pass, 5 known failures; `g12_game.files`
8.6 s and 3.8 s; 2026-10-25, the setting put back after). The hang was never every run, so two passes do not prove
it. Left as noted (user, `DECISIONS.md` 2026-10-25): no setting is required; if the script times out late in a
long run, it is this, and it passes alone.

## Numbers at the last full runs

The last merge into `main` only; earlier ones are in `git log` and their pull requests. **Pull request 30, branch
`after-pr26`** (2026-11-14): `just merge` in the worktree at `02d38879`, with the whole suites in the suites VM.
35 steps ran and passed, 6 stood from earlier merge runs on the same fingerprint, and the two writers
(`update-lists`, `wording`) passed. It took several runs to get there; the failures on the way were fixed in the
branch (`DECISIONS-SMALL.md` 2026-11-14): `suites.ps1`'s
`Get-FileHash`, the Linux build's reading of gcc's "was not declared" (`v37_x04`), the C++ test inside `cli`,
and the merge being forced.

| Run | Result |
|---|---|
| Tests (nextest), fmt, clippy, doc | 837 pass (156 skipped), clean |
| CLI tests that build | 134 pass, none failing (in the VM, 641 s); `format-rewrites` (1 test, on the host) 303 s |
| Full corpus | 518 pass, 7 known failures, none failing |
| `slice.list` judged from it / without folding | 498 of 498 / 498 of 498 |
| Full upstream | 401 pass, 3 known failures (`const/math_funcs` D-031, `noprompt-continue-fatal` D-052, `http/read_example`); `pass.list` 401 of 401 |
| Full verification | 4393 pass, 72 known failures, none failing; `pass.list` 4384 of 4384 |
| qbasic / differential / call-site check | 143 of 143 / 65 of 65 / 2650 of 2650 equal |
| Format corpus / language reference's examples | 1344 of 1344 / 333 of 333 |
| Community programs | 3977 checked, 3019 pass (3018 on the list, 1 new pass); 0 regressions |
| Built-ins, coverage of Civil War Strategy's scripts, sandbox | pass (375 of 390 built-ins run); 10 of 10; 14 of 14 |
| Linux: tier 1 / corpus / upstream / verification | 845 pass (129 ignored) / 493 pass, 12 known, 20 skipped / 401 pass, 3 known / 4359 pass, 86 known, 20 skipped |

## Known bugs

- `verification\v32_d33_free_zero_size` frees a block twice (`_MEMFREE` of a `_MEMNEW(0)` block, as libqb does),
  and whether that crashes (exit 127 recorded) depends on the heap: at the close of `m6-compiler-download`
  (2026-10-27) it printed `after` once at `--jobs 8` and in the runner's retry, and passed in the next run; the old
  compiler's own `v32_d33_free_zero_size.exe` printed `after` and exited 0 in 1 of 3 runs alone, so did the new
  build. Not the compiler's; it stays on `pass.list` until it fails again.

- `verification\v39_a_handles` recorded `_SNDGETPOS` and `_SNDLEN` of a raw sound at a sound device of 44100 Hz
  (`.1249886602163315`); at the close of `m4-builtins-remaining` (2026-10-24) the machine's device gave `.125`
  (48000 Hz), from the old compiler's build too (recorded again in a scratch folder), so the program moved to
  `tests\verification\known.list` as `varies`, beside `v39_b_new_mem`, which went the same way earlier. Not the
  compiler's. `verification\v46_a_play_v0` went the same way at the full set for the merge of `m4-sub-gl`
  (2026-10-24): `PLAY(0)` read while the background queue drains gives 40 or 41 at line 193, the old build's too.
- `verification\v49_d_clipboard` can read `LEN(_CLIPBOARD$)` of `"a" + CHR$(0) + "b"` as 3, not the recorded 1,
  on the host. libqb's read (`libqb\internal\c\parts\os\clipboard\clipboard.cpp`) gives its own copy of all 3
  bytes whenever `OpenClipboard` fails. Windows' clipboard history (`TextInputHost`) may hold the clipboard open
  just after the write, and the old compiler's build does the same. Not the compiler's. Since 2026-11-07 its
  sidecar starts with `clipboard:`, so the runner skips it on a Windows host and it runs in the suites VM and CI,
  where nothing else holds the clipboard. `v31_x01_accepted` and upstream `clipboard/clipboard_test` are marked
  the same way. Its cases also run in the sandbox family as `tests\sandbox\clipboard_text`.
  `slice/s150_builtins_more` no longer uses the clipboard.

- `BEEP` stops a page of the wasm target: `RuntimeError: null function` in the page, and the program never ends.
  `SCREEN 12: PRINT "before": BEEP: PRINT "after": SYSTEM` shows it (2026-11-28). libqb's `sub_beep`
  (`libqb\internal\c\parts\gui\gui.cpp`) calls `tinyfd_beep`; that this is the cause is not checked. Found by
  Civil War Strategy's script `bad-files`, which beeps for a missing picture
  (`python tests\play.py check --compiler wasm bad-files` in the game's repo).
- In a page of the wasm target the text cursor is `off` in a screen state where the native build's is `on`: at an
  `INPUT` on a text screen (`SCREEN 0`), Civil War Strategy's Hall of Fame question for a name. Seven of the
  game's 44 scripts differ from their recordings in that one word, the same in a second run (2026-11-28;
  `python tests\play.py check --compiler wasm rebel`, checkpoint 17). The cause is not looked into: the page may
  not show `INPUT`'s cursor, or may turn it on later than the state is taken.
- `tools\wasm\browser.mjs` once took more than ten minutes to end after it wrote the state file, with no Chrome
  left running (2026-11-28, Civil War Strategy's `pass-rebel-1861`, one of 44 runs at four jobs; the exit code
  was 0). It ended at once in a run before. Not reproduced.
- `STATIC a(5, 5)` in a SUB beside a shared array `a` of one dimension compiles; QB64pe rejects it ("Cannot change
  the number of elements an array has!", `verification\v66_c22`, on `known.list`).
- `$COLOR:0` and then `SUB Red`: the error "name already in use" is reported at the constant in the auto-included
  `internal\support\color\color0.bi`, not on the program's `SUB Red` (line 4), where QB64pe reports it
  (`verification\v45_x48`, on `known.list` since the change `pin-rejection-line`).

## Queued for later milestones

| When | Item |
|---|---|
| Help/hover work | Ask the QB64pe maintainers about the wiki licence before shipping any wiki text |

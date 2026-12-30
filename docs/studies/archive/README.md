# Archived studies

Closed documents, kept for the record. Read one only when a live document points to it for a fact or a reason
the task in hand needs, or when the user asks (`CLAUDE.md` working rule 7). Nothing here is edited, so paths
inside these documents may refer to their old locations (`study\11`, `study\20`, `verification\qb64fresh\`). A
study keeps its number when it is archived.

## Parts of active studies

Moved 2026-10-18. Each file is named after the active study it came from, with `-completed` added
(renamed so on 2026-11-13), and keeps its headings; a section not found in the active file is here.

| File | What was moved | Why |
|---|---|---|
| `00-synthesis-completed.md` | §1 (the decisions table of 2026-10-02), §2's milestone table, §5 whole (the measured facts of families `v09`–`v45`, moved 2026-11-09; code comments cite it as `study\00` §5), §6's "Fixed" list, §10 (the testing position as of 2026-10-03 to 2026-10-10), the closed rows of §13's table; on 2026-11-29 §7 whole, §6's `m2-numeric-types` and "Pinned by" paragraphs, and §9's closed "Gap" bullet | Their current homes are `DECISIONS.md`, `ROADMAP.md`, `DIVERGENCES.md`, `crates\README.md`, the `tests\*\README.md` files and `CLAUDE.md` working rule 6; their figures had gone out of date. §5 was closed to new facts on 2026-10-18 and took up 91% of the active file |
| `03-runtime-library-completed.md` | §10's "Settled" list: six questions about QB64pe's runtime, each answered with where (moved 2026-11-29) | The study stays active as the reference to libqb while we ship it; §10 keeps its two open items |
| `04-ide-debugger.md` | Parts A–D and Part E §1–§4: the text-mode IDE's internals (the compiler side of the IDE, `ide2`, text buffer, dialog toolkit, every dialog and menu, help, configuration, export, converters) | The IDE is not ported (`DECISIONS.md` 2026-10-02); the debugger (Part F) and the assessment (Part G) stay active for M5 |
| `47-next-wins-review-completed.md` | §2 (the recommended order of the wins), §7 (the panel's view), questions 1 and 3 of §8, two closed gaps of §3 (QB64pe's new commits, help in the hover) and the web target of §5 (moved 2026-11-29); the gaps of §4 to §6 built by release 0.8.0, the answered part of question 2, the measurements and §4's "Where we lead" (moved 2026-12-18); `$DEBUG`, `TRY`/`CATCH` and the dependency manifest (moved 2026-12-26) | Question 1 was removed on 2026-11-28 with no answer recorded, question 3 was answered on 2026-11-12, and the web target and the other gaps moved are built. The open gaps and the order question 2 asks for stay in the active study |
| `48-language-feature-comparison-completed.md` | The web target's row and bullets of §2, §3 and §4.3 (moved 2026-11-29); the rows of enums, lists and maps, modules and macOS from §4.2 and §4.3, and §5's first recommended order (moved 2026-12-09); string interpolation, `BYVAL`, `TRY`/`CATCH`, Unicode strings, the package manager and §5's second order (moved 2026-12-26) | Each is built; ARM Linux and ARM Windows stay in the active study |
| `50-libraries-pack-and-standard-library-completed.md` | §2's bug of a header beside a `$USELIBRARY` file, §3.1's bug of a SUB and FUNCTION of one name in a `DECLARE LIBRARY` block, and questions 3 to 5 of §7 (moved 2026-11-29 and 2026-12-09); §3.2's `AS LONG` divergence, step 1 of §6.4 and the panel's advice that is carried out (moved 2026-12-27) | The bugs are fixed (2026-11-15, 2026-11-22, 2026-11-29), the questions were answered (2026-11-16, 2026-12-06), and dependencies per project are built (2026-12-21) |
| `52-standard-library-completed.md` | The two questions of §4 and the recommendation that asked for them (moved 2026-12-09); how §3's three ways were to be combined, and the panel's advice that is built or decided (moved 2026-12-27) | Answered on 2026-12-06; the active study states the answers |
| `53-libraries-of-other-languages-completed.md` | The four questions of §8 and the recommendation that asked for them (moved 2026-12-09) | Answered on 2026-12-06; the active study states the answers |
| `51-web-and-mobile-targets-completed.md` | §2 (QBJS), §3 (what a new target touches), §4 (the ways to the web), §5.2 (graphics), §5.3 (pointer width), §5.5 (what the web target does not have), §5.6 (testing), §6.1, §6.2 and §6.4 (the files, the server, what QB64Rust ships), the rows W0 to W2 of §8, the panel's views on them (§9, moved 2026-12-27), questions 1 to 4 of §10, and the SDK measurements of "Still open" (moved 2026-11-29) | The web target, W0 to W2, is built and M9 closed on 2026-11-28 (`DECISIONS.md`); the archived changes `wasm-console`, `wasm-pointer-width`, `wasm-window` and `wasm-publish` hold what was built. The phone steps, the one-thread build and question 5 stay in the active study |
| `55-editor-experience-completed.md` | Questions 1 to 4 of §7 and one item of §8 (moved 2026-11-29) | The questions were answered on 2026-11-25, and §9 settled the item; questions 5 to 8 stay in the active study |
| `58-wiki-against-reference-completed.md` | §3.1's row of `_ENCODEURL$` and `_DECODEURL$`, §4.2 a (the Windows-only words), the seven rows of §4.2 e done by R3, and R1 and R2 of §5 with the record of what was built (moved 2026-12-02) | R1 and R2 were built on 2026-12-02, and R3's first six words. The rest of the study followed on 2026-12-03 and was archived beside it |
| `59-guide-completed.md` | The panel's views, recommendations and questions of §9 and §9.1, which topic guides to write (moved 2026-12-09) | Answered on 2026-12-08; the active §9 states the choice |
| `62-modules-strings-collections-completed.md` | §5.3 (lists and maps) and §5.4 (modules) with what the build changed, steps 1 and 2 of §7, two items of §9, §8 and §10 (moved 2026-12-09) | Modules and lists and maps are built, and the questions were answered on 2026-12-06; the design of Unicode strings stays in the active study |
| `68-standard-libraries-compared-completed.md` | The two questions of §7 (moved 2026-12-17) | Answered on 2026-12-17; the active study states the answers in §6 |
| `64-parameters-results-and-jumps-in-next-completed.md` | Nine questions of §6 with their options and the panel's views: when a large argument is copied, `GOSUB` and `GOTO` in `next`, the header's `RETURNS`, result names as variables, the assignment to a FUNCTION's name, the list of targets, files with different settings, type suffixes (moved 2026-12-14) | Answered on 2026-12-14; the active §1 states each answer |

## Reviews of other repositories

Nothing in the active plan depends on them. Their conclusions are summarised in `study\00-synthesis.md` §11; the
decisions they led to are in `DECISIONS.md`.

| File | Subject | Conclusion |
|---|---|---|
| `11-existing-vscode-extension.md` | The user's `vscode-qb64fresh` and the community `qb64pe-vscode` | Reference only, no code copied (the import recommendation was overruled) |
| `12-qb64fresh-review.md` | QB64Fresh, the user's earlier Rust rewrite | No code; take its 261 test programs and process lessons |
| `13-reference-docs.md` | Documentation sources (wiki, manuals, QB64Fresh specs) | Wiki fetched by `tools\wiki\fetch_wiki.py`; manuals stay local |
| `14-docs-new-2-branch.md` | The `docs-new-2` branch on the user's QB64pe fork | A map, never a spec |
| `16-freebasic.md` | FreeBASIC (`..\FreeBASIC`): lessons to take and not to take, six follow-ups and the panel's decisions (archived 2026-10-29, all follow-ups decided and built) | Reference only, no code copied; LONG and `_INTEGER64` overflow wrap (D-001, D-002); mode lines, snapshots and the error cap built in M2; `#line` used by M5; no "cannot raise" field (`DECISIONS-SMALL.md` 2026-10-29); its runtime-layering note in `SOMEDAY.md`'s runtime-redesign row |
| `qb64fresh-scripts\` | Measurement scripts and raw results behind `12` | Locations come from environment variables; see each script's header |

## Reviews and plans whose outcomes are decided and built

Archived 2026-10-18. What each led to is in `DECISIONS.md` (the rows that name it), `CLAUDE.md` or `ROADMAP.md`.

| File | Content (`study\00`'s document map until 2026-10-18) | Where its outcome lives |
|---|---|---|
| `08-qb45-strict-mode.md` | What a strict QuickBASIC 4.5 mode would need (not planned) | Not planned (`DECISIONS.md` 2026-10-02); the differences are in `DIVERGENCES-QB45.md` |
| `15-pre-coding-review.md` | Pre-coding review: bytes not strings, early vertical slice, diagnostics policy, minimal M1 backend, libqb copy | `DECISIONS.md`, `clippy.toml` |
| `19-test-cadence.md` | Test cadence: four tiers, what a full run costs, how the new compiler's runs are kept fast | `CLAUDE.md` working rule 6; the tiers in `crates\README.md` |
| `20-review-and-order.md` | Review of code and plan after the first slice (2026-10-04); panel outcome; the order of work (replaced by `22` §5) | `ROADMAP.md`; its order replaced by `22`, `23`, `24`, then `STATUS.md` |
| `21-rust-review.md` | Rust review of the workspace setup: lints adopted and not, CI, the repo check, how to apply them | `Cargo.toml`, `clippy.toml`, `rust.yml` |
| `22-review-tests-and-order.md` | Second review (2026-10-04): test inputs from QB64pe and QB64Fresh and what is taken, the upstream yardstick (x of 279); its order of work is replaced by `23` §4 | `tests\upstream\`, `ROADMAP.md` (M4) |
| `23-review-and-order.md` | Third review (2026-10-05): path check of the codebase, the panel's outcome; its order of work is replaced by `24` §4 | `DECISIONS.md` |
| `24-review-arrays-order.md` | Fourth review (2026-10-07): code against plan after the control-flow slice's groups 1–5, why arrays and `TYPE` move before the type table and built-ins, `STATUS.md` as entry point; the current order of work | `DECISIONS.md` |
| `25-ir-review.md` | IR review (2026-10-07): what the lowering does and the emitter still does, keep or merge, the place question for the arrays-and-`TYPE` slice with the old compiler's store rules to measure | `DECISIONS.md` |
| `26-fifth-review.md` | Fifth review (2026-10-07): a wrong-code bug in `$IF`, clean programs that tier 2 never runs, member arrays no longer behind `$UNSTABLE`, `$CONSOLE` tests as M2 work, blockers by kind and the new order (all accepted 2026-10-07; plain member arrays un-deferred) | `DECISIONS.md`, `tests\known_clean_not_passing.list` |
| `27-sixth-review.md` | Sixth review (2026-10-08): architecture holds, no bug found; the corpus is blocked by built-in statements, file I/O and `DATA` that no step names (step 9 to become "by demand"), upstream by types and arrays; "`Ty` as a type table" dropped; the language server's design points (one binary, parser only, the encoding boundary, includes from open documents, two diagnostic sources); all accepted 2026-10-08 | `DECISIONS.md` |
| `28-seventh-review.md` | Seventh review (2026-10-09): not going astray; the expected outputs come from the reference clone while CI links the 4.7.0 release's libqb (16 commits apart); graphics are on the critical path to M4 (built-ins used by `qb64pe.bas`, the corpus and upstream, counted), a screen-state oracle and a call-site check proposed; Civil War Strategy assessed as the real-program graphics target; `STATUS.md` cut to the current state; the formatter off M2's exit criterion; the user's answers and what was done are its §9 (the local clone is the reference, the game copied, the formatter out of M2); the screen-state check and the call-site check wait for a yes | `DECISIONS.md`, `tests\programs\` |
| `29-eighth-review.md` | Eighth review (2026-10-10, before step 9a): nothing to change in the code, no bug found; the screen-state hook needs neither the libqb copy nor a libqb change (one extra C++ file linked through `-f:ExtraLinkerFlags`/`CXXLIBS_EXTRA`, `atexit`, programs ending with `SYSTEM`, keys by `PostMessage`), so the copy can stay at M3; keep 9a small, then step 11 before 10 (the game's needs, measured); a demand report over the input sets; tests for the runner; the user's answers and what was done are its §8 (all accepted; the demand report's first numbers; the CI recommendation withdrawn: the reference commit's compiler differs from the release's in typed `VAL`) | `tools\screen\`, `DECISIONS.md` |
| `30-ninth-review.md` | Ninth review (2026-10-16, during `m3-declare-library`): the compiler is in better shape than its documents; no bug found, every local check green; `STATUS.md` and `CLAUDE.md` have become history files (403 lines; an 11.5 KB table cell), decisions Claude made alone are scattered and unconfirmed (a "Waiting on the user" list proposed), `main` is eleven changes behind and tier 2 has never run on GitHub as its own job; the checker's 72 fields and the emitter's transcription of the old C++ noted for M4 and M6; what not to change; an order of actions | `DECISIONS.md` 2026-10-16, `STATUS.md` |
| `31-development-velocity-plan.md` | Development velocity plan (2026-10-16): four changes, each marked with its result as it is built: CLI tests that never wait for a person or for ever, one home per kind of document, closing runs that run each program and setting once, and a record of where the working time goes | `openspec\config.yaml`, `tools\testtime\`, `tools\legacy_tests\` |
| `32-test-cadence-panel.md` | Test cadence and parallel runs, panel notes (2026-10-17): what each closing run is and costs; why runs of the new compiler cannot overlap (one lock for the clone, though they share only libqb's objects) and a readers-writer lock to fix it; a lighter close with the full set at each merge; the three questions answered (adopted, built as `test-parallel-runs`) | `CLAUDE.md` working rule 6 |
| `33-close-tool-panel.md` | The close tool, panel notes (2026-10-17): why `tools\close\close.py` exists (a close worked from memory missed steps); the panel's six points (a program on no list, tier 1 as CI runs it, a run before a rebuild, log times, a reason printed once, the plan is Bash), all done; `--merge` left for a next step | `tools\close\README.md` |
| `34-developing-while-tests-run.md` | Developing while tests run (2026-10-17): what professional teams do (immutable artifacts, content-addressed caches, impact analysis, tiers, background runners); what stops work here: runs read the compiler the next build replaces, and the build cache keys on the clone's `qbx.o`, which every `qb64pe.exe` compile rewrites, so a recording throws the cache away; four recommendations, the first three built as `test-while-building` | `CLAUDE.md` working rule 6, `tools\legacy_tests\README.md` |

## Archived 2026-10-28

The studies of the old system that no milestone needs now (`study\38` §5.3 item 3, user, 2026-10-28), and the
reviews and studies from `35` on, whose questions are all answered and built. `03` (libqb, while it is repaired)
and `06` (editor features) stayed active; `06` followed on 2026-10-29.

| File | Content | Where its outcome lives |
|---|---|---|
| `01-compiler-frontend.md` | The old compiler's front end: lexer, passes, name resolution, restarts, metacommands | `crates\syntax`, `crates\sema`; the merged specs under `openspec\specs\language\` |
| `02-expressions-codegen.md` | The old compiler's expressions and code generation: typing, storage, arrays, built-in calls, the C++ it writes | `crates\ir`, `crates\codegen-cpp`; the call-site check |
| `04-ide-debugger-f-g.md` | The rest of `04`: the `$DEBUG` debugger (Part F) and the assessment (Part G); the IDE's internals were archived on 2026-10-18 as `04-ide-debugger.md` | M5 (`ROADMAP-COMPLETED.md`); `study\36` |
| `05-build-ci-tests.md` | The old compiler's build, bootstrap, CI, vendored libraries and test suites | `crates\README.md`, `tools\legacy_tests\`, `m6-toolchain` |
| `06-vscode-parity.md` | Every feature of the old IDE mapped to the language server, the debug adapter, tasks and settings (archived 2026-10-29) | `crates\lsp`, `crates\dap`, `vscode\`; what is not built: `SOMEDAY.md` "VS Code parity left" |
| `10-gaps.md` | The study gaps closed (archived 2026-10-29): DIM/REDIM/STATIC/COMMON/ERASE, PRINT/INPUT/WRITE/PRINT USING emission, the built-in table and its anomalies | `m2-defxxx-common-arrays`, `REDIM _RETAIN` in `m3-redim-retain`, member-array `REDIM` in `m3-typefields`; `crates\syntax` (`parser\print.rs`); `crates\builtins` (`builtins.json`, the auto-included constants); D-011 (console comma zones, not yet built) and D-013 (built); `SOMEDAY.md` (`CHAIN`, expression `INPUT` prompts); the measured facts in `verification\v09_dim`, `v10_print` |
| `35-tenth-review.md` | Tenth review (2026-10-18): nothing astray; where the time goes in M3; six recommendations | `DECISIONS.md` 2026-10-18; the verification suite |
| `36-m5-debugger-path.md` | M5, the debugger (2026-10-24): debug build, symbol file and a DAP proxy over `lldb-dap`; the eleventh review; M5b put before M6 | M5, M5b (`ROADMAP-COMPLETED.md`) |
| `37-m6-runtime.md` | M6, runtime modernisation (2026-10-26): none of the runtime's debts shows to a user; M6 as "the runtime without QB64pe"; the twelfth review | `ROADMAP.md` M6; `m6-toolchain`, `m6-compiler-download`, `libqb-fixes`; the second backend in `SOMEDAY.md` |
| `38-direction-review.md`, `38-direction-review-edited.md` | Where the project stands and where it could go (2026-10-26); the edited copy is a shorter reading of the same review | `ROADMAP.md` "Purpose"; `DECISIONS.md` 2026-10-26 to 2026-10-28 |
| `39-crash-class-rulings.md` | The crash-class rows of "QB64pe behaviours to review", ruled one at a time (2026-10-26) | `fixes-switch`, `libqb-fixes`; D-040 to D-053; spec `compiler/fixes` |
| `40-test-suite-study.md` | The test suite as it is, as it has been, as it should be (2026-10-30): its layers and measured cost, the history of the cadence rules, practice elsewhere; the suite stays, a close runs once per batch | `DECISIONS.md` 2026-10-30; `CLAUDE.md` rule 6; `tools\close\README.md`, "When a close runs" |

## Archived 2026-11-09

Studies whose questions are all answered and whose outcomes are built or are `SOMEDAY.md` rows (user, 2026-11-09).
`03` (libqb, while we ship it), `41` (P5 to P7 not answered) and `47` (open) stayed active.

| File | Content | Where its outcome lives |
|---|---|---|
| `07-expert-panel.md` | The first expert panel (2026-10-02): rewrite or refactor, the compatibility target, the architecture, the implementation language, the test layers, the runtime, the first roadmap; recommendations R1–R13 | `study\00` §2 (R1–R13 one line each); `DECISIONS.md` 2026-10-02; `ROADMAP.md`; R6 and R10 in `SOMEDAY.md` |
| `09-verification.md` | The study's claims checked by running the old compiler in M0 (2026-10-02): numerics, errors, storage, accidental behaviors, probable defects, the CP437 round trip in VS Code | `DIVERGENCES-QB64PE.md`, `DIVERGENCES-QB45.md`; `verification\v01`–`v04` and `verification\README.md`; `study\00` §2 (the round trip) |
| `17-vscode-extension-testing.md` | How VS Code extensions are tested (runners, Node in the extension host, what popular extensions do); how M1 compared | `DECISIONS.md` 2026-10-03 (VS Code 1.100, mocha with `@vscode/test-electron`); `vscode\DEVELOPMENT.md` |
| `18-vscode-extension-practices.md` | VS Code extension practices compared with five large extensions; proposals A–G | A–D built 2026-10-03; F's repository, license and changelog built; G's Windows and Linux CI built, macOS in `SOMEDAY.md`'s `platforms` row; E (bundling) and F's icon in a `SOMEDAY.md` row |
| `42-value-trace-prior-art.md` | Prior art for the change `value-trace`: how other languages and tools record the values of variables | The change `value-trace`, archived 2026-11-05 |
| `43-modern-language-gaps.md` | The features and tools of modern languages that we lack, with the panel's view (2026-11-04) | Lints built (`DECISIONS.md` 2026-11-06); the rest are open questions of `study\47` §6 |
| `44-github-qb64-projects.md` | QB64 projects on GitHub (2026-11-09): programs to test with, what a front-end check found in QB64Rust, ideas to build, projects to watch | `DECISIONS.md` 2026-11-09 (three rows); `verification\v70_*`; the change `community-programs`, `tests\community\README.md`; its ideas as `SOMEDAY.md` rows |

## Archived 2026-11-10

| File | Content | Where its outcome lives |
|---|---|---|
| `41-process-reset-panel.md` | The panel's process-reset proposal after `docs\SESSION-HISTORY-REVIEW.md` (2026-10-31): disk, cache invalidation, process growth, the review loop; proposals P1–P7 | P1 (hooks) and P2 (`tools\clean\clean.py`): `DECISIONS.md` 2026-10-31. P3 (pass cache) and P4 (rule 6): replaced by the change `testing-reset`. P5–P7 postponed by the user (2026-11-10), one `SOMEDAY.md` row |

## Archived 2026-11-12

| File | Content | Where its outcome lives |
|---|---|---|
| `49-language-reference-plan.md` | The plan for a language reference (2026-11-11): what it holds, the sources a page may be written from, the layout of a page, the tool that checks it, the batches, and five questions | `docs\reference\`; `tools\reference\README.md`; the spec `testing/language-reference`; the change `language-reference`, archived 2026-11-12; `DECISIONS.md` 2026-11-11 |

## Archived 2026-12-01

| File | Content | Where its outcome lives |
|---|---|---|
| `57-release-0.4.0.md` | The release of 0.4.0 (2026-11-30): what blocks a release, eleven steps from the scope freeze to the tag, the findings of each step, the panel's view and the user's five answers | The tag `vscode-v0.4.0` and its GitHub release, released 2026-12-01; the release rule in `docs\rules\release.md` and `DECISIONS.md` 2026-12-01 |

## Archived 2026-12-03

| File | Content | Where its outcome lives |
|---|---|---|
| `58-wiki-against-reference.md` | The QB64pe wiki against our language reference (2026-12-02): the pages we lack, the kinds of missing information, the pairs read side by side, the panel's view and the user's three answers. Its finished parts are in `58-wiki-against-reference-completed.md` | The reference's pages and appendices, and its glossary `docs\reference\glossary.md`; `DECISIONS.md` 2026-12-03; the guide in `studies\59` |

## Archived 2026-12-12

| File | Content | Where its outcome lives |
|---|---|---|
| `62-modules-strings-collections.md` | One design for modules, Unicode strings and collections (2026-12-04): values, one string type of bytes, one encoding per program, `LIST OF` and `MAP OF`, modules as files, and the order to build them in | Built as the OpenSpec changes `modules`, `lists-and-maps`, `utf8-strings`, `utf8-screen` and `utf8-input`; the decisions in `DECISIONS.md` 2026-12-04 to 2026-12-11; the open points of §9 in `docs\todo\someday\language.md` |

## Archived 2026-12-18

| File | Content | Where its outcome lives |
|---|---|---|
| `65-references-between-records.md` | References between records, the data model of `next` (2026-12-16): Civil War Strategy's parallel arrays measured, what other languages do, the design of `REF TYPE`, three programs on paper, the designs not proposed, the panel's view and the user's three answers | Built as the OpenSpec change `ref-type`: the spec `language/shared-records`, the reference's pages `REF TYPE`, `NEW` and `NOTHING`, and `DECISIONS.md` 2026-12-16 and 2026-12-17. What was left out is in `someday\language.md` |

## Archived 2026-12-21

| File | Content | Where its outcome lives |
|---|---|---|
| `72-own-ide.md` | An IDE of our own (2026-12-20): what FBIde and VisualFBEditor teach, what we have that an IDE would use, what any IDE needs, seven ways to build one, what beginner friendly means, the panel's view, the gpui prototype's four answers and the user's six answers | `DECISIONS.md` 2026-12-21: an IDE of our own on gpui, in the repo `..\qb64rust-ide`, Windows first. What the IDE is and the order it is built in: `..\qb64rust-ide\docs\studies\01-the-ide.md`. What this repo supplies for it: `studies\73` |

## Archived 2026-12-28

| File | Content | Where its outcome lives |
|---|---|---|
| `69-numbers-in-next.md` | How numbers work in `next` (2026-12-18): today's wrong answers, what other languages do, the five rules, what their checks cost in speed, and the panel's view | Built as the OpenSpec change `next-numbers`: the reference's chapter `numeric-semantics.md`, "Numbers in the edition next", chapters 4 and 6 to 8 of `docs\specification\`, and `DECISIONS.md` 2026-12-18 and 2026-12-28. What was left out, a type for colors, is in `someday\language.md` |

## Closed records

| File | Content (`study\00`'s document map until 2026-10-18) |
|---|---|
| `progress-record.md` | Closed record of what `STATUS.md` held until 2026-10-09: the per-change history of M0 to M2 step 8, unchanged |
| `support-record.md` | Closed record of the catalogue "What the compiler supports so far" that `crates\README.md` held until 2026-10-16 (to `m3-sound-handles`), unchanged: the code each feature lives in |

# 47. Review: the next big wins (completed parts)

The finished parts of `studies\47-next-wins-review.md`, moved here on 2026-11-29 under their own headings. The
active study keeps the gaps that are still open and question 2 of §8, whose order is not decided.

What moved:

- The note on study `44`, written the same day. Study `44` is archived; its outcome is the change
  `community-programs` and `verification\v70`.
- §2, the recommended order of the wins, and §7, the panel's view. Question 1 of §8 asked whether "first outside
  users" was the next milestone in that order. It was removed from the study on 2026-11-28 (commit `d16ee31f`)
  with no answer recorded. The items of the order that are not built are `SOMEDAY.md` rows (groups `release`,
  `real-programs`, `f1-help`, `ls-navigation`).
- Two gaps of §3 that are closed. QB64pe's new commits are now reviewed at each merge into `main` (`CLAUDE.md`
  working rule 7), and D-080 to D-084 take some of them. The hover now shows the first sentence of a word's
  reference page.
- The web target of §5. It is built (W0 to W2, M9 closed on 2026-11-28; `studies\51`).
- Question 3 of §8, answered on 2026-11-12.
- Moved on 2026-12-18: the gaps of §4, §5 and §6 built by release 0.8.0 (Unicode strings, string
  interpolation, copied arguments, comments in the hover, modules, lists and maps, WebAssembly and Apple
  silicon), and the answered part of question 2 of §8.
- Also on 2026-12-18: the two measurements and §4's "Where we lead". §1, "Where the project stands", was
  deleted, since `README.md`, `MANUAL.md`, `DECISIONS.md` (2026-12-05) and `STATUS.md` say the same.
- Moved on 2026-12-26: `$DEBUG` of §3, `TRY`/`CATCH` of §5, §6 and question 2 of §8, and the dependency manifest
  of §6.

**Written the same day, by another session:** `studies\44` (QB64 projects on GitHub, whose findings became the
OpenSpec change `community-programs` and nine fixes measured by `verification\v70`). Where this review and
study 44 overlap, study 44 has the measured figures and the detail. This one adds the comparison with QB64pe and
FreeBASIC, and the order of the wins.

Two measurements made for this review, on the host, release build at `ae2b5a2b`:

| Measurement | Result |
|---|---|
| `qb64rust -z` of a two-line program (check and C++ only) | 0.05 s |
| `qb64rust -x` of the same program, libqb's objects already built | 2.0 to 2.6 s |
| The executable of that program | 2.5 MB |

## 2. The next big wins, in the recommended order

1. **Reach: make it findable and installable.** The purpose is "a QB64 for anyone", and today no one else can
   find or install it without help. The `release` group of `SOMEDAY.md`: the check on a machine with no QB64pe
   (P2), the Marketplace and Open VSX listing (P3), one install with no prerequisites (P3), the user page
   "Differences from QB64pe" (P3), and the F1 link to the wiki (`f1-help`, P2).
2. **Real programs, and what the ports found.** The suites prove "the same as QB64pe"; only Civil War Strategy
   proves "programs people wrote work". Two changes decided on 2026-11-09 cover most of this: `community-programs`
   (a front-end check of pinned community clones) and `showcase` (about 30 programs written here, each a recorded
   corpus program). The `real-programs` rows of `SOMEDAY.md` (recordings of `tests\qbasic_testcases`, more
   programs with a license) remain beside them. The ports already named the fixes that matter:
   `CALL INTERRUPT` (the World War 2 port's `MOUSE.BAS`), a clear message for a QuickBASIC 4.5 binary file
   (`qb45-binary`, P2), a warning for a bare `CURDIR$` (P2) and for a `GOSUB` routine that leaves its SUB early
   (`gosub-stack`, P2).
3. **Editor features whose data already exists.** `$INCLUDE` links and workspace symbols (`ls-navigation`, P2),
   signature help, semantic tokens, snippets, layout as you type, comments above a SUB shown in hover, quick
   fixes attached to diagnostics.
4. **Fuzz the parser and the checker.** The language server reads half-typed code all day, and only the corpus
   reaches the checker. "No panic, exact round trip" is the lexer and parser's property (`SOMEDAY.md`, P4).
5. **Measure a precompiled header for libqb's headers.** A check takes 0.05 s and a build 2 s or more, nearly all
   of it the C++ compiler on libqb's headers (`SOMEDAY.md`, P4).

## 3. Gaps against QB64pe

- **Help.** No help text at all: hover shows a signature. The wiki's license is not asked about
  (`STATUS.md`, "Queued for later milestones").
- **Following upstream.** `..\QB64pe-latest` is 38 commits past the reference `16f629784e`: sub-millisecond
  `TIMER` (pull request 798), window content scaling, mouse fixes, the s-buffer handle fix. Only the audio lock
  (D-062) and `_BIT` parameters were taken. There is no routine for reading upstream's new commits.

- **`$DEBUG` is a no-op (D-017).** Not a gap: our debugger needs no such line, and the editor says so at
  `$DEBUG` (user, `DECISIONS.md` 2026-12-26).

## 4. Gaps against FreeBASIC

- **`BYVAL` parameters for BASIC procedures.** Built in 0.8.0 in another form: `PARAMS` copies every argument,
  and `BYREF` marks one that is shared (OpenSpec change `parameter-passing`).
- **Where we lead.** QuickBASIC and QB64 fidelity measured against both compilers, built-in graphics, sound,
  images and fonts, a program in a web page, and the editor, debugger, tests, coverage and lints.

## 5. Gaps against other modern BASICs

- **A web target.** QBJS runs QB64-style programs in the browser, which is how hobby games get shared and
  shown now. We produce a desktop executable only.
- **Unicode strings.** Ours were CP437 bytes, as QB64's. Built in 0.7.0: `$STRINGS:UTF8`, or the edition
  `next`, makes a program's strings UTF-8 (OpenSpec changes `utf8-strings`, `utf8-screen` and `utf8-input`).
- **Lists and maps.** Built in 0.6.0 (`COLLECTIONS`).
- **Exceptions.** The `TRY … CATCH … END TRY` block, built for 0.11.0 (`TRYCATCH`, OpenSpec change `try-catch`).

## 6. Gaps against modern languages generally

- **Editor:** doc comments in hover. The comment lines above a SUB or FUNCTION show in its hover (built
  2026-12-03).
- **Language:** modules (`MODULES`) and lists and maps (`COLLECTIONS`), built in 0.6.0, and string interpolation
  (`INTERPOLATION`), built in 0.8.0. `TRY`/`CATCH`, built for 0.11.0 (section 5).
- **Workflow:** a dependency manifest. `[dependencies]` in `qb64rust.toml`, `qb64rust.lock` and `qb64rust fetch`,
  built in 0.10.0 (OpenSpec change `project-dependencies`).
- **Portability:** WebAssembly (M9, closed 2026-11-28) and Apple silicon (OpenSpec change `m8-macos`).

## 7. The panel's view

- **Pragmatic engineer:** reach first. A compiler nobody else can install has one user. The release group is
  mostly checks and metadata, minutes of Claude's time each, and the user's time to publish.
- **QB64 engineer:** then the items the ports found. Language extensions split the community unless they sit
  behind a switch that a new project turns on and a port leaves off.
- **Compiler engineer:** decide the extension policy once. After that the PDS 7.1 features are small changes
  through the parser, `sema`, the IR and the emitter, one OpenSpec change each.
- **Rust engineer:** fuzzing is cheap now, with the lossless tree's round-trip property, and finds panics before
  users do.
- **Test engineer:** more recorded real programs are the weakest evidence today; the suites all say the same
  thing about the same programs.
- **A new user**, added because reach is the subject: install friction and no help text matter more than any
  feature on these lists.

**Recommendation:** the next milestone is "first outside users": the `release` group, then the `real-programs`
group with the port-found fixes (`CALL INTERRUPT`, `qb45-binary`, the two warnings), then the P2 and P3 editor
rows. In parallel, one decision from the user: whether language extensions are allowed behind a switch, with the
PDS 7.1 table as the first case.

## 8. What the user decides

1. Is "first outside users" the next milestone, in the order above? (Removed 2026-11-28, no answer recorded.)
2. Are language extensions allowed behind a switch, PDS 7.1 first? Or is the dialect fixed at QB64pe's?
   **Answered** but for the order: allowed, behind a switch (user, `DECISIONS.md` 2026-11-11), whose shape is
   one per feature with groups, declared per file (user, `DECISIONS.md` 2026-11-18). The order of the extensions
   not yet built stays in the active study.
3. Should upstream's commits since `16f629784e` be reviewed as a routine, for example at each merge into `main`?
   **Answered:** yes, at each merge into `main` (user, `DECISIONS.md` 2026-11-12).

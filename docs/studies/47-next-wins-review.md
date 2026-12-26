# 47. Review: the next big wins, and the gaps against other compilers

Written 2026-11-09, in answer to the user's question "What are the next big wins? What are the big gaps in
what we offer compared to QB64pe, to other modern BASIC languages, to FreeBASIC, and to other modern languages
generally?". It is a review, so it stays active until the user has answered it (`AGENTS.md` working rule 7).
Nothing here is decided. It lists only what is missing. Its finished parts (§2, §7, answered questions, closed
gaps) moved to `archive\47-next-wins-review-completed.md`.

**Sources.** The state of the project comes from `STATUS.md`, `ROADMAP.md` (deleted 2026-11-28), `DECISIONS.md`, `SOMEDAY.md`, `DIVERGENCES-QB64PE.md`,
`UPSTREAM.md`, `MANUAL.md`, `vscode\README.md`, `crates\README.md` and the merged specs under `openspec\specs\`.
What FreeBASIC, the other BASICs and the modern languages offer comes from Claude's general knowledge, not from a
search or from reading their sources (FreeBASIC's clone is reference only, `AGENTS.md` working rule 3). Study
`43` is the earlier answer on modern languages' tools.

## 3. Gaps against QB64pe

- **Platforms.** No Intel Mac, no 32-bit Windows or Linux, no ARM Linux or ARM Windows. ARM Windows
  would test libqb's reliance on x86 memory order (`SOMEDAY.md`, "Option E of the runtime's six").
- **Debugger.** No watchpoint on a `STRING` or a `_FLOAT`, which QB64pe has (`SOMEDAY.md`, group `debugger`).
- **Language leftovers.** `CHAIN` to a program that exists is untested, and the
  member-array, `VARPTR` and `_MEM` edge forms of `SOMEDAY.md` are still "not supported yet".
- **IDE odds and ends.** The ASCII chart, the RGB mixer, export as HTML or forum markup, converting a QB 4.5
  binary file, purge of build files, run without keeping the executable.

## 4. Gaps against FreeBASIC

From general knowledge of FreeBASIC, not from its sources.

- **Native code generation.** FreeBASIC emits assembly or C and needs no 460 MB toolchain install; a hello world
  is tens of kilobytes. Ours is 0.82 MB on Windows and 0.25 MB on Linux, and builds through clang or g++.
- **Libraries.** Static and shared library output, and bindings to many C libraries.
- **Language.** Types with methods, constructors and destructors, operator overloading, pointers, function
  pointers, default parameters for BASIC procedures, threads, a C-style preprocessor with macros,
  inline assembly.
- **Targets.** DOS, 32-bit, ARM.

## 5. Gaps against other modern BASICs

VB.NET, Xojo, Gambas, PureBasic, twinBASIC, B4X, BlitzMax, SmallBASIC and QBJS, from general knowledge.

- **GUI forms and a designer.** VB.NET, Xojo, Gambas and twinBASIC build windowed applications from forms. QB64
  programs draw their own screens. A form builder is studied in `..\basic-renaissance\09-form-builder.md`.
- **Classes.** Methods on types.
- **Unicode on a text screen.** In a UTF-8 program, a text screen and a built-in font show only code page
  437's characters, and `?` for any other (`SOMEDAY.md`, group `encoding`).
- **Mobile.** B4X and Xojo build for phones. Native mobile builds are studied in `studies\51`, not built.

## 6. Gaps against modern languages generally

The tools of study `43` that are not built:

- **Editor:** quick fixes on most diagnostics, inlay hints for implicit types and
  parameter names, doc comments in signature help, semantic highlighting.
- **Workflow:** run a selection or a scratch file, a timing profiler on the procedure stack of `--call-trace`,
  `--watch`, a web playground (proposed in `studies\61`, not built). The editor's part of
  `[dependencies]`: completion, hover and an "add library" command (`studies\50` §6.4 step 2).
- **Language:** default and optional parameters, procedures as values, methods on a `TYPE`. `FINALLY` in the `TRY`
  block is decided and comes after 0.11.0 (user, `DECISIONS.md` 2026-12-26).
- **Portability:** ARM Linux and ARM Windows.

The language items here, and in sections 4 and 5, are built as extensions behind the switch (user,
`DECISIONS.md` 2026-11-11 and 2026-11-18), and join the `next` edition.

## 8. What the user decides

2. In which order are the remaining language extensions of `studies\48` §5 built: default parameters, methods
   on a `TYPE`, references to procedures? Extensions are allowed behind a switch, one per
   feature with groups, declared per file (user, `DECISIONS.md` 2026-11-11 and 2026-11-18).

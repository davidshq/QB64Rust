# 47. Review: the next big wins, and the gaps against other compilers

Written 2026-11-09, in answer to the user's question "What are the next big wins? What are the big gaps in
what we offer compared to QB64pe, to other modern BASIC languages, to FreeBASIC, and to other modern languages
generally?". It is a review, so it stays active until the user has answered it (`CLAUDE.md` working rule 7).
Nothing here is decided. Its finished parts (§2, §7, answered questions, closed gaps) moved to
`archive\47-next-wins-review-completed.md` on 2026-11-29.

**Sources.** The state of the project comes from `STATUS.md`, `ROADMAP.md`, `SOMEDAY.md`, `DIVERGENCES-QB64PE.md`,
`UPSTREAM.md`, `MANUAL.md`, `vscode\README.md`, `crates\README.md` and the merged specs under `openspec\specs\`.
What FreeBASIC, the other BASICs and the modern languages offer comes from Claude's general knowledge, not from a
search or from reading their sources (FreeBASIC's clone is reference only, `CLAUDE.md` working rule 3). Study
`43` is the earlier answer on modern languages' tools; its lints are built since (`DECISIONS.md` 2026-11-06).

Two measurements made for this review, on the host, release build at `ae2b5a2b`:

| Measurement | Result |
|---|---|
| `qb64rust -z` of a two-line program (check and C++ only) | 0.05 s |
| `qb64rust -x` of the same program, libqb's objects already built | 2.0 to 2.6 s |
| The executable of that program | 2.5 MB |

## 1. Where the project stands

- Language parity with QB64pe 4.7.0 is in effect complete: every corpus program the old compiler accepts
  compiles, upstream's tests pass at 401 of 404, and 3,890 verification programs are on `pass.list`. What is
  left is edge forms, each a row of `SOMEDAY.md` "Deferred QB64pe features".
- The tooling goes beyond QB64pe's IDE: a language server, a formatter, a debugger by BASIC line, unit tests in
  BASIC, statement coverage, value tracing, five lints and the fixes switch.
- Windows x64 and Linux x64 are released (`vscode-v0.3.0`). macOS is postponed. No milestone is open.
- The compiler is a Rust front end and C++ emitter over a copy of libqb. Everything a user sees at run time is
  libqb's, and the runtime ABI is QB64pe's.

## 3. Gaps against QB64pe

- **Platforms.** No macOS, no 32-bit Windows or Linux, no ARM. The runtime ABI's reliance on x86 memory order
  gates ARM and Apple silicon (`SOMEDAY.md`, "Redesign the runtime ABI").
- **Language leftovers.** `$DEBUG` is a no-op (D-017), `CHAIN` to a program that exists is untested, and the
  member-array, `VARPTR` and `_MEM` edge forms of `SOMEDAY.md` are still "not supported yet".
- **IDE odds and ends.** The ASCII chart, the RGB mixer, export as HTML or forum markup, converting a QB 4.5
  binary file, purge of build files, run without keeping the executable.

## 4. Gaps against FreeBASIC

From general knowledge of FreeBASIC, not from its sources.

- **Native code generation.** FreeBASIC emits assembly or C and needs no 460 MB toolchain install; a hello world
  is tens of kilobytes. Ours is 2.5 MB and builds through clang or g++.
- **Separate compilation and libraries.** Several modules compiled and linked, static and shared library output,
  bindings to many C libraries. We have one main module plus `$INCLUDE`, and `DECLARE LIBRARY` for C.
- **Language.** Namespaces, types with methods, constructors and destructors, operator overloading, pointers,
  function pointers, `BYVAL` and default parameters for BASIC procedures, threads, a C-style preprocessor with
  macros, inline assembly, a `-lang qb` dialect beside its own.
- **Targets.** DOS, 32-bit, ARM.
- **Where we lead.** QuickBASIC and QB64 fidelity measured against both compilers, built-in graphics, sound,
  images and fonts, and the editor, debugger, tests, coverage and lints.

## 5. Gaps against other modern BASICs

VB.NET, Xojo, Gambas, PureBasic, twinBASIC, B4X, BlitzMax, SmallBASIC and QBJS, from general knowledge.

- **GUI forms and a designer.** VB.NET, Xojo, Gambas and twinBASIC build windowed applications from forms. QB64
  programs draw their own screens.
- **Classes, collections, exceptions.** Methods on types, lists and dictionaries, `TRY`/`CATCH`.
- **Unicode strings.** Ours are CP437 bytes, as QB64's.
- **Mobile.** B4X and Xojo build for phones.

## 6. Gaps against modern languages generally

The tools of study `43`, less what is built since:

- **Editor:** quick fixes, inlay hints for implicit types and parameter names, doc comments in hover and
  signature help, semantic highlighting.
- **Workflow:** a dependency manifest for shared `.bi`/`.bm` libraries, run a selection or a scratch file, a
  timing profiler on the coverage instrumentation, `--watch`, a web playground.
- **Language:** modules or namespaces, `TRY`/`CATCH`, default and optional parameters, procedures as values,
  growable lists and maps, string interpolation.
- **Portability:** a WebAssembly or ARM target, which the runtime redesign row gates.

Every language item here, and in sections 4 and 5, is an extension QB64pe would reject. A program that used one
would no longer build with QB64pe. So each needs a decision and a switch, as the 40-character names row and the
PDS 7.1 table of `SOMEDAY.md` already say. That policy decision has not been made.

## 8. What the user decides

2. Are language extensions allowed behind a switch, PDS 7.1 first? Or is the dialect fixed at QB64pe's?
   **Answered** but for the order: allowed, behind a switch (user, `DECISIONS.md` 2026-11-11), whose shape is
   one per feature with groups, declared per file (user, `DECISIONS.md` 2026-11-18). Which comes first is open.

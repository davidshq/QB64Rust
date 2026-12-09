# 47. Review: the next big wins, and the gaps against other compilers

Written 2026-11-09, in answer to the user's question "What are the next big wins? What are the big gaps in
what we offer compared to QB64pe, to other modern BASIC languages, to FreeBASIC, and to other modern languages
generally?". It is a review, so it stays active until the user has answered it (`CLAUDE.md` working rule 7).
Nothing here is decided. Its finished parts (§2, §7, answered questions, closed gaps) moved to
`archive\47-next-wins-review-completed.md`.

**Sources.** The state of the project comes from `STATUS.md`, `ROADMAP.md` (deleted 2026-11-28), `DECISIONS.md`, `SOMEDAY.md`, `DIVERGENCES-QB64PE.md`,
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

- Language parity with QB64pe 4.7.0 is reached: every corpus program the old compiler accepts compiles,
  QB64pe's own tests pass at 401 of 404, and 4,592 verification programs are on `pass.list`. What is left is
  edge forms, each a row of `SOMEDAY.md` "Deferred QB64pe features".
- The goal is wider now: a modern general-purpose language that competes with Go, C#, JavaScript and C++
  (user, `DECISIONS.md` 2026-12-05). New work is not held to QB64pe compatibility (`CLAUDE.md` working rule
  20). An old program keeps QB64pe's behavior when built without the modern settings.
- The language moves forward through extensions, each turned on per file with `$EXTENSIONS` or in
  `qb64rust.toml`, or all at once with `edition = "next"`. Built: `ENUM` (released in 0.5.0), and in 0.6.0
  `MODULES` (`IMPORT` and module files), `COLLECTIONS` (lists and maps, `FOR EACH`) and `CALLPARENS`
  (`Show(3, 4)` calls a SUB). Source files may be UTF-8 when they say so; strings at run time are still code page 437.
- The tooling goes beyond QB64pe's IDE: a language server with signature help and include links, a formatter
  with rewrites, a debugger by BASIC line, unit tests in BASIC, statement coverage, value tracing, 14 lints,
  the fixes switch, a call stack in runtime error messages, and `qb64rust init` for a new project.
- Windows x64, Linux x64 and macOS on Apple silicon are released (`v0.5.0`). The wasm target builds a window
  program into a web page; it ships as experimental (milestone M9, closed 2026-11-28). No milestone is open.
- Documentation: a website built from `docs\`, with the manual, the language reference, a cookbook and a
  tutorial. Shift+F1 opens our own reference page for the word at the cursor, not the QB64pe wiki.
- The compiler is a Rust front end and C++ emitter over a copy of libqb. Everything a user sees at run time is
  libqb's, and the runtime ABI is QB64pe's.
- Next, in `STATUS.md`: Unicode strings stage 1 (`studies\62` §7), the guide's topic guides, and dependencies
  per project (`studies\50` §6.4).

## 3. Gaps against QB64pe

- **Platforms.** No Intel Mac, no 32-bit Windows or Linux, no ARM Linux or ARM Windows. macOS on Apple
  silicon ran its suites three times with no failure from libqb's reliance on x86 memory order. ARM Windows is
  the target that would test it again (`SOMEDAY.md`, "Option E of the runtime's six").
- **Language leftovers.** `$DEBUG` is a no-op (D-017), `CHAIN` to a program that exists is untested, and the
  member-array, `VARPTR` and `_MEM` edge forms of `SOMEDAY.md` are still "not supported yet".
- **IDE odds and ends.** The ASCII chart, the RGB mixer, export as HTML or forum markup, converting a QB 4.5
  binary file, purge of build files, run without keeping the executable.

## 4. Gaps against FreeBASIC

From general knowledge of FreeBASIC, not from its sources.

- **Native code generation.** FreeBASIC emits assembly or C and needs no 460 MB toolchain install; a hello world
  is tens of kilobytes. Ours is 2.5 MB and builds through clang or g++.
- **Separate compilation and libraries.** Several modules compiled and linked, static and shared library output,
  bindings to many C libraries. We have modules (`IMPORT`, behind `MODULES`) beside `$INCLUDE`, and
  `DECLARE LIBRARY` for C, but no library output and no dependencies per project yet.
- **Language.** Types with methods, constructors and destructors, operator overloading, pointers, function
  pointers, `BYVAL` and default parameters for BASIC procedures, threads, a C-style preprocessor with macros,
  inline assembly. Its `-lang qb` dialect beside its own is close to our editions (`edition = "next"`).
- **Targets.** DOS, 32-bit, ARM.
- **Where we lead.** QuickBASIC and QB64 fidelity measured against both compilers, built-in graphics, sound,
  images and fonts, a program in a web page, and the editor, debugger, tests, coverage and lints.

## 5. Gaps against other modern BASICs

VB.NET, Xojo, Gambas, PureBasic, twinBASIC, B4X, BlitzMax, SmallBASIC and QBJS, from general knowledge.

- **GUI forms and a designer.** VB.NET, Xojo, Gambas and twinBASIC build windowed applications from forms. QB64
  programs draw their own screens. A form builder is studied in `..\basic-renaissance\09-form-builder.md`.
- **Classes and exceptions.** Methods on types and `TRY`/`CATCH`. Lists and maps are built (`COLLECTIONS`).
- **Unicode strings.** Ours are CP437 bytes, as QB64's. Source files may be UTF-8, and
  Unicode strings at run time are the next step (`studies\62`, stage 1).
- **Mobile.** B4X and Xojo build for phones. Our web target runs in a phone's browser; native mobile builds
  are studied in `studies\51`, not built.

## 6. Gaps against modern languages generally

The tools of study `43` that are not built:

- **Editor:** quick fixes on most diagnostics (there is one today), inlay hints for implicit types and
  parameter names, doc comments in hover and signature help, semantic highlighting.
- **Workflow:** run a selection or a scratch file, a timing profiler on the coverage instrumentation,
  `--watch`, a web playground (proposed in `studies\61`, not built). A dependency manifest is decided and comes
  after modules (`studies\50` §6.4, `DECISIONS.md` 2026-12-06).
- **Language:** `TRY`/`CATCH`, default and optional parameters, procedures as values, methods on a `TYPE`,
  string interpolation. Modules and lists and maps are built.
- **Portability:** ARM Linux and ARM Windows. WebAssembly and Apple silicon are built.

The language items here, and in sections 4 and 5, are built as extensions behind the switch (user,
`DECISIONS.md` 2026-11-11 and 2026-11-18), and join the `next` edition.

## 8. What the user decides

2. Are language extensions allowed behind a switch, PDS 7.1 first? Or is the dialect fixed at QB64pe's?
   **Answered** but for the order: allowed, behind a switch (user, `DECISIONS.md` 2026-11-11), whose shape is
   one per feature with groups, declared per file (user, `DECISIONS.md` 2026-11-18). Built: `ENUM`, `MODULES`,
   `COLLECTIONS` and `CALLPARENS`. Unicode strings stage 1 is next (`STATUS.md`). The order of the rest of `studies\48` §5
   (default and `BYVAL` parameters, string interpolation, methods on a `TYPE`, references to procedures,
   `TRY`/`CATCH`) is open.

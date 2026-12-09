# 52. A standard library for QB64Rust: completed parts

Parts of `studies\52-standard-library.md` moved here on 2026-12-09, under the same headings. They are the two
questions of §4, answered by the user on 2026-12-06 (`DECISIONS.md`), and the recommendation that asked for
them. Read only when needed (`CLAUDE.md` working rule 7).

## 4. Questions for the user

1. **The standard library:** should QB64Rust have one, and in which of §3's forms? The recommendation is all three
   in combination: built-in words for process capture, lists and maps; our own BASIC library for JSON, INI files,
   dates, strings, paths, arguments and sorting; others' libraries fetched for the rest.
   **Answered:** a set of modules shipped with the compiler, so process capture is a module's function, not a
   word. Lists and maps went into the language as the extension `COLLECTIONS`.
2. **Others' code:** may QB64Rust ship or fetch libraries of these collections (MIT, MIT-0 and public domain), or
   should everything in a standard library be written fresh? `CLAUDE.md` working rule 3 covers none of them.
   **Answered:** written fresh. Others' libraries are fetched only as a project's dependencies (`studies\50`
   §6.4).

## 5. The panel's view

**Recommendation** as written on 2026-11-16: answer §4. Then add one `SOMEDAY.md` row for each standard item of
§2 (process capture first, among the extension words).

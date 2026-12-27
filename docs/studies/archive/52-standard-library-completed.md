# 52. A standard library for QB64Rust: completed parts

Parts of `studies\52-standard-library.md` moved here on 2026-12-09, under the same headings. They are the two
questions of §4, answered by the user on 2026-12-06 (`DECISIONS.md`), and the recommendation that asked for
them. How §3's three ways were to be combined, and the panel's advice that is built or decided, followed on
2026-12-27. Read only when needed (`CLAUDE.md` working rule 7).

## 3. Three ways to provide a standard library

The proposal of 2026-11-16 combined them: built-in words for lists, maps and process capture, our own BASIC library
for the rest, and others' libraries for what we do not write. The user chose the form on 2026-12-06 (§4 below).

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

- **QB64 engineer:** our own BASIC library should compile with QB64pe too. The user decided otherwise on 2026-12-06.
- **Compiler/languages engineer:** lists and maps belong in the language, where the checker knows their element
  types (`studies\48`). Built as the extension `COLLECTIONS`.
- **Rust engineer:** Toolbox64's `HashTable` shows the shape of built-in maps: a thin layer over C++'s
  `unordered_map`.

**Recommendation** as written on 2026-11-16: answer §4. Then add one `SOMEDAY.md` row for each standard item of
§2 (process capture first, among the extension words).

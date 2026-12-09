# 48. Language features: completed parts

Parts of `studies\48-language-feature-comparison.md` moved here on 2026-11-29, under the same headings. They
are about the web target, which is built: W0 to W2 of `studies\51`, milestone M9, closed on 2026-11-28
(`DECISIONS.md`). The reference chapter is `docs\reference\chapters\wasm-target.md`. The ARM Linux and ARM
Windows targets stay open in the active study. Read only when needed (`CLAUDE.md` working rule 7).

## 2. Tooling

The row as written on 2026-11-11:

| Feature | Python | C / C++ | Rust | Go | JavaScript | QB64Rust |
|---|---|---|---|---|---|---|
| Web target | Pyodide | Emscripten | WebAssembly | WebAssembly | Native | None |

## 3. What stands out

- **Tooling gaps:** no package manager, no web target, and no ARM or macOS build.

## 4. The missing features, one by one

Moved here on 2026-12-09: the rows of features built since, as extensions. Enums are `ENUM` (release
0.5.0), lists and maps are `COLLECTIONS`, and modules are `MODULES` (`DECISIONS.md` 2026-12-06 and
2026-12-07). macOS on Apple silicon is built (release 0.5.0).

### 4.2 Worth adding, in a small form

| Feature | For | Against | Small form |
|---|---|---|---|
| Enums | Replaces runs of `CONST`; the checker can catch a wrong value. No runtime work | Little, beyond the new keyword | `ENUM … END ENUM` that compiles to constants |
| Lists and maps | The biggest practical gap. Programs today hand-roll `REDIM _PRESERVE` and linear searches | Without generics, each needs a typed built-in form. Rules are needed for `TYPE` members, parameters and file I/O of these values | Two built-in containers with a declared element type |

### 4.3 Worth it, but gated on other work

- **Namespaces or modules.**
  - For: every name is global today, so libraries prefix everything. A package manager depends on this.
  - Against: name resolution is where most of the measured QB64pe behaviors live, so the regression risk is
    the highest of any item. It needs its own OpenSpec design.
- **macOS**, from the entry "ARM and macOS targets": it waited on the runtime redesign row in `SOMEDAY.md`,
  because the runtime ABI relies on x86 memory order. On Apple silicon its suites ran three times with no
  failure from that reliance (`m8-macos` task 6.5).

- **Web, ARM and macOS targets.**
  - For: a web build is how hobby games get shared today.
  - Against: all three wait on the runtime redesign row in `SOMEDAY.md`, because the runtime ABI relies on
    x86 memory order. macOS is already postponed (`DECISIONS.md` 2026-11-07).

The web target did not wait for the runtime redesign. W0.5 made libqb's thread flags `std::atomic`, as libqb
edits (`studies\51` §8).

## 5. The panel's view

The recommendation as written on 2026-11-11, moved here on 2026-12-09 once its first items were built:

**Recommendation:** answer question 2 of `studies\47` section 8 first (answered the same day: extensions go
behind a switch, `DECISIONS.md` 2026-11-11). Then build in this order: enums, default and `BYVAL` parameters,
interpolation, lists and maps, methods, procedure references, `TRY`/`CATCH`.

- **Rust engineer:** lists and maps are the only item with real runtime code. Keep it a thin layer over C++
  containers.

What was built instead, in order, each as the user chose: enums, modules, lists and maps, and `CALLPARENS`.

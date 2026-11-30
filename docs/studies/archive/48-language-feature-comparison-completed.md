# 48. Language features: completed parts

Parts of `studies\48-language-feature-comparison.md` moved here on 2026-11-29, under the same headings. They
are about the web target, which is built: W0 to W2 of `studies\51`, milestone M9, closed on 2026-11-28
(`DECISIONS.md`). The reference chapter is `docs\reference\chapters\wasm-target.md`. The ARM and macOS targets
stay open in the active study. Read only when needed (`CLAUDE.md` working rule 7).

## 2. Tooling

The row as written on 2026-11-11:

| Feature | Python | C / C++ | Rust | Go | JavaScript | QB64Rust |
|---|---|---|---|---|---|---|
| Web target | Pyodide | Emscripten | WebAssembly | WebAssembly | Native | None |

## 3. What stands out

- **Tooling gaps:** no package manager, no web target, and no ARM or macOS build.

## 4. The missing features, one by one

### 4.3 Worth it, but gated on other work

- **Web, ARM and macOS targets.**
  - For: a web build is how hobby games get shared today.
  - Against: all three wait on the runtime redesign row in `SOMEDAY.md`, because the runtime ABI relies on
    x86 memory order. macOS is already postponed (`DECISIONS.md` 2026-11-07).

The web target did not wait for the runtime redesign. W0.5 made libqb's thread flags `std::atomic`, as libqb
edits (`studies\51` §8).

# 48. Language features: completed parts

Parts of `studies\48-language-feature-comparison.md` moved here on 2026-11-29, under the same headings. They
are about the web target, which is built: W0 to W2 of `studies\51`, milestone M9, closed on 2026-11-28
(`DECISIONS.md`). The reference chapter is `docs\reference\chapters\wasm-target.md`. The ARM Linux and ARM
Windows targets stay open in the active study. Read only when needed (`CLAUDE.md` working rule 7).

Moved on 2026-12-26, under §4.2, §4.3, §4.5 and §5 below: string interpolation, `BYVAL` parameters, `TRY`/`CATCH`,
Unicode strings and the package manager. Each is built.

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
| Default and `BYVAL` parameters | Removes the hand copies that ports write today. `BYVAL` is already a `SOMEDAY.md` row (`pds-switch`) from the PDS 7.1 ports | How an argument is passed follows QB64pe's measured rules. By reference only for a plain variable of exactly the parameter's type, of the same width with the other signedness, or `_INTEGER64` to `_OFFSET`. A `_BIT` variable passes by reference only to a `_BIT` of its width, and a `_BIT` array element is a compile error there. Everything else is a copy (spec `language/procedures`, "Argument passing"; `verification\v21_b_passing`, `v67_c_signs`). With `PARAMS` (edition `next`, 2026-12-15) every argument is a copy and `BYREF` marks a shared one, so a BASIC procedure needs no `BYVAL`. Defaults are not built | Both, for BASIC procedures |
| String interpolation | Much easier to read than `+` and `STR$`. Front-end work, if the checker lowers it to concatenation and a number-to-text call, which the IR already has | `STR$(5)` gives `" 5"` with a blank where the sign would be (`docs\reference\entries\str-str.md`), so the number format needs a ruling. `_TOSTR$` already gives the text with no blank (`_tostr-str.md`) | A marked literal that expands to concatenation. Built: `$"…{expr}…"`, the language extension `INTERPOLATION`, a number as `_TOSTR$` gives it (OpenSpec change `string-interpolation`, 2026-12-14) |
| `TRY`/`CATCH` | `ON ERROR GOTO` is global and `RESUME` is hard to follow. A local handler is what every newcomer expects | It must coexist with `ON ERROR`, `RESUME NEXT` and `GOSUB` in the same program. This has the most correctness risk in this group. `ON ERROR`'s handler cannot serve as the model: the runtime runs a handler by calling `QBMAIN` again from the statement boundary (`crates\codegen-cpp\src\lib.rs`, the "Error handling" comment). So a handler lives in the main module, and a `CATCH` inside a SUB needs a lowering of its own. Claude's inference, not tried: test the error after each statement of the `TRY` block and jump | Catch runtime error codes only; no user exception types |

Of the last three rows:

- **`BYVAL`** was built in another form. `PARAMS` copies every argument, and `BYREF` marks a shared one (release
  0.8.0). Default parameters stay in the active study.
- **`TRY`/`CATCH`** is built for 0.11.0 (`TRYCATCH`, OpenSpec change `try-catch`). It works in a SUB and beside
  `ON ERROR`.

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

- **Unicode strings.**
  - For: file names, text files and the web are all UTF-8 now.
  - Against: strings are bytes everywhere: `LEN`, `MID$`, `ASC`, fixed-length strings, record files. Changing
    the string type breaks old programs.
  - Small form: keep byte strings and add UTF-8 helper functions and a UTF-8 source file option. The source
    file option is built (`'$ENCODING:UTF8`); the rest is designed in `studies\62` §7.

Unicode strings are built (release 0.7.0): `$STRINGS:UTF8`, or the edition `next`, makes a program's strings
UTF-8, and the standard module `Text` counts and cuts by character.

### 4.5 Tooling

- **Package manager.**
  - For: shared `.bi` and `.bm` libraries exist; the `community-programs` change pinned 66 repositories.
  - Against: it is a staying cost (a manifest format, a fetch tool, version rules).
  - Small form, decided (`DECISIONS.md` 2026-12-06): a `[dependencies]` table in `qb64rust.toml` that fetches
    a pinned git commit, with a lock file and `qb64rust fetch`.

Built in release 0.10.0 (OpenSpec change `project-dependencies`).

## 5. The panel's view

The recommendation as written on 2026-11-11, moved here on 2026-12-09 once its first items were built:

**Recommendation:** answer question 2 of `studies\47` section 8 first (answered the same day: extensions go
behind a switch, `DECISIONS.md` 2026-11-11). Then build in this order: enums, default and `BYVAL` parameters,
interpolation, lists and maps, methods, procedure references, `TRY`/`CATCH`.

- **Rust engineer:** lists and maps are the only item with real runtime code. Keep it a thin layer over C++
  containers.

What was built instead, in order, each as the user chose: enums, modules, lists and maps, and `CALLPARENS`.

The recommendation as it stood until 2026-12-26:

**Recommendation:** build in this order: default and `BYVAL` parameters, interpolation, methods, procedure
references, `TRY`/`CATCH`. Interpolation is built (2026-12-14). In place of `BYVAL`, `PARAMS` copies every
argument and marks a shared one `BYREF` (2026-12-15); defaults are not built. The order is the user's to choose (question 2 of `studies\47` section 8). One
place is already fixed: the foreign-object type of `studies\53` stage 3 comes last, after these (user,
`DECISIONS.md` 2026-12-06).

The panel's remarks on what was built by then:

- **Pragmatic engineer:** interpolation is front-end work with little risk.
- **Compiler engineer:** decide the switch policy once. `TRY`/`CATCH` and namespaces need real designs.
- **A newcomer from Python or JavaScript:** interpolation is missed in the first hour.

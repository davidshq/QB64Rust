# 73. The IDE: where its study is, and what this repo supplies

**Status:** open while the IDE's own study is. Written by Claude on 2026-12-21, at the user's request: "Maybe
we should have a stub in QB64Rust that points to a fuller study in the IDE."

## 1. Where things are

The project has an IDE of its own beside the VS Code extension. It is in a repo of its own,
`..\qb64rust-ide`, native Rust on gpui, Windows first (`DECISIONS.md` 2026-12-21, the user's rulings).

- **What the IDE is, what it looks like and the order it is built in**:
  `..\qb64rust-ide\docs\studies\01-the-ide.md`. Its questions for the user are in its §11.
- **Why an IDE, the ways to build one and the prototype's results**: `studies\archive\72`.
- **The IDE's plans, specs and decisions** go in its repo, not here, as a game port's do (working rule 2).
  What comes here is what the compiler, the language server or the debug adapter must do for it.

## 2. The rule between the two repos

The IDE knows nothing about BASIC itself. Everything about the language comes from `qb64rust lsp`,
`qb64rust dap` and `qb64rust`. When the IDE needs to know something new, the server gains a request, and
the VS Code extension can use it too. This is the IDE study's rule 8, and the advice of the compiler
engineer in `studies\archive\72` §9: "keep one engine". The user approved the rule on 2026-12-21 (the IDE's
`docs\DECISIONS.md`).

The IDE is a full-featured one, for anyone who writes BASIC, and does not send people to VS Code (user,
2026-12-21; the IDE's `docs\DECISIONS.md`). The VS Code extension stays beside it.

## 3. What this repo supplies

| Need | State here | Where it is tracked |
|---|---|---|
| Messages in plain words for the commonest beginner's mistakes | Five of twenty read poorly (`studies\55` §9) | `someday\tools.md`, group `beginner-messages` |
| A release the installer can take the compiler and the C++ toolchain from | Yes, as they are. The IDE's installer trial (2026-12-21, its `installer\README.md`) took `qb64rust-win-x64-0.9.0.zip` unchanged, and the llvm-mingw zip checked and unpacked by `qb64rust toolchain install --from-zip`. It found one bug here: a space in the compiler's own path failed every build, fixed after 0.9.0. A program in a folder with a space still does not build (`STATUS.md`, known bugs) | `STATUS.md`, known bugs |
| A report of a program's time per SUB | Not built. `--coverage` counts how often each line ran | Not tracked yet |
| An evaluator of BASIC expressions and statements in the debug adapter, for an Immediate tab | Not built. A watch takes names only | `someday\tools.md`, group `debugger` |
| The results of `qb64rust test` as each test ends, for a list in the window | Built: `qb64rust test --format json` writes one JSON line for each test as it ends | |
| The SUBs and FUNCTIONs of a whole program | Built: the request `qb64rust/program` | |
| The reference page of the word under the cursor | Built: `qb64rust/helpPage`, answered from the current text since 2026-12-21 | |
| A file's encoding, code page 437 or UTF-8 | Built: `qb64rust/documentEncoding` says what the editor uses, and `qb64rust/declaredEncoding` answers what the file declares | |
| The `$INCLUDE` lines that name a file, when it is renamed or moved | Built: the request `workspace/willRenameFiles`. The IDE's side is its change `window-and-files` | |
| Stepping, breakpoints and variables | Built: `qb64rust dap`, which the IDE's debugger runs on | |

A row stays when it is built, and then says what supplies it. A new one is added when the IDE asks for something.

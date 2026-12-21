# 72. An IDE of our own: what FBIde teaches, and what it would take

**Status:** open until the user answers §10. Written by Claude on 2026-12-20, at the user's request: "What
should/can we learn from this? https://github.com/albeva/fbide Do a study (not necessarily centered on this)
regarding what it would take to build our own IDE for QB64Rust. VSC is good, but it's also not super beginner
friendly."

The recommendations and the judgments are Claude's, and the panel is role-played by Claude. Two rulings of the
user's bear on it: the purpose, "a QB64 programmer installs one thing … and has an editor, a compiler and a
debugger" (`DECISIONS.md` 2026-10-26), and the decision of 2026-10-02, "Do not port the text-mode IDE. Reach
IDE feature parity with a VS Code extension". §9 says how this study stands to the second.

## 1. Short answer

- **An IDE of our own is within reach, because the hard parts exist.** The language server, the debug adapter,
  the formatter, the reference pages and the examples are all outside VS Code already. What is missing is a
  window: an editor component, the panels around it, and an installer.
- **FBIde shows the size.** One author rewrote it with Claude Code and OpenSpec. It is 1.6 MB of C++ in 215
  files, and about a third of that is language analysis, formatting and a Markdown viewer, which we would not
  write (§3).
- **Two ways are worth a prototype, and the native one goes first.** Native: Rust on gpui, with the code
  editor of the library `gpui-component` (§6, option F). Web: a small desktop shell with a web user
  interface, Tauri with CodeMirror or Monaco as the editor (option D). Both talk to `qb64rust lsp` and
  `qb64rust dap`. F is one language and no web view. D reuses the extension's TypeScript that is free of
  VS Code (2,343 of its 5,355 lines), shows the reference pages as they are, and can show a program's web build beside its code, which
  is an open question in a VS Code webview (`studies\55` §5; §6, option D).
- **Build a prototype first, and keep the extension.** The prototype is one window with an editor, a Run
  button, the errors and help. It answers four questions that decide the rest (§9). The VS Code extension
  stays for people who want VS Code.

## 2. What FBIde is

FBIde is an IDE for FreeBASIC. The repository was read on 2026-12-20 at commit `3c5d746` of 2026-12-17: its
README, `CLAUDE.md`, `change-log.md`, `docs/intellisense_ideas.md`, its file list and its releases. Its
source files were not read, and it was not built or run.

| Fact | Value |
|---|---|
| License | Code MIT. Artwork CC BY-NC-ND 4.0. Some icons GPL v2 (Dev-C++) |
| Built on | C++23, wxWidgets 3.4 linked statically, the Scintilla editor with a Lexilla lexer of its own |
| Author and pace | One author, 924 commits. The repository was created on 2026-04-11; release 0.5.0 came on 2026-06-21 and 0.5.3 on 2026-12-17 |
| How it is written | With Claude Code and OpenSpec: it has a `CLAUDE.md`, `.claude\skills\openspec-*` and `openspec\specs\` |
| Size of the code | 215 source files, 1.6 MB. 44 test files, 462 KB |
| Size of a release | The Windows 64-bit zip is 4.6 MB. The installer with FreeBASIC inside is 45 MB |
| Platforms | Windows (x86, x64, arm64), macOS (Intel and Apple silicon), Linux AppImage (x64, arm64) |
| Features | Editor with highlighting, folding and auto-indent; compile, run and "quick run" with the compiler's errors in a list; a file browser and a symbol browser; completion and go to definition across `#include`; a formatter; themes; sessions; English and about a dozen translations; help on F1; an update check |
| What it has not | A debugger. A language server: its analysis is its own, inside the IDE |

Nothing is taken from it. FreeBASIC's own code is reference only (working rule 3); FBIde is a separate MIT
project, and rule 3 has no tier for it, so it is treated the same way.

## 2a. VisualFBEditor, a second IDE for FreeBASIC

VisualFBEditor is an IDE for FreeBASIC that is written in FreeBASIC. Read on 2026-12-20 at commit `0bb6aa6`
of that day: its README, `changes_en.txt`, the head of `license.txt`, its file list and its releases, and
`Help/AI prompt/MyFbFramework GUI Form Interface Guidelines.md`. Its source files and screenshots were not
read, and it was not built or run. Nothing is taken from it: it is GPL.

| Fact | Value |
|---|---|
| License | GPL v3 or later. Its control library MyFbFramework is LGPL with a linking exception |
| Built on | FreeBASIC and MyFbFramework, the authors' own library of forms and controls. On Windows the library uses Win32 controls, on Linux GTK 2, 3 or 4 |
| Authors and pace | Three main contributors (2,367, 546 and 352 commits), 3,307 commits. The repository was created on 2018-12-27. About one release a year; 1.3.7 came on 2026-01-03 |
| Size of the code | 4.3 MB of FreeBASIC in the repository, by GitHub's count. `Main.bas` is 908 KB, `TabWindow.bas` 709 KB, the edit control `EditControl.bas` 447 KB, the form designer `Designer.bas` 222 KB |
| Size of a release | The `.7z` of 1.3.7 is 99.6 MB. Each Linux AppImage is 62.7 MB |
| Platforms | Windows 32-bit and 64-bit, Linux. The repository also holds an `Android` folder and a wasm build of the IDE (`VisualFBEditor.wasm`, 4.8 MB, with its page) |
| Features | Editor with completion and folding; a visual form designer with a toolbox; a debugger; projects and templates; a profiler; a formatter; an AI chat pane; add-ins; FreeBASIC's manual as CHM files in four languages; a tip of the day |

What it adds to FBIde's lessons:

1. **The cost of an editor control of one's own.** FBIde took a ready editor, Scintilla, and reached a
   release in ten weeks. VisualFBEditor wrote its own, 447 KB, and its change log of 2025 still has fixes
   for input methods, dead keys, high-DPI screens and files larger than 3 MB. That supports §5: the editor
   is never written by us.
2. **A debugger's window in an IDE of this size.** Its debug code is about 1 MB in 12 files. Most is a
   debugger of its own. The client for a debug adapter, `DebugDAP.bas`, is 25 KB, and the view,
   `DebugView.bas`, 70 KB. That hints that the part we would write over `qb64rust dap` is the smaller share.
   These are file sizes only.
3. **An IDE written in its own language, on its own forms library** (§6).
4. **An AI chat pane inside the IDE.** The change log lists providers, a choice of models and a saved chat
   history. The pane is given a guideline document of 16 KB so that the model writes form code the designer
   accepts. This study has no AI pane in its lists; §7's lessons do not ask for one.

## 3. What FBIde teaches

1. **A small native IDE is a few months of one author's work with an AI assistant.** About ten weeks passed
   from the repository's creation to release 0.5.0, for nine download files on three systems. That is the
   best measure we have of the whole job, installers included.
2. **Its hardest part is the one we have.** FBIde's code completion reads the tokens of the display lexer and
   guesses declarations. Its author's notes call it "structurally limited: no real parse tree, no semantic
   analysis" and plan a second engine with "error-tolerant" parsing and a query interface "shaped like LSP even
   in-process". We have that engine: `crates\lsp` answers from the compiler's own parser and symbol table.
3. **A third of its code is work we would not do.** Its analysis is 246 KB, its formatter 80 KB and its
   Markdown viewer 225 KB: 550 KB of 1.6 MB. Ours are `crates\lsp`, `crates\format` and, in a web user
   interface, the browser itself.
4. **The display lexer stays separate from the analysis.** Its notes say so outright. Our VS Code grammar is a
   TextMate file; another editor component needs its own small highlighter (§5), and the word lists can come
   from `builtins.json` as the grammar's do.
5. **The first things its users needed were about starting, not editing.** The change log's early fixes: the
   installer with the compiler inside, file associations, the C runtime linked statically, a blurry window on
   high-DPI screens, compiler auto-detection, and a clear alert when a configuration builds no executable.
6. **User interface tests are the weak spot.** Its `CLAUDE.md` says the UI tests "always fail" on macOS and
   run reliably only on Windows. A native toolkit's windows are hard to test on three systems.
7. **Beginner features it chose**: "quick run" of a file that was never saved, every use of the name under the
   cursor highlighted, the matching `FOR` and `NEXT` highlighted, lines of an inactive `#IF` dimmed, and the
   keyword's case fixed as it is typed. The last two are rows of our `SOMEDAY.md` ("VS Code parity left").
8. **It has no debugger.** Ours would be the larger IDE at once, since `qb64rust dap` exists.

## 4. What we have that an IDE would use

| Part | Where | State |
|---|---|---|
| Language server | `crates\lsp`, 8,212 lines | Diagnostics as you type and on save, completion, hover with the reference page's first sentence, signature help, go to definition, references, rename, outline, folding, formatting, code actions, `$INCLUDE` links, workspace symbols. Four requests of our own: `qb64rust/check`, `program`, `helpPage`, `documentEncoding` |
| Debug adapter | `crates\dap`, 3,772 lines | A proxy in front of the toolchain's `lldb-dap` that speaks BASIC: breakpoints, stepping, variables, the call stack, watch, set a value |
| Build and run | `qb64rust`, `qb64rust init`, `qb64rust toolchain install` | Errors with line and column; the toolchain download; `qb64rust.toml` |
| The web build | `qb64rust --target wasm`, `qb64rust serve` | A program runs in a page, with two headers for threads |
| Help | `docs\reference`: 401 word pages and 39 chapters, rendered as HTML on the website | 348 examples with recorded output |
| Guide | The tutorial of ten chapters, the cookbook, six topic guides | On the website |
| The extension | `vscode\src`, 5,355 lines of TypeScript | 2,343 lines, in the files that do not import VS Code, are free of it by design (`buildPlan.ts`, `formatPlan.ts`, `setUpPlan.ts`, `tabsPlan.ts` and most of `compiler\`: output parsing, the toolchain's lookup, the run queue) |
| A side panel, set aside | Branch `editor-side-panel`, commit `409312f7` | The Program view, the help tab, the examples, "New Program", the walkthrough (`DECISIONS.md` 2026-11-26) |

## 5. What any IDE of our own must have

The list is the same whichever way it is built. Each row says who would supply it.

| Need | Supplied by |
|---|---|
| A text editor: typing, selection, undo, find and replace, folding, input methods, CP437 and UTF-8 files | An editor component. Never written by us |
| Colors for BASIC | A small highlighter for the component, with word lists from `builtins.json` |
| Errors under the code, completion, hover, go to definition, rename, format | A language server client: the component's own, or ours over its building blocks |
| Run, with the errors in one place and "OK" when there are none | Ours. Small: the logic is in the extension's `buildPlan.ts` and `compiler\` |
| The first build's 190 MB toolchain download and 40-second runtime build | Ours, as in the extension. An installer with the toolchain inside would remove the download |
| A debugger's window: breakpoints in the margin, step, variables, call stack | Ours over `qb64rust dap`. No editor component brings it. The largest single piece |
| Help on F1 beside the code; examples to open and run | Ours. The pages exist |
| New, Open, Save, recent programs, settings | Ours. Small |
| Installers for three systems, an update check, signing | Ours. A cost that stays (§8) |
| Tests of the window | Ours. FBIde's lesson 6 |

## 6. Ways to build it

| | Way | What it gives | What it costs |
|---|---|---|---|
| A | **VS Code made simpler**: the extension plus a profile that hides what a beginner does not need | Nothing new to maintain. Everything of VS Code stays one click away | It is still VS Code. An extension cannot hide VS Code's own parts (`studies\55` §6). A profile is a file the user imports; whether an extension may apply one was not found in VS Code's documents. The install stays three steps |
| B | **Our own build of VS Code's source** (Code - OSS, MIT), as VSCodium and Posit's Positron are | VS Code's editor, debugger window and extension host, under our name, with our extension inside and parts removed | Microsoft's Marketplace is for Microsoft's products, so extensions come from Open VSX. Each removed part is a patch to carry over VS Code's monthly releases. A download of about 100 MB. Posit forked because "our aspirations go far beyond what is possible via just extensions"; Posit is a company |
| C | **Eclipse Theia**, as Arduino IDE 2 is | A framework meant for this: choose the parts, keep the Monaco editor, the language server and debug adapter clients, and VS Code extensions | Electron and a Node back end. A TypeScript framework to learn and follow. Arduino IDE 2 began in 2019 and was released in 2022, by a company |
| D | **A small shell with a web user interface**: Tauri (Rust, the system's web view) with CodeMirror 6 or Monaco (Monaco is VS Code's own editor, published alone) | Our own window, as simple as we draw it. Rust behind it, as the compiler is. CodeMirror has an official language server client (`@codemirror/lsp-client`, MIT). The extension's VS Code-free TypeScript is reused as it is. Help pages are HTML already. Tauri can send the two headers a threaded web build needs (`app.security.headers`), so a program can run beside its code | The debugger's window is ours to build. Three web views that differ: WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux, the weakest. A second front end, in TypeScript, with npm packages to keep current |
| E | **A native toolkit with Scintilla**: wxWidgets, as FBIde, or Qt | The smallest and fastest result (FBIde's zip is 4.6 MB). Native controls, so the system's accessibility. Scintilla has the building blocks: completion lists, call tips, markers, indicators | A second large C++ code base. A language server client and a debugger's window written from those building blocks. Help pages need an HTML or Markdown viewer (FBIde wrote 225 KB for it). UI tests that run on one system |
| F | **A native Rust toolkit**: gpui, egui, Slint or iced | One language for everything | gpui, Zed's toolkit, is Apache 2.0 and on crates.io since it left Zed's repository, but "still pre-1.0". Zed itself is native: Rust, drawn on the GPU by gpui, with no web view. Its editor is part of Zed, which is GPL 3.0, so only the toolkit is free to build on. A toolkit is not a code editor, but one library supplies it: `gpui-component` (Longbridge, Apache 2.0 by its README, release 1.0.0 on 2026-12-14, 23,600 stars). Its README lists a code editor "at 200K lines with Tree-sitter highlighting and LSP diagnostics, completion, and hover", and tests that "render real components in headless windows". Its file list has folding, word wrap, undo, right-to-left text, accessibility text, and editor modules for completion, hover, definitions, code actions and semantic tokens. So the costs are these: gpui's interface may still change; the library's 1.0 is a week old; BASIC needs a Tree-sitter grammar, which we do not have, or semantic tokens from our server, a `SOMEDAY.md` row; and the debugger's window is ours, as in D. For egui, Slint and iced no such component was looked for |
| G | **A text-mode IDE**, in the terminal or written in BASIC on our own runtime, as QB64pe's is | The look QuickBASIC users know. A large program in `next` as a showcase | No screen reader, no system fonts, an editor of our own, and a language server client written in BASIC. The user ruled out porting QB64pe's on 2026-10-02 |

**Why D and not E.** Both give a window of our own. D reuses more: up to 2,343 lines of the extension's TypeScript,
the website's help pages, and the web build for "run beside the code". D's back end is Rust and can link the
compiler's crates. D's user interface is also the start of two later things: the form designer, which
`..\basic-renaissance\09-form-builder.md` plans as a web view whose canvas is the real forms runtime built
for wasm, and a version that runs in a browser against a build service. E's advantage is size, speed and
native accessibility. If the prototype of §9 shows that the web views differ too much, E is the fallback, and
the Rust side written for D (the build queue, the toolchain, the debugger's session) carries over.

**F against D.** F is one language. The IDE can link the compiler's crates and ask them directly, with no
web view between, no npm packages and no differences between three web views. A program runs in its own
native window, so "run beside the code" needs no web build. Its window tests run headless. D's advantages
are the reuse above and components that are years old: CodeMirror, Monaco and the system's web view are
mature, while gpui is before 1.0. Neither was built here, so the prototype of §9 decides.

**Taking Zed's editor itself is not practical.** Zed is GPL 3.0, and this project is MIT. An IDE that is a
separate program could carry the GPL while the compiler stays MIT (Claude's reading, not legal advice). But
the editor is one of more than 230 crates of Zed that depend on each other, by a third-party count. `gpui-component`
is the same toolkit with an editor meant to be reused.

**Other open-source editors that could be a base**, none of them made for beginners: Kate (its editor
component KTextEditor is LGPL, on Qt), Geany (GPL, Scintilla and GTK), Lapce (Apache 2.0, Rust, native;
users reported hangs and crashes in 2026), Lite XL (MIT, Lua) and Textadept (MIT, Scintilla and Lua, with a
language server module). Starting from one means removing a general editor's parts, as with B, in C++ or
Lua. Thonny (§7) is made for beginners, but for Python.

**A graphical IDE written in BASIC, on our own forms library**, is VisualFBEditor's way (§2a), and that of
Visual Basic, Lazarus and Gambas: the IDE, the form designer and the forms library are one thing, and the
IDE is the library's largest test. It is not a way to a first IDE, because the forms runtime does not exist
yet (`..\basic-renaissance\09-form-builder.md`, level 3). Once that runtime exists, the form designer
could be written on it.

**Why not B or C.** Both keep VS Code's shape, which is what the user finds not beginner friendly, and both
are sized for a company.

**A browser-only IDE is not on the list.** A build needs a C++ toolchain, which a page does not have, so a
page needs a build service behind it. Whether clang can be run in a page for our builds was not checked.

## 7. What beginner friendly would mean here

From `studies\55` §1 and three IDEs made for beginners. No beginner has been watched yet (`studies\55` §8).

| Lesson | From | For us |
|---|---|---|
| One installer, with the language inside | Thonny: "Python 3.14 built in, so just one simple installer is needed". FBIde's installer with FreeBASIC | One download holds the IDE, the compiler and the toolchain. Today: VS Code, the `.vsix`, then a 190 MB download |
| An empty editor and one Run button | Small Basic: about 11 toolbar commands, Run on F5. QBasic | Start with an empty program. F5 runs. No folder, no settings file, no trust question |
| Help that follows the cursor | Small Basic's always-open help pane, which "teaches you as you type" | The word's reference page beside the code, with its example and "Run this example" |
| "Is it right?" in one place | The old IDE's "OK" line. Small Basic Online greys the Run button and counts the errors | One status line: "OK" or the first error, in plain words (`SOMEDAY.md`, group `beginner-messages`) |
| A debugger without setup | Thonny: Ctrl+F5 steps through a program with no breakpoints, and a Variables pane shows what changes | "Step" starts at the first line. Variables beside the code |
| The program beside the code | QBasic's output screen on F4 | The web build in a pane, or the program's own window placed beside ours |
| A way on | Arduino keeps IDE 2 and others use its language server in VS Code | The same `qb64rust.toml`, formatter and server in both, so a program moves to VS Code unchanged |

## 8. What it costs

**To write, in Claude's time.** These are estimates, not measurements.

- The prototype of §9: two or three sessions.
- A first release that a beginner can use for a tutorial chapter (edit, run, errors, help, examples, one
  installer on Windows): about ten sessions more.
- The debugger's window, Linux and macOS installers, settings, the update check: about ten more.

**What stays.**

- **A second front end.** Each editor feature is then done twice, unless its logic is in the Rust side. §9
  step 1 reduces this.
- **The user's time.** Only a person can say whether a window feels easy. Each screen needs a look, and
  likely a second round, as the side panel did.
- **Signing.** An unsigned installer gets a warning from Windows SmartScreen and is refused by macOS's
  Gatekeeper. Certificates cost money each year and are the user's to buy. The prices were not checked.
- **CI time**: a build and a test run of the IDE on three systems at each merge.
- **Dependencies**: Tauri and the npm packages of the user interface, to keep current.
- **Release size.** Not measured. Third-party comparisons give a few megabytes for the shell; the toolchain inside an
  installer adds its 190 MB.

## 9. The panel, and the recommendation

Three roles are added to the six: a **user-experience designer** and a **teacher of beginners**, as in
`studies\55`, because the question is whether it feels easy, and a **desktop application engineer**, because
installers, signing and web views decide what can ship.

- **Pragmatic engineer:** the engine is done, so the window is the cheap part now. Prototype D before any
  plan. Do not start B or C.
- **QB64 engineer:** QB64 users expect an IDE that comes with the compiler, as QB64pe's does. F5, F1, the SUBs
  list on F2 and "OK" matter more to them than any VS Code feature.
- **Compiler and languages engineer:** keep one engine. The IDE talks to `qb64rust lsp` and `qb64rust dap` as
  the extension does, and whatever both front ends need moves into the server as a request.
- **Rust engineer:** Tauri's back end can link `qb64rust_driver` directly. Start with the two programs over
  pipes anyway: it is what is tested today.
- **Test engineer:** keep the models free of the window, as `buildPlan.ts` is, and unit-test those. A web user
  interface can be tested in a browser in the suites VM, as the wasm target's pages are.
- **User-experience designer:** one window, three areas: the code, the program or its help beside it, and one
  status line. Everything else is a menu item. Decide what is left out before what is put in.
- **Teacher:** the one installer is worth more than any panel. A class cannot do three install steps.
- **Desktop application engineer:** the risks are Linux's WebKitGTK and signing. Measure the first in the
  prototype. Ship Windows first.

**How this stands to the decision of 2026-10-02.** That row has two halves. "Do not port the text-mode IDE"
is kept: nothing here ports QB64pe's IDE. "Reach IDE feature parity with a VS Code extension" is the half an
IDE of our own goes beyond. The extension stays under every option here, so the row is added to, not
reversed. It is the user's row, so §10 question 1 asks.

**The recommendation, in order:**

1. **Move what both front ends need into the Rust side**, as it comes up: the build plan, the toolchain's
   offer, the run queue. This helps the extension alone too.
2. **Build the prototype of F first**, in a folder of its own: gpui and `gpui-component`, one window with
   the editor, a Run button, the status line, the error list and the help pane. It must answer:
   - Does the library's editor show diagnostics, completion, hover and rename from `crates\lsp`, and how are
     they connected: through its own client, or through code of ours?
   - How is BASIC colored: a Tree-sitter grammar, or semantic tokens from our server?
   - Does it build and behave on Windows and on Linux? How large is it, and how fast does it open?
   - Can a help page, which is Markdown or HTML, be shown beside the code?

   **What the prototype answered** (`..\qb64rust-ide`, OpenSpec change `prototype-window`, 2026-12-21). F
   passes all four on Windows, and opens on Linux:
   - **The server's features.** Diagnostics, completion, hover and go to definition come from `qb64rust lsp`
     through code of ours: the editor has no client, only one trait per feature. A client of 580 lines over
     pipes fills them (`lsp_client.rs` and `providers.rs`, tests included; the whole prototype is 1,800).
     Rename and signature help have no trait in the editor, so they are not shown yet. Three things the
     editor leaves to the client had to be written: filtering the server's completions by what was typed,
     no completion in strings and comments, and the pairs it closes (its default closes `'`, which starts a
     comment).
   - **Colors.** Semantic tokens, from a stand-in tokenizer of ours until the server answers
     `textDocument/semanticTokens`. The editor paints tokens and error underlines only for a language with a
     Tree-sitter grammar, so `qb64` borrows the JSON grammar gpui-kit includes, with no highlights of its
     own. A real BASIC grammar is not needed.
   - **Windows and Linux, size and speed.** On Windows the exe is 28.4 MiB. Its window appears in about
     350 ms (1.1 s the first time), and a clean release build takes 6 min 14 s. Typing at the end of a
     5,085-line program was no slower than in a one-line program. On Linux (WSL, Ubuntu 24.04) it builds in
     12 min 15 s, and the window opens and draws under WSLg. The server and a build were not tried on Linux.
   - **Help beside the code.** Yes: the reference's Markdown page, shown by the editor library's own
     Markdown view, in a pane that can be resized.

   Found in our own server along the way: `qb64rust/helpPage` answers from the last parse, so F1 pressed in
   the same moment as an edit can give the page of the word that stood there before; hover waits for the
   current text.

   **If F fails one of these, build the prototype of D**: Tauri with CodeMirror 6 and with Monaco. It must
   answer whether each editor's language server client is good enough, whether a threaded web build runs in
   each system's web view, and how much of the extension's TypeScript is reused unchanged.
3. **Show it to the user, and to one person new to it** (`studies\55` §7 question 8), before anything more.
4. **Then an OpenSpec change for the first release**: Windows first, the installer with the toolchain inside,
   the tutorial's first chapter as the test of whether it is enough.

## 10. Questions for the user

1. **May the project have an IDE of its own beside the VS Code extension?** This adds to the decision of
   2026-10-02. The panel: yes, 9 to 0, as a prototype first.
2. **Which way?** The panel: prototype F, native Rust on gpui with `gpui-component`, and fall back to D, a
   Tauri shell with a web user interface. The panel first chose D, 7 to 2, before `gpui-component` was
   found; the user then asked for a native way. E, a C++ toolkit with Scintilla, is the third choice.
3. **Should the prototype be built now, or after the open work of `STATUS.md`?** The panel: it is small and
   touches no compiler code, so it can be built beside other work, on a worktree.
4. **Where does it live?** In this repo, as `vscode\` does, or in a repo of its own. The panel: in this repo
   as a folder `ide\`, because it is released with the compiler and shares its version.
5. **Which system first?** The panel: Windows.
6. **What happens to the side panel on the branch `editor-side-panel`?** Its help tab, examples and "New
   Program" are the same ideas. The panel: leave the branch; reuse its text and models in the IDE.

## 11. Not checked

- FBIde's source files, and how it behaves when run.
- When FBIde's rewrite began. The date given is the repository's creation date on GitHub.
- VisualFBEditor's source files and screenshots, and how it behaves when run. What its 99.6 MB release
  holds. How its wasm build compiles and debugs a program. Whether it runs on macOS: the README names
  Windows and Linux only.
- Whether a threaded wasm program runs in WebKitGTK and in WKWebView with Tauri's headers. Tauri's page says
  the headers allow `SharedArrayBuffer`; no page said so per system.
- Which Tauri version first had `app.security.headers`. A third-party guide says 2.1.0.
- How mature `@codemirror/lsp-client` is. Its author wrote that it "hasn't seen a lot of use yet"; the post's
  date was not found.
- Whether Monaco alone has a language server client. TypeFox's `monaco-languageclient` (MIT) exists for it.
- The Marketplace's terms themselves. The claim that forks may not use it is from Microsoft's license page
  ("by accessing or using our extension marketplace, you agree to the extension marketplace terms") and from
  commentary.
- Whether an extension can ship or apply a VS Code profile. Still open from `studies\55` §8.
- `gpui-component`'s source, and how its editor connects to a language server. Its README and file list
  were read. GitHub does not name its license; the README says Apache 2.0.
- Reusable code editor components for egui, Slint and iced.
- Whether Kate has language server and debug adapter plugins on Windows and macOS.
- The prices of code signing on Windows and macOS.
- The size of a Tauri application with our user interface.

## 12. Sources

Read on 2026-12-20. Web pages were read through a search's extracts, not in full.

- FBIde: <https://github.com/albeva/fbide> (`README.md`, `CLAUDE.md`, `change-log.md`,
  `docs/intellisense_ideas.md`, the file list and the releases, at `3c5d746`)
- VisualFBEditor: <https://github.com/XusinboyBekchanov/VisualFBEditor> (`README.md`, `changes_en.txt`,
  `license.txt`, `Help/AI prompt/MyFbFramework GUI Form Interface Guidelines.md`, the file list and the
  releases, at `0bb6aa6`); its library: <https://github.com/XusinboyBekchanov/MyFbFramework> (`README.md`,
  `COPYING.modifiedLGPL.txt`)
- Arduino IDE 2 on Theia: <https://blogs.eclipse.org/node/7147>,
  <https://blog.arduino.cc/2022/09/14/its-here-please-welcome-arduino-ide-2-0/>
- Theia, building a product on it: <https://theia-ide.org/docs/composing_applications/>,
  <https://theia-ide.org/docs/blueprint_documentation>
- Thonny: <https://thonny.org/>
- Small Basic's IDE: <https://learn.microsoft.com/en-us/archive/technet-wiki/29057.the-small-basic-environment-ide>,
  <https://learn.microsoft.com/en-us/archive/blogs/smallbasic/the-small-basic-environment>,
  <https://techcommunity.microsoft.com/blog/smallbasic/new-updates-small-basic-website-2-2--small-basic-online-1-0/1174715>
- Tauri's headers and web views: <https://v2.tauri.app/security/http-headers/>,
  <https://v2.tauri.app/reference/webview-versions/>
- CodeMirror's language server client: <https://www.npmjs.com/package/@codemirror/lsp-client>,
  <https://discuss.codemirror.net/t/codemirror-lsp-client/9309>
- `monaco-languageclient`: <https://github.com/TypeFox/monaco-languageclient/blob/main/README.md>
- VS Code's license and its source's: <https://code.visualstudio.com/license>
- VS Code's profiles: <https://code.visualstudio.com/docs/configure/profiles>
- Positron: <https://github.com/posit-dev/positron>, <https://positron.posit.co/extensions.html>,
  <https://devclass.com/2024/07/01/posit-releases-public-preview-of-positron-next-gen-data-science-ide-promises-rstudio-will-continue/>
- gpui: <https://zed.dev/blog/gpui-own-repository>
- Zed's licenses: <https://zed.dev/software-overview>
- `gpui-component`: <https://github.com/longbridge/gpui-component> (`README.md`, the file list and the
  releases, read 2026-12-21)
- Other editors: <https://github.com/KDE/ktexteditor>, <https://www.geany.org/Main/About>,
  <https://github.com/lapce/lapce>, <https://github.com/lite-xl/lite-xl>,
  <https://orbitalquark.github.io/textadept>
- Monaco as VS Code's editor: <https://raw.githubusercontent.com/microsoft/monaco-editor/main/README.md>

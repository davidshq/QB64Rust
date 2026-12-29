# 74. An MCP server for QB64Rust: `qb64rust mcp`

**Status:** the skill `skills\qb64rust` came first and the server is to follow later (user, 2026-12-29); open until the
user answers §9 questions 2 to 4. Written by Claude on 2026-12-21, at the user's request: "write a
study on a qb64rust MCP server, make sure to reference these". "These" are the three MCP servers for QB64pe compared
in the same conversation, which §3 covers.

All the recommendations and judgments here are Claude's. The user's rulings this study rests on:

- The QB64pe wiki is not served, and help links to our own website (`DECISIONS.md` 2026-10-02 and 2026-12-01).
- New tools are not held to QB64pe compatibility (`AGENTS.md` working rule 20, 2026-12-08).

The idea was first written down in `studies\archive\44` §3.5 (a `qb64rust mcp` command next to `qb64rust lsp`). It
is a row of `docs\todo\someday\tools.md`, P4, marked as Claude's.

## 1. Short answer

- **Build it, as a subcommand of the compiler, `qb64rust mcp`, the way Go's `gopls mcp` is a subcommand of its
  language server** (§4). It speaks the Model Context Protocol over stdin and stdout, so Claude Code, Copilot,
  Cursor and the other MCP clients can start it.
- **What sets it apart from the three QB64pe servers:** they guess at the language from outside, with regular
  expressions and the wiki's text. Ours would answer from the compiler itself: the same checker, formatter, symbol
  table and language reference that the build and the editor use (§3.4, §5). The author of the bash server wrote
  in its notes that this is what such a tool needs.
- **Few tools that act, not many that advise.** The first step has 8 tools: `check`, `format`, `symbols`,
  `reference`, `search_reference`, `build`, `run` and `about` (§6). The bash server cut grymmjack's 52 tools to 11
  for this reason. A second step adds `screen`, which shows what a program drew, and `test`.
- **Nearly all of it exists already** (§5). The new code is the protocol loop, the tool table and a way to run a
  program under a time limit. That is a mechanism, so it is an OpenSpec change (working rule 11).
- **One question needs the user before anything else** (§9 Q2): the server would send the reference's pages from
  inside the binary. The ruling of 2026-12-01 says "there is no offline help", and this may fall under it.

## 2. What the Model Context Protocol is

MCP is a protocol over JSON-RPC between an AI assistant (the client) and a program that gives it abilities (the
server). The facts below come from the specification at modelcontextprotocol.io (revisions 2025-06-18,
2025-11-25 and 2026-07-28):

- **Tools** are functions the model may call. Each tool has a name, a description and a JSON Schema for its
  input, and may have one for its output. A result is a list of content blocks: text, or an image (base64 data
  with a MIME type), or a link to a resource. It can also hold structured JSON (`structuredContent`, added in
  2025-06-18).
- **Resources** are documents the client can list and read by URI.
- **Prompts** are templates the user picks.
- **`instructions`**: a text in the server's answer to `initialize`. The client may add it to the model's system
  prompt. The bash server uses it to tell the model to check syntax before it builds.
- **The stdio transport**: the client starts the server as a child process. Messages are JSON, one per line, in
  UTF-8. The 2025-06-18 text says a message must not contain a newline.
- The 2026-07-28 revision removes the protocol's sessions and adds a `server/discover` call. A server written
  now should target 2025-11-25 and follow the newer revision once clients do. This comes from the specification's
  changelog and was not tested against a client.

## 3. The three MCP servers for QB64pe

| | `grymmjack/qb64pe-mcp-server` | `grymmjack/qb64pe-mcp-server-bash` | `a740g/qb64pe-wiki-mcp` |
|---|---|---|---|
| Author | grymmjack | grymmjack | Samuel Gomes, a QB64pe developer |
| Dates | 2025-08-20 to 2026-03-23, about 114 commits | 2026-05-29 to 2026-09-04, 3 commits | 2026-10-30, 13 commits in one day |
| Language | TypeScript on Node 18, about 22,000 lines | bash and `jq`, about 87 KB | Python 3.11, about 36 KB |
| Tools | 52 tools, 6 prompts, resources | 11 tools | 3 tools |
| What it does | Wiki, keywords, regex syntax and compatibility checks, porting QBasic programs, debugging templates and advice, process and file watching, screenshots | Wiki, keyword lookup, lint (compiler `-z` plus regex rules), compile, run, stop, screenshot, `doctor` | Wiki only: keyword lookup, keyword lists, search |
| Where its documentation comes from | A 500 KB keyword file taken from the wiki, and wiki pages parsed from HTML | The same keyword file, and raw wikitext from the MediaWiki API | Wiki pages parsed from HTML, cached in SQLite for 24 hours |
| License | MIT | none in the repo | MIT |

Read on 2026-12-21 with `gh` (each repo's README, file tree and commit log). For the bash server also its
`NOTES.md`, and for a740g's its `wiki.py` and `tools.py`. Nothing from any of them is copied here (working
rule 3).

### 3.1 What the TypeScript server teaches

- **Too many tools hurt.** With 52 tools the model did not know which to use. The server's answer was a "tool
  discovery" system that sends the whole catalog on the first call. That costs the model's context on every
  session.
- **Advice is not action.** About a third of its tools return guidance or command lines to copy, such as
  `get_llm_debugging_guide` and `get_process_monitoring_commands`. They do nothing themselves.
- **Its weak points, from the bash server's README:** its wiki tool dropped the Syntax, Parameters and Description
  sections, so models fetched the web page instead. Its compile tool was banned for three reasons: false SIGTERM
  timeouts, writes to `internal/temp` that the sandbox blocked, and error output lost without a terminal.

### 3.2 What the bash server teaches

- **The cut was based on use.** A month of logs of problems in sessions showed that 69% were syntax errors.
  The largest waste of time was the model guessing syntax instead of checking it. So: say "check first" in
  `instructions`, and make checking cheap.
- **Return whole pages.** `wiki_page` returns every section of a page.
- **A build must not be cut short by the tool.** It sets the client's tool timeout to 10 minutes and runs the
  compiler under a pty.
- **A program it starts is always stopped.** `run` puts the program in its own process group, and `stop` kills
  the group by its number. `run_and_screenshot` stops the program on every path, so no window is left open.
- **Regular expressions give false errors.** Its `NOTES.md` admits two. Lint with a project entry reported an
  error in a file nobody had touched. The rule for a FUNCTION reading its own name flags every
  `CASE x : FUNC$ = "..."`, which assigns and does not read. The notes conclude that "a real QB64-PE linter
  belongs INSIDE the compiler", because the checks need "real name+type resolution".
- **Only Linux is tested.** Its macOS and Windows code is marked "VALIDATE-ON-DEVICE".

### 3.3 What a740g's server teaches

- **Small and tested.** Three tools, a clean package, unit tests without the network.
- **Live documentation.** It fetches from the wiki and caches for 24 hours, so it is never stale. It also needs
  the network for any page not yet cached.
- **It shortens pages.** It keeps Syntax and Description, but cuts the rest at 4,000 to 6,000 characters and
  flattens code examples into plain text.

### 3.4 What none of them can do

None of the three knows what a program means. They can say whether `qb64pe -z` accepted a file, but not what a
name is, which `SUB` a line belongs to, or why a name is "already in use". None knows the extensions, the edition
`next` or the other things QB64Rust adds to the language. And all three serve the QB64pe wiki, which states no
license (`DECISIONS.md` 2026-10-02).

## 4. How other languages' tools do it

**Go: `gopls mcp`** (gopls v0.20 and later; go.dev/gopls/features/mcp). The language server has an MCP mode in
the same binary:

- *Detached*: `gopls mcp` speaks MCP over stdio and sees only the files saved on disk.
- *Attached*: run beside an editor's session, it shares that session's memory and sees unsaved edits.
- `gopls mcp -instructions` prints the instructions it gives the model.
- Its documentation says the MCP server does nothing that gopls does not already do in an IDE. Its tools read
  files and run the `go` command.

This is the model for `qb64rust mcp`: one binary, the same analysis as the editor, and the detached mode first.

Other languages' tools were not checked for this study. Whether rust-analyzer, Pyright or the .NET SDK have an MCP
mode of their own is unchecked, so nothing is claimed about them.

## 5. What QB64Rust already has

| Need | What exists | Where |
|---|---|---|
| Check a program | The whole front end, with lint warnings and their codes (`used-once`, `unreachable`, `never-set` and others) | `check_program` and `check_for_server` in `crates\driver\src\lib.rs`; lint codes in `crates\sema\src\lints.rs` |
| What a name is | The semantic index: each symbol's kind, place and hover text | `index_for_server`, `crates\driver\src\hover.rs`, `crates\lsp\src\index.rs` |
| Format | The formatter, as `qb64rust -y` uses it | `format_program`, `format_for_server` |
| Documentation | The language reference: 417 pages of words and 48 chapters, about 1.3 MB of Markdown. Every rule names its source, and every example was compiled and run | `docs\reference\`; the first sentence of each page is already compiled into the language server (`crates\lsp\src\help_table.rs`) |
| Build | The C++ build, with C++ errors mapped back to BASIC lines | `crates\driver\src\compile.rs`, `cpp_errors.rs` |
| Run with a time limit | `qb64rust test` builds into a temp folder, runs each test in its own process, and kills it after `--timeout` | `crates\driver\src\unit_tests\run.rs` |
| What a program drew | The screen-state check: at exit the program writes its screen to a file. A text page comes out as rows of text, and a graphics page as pixels that `state_to_png.py` turns into a PNG. It can also feed keys and mouse moves from a script | `tools\screen\screen_state.cpp`, `tools\screen\README.md` |
| The settings | Editions, extensions, fixes, lints, `qb64rust.toml` | `--list-editions`, `--list-extensions`, `--list-fixes`, `crates\driver\src\settings.rs` |
| The toolchain | Where the C++ compiler is, or why it is missing | `qb64rust toolchain path` |
| A server's plumbing | `qb64rust lsp` gets the front end through a table of functions (`Hooks`), so the server crate does not depend on `sema` | `crates\lsp\src\lib.rs`, `server_hooks` in `crates\driver\src\lib.rs` |

So the MCP server needs no analysis of its own. It is a third way into the same functions, after the command line
and the language server.

## 6. The tools

### 6.1 First step

| Tool | Input | What it returns | Built on |
|---|---|---|---|
| `check` | a file, or source text with a file name; edition and settings from `qb64rust.toml` unless given | each diagnostic: file, line, column, severity, message, lint code, and whether the compiler does not handle the construct yet. Structured JSON with the same in text | `check_program` |
| `format` | a file or text | the formatted text, or "already formatted" | `format_program` |
| `symbols` | a file; optionally a line and column | the program's `SUB`s, `FUNCTION`s, `TYPE`s, constants and shared variables with their lines. Given a place, the hover text of the name there | the semantic index |
| `reference` | a word (`_CLAMP`, `LEFT$`, `$EXTENSIONS`) or a chapter name | the whole page as Markdown, with the `<!-- src: … -->` comments removed, and its address on the website | the reference |
| `search_reference` | words, such as "dynamic array of records" | matching pages: name, first sentence, address | a search over the pages in memory |
| `build` | a file, and the options of the command line that matter (`--edition`, `--debug`, `--target`) | whether it built, the program's path, errors with BASIC lines, how long it took | `compile.rs` |
| `run` | a built program, arguments, text for its input, a time limit (default 10 s) | its output, exit code, and whether it was stopped at the limit | `unit_tests\run.rs`, extended (§7.3) |
| `about` | none | the version, editions, extensions, lints, fixes, the toolchain found or what to install. This is the bash server's `doctor` | the `--list-*` functions, `toolchain.rs` |

`run` returns output only from a `$CONSOLE` or `$CONSOLE:ONLY` program. A program with a window prints into the
window, which is what `screen` in §6.2 is for. Its description says so, so that the model knows.

### 6.2 Second step

| Tool | What it does |
|---|---|
| `screen` | Builds the program with the screen-state hook, runs it with a script of keys and mouse moves, and returns the screen at exit or at each `state` step of the script. A text page comes back as text, which costs the model far less than an image and can be compared exactly. A graphics page comes back as a PNG image block. |
| `test` | Runs `qb64rust test` and returns its JSON (`--format json`). |

`screen` is better than the screenshots of grymmjack's servers. It needs no window manager, cannot catch another
window by mistake, has no delay to guess, and gives the same answer every time. It needs two things first: the
hook shipped with the compiler (§7.4), and a PNG writer in Rust.

### 6.3 Resources and instructions

- **Resources:** each page of the reference as `qb64rust://reference/<page>`, plus the chapters and
  `coming-from-qb64pe.md` and `coming-from-qb45.md`. A client that reads resources can then attach pages without
  a tool call.
- **Instructions**, a few lines:
  - check before building;
  - look words up in `reference`, not in the QB64pe wiki, since QB64Rust differs from it (`coming-from-qb64pe`);
  - the edition and extensions the project's `qb64rust.toml` sets.
  This is the step the bash server's logs showed to matter most.
- **No prompts** in the first step. None of the three servers shows that users pick them.

### 6.4 Left out

| Left out | Why |
|---|---|
| Porting QBasic or QB 4.5 programs by rewriting them | QB64Rust compiles them as they are. Where it does not, `check` names the construct |
| Debugging templates and guides | Advice, not action (§3.1). The reference's chapters and the guide carry it |
| Watching processes and files, mouse tools | Outside a compiler's job. The client has a shell |
| QB64pe's wiki | No license, and the 2026-12-01 ruling |
| Compatibility checks against QB64pe | The compiler's own errors are the check |

## 7. Design

### 7.1 Where the code goes

- A new crate, `crates\mcp`, beside `crates\lsp`, with the protocol loop, the tool table and the schemas. Like
  `qb64rust-lsp`, it does not depend on `sema`. It gets the front end through a table of functions from the
  driver. It could even reuse the same `Hooks`, plus one for building and one for running.
- The command `qb64rust mcp` in `crates\driver\src\main.rs`, next to `lsp` and `dap`.
- The reference pages compiled into the crate by `reference.py render`. `help_table.rs` already holds their first
  sentences this way (only if §9 Q2 allows it).

### 7.2 The protocol by hand, not with an SDK

The official Rust SDK is the crate `rmcp`, from `modelcontextprotocol/rust-sdk` (docs.rs). It runs on tokio, which
this project does not use. The language server uses the small, synchronous `lsp-server` crate. The part of MCP that
a stdio server with tools and resources needs is small:

- `initialize`, `tools/list`, `tools/call`, `resources/list`, `resources/read`, `ping`;
- one JSON object per line, written with `serde_json`.

Written by hand, that is a few hundred lines and adds no dependency. The cost that stays is following new
revisions of the specification ourselves. `rmcp` stays the fallback if the protocol grows parts we need, such as
HTTP or OAuth.

### 7.3 Running a program safely

- **Every run has a time limit, and every program the server starts is stopped,** also when the client goes away.
  The bash server teaches this. `unit_tests\run.rs` kills only the program itself, not a `SHELL` it started. On
  Windows a job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` ends every process in the job when the last
  handle closes (Microsoft's documentation of job objects). On Linux and macOS a process group does it.
- **No network programs.** A program with `_OPENHOST` or `_OPENCLIENT` makes Windows Defender Firewall ask the
  user (the testing rules). `run` refuses such a program unless the user turned it on in the server's settings.
- **The build is not cut short.** A first build that compiles libqb takes minutes. The tool's description and the
  setup page tell the user to raise the client's tool timeout, as the bash server's README does.
- **The client asks the user.** Claude Code asks before running a tool unless the user allowed it; other clients
  were not checked. `build` and
  `run` say in their descriptions that they write files and start programs.

### 7.4 Shipping the screen-state hook (second step)

`screen_state.cpp` is a test tool today, linked with `-f:ExtraLinkerFlags=`. To ship it, it would move into libqb
as `qb64rust-screen-state.cpp` (working rule 22), linked into a program only when the server asks for it, so
other programs do not change. The test runner would then link the shipped copy, so there is one copy. That is a
change of its own, with the testing it needs.

### 7.5 Tests

- Unit tests of the protocol loop: messages in, messages out, as `crates\lsp\tests` does.
- A CLI test that starts `qb64rust mcp`, calls each tool on a small program and compares with snapshots.
- `run` and `screen` on a few programs on the host. No network programs, no `SHELL`.

### 7.6 Later

- **Attached mode,** as gopls has: the server shares the editor's session and sees unsaved edits. That waits until
  someone asks for it.
- **Code actions as a tool**: the language server's rewrites offered to the model.
- **The website could say how to set it up** for Claude Code, Copilot and Cursor: `claude mcp add qb64rust --
  qb64rust mcp` and the others' configuration files.

## 8. The panel

The roles are the usual five. **An AI-tooling engineer** was added, who has built MCP servers and watched models use
them. The topic is how a model uses the tools, which none of the five covers.

- **Pragmatic engineer:** worth doing. The analysis and the reference exist, and the new code is a loop and a
  table. Ship the first step without `screen`. A model that can check, look words up and run a console program
  already avoids most of the guessing the bash server's logs show.
- **QB64 engineer:** the community already uses AI on QB64 code. grymmjack built two servers, and a QB64pe
  developer built a third. All of them answer from the QB64pe wiki, so a model with them writes QB64pe. Ours makes
  QB64Rust's own language and its differences visible. `coming-from-qb64pe` should be one of the first resources.
- **Compiler and languages engineer:** the strongest point is §3.4. A checker with the real name resolution has no
  false positives of the regex kind. Keep the diagnostics' text the same as the CLI's, so that a model sees what a
  user sees.
- **Rust engineer:** write the protocol by hand. tokio for six methods over stdio is not worth a dependency tree.
  Keep the crate free of `sema` through the hooks, as the language server does, so that it builds quickly and stays
  testable.
- **Test engineer:** snapshot each tool's output. Treat the tool descriptions and `instructions` as part of the
  interface: a change to them changes what models do, so they belong in the snapshots too.
- **AI-tooling engineer:** keep the tool count low and the descriptions short, since every description costs
  context in every session. Return structured JSON and the same as text, as the 2025-06-18 specification advises.
  Text pages of the screen as text, not images, are a real advantage. Never shorten a reference page.

**The panel's recommendation:** an OpenSpec change for the first step (§6.1, §6.3, §7.1 to §7.3, §7.5), after the
user answers Q2. `screen` and `test` come as a second change.

## 9. Questions for the user

1. **Build `qb64rust mcp`, and when?** Answered (user, 2026-12-29): the skill first, the server later. It stays P4 in
   `someday\tools.md`, as an OpenSpec change.
2. **May the server send the reference's pages from inside the binary?** The ruling of 2026-12-01 (user) says
   "there is no offline help": F1 links to the website. That ruling was about the editor. A model reading pages
   from the binary is a kind of offline help. The other way is links to the website only, which the model then
   fetches. *Panel:* from the binary. The pages then match the compiler's version exactly and work without the
   network. They add about 1.3 MB before compression to a binary of about 10 MB. The language server already
   embeds each page's first sentence.
3. **`run` in the first step, and `screen` in the second?** `run` starts programs on the user's machine (with the
   client's permission, a time limit and no network programs). `screen` also needs the screen-state hook moved
   into libqb (§7.4). *Panel:* yes to both, in that order.
4. **Tell grymmjack?** His notes ask for a linter built on a compiler's own name resolution. That is outward
   facing, so it is only for the user to decide. *Panel:* after the first step is released, not before.

## Sources

- The MCP specification: modelcontextprotocol.io/specification, revisions 2025-06-18 (tools, structured
  content, the stdio transport), 2025-11-25 (schema: image blocks, resource links) and 2026-07-28 (changelog).
- `rmcp`: docs.rs/crate/rmcp (official Rust SDK; repository `modelcontextprotocol/rust-sdk` in its package
  metadata; tokio-based).
- `gopls mcp`: go.dev/gopls/features/mcp.
- Job objects: learn.microsoft.com, "Job Objects" and `JOBOBJECT_BASIC_LIMIT_INFORMATION`.
- The three servers: github.com/grymmjack/qb64pe-mcp-server, github.com/grymmjack/qb64pe-mcp-server-bash,
  github.com/a740g/qb64pe-wiki-mcp, read on 2026-12-21.

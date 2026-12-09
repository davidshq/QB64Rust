# Design

## Context

See `proposal.md` for the reasons. What the code does today, read on 2026-12-08:

- `crates\syntax\src\parser\call.rs`, `call_stmt`, reads every statement that starts with a name. After `CALL`
  it reads `arg_list`, the list in parentheses. Without `CALL` it reads `quiet_args`: expressions separated by
  commas up to the end of the statement. When they do not parse, the rest goes into an `Error` node and `sema`
  reports it.
- The parser cannot tell a SUB from a built-in statement. `LOCATE , 5` and `Show 3, 4` come through the same
  function. It does know the built-in statements that have a template (`statement_templates` in
  `parser\template.rs`), and it knows which extensions are on in the file (`p.extensions.is_on`).
- `crates\sema\src\check\proc.rs`, `call_stmt`, decides what the name is: a list's or a map's operation
  (`coll_op_stmt` in `collections.rs`), a SUB of `procs_by_name`, or a built-in statement.
- Measured with `target\debug\qb64rust.exe --edition next`: `Show(3, 4)` gives "cannot read the arguments of
  `Show`", and `Bump(n)` compiles and leaves `n` at 1, because `(n)` is one argument in parentheses, a copy.
- The formatter (`crates\format`) depends on `sema` and `builtins`. Its two rewrites, `OneStatementPerLine` and
  `BlockIf`, are settings of `crates\base\src\layout.rs`, and `check`'s step `format-rewrites` compares the C++
  of a program before and after each.

## Goals / Non-Goals

**Goals:**

- One way to read a call with parentheses, shared by the parser, `sema`, the formatter and the editor.
- A file with the extension off compiles to the same C++ as before.
- An existing program is moved to the new form by a tool, with its meaning kept.

**Non-Goals:**

- A new call path in the IR or in the C++ writer. `Show(3, 4)` becomes what `CALL Show(3, 4)` is today.
- Changing how a built-in statement is read.

## Decisions

Decisions 2, 3, 4 and 9 are choices the user has not made. Each gives the panel's view and a recommendation,
and task 1.1 puts them to the user before any code. The specs are written to the recommendations.

### 1. The feature

`Feature::CallParens` in `crates\base\src\extensions.rs`, named `CALLPARENS`, in `FEATURES` with `adds_words`
false, and in the group `QB64RUST`. It has no underscore spelling, as `COLLECTIONS` has none. The edition `next`
turns the group on, so it gets the feature with no change to `crates\driver\src\settings.rs`.

Joining `next` needs a `DECISIONS.md` row and a `CHANGELOG.md` entry (spec `compiler/editions`, "What may join
the next edition").

### 2. `Bump(n)` passes `n` itself (to confirm)

With the extension on, the parentheses belong to the call, so `Bump(n)` passes `n` by reference. The same text
with the extension off passes a copy, as in QB64pe. A copy is written `Bump((n))`.

- *Why:* it is what `CALL Bump(n)` means, and what a reader of any other language expects. A rule that kept
  `Bump(n)` a copy would make one argument mean something else than two.
- *Cost:* one line has two meanings, depending on the switch. The rewrite of decision 7 keeps the meaning when a
  file is moved over. A project that is already in `next` and holds `Bump(n)` changes meaning with this release:
  Risks.
- *Alternative:* `Bump(n)` stays a copy, and a reference needs `CALL`. Rejected: the guides could not write a
  SUB that changes its argument without `CALL`.

Panel: the QB64 engineer names the cost above and accepts it because the switch is per file and never on by
itself. The compiler engineer and the pragmatic engineer want one meaning for parentheses after a name. The
test engineer asks for the pair of programs in spec `language/procedures`, "The parentheses of a call are not
part of its argument". Recommendation: as written.

### 3. A SUB with no arguments (to confirm)

`Refresh` and `Refresh()` both compile. *Why:* `Refresh` alone is how the built-in statements look (`CLS`,
`BEEP`), and refusing it would make every such line of an existing program an error for no gain in meaning.
*Alternative:* require `Refresh()`. The panel's teacher role (added because the guides are for learners) prefers
one form; the QB64 and pragmatic engineers prefer both. Recommendation: both, and the guides write `Refresh()`
for a SUB of the program.

### 4. The old form is an error, and `CALL` stays (to confirm)

With the extension on, `Show 3, 4` is a compile error, and `CALL Show(3, 4)` compiles.

- *Why an error:* if both forms compiled, `Bump (n)` could not be told from `Bump(n)`. The old form must go where
  the new one is read.
- *Why `CALL` stays:* it means the same in both modes. Shared code (an `$INCLUDE` file used by files with the
  switch on and off, such as the unit-test library) needs one form that compiles in both.

Panel: no dissent. Recommendation: as written.

### 5. Reading the call: the parser

In `call_stmt` (`crates\syntax\src\parser\call.rs`), a new branch before `quiet_args`. It is taken when all of
these hold:

- `Feature::CallParens` is on in the file, and there is no `CALL`;
- the name is followed by `(` (a blank between them does not matter, as tokens carry none);
- the parenthesis that closes it is the last token of the statement (`skip_parens` and `ends_at`, which
  `template_call` already uses);
- the name is not a built-in statement with a template (`statement_templates` is empty for it).

Then the arguments are read with `arg_list`, as after `CALL`, and the `ArgList` node has its own parentheses.
Otherwise `quiet_args` reads the statement as today. The tree has no new node kind: `sema` tells the forms apart
by whether the `ArgList` starts with a parenthesis, through a new accessor on `ast::CallStmt` in
`crates\syntax\src\ast.rs`.

*Why look ahead to the closing parenthesis:* `Bump (n) + 1` and `Show (3), 4` are old-form calls whose first
argument starts with a parenthesis. They must reach `sema` as old-form calls, to get the error of decision 6
with the right text.

*Why leave out built-in statements with a template:* `_PUTIMAGE (0, 0)` and `PSET`-like forms use parentheses
for coordinates, and their trees must not change.

### 6. Checking the call: sema

In `call_stmt` (`crates\sema\src\check\proc.rs`), where the name is a SUB of `procs_by_name` and the file has
the feature on (`file_extensions(span.file).is_on`):

- the `ArgList` has its own parentheses, or `CALL` is written: the call is checked and lowered as a `CALL` call
  is today. No new IR.
- there are no arguments at all: a call with none.
- anything else: an error at the call, "a call takes its arguments in parentheses: `Show(3, 4)`". The shown
  text is the SUB's name as written, `(`, the source text of the arguments from the first to the last token,
  and `)`. When the arguments did not parse, the error has no example.

The same three cases go into `coll_op_stmt` (`crates\sema\src\check\collections.rs`), which today refuses
parentheses.

Where the name is not a SUB (a built-in statement with no template, such as one read by `sema`'s own table),
an `ArgList` with its own parentheses and one argument is treated as that argument in parentheses, which is
what it was before. With several arguments it is the error it was before. This keeps "Built-in statements keep
their forms".

A SUB of a `DECLARE LIBRARY` block and a module's SUB are in `procs_by_name` or reach the same arm; task 2.3
checks each with a program.

### 7. The rewrite `CallParens`

A third rewrite beside `OneStatementPerLine` and `BlockIf`: a setting `call_parens` in
`crates\base\src\layout.rs`, read from `-f:CallParens=` and from `[format]` `call-parens`
(`crates\driver\src\settings.rs`), and applied in `crates\format\src\walk.rs`.

It rewrites a `CallStmt` whose name is not a built-in statement (`crates\builtins`' table) and is not followed
by `=`. That needs no name resolution, so a SUB of an `$INCLUDE` file or of a module is rewritten too.

| The file holds | Extension off in the file | Extension on in the file |
|---|---|---|
| `Show 3, 4` | `Show(3, 4)` | `Show(3, 4)` |
| `Bump n` | `Bump(n)` | `Bump(n)` |
| `Bump (n)` | `Bump((n))`, with a notice | left: it is the new form already |
| `Bump (n) + 1` | `Bump((n) + 1)` | `Bump((n) + 1)` |
| `CALL Show(3, 4)` | `Show(3, 4)` | `Show(3, 4)` |
| `Refresh` | left | left |

The rewrite does not turn the extension on. The user adds `$EXTENSIONS:CALLPARENS`, the `[extensions]` key or
`edition = "next"`; the notice says so once per run when the file has the extension off.

*Alternative:* make it a fix of the linter. Rejected for now: the lint is a `SOMEDAY.md` row with an open
question, and the two existing rewrites already have the test that this one needs.

### 8. Layout

In a file with the extension on, the formatter writes no blank between a SUB's name and `(`
(`crates\format\src\walk.rs`, where a `CallStmt`'s tokens are laid out). With it off, `bump(n)` is still written
`Bump (n)`, as `qb64pe -y` writes it, so `format-oracle` is unchanged.

### 9. The feature's name (to confirm)

`CALLPARENS`. A released feature name never changes (spec `compiler/extensions`). Others considered: `CALLS`
(short, but says nothing about parentheses) and `PARENS` (could be read as about expressions). The panel has no
strong view. Recommendation: `CALLPARENS`.

### 10. What is moved over, and what is not

- `crates\driver\src\unit_tests\qbtest.bm` and `qbtest.bi`: any call inside them is written with `CALL`, which
  compiles in both modes (decision 4). A test file in a `next` project writes `AssertEqualInt(5, n, "sum")`.
- The program `qb64rust init` writes (`crates\driver\src\init.rs`) and the one the editor's "new project" writes
  (`vscode\src\newProject.ts`), where they call a SUB.
- The test programs that are built in `next` or with `$EXTENSIONS:QB64RUST`: the recorded programs of the
  extension families, `tests\frontend\coll_*.bas`, and the Rust tests of `crates\driver\tests\it\` (`editions.rs`,
  `modules.rs`, `language_features.rs`, `unit_tests.rs`, `cli.rs`). Each is moved with the rewrite, and its
  recording must not change.
- `guide_programs_compile_in_the_next_edition` (`crates\driver\tests\it\editions.rs`) copies the recipes and
  the tutorial to a temporary folder with a `qb64rust.toml` that has `edition = "next"` and turns `CALLPARENS`
  off in `[extensions]`. Their programs stay QB64pe programs until their own rewrite (user, 2026-12-08).
- The game repos are not edited here. Task 5.3 lists which ones are in `next`.

### 11. Tests

- **A verification family** (the next free number after `v85`; task 2.4 checks): programs with the extension on,
  judged by reviewed outputs in `tests\verification\diverged\`, each beside a twin written with `CALL` that
  `qb64pe.exe` records, as the families of `MODULES` and `COLLECTIONS` do. The pair shows the same output.
- **`tests\frontend\`**: one program for each error, and one for `Show(3, 4)` with the extension off.
- **`format-rewrites`** runs `CallParens` over the corpus: the C++ of the output, compiled with `CALLPARENS` on
  for every file, must equal the C++ of the input. This is also the wide check that built-in statements are
  read the same with the extension on.
- **The editor** (`crates\lsp`): signature help and go-to-definition on `Show(3, 4)`, in
  `crates\lsp\tests\it\server.rs`.

## Risks / Trade-offs

- **A project already in `next` changes meaning silently where it holds `Bump(n)` or `Bump (n)`.** Before this
  release that passed a copy, and after it a reference. The rewrite cannot tell, since the file's extension is
  already on. → `CHANGELOG.md` says so under **BREAKING**, and says to run the rewrite with `CALLPARENS` turned
  off in `[extensions]` first. The edition is days old, and the projects known to use it are the user's own
  (task 5.3).
- **A built-in statement read by `sema`'s own table changes its tree** when written `Name(x)`. → Decision 6
  treats it as before, and the `format-rewrites` run over the corpus compares the C++.
- **`names.Add("Ann")` as a statement and `names.Count` as a value now differ only in position.** → No change to
  how a value is read; spec `language/collections` says so.
- **The `format-rewrites` step grows** by one rewrite over the corpus. → It runs in the suites VM with `check
  full`; task 3.4 measures the added time and records it.
- **One line, two meanings** (decision 2). → The reference's page `procedures.md` shows the pair in a table.

## Migration Plan

1. The feature lands with the extension off everywhere but `next` and `$EXTENSIONS:QB64RUST`.
2. In the same change, the repository's own `next` programs are moved with the rewrite (decision 10).
3. A user's project: `qb64rust -y -f:CallParens=true` on each file, then the switch. A project already in
   `next`: turn `CALLPARENS` off in `[extensions]`, run the rewrite, remove that line.
4. Rollback: remove `Feature::CallParens` from the group. Files written in the new form then need `CALL` or the
   old form; nothing recorded with `qb64pe.exe` is affected.

## Open Questions

- Whether `tools\reference\reference.py` should check that a page's `next` examples use the new form. It waits
  for the rule about the reference's examples (OpenSpec change `guide-topics`, non-goals).

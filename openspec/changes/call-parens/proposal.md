# Proposal: call-parens

## Why

A SUB call has two forms today, and neither is the one most languages use. `Show 3, 4` has no parentheses, and
`CALL Show(3, 4)` needs a keyword. The form `Show(3, 4)` does not compile, and `Bump(n)` compiles but passes a
copy of `n`, so the SUB cannot change it (measured on 2026-12-08: `n` stays 1 after `Bump(n)`, and is 2 after
`Bump n`). The user wants the documentation's programs written without `CALL` and with parentheses
(2026-12-07: "I hate it that way", of `Older people[0]`; 2026-12-08: "we need to support this"). The topic
guides (OpenSpec change `guide-topics`) wait for it.

## What Changes

- A new language extension, `CALLPARENS`. In a file where it is on, a SUB is called as `Show(3, 4)`: the name,
  then its arguments in parentheses. The parentheses are the call's, as after `CALL`, so `Bump(n)` passes `n`
  itself and the SUB can change it. A copy is asked for as `Bump((n))`.
- In such a file the form without parentheses, `Show 3, 4`, is a compile error that shows the line as it should
  be written. `CALL Show(3, 4)` still compiles and means the same.
- It covers every call of a SUB the program can name: its own SUBs, a module's (`Words.Show(3, 4)`), a
  `DECLARE LIBRARY` SUB, and the operations of a list or a map written as statements (`names.Add("Ann")`).
- It does not cover the built-in statements. `PRINT`, `LOCATE 1, 2`, `KILL f$` and `_DELAY 1` keep their forms.
- `CALLPARENS` joins the group `QB64RUST`, so the edition `next` turns it on. A program with no `edition` key
  and no `$EXTENSIONS` line compiles as before, to the same C++.
- The formatter gains a rewrite, `CallParens`, that changes a file's calls to the new form without changing
  what the program does: `Show 3, 4` becomes `Show(3, 4)`, `Bump n` becomes `Bump(n)`, `Bump (n)` becomes
  `Bump((n))`, and `CALL Show(3, 4)` becomes `Show(3, 4)`. It is how an existing program is moved over.
- In a file with the extension on, the formatter writes `Show(3, 4)` with no blank before the parenthesis.
- What already builds in the `next` edition is moved over: the unit-test library and the tests' own programs,
  the program `qb64rust init` writes, and the examples of `MANUAL.md` that show a project in `next`.
- **BREAKING** for a project in the edition `next`: a call written without parentheses stops compiling. `next`
  is documented as an edition that moves (`docs\reference\chapters\editions.md`), and the rewrite above moves a
  project in one run.

Not in this change:

- The tutorial's and the cookbook's programs. They are QB64pe programs until their own rewrite for `next`
  (user, 2026-12-08), so the test that compiles them in `next` turns this one extension off for them.
- The reference's examples, which are recorded with `qb64pe.exe`.
- A lint that warns about a call without parentheses where the extension is off (`SOMEDAY.md`, group
  `call-parens`, second row).
- A quick fix in the editor for the new error.
- A FUNCTION called as a statement, with its result dropped.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/procedures`: a SUB call with parentheses where `CALLPARENS` is on, what its arguments mean, and
  what the old form gives there.
- `language/collections`: an operation written as a statement takes its arguments in parentheses where
  `CALLPARENS` is on.
- `compiler/extensions`: the feature `CALLPARENS`, in the group `QB64RUST`, with no underscore spelling.
- `compiler/format`: the rewrite `CallParens` and its key in the `[format]` table, and how a call is laid out
  where the extension is on.

## Impact

- `crates\base\src\extensions.rs` (the feature), `crates\syntax\src\parser\call.rs` (reading the call),
  `crates\sema\src\check\proc.rs` and `collections.rs` (checking it), `crates\format\` (layout and the
  rewrite), `crates\driver\src\settings.rs` (the `[format]` key), `crates\lsp\` where it reads a call.
- The unit-test library (`qbtest.bi`, `qbtest.bm`) and every test program built with `--edition next`, an
  `edition = "next"` file or `$EXTENSIONS:QB64RUST`.
- `tests\verification\`: a new family with reviewed outputs and twins in plain QB64. `tests\frontend\`: programs
  for each refusal.
- The reference: the chapters `procedures.md`, `extensions.md`, `editions.md` and `collections.md`, and the
  entries `call.md`, `sub.md` and `meta-extensions.md`. `docs\MANUAL.md`: the format settings and the unit tests.
- `CHANGELOG.md` names what `next` gained, as spec `compiler/editions` asks.
- The game repos: a port that has `edition = "next"` needs the rewrite run once. Which ones do is checked in a
  task, and the change there is the port's own.
- The OpenSpec change `guide-topics`: its programs are written after this change, in the new form.

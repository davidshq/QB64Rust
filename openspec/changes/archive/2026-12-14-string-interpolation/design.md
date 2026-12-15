# Design

## Context

See `proposal.md` for the reasons. What the code does today, read on 2026-12-13:

- `crates\syntax\src\lexer.rs`: a `"` starts a `StringLit` that runs to the next `"` or the end of the line.
  A string has no escape, so it cannot hold a quote. A `$` after a name is part of the name's token. A `$`
  at the start of a line starts a metacommand. Any other `$` is a token of kind `Unknown`, which no
  statement accepts. The lexer knows nothing of extensions: `tokenize` takes only the bytes.
- The syntax tree keeps every byte of the file as a token, and the formatter and the editor work on it.
- `crates\syntax\src\data.rs` reads a `DATA` line's items.
- `_TOSTR$` gives a number's text with no blank before it: `_TOSTR$(5)` is `"5"` and `_TOSTR$(-5)` is `"-5"`
  (`docs\reference\entries\_tostr-str.md`). `STR$(5)` is `" 5"` (`str-str.md`).
- An extension is a `Feature` in `crates\base\src\extensions.rs`. The parser asks `p.extensions.is_on(…)`.
- C# and Visual Basic .NET both write an interpolated string as `$"…{expression}…"`, with `{{` and `}}` for
  a brace, and Visual Basic lets nothing stand between the `$` and the quote (Microsoft Learn: C# reference,
  "$ - string interpolation"; Visual Basic reference, "Interpolated strings"; read 2026-12-13). Both allow a
  width and a format after the expression (`{value,10:F3}`).

## Goals / Non-Goals

**Goals:**

- No new IR expression, and no change to the C++ of a program that does not use the feature.
- A file with the extension off is read and compiled exactly as before, with the same errors.
- The expressions in the braces are ordinary code to every tool: the errors point at them, the editor finds
  their names and renames them, and the formatter knows them.

**Non-Goals:**

- Laying a number out (digits, width, padding). `PRINT USING` and `_TOSTR$` with its second argument stay
  the means.
- A faster way to build text. The result is the joining of strings a programmer would write by hand.

## Decisions

The user decided 1 to 4 and 6 on 2026-12-14 (`DECISIONS.md`), each after the panel's view. Each took the
recommendation, and decision 3 adds `""` for a quote, which the panel proposed when asked.

### 1. The form is `$"…{expression}…"`

- *Why:* it is Visual Basic's and C#'s form (Context), so a BASIC reader may know it. F# writes it the same
  way, with a format as `%0.3f{x}` or `{x:N2}` ("Interpolated strings", Microsoft Learn), which is a model
  for decision 4's later format. A `$` that belongs to no name is an error today, so no working program
  holds it.
- *Alternative:* make every string interpolate where the extension is on. Shorter, but then turning the
  extension on changes what `"{n}"` prints. The game's text files and menus hold braces nowhere today, but
  another program may.
- *Alternative:* a function, `FORMAT$("{} of {}", a, b)`. It needs no new syntax, but the values stand far
  from their places, which is the fault `PRINT USING` already has.

Panel: the newcomer's view wants the `$"…"` form. The QB64 engineer notes that `a$"x"` must keep its
meaning, which the rule "belongs to no name" gives. Decided: `$"…"`.

### 2. A number stands as `_TOSTR$` gives it

`$"{n} items"` is `5 items`, not ` 5 items`.

- *Why:* the blank `STR$` puts before a number is what 18 lines of the game remove with `LTRIM$`. Inside a
  sentence it is never wanted.
- *Alternative:* as `STR$` gives it, as `PRINT n` shows it. It matches the rest of BASIC and gives two blanks
  in `$"has {n} items"`.
- *Where the two differ* (measured with `qb64rust` on 2026-12-14): every integer type gives the same text
  both ways. A fraction gets a 0 before the point (`0.5`, where `LTRIM$(STR$(…))` gives `.5`). A DOUBLE
  `1D-08` stays `1D-08` (`.00000001`). A `_FLOAT` shows all its digits: `f = 0.1##` gives `0.1`, but
  `f = 0.1#` gives `0.1000000000000000056`, the DOUBLE value it holds (`STR$` gives `.1` for both).
- *No special case for `_FLOAT`:* `{v}` is `_TOSTR$(v)`, one rule. The long digits come from storing a
  DOUBLE in a `_FLOAT`, and the text shows the value honestly.

Panel: the pragmatic engineer and the newcomer's view want no blank, and `0.5` as Python and JavaScript print
it. The QB64 engineer asks that the difference to `STR$` be on the reference's page. The test engineer asks
for the scenario "Every numeric type" and for `0.1#` beside `0.1##` in a `_FLOAT`. Decided: `_TOSTR$`.

### 3. Braces and quotes are doubled, and a lone closing brace is an error

`{{` and `}}`, as in Visual Basic, C#, F# and Python. A `}` alone is refused, as in Python, so that a brace
forgotten in an edit is found. `""` in the text gives one quote, as in Visual Basic .NET's strings. A
backslash is plain text, so `$"C:\games\{f$}"` holds the path as written.

- *Why `""` now:* with the extension on, `PRINT $"a""b"` would otherwise be an interpolated `"a"` beside a
  plain `"b"` and print `ab`. Giving `""` a meaning later would change that line. In a plain string `""`
  still ends one string and starts the next.
- *Not backslash escapes* (`\"`, `\n`): every language surveyed that escapes with a backslash needed a second,
  raw string for paths (Python `r"…"`, C# `@"…"`, Go's backticks). `\n` and `\t` for all strings of `next`
  are a row of `docs\todo\someday\language.md` (task 4.1).
- *Not backticks as the delimiter:* the backtick is the `_BIT` type suffix (``flag` `` and ``n`4``), it looks like
  the comment mark `'`, and markdown uses it for code. Of the languages surveyed that interpolate, only
  JavaScript delimits with it.

Panel: the error for a lone `}` says to write `}}`. Decided: doubled braces and quotes, a lone `}` refused.

### 4. No format in the braces yet

`{price:0.00}` and `{name,10}` are left out.

- *Why:* the format's own language is a design of its own. Should it be `PRINT USING`'s (`##.##`), C#'s
  (`F2`), or a new one? `studies\48` §4.2 names this as the open point.
- *It stays possible:* no expression holds a `:` or a top-level `,`, so a later change can read them after
  the expression without breaking a program.
- Until then: `$"{_TOSTR$(price, 4)}"`, or `PRINT USING`.

Panel: the pragmatic engineer wants it left out. The game's maintainer, added because the game's lines are
the evidence, notes that none of the 276 lines needs a format. Decided: left out, as a row of
`docs\todo\someday\language.md` (task 4.1).

### 5. The lexer makes the pieces

The lexer reads an interpolated string as several tokens, in every file:

- `InterpStart`: the `$` and the quote.
- `InterpText`: a run of text, with any `{{`, `}}` and `""` in it.
- `LBrace` and `RBrace` around each expression, and between them the ordinary tokens of code. A string
  literal there is an ordinary `StringLit`, so `{STRING$(3, "*")}` works.
- `InterpEnd`: the closing quote.

A line that ends inside the string or inside braces ends the string, as it ends a plain one, and the parser
reports it.

- *Why in the lexer:* the expressions are then tokens of the file like any others. The parser reads each
  with `expr`, errors carry their own columns, and the formatter, go-to-definition, rename and the editor's
  colors need nothing special.
- *Why in every file:* the lexer does not know which extensions are on. That is safe because a `$` that is
  no part of a name and no metacommand is `Unknown` today, and no statement accepts it. Where the extension
  is off, the parser gives the error it gives today at that `$`.
- *The one place that reads tokens as text is `DATA`.* `crates\syntax\src\data.rs` must give the same items
  for `DATA $"a{b}"` as before. Task 2.1 tests it, with a comment and a `REM` line too.
- *Alternative:* keep one `StringLit` and let the parser or `sema` cut it and parse each piece again. The
  lexer stays untouched, but the pieces are in no tree: every tool needs a second path, and a quote in the
  braces cannot work.

Panel: the compiler engineer and the Rust engineer want the lexer to do it, for the tools' sake. The test
engineer asks for the `DATA` scenario and for the whole corpus to give the same trees. Recommendation: the
lexer.

### 6. The feature's name

`INTERPOLATION`. A released name never changes (spec `compiler/extensions`). Others considered: `STRINTERP`
(shorter, harder to read), `FSTRINGS` (Python's word). C#, Visual Basic .NET, Swift and Scala call the
feature "string interpolation". Decided: `INTERPOLATION`.

`Feature::Interpolation` goes in `FEATURES` of `crates\base\src\extensions.rs` with `adds_words` false, in
the group `QB64RUST`. It reserves no word, so it has no underscore spelling. Joining `next` needs a
`DECISIONS.md` row and a `CHANGELOG.md` entry (spec `compiler/editions`, "What may join the next edition").

### 7. The syntax tree

- The token kinds of decision 5 in `crates\syntax\src\kind.rs`, made in `crates\syntax\src\lexer.rs`.
- In `crates\syntax\src\parser\expr.rs`, where a primary expression is read: at `InterpStart` with the
  feature on, a new node kind `InterpString`, holding the text tokens and one `InterpHole` node for each pair
  of braces, each with its expression. Empty braces, a missing `}` and a `}` alone are errors there.
- With the feature off, `InterpStart` gets the message that an `Unknown` `$` gets today, at the same place.
  Task 2.1 compares the errors of a file with `PRINT $"x"` before and after.
- Accessors in `crates\syntax\src\ast.rs`: `InterpString::parts()` gives the text pieces and the holes in
  order.

### 8. Checking: sema

In `crates\sema\src\check\expr.rs`, an `InterpString` becomes the joining, left to right, of:

- each text piece as a string constant, with `{{`, `}}` and `""` made single;
- each `STRING` expression as it is;
- each numeric expression through the same code that checks a call of `_TOSTR$` with one argument;
- any other type: the error of spec "The text of a value in an interpolated string".

A string with no braces is one constant. Nothing changes below `sema`. The walk of a `CONST`'s value in
`crates\sema\src\check\constants.rs` refuses an interpolated string. The parser refuses a `:` or a top-level
`,` in braces, with a message that names `_TOSTR$` and `PRINT USING`.

### 9. The formatter and the editor

- `crates\format\`: `InterpStart`, `InterpText` and `InterpEnd` are written as they are, with no blank added
  between any two tokens of the string. Inside braces the expression is laid out as code (the case of
  keywords, blanks around operators), with no blank added after `{` or before `}`.
- The editor: the names in the braces are in the tree, so go-to-definition, references and rename find them
  through `sema`. The semantic tokens of `crates\lsp\` and the grammar in `vscode\` color the text as a
  string and the braces' content as code.

### 10. Tests

- **A verification family** (the next free number): programs with the extension on, judged by reviewed
  outputs in `tests\verification\diverged\`, each beside a twin written with `+` and `_TOSTR$` that
  `qb64pe.exe` records. The pair shows the same output.
- **`tests\frontend\`**: one program for each refusal, and one with the extension off.
- **The lexer's change touches every file**, so the syntax crate's tests that compare trees over the corpus
  must stay equal, and `format-oracle` unchanged.
- **`crates\driver\tests\it\`**: `--list-extensions`, and a program in the edition `next`.

## Risks / Trade-offs

- **The lexer changes for every file, also with the extension off.** A program that holds a `$` before a
  quote in a place the lexer does not treat as code could change. → Only `DATA` reads such text; the
  scenario "A DATA line", and the corpus and verification suites in the closing run.
- **Two ways to turn a number into text in one line**: `$"{n}"` has no blank and `PRINT n` has one. → The
  reference's chapter says it in its first example.
- **A reader may expect a format** (`{x:0.00}`). → The error for a `:` in braces says that a format is not
  available and names `_TOSTR$` and `PRINT USING`.

## Migration Plan

Nothing to move: the form is new. Civil War Strategy turns the feature on in its own `qb64rust.toml` when
it chooses to.

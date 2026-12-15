# Proposal: string-interpolation

## Why

Text with values in it is built from pieces joined by `+` or `;`, with each number turned into text by hand.
In Civil War Strategy, 276 lines join text this way, and 18 write `LTRIM$(STR$(…))` to drop the blank that
`STR$` puts before a number (`studies\63` §3 row 5, measured on 2026-12-12). `studies\48` §6 shows one status
message of the game beside the same line in five other languages: interpolation removes most of its length.
`studies\48` §4.2 lists it as worth adding, second in the order of its §5, and its panel notes that a
newcomer misses it "in the first hour". The user asked for this change on 2026-12-13.

## What Changes

- A new language extension, `INTERPOLATION` (design decision 6). Where it is on:
  - `$"text {expression} text"` is a string. Each `{…}` holds an expression, and its value stands there in
    the result: `$"Railroad is carrying {army_name$(a)} to {city_name$(c)}"`.
  - A string value stands as it is. A number stands as `_TOSTR$` gives it, with no blank before it:
    `$"{n} items"` with 5 in `n` is `5 items`.
  - `{{` and `}}` give one brace each, and `""` gives one quote. A backslash is plain text.
  - An interpolated string is an expression. It stands wherever a string does: in `PRINT`, as an argument,
    joined to another string with `+`.
  - The `$` stands directly before the quote and belongs to no name. `PRINT a$"x"` keeps its meaning.
- What is refused, each with a compile error at its place inside the string:
  - an empty `{}`, a `{` with no `}`, and a `}` alone;
  - a value that is neither a number nor a string (a record, an array, a list, a map);
  - an error in the expression itself, reported at its column in the line.
- A plain string keeps its braces: `"{n}"` is the four characters.
- `INTERPOLATION` joins the group `QB64RUST`, so the edition `next` turns it on. It is not breaking: a `$`
  that belongs to no name was a compile error before. A program with no `$EXTENSIONS` line and no `edition`
  key compiles as before, to the same C++.
- The formatter keeps the text of an interpolated string as written. The editor colors the expressions in
  the braces as code and finds the names in them.

Not in this change:

- A format after the expression (`{price:0.00}`), and a width (`{name,10}`). `PRINT USING` stays the way to
  lay a number out.
- An interpolated string in a `CONST`.
- A string of several lines.
- A rewrite of the formatter that turns `"a" + LTRIM$(STR$(n))` into `$"a{n}"`. A program is moved over by
  hand; Civil War Strategy's own move is the game's decision, in its repo.

## Capabilities

### New Capabilities

- `language/string-interpolation`: the interpolated string, how a value becomes text, the braces, and what
  is refused.

### Modified Capabilities

- `compiler/extensions`: the feature `INTERPOLATION`, in the group `QB64RUST`, with no underscore spelling.

## Impact

- `crates\base\src\extensions.rs` (the feature); `crates\syntax\src\lexer.rs` (the pieces of an interpolated
  string as tokens) and `crates\syntax\src\kind.rs`; `crates\syntax\src\parser\expr.rs` (a new node kind);
  `crates\syntax\src\ast.rs` (accessors); `crates\syntax\src\data.rs` (a `DATA` line keeps its text);
  `crates\sema\src\check\expr.rs`; `crates\format\`; `crates\lsp\` and the grammar in `vscode\` (colors).
- No new IR expression: an interpolated string becomes the joining of strings and the call `_TOSTR$` makes,
  both of which the IR has.
- `tests\verification\`: a new family with reviewed outputs in `diverged\`, each beside a twin in plain QB64
  that `qb64pe.exe` records. `tests\frontend\`: a program for each refusal.
- The reference: a new chapter `string-interpolation.md`, the entries `_tostr-str.md`, `str-str.md` and
  `meta-extensions.md`, and the chapters `extensions.md` and `editions.md`.
- `CHANGELOG.md` names what `next` gained, as spec `compiler/editions` asks.

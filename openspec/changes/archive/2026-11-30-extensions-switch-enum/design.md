# Design

## Context

Motivation: `proposal.md`, "Why". The user's rulings that bound the design:

- A form QB64pe 4.7.0 rejects is accepted only behind the extensions switch (`DECISIONS.md` 2026-11-11).
- The switch's shape (2026-11-18): one name per feature, groups, declared per file on metacommand lines,
  plain keywords with an underscore form on request, a project default in `qb64rust.toml`, `!` to turn off,
  a file's lines over the project's default.
- **The enum is a checked type.** On 2026-11-28 the user had Claude write into Civil War Strategy's
  `docs\qb64-friction.md`: "`ENUM` comes first, as a checked type that would catch a `REDRAW_*` value passed
  where a `VICTORY_*` one belongs. Constants with a scope alone would not." Section 4 there adds: "Preserve
  the numeric values used by files."
- The answers of 2026-11-29:
  - the line is spelled `$EXTENSIONS:`;
  - the switch and `ENUM` are one change;
  - the lines stand before the file's first statement;
  - a new project has QB64Rust's extensions on;
  - the group of QB64Rust's own extensions is `QB64RUST`;
  - members are named with the enum's name only (`Hue.Red`);
  - a conversion from a number that is no member's value is a run-time error;
  - a `SELECT CASE` over an enum that misses a member, with no `CASE ELSE`, is a compile error;
  - an array may be declared by an enum and is then indexed by its values only, in this change;
  - the spellings stand: `Hue(n)`, `Hue(name$)`, `CLNG(c)`, `ENUMNAME$(c)`, `ENUMVALID(Hue, n)`,
    `FOR EACH c IN Hue` and `FUNCTION f (…) AS Hue`;
  - an array parameter may be declared by an enum and keeps the check, with `LONG` for a dimension of
    numbers: `l(Side, LONG)`;
  - the underscore form is a spelling of the one feature, not a second feature;
  - `PRINT c` prints the member's name, as a string prints: `PRINT c; d` gives `RedGreen`;
  - an enum's name also clashes with a variable in a file that has the feature off; the enum is renamed;
  - an enum is refused as a type in `DECLARE LIBRARY`; the program passes `CLNG` of the value.
- **An outside review of 2026-11-29**, which the user passed on, found five defects in the draft. Three
  were fixed as it advised: the conversion's exact rule for its argument, the error behavior stated by a
  model and not by the lowering, and a contradiction about a member named `Enum`. The other two are the
  user's answers on array parameters and the underscore form above.
- **The member for zero is Claude's recommendation, not yet a ruling.** Asked about it, the user asked
  what the goal of a BASIC renaissance calls for. Claude's answer: keep the rule. A new variable is usable
  at once, as every BASIC variable is; a beginner's enum counts from 0 and never meets the rule; and it
  can be loosened later without breaking a program (`basic-renaissance\46`; `language-history\LESSONS.md`,
  "Simplicity over efficiency" and "Clear code over short code").
- Two earlier answers of that day are replaced by these: "bare and qualified" names, and "a `LONG` alias
  with two lints". Claude had put both forward from VBA and FreeBASIC, without reading the record above.

What the code does today:

- **The fixes switch is the model for a named set.** `crates\base\src\fixes.rs` has `Fix`, the table `FIXES`
  and the bit set `Fixes`. `crates\driver\src\settings.rs` reads `[fixes]` with the helper `switches`, and
  `crates\driver\src\build.rs` (line 647) puts `fixes.bits()` into the build cache's key. A new project has
  the fixes on and an existing program has them off (`DECISIONS.md` 2026-10-26); `crates\driver\src\init.rs`
  and `vscode\src\newProject.ts` write that.
- **The source encoding is the model for a setting per file.** `SourceFile::project_encoding` in
  `crates\base\src\lib.rs` holds the project's default for one file. `FileLoader::with_encoding` in
  `crates\driver\src\lib.rs` sets it for a file in the settings file's folder or below it. The language server
  gets the same default through the hook `Hooks::project_encoding` (`crates\lsp\src\lib.rs`). The file's own
  line is parsed in `crates\syntax` and kept on its `Tree`.
- **QB64pe has a switch of its own for one feature:** `$UNSTABLE:TYPEFIELDS` (spec
  `language/unstable-features`). It covers the `TYPE` blocks below it. `sema` reads it
  (`crates\sema\src\check\mod.rs`, near line 459).
- **Each file is parsed as a tree of its own**, with its own `Parser` (`parse_tree_with` in
  `crates\syntax\src\parser\mod.rs`). An included file's parser is made in `Parser::include`
  (`parser\meta.rs`).
- **Metacommand lines** go through `metacommand` in `parser\meta.rs`. `sema` reads them again in
  `Checker::meta`, which ends in the error "unknown metacommand".
- **Reserved words** are one fixed table, `KEYWORDS` in `parser\keywords.rs`. `is_keyword` is called from the
  parser and from `sema`, with no file in hand.
- **A dotted name is one token.** The lexer joins `Hue.Red` into one `Ident` (`lexer.rs`, "Dots join name
  parts"). Only a dot after `)` or after a member is a `Dot` token.
- **`CONST`**: `decl::const_stmt` parses it. `Checker::const_stmt` in `crates\sema\src\check\constants.rs`
  defines each constant where its line stands, in `consts_main` or `consts_local`, and each use becomes a
  literal. So an expression does not remember which constant it came from.
- **`TYPE`**: `blocks::type_block` parses it. `Checker::declare_types` (`check\places.rs`) enters every block
  in a first pass, so a type's name is usable above its block. `user_type_of` and `type_of_in`
  (`check\decl.rs`) turn the words after `AS` into a `Ty`. `Ty` is a `Copy` enum (`DECISIONS.md` 2026-10-08).
- **Lints are printed only with `-w`** and in the editor (spec `compiler/lints`, "When lints run"). So a
  check that must not be missed cannot be a lint.
- **The editor's features** read `sema`'s symbols: `SymbolKind` in `crates\sema\src\symbols.rs`, with one
  definition span and reference spans per symbol. Rename edits those spans. The hover text is built in
  `crates\driver\src\hover.rs`.
- **A program with no QB64pe recording** is judged by `tests\verification\diverged\<name>.out.txt`, which
  needs a row of `DIVERGENCES-QB64PE.md` (OpenSpec change `known-output`). `utf8-source` used it (D-077).
- **The suites build every program with `--no-settings`** (`fixes_args` in
  `tools\legacy_tests\run_legacy_tests.py`). So a recorded program can turn an extension on only by its own
  line; the `[extensions]` table is tested by CLI tests.

What other languages do, each checked in the source named:

| Language | Per-file switch | Where it stands | Project default | Groups |
|---|---|---|---|---|
| GHC | `{-# LANGUAGE Ext #-}` | Before `module`; a later one is ignored with a warning | `default-extensions` in the `.cabal` file | Editions such as `GHC2021` |
| Python | `from __future__ import x` | Top of the module | None | None |
| VB.NET | `Option Strict On` | Before any other code; else error BC30627 | The project's compile setting; the file wins | None |
| FreeBASIC | `#lang "qb"` | Anywhere; its manual advises before the first statement | `-lang` | The dialect is one group |
| C# | `#nullable enable` | Anywhere; holds until the next directive | `<Nullable>`; the directive wins | None |
| Perl | `use feature 'say'` | Anywhere; lexically scoped | None | Bundles such as `:5.10` |
| QB64pe | `$UNSTABLE:TYPEFIELDS` | Anywhere; covers what stands below | None | None |

Sources: GHC user's guide, "Pragmas" and "Controlling editions and extensions", and error GHC-28007; PEP
236; Microsoft Learn, "Option Strict Statement", BC30627, "C# preprocessor directives" and "Nullable
reference types"; `..\FreeBASIC\doc\manual\cache\KeyPgPplang.wakka`; perldoc `feature`.

| Language | Enum members are named | Values | A type after its name | Checks |
|---|---|---|---|---|
| VBA | Bare; the qualified form was not checked | `Long`, from 0, plus 1 | Yes, a `Long` | Not checked |
| VB.NET | Qualified, or bare after `Imports`; two imported enums with one member name make the bare name fail | `Integer`, from 0, plus 1; `As` type optional | Yes | None found |
| FreeBASIC | Bare, or qualified on a clash; `Explicit` forces qualified | Integer, from 0, plus 1 | Yes | None |
| C (GCC) | Bare | `int`, from 0, plus 1 | Yes, holds any `int` | `-Wswitch`, `-Wenum-compare`, `-Wenum-conversion` |
| C# | Not checked | Holds any value of its underlying type | Yes | Not checked |
| PureBasic | Bare `#Name` | From 0, `Step`; `EnumerationBinary` doubles | No | None |
| thinBASIC | `Enum.member`, or bare with `SINGULAR` | Next value after an explicit one | Not checked | Not checked |
| C++11 `enum class` | Scoped: not visible in the enclosing scope | `int` unless a type is named | Yes; no implicit conversion to an integer | Not checked |
| Rust | Scoped, `Hue::Red` | From 0, plus 1, or `= constant` on a unit-only enum | Yes; `as` casts to an integer | `match` must cover every variant (E0004) unless `_ =>` |
| Go | Bare constants of a `const` block with `iota`; there is no enum type | From 0 | A named integer type; an untyped constant is assignable to it | None in the compiler; the analyzer `exhaustive` is third-party |
| Python | `Hue.RED` | Any | A class; `Hue(1)` and `Hue['RED']` look a member up | Iteration in definition order |
| Swift | Not checked | Raw values | `init?(rawValue:)` gives nil for no match | `CaseIterable` gives `allCases` |

Sources: Microsoft Learn, "Enum statement (VBA)", MS-VBAL "Enum Declarations", "Enum Statement - Visual
Basic", "Enumerations and Name Qualification" and `Enum.IsDefined`; `KeyPgEnum.wakka` in the FreeBASIC
clone; GCC manual, "Warning Options"; the PureBasic reference as mirrored on developpez.com; thinBASIC's
help page for `Enum`; cppreference, "Enumeration declaration"; the Rust Reference, "Enumerations", and the
Rust Book, chapter 6.2; the Go specification, Effective Go, `golang.org/x/tools/cmd/stringer`, Go issue
19814 and `nishanths/exhaustive`; Python's "Enum HOWTO"; Apple's `CaseIterable` page. PowerBASIC's own
manual was not found, so its row is left out. Rust's way from an integer to an enum was not found in its
reference.

What the design takes from the tables:

- Scoped names, no silent conversion to or from a number, and a branch that must cover every member: C++11
  and Rust.
- A conversion from a number that fails when no member matches: Python's `Hue(1)` and Swift's
  `init?(rawValue:)`.
- A member's name and a loop over the members, in the language and not in a tool: Python and Swift. Go
  needs `stringer` for the name, and Rust the `strum` crate for the loop.
- Values from 0, each 1 more: every language with numbered members above.
- The first rows (VBA, FreeBASIC, C) are the older form, an integer with names. The first draft of this
  change copied it; this design does not.

Nothing here was copied from FreeBASIC (`CLAUDE.md` working rule 3).

## Goals / Non-Goals

**Goals:**

- A file with no `$EXTENSIONS` line and no `[extensions]` table compiles to the same C++ as before, byte for
  byte. No snapshot of an existing program changes.
- A value of the wrong enum, or a plain number in an enum's place, never compiles. The check is an error of
  the compiler, not a warning that a build without `-w` hides.
- libqb is not edited. What an enum needs at run time is a table in the generated C++ and a small header
  of our own, as the two traces have. A value of an enum is a plain 32-bit integer after `sema`.
- A second extension can be added by one row in a table and its own parser and checker code, with no change
  to the switch.

**Non-Goals:**

- A flag for `$IF` that tells whether a feature is on.
- A form of the line that QB64pe reads as a comment. A file that uses an extension is not a QB64pe program.
- Members that carry data, and pattern matching over them.
- Checking the bytes that `GET`, `_MEMGET` or `POKE` put into an enum variable.

## Decisions

### D1. Features, groups and the set: `crates\base\src\extensions.rs`

A new module beside `fixes.rs`, of the same shape: `Feature` (`Enum`), the table `FEATURES` with each name
and one line of description, `Group` (`Qb64Rust`) with the table `GROUPS`, and the set `Extensions`.
`Extensions::apply(item)` takes one item of a line or one key of the table.

**A feature has a state of three values, not a bit:** off, on with the plain words, or on with the
underscore words (`Spelling`). `Extensions` holds two bits per feature, and `spelling(feature)` gives
`Option<Spelling>`. The item `ENUM` sets plain, `_ENUM` sets underscore, `!ENUM` and `!_ENUM` set off, and
a group sets plain. The last item wins (user, 2026-11-29: "one feature, two spellings").

*Alternative, the earlier draft:* two features, `ENUM` and `_ENUM`, turned on and off apart. A new project
has the group on, so a file that wanted a variable named `enum` needed `$EXTENSIONS:!ENUM, _ENUM`. An
outside review of 2026-11-29 found that; no need for both spellings in one file was found.

The table has no `all` key, unlike `[fixes]`. A later group may not fit with another: strict QuickBASIC 4.5
and QB64Rust's own extensions are two such groups. *Alternative:* `all`, as the fixes have. It would have to
change its meaning when such a group arrives.

### D2. The project's default reaches each file as the encoding does

`SourceFile` gets `project_extensions: Extensions`, set where `project_encoding` is set:

- `crates\driver\src\settings.rs`: `Parsed` and `Build` get the set read from `[extensions]`. The table is
  read with a helper like `switches`, without `all`, and with groups applied before features.
- `crates\driver\src\lib.rs`: `FileLoader::with_encoding` becomes `with_project(folder, encoding,
  extensions)`, and `encoding_in` gives both for a folder. The three callers in `main.rs`, `report.rs` and
  `unit_tests\loader.rs` pass the set.
- `crates\lsp`: the hook `Hooks::project_encoding` becomes `Hooks::project_defaults`, which gives the folder,
  the encoding and the set. `analysis.rs` sets both on each file.

*Alternative:* pass the set to `sema` as `Fixes` is passed. That gives one set for the program, and the
user decided on one per file.

### D3. The lines are read by the parser, at the head of the file

`parser\meta.rs`, `metacommand`, in the branch `Directive::Other`: a line that starts with `$EXTENSIONS` is
handed to a new `crates\syntax\src\extensions.rs`, which splits the items and applies them to the parser's
set. The parser starts each file with `SourceFile::project_extensions` of that file, in `parse_tree_with`.
So an included file starts from the project's default, not from the including file's set
(spec `compiler/extensions`, "The setting is per file").

The parser keeps one flag per file: whether it has taken a statement yet. A blank line, a comment (a
metacommand comment such as `'$INCLUDE` too) and a metacommand line do not set it. A `$EXTENSIONS` line met
with the flag set is the error of "Where the line stands" and changes nothing.

So a file has one set. It is kept as `Tree::extensions`, which the formatter and the language server read
(D9, D10). The parser reports the line's errors, since it is the one that reads it. `Checker::meta` in
`sema` accepts any line that starts with `$EXTENSIONS` and does nothing.

*Alternative, my first draft:* a line takes effect from where it stands, as `$UNSTABLE:TYPEFIELDS` and C#'s
`#nullable` do. `ENUM` would then be a name above the line and a reserved word below it, and every tool
would need the set per line. The head-of-file rule can be loosened later without breaking a program; the
other way round cannot.

### D4. The feature's words are reserved by the parser, not by the keyword table

`KEYWORDS` and `is_keyword` stay as they are. They have no file in hand, and `sema` calls them for names of
every file.

In a file with `Feature::Enum` on, the parser gives an error at every `Ident` token whose name part is one
of the feature's words in the file's spelling (`ENUM`, `ENUMNAME`, `ENUMVALID`, or the three with an
underscore), except where the word is the form itself: the block's opener, the word after `END`, and the
two function calls. The words of the other spelling are ordinary names. The token `Kind.Enum` is refused
too, by its part after the dot, so no member can have such a name (spec, "An enum is not named like a
reserved word or a built-in"). The check is one place: where the parser takes an `Ident` (`Parser::bump`
or the token source it reads from; the task finds the narrowest one). The error names `$EXTENSIONS:_ENUM`.

`EACH` and `IN` are not reserved. They are words only in `FOR EACH name IN name`, which no QB64pe program
can hold: `FOR EACH` there is a `FOR` whose counter is named `EACH`, and it needs `=` next. Measured
(`verification\v81_a3`): `qb64pe.exe` rejects `FOR EACH c IN Hue` at its line with "Expected FOR name = start
TO end".

*Alternative:* add the words to `KEYWORDS` and give `is_keyword` a set. About 40 call sites would need the
file's set, most of them in `sema`, for a rule the parser can enforce alone.

### D5. The new forms in the parser and the AST

- `crates\syntax\src\kind.rs`: `EnumBlock`, `EnumHeader`, `EnumMember`, `ForEachBlock`, `ForEachHeader`.
- `parser\mod.rs`, `word_statement`: at `ENUM` with the feature on, `blocks::enum_block`; at `FOR` followed
  by the word `EACH` and a name, with the feature on, `blocks::for_each_block`. Both join the depth limit.
- `parser\blocks.rs`: `enum_block`, written after `type_block`. A member is an `Ident` and then a statement
  end, or an `Ident`, `=` and an expression. `Closer::EndEnum` is found only while an `EnumBlock` is the
  innermost open block, so `END` in any other place is read as today. `for_each_block` shares `NEXT` with
  `for_block`.
- `parser\proc.rs`: after a `FUNCTION` header's parameter list, `AS` and a name, with the feature on. The
  name must be an enum; `sema` refuses any other type there with "not supported yet", since QB64pe's later
  `FUNCTION … AS type` for records is a `SOMEDAY.md` row of its own.
- `ast.rs`: `EnumBlock`, `EnumHeader`, `EnumMember`, `ForEachBlock`, and the result clause of `ProcDef`.
- `Hue.Red`, `Hue(n)`, `ENUMNAME$(c)` and `ENUMVALID(Hue, n)` need no new syntax. The first is one
  `Ident`, and the others parse as calls. `sema` gives them their meaning.

What may stand between members follows `type_block`: `skip_blank_or_meta`. Whether a colon may separate two
members also follows it. Measured (`verification\v81_a4`): `qb64pe.exe` builds `TYPE a: x AS LONG: END TYPE`
on one line, and QB64Rust does too. So `ENUM Hue: Red: Green: END ENUM` is a block of two members, a
scenario of spec `language/enums`, "The ENUM block". The `SOMEDAY.md` row "several members on one line" is a
list with commas, `Red, Green`, which neither block takes.

With the feature off, `qb64pe.exe` rejects an `ENUM` block at its `ENUM` line with "Syntax error"
(`verification\v81_a2`). QB64Rust's error of D6 stands at the same line.

### D6. `ENUM Hue` with the feature off

With the feature off the parser does not know the word, and `ENUM Hue` parses as a call of a SUB `ENUM`
with one argument. `sema` reports a call of a SUB that does not exist. In that error's place
(`check\proc.rs`, the call of an undefined SUB; the task names the function), when the SUB's name is `ENUM`
or `_ENUM` and the program defines no such SUB, the message is the one of spec `language/enums`, "ENUM where
it is no word of the language". The same place gives the message for a plain `ENUM Hue` in a file with the
underscore spelling, where it names `_ENUM`. Nothing else changes for such a file.

### D7. A type of its own: `Ty::Enum(EnumId)`

- `crates\sema\src\lib.rs`: `EnumId`; `Program::enums: Vec<Enum>`, each with its name, its members (name,
  value, span) in order, and its block's span; and the variant `Ty::Enum(EnumId)`. `Ty` stays `Copy`. Its
  size is 4 in `size_of` and the layout functions.
- **Every `match` over `Ty` gets its arm.** The workspace forbids `_ =>` on such enums (`DECISIONS.md`
  2026-10-04), so the compiler lists each place: about 190 name `Ty::User` today. Most arms are the answer
  "not a number, not a string". That is where the checking comes from: an enum value is refused by the same
  code that refuses a record in arithmetic, `PRINT` or an array index, with a message of its own that names
  `CLNG` or the conversion.
- **The IR never holds it.** `crates\ir\src\lower.rs` turns `Ty::Enum(_)` into `Ty::I32` in every type it
  copies, and `crates\ir\src\validate.rs` refuses a program that still has one. So an enum value is a
  `LONG` for `codegen-cpp`, the wasm path and libqb. `Ty` is one type shared by `sema`, the IR and
  `codegen-cpp` (counted 2026-11-29: `Ty::User` is named 88 times in `sema`, 19 in `ir` and 80 in
  `codegen-cpp`), so their exhaustive matches still need an arm. It stands beside `Ty::I32`'s and does the
  same, so the C++ of a value is that of a `LONG`. The one thing about enums that reaches the code
  generator is the lookup of D8, with its tables.
  *Alternative, my first draft:* no new type, an alias of `LONG` with the enum kept on the side for two
  lints. It can refuse nothing, and the record of 2026-11-28 asks for a type that refuses.
- **The enums are entered in a first pass.** `Checker::declare_enums` in `check\places.rs` runs beside
  `declare_types` over the `EnumBlock`s the walk collects. It works out every member's value there, with an
  evaluator of numbers, operators and the earlier members' bare names (`consteval`'s arithmetic, with a map
  of the block's own members in place of the constants). No `CONST` is known in that pass, which is why a
  member's value cannot name one. The pass also checks the names, the values (each once, one of them 0)
  and the clash with a `TYPE` or another enum.
- **The enum's name against other names.** `enums_by_name` is filled before the second pass. Where the
  checker makes a variable, a constant, a procedure or a label, it looks the name up there, whole and up to
  its first dot, and refuses a match.
- **`Hue.Red`.** Where the checker resolves a name (`check\expr.rs`, before variables and constants): a
  dotted name whose part before the first dot is an enum is a member, or the error that lists the members.
  The expression is a literal of the member's value with the type `Ty::Enum`.
- **After `AS`.** `type_of_in` (`check\decl.rs`) gives `Ty::Enum(id)` for an enum's name, and refuses
  `_UNSIGNED` and `* n` with it. A `FUNCTION`'s result clause sets the result's type the same way.
- **Assignment, arguments, comparison.** The places that convert a value to a target's type
  (`check\ops.rs` and the store and argument checks) get one rule: both sides the same `EnumId`, and no
  conversion. A parameter passes by reference as a `LONG` does.
- **An array declared by an enum.** A dimension of an array's `Shape` (`crates\sema\src\lib.rs`) gets
  `index_enum: Option<EnumId>`. Where bounds are read (`check\decl.rs`, the `DIM` family), a dimension
  that is one name and an enum takes its bounds from the smallest and largest member's value. Where an
  index is checked (`check\places.rs`), such a dimension takes only a value of that enum, and stores its
  number; every other dimension refuses an enum value, as arithmetic does. Nothing after `sema` reads the
  field. Ada's `array (Month) of …` is the model (AdaCore, "Introduction to Ada", chapter "Arrays").
- **`REDIM` keeps the enums.** The `REDIM` check in `check\decl.rs`, which already refuses another number
  of dimensions or another type, also compares each dimension's `index_enum` with the array's. The
  array's `Shape` is set once, by its first declaration, and a later `REDIM` cannot change it.
- **A plain parameter that resizes.** A `REDIM` of a parameter changes the caller's array (spec
  `language/arrays-and-types`, the `REDIM _RETAIN p(0 TO 5)` scenario of "REDIM _RETAIN"), so an enum's
  array passed to `a()` could lose its enum. The checker records, for each procedure, the array
  parameters it `REDIM`s or `ERASE`s, with the line, and the calls that pass a parameter on to another
  procedure's `a()`. A procedure may be checked after its callers, so the check runs once all bodies are
  checked: each call that passes an enum's array to a plain parameter is tested against those sets,
  followed through the calls. The error names the line of the `REDIM` or `ERASE` it reached.
- **An array parameter that names its dimensions.** `parser\proc.rs` takes names between an array
  parameter's parentheses, with the feature on: `a(Side)`, `t(Side, Phase)`, `l(Side, LONG)`. A name is an
  enum, or the word `LONG` for a dimension of numbers (user, 2026-11-29); `sema` refuses any other word
  and a list with no enum. The parameter's shape gets the same `index_enum` per dimension, `None` for
  `LONG`. Where an array argument is checked (`check\proc.rs`), the argument must have the same number of
  dimensions and the same `index_enum` in each. A parameter written `a()` has none and takes any array,
  indexed by numbers.
- **`PRINT` of an enum value.** In the check of a `PRINT` item (`check\io.rs`), an item of type
  `Ty::Enum` becomes a string item: the lookup "member to text" of D8, which for a value that is no
  member gives the enum's name, `(`, the number without its leading blank, and `)`, and raises no error. Since the item is a string, `PRINT` adds no blank before or after it; an outside review of
  2026-11-29 found that an earlier draft promised a number's spacing and would have printed a string's.
  `Hue(99)` is the text of the conversion that would fail, so it says both the type and the value.
  `PRINT USING` and `WRITE` refuse the value, as arithmetic does.

### D8. What an enum needs at run time is a table and a small C++ helper

`Hue(n)`, `Hue(name$)`, `ENUMNAME$(c)`, `ENUMVALID(Hue, n)`, `FOR EACH` and `PRINT c` need the members at
run time: their values and their names.

- **A table per enum, written by the code generator.** `crates\codegen-cpp` writes, for each enum that a
  program uses in one of these forms, two static arrays into the generated C++: the values and the names,
  in the block's order. It already writes such tables for the call trace (`call_trace.rs`, `qbr_ct_names`).
- **A helper header of our own.** A new `crates\codegen-cpp\src\enum_rt.h`, included into the generated C++
  as `call_trace_rt.h` and `trace_rt.h` are (`include_str!`). It holds about six short functions over a
  table: number to member, the validity test, member to name, name to member, ordinal to member, and
  member to text for `PRINT`. Where a form fails, the helper raises error 5 the way a libqb built-in does
  (the same call `qbs_asc` makes), so the spec's rule "A conversion's error behaves as a built-in
  function's" holds because it is one. No file of `libqb\` is edited.
- **The measured model** (`verification\v81_b1` to `b4`; QB64Rust already gives the same for each). Under
  `RESUME NEXT`, `ERL` is the failing line, and the failing built-in gives 0 or an empty string: the
  statement runs to its end. `a = ASC(s$)` sets `a` to 0, `b = ASC(s$) + 1` sets `b` to 1, `t$ = "<" +
  CHR$(n) + ">"` sets `t$` to `<>`, and the statements after a colon on that line run. A user FUNCTION
  called while the error is pending returns without running its body: in `IF ASC(s$) = 0 OR Check& THEN`,
  `Check&` is not counted, and the `THEN` branch runs. An argument with a side effect is evaluated once.
  Under `RESUME`, the statement runs again. So a helper that raises error 5 and returns the member of value
  0, or an empty string, is that model, as `qbs_asc` is.
- **In the IR.** `crates\ir\src\lib.rs` gets one expression for these lookups, with the `EnumId`, the
  operation and its argument, and the IR carries each enum's members for the tables. This is the one place
  the IR knows about enums; a value's type is still a 32-bit integer there (D7).
- **In `sema`.** `Hue(…)` is resolved where a call of a name is resolved (`check\expr.rs`): a name that is
  an enum, with one argument, is the conversion by the argument's type. A constant argument is answered at
  compile time. `ENUMNAME$` and `ENUMVALID` are entries of the built-in table that are known only in a
  file with the feature on.
- **The argument's type.** The helpers take a 64-bit integer, so a `LONG` or smaller argument widens
  without loss. An `_UNSIGNED _INTEGER64` argument goes to an unsigned variant. A float argument never
  reaches a helper: the checker refuses it. `ENUMVALID` and the conversion call the same test.
- **`FOR EACH c IN Hue`** becomes an ordinary `FOR` over a hidden `LONG` from 1 to the number of members,
  whose first statement stores the member of that ordinal into `c`, and after which, when the loop ends
  by itself, one statement stores the last member into `c`. The hidden counter is a variable the checker
  makes, as it makes temporaries today; the task names that mechanism.
  - A `NEXT c`, or a `c` in a `NEXT` list, is matched to this loop where the parser matches `NEXT`
    names to open loops, and stands for the hidden counter.
  - `_CONTINUE` and `EXIT FOR` act on the hidden `FOR`, which is the innermost loop, so they need nothing
    of their own. `EXIT FOR` jumps past the store of the last member, so `c` keeps its value there.
  - The value after the loop is my choice (spec, "How a FOR EACH loop is closed and left"). A `FOR`'s
    counter ends one step past its last value, but no value past the last member is a member.
- **The wasm target** compiles the same generated C++, so it gets the tables and the header with no change
  of its own. Task 3.7 builds one enum program there.

*Alternative, the earlier draft:* the checker writes a hidden BASIC FUNCTION per enum and form, made of
`SELECT CASE` and `ERROR 5`. I chose it to keep the code generator untouched. It was the wrong trade:

- The checker has never written a procedure. A FUNCTION needs a file and a line (`Proc::file`, `line`),
  which a hidden one does not have.
- `RESUME NEXT` after an error in a FUNCTION goes on inside that FUNCTION. The spec asks for what a
  built-in does, and a BASIC FUNCTION is not one.
- The debugger, coverage, both traces, the lint `unused-procedure`, the outline and the symbols would each
  have had to learn to skip it, each with a test.
- The code generator is touched anyway, by the arms of D7.

An outside review of 2026-11-29 made the first point: that the forms can be written in BASIC is no reason
to write them so.

### D9. `SELECT CASE`, symbols and the editor

- **`SELECT CASE` over an enum** (`check\blocks.rs`, `select_block`): each `CASE` item must be of the
  selector's enum (D7). At the block's end, with no `CASE ELSE`: when an item is no constant, the error
  asks for `CASE ELSE`; else each member's value is tested against the `CaseItem`s (`Is(op, v)`,
  `Range(lo, hi)`), and the members that match none are named in the error.
- `crates\sema\src\symbols.rs`: `SymbolKind::Enum(EnumId)` and `SymbolKind::EnumMember(EnumId, u32)`.
- A use `Hue.Red` is one token and gives two references: the part before the dot for the enum, the part
  after it for the member. A member's bare name in a later member's value (`High = Low + 16`) gives a
  reference for the member; `declare_enums` (D7) records it when it evaluates the value. Every other
  place the name is written gives a reference for the enum: `AS Hue`
  (a `FUNCTION`'s result too), a dimension in `DIM cash(Side)` and in a parameter `a(Side)`, `Hue(n)`,
  `ENUMVALID(Hue, n)` and `FOR EACH c IN Hue`. Rename and find references work on these spans. The list
  is the one of spec `editor/language-server`, "Every place an enum's name is written"; a place added to
  the language later is added to both.
- `crates\driver\src\hover.rs`: the text for a member, an enum, and a variable of an enum.
  `crates\lsp`: `symbols.rs` and `folding.rs` get the blocks; `completion.rs` offers the members after
  `Hue.`, and puts them first where the checker's index says a value of that enum is expected.
- Each `match` over `SymbolKind` gets its two arms, in `hover.rs`, `cpp_errors.rs`, `library.rs` and
  `crates\format\src\fmt.rs` too.
- The words `ENUM`, `ENUMNAME$` and `ENUMVALID` in completion come from `Tree::extensions` (D3).
- `crates\dap`: a variable of an enum shows its number, as a `LONG`. Showing the name is a `SOMEDAY.md`
  row.
- `vscode\syntaxes\qb64rust.tmLanguage.json`: the patterns of spec `editor/language-support`.

### D10. The formatter

- `crates\format\src\walk.rs`: `EnumBlock` joins the blocks whose body is indented, beside `TypeBlock`.
- `crates\format\src\stmt\decl.rs`: the header, a member and the closer, written beside the `TYPE` code.
- `crates\format\src\words.rs`: `("ENUM", "Enum")`. The word is written as a keyword only for a token of an
  `EnumHeader` or of the block's closer, so a variable named `enum` in a file with the feature off keeps its
  spelling.

The format oracle compares with `qb64pe -y`, which rejects these files. Their expected layout is a file of
our own in the format corpus. `tests\format\known_differences.list` already names files that differ from
the oracle; the task uses it or adds a mark for a file with no oracle.

### D11. `--list-extensions` and the build cache

- `crates\driver\src\main.rs`: `--list-extensions`, beside `--list-fixes`.
- `crates\driver\src\build.rs`, the cache key near line 647: the project's set's `bits()` after the fixes'.
  A file's own lines are in its bytes, which the key already covers.

### D12. Tests without a QB64pe recording

- **A row of `DIVERGENCES-QB64PE.md`:** a file that turns an extension on is read differently from QB64pe,
  which rejects it. The programs below name it in `divergences\`.
- **A verification family** with the next free number (`v79` on 2026-11-29). `qb64pe.exe` records each
  program once, as rejected. Our outputs go to `tests\verification\diverged\`, each reviewed by hand against
  the spec's scenario it shows. Each program has its own `$EXTENSIONS` line, since the suites build with
  `--no-settings`.
- **Every refusal has a program.** For each place of "A value of another type is refused", a frontend
  program per direction (another enum, a number in, an enum out), with its snapshot. This is the list that
  shows the type is checked, so it is written from the requirement's list, not from the code.
- **Off is shown too.** For each accepted form, a frontend program holds the same text without its
  `$EXTENSIONS` line, and its snapshot holds the error.
- **The bytes.** A program writes a record with an enum member and reads it back as `LONG`s, and the
  reverse, to show that a file keeps its numbers.
- **Frontend snapshots** (`tests\frontend\extensions_*.bas`, `enum_*.bas`) for each error scenario, and CLI
  tests in `crates\driver\tests\it` for the settings file, `--no-settings`, `--list-extensions`, the cache
  and `init`.
- **The tools.** One enum program built with `--coverage`, with the value trace, with the call trace and
  for the debugger, to show that each still builds and that a lookup is one step for them, as a built-in
  call is. The wasm target builds one enum program in the browser run.
- **The existing snapshots are the regression test** of the first goal: none may change.

### D13. A new project has the extensions on

- `crates\driver\src\init.rs`: `--extensions on|off`, parsed and defaulted beside `--fixes`
  (`plan.new_project()`), an `[extensions]` section in the file written, and `extensions` in the JSON of
  `--plan`. The template's test (which names each table's keys, near line 1003) gets the table.
- `vscode\src\newProject.ts`: the settings text gets `[extensions]` and `qb64rust = true`.

The option is not a question in the terminal, as `--fixes` is not.

### As built (2026-11-30)

Where the code differs from the decisions above. Claude chose each while building; none is a ruling of the
user's.

- **D7, how a value carries its enum.** A value of an enum is held as a `LONG`: its expression's `ty` is `I32`
  (`Ty::storage` of `Ty::Enum` is `I32`), and its believed type `qb` is `Ty::Enum`, as a `_BIT` value is held in
  its storage type. So `codegen-cpp` computes it as a `LONG` with no rewrite of the expressions; the lowering only
  maps the types of variables, `TYPE` members and FUNCTION results. A value is refused by default:
  `Checker::expr_as` gives an error for an enum's value under `Use::Value`. A place that takes one asks with
  `Use::Enum` and checks it with `enum_value`, which gives it on as a plain `LONG`. *Why:* the IR holds `sema`'s
  own expressions, so a `Ty::Enum` in them would have needed a rewrite of every statement kind, and a value that
  no rule takes is refused at one place instead of at every arm.
- **D7, the dimensions' enums** are in a table of the checker, `array_enums`, not a field of `Shape`, since
  nothing after `sema` reads them. The program keeps a copy for the editor.
- **D5, `FOR EACH`** is a `ForBlock` whose header is a `ForEachHeader`, so `NEXT`, `EXIT FOR` and `_CONTINUE`
  find it as they find a `FOR`. There is no `ForEachBlock`, and no `Closer::EndEnum`: `enum_block` looks for
  `END ENUM` itself, as `type_block` does for `END TYPE`. The hidden counter is a `LONG` variable named
  `0EACH<n>`, which no program can name; the debug info leaves it out. After the loop, `c = IIF(counter > n,
  last member, c)`.
- **D8**, the conversions' twins of `verification\v81_b1`–`b4` (`v81_d1`–`d4`) give the same output byte for
  byte.
- **D9**, the language server's index gets the kinds `Enum` and `EnumMember`, and the `SELECT CASE` blocks over an
  enum and the arrays an enum declares, for completion. A member may be renamed to a reserved word.
- **D10**, the formatter's words of the extension are a table of their own in `lay.rs`, not rows of `words.rs`,
  which `tools\format\layout_words.py` writes from QB64pe's sources.
- **D4**, the parser lets `ENUMNAME$(` and `ENUMVALID(` pass as calls; `sema`'s name checks refuse the extension's
  words as the name of an array, a procedure or a label.

## Risks / Trade-offs

- [`Ty` gets a variant, and about 190 places match on it] → The compiler names every one, since `_ =>` is
  forbidden on `Ty`. An arm that is wrong for enums shows as an accepted program that should be refused, so
  the tests of D12 list every refusal from the spec.
- [The helper header raises an error from C++ of our own, not from libqb] → It calls the function libqb's
  built-ins call. Task 3.5 builds `Hue(n)` first and holds it to the measured model of task 1.2 before the
  other lookups are written.
- [The IR and the code generator now know one thing about enums: the lookup] → One expression kind and one
  header, beside the two the traces already have. A value's type is still a plain 32-bit integer there.
- [An enum variable can hold a value that is no member after `GET` or `POKE`] → The spec says so, and
  `ENUMVALID` tells. Rust forbids this; C# and Go allow it.
- [Every enum needs a member with the value 0] → A group whose file values start at 1 adds a member such
  as `None`. Without the rule a new variable would hold no member.
- [An array declared by an enum whose values have gaps holds elements no member names] → They cost memory
  and nothing else: no index reaches them. The reference page says so.
- [A parameter that names its dimensions fixes how many the array has; a plain `a()` does not] → That is
  the point of naming them. Code that must take arrays of any shape keeps `a()`.
- [`PRINT c` shows a name while every other use needs a conversion] → One exception, chosen by the user for
  a beginner's quick look at a value. `WRITE`, which writes data, still refuses.
- [A legacy include file may have a variable named like a new enum] → The error is at the variable and
  names the enum. The author renames the enum.
- [A later group may clash with `QB64RUST`] → No `all` key (D1), and a group only turns features on
  (`DECISIONS.md` 2026-11-18, point 6).
- [A new project can no longer be built with QB64pe once it uses an enum] → That is what the user chose for
  a new project, as with the fixes and UTF-8. `--extensions off` and the commented line give the other way.
- [QB64pe may accept `$EXTENSIONS:ENUM` silently and then fail at `ENUM`, or fail at the line] → Either way
  it rejects the program. Measured (`verification\v81_a1`): `qb64pe.exe` fails at the line itself, "Syntax
  error" at line 1, even with nothing of the extension below it.

## Migration Plan

Nothing to migrate: every feature is off unless a file or its project turns it on. A program that wants its
`CONST` groups as enums changes each use: `REDRAW_MAP` becomes `Redraw.Map`, a variable gets `AS Redraw`,
and a value read from a file goes through `Redraw(n)`. The compiler names every place it missed.

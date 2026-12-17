# Design

## Context

See `proposal.md` for the reasons. What the code does today, read on 2026-12-13:

- `crates\syntax\src\parser\decl.rs`, `dim_item`, reads one item: a name, its bounds, its `AS` clause. `DIM`,
  `REDIM`, `STATIC`, `SHARED` and `COMMON` all read their items through it. After the item, `=` is left for
  `p.recover()`, which reports it as a syntax error.
- `crates\syntax\src\parser\blocks.rs`, `for_header_parts`, reads `FOR`, a name with optional indexes, `=`, the
  start, `TO`, the end and `STEP`. A word `AS` after the name fails at `expect(Eq, …)`.
- `crates\sema\src\check\decl.rs`: `dim` picks the storage (`Storage::Main` or the procedure's locals) and calls
  `declare_items` with a `Declarer` (`Dim`, `Static`, `Common`, `Redim`). Variables are found by name and type
  through `lookup_var` and `find_var`.
- `crates\sema\src\check\blocks.rs`: `for_block` checks the header through `for_header` and `for_var`, then the
  body, then the `NEXT`, and pushes one `StmtKind::For`.
- `crates\sema\src\check\mod.rs`: `assign` checks an `AssignStmt`, and `assigned` converts a value to its
  target's type.
- An extension is a `Feature` in `crates\base\src\extensions.rs`. The parser asks `p.extensions.is_on(…)`, and
  `sema` asks `file_extensions(span.file).is_on(…)`.
- FreeBASIC has both forms (its manual in `..\FreeBASIC\doc\manual\cache`, read only): `KeyPgDim.wakka`,
  "Initializers", and `KeyPgFornext.wakka`. Its counter declared with `As` lives only inside the loop in its
  dialect `-lang fb`, and in the whole procedure in `-lang qb` and `-lang fblite`, "as in QB".

## Goals / Non-Goals

**Goals:**

- No new IR statement. A value is an assignment, and a declared counter is a local variable of its
  procedure. The one change below `sema` is a number on a variable that keeps the C++ names of two loops'
  counters apart (decision 8).
- A file with the extension off is read and compiled exactly as before.
- One shape in the syntax tree for each new form, so that the formatter and the editor read it without asking
  which statement it is in.

**Non-Goals:**

- Block scope for anything other than a declared `FOR` counter. A `DIM` with a value keeps the procedure scope
  every `DIM` has.

## Decisions

Decisions 2, 3, 4 and 5 are choices the user has not made. Each gives the panel's view and a recommendation,
and task 1.1 puts them to the user before any code. The specs are written to the recommendations.

### 1. The feature

`Feature::DimInit` in `crates\base\src\extensions.rs`, in `FEATURES` with `adds_words` false, and in the group
`QB64RUST`. It reserves no word, so it has no underscore spelling. The edition `next` turns the group on, so
it gets the feature with no change to `crates\driver\src\settings.rs`. Joining `next` needs a `DECISIONS.md`
row and a `CHANGELOG.md` entry (spec `compiler/editions`, "What may join the next edition").

*Why an extension at all:* spec `compiler/extensions` says that with none turned on the compiler accepts what
QB64pe accepts. QB64pe refuses both forms, so they need a switch.

### 2. A value is assigned each time the line runs (user, 2026-12-13)

`DIM n AS LONG = 5` means `DIM n AS LONG: n = 5`. In a loop the value is assigned at each pass.

- *Why:* it is the only meaning that needs no new rule. A scalar `DIM` already does nothing when it runs a
  second time, so the assignment is the whole effect of the line. It is also what FreeBASIC's `-lang fb` does,
  where a variable in a block is made again at each pass.
- *Alternative:* the value is given once, the first time the line runs, like `STATIC`. Rejected: it needs a
  hidden flag per variable, and a reader of the line cannot tell.

Panel: the pragmatic and QB64 engineers want the plain meaning. The compiler engineer notes that it needs no
IR. Recommendation: as written.

### 3. A value needs a written type (user, 2026-12-13)

`DIM n = 5` is refused; `DIM n% = 5` and `DIM n AS INTEGER = 5` compile.

- *Why:* `DIM n = 5` would make `n` a `SINGLE` by the default type rules, and a reader may expect the type to
  come from the value, as FreeBASIC's `Var` gives it. Refusing it now leaves that form free for later.
- *Alternative:* accept it with the default type. It is one line shorter, and wrong for the reader who expects
  inference.

Panel: the QB64 engineer would accept it, since `n = 5` alone also gives a `SINGLE`. The compiler engineer and
the Rust engineer prefer refusing it, because refusing can be relaxed later and accepting cannot.
Recommendation: refuse.

### 4. A declared counter lives only in its loop (user, 2026-12-13)

This is `studies\63` row 1's open point. The counter is known from its `FOR` line to its `NEXT`. Each loop has
its own variable. A use of the name after the loop is an error, not a new variable.

- *Why:* Civil War Strategy has 201 counters, and many procedures run several loops over the same name. With
  procedure scope, the second `FOR i AS INTEGER` would be a duplicate declaration, so only the first loop of a
  procedure could use the form. FreeBASIC's `-lang fb` makes the same choice.
- *Why an error after the loop, not a fresh variable:* without `OPTION _EXPLICIT`, a use of `i` after the loop
  would quietly make a new `i` of the default type, holding 0. The error turns that trap into a message.
- *Why no shadowing:* a `FOR i AS …` where `i` is already a variable is refused. Allowing it would give one
  name two meanings within a few lines.
- *Cost:* the only block scope in the language, so `sema` and the editor need a rule they have not had. A loop
  whose counter is read after `EXIT FOR` keeps the old form.
- *Alternative:* procedure scope, as in `-lang qb`, with a second `FOR i AS INTEGER` of the same type allowed
  as a no-op. Simpler in `sema`, but the counter then leaks out of the loop, which is what the form is meant to
  stop.

Panel: the Rust engineer asked for this rule in the study and prefers the loop scope. The QB64 engineer notes
that QB has no block scope and that the error after the loop makes the difference visible. The test engineer
asks for the five scenarios of spec `language/control-flow`, "The scope of a declared FOR counter".
Recommendation: loop scope, as written.

### 5. The feature's name (user, 2026-12-13)

`DIMINIT`: both forms declare a variable with its first value, and FreeBASIC's manual calls the part after
`=` an initializer. A released name never changes (spec `compiler/extensions`). Others considered:
`DIMVALUE` (does not suggest the `FOR` form), `DECLINIT`, and two features, `DIMVALUE` and `FORDIM` (more
switches for one idea). The panel has no strong view. Recommendation: `DIMINIT`, one feature.

### 6. The syntax tree

- A new node kind `DimValue` in `crates\syntax\src\syntax_kind.rs` (or wherever the kinds are listed), holding
  `=` and an expression. `dim_item` reads it after the `AS` clause, or after the name and bounds, when
  `Feature::DimInit` is on and the next token is `=`. It is read in every statement that uses `dim_item`, so
  that `sema` refuses it in `STATIC`, `REDIM`, `COMMON` and `SHARED` with a clear message (decision 7) rather
  than the parser with a syntax error.
- `for_header_parts` reads an `AsClause` after the counter's name when the feature is on, the name has no
  indexes and the next word is `AS`. The clause is a child of the `ForHeader`, read by `as_clause` as in a
  `DIM`.
- Accessors in `crates\syntax\src\ast.rs`: `DimItem::value()` and `ForHeader::as_clause()`.
- With the feature off nothing new is read, so the old errors come out unchanged.

`STRING * n` is read as a number or a name after `*` (`as_clause`), so `DIM s AS STRING * 4 = "ab"` is not
ambiguous: the `=` comes after that one token.

### 7. Checking a value: sema

In `declare_items` (`crates\sema\src\check\decl.rs`), after an item is declared:

- With `Declarer::Dim`, a scalar item and a written type (an `AS` clause, the leading `AS` of the statement, or
  a suffix), the value is checked as the right side of an assignment to the new variable, through the same
  code as `assign` in `check\mod.rs`, and pushed as an assignment statement at the `DIM`'s line. Taking the
  common part of `assign` into a function both call is part of task 2.2.
- Otherwise the error of spec `language/arrays-and-types`, "Where a DIM value is refused".

The items are handled one by one, so a later item's value sees the earlier items.

### 8. Checking a declared counter: sema

A stack of open loops on each `Scope` (`check\mod.rs`), one entry per open `FOR` with a declared counter: the
name, its type and the `FOR`'s line.

- In `for_header` (`check\blocks.rs`), when the header has an `AsClause`: `counter_type` reads and checks the
  type first, the start, end and step are read with it, and only then `declare_counter` makes the variable.
  So the counter's name in its own limits is a variable already there, and refused.
- `declare_counter` refuses the name if `name_is_a_variable` (`check\decl.rs`) finds a scalar of that name of
  any type in the scope, or a `DIM SHARED` one in a procedure, or if it is a constant's or a procedure's.
  Otherwise it puts the variable into the scope's `vars` and `plain`, as a `DIM … AS` would, and pushes an
  entry on `Scope::loops`. Every lookup then finds it with no change.
- Each loop has a variable of its own, so the symbol table (`crates\sema\src\symbols.rs`, which keys a
  symbol by its `VarId`) gives each loop's counter its own definition and references: go to definition finds
  that loop's `FOR` line, and a rename changes that loop only. Two loops of one procedure that declare the
  same name and type would get one C++ name, so the later ones are numbered: `Var::instance` in `sema` and
  in the IR (`crates\ir\src\lib.rs`), counted per scope in `Scope::loop_vars`, and `var_name`
  (`crates\codegen-cpp\src\names.rs`) ends their names in `_for1`, `_for2`. A variable's name is in capitals,
  so the lower case is no other variable's. What is shown (errors, the editor, `compiler/debug-info`,
  `compiler/value-trace`) is the name as written; the debug file carries the C++ name beside it.
- `for_block` pops the entries of the loop after the `NEXT` is checked (`close_loop_counters`): the name
  leaves `vars` and `plain` and goes into `Scope::loop_names`, with the `FOR`'s line. After that, a new
  variable of the name (`variable`) or a `DIM` or `SHARED` of it (`declare_each`, `shared`) is the error that
  names that line (`after_loop`). A SUB's `SHARED` of a name that a main-module loop declared is the same error
  (`main.loop_names`). A later `FOR` that declares the name again is allowed.
- These are fields of `Scope`, so the main module and each procedure have their own.

The textual rule (from the `FOR` line to its `NEXT`) matches how `sema` already walks a procedure in order. A
`GOSUB` routine below the loop that reads the name is outside, and gets the error.

### 9. The formatter and the editor

- `crates\format\src\walk.rs`: blanks around the `=` of a `DimValue`, as around an assignment's; the `AS`
  clause of a `ForHeader` laid out as in a `DIM`. With the extension off no new node exists, so
  `format-oracle` is unchanged.
- `crates\lsp\`: go-to-definition and hover on a declared counter find its `FOR` line; on a variable declared
  with a value, its `DIM` as for any variable. Where the editor finds names by its own walk rather than
  through `sema`, the loop scope is applied there too; task 3.3 finds out which.

### 10. Tests

- **A verification family** (the next free number, task 2.5 checks; `v90` was the last on 2026-12-13):
  programs with the extension on, judged by reviewed outputs in `tests\verification\diverged\`, each beside a
  twin written with a separate `DIM` and assignment that `qb64pe.exe` records. The pair shows the same output.
- **`tests\frontend\`**: one program for each refusal, and one for each form with the extension off.
- **`crates\driver\tests\it\`**: `--list-extensions`, and a program in the edition `next` that uses both forms.
- **The editor**: go-to-definition and hover on a declared counter, in `crates\lsp\tests\it\server.rs`.

## Risks / Trade-offs

- **The loop scope is a rule no other part of the language has.** A reader used to QB may expect the counter
  after the loop. → The error after the loop names the `FOR` line, and the reference's page `for.md` says it.
- **The value's evaluation order with several items** is a guarantee the old form did not need. → The
  scenario "A value that uses a variable to its left" fixes it.

## Migration Plan

Nothing to move: the forms are new, and no file in `next` holds them. Civil War Strategy turns the feature on
in its own `qb64rust.toml` when it chooses to.

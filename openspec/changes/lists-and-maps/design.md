# Design

## Context

Motivation: `proposal.md`, "Why". The user's rulings that bound the design:

- A language extension goes behind the switch, per file, one name per feature, with groups
  (`DECISIONS.md` 2026-11-11 and 2026-11-18; spec `compiler/extensions`).
- The answers to `studies\62` §10 (2026-12-06): a list and a map are values, copied on assignment and never
  null (1); their operations are written with a dot (4); a list's first index is 0 (5); new functions go
  into modules and only what needs syntax becomes a word (9); lists and maps come after modules (10).
- From `studies\62` §5.3 and §5.5, accepted on 2026-12-06 with the rest of the study's design: two built-in
  types and no generics a program writes; a checked item type; any variable type as an item; a string, an
  integer or an enum as a key; insertion order; a run-time error for a missing key or index; a list or map
  as a `TYPE` member, with `PUT` and `_MEM` of such a record refused; arrays stay, with two conversions; a
  thin layer over C++'s containers at run time; the order of the dot (a visible variable first); `FOR EACH`
  over items and keys; a FUNCTION's result written with `AS`, a record's too; the feature's name
  `COLLECTIONS` (§6).

**Nine points the rulings above left open, answered by the user on 2026-12-07** (`DECISIONS.md`). Each was
put with the panel's view below. Seven follow Claude's first version; point 2 differs, and with it two
follow-up questions were asked and answered.

1. **No word is reserved.** `LIST`, `MAP` and `OF` are words only after `AS` (D2). `studies\62` §5.5 called
   `LIST` and `MAP` words of the language, and the ruling of 2026-11-18 says new keywords are plain words.
   Both hold; the question was only whether a file may still name a variable `map`.
2. **An item is written in square brackets:** `names[0]`, `ages["Ann"]` (D5). Claude's first version was
   parentheses, `names(0)`, as an array element is written. The user chose brackets.
   - *Follow-up, answered the same day:* a list variable may share its name with an array or a FUNCTION,
     by QB64's rule that a scalar `a` and an array `a()` may both exist (D4). Brackets tell them apart.
   - *Follow-up, answered the same day:* a list literal, `["Ann", "Bob"]`, is built in this change; a map
     literal waits (D16). The user's answer to point 9 had listed "a literal" among the refusals; the
     specific answer on the literal stands over it.
3. **An item passed to a SUB is copied in and copied back** (D8).
4. **`FOR EACH` loops over the items the list held when the loop started** (D9).
5. **The result clause takes any type, numbers and strings too,** with `COLLECTIONS` on (D10).
6. **Error 9 for a missing index and for a missing key,** and for `Remove` of a key that is not there (D7).
7. **The set of operations** of the proposal: eleven for a list, six for a map (D6).
8. **Arrays of lists and maps are allowed** (D4). The study names only `TYPE` members.
9. **What the first version refuses** (the proposal's "Not in this change"): a map literal, `=` between two
   lists, `PRINT` of one, an operation on a FUNCTION's result, and an item as the target of `INPUT` and the
   like (D11).

**The panel's view** (role-played, `docs\rules\panel.md`), on the nine points as first put:

- **Pragmatic engineer:** agrees with all nine. Point 9 keeps the change bounded, and each refusal can be
  lifted later without breaking a program.
- **QB64 engineer:** point 1 matters most. `map` is an array's name in many games, and about 15 source
  files of the four game ports use `map` or `list` as a name. A project made by `qb64rust init` has the
  group on, so reserving the words would break such a file the day it joins a new project. Agrees with
  point 2: parentheses are how BASIC has always reached an element.
- **Compiler and languages engineer:** point 2 has one cost, that `names(0)` now has three readings (an
  array, a FUNCTION, a list), so D5 refuses an array or a FUNCTION of a list's name. For point 3, prefers
  copy in and copy back over a true reference: a reference into a container dangles when the SUB changes
  the container.
- **Rust engineer:** point 8 costs little, since a record with a list member in an array needs the same
  code. Wants the run-time helper type-erased, one implementation for every item type (D12).
- **Test engineer:** point 4 makes the loop's output independent of what the body does to the list, which
  is easy to specify and to test. Wants every refusal of point 9 to have a program.
- **A newcomer from Python or JavaScript** (added because these types are aimed at them): expects
  `names[0]` and gets `names(0)`, which the guide must say once. Will miss a literal most of all in point
  9. Would accept `Add` three times for now.
- **A teacher of beginners** (added because lists are taught early): for point 5 wants one rule, "write the
  result's type after `AS`", and not a rule with exceptions for numbers.

**The panel recommended** the nine as first written. It split on one: the newcomer and the teacher would
put a list literal into this change, and the other five would wait. Once the user chose brackets for
items, the literal's syntax followed from them, and the panel recommended the list literal now and the map
literal later, which the user chose.

What the code does today, read for this design on 2026-12-07:

- **`Ty` is a `Copy` enum shared by `sema`, the IR and `codegen-cpp`** (`crates\sema\src\lib.rs`). A type
  with parts is held by an id: `Ty::User(TypeId)`, `Ty::Enum(EnumId)`. `_ =>` is forbidden on `Ty`, so each
  new variant is named at every `match`; the `ENUM` change counted about 190 places.
- **A place is a `Place`:** `Var`, `Element` or `Member` (same file). `x(0).n(1).q` is one place.
- **An "owner value" already exists** (`crates\codegen-cpp\src\owner.rs`; design D4, D6 and D9 of
  `m3-typefields`): a record that owns a `_DYNAMIC` member array. The code generator writes
  `qbr_udtN_new`, `_free`, `_zero` and `_clone` for each such type, and `owns_desc`
  (`crates\sema\src\lib.rs`) is asked at seven places in `sema\src\check` that refuse such a record
  (`builtins.rs`, `decl.rs`, `mem.rs`, `places.rs`, `proc.rs`).
- **`holds_strings`** (same file) marks a record with a `STRING` member: it has no fixed size, and `LEN` of
  it is an error.
- **The type after `AS` is a run of words.** `as_clause_with` (`crates\syntax\src\parser\decl.rs`) takes
  every `Ident` after `AS`, and `type_of_in` (`crates\sema\src\check\decl.rs`) reads the words. So
  `AS LIST OF STRING` already parses as an `AsClause` of three words, and `MAP OF STRING TO LONG` stops at
  `TO`, which is no `Ident`.
- **A dotted name is one token.** `names.Add` is one `Ident`. `dotted_any` (`check\places.rs`) reads it as a
  member access when the part before the first dot is a visible record variable. `names.Add "Ann"` parses
  as a call of a SUB named `names.Add` (`parser\call.rs`), and `n = names.Count` as a `NameRef`.
- **After `)` the lexer gives a `Dot`,** and `fields` (`parser\expr.rs`) wraps the operand in a `FieldExpr`
  for each `. name [(args)]`. Nothing takes a second `(args)` after `)`.
- **A statement that starts with `name(`** goes to `assign_stmt` (`parser\assign.rs`), which expects `=`
  after the target.
- **`FOR EACH`** is a `ForBlock` with a `ForEachHeader` (`parser\blocks.rs`, `for_each_block`), which takes
  one name after `IN`. `sema` (`check\blocks.rs`, `for_each_block`, `for_each_header`) turns it into a `FOR`
  over a hidden `LONG` named `0EACH<n>`.
- **A FUNCTION's `AS` clause** is parsed only with `ENUM` on (`parser\proc.rs`, `proc_header`, by
  `p.enum_word()`), and `sema` refuses every type but an enum there. `ProcKind::Function(Ty)` holds the
  result's type, and `Storage::Result` its variable.
- **Three helper headers of our own** are pasted into the generated C++ with `include_str!`:
  `enum_rt.h`, `call_trace_rt.h` and `trace_rt.h` (`crates\codegen-cpp\src`). `enum_rt.h` raises an error by
  calling libqb's `error(5)` and returning a value, so the statement runs on.
- **A feature that reserves no word** is already possible: `FEATURES` in `crates\base\src\extensions.rs`
  has a flag for "adds words", and `Extensions::apply` gives the unknown-name error for `_NAME` of a
  feature without it.

## Goals / Non-Goals

**Goals:**

- A file with `COLLECTIONS` off compiles to the same C++ as before, byte for byte. No existing snapshot
  changes.
- A program that uses no list and no map gets no helper header and no new function in its C++.
- One implementation of a list and one of a map at run time, for every item type.
- Every refusal of the spec has a program, and each accepted form has a twin that fails with the switch
  off.

**Non-Goals:**

- Speed beyond the plain cost of each operation. A copy copies; sharing until a change comes later.
- Any change to arrays, to `$UNSTABLE:TYPEFIELDS` or to libqb's files.
- Generic types, methods on a `TYPE`, and a literal form.

## Decisions

### D1. The feature: `crates\base\src\extensions.rs`

A row `Feature::Collections`, named `COLLECTIONS`, that adds no words, in `FEATURES`, and in the group
`QB64RUST` beside `Feature::Enum` and `Feature::Modules`. `Extensions` holds two bits a feature, so a third
fits. `--list-extensions` prints no underscore spelling for it (`crates\driver\src\main.rs` already reads
the flag).

### D2. The type clause, and why no word is reserved

- `parser\decl.rs`, `as_clause_with`: with the feature on, after `AS`, the word `LIST` or `MAP` followed by
  the word `OF` starts a type clause of its own, a new node `CollType` inside the `AsClause`:
  `LIST OF <type>` or `MAP OF <type> TO <type>`, where `<type>` is again a `CollType` or a run of type
  words. `TO` is taken here as part of the clause. `* n` after an item type is parsed and left to `sema` to
  refuse.
- The leading form `DIM AS LIST OF STRING a, b` is refused by the parser with the form to write. *Why:*
  in the leading form the type's words end where the names start, and a type of several words has no such
  end.
- `ast.rs`: `AsClause::coll_type()`, with `item()`, `key()` and the words.
- `sema`, `type_of_in`: a `CollType` gives `Ty::List` or `Ty::Map` (D3). With the feature off the clause is
  the plain run of words it is today, and `type_of_in` gives the error of "Collections where the feature is
  off" when the words start with `LIST OF` or `MAP OF` and no `TYPE` has that name.
- **No reserved word.** `LIST OF` after `AS` can stand in no QB64pe program, since a type name is followed
  by `,`, `*` or the end of the statement. So the parser needs no reserved word to tell the forms apart,
  and a file keeps its variables named `map` and `of`. A `TYPE Map` still works: `AS Map` with no `OF`
  after it is the user's type. `LIST` is a word QB64pe reserves: `list = 3` and `TYPE List` are "Name
  already in use" (*measured* 2026-12-07, `verification\v85_c1`, `v85_c2`). With the feature on it is a name
  (user, 2026-12-07): QB64pe uses the word only in `KEY LIST`, which still works, and in a stub of QBasic's
  `LIST` command that it does not implement. `is_keyword_in` in `crates\syntax\src\parser\keywords.rs` is
  the one place that decides. *Alternative:* reserve `LIST`, `MAP` and `OF` with an underscore spelling, as
  `ENUM` does. It breaks a file that has `DIM map(40, 40)` when the group is turned on for its project, for
  no gain in parsing. `EACH` and `IN` are not reserved for the same reason (D4 of `extensions-switch-enum`).
- **What QB64pe does with each form**, recorded 2026-12-07 (`verification\v85_a1`–`a6`): each is rejected
  at its own line. `$EXTENSIONS:COLLECTIONS` on line 1 is "Syntax error" there, as `$EXTENSIONS:MODULES` is
  (`v84_a1`). `DIM a AS LIST OF STRING` and `DIM m AS MAP OF STRING TO LONG` are "Unknown type" (`a2`, `a3`).
  `a.Add 1` with no `a` declared is "Syntax error", not a call of a missing SUB (`a4`). `FOR EACH n IN a`
  is "Expected FOR name = start TO end" (`a5`), as over an enum's name (`v81_a3`). `FUNCTION Twice (n AS
  LONG) AS LONG` is "Expected )" at the header's line (`a6`). So with the feature off, QB64Rust's error at
  the same line agrees with QB64pe, and `a1` becomes a program judged by a reviewed output once the feature
  exists (task 2.1).

### D3. Two types: `Ty::List(ListId)` and `Ty::Map(MapId)`

- `crates\sema\src\lib.rs`: `ListId`, `MapId`; `Program::lists: Vec<Ty>` (the item type of each) and
  `Program::maps: Vec<(Ty, Ty)>` (key and value). The checker interns them: the same item type gives the
  same id, so two types are equal when their ids are. `Ty` stays `Copy`.
- `Ty::storage`, `size_of` and the layout functions: a list or a map takes one pointer in a variable, a
  record or an array element (D12).
- **Every `match` over `Ty` gets two arms.** Most are the answer "not a number, not a string", which is
  where the refusals of "What a list or a map is refused for" come from, as for a record. Each gets a
  message of its own that names the type; `type_name` (`crates\codegen-cpp\src\debug.rs`) and the checker's
  own type printer write `LIST OF STRING`.
- **Unlike an enum, the IR holds these types.** `crates\ir\src\lower.rs` copies them, and
  `crates\ir\src\validate.rs` checks them: an item place's base is a list or a map, an operation's
  arguments have the item's type.
- **A new predicate `owns_heap(types, lists, maps, ty)`** beside `owns_desc`: a list, a map, or a record
  with a member that is one, at any depth. The seven places that ask `owns_desc` to refuse a record ask
  this too, and so does each place that takes a record's bytes (`GET`, `PUT`, `LEN`, `_MEM`, `VARPTR`,
  `COMMON`, `FIELD`). The task lists the places it changes from the spec's list, not from the code.

*Alternative:* one variant `Ty::Coll(CollId)` over an enum of the two. It saves an arm at each `match` and
hides which of the two a place handles; two variants make the compiler ask at every place.

### D4. Where a list or a map may stand

`type_of_in` gets the place it is called for (`AsPlace`), so it accepts a collection type in `DIM`, `DIM
SHARED`, `STATIC`, `SHARED`, a parameter, a `TYPE` member, an array's element type and a FUNCTION's result,
and refuses it in `COMMON`, `CONST`, `DEFtype`-like forms and `DECLARE LIBRARY`. Item and key types are
checked there: no `_BIT`, no `STRING * n`, and for a key a string, an integer type or an enum.

**A record or an array with one is an owner.** `Member::ty` may be `Ty::List` or `Ty::Map`. Such a record
is handled as an owner value is today: the functions `qbr_udtN_new`, `_free`, `_zero` and `_clone` of
`owner.rs` get a line for each such member (make empty, free, clear, deep copy). An array whose elements
are lists, or records with lists, uses what an array of owner records uses for `DIM`, `REDIM`, `REDIM
_PRESERVE`, `ERASE` and whole-array assignment (`crates\codegen-cpp\src\arrays.rs`, `owner.rs`). *Why
arrays are allowed:* an array of a `TYPE` that has a list member must work anyway, and a plain array of
lists is the same code with one member.

**The name** (user, 2026-12-07). A list or map variable is a scalar for QB64's rule of names: it is
refused a suffix, and refused beside a scalar of the same name in the same scope, by the check that
refuses two scalars today (`check\decl.rs`). An array or a FUNCTION of the same name may stand beside it,
as beside any scalar. `names[0]` is the list's item and `names(0)` the array's element, so nothing has to
choose.

### D5. Items: square brackets and a new `Place::Item`

- **The tokens.** `crates\syntax\src\lexer.rs` reads `[` and `]` as `Unknown` today (the fallback at
  `(Unknown, 1)`). Two new kinds, `LBracket` and `RBracket`, in `kind.rs`. The lexer gives them in every
  file, since a token cannot know the file's extensions; the parser refuses them with the feature off,
  with the error that names `$EXTENSIONS:COLLECTIONS`. No QB64pe program holds a bracket outside a string
  or a comment, so no program that compiles today changes. The lexer's dot rule ("a `Dot` only after `)`
  or a member name") also gives a `Dot` after `]`, so `people[0].age` is an item and a member.
  *Measured* 2026-12-07: `qb64pe.exe` rejects `PRINT a[0]` on an array (`verification\v85_a7`) and
  `a = [1, 2]` (`v85_a8`) at their own line with "Unexpected character on line". So the error with the
  feature off stands at the same line.
- **The syntax.** A postfix `[expr]` after any operand: a name, a call, a field, or another item. A new
  node `ItemExpr` in `parser\expr.rs`, taken in the loop of `fields` beside `. name`, so the two mix in
  any order: `grid[0][1]`, `rows(1)[0]`, `t.members[0]`, `people[2].name`, `index["a"].Add`. In a
  statement, `assign_stmt` (`parser\assign.rs`) takes a target that starts `name[` as it takes `name(`.
- `crates\sema\src\lib.rs`: `Place::Item { base: Box<Place>, key: Box<Expr> }`. `base` is a place of type
  `Ty::List` or `Ty::Map`. For a list the key is converted to `_INTEGER64` as an array's index is; for a
  map it is converted to the key type. `may_raise` is true, `root` is the base's, `indexes` adds the key.
- **Reading it.** `check\places.rs`: an `ItemExpr` checks its operand as a place (a variable, an element,
  a member, an item); a place of another type is the error "only a list or a map takes square brackets".
  A dotted name before the bracket (`t.members[0]`) is read by `dotted_any`, which reaches the member as
  today. An operand that is no place (a FUNCTION call, a literal) is the error of "An operation is used on
  a place".
- **A place through an item** (`people[0].age`, `grid[0].Add 5`) is the base place with `Member` or the
  operation on top, so the store goes into the list's own item.

*Alternative, Claude's first version:* parentheses, `names(0)`, as an array element is written. It needed
no new token, but made `names(0)` mean an array element, a FUNCTION call or an item, so a list could not
share its name with either. The user chose brackets on 2026-12-07.

### D6. Operations: one table, read by `sema`, the formatter and the editor

- A table in `crates\builtins\src\lib.rs`, `COLLECTION_OPS`: for each operation its name as written, whether
  it belongs to a list, a map or both, whether it is a statement or gives a value, its parameters (index,
  item, key, array) and its one-line description. `sema` resolves from it, the formatter spells from it
  (D13), and the language server completes and hovers from it. The reference page is written from it by
  hand and checked by `reference.py --check`'s sources.
- **Resolving.** A new `crates\sema\src\check\collections.rs`. Where `dotted_any` finds that the part
  before a dot is a visible variable of a record type, it walks the members; the walk now stops when it
  reaches a place of list or map type with one name left, and that name is looked up in the table. The
  same walk serves the three syntactic forms:
  - a call statement of a dotted name (`names.Add "Ann"`, `t.members.Clear`), in the place where
    `check\proc.rs` resolves a SUB call, before a SUB of that name is looked up;
  - a `NameRef` or `CallExpr` of a dotted name (`names.Count`, `ages.Has(k)`), before `proc_in_expr`;
  - a `FieldExpr` after `)` or `]` (`grid[0].Count`, `rows(1).Count`).
- **A statement that starts with an item or an element.** `assign_stmt` (`parser\assign.rs`): when the
  target is parsed and no `=` follows, and the target ends in a `FieldExpr`, the statement becomes a new
  node `OpStmt` with the arguments that follow (`grid[0].Add 5`, `rows(1).Add 5`). With the feature off
  the error is the one of today, "expected `=`".
- **In the program:** `StmtKind::CollOp { place, op, args }` and `ExprKind::CollOp { place, op, args }`, with
  `op` an enum `CollOp` of the table's rows. `Keys` and `Values` give a value of type `Ty::List`.
- **Arguments** are converted as an assignment to a variable of the item's or key's type converts them, by
  the function that checks a store (`check\ops.rs`), so a refused assignment is a refused argument.
- **`Find`, `Has` and `Sort`** are refused by the item's type in `collections.rs`: a record, a list or a
  map has no `=` and no `<`.

*Alternative:* each operation a built-in of the built-in table, with the place as its first argument. The
table's entries are looked up by a bare name, so each would reserve a name, which the user's answer 4 rules
out.

### D7. Errors at run time

Every failing index, key and operation calls libqb's `error(9)`, or `error(7)` when memory runs out, from
the helper header (D12) and returns: a read gives a zero value of the item's type, and a change does nothing.
This is the model `enum_rt.h` follows, measured in `verification\v81_b1`–`b4`.

**Each failed read makes a new zero item, and none is freed** (the pragmatic engineer's recommendation,
which the user accepted, 2026-12-07). One expression may
fail twice (`l[5] + l[6]` under `RESUME NEXT`) and still hold the first zero string, so the helper cannot
reuse or free it there. A program that keeps reading past the end under `RESUME NEXT` therefore grows its
memory by one item for each failed read. Freeing them at the end of each statement needs the statement's
cleanup in the code generator. *Decided in task 4.5 (Claude's choice, 2026-12-07):* they stay unfreed. Only a
failed read under `ON ERROR` makes one, a program that ends its error handler with `RESUME NEXT` in a loop is
rare, and the cleanup would add code to every statement that reads an item. `verification\v85_e7_memory`
counts them: one per failed read, and nothing else left behind.

**Out of memory and the count limit** raise error 7 in `Add`, `Insert` and a map's store of a new key: the
helper reserves the room first and changes nothing when it cannot (`qbr_room` in `collections_rt.h`). Neither
is tested: reaching either needs gigabytes, which a run on the host must not take, and a hook that makes an
allocation fail would be test code in every program's helper. A copy that runs out of memory still ends the
program, as C++ ends it.

**The array twins, measured 2026-12-07** (`verification\v85_b1`–`b3`; QB64Rust already gives the same):
under `RESUME NEXT` an array's subscript out of range is error 9 at the line, and the statements after a
colon run. Two points differ from the built-in model above, and the list follows each as said:

- **A failed read gives the array's first element** (`b1`: `a(2) + 1` is 6 where `a(0)` is 5), not 0. A
  list may be empty and has no first item to give, so a failed read of a list or a map gives the zero
  value, as the built-in model does (Claude's choice, 2026-12-07). The spec's scenario "RESUME NEXT after a
  missing key" holds this.
- **A failed subscript skips the rest of the statement's work.** In `a(2) = Side&(7)` the FUNCTION is not
  called (`b2`), and in `Bump a(2)` and `Bump (a(3))` the SUB is not called (`b3`). The list follows it: the
  index or key of a store's target and of an argument is checked before the value is computed and before
  the procedure is called. The spec's scenarios "A store's value after a missing index" and "An item that
  is not there as an argument" hold this. A map's store adds a missing key, so only a list's store and a
  read of an item for an argument can fail there.

*Why error 9 for a key:* the study's sentence compares a missing key to a subscript out of range, and QB64
has no error for "no such key". A new error number would need a message in libqb, which this change does
not edit.

### D8. Passing

- **A whole list or map** is passed as a string variable is: the parameter is the caller's pointer.
  `check\proc.rs`, where an argument is matched to a parameter, asks for the same `ListId` or `MapId`. An
  argument that is no variable (a FUNCTION's result, `ages.Keys`, a place in parentheses) is an
  `Arg::Temp`, as a string expression is.
- **An item** is passed through a temporary of the call site: copy the item in, pass the temporary, and
  after the call store it back through the same `Place::Item`, which checks the index or key again. The
  checker already makes such temporaries for an argument whose type needs converting; the task names that
  mechanism (`Arg` in `crates\sema\src\lib.rs`) and adds the copy back.

  *Why not a reference:* the SUB may `Add` to the list it also sees as a shared variable, and the
  container then moves its items. A pointer into it would dangle with no error. *Why not a plain copy:*
  `Older people[0]` would then change nothing, silently, which is the mistake by-reference BASIC never
  makes. *Cost:* two copies of the item a call.

### D9. `FOR EACH`

- `parser\blocks.rs`, `for_each_block`: after `IN`, an expression, where it takes a name today. An enum's
  name is still a `NameRef`.
- `check\blocks.rs`, `for_each_header`: when the expression is no enum's name, it is checked as a value. A
  list gives a loop over its items; a map gives a loop over `Keys`. The checker makes a hidden variable of
  the list's type, named as the hidden counter is (`0EACH<n>`), and the loop becomes:
  `hidden = <expression>`, then the existing hidden `FOR` from 0 to `hidden.Count - 1`, whose first
  statement stores `hidden[counter]` into the variable. After the loop the hidden list is cleared. A list
  literal after `IN` takes the list type of the loop variable's type (D16).
- **The copy is the snapshot.** The expression is read once, so a FUNCTION after `IN` is called once, and
  what the body does to the list cannot change the loop. *Alternative:* loop over the live list by
  position. Then a `Remove` in the body skips an item, and the rule to explain grows. *Cost:* one copy of
  the list a loop; D12's note on sharing would remove it.
- The value after the loop follows the enum's `FOR EACH`: the last item, or unchanged when the list was
  empty or the loop was left.

### D10. A FUNCTION's result written with `AS`

- `parser\proc.rs`, `proc_header`: the branch that takes `AS` with `ENUM` on also takes it with
  `COLLECTIONS` on.
- `check\proc.rs`, where the header is read: with `COLLECTIONS` on in the header's file, the clause's type
  is the result's type, whatever it is, and a suffix on the name is the error of the spec. With only `ENUM`
  on, the rule of today stands (an enum, or "not supported yet").
- **A result that is a record, a list or a map** is new in the code generator. `crates\codegen-cpp\src\
  procs.rs`: such a FUNCTION returns a pointer, and the result's variable is a local of its type.
  - A list or a map: the FUNCTION returns its local list or map, which it does not free when it is left.
    The caller takes it into a temporary of the call site (`qbr_list_own`, `qbr_map_own` in
    `collections_rt.h`), which frees the one it held before. A procedure frees its temporaries when it is
    left; the main module's are static and keep their last value until their next use, as a literal's do.
  - A record: the FUNCTION returns a new block of the type's size, a deep copy of its local, which it then
    frees as any local. The caller (`store_result` in `stmt.rs`) frees the strings and lists of the place
    it stores into, moves the block's bytes there and frees the block.

  *As built, instead of a hidden first parameter* (this design's first text, 2026-12-07): the return value
  needs no change of the call's argument list in the code generator, and a result is used only whole, in
  an assignment, as an argument or after `IN`, where the caller takes it at once. A record result is no
  argument: a `TYPE` parameter takes only a place, and a record has no copy for a call as a list has
  (`coll_result_errors`, `Move Origin`).
- **Inside the FUNCTION** its name is the result's variable, so `Pair.Add a` and `Origin.x = 3` go through
  the rules of D5 and D6 with no change: the name is a visible variable of that type.
- A FUNCTION with a record result called with no parentheses and followed by a dot (`Origin.x` outside the
  FUNCTION) is the error of "An operation is used on a place". So is `Pair.Count` for a list result:
  without this, either would be a new plain variable of the dotted name (`result_head` in `check\decl.rs`).

*Why any type:* one rule to teach. The alternative, `AS` only for the three kinds a suffix cannot write,
leaves `FUNCTION Twice (n AS LONG) AS LONG` an error in a file where `AS LIST OF LONG` works.

### D11. The refusals

Each refusal of "What a list or a map is refused for", "An item is not every statement's target" and "An
operation is used on a place" is one message form, given in `collections.rs` or at the `Ty` arm that
refuses it. `SWAP` of two lists swaps their contents, not their pointers, since a list parameter's pointer is
the caller's passed by value (`check\io.rs` and the code generator's `SWAP`).
An item as a store target is recognized by `Place::has_item()`, a new method beside `has_element`, at each
statement that stores into a place other than an assignment.

### D12. At run time: one type-erased list and one map, in `collections_rt.h`

- **A new header** `crates\codegen-cpp\src\collections_rt.h`, pasted into the generated C++ as `enum_rt.h`
  is, only when the program's types include a list or a map. No file of `libqb\` is edited.
- **An item kind** is a small struct the code generator writes once per item type into `global.txt`: the
  item's size, and four functions, "make", "free", "copy" and "compare" (null where the type has none).
  For a number the functions are plain byte copies. For a `STRING` they are libqb's `qbs_new`, `qbs_free`
  and `qbs_set`, and the comparison libqb's string comparison. For a record they are the owner functions
  of `owner.rs`, which every record used as an item gets. For a list or a map they are the helper's own.
- **A list** is `qbr_list`: a pointer to its item kind and a `std::vector<char>` of the items' bytes. A
  **map** is `qbr_map`: the kinds of its key and value, a `std::vector` of entries in insertion order, and
  a `std::unordered_map` from the key (a 64-bit integer, or the string's bytes) to the entry's position. A
  removed entry is marked, and the vector is packed when half of it is marked, so `Remove` does not cost
  the length of the map each time.
- **A variable** holds a pointer to its `qbr_list` or `qbr_map`. It is made where a string variable is made
  and freed where one is freed: `declare` and the allocation code of `crates\codegen-cpp\src\decl.rs`, and
  the frees that `crates\codegen-cpp\src\procs.rs` writes at a procedure's end. *Why a pointer, and not the
  C++ object itself:* the generated code jumps with `goto` across declarations, which C++ forbids over an
  object with a constructor.
- **The functions** take the list and plain arguments: `qbr_list_at` (the address of an item after the
  index check, or of the zero value after `error(9)`), `_add`, `_insert`, `_remove`, `_clear`, `_count`,
  `_find`, `_sort` (`std::stable_sort` over the kind's comparison), `_reverse`, `_copy`, `_from_array`,
  `_to_array`; `qbr_map_at`, `_put`, `_has`, `_remove`, `_clear`, `_count`, `_keys`, `_values`, `_copy`.
- **In the code generator:** a new `crates\codegen-cpp\src\collections.rs` writes the kinds and the calls.
  `place.rs` gets `Place::Item` as `*(T*)qbr_list_at(...)`. A store into a map's key is `qbr_map_put`.
- **Sharing later.** A copy is a full copy now. Because the variable holds a pointer, a count of holders
  can be added to `qbr_list` later with no change to the generated code's shape.
- **The wasm target** compiles the same C++. That Emscripten's standard library has `std::vector` and
  `std::unordered_map` was not checked for this design; task 6.3 builds one program there to show it.

*Alternative:* a C++ template per item type (`qbr_list<int32>`). The generated C++ would then hold a copy
of the list code for each type a program uses, and the string and record cases would still need the four
functions.

### D13. The formatter and the editor

- `crates\format\src\lay.rs`: `LIST`, `MAP`, `OF` and `TO` are written as keywords only for tokens of a
  `CollType`. An operation's name is written from `COLLECTION_OPS` where `sema`'s symbols mark the token's
  last part as an operation.
- `crates\sema\src\symbols.rs`: a use `names.Add` gives a reference for the variable `names`, trimmed to
  the part before the dot, and a new `SymbolKind::CollOp(CollOp)` for the part after it. Every `match` over
  `SymbolKind` gets the arm: `crates\driver\src\hover.rs`, `cpp_errors.rs`, `library.rs` and
  `crates\format\src\fmt.rs`.
- `crates\lsp\src\completion.rs`: after a dot, the type of the place before it comes from the checker's
  index (`index.rs`), which gets each list and map variable and member with its type. `rename.rs` refuses a
  `CollOp`. `crates\driver\src\hover.rs` writes the type and an operation's form.
- `crates\dap`: the symbol file (`crates\codegen-cpp\src\debug.rs`, `type_name` and the layouts) names a
  list or map variable with its type and marks it as a collection. `crates\dap\src\vars.rs`, `shown`, reads
  the pointer and the count from `qbr_list`'s memory; the offsets of the count are written into the symbol
  file by the code generator, as the offsets of `qbs` are.
  *As built (task 6.3):* the symbol file needs no mark; the adapter knows a list or map by its type
  (`LIST OF `, `MAP OF `). The count is a field of our own, `int64 count`, first in `qbr_list` and `qbr_map`,
  kept by the helper's functions and read by `Count`. Reading `std::vector` from memory was dropped: libc++
  lays a vector out by an ABI setting (`_LIBCPP_ABI_VECTOR_LAYOUT_SIZE_BASED`, `__vector/layout.h` of the
  toolchain). The symbol file gives the field's offset as `layouts.collection.count`. A variable's own address
  is its slot, as a member's is, so a null pointer shows `0 items`.
- `vscode\syntaxes\qb64rust.tmLanguage.json`: the patterns of spec `editor/language-support`.

### D14. The other builds

- **The value trace** (`crates\codegen-cpp\src\trace.rs`) writes a store into a list item as it writes a
  store into an array element, and an operation that changes a list as one line with the operation's name
  and the new count. The task reads how a whole-array assignment is traced today and follows it.
  *As built (task 6.3):* the items of a list or map are one entry, `NAMES[]`, when they are numbers or
  strings. The count is an entry of its own, `NAMES.COUNT` of type `LONG`, recorded after an operation, a
  copy of the whole list, a call the list is passed to, and a copy of a record that holds one. The
  operation's name stays in its `untraced` line (`ADD NAMES`), as a whole-array assignment's does. A store
  into a place inside an item, and an item passed by reference, are an `untraced` line `item`. The hidden
  list and counter of `FOR EACH` (named `0EACH…`) get no entry.
- **Coverage, the call trace and the lints** need nothing: an operation is one statement or one expression.
  The lint `unused-variable` counts an operation as a use.
- **The build cache** hashes the generated C++, which holds the header's text.

### D15. Tests without a QB64pe recording

As D12 of `modules` and of `extensions-switch-enum`:

- **The family `v85`** (the next free number on 2026-12-07; the task checks). `qb64pe.exe` records each
  program once, as rejected. Our reviewed outputs go to `tests\verification\diverged\`, each against the
  spec scenario it shows, with its `divergences\` file and its line on `pass.list`. Each program has its
  own `$EXTENSIONS:COLLECTIONS` line, since the suites build with `--no-settings`.
- **Twins in plain QB64** (`studies\62` §6). A list of numbers or strings has a twin that does the same
  with a dynamic array and `REDIM _PRESERVE`. A FUNCTION that returns a list has a twin that fills an array
  parameter. The error scenarios of D7 have twins with an array's subscript out of range, which QB64pe
  records, and the list program must print the same `ERR` and `ERL` and run on the same way.
- **Every refusal has a program**, written from the spec's lists: frontend snapshots
  `tests\frontend\coll_*.bas`.
- **Off is shown too.** Each accepted form has a frontend program without its `$EXTENSIONS` line.
- **Memory.** One program fills and frees lists of strings, records and nested lists in a loop, built with
  the address sanitizer where the platform's toolchain has it (the Linux run in WSL), to show that every
  item is freed once.
- **The tools.** One program built with `--coverage`, with the value trace, with the call trace, stepped
  in a debugger test, and built for wasm.
- **The existing snapshots are the regression test** of the first goal: none may change.

### D16. The list literal

The user chose on 2026-12-07 to build the list literal now and the map literal later.

- **Syntax.** `parser\expr.rs`, `primary`: at `LBracket` with the feature on, a new node `ListLit`, a
  comma list of expressions, possibly empty, closed by `RBracket`. Its depth counts toward the expression
  depth limit, as a parenthesis does. A `:` inside it is the error that the map literal waits.
- **Its type comes from where it stands** (Claude's choice, so that a literal never guesses its item type
  from its values). `sema` checks a `ListLit` only with an expected type, passed down from the places the
  spec names: the store check of an assignment (`check\ops.rs`), an argument against its parameter
  (`check\proc.rs`), the value of `Add` and `Insert` (`collections.rs`), an item of an outer literal, and
  `for_each_header` with the loop variable's type. Each value goes through the same store conversion as
  `list.Add value`. Anywhere else, `expr_as` gives the error "a list literal needs a list to be stored in".
- **In the program:** `ExprKind::ListLit { list: ListId, items: Vec<Expr> }`. The code generator writes a
  new temporary list, one `qbr_list_add` per item, and frees it at the end of the statement as it frees a
  string temporary. `x = []` is `qbr_list_clear` on the target.
- *Alternative:* infer the item type from the values (`[1, 2]` a list of `SINGLE`, by QB64's rule for an
  unmarked number). It lets `PRINT [1, 2].Count` work, but a reader must know the default type to know
  what the list holds, and `[1, 2.5]` would need a rule for mixing types.

## Risks / Trade-offs

- [`Ty` gets two variants and `Place` one, and about 190 places match on `Ty`] → The compiler names every
  one. An arm that is wrong shows as an accepted program that should be refused, so D15 lists every refusal
  from the spec.
- [A list is copied where a reader from Python expects a shared one] → It is the user's ruling. The
  reference chapter and the guide say it in one paragraph with an example.
- [A copy of a large list is slow, and `FOR EACH` and an item argument each make one] → The cost is linear
  and is named in the reference. Sharing until a change is the known answer (D12) and changes no program.
- [Square brackets are new to BASIC, and a reader from QB64 may not know them] → The reference chapter and
  the guide say once that an item is in brackets and an element in parentheses. A file with the feature
  off gets an error that names the extension.
- [A list beside an array of the same name, `names[0]` and `names(0)`, is easy to misread] → It is QB64's
  rule for a scalar and an array already. A lint can warn about it later.
- [The helper header is C++ of our own, with the standard library's containers] → It follows `enum_rt.h`,
  which raises errors the same way. The sanitizer program of D15 checks its memory.
- [An item copied back after a call can raise error 9 at the line of the call] → Only when the SUB removed
  the item it was given. The message's line is the call, where the item was named.
- [The result clause is open to every type, so two ways now write a FUNCTION's type] → Only in a file with
  the extension on. A suffix and `AS` together are an error, so a header says it once.
- [A feature without reserved words is the first of its kind] → `Extensions` already has the flag, and the
  spec delta of `compiler/extensions` says what `_COLLECTIONS` does.

## Migration Plan

Nothing to migrate: every program without `COLLECTIONS` compiles as before. A program that wants a list
turns the extension on, or sits in a project whose settings have the group on, and declares one.

## Open Questions

- What `LBOUND` and `UBOUND` give for the array after `ToArray` of an empty list: the spec says the array
  is released as `ERASE` releases it. Task 3.4 records what QB64pe's dynamic array gives then, and the
  reference page says it. *Answered by task 3.5:* in QB64pe, `LBOUND` and `UBOUND` of a dynamic array after
  `ERASE` each raise error 9 (`verification\v85_b4_erased_bounds`). After `ToArray` of an empty list they do
  the same (`verification\v85_e1_list_array`).
- Whether the address sanitizer builds libqb in WSL without noise. If it does not, the memory program of
  D15 counts the helper's allocations and frees itself, with a counter compiled in for that test.
  *Answered by task 4.5:* the counter was taken, not the sanitizer. It runs on Windows in the usual
  verification run, with no build of its own in WSL. The helper counts the items it makes and frees and the
  lists and maps; `verification\v85_e7_memory` reads the counts through a library header,
  `verification\v85_lib\v85h.h`. It does not see a string a kind's functions leak inside an item.

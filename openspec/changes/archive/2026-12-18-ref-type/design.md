# Design

## Context

Motivation: `proposal.md`, "Why". The language design is the user's, from `studies\65` §8 (2026-12-16,
`DECISIONS.md`):

1. `REF TYPE` is built for `next`. It starts with a prototype of counted references and the collector for
   circles, and nothing is released before the collector works. The word is not `CLASS`.
2. A SUB may change a shared record with no mark at the call. `BYREF` keeps its meaning.
3. "May be none" is declared with `OR NOTHING`, and tested before use.

The details of `studies\65` §3 and §5 are Claude's, written for this change to settle. Every decision below
not marked as the user's is Claude's, made on 2026-12-17.

What the code does today, read for this design on 2026-12-17 at `c072497a`:

- **`Ty` is a `Copy` enum** shared by `sema`, the IR and `codegen-cpp` (`crates\sema\src\lib.rs`). A type
  with parts is held by an id: `User(TypeId)`, `Enum(EnumId)`, `List(ListId)`, `Map(MapId)`. `_ =>` is
  forbidden on `Ty`, so a new variant is named at every `match`.
- **A record that owns memory** (a `STRING` member, a `_DYNAMIC` member array, a list or a map) gets
  `qbr_udtN_new`, `_free`, `_zero` and `_clone` from `crates\codegen-cpp\src\owner.rs`. `owns_heap` in
  `crates\sema\src\lib.rs` asks whether a type is one, and the places that take a record's bytes refuse it.
- **Lists and maps are type-erased** (`crates\codegen-cpp\src\collections_rt.h`). An item kind, `qbr_kind`,
  holds the item's size and four functions: make, free, copy and compare. A variable holds a pointer, made
  where a string variable is made and freed where one is freed. `qbr_live_items` counts what is made and
  not freed, and a verification program reads it through a library header.
- **A `RESUME` written in a SUB leaves it through its exit** (spec `language/error-handling`, "RESUME
  leaves a SUB through its exit"), where its strings and lists are freed. A `RESUME label` in the main module's
  handler, after an error in a SUB, never leaves the SUB: its strings and lists stay. References follow them
  (`studies\65` §5: "A list's items there are the model").
- **Temporary strings** go on libqb's list of temporaries, and the generated code calls
  `qbs_cleanup(qbs_tmp_base, 0)` after a statement to free them.
- **libqb is this project's code** (`DECISIONS.md`, own-libqb). Its error messages are in
  `libqb\internal\c\libqb\src\error_handle.cpp`; error 91 has no message there today.
- **C++ unit tests of runtime code** are in `tests\libqb\`, built and run by `tools\libqb\unit_tests.py`
  (the `check` step `libqb-unit`).

## Goals / Non-Goals

**Goals:**

- A program that uses no `REF TYPE` compiles to the same C++ as before, and its pass key does not change.
- No reference ever reads or writes memory that is not a live record.
- A circle of records is freed without the program doing anything.
- The collector is shown to work, and its pause and the cost of counting are measured, before any syntax is
  built (user, 2026-12-16).

**Non-Goals:**

- Methods, constructors with code, inheritance, weak fields, `OR NOTHING` for other types (proposal, "Not
  in this change").
- More than one thread. A program has one, and event handlers run between statements (spec
  `language/events`), so the counts need no atomic operations.
- A debugger view that opens a reference. The debugger shows its type and whether it is `NOTHING`; showing
  its fields is a later change.
- Easing a move of old programs (`AGENTS.md` working rule 20).

## Decisions

### D1. The prototype comes first, and gates the rest

Step 1 writes the run-time part alone, as `crates\codegen-cpp\src\ref_rt.h`, with a C++ test program
`tests\libqb\ref_rt.cpp` that `unit_tests.py` builds and runs. The test makes records by hand, as the code
generator later will: a city and an army that refer to each other, a tree of windows through a list, a
chain of 1,000,000 records, and records in a map and in a plain record.

It measures, on the host, in a release build:

- the pause of one collection over 100,000 tracked records;
- the cost of counting: a loop of 10,000,000 stores of a reference into a field, against the same loop
  storing a `LONG`.

**The gate** (Claude's numbers, for the user to change): a pause under 10 ms for 100,000 records, and
counting under 5 times the cost of the plain store. If the prototype misses either, the change stops after
step 1 and the numbers go to the user. A young generation (D6) is the first answer to a long pause.

**Measured** on 2026-12-17, on the host (AMD Ryzen 7 7730U), with the toolchain's clang and `-fwrapv`, as a
program's own code is built. A default build has no optimization flag; `OptimizeCppProgram` adds `-O2`
(`program_makefile` in `crates\driver\src\build.rs`). Medians of 9 runs for a collection and of 5 for the stores.
The benchmark was a scratch program, not kept; `tests\libqb\ref_rt.cpp` holds the behavior.

| What | Default build | `-O2` |
|---|---|---|
| One collection over 100,000 tracked records that all live | 21.9 ms | 3.5 ms |
| One collection that frees 100,000 tracked records | 14.8 ms | 8.1 ms |
| 10,000,000 stores of a reference into a field | 69.6 ms | 29.6 ms |
| 10,000,000 stores of a `LONG` into a field, in C++ | 6.9 ms | 2.8 ms |

So the pause meets the gate at `-O2` and misses it in a default build, and a reference store costs about 10
times a bare `LONG` store in both. As a yardstick from BASIC itself, a default build of a program made by
`qb64rust` (two runs) took 34 to 47 ms for 10,000,000 iterations of `FOR` with `r.n = i`, 64 to 100 ms with
`IF i AND 1 THEN r.n = 1 ELSE r.n = 2`, and 156 to 192 ms with the same `IF` storing one of two strings into a
`STRING` member. A reference store (about 7 ns) costs less than a `STRING` store (16 to 19 ns).

**The gate as restated** (user, 2026-12-17, taking the panel's recommendation): a reference store costs no
more than a `STRING` store, which it meets; and the pause is accepted as measured, since a collection runs only
after 10,000 new tracked records and its pause grows with the records that can be in a circle. The 5 times of
the first gate compared with a bare C++ store, which no BASIC statement is. A young generation waits for a real
program that needs it (`docs\todo\someday\runtime-and-platforms.md`). Task 7.1 measures a game-shaped program.

*Why `ref_rt.h` and not a scratch file:* the prototype becomes the real header, so its tests stay as the
header's tests. It goes in `crates\codegen-cpp\src\` by `AGENTS.md` working rule 22: only generated
programs call it.

### D2. The feature and its words (user, 2026-12-17)

`Feature::RefTypes`, named `REFTYPES`, in `FEATURES` of `crates\base\src\extensions.rs`, in the group
`QB64RUST`. It adds three plain words, `REF`, `NEW` and `NOTHING`, reserved where the feature is on, so it
has the underscore spelling `_REFTYPES` (`_REF TYPE`, `_NEW`, `_NOTHING`), as `ENUM` and `MODULES` have.
The user chose this on 2026-12-17 (`DECISIONS.md`), following the row of 2026-11-18.

*Alternatives weighed:* underscore words as the spelling `next` uses, and words that count only in their
place, as C#'s contextual keywords and Python's soft keywords do. The first would make the special spelling
the normal one, where Rust's editions and FreeBASIC's dialects keep it for old code. The second would make
`REFTYPES` the one feature whose words work that way, and simple highlighters cannot tell such a keyword
from a name. Only 3 to 5 of about 6,700 test and game sources use one of the three words as a name.

### D3. One type: `Ty::Ref { id, nothing }`

- `crates\sema\src\lib.rs`: `RefId`, and `Program::refs: Vec<RefType>`, each with its name, its fields
  (`Vec<Field { name, ty }>`) and its place in the source. A field's type is any `Ty`.
- `Ty::Ref { id: RefId, nothing: bool }`. `nothing` is true for `OR NOTHING`. Two types are the same when both
  parts are. A value of `Ref { nothing: false }` may stand where `Ref { nothing: true }` is expected, never
  the other way. `Ty` stays `Copy`.
- `NOTHING` alone has a type of its own while checking, `Ty::Nothing`, accepted where any `Ref { nothing:
  true }` is. The IR never holds it: the lowering gives the null reference of the expected type.
- **Every `match` over `Ty` gets the arms.** Most are "not a number, not a string", as for a record.
- **`owns_heap` is true** for a `Ref`, and for a `TYPE`, list, map or array that holds one at any depth. The
  places that refuse such a value (`GET`, `PUT`, `LEN`, `_MEM`, `VARPTR`, `COMMON`, `FIELD`, `DECLARE
  LIBRARY`) then refuse a reference with no new code, and `PRINT`, `WRITE` and `INPUT` get the message of
  spec "What a reference is refused for".
- **Two types that must each have the other** (spec "A field that must refer to a record"): after all `REF
  TYPE` blocks are read, the checker builds the graph of fields whose type is `Ref { nothing: false }` and
  reports a circle in it at the first of its types.
- **A `REF TYPE` in a module** is exported and imported as a `TYPE` is (spec `language/modules`).

*Alternative:* two variants, `Ref(RefId)` and `RefOrNothing(RefId)`. Most code treats them alike, so one
variant with a flag saves an arm at each `match` while the checker still sees the flag.

### D4. The syntax

- **The block.** `REF TYPE name` is a `TypeBlock`, as a plain `TYPE` is, whose header holds the word `REF`
  in a `RefMarker` node (`crates\syntax\src\kind.rs`); `TypeHeader::is_ref` reads it. So the fields are read
  by the code that reads a `TYPE`'s members (`type_block` in `crates\syntax\src\parser\blocks.rs`), and every
  tool that walks a `TYPE` walks this block too. A node of its own was the first plan; it would have doubled
  that code for one word.
- **`OR NOTHING`** after a type, in every `AS` clause, where the feature is on. `OR` is a word of the type
  there, as `LONG` is, and `sema` reads the words. The lexer reads `OR` as an `Ident`, so the parser needs
  only to let `NOTHING` stand right after it (`bump_type_word` in `parser\decl.rs`, called for a `DIM` and for
  a `TYPE` member).
- **`NEW name [( field = expr, … )]`** is a `NewExpr` in `parser\expr.rs`. Each argument is a `NamedArg`: a
  name, `=`, an expression.
- **`NOTHING`** is a `NothingExpr`.

With the feature off nothing new is read, so the old errors come out unchanged.

### D5. Places and the dot

- **A field through a reference** is a new place, `Place::Field { record: Box<Expr>, field: FieldId }`, where
  `record` is any expression of a `Ref` type: a variable, an element, a member, an item, another field, or a
  FUNCTION's result. `c.army.supply` is `Field(Field(Var c, army), supply)`.
- **Dotted names.** `c.army.supply` is one `Ident` token. `dotted_any` (`crates\sema\src\check\places.rs`)
  already reads a dotted name as a member access when the part before the first dot is a visible record
  variable; it learns that a `Ref` variable starts one too, and that each part after a `Ref` is a field.
- **A value that may be `NOTHING` where a record must be** (`c = w`) is `ExprKind::Record`, around the value. The
  pass of D9 asks for its test, and the run-time check raises 91 when it is `NOTHING` after all.
- **The run-time check.** Every read or store through `Place::Field` checks its record (D8). In the IR it is
  part of the place, as an array's bounds check is, so the code generator writes it once per place.

### D6. Memory: counted references and a collector for circles

**The record.** `ref_rt.h` gives each record a header before its fields:

```cpp
struct qbr_ref {
    int64 count;              // places that refer to it
    qbr_rkind *kind;          // its type's size and functions
    qbr_ref *prev, *next;     // the list of tracked records (D6, "Which records are tracked")
    int64 gc_refs;            // used only during a collection
};
```

A reference is a `qbr_ref *`; `NOTHING` is the null pointer. A record type's kind, `qbr_rkind`, is written
by the code generator once per `REF TYPE`: its size, whether it is tracked, and two functions, `visit`
(call a function on each reference the record holds, through its plain records, lists and maps) and `drop`
(release what the record holds: strings, lists, maps, references).

**Counting.** Storing a reference into a place adds 1 to the new record's count, then takes 1 from the old
one's: in that order, so `a = a` is safe. A record whose count reaches 0 is freed.

**Freeing without recursion.** Freeing a record takes 1 from the count of each record it refers to, which
may free those too. `ref_rt.h` puts records to free on a list and frees them in a loop, so a chain of
1,000,000 records does not use 1,000,000 stack frames (spec "The life of a record").

**Which records are tracked.** The compiler knows which types can form a circle: a type is tracked when its
fields, through plain records, lists and maps, can lead back to itself. A record of a tracked type is on a
list in `ref_rt.h`, `qbr_tracked`; one of any other type is freed by counting alone and never searched.

**The collector** is the one Python's documentation describes (`docs.python.org/3/library/gc.html`, and
`InternalDocs/garbage_collector.md` in CPython's repository; `studies\65` §5):

1. For each tracked record, set `gc_refs` to its count.
2. For each tracked record, `visit` the references it holds, and take 1 from the `gc_refs` of each tracked
   record it reaches. A record left with `gc_refs` above 0 is referred to from outside the tracked records:
   a variable, an array, a temporary, or a record that is not tracked.
3. Mark every record reachable from those, by `visit`, with a list as the stack.
4. What is not marked is garbage. Each is flagged as dying, then each is `drop`ped, and the decrements on
   dying records are ignored. Then their memory is freed.

It needs no list of the program's variables, so the code generator writes no root tables, and the wasm
build needs nothing of its own.

**When it runs.** In `NEW` of a tracked type, when the tracked records made since the last collection
exceed the larger of 10,000 and the number that lived after the last collection. So the work of all
collections is at most a fixed multiple of the records made. Running it inside `NEW` is safe because every
reference the running statement holds is counted (D7), so it is "from outside" in step 2.

*If D1 measures too long a pause*: a young generation, as Python's, which collects new records more often
than old ones. Not built unless D1 asks for it.

**The library header for tests.** `qbr_live_refs` counts records made and not freed, and
`qbr_collect()` runs a collection. A verification program reads and calls them through a library header,
as it reads `qbr_live_items` (spec "Circles of records are freed").

*Alternatives:* `studies\65` §5 and §6.4. A tracing collector alone needs every reference in variables and
half-finished expressions, also in the WebAssembly build. Counting with `WEAK` fields leaks when the
programmer forgets. Handles let a program use a record that is gone. The Boehm collector is one more
library on every platform.

### D7. Temporaries and counted values in a statement

- **A value a statement makes** (`NEW`, a FUNCTION's result) has a count of 1, held by a list of
  temporaries in `ref_rt.h`, as libqb holds temporary strings. The generated code releases them where it
  calls `qbs_cleanup` after a statement. Storing it into a place adds 1 as any store does; the release then
  leaves the place's 1.
- **Each procedure call** counts the references it passes: the parameter holds 1 for the call, released at
  the procedure's exit, where its strings are freed. So a SUB that sets `c.army = NOTHING` cannot free the
  army that its caller passed it as `a`.
- **A field read in an expression is not counted** (`PRINT c.owner.cash`). Between two calls nothing can
  free it, since nothing but a call or `NEW` changes counts.
- **A procedure left through an error** releases its temporaries and parameters at its exit, as its
  strings are freed (spec `language/error-handling`, "RESUME leaves a SUB through its exit"). Temporaries of
  the main module left behind by an error handler are released at the next statement's cleanup, as libqb's
  temporary strings are.

### D8. The check at run time, and error 91

- `qbr_ref_at(r)` gives `r` when it is not null. When it is, it calls libqb's `error(91)` and gives the
  kind's scratch record: a record of zero fields, made anew for each failed use, so a read gives zeros and a
  store is lost. Scratch records are never freed, as the zero items of a failed list read are not
  (`lists-and-maps` design D7).
- **One statement raises one error**: libqb keeps the first until it is serviced, and `PRINT` skips what is left of
  its line. So `PRINT cities[99].name` raises 9 only. A second line that uses the value raises 91.
- **Error 91, "Object variable not set"**: the number and message of Visual Basic for Applications
  (Microsoft Learn, "Object variable not set (Error 91)",
  `learn.microsoft.com/office/vba/language/reference/user-interface-help/object-variable-not-set-error-91`).
  The message goes into `error_handle.cpp`, so `ERROR 91` in any program shows it
  (`DIVERGENCES-QB64PE.md` D-106). *Why a number of Visual Basic's:* QB64 has no error for it, and 91 is free in
  libqb. *Alternative:* error 5, "Illegal function call", which says nothing of the cause.
- **A failed read of a reference** under `RESUME NEXT` (`cities[99]`) gives the null reference, also for a
  type without `OR NOTHING`. A later use raises 91 through the same check.
- **A FUNCTION whose result is `Ref { nothing: false }`** has its result start as null. At its return the
  caller checks it with `qbr_ref_at`, so a FUNCTION that ends without `RETURN` raises 91 at the call.
- **The message of an uncaught 91** names the place where the program stopped, as every libqb error names
  its line. Naming the field (`c.army`) as `studies\65` §3.3 suggests needs the place's text in the generated
  code; it is left out of this change, since the line and the IF the compiler asked for already point at it.

### D9. The test before a dot (sema)

A new pass, `crates\sema\src\check\tested.rs`, run over each body of a program that has no other error:

- It keeps a set of paths known not to be `NOTHING`: a variable, or a variable and its fields (`c.army`).
- `IF p <> NOTHING THEN` adds `p` in the `THEN` part; `IF p = NOTHING` adds it in the `ELSE` part; and an
  `IF p = NOTHING THEN` whose part always leaves adds it after the `END IF` (or the line). Where parts meet,
  after an `IF`, a `SELECT` or a loop, the set is what every part that gets there has.
- The test of a loop adds `p` in its body (`DO WHILE p <> NOTHING`, `DO UNTIL p = NOTHING`) and after it
  (`LOOP UNTIL p <> NOTHING`).
- `_ANDALSO` and `_ORELSE`: the right side sees what the left side shows.
- An assignment to `p`, or to any prefix of it, removes `p` and every path that starts with it, and adds `p` when
  the value surely refers to a record. A place passed by reference is removed.
- A loop is walked twice: the first walk finds what it assigns to, and the second starts without those.
- A use through `Ref { nothing: true }` whose path is not in the set is the error of spec "A dot on a value
  that may be NOTHING needs a test", with the `IF` to write. A use under `AND` or `OR` of such a test gets the
  message that names `_ANDALSO`.

It is flow-sensitive only within a procedure and over structured blocks. Every label clears the set, since a
jump may come there, and so does a `GOSUB`. Calls do not clear it (`studies\65` §3.3): the check of D8 covers them.

### D10. Lists, maps, plain records and arrays

- **An item kind for a reference**: make leaves the null pointer, free takes 1 from the count, copy adds 1,
  and compare is the pointers' equality, so `Find` and `Has` work and `Sort` stays refused (spec
  `language/collections`). A map's key is never a reference. `qbr_kind` stays as it is, so that the C++ of a
  program without references does not change: the code generator writes a `visit` function for each list, map and
  `TYPE` that a tracked record is made of, beside the record kinds (`ref_kinds` in `refs.rs`).
- **A list or map that a statement holds** (a FUNCTION's result, a copy for a call) lasts in the main module until
  the statement runs again. One of references is freed as the statement ends, so that it keeps no record alive.
- **A plain `TYPE` with a reference member** is an owner type: `owner.rs` gives its `_clone` a count for each
  reference and its `_free` a release, and writes a `visit` for it.
- **An array of references** is freed by `ERASE`, `REDIM` and the end of its scope as an array of owner
  records is (`crates\codegen-cpp\src\arrays.rs`).

### D11. The formatter, the editor and the other builds

- `crates\format\`: `REF`, `NEW`, `NOTHING` and `OR NOTHING` as keywords where the feature is on, `NEW`'s
  named fields laid out as a call's arguments.
- `crates\lsp\`: the hover of a type name says "shared record" or "record (copied)", and the hover of a
  variable names its type with `OR NOTHING` where it has it (`studies\65` §7, the teacher). Completion
  offers a type's fields inside `NEW name(`.
- The wasm target compiles the same C++; one program is built there to show it.

### D12. Tests

- `tests\libqb\ref_rt.cpp`: the prototype's tests (D1), kept as the header's unit tests.
- A new verification family, judged by reviewed outputs in `diverged\`, since `qb64pe.exe` rejects every
  `$EXTENSIONS` line (`DIVERGENCES-QB64PE.md` D-085). Its programs read `qbr_live_refs` to show that each
  record is freed once, and cover circles through a field, a list, a map and a plain record, error 91
  handled and not, and a failed read under `RESUME NEXT`.
- `tests\frontend\`: a program for each compile error of the spec.

## Risks / Trade-offs

- [Counting slows every store of a reference] → D1 measures it before anything else is built, and stops the
  change if it is too slow. Field reads in an expression are not counted (D7).
- [A collection pauses a game] → D1 measures it; a young generation is the planned answer.
- [A missed count frees a live record, and a use reads freed memory] → The live-record counts of D12, and a
  run of the verification family under AddressSanitizer on the host, in the change's last group.
- [The test of a dotted name is wrong in an unusual flow] → The run-time check of D8 stands behind it, so
  a wrong "known" path gives error 91, never a wild read.
- [`b = a` looks the same for a shared and a copied record] → The hover of D11, and the table of
  `studies\65` §3.2 in the reference page of `REF TYPE`.
- [Reserving `NEW` takes a variable name in `next`] → A file that needs it turns the feature on as
  `_REFTYPES` (D2).

## Migration Plan

None: the feature is new and off unless a file or project turns it on. It joins the edition `next` with the
rest of the group. Spec `compiler/editions` ("What may join the next edition") asks for a `DECISIONS.md` row
that says why and a `CHANGELOG.md` entry. The entry says that `next` now reserves `REF`, `NEW` and
`NOTHING`.

## Open Questions

- The gate's numbers in D1 (10 ms, 5 times) are Claude's. They can be changed when the prototype has run,
  without changing the spec or the tasks.
- Whether an uncaught error 91 should name the field (D8). It changes a message only, and can come later.

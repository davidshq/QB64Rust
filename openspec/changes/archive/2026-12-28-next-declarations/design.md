# Design: next-declarations

## Context

Why, and what a program sees: `proposal.md` and the specs.

**Whose decisions these are.** The user ruled Q13, Q15, Q26, Q32 and Q35 on 2026-12-18, and the header `BYREF REDIM x()` on
2026-12-27 (`DECISIONS.md`). What the rulings did not name is Claude's choice. Those choices are listed in D8.

What the compiler does today in `next`, measured on 2026-12-28:

| Program | Today |
|---|---|
| `DIM n AS LONG` in a loop, then `n = n + k` for 1 to 3 | prints 1, 3, 6: the value is kept |
| `DIM a(3)` in a loop | keeps its elements |
| `DIM b(k + 1)` in a loop | error 10 at the second pass |
| `DIM x` in the `IF` and in the `ELSE` part | "name already in use" |
| `DIM c() AS LONG`, then `c = 4` | `c` is a number |
| `REDIM` of a misspelled name | a second array |
| `ERASE` of `DIM a(2 + 3)` | the array has no elements, and `UBOUND` raises error 9 |
| `REDIM a(10)` in a SUB that was passed `BYREF a(1)`, a number | the store into the parameter is lost |
| the same with strings | the parameter reads a string that was freed |
| `_UNSIGNED LONG` array passed for a `LONG` one | 4000000000 is read as -294967296 |

How the code gets there:

- **Scope.** `Scope` (`crates\sema\src\check\mod.rs`) maps names to variables for one body. A counter that a `FOR` line
  declares is the one name that leaves it: `Checker::declare_counter` and `close_loop_counters` (`check\blocks.rs`), and
  `after_loop` (`check\decl.rs`) for the error below the loop. `Var::instance` keeps the C++ names apart.
- **Bodies.** Every body of a block goes through `Checker::block_body` (`check\blocks.rs`), also the branches of an `IF` on
  one line (`list_body`).
- **Arrays.** `Checker::declare_array` (`check\places.rs`) handles `DIM`, `REDIM`, `STATIC` and `COMMON`. An array is
  `Shape::Static` or `Shape::Dynamic`, and a `DIM` of a dynamic one is a `StmtKind::Allocate`. `STATIC a()` and `COMMON a()`
  are "listed": dynamic arrays whose number of dimensions `Checker::solve_dims` finds.
- **Descriptors.** Each array has a descriptor in the C++. An array argument passes the caller's, so `REDIM` in a procedure
  changes the caller's array.

## Goals / Non-Goals

**Goals:**

- The declaration alone tells what a variable is, where it is known and whether an array can be resized.
- A program of the edition `qb64pe` keeps its C++ to the byte.
- A `DIM` that can run only once costs nothing more than today.

**Non-Goals:**

- Member arrays in a `TYPE`, also those marked `_DYNAMIC`. They keep today's rules. So a resize of one while its element
  is passed `BYREF` is not guarded (D6), and the program may crash (`docs\todo\someday\language.md`).
- `b() = a()` for a resizable `b` that has other bounds. It raises error 9, as today.
- A `CONST` or a `SHARED` in a block: each stays known to the end of the body, since neither makes a variable.
- The debugger shows two variables `x` of two blocks as two rows `X`, as it does for two declared counters today.

## Decisions

### D1. Scopes in the checker, storage as today

`block_body` opens a scope and closes it, where `Settings::next_forms` holds. `Scope` gets a stack of open blocks, each with
its kind, its line, and the keys that a `DIM` or `STATIC` added to `vars`, `plain`, `arrays` and `array_plain`. Closing a
block takes these keys out and adds the names to the ended names of the block around it.

- A **use** looks for an ended name in each open block, from the innermost, before the name counts as undeclared.
- A **declaration** looks only at the ended names of its own block. So two separate blocks may use one name, and a
  declaration below a block in the code around it is an error, as for a declared counter today.
- `loops` and `loop_names` become part of this in `next`. The edition `qb64pe` keeps them as they are.

Each declaration makes a `Var` of its own, with an `instance` number per name, type and body. The variable still lives as
long as the main module or the call.

*Instead of* C++ blocks with local variables: the main module's variables are globals of the C++, the debugger and the
value trace find them by name, and strings and arrays need code that frees them.

### D2. A `DIM` that can run again sets its variables

A `DIM` item without a value becomes a statement only where it can run more than once in one call:

- it stands in the body of a loop, or
- a label or a line number stands above it in its body, so a jump may go back over it.

| Declared | The statement |
|---|---|
| A scalar, a record, a list, a map, a reference | new `StmtKind::Reset`, written with `Emitter::clear` (`crates\codegen-cpp\src\decl.rs`), which `CLEAR` uses |
| A fixed array with constant bounds in the main module | `StmtKind::Clear` |
| A fixed array with other bounds | `Allocate` with `AllocMode::Redim`, in place of the `AllocMode::Dim` that raises error 10 |
| A resizable array | `StmtKind::Release` |

A `STATIC` item never gets one, and neither does a `DIM` in a procedure whose header ends in `STATIC` (`static_scope`).
There a `DIM` with a bound that is not constant raises error 10 when it runs again, as in `qb64pe`: to keep the array
would leave the bounds of the first call without a word. `STATIC a()` with `REDIM _PRESERVE a(n)` is the way to write it.

*Instead of* a statement for every `DIM`: most stand where they run once, and their C++ would change for nothing.

### D3. `FOR EACH` declares its variable as `FOR` does

`for_each_block` in `crates\syntax\src\parser\blocks.rs` takes an `AS` clause before `IN`, where `DIMINIT` is on.
`Checker::each_var` and `for_each_header` make the variable with `declare_counter`, whose check for a number moves to
`counter_type`. The source is checked first, so that the variable's name in it is not the new variable.

The statement after a loop over an enum, which stores the last member again, is left out where `next_forms` holds.

### D4. Fixed and resizable are a property of the variable

`Var` gets `sizing: Sizing`, one of `Fixed`, `Resizable` and `Old`. `Old` is the edition `qb64pe`, and QB64pe's own files in a
program of `next` (`Checker::no_old_forms`). The shape stays: a fixed array is static or dynamic as today, which only says
where its elements are made.

- `DIM name()` takes the way of `STATIC name()`. A listed array of a procedure's own is new to the code generator: its
  descriptor is made at the start of the call, when `solve_dims` has its number of dimensions. An array that nothing
  gives a number gets 1.
- `REDIM` in `next` leaves `declare_array` early for a function of its own, `Checker::resize_array`. It finds the array
  with `find_array` and refuses all but `Resizable`.
- A `DIM` in a procedure no longer finds a `DIM SHARED` array of the name and type. It declares one, with the lint
  `hides-shared`.
- `ERASE` of `Fixed` is a `Clear`, also of an array whose shape is dynamic. `clear_elements` counts its elements when it
  runs, and does nothing for an array whose `DIM` has not run.
- `Checker::list_array` (`ToArray`) asks for `Resizable` too.

*Instead of* a third `Shape`: more than 50 places name the shapes, most of them to ask whether an array is static to find its elements, and none of them needs
to know whether it can be resized.

### D5. `BYREF REDIM` in a header

`param` in `crates\syntax\src\parser\proc.rs` takes `REDIM` after `BYREF`, where `PARAMS` is on. The checker refuses it outside
`next`, and before a name without `()`. The parameter is `Resizable`; every other array parameter is `Fixed`, a copy too.

`Checker::array_arg` compares the argument with the parameter. A `_DYNAMIC` member array is accepted, since its `REDIM`
through a parameter works today (measured). So a fixed array never reaches a `REDIM`, and the error 10 of today for a
static array cannot arise there.

For Q32, `array_arg` compares the two types themselves in `next`, in place of `array_kind`.

### D6. A resize while an element is lent

`crates\codegen-cpp\src\lent_rt.h` holds a list of the descriptors that have an element lent. A call with an `Arg::Ref` whose
place starts at an element of a `Resizable` array, or of an array parameter, puts the array's descriptor on the list where the place is found, so a
later argument cannot resize the array either. The caller takes it off when the call has returned. `REDIM`, `ERASE` and `ToArray` of a `Resizable` array look for their descriptor on
the list first, and raise error 10.

- The descriptor's address is the same in the caller and in a `BYREF REDIM` parameter, so both names find it.
- A program gets the header, and the test at each resize, only when it has such a call. Any other program pays nothing.
- An element of an array parameter gets an entry also where the parameter is `Fixed`: the caller's array may be
  resizable (`Sizing::lends`). An element of any other fixed array needs none, and neither does an argument that the
  procedure copies.
- A call returns to its caller also when an error leaves the procedure: the C++ uses no exceptions. So the caller can take
  the descriptor off, and no C++ object with a destructor is needed.

*Instead of* a count in the descriptor: libqb and the debug information fix its layout. *Instead of* a compile error: a
call may reach the `REDIM` through other procedures.

### D7. Completion

`crates\lsp\src\index.rs` keeps, for a variable that a block or a loop line declares, the span from its declaration to the end
of the block. The checker records it in `Program::symbols`. `Index::visible_in` takes the cursor's position and looks there.

### D8. Claude's choices, beside the rulings

| Choice | Why |
|---|---|
| The test after `LOOP` does not see the body's variables | A `_CONTINUE` above the `DIM` would test the value of an earlier pass |
| Each part of a `TRY`, an `IF` and a `SELECT` is a block | The other part may run without the `DIM` having run |
| `STATIC` in a block is known only in the block, and keeps its value | One rule for both words |
| `DIM SHARED` and `COMMON` in a block are errors | The procedures would see a name that the main module does not |
| `'$DYNAMIC` and `'$STATIC` are errors | They would do nothing, without a word |
| `ERASE` keeps the bounds of every fixed array | "Fixed" would not be true otherwise |
| An array parameter that is a copy cannot be resized | Only `DIM a()` and `BYREF REDIM a()` say "resizable" |
| A resize while an element is lent raises error 10 | It is the error of an array that cannot be resized today |
| A SUB's `DIM a(9)` hides a shared array `a` | A variable does so today |

They get one row in `DECISIONS.md` (task 1.1).

### D9. Tests

The rules belong to the edition, so their programs are CLI tests built in `next`, as for `next-evaluation-order`:
`crates\driver\tests\it\declarations.rs`, with the longer programs in `declarations\`, each with its reviewed output. Compile
errors are checked with the frontend tests' snapshots, which need no C++ build.

## Risks / Trade-offs

- **A `DIM` of a large array in a loop clears it at each pass.** → That is what the ruling asks. Measured on 2026-12-28, the
  best of three runs, before and after: 1 million passes with `DIM a(1000) AS LONG` take 17 and 41 ms, 10 million with a
  `LONG` and a `STRING` 41 and 57 ms, and 10 million with a `LONG` 42 and 49 ms. The reference says to declare a large
  array above the loop.
- **A listed array of a procedure is new to the code generator** (D4), also in a recursive procedure and as a copy. → Tests for
  each, and a run with `--sanitize address`.
- **A call that never gives its loan of D6 back** would leave an array that can never be resized again. → A test for
  each way out: `RETURN`, an error taken by a `TRY` further out, and `EXIT SUB` in a nested call.
- **The change is large.** → Three groups of tasks that each leave a working compiler. Each can be a commit of its own.

## Open Questions

None. The choices of D8 are the user's to change before the change is applied.

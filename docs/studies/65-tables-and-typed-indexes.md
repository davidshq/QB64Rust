# 65 — Tables and typed indexes: the data model of `next`

**Status:** a study for the user to decide on (2026-12-16). Written at the user's request ("do study", answering
question 2 of `studies\63` §6). The design and the recommendations are Claude's; nothing is decided or built.

**Question:** Civil War Strategy keeps its armies, cities and sides in parallel arrays, and took records out
again because they made its lines longer. What should the edition `next` offer for such data, so that the code
gets shorter and an army can no longer be passed where a city belongs?

**Answer:** a table: a block that declares the columns of a numbered set of rows together, and a typed index
that names one row. `a.size` reads the column `size` of the army `a`, and `i.owner.cash` follows a city to its
side. A row is never a value, so nothing copies or clears a whole army, which is what stopped records in the
game. At run time a typed index is the row's number and a column is an array, so the save files keep their
layout. It builds on the arrays that an enum already indexes (spec `language/enums`). §5 recommends building it
in two steps, the second being reaching a FUNCTION through the dot.

The design of `next` is not shaped by moving old programs over (`AGENTS.md` working rule 20). Where this study
counts the game's lines, it is to show what the data looks like, not as a cost.

## 1. What the game has

Measured on 2026-12-16 at the game's branch `modules-trial`, commit `569e8a3`, with a scratch script that read
the `DIM SHARED` lines of `cws.bi` and counted each array's uses in the code, as `studies\63` §1 counted (the
same files; comments and strings left out). The script is not kept.

| Rows | Arrays | Uses | The arrays |
|---|---|---|---|
| Sides, `(2)` | 17 | 508 | `side_cash`, `side_victory_points`, `side_name$`, `side_capital` and 5 more `side_` arrays; `fleet_size`, `fleet_city`, `fleet_ships$`; `train_army`, `train_capacity`, `train_city`, `train_from_city`; `all_casualties&`, `all_battles_won&` |
| Armies, `(MAX_ARMIES)` = 40 | 8 | 505 | `army_size` (123), `army_city` (107), `army_name$`, `army_supply`, `army_order`, `army_experience`, `army_leader_rating`, `move_order_key` |
| Cities, `(MAX_CITIES)` = 40 | 10 | 330 | `city_name$` (80), `city_owner`, `city_army`, `city_fort`, `city_road(MAX_CITIES, MAX_ROADS)`, `city_x`, `city_y`, `city_value`, `city_port_type`, `city_first_owner` |
| Events, `(MAX_EVENTS)` = 40 | 18 | 133 | `event_effect`, `event_then`, `event_text$(MAX_EVENTS, MAX_EVENT_TEXTS)` and 15 more |
| Leaders, conditions, chances | 7 | 61 | `leader_name$`, `leader_rating`; `condition_subject` and 2 more; `chance_kind`, `chance_value#` |

So 1,343 uses go to the arrays of sides, armies and cities, about one code line in eight of the 11,095.

**The rows point at each other.** Many columns hold another row's number:

- An army's `army_city` is a city. A city's `city_army` is an army, `city_owner` and `city_first_owner` are
  sides, and `city_road(c, r)` is a city.
- A side's `side_capital` is a city, `train_army` an army, and `train_city` and `train_from_city` cities.
- 89 lines index one array by another's value. The most common: `city_name$(army_city(…))` 16 times,
  `city_owner(fleet_city(…))` 9, `city_fort(army_city(…))` 9, `city_name$(army_order(…))` 7.

**Fleets and trains are not rows of their own.** Each side has one fleet and one train, so their arrays are
indexed by the side. In a table they are columns of the side.

**Some columns hold a row or something else.** These stay numbers in any design that has no sum types:

- `army_order` is a city to march to, or `ORDER_NONE`, `ORDER_BUSY` or `ORDER_DONE`, which are 0 or less
  (`army_has_move`, `army_has_acted` in `rules\army.bm`). 57 uses.
- `fleet_city` is a city or a state (the game's friction record, section 4). 52 uses.
- `army_city` is 0 for an empty slot and for the army on the train. That is "none", which §3 gives a form.

**Entities travel as numbers.** Of the game's 583 procedures, 159 parameters are named `side`, 67 `city` and
64 `army`, and about 40 more hold an army under another name (`attacker`, `defender`, `army_slot`,
`moving_army`). Every one is a plain `INTEGER` (`DEFINT A-Z` in `cws.bas`).

**An army's side is computed, not stored.** `army_side` in `rules\army.bm` gives the Union for slots 1 to 20
(`ARMIES_PER_SIDE`) and the Rebels above. That is why the friction record's section 9 has both
`side_is_computers (side)` and `army_is_computers (army)`.

**Why records were taken out** (the game's `docs\archived\devnotes-completed.md`, "Phase 10: records, the
steps done", 2026-11-12). Six records were planned and four were built, then all were taken back:

- A record made lines longer: `side_cash(city_owner(i))` became `sides(cities(i).owner).cash`.
- Nothing copies or clears a whole army. Join copies five fields and leaves the city and the order. Four
  places clear a slot, each a different set of fields. A whole-record copy or clear would change fields the
  game leaves alone.

**The save files are written field by field.** `save_game_file` in `io\files.bm` writes, for each army,
`army_name$(army), army_size(army), …, army_order(army)` on one `WRITE #` line, then each city's three fields,
then each side's. A design keeps the layout as long as those lines can be written with the same values in the
same order.

## 2. What other languages do

Two things are compared: a distinct type for an index (an army number that is not a city number), and how
a row's fields are reached. Each fact was checked in the language's own documentation on 2026-12-16; the
sources are in §7.

| Language | A distinct index type | A row's fields |
|---|---|---|
| Go | A type definition, `type ArmyID int`, makes a new type with the same operations; a value of another defined type needs a conversion | Fields of a struct; a slice of structs, or a map by ID |
| Rust | The newtype pattern, `struct ArmyId(u32)`: the Rust book says it enforces at compile time "that values are never confused", with no cost at run time. The crate `typed-index-collections` gives a `Vec` that takes only its key type | A `Vec` of structs indexed by the newtype |
| C# | No declaration for it in the language. A `readonly record struct ArmyId(int Value)` is the common way; Microsoft Learn documents record structs but does not recommend this use | Classes or structs |
| Python | `typing.NewType("ArmyId", int)`: distinct to a type checker, nothing at run time | Objects, dictionaries |
| TypeScript, JavaScript | TypeScript types are structural, so two aliases of `number` are the same type. Its playground's "Nominal Typing" sample shows the workaround, an intersection with a `__brand` property. JavaScript has neither | Objects |
| F# | Units of measure work on signed integers too (`int<army>`), and are erased at compile time | Records, arrays |
| Elixir | `@opaque` in a typespec hides a type's structure from other modules; the checks are by tools, and the typespecs page says typespecs may be phased out as the new type system grows | Maps and structs |
| Clojure | None: an ID is a value like any other | Nested maps, read with `get-in` and a path of keys. Datomic, a database from the same author's company, models a reference to another entity as an attribute of type `:db.type/ref` |
| Ada | `type Army_Id is range 1 .. 40;` is a new type that mixes with no other integer without a conversion, and an array may be indexed by any discrete type: `array (Army_Id) of Natural` | Records, or arrays indexed by the type |
| Zig | Enums may have an integer tag; the standard library's `MultiArrayList` keeps each field of a struct in its own array (read from a copy of its source, not the official page) | Structs, or columns |
| SQL | A foreign key column must hold a value that appears in the referenced table (PostgreSQL, "Constraints") | Columns of a table; a row is reached by its key |
| FreeBASIC (read only, nothing copied) | `Type … As …` declares "an alternative name for a type", not a distinct one (`KeyPgTypeAlias.wakka`) | `Type` blocks |
| Visual Basic .NET | No distinct integer type. A `Structure` is copied on assignment (the language specification, "Types") | Structures and classes |
| True BASIC | Only numbers and strings; an array holds one or the other (truebasic.com, "Arrays and Matrices") | Parallel arrays: the language has no records |

What the table shows:

- **The typed index is well known.** Go, Rust, Ada and F# check it in the compiler, Python and TypeScript in
  their checkers. QB64Rust already has it for enums: an array declared `DIM cash(Side) AS LONG` takes only a
  `Side` as its index, and `cash(1)` is a compile error that names `Side(1)` (spec `language/enums`, "An
  array declared by an enum").
- **Ada is the nearest model.** A range type that indexes arrays is exactly an army number indexing the
  army arrays. Ada also shows the cost: every conversion from a plain number is written out.
- **Field access through an index is rarer.** The popular languages reach fields through an object or a
  reference. SQL reaches them through a key, and Zig's `MultiArrayList` stores them as columns. Neither the
  dot through a key (`a.size` where `a` is a number) nor whole-table declarations are in any of the
  languages above; the closest is a database.
- **Columns are the BASIC way.** True BASIC has nothing else, and QuickBASIC programs such as the game use
  parallel arrays though `TYPE` exists.

## 3. The design

### 3.1 A table

```basic
TABLE Army (1 TO MAX_ARMIES)
    name AS STRING
    size AS INTEGER
    leader_rating AS INTEGER
    experience AS INTEGER
    supply AS INTEGER
    city AS City
    order AS INTEGER          ' a city, or ORDER_NONE, ORDER_BUSY, ORDER_DONE
END TABLE

TABLE City (1 TO MAX_CITIES)
    name AS STRING
    owner AS Side
    army AS Army
    fort AS INTEGER
    road(1 TO MAX_ROADS) AS City
END TABLE
```

- **A table declares a type and its storage at once.** `Army` is the type of an army's number, and the
  table holds one value of each column for each row. The rows are fixed by the bounds, which are constants.
- **A column is any type a variable may have**, an enum, a record, a list, a map, or another table's index
  type included. A column may be an array of fixed bounds (`road`).
- **A table is shared.** Its columns are seen in every procedure, as `DIM SHARED` arrays are. In a module it
  is private unless exported, like any other shared name (spec `language/modules`).
- **A table of an enum's members.** `TABLE Side` with no bounds, where `Side` is an enum, gives columns to
  each member: `side.cash`. A side then has its cash, capital, fleet and train as columns, and its members
  stay the enum's.

### 3.2 A typed index

```basic
DIM a AS Army                 ' starts as none
a = city.army                 ' the army in the city, or none
IF a <> NONE THEN
    a.supply -= 1
    PRINT $"{a.name} holds {a.city.name}"
END IF
FOR EACH a IN Army            ' every row, 1 to MAX_ARMIES
    a.order = ORDER_NONE
NEXT
```

- **`a.size` is the column `size` of the row `a`.** It reads and writes, and passes `BYREF` as an array
  element does. A column array is indexed after its name: `c.road(2)`.
- **The dot chains.** `i.owner.cash` is the cash of the side that owns the city `i`; today it is
  `side_cash(city_owner(i))`, and with records it was `sides(cities(i).owner).cash`.
- **`b = a` copies the number.** There is no row value, so no line can copy or clear a whole army. A SUB
  does that, with the fields it chooses, as `army_clear` does now.
- **An index of one table is no index of another.** Passing an `Army` where a `City` is wanted is a compile
  error, and so is a number. A number becomes a row with a conversion, `Army(n)`, as `Side(1)` makes an enum
  value; it raises "Subscript out of range" (error 9) when `n` is not a row and not 0. The row's number is
  `CLNG(a)` (question 3).
- **`NONE` is the index of no row**, for every table. A new index is `NONE`, and so is the value of an index
  column until it is set. Reading a column of `NONE` raises error 9, where today `army_size(0)` reads slot 0.
  At run time `NONE` is 0 (question 2).
- **An index is compared with `=` and `<>`** against an index of the same table or `NONE`. It takes no
  arithmetic: `a + 1` is a compile error (question 4).

### 3.3 Reaching a FUNCTION through the dot (step 2)

```basic
FUNCTION Army.side (a AS Army) RETURNS Side
    RETURN _IIF(CLNG(a) > ARMIES_PER_SIDE, Side.Rebel, Side.Union)
END FUNCTION

IF a.side.is_computers THEN …
```

- A FUNCTION whose name is the table's name, a dot and a word, and whose first parameter is the table's index,
  is reached as `a.word`, with any further arguments in parentheses. It is a column that is computed. A SUB
  is reached the same way as a statement: `a.clear`.
- The friction record's section 9 then needs one FUNCTION: `Side.is_computers`, reached as
  `a.side.is_computers` from an army.
- This is `studies\48` §4.2's "methods on types", for tables first. It is a step of its own because it
  touches the dotted names QB64 already allows (`studies\48` §4.2, `v83_c1`), and the table is useful
  without it.

### 3.4 Files

`WRITE #f, a.name, a.size` writes the values, as the game's arrays write them now. `WRITE #f, a` writes the
row's number. `INPUT #f, a` reads a number into an index, with the conversion's check: error 9 for a number
that is no row and not 0. So the save files keep their layout.

### 3.5 What stays a number

A column that holds a row or a code, such as `army_order`, stays an `INTEGER`. It is converted where it is
used as a row: `City(a.order).name`. Splitting it into two columns, an order and a destination `AS City`,
would make it checked; that is the game's choice.

## 4. What it would take

- **Run time: little.** An index is an integer, as an enum value is. A column is an array whose dimension is
  the table's, as `DIM cash(Side)` is. `a.size` lowers to that array's element. The conversion, `NONE` and
  the column checks reuse the array bounds check that error 9 comes from.
- **The checker:** a new kind of type, a table's index, beside enums; the dot on a variable of that type; the
  conversion; `NONE`; `FOR EACH` over a table, which enums already have for members.
- **The tools** (`studies\48` §4.1): the parser, the formatter, the language server and the debugger each learn
  the block and the dot. Completion after `a.` lists the columns, which is the editor's largest gain. The
  debugger shows an index as its number and, beside it, the row's columns.
- **An extension:** `TABLES`, in the group `QB64RUST`, so the edition `next` turns it on. `TABLE` and `NONE`
  are words only where it is on, and `TABLE` only at the start of a line, so a variable named `table` stays
  usable elsewhere.
- **Tests:** a verification family judged by its `diverged\` output, as every extension of `next` has, and
  the game itself as the large case.

The second step, the dot to a FUNCTION, is front-end work only: it lowers to a call.

## 5. The panel

The roles of `docs\rules\panel.md`, and the game's maintainer, added because the game is the case the design
answers.

- **Pragmatic engineer:** build step 1 alone first and try it on the game. 1,343 uses get shorter. Leave
  the computed columns of step 2 until the game shows how often it wants them.
- **QB64 engineer:** the columns are the parallel arrays QB64 programmers already write, so the model is
  familiar. The `TYPE` block's look carries over. `NONE` must not raise errors in code that today reads
  slot 0 on purpose; the game's "slot 0 counts as the Union's" in `army_side` is one such place.
- **Compiler/languages engineer:** the safest part is the typed index, since it is enum-indexed arrays
  generalized to a range, and Ada has had it since 1983. The new part is the dot through a number. Keep a row
  from ever being a value: that is what makes it simple, and what answers the game's copy problem. Do not add
  arithmetic on indexes; `FOR EACH` covers the loops.
- **Rust engineer:** this is the arena-and-index pattern Rust programs use where references would need
  lifetimes, in the language instead of a crate. It sidesteps the heap lifetimes that `studies\48` §6.2 names
  as the obstacle to references.
- **Test engineer:** the conversion and `NONE` each raise error 9 in a new place, and each needs a program
  that shows it. Translate one of the game's files and keep its unit tests and recorded screens equal.
- **The game's maintainer:** the save files keep their layout, which was the condition in `studies\63` §5.
  The mixed columns (`army_order`, `fleet_city`) stay numbers, so the gain there is smaller.

**Recommendation:**

1. Step 1: tables, typed indexes, `NONE`, the conversion and `FOR EACH`, as one OpenSpec change with the
   extension `TABLES`.
2. Step 2: the dot to a FUNCTION or SUB of a table (§3.3), as a second change, once the game has used step 1.
3. Decide rows 6 and 7 of `studies\63` after step 1. The tuning knobs could become a table of one row, or the
   columns of an enum's table; the modules' shared state is made of the tables' columns.

## 6. Questions for the user

1. Is the table wanted for `next`, and in the two steps of §5?
2. Is `NONE` the right form for "no row", with reading a column of `NONE` an error? The other choice is to
   keep a row 0 that every table has, as the game's arrays do now, so that reading it gives zeros.
3. Is the conversion written `Army(n)`, as an enum's `Side(1)`, and the number `CLNG(a)`?
4. Should an index refuse arithmetic? The game's `army_side` compares a slot with `ARMIES_PER_SIDE`, which
   `CLNG(a)` covers; nothing in the game adds to an army number.
5. Should a table's rows be fixed by constants only, or may a later change let `REDIM` grow a table?

## 7. Sources

- The game: `..\civil-war-strategy` at `569e8a3`: `cws.bi`, `io\files.bm` (`save_game_file`),
  `rules\army.bm`, `docs\qb64-friction.md` sections 4, 5 and 9, `docs\archived\devnotes-completed.md` "Phase
  10: records, the steps done".
- QB64Rust: spec `language/enums` ("An array declared by an enum"), spec `language/modules`, `studies\48`
  §4.1, §4.2 and §6.2, `studies\63` §4 and §5.
- Go: the language specification, "Type definitions" and "Conversions" (`go.dev/ref/spec`).
- Rust: The Rust Programming Language, "Advanced Types", the newtype pattern
  (`doc.rust-lang.org/book/ch20-03-advanced-types.html`); `typed-index-collections` on docs.rs.
- C#: Microsoft Learn, "Records" (`learn.microsoft.com/dotnet/csharp/language-reference/builtin-types/record`).
- Python: the `typing` module's documentation, `NewType` (`docs.python.org/3/library/typing.html`).
- TypeScript: the playground sample "Nominal Typing" (`typescriptlang.org/play`, language extensions).
- F#: Microsoft Learn, "Units of Measure"; MSDN Magazine, June 2010, "F# Fundamentals" (erased at compile
  time).
- Elixir: "Typespecs reference", `@opaque` (`hexdocs.pm/elixir/typespecs.html`).
- Clojure: `get-in` in the `clojure.core` API documentation. Datomic: the schema reference, `:db.type/ref`
  (`docs.datomic.com/schema/schema.html`).
- Ada: the Reference Manual, 3.4 "Derived Types and Classes" and 3.6 "Array Types" (`adaic.org`, 2005
  edition); AdaCore's course, "Scalar Types".
- Zig: `lib/std/multi_array_list.zig`, read in a copy of Zig 0.12.0's source; the official page
  (`ziglang.org/documentation/master/std/#std.MultiArrayList`) was not read.
- SQL: PostgreSQL's manual, 5.5 "Constraints", foreign keys.
- FreeBASIC (read only, nothing copied): `..\FreeBASIC\doc\manual\cache\KeyPgTypeAlias.wakka`.
- Visual Basic .NET: the language specification, "Types" (value types copied on assignment).
- True BASIC: truebasic.com, "Chapter 9 – Arrays and Matrices".

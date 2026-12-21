# 65 — References between records: the data model of `next`

**Status:** answered (user, 2026-12-16): §8 holds the decisions. Built as the language extension `REFTYPES`
(OpenSpec change `ref-type`, 2026-12-18). The user
asked for it ("do study", answering question 2 of `studies\63` §6), and chose to have it written around
`REF TYPE` after weighing other forms (§6). The details of §3 and §5 are Claude's, for the OpenSpec change to
settle.

**Question:** Civil War Strategy keeps its armies, cities and sides in parallel arrays, and took records out
again because they made its lines longer. What should the edition `next` offer for such data?

**Answer:** what most languages offer: a record that other records can refer to. A city then holds its army and
its owner themselves, not their numbers, and `c.owner.cash` reads the owner's cash. `REF TYPE` declares such a
record. `TYPE` stays the record that is copied. The program never frees a shared record: it goes when nothing
the program can reach refers to it, also when records refer to each other in a circle.

**Why this fits BASIC.** Kemeny and Kurtz's rule 3 says that when an advanced feature has a price, "it was paid by
the expert, not the novice" (`..\basic-renaissance`, study 04). Here the runtime pays it. A program that uses no
`REF TYPE` is not changed, and one that does has no pointers, no freeing and no numbers to look up.

## 1. What the game has

Measured on 2026-12-16 at the game's branch `modules-trial`, commit `569e8a3`, with a scratch script that read
the `DIM SHARED` lines of `cws.bi` and counted each array's uses in the code, as `studies\63` §1 counted (the
same files; comments and strings left out). The script is not kept.

The design of `next` is not shaped by moving old programs over (`AGENTS.md` working rule 20). The game's lines
are counted to show what such data looks like, not as a cost.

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

**They point in circles.** A city refers to its army and the army to its city. Two cities joined by a road refer
to each other. So circles are the normal case in such data, not a rare one (§5).

**Some columns hold a row or something else:**

- `army_order` is a city to march to, or `ORDER_NONE`, `ORDER_BUSY` or `ORDER_DONE`, which are 0 or less
  (`army_has_move`, `army_has_acted` in `rules\army.bm`). 57 uses.
- `fleet_city` is a city or a state (the game's friction record, section 4). 52 uses.
- `army_city` is 0 for an empty slot and for the army on the train.

**Entities travel as numbers.** Of the game's 583 procedures, 159 parameters are named `side`, 67 `city` and
64 `army`, and about 40 more hold an army under another name (`attacker`, `defender`, `army_slot`,
`moving_army`). Every one is a plain `INTEGER` (`DEFINT A-Z` in `cws.bas`), so nothing stops an army being passed
where a city belongs.

**Why records were taken out** (the game's `docs\archived\devnotes-completed.md`, "Phase 10: records, the
steps done", 2026-11-12). Six records were planned and four were built, then all were taken back:

- A record made lines longer: `side_cash(city_owner(i))` became `sides(cities(i).owner).cash`. The record still
  held its owner's number, so each step went back through an array.
- Nothing copies or clears a whole army. Join copies five fields and leaves the city and the order. A `TYPE`
  record copies them all.

A reference answers both: `c.owner.cash` needs no array, and `b = a` copies no field.

**The save files are written field by field.** `save_game_file` in `io\files.bm` writes each army's, city's and
side's fields, with rows as numbers.

## 2. What other languages do

Checked in each language's own documentation on 2026-12-16, unless the row says otherwise (§9).

| Language | How one record refers to another | Who frees it | "Refers to nothing" |
|---|---|---|---|
| Python | A name or attribute holds the object | Counted references, and a collector for circles | `None`; only a type checker reports a missing test |
| C# | `class` is shared, `struct` is copied | A garbage collector | `null`; `Army?` declares it, and the compiler warns of a use without a test |
| Visual Basic .NET | `Class` is shared, `Structure` is copied | A garbage collector | `Nothing`, for any class variable |
| Visual Basic 6 | Classes, assigned with `Set` | Counted references; a circle stays until the program ends | `Nothing` |
| Swift | `class` is shared; `struct`, arrays and dictionaries are copied | Counted references; the programmer marks one side of a circle `weak` | `nil`, only for a type declared optional |
| TypeScript | Objects are shared | A garbage collector (not checked) | `null`, only where the type says so under `strictNullChecks`; a test in an `IF` removes it from the type |
| Go | A pointer to a struct, with the same dot as a struct | A garbage collector | `nil`, for any pointer; a use stops the program |
| Rust | `Rc<T>` shares; a circle leaks unless one side is `Weak` | Counted references, by choice | `Option` |
| FreeBASIC (read only, nothing copied) | A pointer from `New`, read with `->` | The programmer, with `Delete` | A null pointer |
| Zig | A pointer to a struct, with the same dot as a struct | The programmer | `null`, only for a pointer declared `?*Army`, which must be unwrapped |
| F#, Elixir, Clojure | Usually an ID looked up in a map, since values do not change. F# allows a `mutable` field, and Elixir keeps shared state in a process (Clojure, and the use of IDs, from general knowledge) | A garbage collector | `option`, `nil` |

What the table shows:

- **Where records change, they refer to each other directly.** `c.owner.cash` is the ordinary line in all of these
  but the functional three.
- **Two kinds of record side by side is ordinary too.** C#, Visual Basic .NET and Swift each have one that is
  copied and one that is shared, under two words. Swift is the nearest to `next`, whose lists and maps are
  copied values as Swift's arrays and dictionaries are (spec `language/collections`, "A list and a map are
  values").
- **No language here that frees for the programmer leaves circles as a permanent leak except Visual Basic 6.**
  The others collect them, or give the programmer `weak`.
- **Languages differ most on "nothing".** Swift and TypeScript make the programmer declare it and test it. Go and
  Visual Basic find it only when the program runs.

## 3. The design

### 3.1 A shared record

```basic
TYPE Position                          ' copied, as today
    x AS LONG
    y AS LONG
END TYPE

REF TYPE Side                          ' shared
    name AS STRING
    cash AS LONG
    is_computer AS INTEGER
END TYPE

REF TYPE City
    name AS STRING
    place AS Position
    owner AS Side                      ' always a side
    army AS Army OR NOTHING            ' an army, or none
    roads AS LIST OF City
END TYPE

REF TYPE Army
    name AS STRING
    supply AS LONG
    location AS City
END TYPE

DIM rebels AS Side = NEW Side(name = "Rebels", cash = 500)
DIM c AS City = NEW City(name = "Richmond", owner = rebels)
c.army = NEW Army(name = "Lee", supply = 10, location = c)

SUB Hold (c AS City)
    IF c.army <> NOTHING THEN
        c.army.supply -= 1
        PRINT $"{c.army.name} holds {c.name}; {c.owner.name} has {c.owner.cash}"
    END IF
END SUB
```

The rule in one sentence: **a `TYPE` describes a thing, and a `REF TYPE` is the thing.** Two positions with the same
numbers are the same position. Two cities with the same name are still two cities.

- **The type says it, once.** Fields, parameters and lists carry no mark: `LIST OF City`, `SUB Hold (c AS City)`.
- **`NEW City(…)` makes a record.** Fields are given by name. A field left out gets its zero value, as a `TYPE`'s
  does. A field that must refer to a record has no zero value, so leaving it out is a compile error.
- **Types may name each other** before they are declared, as `City` and `Army` do here.
- **Two types that must each have the other can never be made**, since neither can come first. That is a compile
  error at the `REF TYPE` line, which says to write `OR NOTHING` on one of the fields.
- **A field may be any type a variable may have**, a list, a map and a `TYPE` included.
- **No inheritance, and no methods in this change.** Methods are `studies\48` §4.2's own row, and would serve both
  kinds of type alike.
- **Three new words:** `REF`, `NEW` and `NOTHING`. They are words only where the extension is on.

### 3.2 What is shared and what is copied

Assignment always copies the variable's value. The value of a `City` variable is a reference, so the copy refers to
the same city.

| Line | What happens |
|---|---|
| `b = a`, two armies | Both names are the same army. No field is copied |
| `b = a`, two records of a plain `TYPE` with a `Side` field | The fields are copied. Both records refer to the same side |
| `l2 = l1`, two lists of cities | The list is copied, the cities are not: both lists hold the same cities |
| `Hold c` | The SUB works on the caller's city |
| `Replace BYREF c` | The SUB may also make the caller's `c` another city |
| `FOR EACH a IN armies` | `a` is each army itself, so `a.supply = 0` changes it |
| `IF a = b`, `armies.Find(a)` | They ask whether it is the same record. Equal fields do not make two records equal |

- **`REF` and `BYREF` differ.** A `REF TYPE` shares a thing. `BYREF` shares the caller's variable.
- **A call no longer shows every change.** In `next` every argument is a copy, and `BYREF` at the call marks what a
  SUB may change (user, 2026-12-13, `studies\64` §1). `Hold c` may change the city without a mark (user, 2026-12-16). The reference is
  still a copy, but the reader loses the sign, as with the classes of Python, C# and Swift.
- **An army passed where a city belongs is a compile error**, with no added rule: the two are different types.
- **There is no built-in copy of a shared record.** How far a copy should go, to the army's city and on to its
  side, has no single right answer. A program that needs one writes a FUNCTION with `NEW`.
- **`Find` and `Has` are refused for records today** (spec `language/collections`, "Asking a list"). A shared
  record has a plain meaning of "equal", so there they would work.

### 3.3 "None"

- **`AS Army` always refers to an army. `AS Army OR NOTHING` may refer to none**, and starts as `NOTHING`.
- **So `DIM c AS City` needs a value**, with `=`. Without one it is a compile error, as is an array of cities,
  whose elements must be `City OR NOTHING`. A list has no such problem, since it starts empty.
- **In a plain `TYPE`, a field of a shared type must be `OR NOTHING`.** A `TYPE` variable starts with zero values and
  is not made with `NEW`.
- **A dot on a value that may be `NOTHING` needs a test first.** Without one it is a compile error that shows the
  `IF` to write.
- **The test may be of a variable or of a dotted name.** In the SUB above, `IF c.army <> NOTHING` covers
  `c.army.supply` up to the `END IF`, or up to a line that assigns `c` or `c.army`. TypeScript reads a test this
  way. Kotlin refuses it for a field that can change (from its forum, not its manual), and asks for a copy in a
  local variable, which is a harder rule to learn.
- **A test that leaves counts too.** After `IF c.army = NOTHING THEN EXIT SUB`, the lines below may use `c.army`. So may
  the body of `DO WHILE w <> NOTHING`, which walks from a window up to its parents.
- **`AND` is no such test.** It evaluates both sides (`docs\reference\entries\and.md`), so
  `IF c.army <> NOTHING AND c.army.supply > 0` would use the army that is not there. It is a compile error that
  says to write `_ANDALSO`, or one `IF` inside the other.
- **A check at run time stands behind it.** The test of a field cannot be a full proof. A SUB called inside the `IF`
  can set `c.army` to `NOTHING`, and so can a timer's handler, which runs between statements (spec
  `language/events`). The next use then raises an error that names `c.army`. It never reads other memory.
- **A local variable is a full proof:** after `DIM a AS Army OR NOTHING = c.army` and a test of `a`, no other code
  can change `a`, unless the program passes it `BYREF`.

`OR NOTHING` for other types, such as `LONG OR NOTHING`, is a feature of its own. The form leaves room for it.

### 3.4 Files

- **`WRITE`, `PRINT`, `GET` and `PUT` of a reference are compile errors.** A reference has no meaning outside the
  running program. The program writes something of its own: a name, or the record's position in a list.
- **The game's save files can keep their layout.** Each city and army would hold its number as a field, which the
  save writes and the load looks up in the list. A load makes the sides, then the cities, then the armies, and then
  sets each city's `army`.

### 3.5 What it does not solve

A field that holds a city or a code, such as `army_order`, becomes two fields: what the order is (an `ENUM`) and
`destination AS City OR NOTHING`. One field that holds either needs sum types, which `next` does not have.

A city that is destroyed in the game is not freed while anything refers to it. The program must still take it out of
its lists, or mark it.

## 4. Three programs

The design was tried on paper on three kinds of program. They are sketches: nothing here compiles yet.

**The strategy game.** §3.1 shows its types. A new game replaces the old one with no clean-up code:

```basic
cities.Clear
armies.Clear
sides.Clear
```

Every old city still has an army that refers back to it. So without a collector for circles, each game played
would stay in memory. That is why §5 does not release the feature without one.

**A tree of windows.** A window knows its parent and its children, so each pair is a circle too.

```basic
REF TYPE Window
    title AS STRING
    parent AS Window OR NOTHING
    children AS LIST OF Window
END TYPE

SUB CloseWindow (w AS Window)
    DIM p AS Window OR NOTHING = w.parent
    IF p <> NOTHING THEN
        p.children.Remove p.children.Find(w)
        w.parent = NOTHING
    END IF
END SUB
```

This reads well, and it needs `Find` to accept a shared record (§3.2).

**Undo and redo.** This is the hard case for shared records. Keeping `old = army` before a change keeps nothing, since
both names are the one army. What works is to record the change:

```basic
REF TYPE Move
    army AS Army
    from_city AS City
    to_city AS City
    supply_before AS LONG
END TYPE

SUB Undo (m AS Move)
    m.army.location = m.from_city
    m.army.supply = m.supply_before
END SUB
```

With copied records, the program could keep a copy of the whole game instead. With shared ones it cannot, short of
writing the copy by hand. A program that lives on snapshots is better off with plain `TYPE`s and numbers.

**What the three show.** In none of them should one type be shared in one place and copied in another. Armies, cities
and windows were always shared, and positions always copied. That supports marking the type and not each use (§6).

## 5. Memory

**Count the references.** Each shared record holds the number of places that refer to it, and is freed when that
reaches 0. The helper for lists and maps already works in these terms: each item type has functions that make,
free, copy and compare an item (`qbr_kind` in `crates\codegen-cpp\src\collections_rt.h`). For a reference, copying
adds 1 and freeing takes 1 away. Variables are freed where a string is today. What references add to the runtime
is a value with more than one owner.

**A circle is not freed by counting.** Richmond and Lee refer to each other, so neither count reaches 0. Four answers
were weighed:

| Answer | For the user | Cost |
|---|---|---|
| **Counting, and a collector for circles**, as Python has | Nothing to know | A piece of runtime to write and test; a pause when it runs |
| A tracing collector alone, as Go and C# have | Nothing to know | It must find every reference in variables and in half-finished expressions, also in the WebAssembly build |
| Counting, and `WEAK` fields, as Swift has | One more idea, and a leak when it is forgotten | Little |
| Handles: records live in lists the program owns, and a reference is a checked position | The program must remove records itself, and can use one that is gone | Little |

**The first is recommended.** It asks nothing of the user. And it needs no list of the program's variables: Python's
collector compares each record's count with the references it finds inside other records. A count that is higher
means that something outside still refers to it. So one more function per type is enough, which visits the
references a record holds, through its lists, maps and plain records too. The compiler knows which types can form a
circle at all, so the others are never searched.

**The collector is part of the first release.** The game and the window tree are both made of circles, so counting
alone would leak in exactly the programs this is for.

**Settled by the change's design** (`openspec\changes\archive\2026-12-18-ref-type\design.md`, D1 and D6 to D8):

- The collector runs when the number of records that can be in a circle has grown enough since its last run. Over
  100,000 such records it takes 21.9 ms in a default build and 3.5 ms with `-O2`.
- A SUB that `ON ERROR` with `RESUME label` leaves for good keeps its references, as it keeps its lists. What they
  refer to is not freed.
- A failed read under `RESUME NEXT`, such as `cities[99]`, gives `NOTHING`, and a later use raises error 91. A
  FUNCTION that ends without giving its city raises error 91 at the call.
- Records are freed through a list, so a chain of 1,000,000 does not use the stack.
- `_MEM`, `PUT` and the like refuse a record that holds a reference.

## 6. Designs weighed and not proposed

Every form that came up on 2026-12-16, with the reason it is not the proposal. "(C)" marks one that Claude
recommended at some point that day, and "(G)" one from ChatGPT's review (§9).

### 6.1 How records are linked

| Design | Why not |
|---|---|
| **Tables** (C): a `TABLE Army (1 TO 40)` block declares columns, and a typed index reaches them, `a.size`. With it came `NONE`, the conversion `Army(n)`, and no arithmetic on an index | Lines are as short as with references. But no language checked has it, so nobody arrives knowing it. It keeps parallel arrays and their fixed sizes under new syntax |
| **A typed index on ordinary arrays** (C, as a smaller first step), as Ada's `array (Army_Id) of Natural` | It catches an army used as a city, and `next` has it for enums (spec `language/enums`, "An array declared by an enum"). Lines stay as long as now, and references catch the same mistake. It could still come later, for data that is truly a numbered grid |
| **A FUNCTION reached through the dot**, `a.side`, as the tables' second step (C) | Not turned down. It is methods on types, which come after this change (§7) |
| **Data that never changes, linked by IDs in maps**, as in Elixir and usual in F# | BASIC is built on changing variables. `a.supply -= 1` would have to build a new army and a new world |
| **Every `TYPE` shared**, as Python's objects are | One kind of record is simpler. But `b = a` would tie two positions together, while `next` copies lists, maps and arguments. Records in files and C libraries also need a plain layout |
| **Pointers as in Zig or FreeBASIC** | The programmer frees each record, and can use one that is gone |

### 6.2 How sharing is written

| Form | Why not |
|---|---|
| **`CLASS … END CLASS`** (C), the word of Python, C#, Visual Basic and Swift | The user turned it down: it brings the issues of object-oriented programming with it. The meaning was the same as `REF TYPE`'s |
| **A mark at each use** (C): `owner AS REF Side`, with one `TYPE` for both kinds, near Go's, Rust's and Zig's pointers | Sharing shows in each declaration, and one type can be used both ways. But `REF` is repeated in every field, parameter and list. One left out would copy the army by accident, so it needs a compile error and a `COPY` word. §4 found no type that wants both |
| **`SHARED TYPE`** (G) | `SHARED` already means "visible inside procedures", in `DIM SHARED` and the `SHARED` statement. `DIM SHARED c AS City` would use it in a second sense |
| **`ENTITY … END ENTITY`** (G) | Right for a city, odd for a buffer or a window. The nearest second choice |
| **`STRUCT` for the shared record** | In C#, Swift, Go, Rust and Zig it is the copied kind, so it would mislead |
| **`STRUCT` in place of `TYPE`** for the copied record | It is the more common word today. But it adds no ability, `TYPE` is plain English, and F# and TypeScript declare records with `type` |
| **`OBJECT`, `POINTER`, `HANDLE TO`, `LINK TO`, `REFERENCE TO`** (G, which favored none of them) | The first suggests object-oriented programming, the next two the machine. The last two are long and go at each use |

### 6.3 "None", equality and copies

| Design | Why not |
|---|---|
| **Any reference may be `NOTHING`**, as in Visual Basic and Go | A mistake shows only when the program runs. The user decided against it (§8) |
| **A test counts only where the compiler can prove it** (G), as in Kotlin | A timer's handler can run between any two statements, so no test of a field could count. The check at run time covers the gap (§3.3) |
| **A test that also names the value** (G), `IF c.army IS NOT NOTHING AS a THEN`, as Zig's `if (city.army) \|army\|` | A `DIM` with a value and a test of that variable do the same with no new form. It could be added later |
| **`OR NOTHING` for every type** (G), such as `LONG OR NOTHING` | Useful, but a feature of its own. The form leaves room for it |
| **`IS` to compare references** (G) | `=` has only one sensible meaning between shared records, the same record. A second operator would have to be taught |
| **A built-in `COPY`** (C, with the mark at each use) | How far it copies has no single right answer (§3.2) |

### 6.4 Memory

§5 weighs `WEAK` fields, handles (C) and a tracing collector (G). Three more came up:

| Design | Why not |
|---|---|
| **Counting released first, the collector later** (C) | The programs this is for are made of circles, so they would all leak |
| **A ready-made collector that scans memory for anything like a pointer**, the Boehm collector (G) | One more library on every platform, and a tracing collector with the costs §5 names. Not tried |
| **Regions: a whole world of records freed at once** (G) | It needs rules for references that leave the region, and frees nothing before the end. A game could use it, a general language not as its only way |

### 6.5 Raised, and left for later

These came from ChatGPT's review. None changes the design here:

- **Lists that copy only when changed**, as Swift's do. It would make the copies of `next` cheaper, and concerns lists
  and maps as they are now.
- **Read-only references and constant records.** `next` has no read-only parameters yet.
- **A layout declared for C libraries**, apart from `TYPE`.

## 7. The panel

The roles of `docs\rules\panel.md`. Two are added: the game's maintainer, because the game is the case at hand,
and a teacher, because the choice rests on what a learner meets.

- **Pragmatic engineer:** build it. It is the gap a newcomer from Python or C# meets first. Leave out methods and
  constructors with code.
- **QB64 engineer:** a plain `TYPE` must not change. `REF TYPE` closing with `END TYPE` keeps it in the family. Would also
  take `ENTITY`.
- **Compiler/languages engineer:** settle "none" before building. Loosening the rule later breaks no program;
  tightening it does. The test on a dotted name is the hardest part of the checker here.
- **Rust engineer:** counted references suit a language whose programs run on one thread. Write the visiting
  function for each type from the start, since the collector cannot be added without it.
- **Test engineer:** count live records, as `qbr_live_items` does for lists, and show that each is freed once. Cover
  circles that pass through a list, a map and a plain record.
- **Teacher:** "a `TYPE` describes a thing, a `REF TYPE` is the thing" is one sentence. The reference page needs the table
  of §3.2, since `b = a` is where learners go wrong. The weakness is that `b = a` looks the same for both kinds, so
  the editor's hover must say which it is.
- **The game's maintainer:** this is how the game would be written from scratch. Whether it moves over is the
  game's own decision.

**The four forms left, against the founders' rules** (`..\basic-renaissance`, study 01 §2.5). Rules 2, 4, 6 and 8 do not
tell them apart.

| Rule | `REF TYPE` | `REF` at each use | Every `TYPE` shared | Typed index on arrays |
|---|---|---|---|---|
| 1. Easy for the beginner | Two kinds of record, met only when needed. `b = a` looks the same for both | One kind, two ways to use it, and a `COPY` | One rule, but not the rule of lists and maps | Nothing new to understand, long lines |
| 3. The expert pays, not the novice | Yes: a program without it does not change | Yes | No: every `b = a` is affected | Yes |
| 5. Clear errors | A missing test and a mixed-up type are found by the compiler | The same, and a forgotten `REF` | A change through another name goes unnoticed | A mixed-up type is found by the compiler |
| 7. No hardware to understand | "Reference" is a programmer's word | The same word, more often | Nothing to see | The user keeps the numbers |

`REF TYPE` fails none of the four. Its weakest point is its word, under rules 1 and 7. `ENTITY` is plainer English, but
it hides the kinship with `TYPE` and fits a window or a buffer badly.

**What the case rests on.** The evidence is one game and three sketches by Claude. No user has asked for it yet, and
the collector is a lasting cost: it must be right on every platform. So the collector is to be tried first, in a
small prototype, before the syntax is built.

**Recommendation:**

1. One OpenSpec change for `REF TYPE`, `NEW`, `NOTHING`, counted references and the collector, behind an extension
   `REFTYPES` in the group `QB64RUST`, so the edition `next` has it. It begins with a prototype
   of counting and the collector, run on a city and army that refer to each other. Nothing is released before the
   collector works.
2. Methods after that, for both kinds of type together (`studies\48` §4.2).

Rows 6 and 7 of `studies\63` (the tuning knobs, the modules' shared state) can be decided after step 1. A knobs
record can be one `REF TYPE` that modules share.

## 8. What the user decided

On 2026-12-16, each as recommended. No question is open.

1. **`REF TYPE` is built for `next`**, starting with the prototype of counting and the collector (§7). The word is not
   `CLASS` (§6.2).
2. **A SUB may change a shared record with no mark at the call** (§3.2). `BYREF` keeps its meaning: it marks a call that
   may change the caller's variable. *Why:* nearly every call that takes a city would carry the mark, so it would say
   nothing.
3. **"May be none" is declared, with `OR NOTHING`, and tested before use** (§3.3). *Instead of:* any reference may be
   `NOTHING`, as in Visual Basic, where a mistake shows only when the program runs.

## 9. Sources

- The game: `..\civil-war-strategy` at `569e8a3`: `cws.bi`, `io\files.bm` (`save_game_file`),
  `rules\army.bm`, `docs\qb64-friction.md` section 4, `docs\archived\devnotes-completed.md` "Phase 10: records, the
  steps done".
- QB64Rust: specs `language/collections`, `language/enums`, `language/events`, `language/arrays-and-types` ("A DIM item with
  a value") and `language/procedures` ("BYREF parameters and arguments"); `crates\codegen-cpp\src\collections_rt.h`;
  `studies\48` §4.2 and §6; `studies\63` §4 and §5.
- The founders' rules: `..\basic-renaissance`, `04-kemeny-and-kurtz-after-1964.md`, "The eight design rules never
  changed".
- A review of the design by ChatGPT, which the user asked for and passed on (2026-12-16). From it came the mark on
  the type, the collector in the first release, the doubts about a built-in copy and the idea of trying several
  programs. What was not taken is in §6, marked (G).
- Python: the `gc` module (`docs.python.org/3/library/gc.html`), and `InternalDocs/garbage_collector.md` in CPython's
  repository.
- C#: Microsoft Learn, "Nullable reference type warnings". That `class` is shared and `struct` copied is from
  general knowledge.
- Visual Basic .NET: Microsoft Learn, "Structures and Classes", "Nothing keyword" and the language specification,
  "Types".
- Visual Basic 6: Microsoft Learn, Visual Basic Concepts, "Circular References and Object Lifetime" (`aa240808`),
  and Knowledge Base article Q129946.
- Swift: The Swift Programming Language, "Structures and Classes" and "Automatic Reference Counting"
  (`docs.swift.org`).
- TypeScript: the Handbook, "Narrowing", and the release notes of 2.0, "Dotted names in type guards"
  (`typescriptlang.org`).
- Kotlin: threads 4562 and 8976 of `discuss.kotlinlang.org`.
- Go: the language specification, "Selectors", and the FAQ (`go.dev`).
- Zig: the language reference, "Optional Pointers" and "Memory" (`ziglang.org/documentation/master`).
- Rust: The Rust Programming Language, "Reference Cycles Can Leak Memory" (`doc.rust-lang.org/book`), and `std::rc`.
- F#: Microsoft Learn, "Records in F#". Elixir: "Simple state with agents" (`hexdocs.pm/elixir/agents.html`).
- FreeBASIC (read only, nothing copied): `KeyPgOpNew.wakka` and `KeyPgOpPtrMemberAccess.wakka` in
  `..\FreeBASIC\doc\manual\cache\`.
- Ada: the Reference Manual, 3.6 "Array Types" (`adaic.org`, 2005 edition).

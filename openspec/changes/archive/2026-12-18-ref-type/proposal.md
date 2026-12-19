# Proposal: ref-type

## Why

A record of today's language is always copied. So a program whose records point at each other keeps them in
parallel arrays and passes row numbers around. Civil War Strategy does this: 1,343 uses of its side, army and
city arrays, and 89 lines that index one array by another's value, such as `city_name$(army_city(…))`
(`studies\65` §1). Nothing stops an army's number being passed where a city's belongs.

The user decided on 2026-12-16 (`DECISIONS.md`, answering `studies\65` §8) that the edition `next` gets a
record that is shared, not copied: `REF TYPE`. The change starts with a prototype of counted references and
the collector for circles, and nothing is released before the collector works.

## What Changes

- A new language extension, `REFTYPES`, in the group `QB64RUST`, so the edition `next` turns it on. Where it
  is on:
  - **`REF TYPE Name … END TYPE` declares a shared record.** Its fields are any type a variable may have.
    Types may name each other before they are declared.
  - **`NEW City(name = "Richmond", owner = rebels)` makes one.** Fields are given by name. A field left out
    gets its zero value. A field that must refer to a record has no zero value, so leaving it out is a
    compile error.
  - **Assignment copies the reference, never the fields.** `b = a` makes both names the same army. A list of
    cities copied is a new list of the same cities.
  - **`AS Army` always refers to an army. `AS Army OR NOTHING` may refer to none** and starts as `NOTHING`.
    A variable of a type that may not be `NOTHING` is declared with its value. An array's elements, and a
    plain `TYPE`'s field, of a shared type must be `OR NOTHING`.
  - **A dot on a value that may be `NOTHING` needs a test first** (`IF c.army <> NOTHING THEN`, or a test
    that leaves, such as `IF c.army = NOTHING THEN EXIT SUB`). Without one it is a compile error that
    shows the `IF` to write. `AND` is no such test; the message says to write `_ANDALSO`.
  - **A check at run time stands behind the test.** A use of a reference that is `NOTHING` raises a new
    error, 91, "Object variable not set", the number and message Visual Basic gives. It never reads other
    memory.
  - **`=` and `<>` ask whether two references are the same record.** `list.Find` and `list.Has` work on a
    list of shared records.
  - **The program never frees a record.** It goes when nothing the program can reach refers to it, also
    when records refer to each other in a circle. The runtime counts references and runs a collector for
    circles.
  - **A SUB may change a shared record with no mark at the call** (user, 2026-12-16). `BYREF` keeps its
    meaning: it lets the SUB make the caller's variable refer to another record.
  - **Refused:** `PRINT`, `WRITE`, `GET`, `PUT`, `_MEM`, `VARPTR`, `LEN`, `COMMON`, `FIELD` and `DECLARE
    LIBRARY` of a reference, or of a record that holds one. There is no built-in copy of a shared record.
- A program with no `$EXTENSIONS` line and no `edition` key compiles as before, to the same C++.
- The formatter lays out the new forms, and the editor's hover says whether a type is shared or copied.

Not in this change:

- Methods on a `TYPE` or `REF TYPE`, constructors with code, and inheritance (`studies\48` §4.2).
- `OR NOTHING` for types that are not shared records, such as `LONG OR NOTHING`.
- A test that also names the value (`IF c.army IS NOT NOTHING AS a`), weak fields and read-only records.

## Capabilities

### New Capabilities

- `language/shared-records`: `REF TYPE`, `NEW`, `NOTHING` and `OR NOTHING`; what is shared and what is
  copied; the tests a dot needs and the check behind them; where a reference is refused; the life of a
  record, circles included.

### Modified Capabilities

- `compiler/extensions`: the feature `REFTYPES`, in the group `QB64RUST`, with its words and their
  underscore spelling.
- `language/collections`: `Find` and `Has` accept a list of shared records, comparing by identity. `Sort`
  already refuses a list of records, and keeps refusing it.

## Impact

- `crates\base\src\extensions.rs` (the feature); `crates\syntax\` (the `REF TYPE` block, `NEW` with named
  fields, `NOTHING`, `OR NOTHING` after a type); `crates\sema\` (a new `Ty::Ref`, the test of a dotted name,
  the refusals, `owns_heap`); `crates\ir\` (the type, a new statement for `NEW`, the run-time check);
  `crates\codegen-cpp\` (a new `ref_rt.h` with the counts and the collector, a kind for each `REF TYPE`, the
  release of temporary references at the end of a statement).
- libqb: error 91 and its message in `libqb\internal\c\libqb\src\error_handle.cpp`.
- `crates\format\` and `crates\lsp\` (hover, completion of field names inside `NEW`).
- `tests\verification\`: a new family judged by reviewed outputs in `diverged\`, with live-record counts.
  `tests\frontend\`: a program for each refusal.
- The reference: new entries for `REF TYPE`, `NEW` and `NOTHING`; the entries `type.md`, `dim.md`,
  `meta-extensions.md`, `and.md`; the chapters `arrays-and-types.md`, `collections.md`, `extensions.md`,
  `editions.md`, `procedures.md`; and `docs\specification\` if its chapters are committed by then.
- `CHANGELOG.md` names what `next` gained.

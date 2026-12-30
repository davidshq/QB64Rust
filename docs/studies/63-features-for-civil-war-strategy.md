# 63 — Language features that would simplify Civil War Strategy

**Status:** answered for the compiler. Most of the features are built (§2). Rows 4 and 6 of §3 are to be built, in the
order of `studies\48` §5. What is open is the game's own: which of the built features it takes up (§6). The
recommendations are Claude's. What is answered or done is in `archive\63-features-for-civil-war-strategy-completed.md`.

**Question:** which functionality, added to QB64Rust or changed in it, would most simplify the code of Civil
War Strategy (`..\civil-war-strategy`) and make it clearer to read?

**Answer:** four cheap features cover the most lines: declaring a variable where it is first set, `+=`,
`RETURN value`, and calls without `CALL`. All four are built. The game uses the first two throughout and
the third in part (§2). It keeps `CALL`: every SUB call is `CALL Name(...)` (user, 2026-12-29). The largest gain in
clarity would come from a new way to write the game's parallel arrays (§4). That is built too, as `REF TYPE`.

## 1. How the game was measured

The counts of §2 are of the game's branch `modules-trial` at `2d9a50c`, of 2026-12-30. Those of §3 and §4 are of
`569e8a3`, of 2026-12-29, before the game took up `OPASSIGN`, `DIMINIT` and `RETURNVALUE`. "Before" in §2 means
that commit.

- They cover the tracked `.bm` and `.bi` files and `cws.bas`: 13,272 lines at `2d9a50c`, of which 10,617 are code
  and the rest comments and blank lines. At `569e8a3` it was 13,749 lines, 11,095 of them code.
- Left out: `tests\`, `tools\`, and the four generated files (`io\tuning_knobs.bi`, `io\tuning_knobs.bm`,
  `io\theme_values.bi`, `io\theme_values.bm`), which are 1,469 lines.
- Each count comes from a regular expression over the code lines, so it is a close estimate, not a parse. The
  scripts were scratch files and are not kept.
- The game's own record of what the language made awkward is its `docs\qb64-friction.md`. This study adds
  counts to it and weighs features it does not name.

The game turns on six extensions, `ENUM`, `MODULES`, `CALLPARENS`, `OPASSIGN`, `DIMINIT` and `RETURNVALUE` (its
`qb64rust.toml`), and does not use the edition `next`.

## 2. Already built

None of this needs compiler work. Using it is the game's decision.

**In use in the game:**

| Feature | Extension, first release | In the game |
|---|---|---|
| `+=`, `-=`, `*=` | `OPASSIGN`, 0.8.0 | 251 lines |
| Declare with a value, and in the `FOR` line: `DIM scale AS INTEGER = …`, `FOR army AS INTEGER = …` | `DIMINIT`, 0.8.0 | 202 `DIM` lines and 233 `FOR` lines. The game has 658 local `DIM` lines, where it had 851 before, and 20 procedures open with five or more, where 55 did |
| Several results: `RETURNS (winner AS …, loser AS …)` and `w, l = f(…)` | `RETURNVALUE`, 0.8.0 | 8 FUNCTIONs, all in `rules\`, as `battle_fight` |

**Not used yet, or only in part:**

| Feature | Extension, first release | Evidence in the game |
|---|---|---|
| `RETURN value` in a FUNCTION | `RETURNVALUE`, on in the game | 84 lines use it, among them nearly every early result: 2 assignments followed at once by `EXIT FUNCTION` are left, where 27 were before. 244 assignments to a FUNCTION's own name are left, in 149 FUNCTIONs, of which 60 have more than one |
| Several results, outside `rules\` | `RETURNVALUE`, on in the game | In the whole game, 58 SUBs still store into a parameter, 12 of them into two or more. Some are meant to: `army_combine_add` both reads and changes `best_leaders_army` |
| Copied arguments, and `BYREF` at the call: `Bump BYREF total&` | `PARAMS`, 0.8.0 | A call does not show which arguments change (friction record, section 5) |
| String interpolation: `$"{n} items"` | `INTERPOLATION`, 0.8.0 | About 300 lines join text with `+` or `;`. 18 write `LTRIM$(STR$(…))` |
| Lists | `COLLECTIONS`, 0.6.0 | 36 array parameters. Several come with a count, as `cities` and `count` of `army_recruit_cities` do; each pair could be one list |
| Shared records | `REFTYPES`, 0.9.0 | The parallel arrays, §4 |
| A side as an enum | `ENUM`, on in the game | An enum can index an array dimension, and `FOR EACH` runs over its members (spec `language/enums`). 17 arrays have a row for each side, used 457 times, and 31 loops run from `SIDE_UNION TO SIDE_REBEL`. It answers part of the friction record's section 9: a side and an army would no longer both be integers |

**What turning the others on takes** (tried on a copy of the game on 2026-12-30, with the compiler of the branch
`fix-more-things`):

- **Each extension can be turned on by itself, and the game still compiles without a change.** So the code can be
  rewritten file by file. The game's build on GitHub uses QB64Rust v0.11.0, which has them all.
- **`PARAMS` is the exception: it compiles, and the game would then go wrong.** Every argument becomes a copy, so
  the 58 SUBs that store into a parameter give nothing back, and no message says so. Those SUBs need `BYREF` or
  `RETURNS` first.
- **The edition `next` is a larger step.** The check stops at 100 errors, all for a missing type: 94 FUNCTIONs
  without `RETURNS` and 6 other names. The game leaves these types to `DEFINT A-Z`.

`ENUMNAME$` is built too. With it the tuning knobs could be an enum and one array today, with no generated code:
a `FOR EACH` over the enum finds the member whose name stands in the file. Each use would then read
`knob(Knob.cost_recruit)` where it now reads `cost_recruit`, so row 6 of §3 is the better answer.

A sample of what is left, from the reading of an event's effect in the game's `io\events_file.bm`. Today:

```basic
need$ = LTRIM$(STR$(least))
IF most > least THEN
    need$ += " or " + LTRIM$(STR$(most))
END IF
```

With `INTERPOLATION`:

```basic
need$ = $"{least}"
IF most > least THEN
    need$ += $" or {most}"
END IF
```

## 3. Not built

Rows 1, 2, 3 and 5 are built and in §2. The others keep their numbers.

| # | Feature | Evidence in the game | Where it stands |
|---|---|---|---|
| 4 | **Default parameters, with arguments by name** | Not counted | To be built, first in the order of `studies\48` §5 (user, 2026-12-27). With `PARAMS` a default is a value like any other |
| 6 | **Fields by name, and defaults on `TYPE` fields** | 1,469 generated lines, the generators `tools\tuning\make_knobs.py` and `tools\theme\make_theme.py` (443 lines) and their tests (88 lines) | To be built, third and fourth in that order, designed together (`studies\48` §7) |
| 7 | **Modules that fit a program made of included files** | 53 `$INCLUDE` lines of `.bm` files in `cws.bas`, and the same number in `tests\rules_test.bas`. `tests\test_layers.py` (171 lines) checks by reading text what imports would check. 2 of the game's files are modules | Left for later (user, 2026-12-29; `docs\todo\someday\language.md`, "Several files in one module") |

Notes on the rows:

- **Row 6 is less than its line count suggests.** Nobody reads the generated files. The gain is one toolchain
  where there are two, and no generated diff of hundreds of lines when a knob is added. The knobs' record can be one
  `REF TYPE` that modules share (`studies\65` §7).
- **Row 7 rests on Claude's reading of the spec `language/modules`**, not on a trial. `IMPORT` stands only in
  the main file or a module file. A module cannot `$INCLUDE`. An import cycle is refused. `cws.bi` declares
  about 100 shared names, and each importer would have to list them or write them with the module's name.
  Why the game's trial stopped at two modules was not checked.

## 4. The data model: the largest gain

The game keeps its sides, armies, cities, events and leaders in 60 parallel arrays, used 1,537 times. 1,343 of
those uses are of sides, armies and cities, about one code line in eight. 89 lines index one array by another's
value, such as `city_owner(army_order(army))` (`studies\65` §1, measured at the same commit). The friction record
says records were tried and taken out again: `armies(a).size` is longer than `army_size(a)`, and copying a whole
record changed which fields the game kept.

References between records answer both (user, 2026-12-16; `studies\65` §8). They are built as the extension
`REFTYPES`.

A sample, from the computer's choice of a move in the game's `ai\army.bm`. Today `army`, `city` and `other_army`
are row numbers:

```basic
army_order(army) = city_road(city, best_road)

IF city_owner(army_order(army)) = side THEN
    other_army = city_army(army_order(army))
    IF other_army > 0 THEN
        ' Two armies of the side that would trade cities stay where they are.
        IF army_order(other_army) = city THEN
            army_order(army) = ORDER_NONE
            EXIT SUB
        END IF
    END IF
END IF
```

With `REFTYPES`, `army` and `city` are the records themselves, passed to the SUB as `army AS Army, city AS City`:

```basic
army.target = city.roads[best_road]

IF army.target.owner = side THEN
    DIM other_army AS Army OR NOTHING = army.target.army
    IF other_army <> NOTHING THEN
        ' Two armies of the side that would trade cities stay where they are.
        IF other_army.target = city THEN
            army.target = NOTHING
            EXIT SUB
        END IF
    END IF
END IF
```

The types it needs, with only the fields used here:

```basic
REF TYPE City
    owner AS INTEGER
    army AS Army OR NOTHING
    roads AS LIST OF City
END TYPE

REF TYPE Army
    target AS City OR NOTHING
END TYPE
```

- `other_army = army` makes both names refer to one army and copies no field, so the copying problem does not arise.
- `army.target.owner` needs no array and no row number.
- An army passed where a city belongs is a compile error. That answers the friction record's section 9, where one
  question about a side and an army needs two functions.
- The costs: `army_order` holds a city or a code, so it becomes two fields (`studies\65` §3.5). The save files are
  written field by field with rows as numbers, and must keep their layout, so saving and loading must turn
  references into numbers and back.

## 5. The panel

- **Pragmatic engineer:** the gains now wait on the game, not on the compiler. Next are the SUBs outside
  `rules\` that give results through parameters.
- **QB64 engineer:** these are what people coming from other BASICs expect.
- **Compiler engineer:** leave `PARAMS` until the 58 SUBs are rewritten, one SUB at a time to `RETURNS`.
- **Rust engineer:** design defaults on `TYPE` fields so that they work on a `REF TYPE` too, since the knobs'
  record would be one.
- **Test engineer:** the game's 320 unit tests and its recorded screens are a good check of the rewrites.
- **The game's maintainer**, added because the game's readers judge the result: `REF TYPE` helps most, but only if
  the save files keep their layout. Try it on one kind of row before the rest.

**Recommendation:**

1. In the game: `RETURNS` for the SUBs outside `rules\` that give results through parameters, file by file. `INTERPOLATION` where a line is edited anyway.
2. In the compiler: keep the order of `studies\48` §5. Row 6 is what the game gains most from there.
3. Try `REF TYPE` on the cities or the armies before deciding on the whole data model.

## 6. Questions for the user

Each is the game's decision, recorded in its repo.

1. Does the game turn on `INTERPOLATION`, `COLLECTIONS` and `PARAMS`, and in which order?
2. Does a side become an enum?
3. Does the game move its parallel arrays to `REF TYPE`?

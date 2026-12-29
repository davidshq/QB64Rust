# 63 — Language features that would simplify Civil War Strategy

**Status:** a list for the user to decide on (2026-12-12). Rows 1, 2, 3 and 5 of §3 are built, and the
several results of row 4 (2026-12-13 and 2026-12-14, at the user's request); the rest is not built or decided. The recommendations are Claude's.

**Question:** which functionality, added to QB64Rust or changed in it, would most simplify the code of Civil
War Strategy (`..\civil-war-strategy`) and make it clearer to read?

**Answer:** four cheap features cover the most lines: declaring a variable where it is first set, `+=`,
`RETURN value`, and dropping `CALL`, which is already built. The largest gain in clarity would come from a new
way to write the game's parallel arrays (§4), and that needs a study of its own first.

## 1. How the game was measured

The counts are of the game's branch `modules-trial` at `0b9747c`, on 2026-12-12.

- They cover the tracked `.bm` and `.bi` files and `cws.bas`: 13,754 lines, of which 11,103 are code and the
  rest comments and blank lines.
- Left out: `tests\`, `tools\`, and the four generated files (`io\tuning_knobs.bi`, `io\tuning_knobs.bm`,
  `io\theme_values.bi`, `io\theme_values.bm`), which are 1,469 lines.
- Each count comes from a regular expression over the code lines, so it is a close estimate, not a parse. The
  two scripts were scratch files and are not kept.
- The game's own record of what the language made awkward is its `docs\qb64-friction.md`. This study adds
  counts to it and weighs features it does not name.

The game turns on two extensions, `ENUM` and `MODULES` (its `qb64rust.toml`). It does not use `COLLECTIONS`,
`CALLPARENS` or the edition `next`.

## 2. Already built, not yet used by the game

These need no compiler work. Using them is the game's decision.

| Feature | Evidence in the game |
|---|---|
| `CALLPARENS` | 1,191 statements start with `CALL`, about one code line in nine. The rewrite `CallParens` removes the word |
| A side as an enum | An enum can index an array dimension, and `FOR EACH` runs over its members (spec `language/enums`). About 216 references index an array by a side, and 31 loops are `FOR side = SIDE_UNION TO SIDE_REBEL`. It answers part of the friction record's section 9: a side and an army would no longer both be integers |
| Lists | 36 array parameters. Several come with a count, as `cities` and `count` of `army_recruit_cities` do; each pair could be one list |
| `_ANDALSO` | 54 places have an `IF` directly inside an `IF`. 29 hold nothing else, and neither has an `ELSE`. It must be `_ANDALSO`, not `AND`: some outer tests guard an array index (`paint_fill`), and some inner ones call `RND` (`ai_pick_port`). The game merged 15 on 2026-12-12. It left nested the 12 whose line would pass 120 characters and the 2 with a comment on the inner test |

`ENUMNAME$` and its reverse are also built. With them the tuning knobs could be an enum and one array today,
with no generated code. Each use would then read `knob(Knob.cost_recruit)` where it now reads `cost_recruit`,
so row 6 of §3 is the better answer.

## 3. New features, ranked by what they would change

| # | Feature | Evidence in the game | Compiler work |
|---|---|---|---|
| 1 | **Declare with a value, and in the `FOR` line**: `DIM scale AS INTEGER = …`, `FOR army AS INTEGER = …` | 848 local `DIM` lines, 7.6% of the code. 201 declare a loop counter. 308 declare a variable that is first set by a plain assignment at the top level of its procedure. 55 procedures open with five or more; `load_game` has 19 | Built: the language extension `DIMINIT`, in the edition `next` (OpenSpec change `declare-with-value`, 2026-12-13) |
| 2 | **`+=`, `-=`, `*=`** | 246 lines, many with a long target: `event_text_count(row) = event_text_count(row) + 1` | Built: the language extension `OPASSIGN`, in the edition `next`; the target is evaluated once (OpenSpec change `compound-assign`, 2026-12-14) |
| 3 | **`RETURN value` in a FUNCTION** | 293 assignments to a FUNCTION's own name in 173 FUNCTIONs. 83 FUNCTIONs have more than one, and 27 assignments are followed at once by `EXIT FUNCTION` | Built: the language extension `RETURNVALUE`, in the edition `next`, where `GOSUB` and `RETURN label` are off (OpenSpec change `return-value`, 2026-12-14) |
| 4 | **Default and `BYVAL` parameters, with a marker for a result parameter** | 80 SUBs give results through parameters, 30 of them two or more: `battle_fight` gives `winner`, `loser` and `rounds`. A call does not show which arguments change (friction record, section 5) | Several results built: `RETURNS (winner AS …, loser AS …)` and `w, l = f(…)`, with `RETURNVALUE` (OpenSpec change `return-value`, 2026-12-14). Copied arguments and `BYREF` are built with `PARAMS` (OpenSpec change `parameter-passing`, 2026-12-15), so a call shows which arguments change: `Bump BYREF total&`. Defaults are not decided (`studies\64` §6) |
| 5 | **String interpolation** | 276 lines join text with `+` or `;`. 18 write `LTRIM$(STR$(…))` | Built: the language extension `INTERPOLATION`, in the edition `next`; a number in braces stands as `_TOSTR$` gives it (OpenSpec change `string-interpolation`, 2026-12-14) |
| 6 | **Fields by name, and defaults on `TYPE` fields** | 1,469 generated lines, the generators `tools\tuning\make_knobs.py` and `tools\theme\make_theme.py` (443 lines) and their tests (88 lines) | A `SOMEDAY.md` row ("A record's fields by name"), not designed; `studies\48` §7 |
| 7 | **Modules that fit a program made of included files** | About 50 `$INCLUDE` lines, listed in `cws.bas` and again in `tests\rules_test.bas`. `tests\test_layers.py` (171 lines) checks by reading text what imports would check. 2 of the game's files are modules | Left for later (`docs\todo\someday\language.md`) |

Notes on the rows:

- **Rows 1 to 3 are not in `studies\48`.** FreeBASIC has all three. Its manual (`..\FreeBASIC\doc\manual`,
  read only, nothing copied) has `Var`, which takes its type from the value; `For … As datatype`, whose
  counter lives only in the loop; `Return expression`, "roughly equivalent to the `Function = expression :
  Exit Function` idiom"; and the operator `+=`.
- **Row 1's counter lives only in its loop** (user, 2026-12-13). It is known from its `FOR` line to its
  `NEXT`, each loop has its own, and a use after the loop is an error (design decision 4 of
  `declare-with-value`).
- **Row 6 is less than its line count suggests.** Nobody reads the generated files. The gain is one toolchain
  where there are two, and no generated diff of hundreds of lines when a knob is added.
- **Row 7 rests on Claude's reading of the spec `language/modules`**, not on a trial. `IMPORT` stands only in
  the main file or a module file. A module cannot `$INCLUDE`. An import cycle is refused. `cws.bi` declares
  about 100 shared names, and each importer would have to list them or write them with the module's name.
  Why the game's trial stopped at two modules was not checked.

A sample of rows 1 and 2, from `battle_fight` in the game's `rules\battle.bm`. Today:

```basic
DIM scale AS INTEGER
scale = attack_strength
IF defend_strength > scale THEN
    scale = defend_strength
END IF
scale = scale + 1
IF army_supply(attacker) > 0 THEN
    army_supply(attacker) = army_supply(attacker) - 1
END IF
```

With both, and `_MAX`, which is built:

```basic
DIM scale AS INTEGER = _MAX(attack_strength, defend_strength) + 1
IF army_supply(attacker) > 0 THEN
    army_supply(attacker) -= 1
END IF
```

## 4. The data model: the largest gain, and the least designed

The game has 2,254 references to 214 parallel arrays. 98 lines index two deep, such as
`city_owner(army_order(army))`. Its friction record says records were tried and taken out again:
`armies(a).size` is longer than `army_size(a)`, and copying a whole record changed which fields the game
kept.

The idea below is Claude's, written on 2026-12-12. `studies\65` studied it, and the user chose
references between records instead: `REF TYPE`, built as the extension `REFTYPES`. In this game an entity is always a number that indexes a fixed table. So a typed index could
serve as a reference, with nothing to free:

```basic
DIM a AS Army              ' holds an army's number; 0 is none
a.supply -= 1
IF a.order.owner = side THEN …
```

- `b = a` copies the number, not the fields, so the copying problem does not arise.
- An army passed where a city belongs becomes a compile error. That answers the friction record's section 9,
  where one question about a side and an army needs two functions.
- The costs: a new concept in the language, and every tool must learn it (`studies\48` §4.1). The game's save
  files must keep their layout.

## 5. The panel

- **Pragmatic engineer:** rows 1 to 3 first. They are small, and every procedure gets shorter.
- **QB64 engineer:** `+=` and `RETURN value` are what people coming from other BASICs expect. Mind `RETURN`
  beside `GOSUB`.
- **Compiler engineer:** rows 1 to 3 can be one OpenSpec change each. The typed index needs a study before
  anything is built.
- **Rust engineer:** a declaration in the `FOR` line needs a scope rule (row 1's, now the loop).
- **Test engineer:** none of these has a QB64pe recording, so each needs reviewed outputs. The game's 320 unit
  tests and its recorded screens are a good check of the rewrites.
- **The game's maintainer**, added because the game's readers judge the result: the typed index helps most,
  but only if the save files keep their layout.

**Recommendation:**

1. Turn on `CALLPARENS` in the game now.
2. Build rows 1 to 3.
3. Build rows 4 and 5, in the order `studies\48` §5 already has.
4. Write a study of the typed index before deciding rows 6 and 7. It changes what both should look like: the
   knobs' record and the modules' shared state are both made of the arrays it would replace.

## 6. Questions for the user

1. Answered (user, 2026-12-27): default parameters (row 4) and row 6 are to be built, in the order of `studies\48` §5.
   Row 7 waits in `docs\todo\someday\language.md`, group `modules` (user, 2026-12-29).
2. Answered (user, 2026-12-16): not the typed index but references between records, `REF TYPE`
   (`studies\65` §8), which is built. For row 6 of §3, a knobs' record can be one `REF TYPE`
   that modules share. Whether the game moves to `REF TYPE` is the game's decision.
3. Does the game turn on `CALLPARENS`, and make a side an enum? Both are the game's decisions, recorded in
   its repo.

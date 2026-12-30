# 63. Language features that would simplify Civil War Strategy: what is done

Parts of `studies\63-features-for-civil-war-strategy.md` that are built or answered. The active study says what
holds now. Read only when needed (`AGENTS.md` working rule 7).

## The rows of §3 that were built

| # | Feature | Built as |
|---|---|---|
| 1 | Declare with a value, and in the `FOR` line | `DIMINIT`, OpenSpec change `declare-with-value`, 2026-12-13. The counter lives only in its loop: each loop has its own, and a use after the loop is an error (user, 2026-12-13; design decision 4) |
| 2 | `+=`, `-=`, `*=` | `OPASSIGN`, OpenSpec change `compound-assign`, 2026-12-14. The target is evaluated once |
| 3 | `RETURN value` in a FUNCTION | `RETURNVALUE`, OpenSpec change `return-value`, 2026-12-14 |
| 4, in part | Several results; copied arguments and `BYREF` | `RETURNVALUE`, the same change; `PARAMS`, OpenSpec change `parameter-passing`, 2026-12-15 |
| 5 | String interpolation | `INTERPOLATION`, OpenSpec change `string-interpolation`, 2026-12-14 |

Rows 1 to 3 were not in `studies\48`. FreeBASIC has all three. Its manual (`..\FreeBASIC\doc\manual`, read only,
nothing copied) has `Var`, which takes its type from the value; `For … As datatype`, whose counter lives only in
the loop; `Return expression`, "roughly equivalent to the `Function = expression : Exit Function` idiom"; and the
operator `+=`.

## What the game took up

| Feature | Before, at `569e8a3` | The game's commit, 2026-12-30 unless dated |
|---|---|---|
| A newer QB64Rust for the build on GitHub | v0.6.0, without `OPASSIGN`, `DIMINIT` and `RETURNVALUE` | `7c6bd5e`, v0.11.0, 2026-12-29 |
| `+=`, `-=`, `*=` | 244 lines in the long form | `c36aa0c` |
| Declare in the `FOR` line | 202 `DIM` lines of a loop counter | `4795f35` |
| Declare with a value | 851 local `DIM` lines; 55 procedures opened with five or more, `load_game` with 19 | `27d21fe` |
| Several results, in `rules\` | 80 SUBs that store into a parameter | `0ea463f` |
| `RETURN value` for an early result | 27 assignments followed at once by `EXIT FUNCTION` | `2d9a50c` |

## Nested `IF`s in the game

54 places had an `IF` directly inside an `IF`; in 29 of them the outer one held nothing else, and neither had an
`ELSE`. The game merged 15 with `_ANDALSO` on 2026-12-12 (its commit `ff59a1b`). It left the 12 whose line would
pass 120 characters and the 2 with a comment on the inner test. It must be `_ANDALSO`, not `AND`: some outer tests
guard an array index (`paint_fill`), and some inner ones call `RND` (`ai_pick_port`).

## The typed index (§4), not built

Claude's idea of 2026-12-12. In this game an entity is always a number that indexes a fixed table. So a typed index
could serve as a reference, with nothing to free: `DIM a AS Army` would hold an army's number, with 0 for none, and
`a.order.owner` would follow it. Its costs were a new concept in the language, and that every tool must learn it.

## Answered questions of §6

- **Which rows are built next?** Default parameters (row 4) and row 6, in the order of `studies\48` §5 (user,
  2026-12-27). Row 7 waits in `docs\todo\someday\language.md`, group `modules` (user, 2026-12-29).
- **Does the typed index get a study?** Yes (user, 2026-12-16). In that study, `studies\65`, the user chose
  references between records instead, `REF TYPE` (§8 there). The typed index was dropped because no other language
  has it (`DECISIONS.md` 2026-12-16).

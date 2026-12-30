# Retired rule names

A rule's name is never given to another rule, also after the rule is removed (chapter 1, section 1.2). When a rule
is removed, its name goes here, with the change that removed it. `tools\specification\specification.py --check`
fails when a chapter uses a name of this list.

- `decl.def.2` and `decl.def.3`, on how long and for which letters a `DEFINT` holds: `next` has no `DEFINT`
  (`DECISIONS.md` 2026-12-18, Q14).
- `assign.order.2`, on a number stored in a member of an array's element, whose value was evaluated before the index: it
  follows `assign.order.1` (`DECISIONS.md` 2026-12-18, Q21).
- `flow.jump.8`, on a `GOTO` into a `FOR`: it is an error (`DECISIONS.md` 2026-12-18, Q27).
- `flow.jump.10`, on `ON ERROR GOTO`, `RESUME label` and `RUN label` to a label in a block: they are errors, by
  `flow.jump.4` (user, 2026-12-19).
- `error.trap.1` to `error.trap.4`, on the handler of `ON ERROR`, and `error.resume.1` to `error.resume.7`, on `RESUME`:
  both are errors, by `error.trap.7` (user, 2026-12-26). The open question Q37 of `error.resume.6` went with them.
- `conv.num.2`, on a fraction that was made a `SINGLE` before it was stored in 16 bits or fewer: it is rounded once, by
  `conv.num.1` (`DECISIONS.md` 2026-12-18, Q17).
- `expr.type.8`, on the type an operator reported beside the one it computed in, and `expr.type.9`, on the one `^` reported: a
  value has one type, by `expr.type.2` (`DECISIONS.md` 2026-12-18, Q5).

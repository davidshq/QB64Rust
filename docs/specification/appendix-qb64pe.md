# Appendix B. Where the edition `qb64pe` differs

QB64Rust also compiles the edition `qb64pe`, the language of QB64pe 4.7.0. This page lists what a file of that edition
may do otherwise than this specification says, chapter by chapter, with the rule it differs from. It rules nothing.
Where QB64Rust itself differs from QB64pe is another list: [Coming from QB64pe](../reference/coming-from-qb64pe.md).

## Forms that `qb64pe` does not have

| Chapter | Only in `next` | Rules |
|---|---|---|
| 2 | Interpolated strings, `+=`, `-=` and `*=` | `source.token.4`, `assign.op.1` |
| 3 | `$EXTENSIONS` and `$STRINGS` lines. QB64Rust takes them in a `qb64pe` project too, QB64pe does not | `meta.set.3`, `meta.set.4` |
| 4 | Enums, lists, maps and shared records | `type.comp.2`, `type.comp.3`, `type.comp.7` |
| 5 | A value in a `DIM`, a first value in a `STATIC`, and a type after a constant's name | `decl.var.5`, `decl.scope.8`, `decl.const.5` |
| 6 | An enum's value in an interpolated string | `conv.text.2` |
| 8 | `_ANDALSO`, `_ORELSE` and `_NEGATE` in a constant expression | `const.form.3` |
| 9 | Several targets of one call, the first of them an element or an item too | `assign.many.1`, `assign.many.3` |
| 11 | A parameter whose `TYPE` stands below the procedure | `proc.param.3` |
| 10 | `FOR EACH`, and a counter that its `FOR` declares | `flow.each.1`, `flow.for.8` |
| 11 | `BYREF`, `RETURNS`, `RETURN` with a value, several results | `proc.copy.2`, `proc.def.4`, `proc.result.1` |
| 13 | Modules | `module.file.1` |

## The same text with another meaning

| Chapter | In `next` | In `qb64pe` | Rules |
|---|---|---|---|
| 2 | A source file is UTF-8 | It is code page 437, and read as bytes | `source.file.1` |
| 4 | A string holds UTF-8 | It holds code page 437: one byte is one character | `type.str.2` |
| 5 | A name that is not declared is an error | It is a new variable, or a new array of 0 to 10 | `decl.var.1` |
| 11 | An argument is a copy | A variable of the parameter's type is passed itself, so the procedure changes it | `proc.copy.1` |
| 12 | `DIM` with an upper bound one below the lower raises error 5, and the array has no elements | It raises error 5, and the array has those bounds | `array.make.10` |
| 14 | After an error in the condition of an `IF`, `WHILE` or `DO`, `RESUME NEXT` goes on after the block | It goes on inside the block | `error.resume.5` |
| 14 | `ERROR` above 255 raises error 5 | It raises that number, and 256 ends the program | `error.num.2` |

## Forms that `next` does not have

| Chapter | In `qb64pe` | In `next` | Rules |
|---|---|---|---|
| 2 | `ENUM`, `ENUMNAME`, `ENUMVALID`, `MODULE`, `EXPORT`, `IMPORT`, `REF`, `NEW` and `NOTHING` are names | They are reserved. `LIST` is a name, and is reserved in `qb64pe` | `source.name.3` |
| 3 | A `$IF` condition with parentheses or a name without a value: false | An error | `meta.cond.6`, `meta.cond.8` |
| 5 | A declaration without a type, and `DEFINT` and the like, which set its type by the first letter | Errors | `decl.var.4`, `decl.def.1`, `proc.def.4` |
| 10 | A label that nothing names | An error | `flow.jump.9` |
| 10 | A `GOTO` or a `RESUME label` into a block, and an `ON ERROR GOTO` or a `RUN` to a label in one | An error | `flow.jump.4` |
| 11 | `DECLARE SUB` and `DECLARE FUNCTION` | Errors. Nothing needs them | `proc.decl.1` |
| 11 | A SUB and a FUNCTION of one name | An error | `proc.def.3` |
| 11 | `END SUB` closing a FUNCTION, `END FUNCTION` closing a SUB | An error | `proc.def.9` |
| 14 | `ON TIMER(1) Tick 3` | An error. The argument stands in parentheses | `error.event.1` |
| 10 | `GOSUB`, `ON n GOSUB`, and `RETURN` to go back from one | Errors. A SUB takes their place | `flow.jump.6` |
| 10 | `RUN` in a procedure | An error | `flow.end.3` |
| 11 | `Greet "Ann"`, a call without parentheses | An error | `proc.call.1` |
| 12 | A whole array as a value in an expression: its first element | An error | `array.whole.3` |
| 14 | `RESUME` in a procedure | An error | `error.resume.4` |
| 14 | `ON TIMER(1) GOSUB label` | An error. A SUB takes the label's place | `error.event.2` |

The reference's chapter [Editions](../reference/chapters/editions.md) says how a project chooses its edition, and how it
turns one of these on or off alone.

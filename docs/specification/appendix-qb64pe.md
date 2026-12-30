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
| 7 | A `+` before any number: `PRINT +5` | `expr.form.1` |
| 8 | `_ANDALSO`, `_ORELSE` and `_NEGATE` in a constant expression | `const.form.3` |
| 9 | Several targets of one call, the first of them an element or an item too | `assign.many.1`, `assign.many.3` |
| 11 | A parameter whose `TYPE` stands below the procedure | `proc.param.3` |
| 10 | `FOR EACH`, and a variable that a `FOR` or `FOR EACH` line declares | `flow.each.1`, `flow.each.4`, `flow.for.8` |
| 11 | `BYREF REDIM` before an array parameter | `proc.copy.7` |
| 11 | `BYREF`, `RETURNS`, `RETURN` with a value, several results | `proc.copy.2`, `proc.def.4`, `proc.result.1` |
| 13 | Modules | `module.file.1` |

## The same text with another meaning

| Chapter | In `next` | In `qb64pe` | Rules |
|---|---|---|---|
| 2 | A source file is UTF-8 | It is code page 437, and read as bytes | `source.file.1` |
| 4 | A string holds UTF-8 | It holds code page 437: one byte is one character | `type.str.2` |
| 4 | A number written without a type takes it from the operand or the target beside it, and is a `DOUBLE` elsewhere | Its digits and the letter `E` give its type: 2.1 and 1E3 are `SINGLE`s | `type.lit.1`, `type.lit.2`, `expr.type.4` |
| 4 | `&HFFFF` is 65535 | It is -1: the digits are the bits of the narrowest type | `type.lit.3` |
| 5 | A name that is not declared is an error | It is a new variable, or a new array of 0 to 10 | `decl.var.1` |
| 5 | A variable that a `DIM` or `STATIC` declares in a block is known in that block | It is known to the end of the main module or the procedure | `decl.scope.1`, `decl.scope.9` |
| 5 | A `DIM` that runs again gives its variables their first values | It does nothing, or raises error 10 for a dynamic array | `decl.var.7` |
| 6 | A whole number that does not fit raises error 6 when it is stored | It keeps its lowest bits: 70000 is 4464 in an `INTEGER` | `conv.num.3` |
| 6 | A value too large for a `SINGLE` or a `DOUBLE` raises error 6 when it is stored | Infinity is stored | `conv.num.4` |
| 7 | `/` by 0 raises error 11, and an infinite result raises error 6 where it is used | They give infinity, or no number | `expr.val.3`, `expr.val.11` |
| 7 | Whole numbers compute in 64 bits, and a result that does not fit raises error 6 | They compute in 32 bits, or in 64 with a 64-bit operand, and wrap | `expr.type.3`, `expr.val.1` |
| 7 | Fractions compute in `DOUBLE`, and two `SINGLE`s in `SINGLE` | A whole number beside a `SINGLE` computes in `SINGLE`, and `/` of two whole numbers in `_FLOAT` | `expr.type.2` |
| 7 | A result prints in the type it was computed in | It may report another: `i ^ .5` prints 7 digits, `(i + 0) ^ .5` prints 16 | `expr.type.2` |
| 7 | Whole numbers compare by value | A negative number beside a wide unsigned one is read as a large one | `expr.type.2` |
| 7 | A comparison of a `SINGLE` with a `DOUBLE` is made in `DOUBLE` | It is made in `SINGLE` | `expr.type.4` |
| 7 | `_ANDALSO`, `_ORELSE` and `_NEGATE` take .4 as true | They round it to 0 first | `expr.type.7`, `expr.order.4` |
| 8 | `^` groups from the left: `CONST c = 2 ^ 3 ^ 2` is 64 | From the right: 512 | `const.val.1` |
| 8 | An operator computes as in a statement, `/` and `^` in `DOUBLE` | `/` and `^` compute in `_FLOAT`, and whole numbers in 64 bits, which wrap | `const.val.2` |
| 7 | A string in a variable is read where it stands: `s + G` has `s` as it was before `G` ran | It is read when the strings are joined, after `G` ran | `expr.order.3` |
| 9 | The indexes of the target are evaluated, and then the value | For a number stored in a member of an array's element, and for a record that a FUNCTION gives, the value is evaluated first | `assign.order.1` |
| 9 | The targets of a call with several results are evaluated before the call | After it, each before its store | `assign.many.2` |
| 10 | A `CASE` compares as the operators do | A fraction is first rounded to an integer selector's type: an `INTEGER` of 2 passes `CASE 1.6` | `flow.select.3` |
| 10 | The limit of a `FOR` is not rounded: `1 TO 2.6` runs for 1 and 2 | It is rounded for an integer counter: 1, 2 and 3 | `flow.for.3` |
| 10 | An exit code that a `LONG` does not hold raises error 6 | It keeps its lowest 32 bits: `SYSTEM 4294967299` ends with 3 | `flow.end.2` |
| 10 | A `FOR` that reaches the last value of its counter's type leaves it there | The counter wraps: after `250 TO 255` an `_UNSIGNED _BYTE` is 0 | `flow.for.6` |
| 10 | A `FOR` step of 0 raises error 5 | The loop runs without end | `flow.for.7` |
| 10 | After the last pass of a `FOR EACH` over an enum, the variable holds what the body left in it | It holds the last member | `flow.each.4` |
| 10 | The selector of a `SELECT` is evaluated once | A variable alone is read again at each test, and any other selector has one place for all calls of the procedure | `flow.select.4` |
| 11 | A parameter holds the value its argument had when its turn came | A FUNCTION called in a later argument may change a string, a record or an array first | `proc.call.5` |
| 12 | The indexes in `a(F) = b(G)` are evaluated once | For a record with a `STRING` in it, once for each part of the record | `array.whole.5` |
| 11 | An argument is a copy | A variable of the parameter's type is passed itself, so the procedure changes it | `proc.copy.1` |
| 12 | `DIM` with an upper bound one below the lower raises error 5, and the array has no elements | It raises error 5, and the array has those bounds | `array.make.10` |
| 12 | `DIM a()` declares an array that `REDIM` resizes | It declares a variable `a` | `array.make.2`, `decl.var.9` |
| 12 | `DIM a(n)` declares a fixed array, and `ERASE` keeps its bounds | The array is dynamic, and `ERASE` takes its elements away | `array.make.1`, `array.make.6` |
| 12 | A resize of an array whose element is passed `BYREF` raises error 10 | It is made, and the procedure's parameter names storage that is freed | `array.make.8` |
| 14 | `ERROR` above 255 raises error 5 | It raises that number, and 256 ends the program | `error.num.2` |

## Forms that `next` does not have

| Chapter | In `qb64pe` | In `next` | Rules |
|---|---|---|---|
| 2 | `ENUM`, `ENUMNAME`, `ENUMVALID`, `MODULE`, `EXPORT`, `IMPORT`, `REF`, `NEW` and `NOTHING` are names | They are reserved. `LIST` is a name, and is reserved in `qb64pe` | `source.name.3` |
| 3 | A `$IF` condition with parentheses or a name without a value: false | An error | `meta.cond.6`, `meta.cond.8` |
| 5 | A declaration without a type, and `DEFINT` and the like, which set its type by the first letter | Errors | `decl.var.4`, `decl.def.1`, `proc.def.4` |
| 3 | `'$DYNAMIC` and `'$STATIC` | Errors | `meta.set.1` |
| 5 | `DIM SHARED` and `COMMON` in a block | Errors | `decl.scope.10` |
| 4 | A number that its suffix's type does not hold: `&HFF%%` is -1 | An error | `type.lit.4` |
| 6 | A fraction stored in an integer, or as an index: it is rounded | An error | `conv.num.1` |
| 7 | `\`, `MOD`, `AND`, `OR`, `XOR`, `EQV`, `IMP` and `NOT` with a fraction: they round it | An error | `expr.type.2`, `expr.type.6` |
| 7 | Two `-` between an operator and a string: `"a" + - -"b"` | An error | `expr.form.2` |
| 8 | `CONST n% = 2.5`: the value is rounded. `CONST b%% = 200`: it keeps its lowest bits | Errors | `const.type.2` |
| 10 | A `FOR` with an integer counter and a fraction as its first value or step: rounded | An error | `flow.for.3` |
| 6 | A written number stored in a type that does not hold it: `i% = 70000` | An error | `conv.num.6` |
| 6 | A 32-bit color stored in a `LONG` | An error | `conv.num.7` |
| 10 | A label that nothing names | An error | `flow.jump.9` |
| 10 | A `GOTO` into a block, and a `RUN` to a label in one | An error | `flow.jump.4` |
| 11 | `DECLARE SUB` and `DECLARE FUNCTION` | Errors. Nothing needs them | `proc.decl.1` |
| 11 | A SUB and a FUNCTION of one name | An error | `proc.def.3` |
| 11 | `END SUB` closing a FUNCTION, `END FUNCTION` closing a SUB | An error | `proc.def.9` |
| 14 | `ON TIMER(1) Tick 3` | An error. The argument stands in parentheses | `error.event.1` |
| 10 | `GOSUB`, `ON n GOSUB`, and `RETURN` to go back from one | Errors. A SUB takes their place | `flow.jump.6` |
| 10 | `RUN` in a procedure | An error | `flow.end.3` |
| 11 | `Greet "Ann"`, a call without parentheses | An error | `proc.call.1` |
| 11 | An `_UNSIGNED LONG` array for a `LONG` array parameter, and the other way round | An error | `proc.copy.5` |
| 12 | `REDIM` of a static array: error 10 when it runs. `REDIM` of a new name: declares an array | Errors | `array.make.9` |
| 12 | A whole array as a value in an expression: its first element | An error | `array.whole.3` |
| 14 | `ON ERROR` and `RESUME` | Errors. A `TRY` block takes their place | `error.trap.7` |
| 14 | `ON TIMER(1) GOSUB label` | An error. A SUB takes the label's place | `error.event.2` |

The reference's chapter [Editions](../reference/chapters/editions.md) says how a project chooses its edition, and how it
turns one of these on or off alone.

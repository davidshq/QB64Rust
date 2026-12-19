# The QB64Rust language specification

This is the specification of the language of the edition `next`: a file built with `edition = "next"` and no
other setting. It says which programs are correct and what they do, without pointing at a compiler. A program
whose meaning this text and the compiler disagree on shows an error in one of them, and the error is fixed.

**It is not for learning the language.** It is terse and complete where a guide is friendly and selective. To learn
QB64Rust, read the [tutorial](../guide/tutorial/01-first-program.md). To look up one statement or function, read
the [language reference](../reference/README.md), which also covers the edition `qb64pe`.

The specification covers the core language: source text, types, declarations, expressions, statements, procedures
and modules. The library, the built-in statements and functions such as `LINE`, `OPEN` and `LEN`, is described on
the reference's pages, and the grammar names each such statement as a library statement.

## How it is written

Chapter 1 gives the notation. In short:

- The syntax is a grammar in EBNF. Every production is in [grammar.md](grammar.md), grouped by chapter, and each
  chapter shows the productions of its sections. A test holds the grammar to the compiler's parser.
- What the grammar cannot say is a numbered rule in plain English, such as `expr.prec.2`. Each rule names its source
  and a test, or says that it has no test. A rule's name is never used for another rule; the names of removed rules
  are in [retired.md](retired.md).
- A rule marked *open* describes what the compiler does today, while the behavior waits for a ruling. Its question,
  such as Q7, is in `docs\studies\67-language-specification.md` §7.

`tools\specification\specification.py` refreshes the grammar shown in the chapters and the lists below, and
checks the rules' names, sources and tests (`tools\specification\README.md`).

The specs under `openspec\specs\language\` stay the record of each feature and of what QB64pe does. Where one of them
and this text disagree about `next`, one of them has an error.

## Chapters

<!-- begin generated: chapters -->
| | Chapter | State |
|---|---|---|
| 1 | [Notation, conformance, editions](01-notation.md) | written |
| 2 | [Source text, lines, tokens, names](02-source-text.md) | written |
| 3 | [Metacommands and conditional compilation](03-metacommands.md) | written |
| 4 | [Types and values](04-types.md) | written |
| 5 | [Declarations and scope](05-declarations.md) | written |
| 6 | [Conversions](06-conversions.md) | written |
| 7 | [Expressions](07-expressions.md) | written |
| 8 | [Constant expressions](08-constant-expressions.md) | written |
| 9 | [Assignment](09-assignment.md) | written |
| 10 | [Control flow](10-control-flow.md) | written |
| 11 | [Procedures](11-procedures.md) | written |
| 12 | [Arrays, records, lists and maps](12-arrays-records-lists-maps.md) | written |
| 13 | [Modules](13-modules.md) | written |
| 14 | [Run-time errors](14-run-time-errors.md) | written |
| A | [The grammar](grammar.md) | the whole core language |
| B | [Where the edition `qb64pe` differs](appendix-qb64pe.md) | written |
| C | What is not fixed | the list below |
<!-- end generated -->

The library has no chapter. The [language reference](../reference/README.md) describes its statements and functions,
by area: [files](../reference/chapters/file-io.md), [the screen](../reference/chapters/screen-output.md),
[images](../reference/chapters/images.md), [the keyboard](../reference/chapters/keyboard.md),
[the mouse](../reference/chapters/mouse.md), [sound](../reference/chapters/sound.md), and others.

## What is not fixed

Appendix C: each rule that leaves something to the platform or to the implementation, or calls it undefined.

<!-- begin generated: notfixed -->
- `meta.set.7`, in [03-metacommands.md](03-metacommands.md): What a statement below `$CHECKING:OFF` does with an index outside its array's bounds, or with a memory block that does not hold the place it names, is undefined.
- `type.num.5`, in [04-types.md](04-types.md): An `_OFFSET` holds a memory address. Its size is implementation-defined: 8 bytes on Windows, Linux and macOS, and 4 on the wasm target.
- `type.num.6`, in [04-types.md](04-types.md): The precision of a `_FLOAT` is implementation-defined. It has at least the precision of a `DOUBLE`. On x86-64 Windows and Linux it is the 80-bit format of the x87, stored in 32 bytes.
- `type.str.6`, in [04-types.md](04-types.md): The longest string is implementation-defined. QB64Rust's limit is 2147483647 bytes. A longer one raises error 5.
- `type.comp.6`, in [04-types.md](04-types.md): A record is stored without gaps between its members, in their order. How a member `STRING`, list, map or `_DYNAMIC` array is stored in it is implementation-defined.
- `conv.num.5`, in [06-conversions.md](06-conversions.md): What a floating-point value beyond the range of `_INTEGER64` gives as an integer is implementation-defined. On x86-64 Windows, 1D+30 gives 0 in a `LONG` and an `INTEGER`, and -9223372036854775808 in an `_INTEGER64`.
- `expr.form.3`, in [07-expressions.md](07-expressions.md): An implementation may limit how deep an expression nests. QB64Rust's limit is 1,000 levels. A chain such as `a + b + c` nests one level for each operator.
- `expr.val.11`, in [07-expressions.md](07-expressions.md): Where `expr.type.2` rounds a floating-point operand that is beyond the range of `_INTEGER64`, the result is implementation-defined. On x86-64 Windows, with `d` at 1D+30, `d \ 1` gives -9223372036854775808 and `d AND 1` gives 0. No error is raised.
- `expr.val.12`, in [07-expressions.md](07-expressions.md): The text that `PRINT` writes for infinity and NaN is implementation-defined.
- `flow.jump.8`, in [10-control-flow.md](10-control-flow.md): A jump into a `FOR` whose header has not run leaves the limit and the step at what an earlier run of that loop set. Without one, the result is implementation-defined.
- `flow.end.5`, in [10-control-flow.md](10-control-flow.md): How much of `n` an exit code keeps is implementation-defined: 32 bits on Windows, 8 on Linux and macOS.
- `proc.def.8`, in [11-procedures.md](11-procedures.md): How deep calls may nest is implementation-defined. When the stack is full, the program ends with the message "Out of stack space".
- `proc.decl.5`, in [11-procedures.md](11-procedures.md): What a C function does is undefined here. Where a library's file is looked for is implementation-defined; the reference's page [`DECLARE LIBRARY`](../reference/entries/declare-library.md) says where.
- `array.make.11`, in [12-arrays-records-lists-maps.md](12-arrays-records-lists-maps.md): How many elements fit in memory is implementation-defined. A `DIM` or `REDIM` of more ends the program with the message "Out of memory", which `ON ERROR` does not trap.
- `array.ref.14`, in [12-arrays-records-lists-maps.md](12-arrays-records-lists-maps.md): When a record that cannot be reached is freed is implementation-defined. After an error whose handler ends with `RESUME label`, the records that the variables of a procedure left so refer to are kept until the program ends.
- `error.event.6`, in [14-run-time-errors.md](14-run-time-errors.md): Between which two statements an event is noticed is implementation-defined, and so is how exact a timer is.
<!-- end generated -->

## Open rules

<!-- begin generated: open -->
- `const.form.5` (open: Q1), in [08-constant-expressions.md](08-constant-expressions.md)
- `expr.form.1` (open: Q1), in [07-expressions.md](07-expressions.md)
- `expr.form.2` (open: Q2), in [07-expressions.md](07-expressions.md)
- `expr.type.2` (open: Q3), in [07-expressions.md](07-expressions.md)
- `expr.type.4` (open: Q4), in [07-expressions.md](07-expressions.md)
- `expr.type.8` (open: Q5), in [07-expressions.md](07-expressions.md)
- `expr.order.3` (open: Q6), in [07-expressions.md](07-expressions.md)
- `proc.call.5` (open: Q6), in [11-procedures.md](11-procedures.md)
- `conv.num.4` (open: Q7), in [06-conversions.md](06-conversions.md)
- `expr.val.3` (open: Q7), in [07-expressions.md](07-expressions.md)
- `conv.num.5` (open: Q8), in [06-conversions.md](06-conversions.md)
- `expr.val.11` (open: Q8), in [07-expressions.md](07-expressions.md)
- `const.val.1` (open: Q9), in [08-constant-expressions.md](08-constant-expressions.md)
- `const.val.2` (open: Q9), in [08-constant-expressions.md](08-constant-expressions.md)
- `expr.prec.2` (open: Q9), in [07-expressions.md](07-expressions.md)
- `conv.num.3` (open: Q10), in [06-conversions.md](06-conversions.md)
- `expr.val.1` (open: Q10), in [07-expressions.md](07-expressions.md)
- `conv.num.1` (open: Q11), in [06-conversions.md](06-conversions.md)
- `meta.cond.6` (open: Q12), in [03-metacommands.md](03-metacommands.md)
- `meta.cond.8` (open: Q12), in [03-metacommands.md](03-metacommands.md)
- `decl.var.7` (open: Q13), in [05-declarations.md](05-declarations.md)
- `decl.def.1` (open: Q14), in [05-declarations.md](05-declarations.md)
- `decl.var.4` (open: Q14), in [05-declarations.md](05-declarations.md)
- `proc.def.4` (open: Q14), in [11-procedures.md](11-procedures.md)
- `decl.scope.1` (open: Q15), in [05-declarations.md](05-declarations.md)
- `decl.var.6` (open: Q16), in [05-declarations.md](05-declarations.md)
- `conv.num.2` (open: Q17), in [06-conversions.md](06-conversions.md)
- `conv.cond.1` (open: Q18), in [06-conversions.md](06-conversions.md)
- `conv.text.2` (open: Q19), in [06-conversions.md](06-conversions.md)
- `const.form.3` (open: Q20), in [08-constant-expressions.md](08-constant-expressions.md)
- `assign.order.1` (open: Q21), in [09-assignment.md](09-assignment.md)
- `assign.order.2` (open: Q21), in [09-assignment.md](09-assignment.md)
- `assign.many.3` (open: Q22), in [09-assignment.md](09-assignment.md)
- `flow.select.3` (open: Q23), in [10-control-flow.md](10-control-flow.md)
- `flow.select.4` (open: Q24), in [10-control-flow.md](10-control-flow.md)
- `flow.for.3` (open: Q25), in [10-control-flow.md](10-control-flow.md)
- `flow.for.7` (open: Q25), in [10-control-flow.md](10-control-flow.md)
- `flow.each.4` (open: Q26), in [10-control-flow.md](10-control-flow.md)
- `flow.jump.4` (open: Q27), in [10-control-flow.md](10-control-flow.md)
- `flow.jump.8` (open: Q27), in [10-control-flow.md](10-control-flow.md)
- `type.lit.3` (open: Q28), in [04-types.md](04-types.md)
- `proc.decl.1` (open: Q29), in [11-procedures.md](11-procedures.md)
- `proc.def.3` (open: Q30), in [11-procedures.md](11-procedures.md)
- `proc.param.3` (open: Q31), in [11-procedures.md](11-procedures.md)
- `proc.copy.5` (open: Q32), in [11-procedures.md](11-procedures.md)
- `array.part.8` (open: Q33), in [12-arrays-records-lists-maps.md](12-arrays-records-lists-maps.md)
- `array.whole.5` (open: Q34), in [12-arrays-records-lists-maps.md](12-arrays-records-lists-maps.md)
- `array.make.1` (open: Q35), in [12-arrays-records-lists-maps.md](12-arrays-records-lists-maps.md)
- `array.make.2` (open: Q35), in [12-arrays-records-lists-maps.md](12-arrays-records-lists-maps.md)
- `array.make.8` (open: Q35), in [12-arrays-records-lists-maps.md](12-arrays-records-lists-maps.md)
- `array.make.9` (open: Q35), in [12-arrays-records-lists-maps.md](12-arrays-records-lists-maps.md)
- `error.stmt.1` (open: Q36), in [14-run-time-errors.md](14-run-time-errors.md)
- `error.stmt.2` (open: Q36), in [14-run-time-errors.md](14-run-time-errors.md)
- `error.resume.6` (open: Q37), in [14-run-time-errors.md](14-run-time-errors.md)
- `error.event.1` (open: Q38), in [14-run-time-errors.md](14-run-time-errors.md)
<!-- end generated -->

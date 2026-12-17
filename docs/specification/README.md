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

`tools\specification\specification.py` refreshes the grammar shown in the chapters and the two lists below, and
checks the rules' names, sources and tests (`tools\specification\README.md`).

## Where the chapters are not written

The list below shows which of the 14 chapters are written. For a subject of a chapter that is not written, the language reference and
the specs under `openspec\specs\language\` describe the language. The specs stay the record of each feature and of
what QB64pe does; where one of them and this text disagree about `next`, one of them has an error.

## Chapters

<!-- begin generated: chapters -->
| | Chapter | State |
|---|---|---|
| 1 | [Notation, conformance, editions](01-notation.md) | written |
| 2 | [Source text, lines, tokens, names](02-source-text.md) | written |
| 3 | Metacommands and conditional compilation | planned, not written |
| 4 | Types and values | planned, not written |
| 5 | Declarations and scope | planned, not written |
| 6 | Conversions | planned, not written |
| 7 | [Expressions](07-expressions.md) | written |
| 8 | Constant expressions | planned, not written |
| 9 | Assignment | planned, not written |
| 10 | Control flow | planned, not written |
| 11 | Procedures | planned, not written |
| 12 | Arrays, records, lists and maps | planned, not written |
| 13 | Modules | planned, not written |
| 14 | Run-time errors | planned, not written |
| | [The grammar](grammar.md) | the whole core language |
<!-- end generated -->

## Open rules

<!-- begin generated: open -->
- `expr.form.1` (open: Q1), in [07-expressions.md](07-expressions.md)
- `expr.form.2` (open: Q2), in [07-expressions.md](07-expressions.md)
- `expr.type.2` (open: Q3), in [07-expressions.md](07-expressions.md)
- `expr.type.4` (open: Q4), in [07-expressions.md](07-expressions.md)
- `expr.type.8` (open: Q5), in [07-expressions.md](07-expressions.md)
- `expr.order.3` (open: Q6), in [07-expressions.md](07-expressions.md)
- `expr.val.3` (open: Q7), in [07-expressions.md](07-expressions.md)
- `expr.val.11` (open: Q8), in [07-expressions.md](07-expressions.md)
- `expr.prec.2` (open: Q9), in [07-expressions.md](07-expressions.md)
- `expr.val.1` (open: Q10), in [07-expressions.md](07-expressions.md)
<!-- end generated -->

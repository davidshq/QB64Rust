# 1. Notation, conformance, editions

This chapter says how the specification is written, what a conforming implementation does, and which language it
describes.

## 1.1 The grammar

The syntax is written in EBNF, in the form the Go specification uses:

| Notation | Meaning |
|---|---|
| `Name = … .` | A production: `Name` stands for what follows `=`, up to the `.` |
| `a b` | `a`, then `b` |
| `a \| b` | `a` or `b` |
| `[ a ]` | `a` or nothing |
| `{ a }` | `a` any number of times, none too |
| `( a )` | `a`, grouped |
| `"PRINT"`, `"<="` | The word or the signs written between the quotes |

A name that starts with a capital letter, such as `Expression`, is a production over tokens. A name in lower case,
such as `number`, is a token, defined over characters. The specification adds two things to Go's form:

- A quoted word matches in any case of letters: `"print"`, `"Print"` and `"PRINT"` are the same word.
- A token may be described in words between `<` and `>` where characters cannot say it, such as `<any character but a
  line end>`. The grammar's test knows each such description by its words.

Between two tokens there may be blanks, a line continuation and, at the end of a line, a comment
(chapter 2). The productions over tokens leave them out. A line end is a token: it separates statements.

The grammar is in [grammar.md](grammar.md). A chapter shows the productions of each section under its heading
Syntax, copied from there. Where the grammar accepts a program and a rule says that the program is an error, the
rule holds.

The grammar may be ambiguous. `a(1)` is an element of an array or a call of a function, and only the declarations
tell which. The rules say how such a text is read.

## 1.2 Rules

What the grammar cannot say is written as numbered rules. A rule has a name of three parts: the chapter's word, the
section's word and a number, such as `expr.prec.2`. The name of a rule is never given to another rule, also after
the rule is removed; [retired.md](retired.md) lists the names no longer used.

Each section of a chapter puts its rules under these headings, in this order, and leaves out those it does not
need:

| Heading | What it holds |
|---|---|
| Syntax | The section's productions, from the grammar |
| Examples | Programs or lines that show the rules. They rule nothing |
| Semantics | What the compiler must reject, and what a program does |
| Exceptions | Each run-time error the section's constructs raise, with its number |
| Not fixed | What is implementation-defined or undefined |
| Remarks | Notes that rule nothing: history, reasons, other languages |

A rule may be marked *open*: the behavior waits for a ruling, and the rule says what the compiler does today. The
mark names the question, such as `(open: Q7)`, of `docs\studies\67-language-specification.md` §7. The first page lists
the open rules.

## 1.3 Errors and what is not fixed

Three words say what a program may not rely on:

| Word | Meaning |
|---|---|
| error | The compiler rejects the program, or a numbered run-time error is raised (chapter 14). A rule says which |
| implementation-defined | The result may differ by platform. The rule says what each platform gives |
| undefined | Anything may happen. Only for words that reach memory directly, such as `_MEMPUT` outside its block |

A run-time error may be taken by a `TRY` block (chapter 14). An error the compiler reports stops the build: the
program does not run.

## 1.4 Conformance

A conforming implementation:

1. builds every program that the grammar accepts and that no rule calls an error;
2. rejects at compile time every program that the grammar does not accept, or that a rule calls an error of the
   compiler, and names the line;
3. raises at run time each error that a rule names under Exceptions, with its number;
4. gives each program the result that the rules give it;
5. says, for each implementation-defined behavior, what it gives.

A conforming program is one that the grammar accepts, that no rule calls an error, and whose result relies on no
undefined behavior. A program that relies on an implementation-defined behavior conforms, but may give another
result on another platform.

The library's statements and functions are described in the language reference, not here. A conforming
implementation of the core language may lack some of them, and then rejects a program that uses one.

## 1.5 Editions

QB64Rust compiles two languages. The edition `qb64pe` is QB64pe 4.7.0's language, and the default; its judge is what
`qb64pe.exe` 4.7.0 does. The edition `next` is the modern language, and this specification describes it. A project
names its edition in `qb64rust.toml`; the reference's chapter [Editions](../reference/chapters/editions.md) says how.

### Semantics

- `notation.edition.1` A file of the edition `next` is built with every fix on, the extension group `QB64RUST` on,
  its source read as UTF-8, its strings in UTF-8, and declared variables on.
  <!-- src: compiler/editions "What the next edition turns on" -->
  <!-- test: crates\driver\tests\it\editions.rs -->
- `notation.edition.2` The group `QB64RUST` holds the features `ENUM`, `MODULES`, `COLLECTIONS`, `CALLPARENS`,
  `DIMINIT`, `OPASSIGN`, `INTERPOLATION`, `RETURNVALUE`, `PARAMS`, `REFTYPES` and `TRYCATCH`.
  <!-- src: compiler/extensions "Named features and groups" -->
  <!-- test: crates\driver\tests\it\extensions.rs -->
- `notation.edition.3` With declared variables on, the program is checked as if its main file began with
  `OPTION _EXPLICIT`: a variable used before it is declared is an error, in an included file too.
  <!-- src: compiler/editions "What the next edition turns on" -->
  <!-- test: crates\driver\tests\it\editions.rs -->
- `notation.edition.4` A named label that no statement names is an error, in an included file too. A line number
  that nothing names is not.
  <!-- src: compiler/editions "What the next edition turns on" -->
  <!-- test: crates\driver\tests\it\editions.rs -->

### Remarks

A setting of the project, or a file's `$EXTENSIONS` line, may turn one of these off (the reference's chapter on
editions). A file built so is outside this specification. What `next` turns on may grow with each release; the
specification grows with it.

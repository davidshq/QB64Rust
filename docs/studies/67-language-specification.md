# 67. A language specification for QB64Rust

**Status:** open (user, 2026-12-17: "yes, write it up as a study with the sample chapter"). Written by Claude.
Nothing here is decided; §9 holds the questions.

**Question:** what would it take to build a language specification for QB64Rust?

**Answer:** mostly arranging what exists, and filling gaps that only show when a chapter is written. The
specification should describe the edition `next`. A sample chapter, on expressions, is in §6. Writing it found five
rules that no requirement in `openspec\specs\` states, and eleven behaviors of `next` that deserve a ruling (§7).

## 1. Why, and for which language

A specification says what a program means without pointing at a compiler. The two editions need it differently:

- **`qb64pe`** has a judge already. A program means what `qb64pe.exe` 4.7.0 makes of it, and the recorded outputs
  hold that. A specification would restate it, quirk by quirk.
- **`next`** has no judge but our own compiler. If the compiler is wrong, nothing outside it says so.
  `..\basic-renaissance`, study 01 §3.5, calls this "the main correctness risk of the whole idea".

So the specification is of `next`. An appendix would list where `qb64pe` differs.

## 2. Which BASICs have one

| Language | Document | What it holds | State |
|---|---|---|---|
| VBA | [MS-VBAL] [1] | Syntax, static semantics, run-time semantics | Maintained: revision 3.0 of 18 August 2026 (`..\basic-renaissance`, study 17) |
| Visual Basic .NET | Visual Basic language specification [2] | "A complete language description", with a lexical and a syntactic grammar | Covers Visual Basic 11 |
| Minimal BASIC | ECMA-55, 1978 [6], and ANSI X3.60-1978 | A small BASIC: each section has a syntax, semantics and exceptions | Withdrawn; free to read |
| Full BASIC | ISO/IEC 10279:1991, from ANSI X3.113-1987 | The language of the ANSI standard | Current; confirmed in 2024 (`..\basic-renaissance`, study 13) |

VBA is therefore not the only one. It is the nearest to us: a maintained specification of a Microsoft BASIC.
QuickBASIC 4.5 and QB64pe have manuals and a wiki. `someday\tools.md` notes that QB64 has no written grammar.

Three documents are useful as models:

- **ECMA-55** [6], the standard for Minimal BASIC: 41 scanned pages. Its sections on the language share six parts:
  general description, syntax, examples, semantics, exceptions and remarks. It also says what a conforming
  implementation must do, and lists the implementation-defined features.
- **Go** [3]: one page for the whole language, its syntax in a variant of EBNF, and a stated language version.
- **Rust's FLS** [4]: every chapter has the same parts, which are syntax, legality rules, dynamic semantics,
  undefined behavior, implementation requirements and examples. Ferrous Systems wrote it to describe an existing
  compiler, and the Rust Project adopted it in 2025 [5]. That is our situation too.

## 3. What exists

Counted on 2026-12-17.

| Source | Size | Use for a specification |
|---|---|---|
| `openspec\specs\language\` | 41 specs, 555 requirements, 2,080 scenarios, about 130,000 words | The rules. They are grouped by feature, and describe both editions |
| `docs\reference\` | 414 word pages, 48 chapters; every rule names its source | The explanations, and the table of operator precedence |
| `crates\syntax\src\parser\` | 16 files | The only complete definition of the syntax |
| `tests\` | 6,580 `.bas` files, of which 166 have a `$EXTENSIONS` line | Evidence. Nearly all of it is for the `qb64pe` edition |

The last row matters most. Our test base is large, but little of it tests what is new in `next`.

## 4. What is missing

1. **A grammar.** The syntax exists as parser code, and as a form on each word's page.
2. **One order.** A reader should meet types before conversions, and conversions before expressions.
3. **A border between language and library.** `FOR` is language. `_SNDOPEN` is library.
4. **A name for what is not fixed.** Today a rule may say "as the old compiler does", or say nothing.
5. **Rule numbers**, so that a test can name the rule it checks, and a tool can list rules with no test.

## 5. The design

**Place.** `docs\specification\`, one file per chapter, published on the website beside the reference.

**The parts of a section.** The sample in §6 follows the FLS. ECMA-55's parts are the better choice for a BASIC: they
are plainer words, and *Exceptions* gives each run-time error one place. The parts used in §6 are *Syntax*, *Legality
rules* (what the compiler must reject), *Dynamic semantics* (what happens at run time), *Not fixed*, and *Examples*.
Examples explain and do not rule.

**Words for what is not fixed:**

| Word | Meaning |
|---|---|
| error | The program is rejected, or a numbered run-time error is raised |
| implementation-defined | The result may differ by platform. The specification says what each platform gives |
| undefined | Anything may happen. Only for memory words such as `_MEMPUT` outside a block |

**Rule numbers.** Each rule has a name such as `expr.prec.2`. A name is never reused. A comment under the rule names
its source, as the reference's pages do.

**The grammar.** Written in Go's form of EBNF, which is short and has no tool behind it to learn. A test reads the
productions from the chapters, and checks them over the `next` programs: what the grammar accepts, the parser
accepts. Broken copies of those programs check the other direction. The tree-sitter grammar of `someday\tools.md`
should start from this one, so that there is one grammar to keep true.

**Beside `openspec\specs\`.** Two documents that state the same rules can disagree. Three ways were weighed:

| | Way | For | Against |
|---|---|---|---|
| A | The specification replaces the language specs | One text | The specs also hold QB64pe's measured details, and OpenSpec's changes are written against them |
| B | The specification is written by hand, and a check ties each rule to its source and a test | Readable; the reference already works so (`reference.py --check`) | A change to the language edits two texts |
| C | The specification is generated from the specs | No second text | The requirements are not written to be read in order. §6 could not have been generated |

**B is advised.** For `next`, the specification rules where the two disagree. The specs stay the record of how each
feature was built and what QB64pe does.

**The check** would be a step beside `reference`. It fails when a rule's source does not exist, when a rule number is
used twice, or when a rule has no test and is not marked as having none.

### Table of contents

The core, 14 chapters:

| | Chapter | Main sources in `openspec\specs\` |
|---|---|---|
| 1 | Notation, conformance, editions | `compiler\editions`, `compiler\extensions` |
| 2 | Source text, lines, tokens, names | `compiler\source-encoding`, `compiler\pipeline`; the lexer |
| 3 | Metacommands and conditional compilation | `compiler\pipeline` |
| 4 | Types and values | `numeric-semantics`, `unicode-strings`, `fixed-length-strings`, `enums` |
| 5 | Declarations and scope | `arrays-and-types`, `default-types`, `constants` |
| 6 | Conversions | `numeric-semantics` |
| 7 | Expressions (§6 here) | `numeric-semantics`, `evaluation-order`, `string-interpolation` |
| 8 | Constant expressions | `constants` |
| 9 | Assignment | `compound-assignment`, `numeric-semantics` |
| 10 | Control flow | `control-flow` |
| 11 | Procedures | `procedures` |
| 12 | Arrays, records, lists and maps | `arrays-and-types`, `collections` |
| 13 | Modules | `modules` |
| 14 | Run-time errors | `error-handling`, `run-time-checks` |

After them: **the library**, which points at the reference's pages for files, the screen, sound, input and the rest;
**appendix A**, the collected grammar; **appendix B**, where the edition `qb64pe` differs; and **appendix C**, every
implementation-defined behavior.

`REF TYPE` (`studies\65`) gets its section when it is built.

## 6. The sample chapter

This is a draft of chapter 7 for the edition `next`, as the compiler behaves today. A rule marked **(Q*n*)** is one
that §7 puts up for a ruling. A rule marked **(gap)** is stated by no requirement in `openspec\specs\`. Left for their
own chapters: literals, names, calls, member access, lists and interpolated strings (syntax shown, meaning not), and
operands of the types `_OFFSET` and `_BIT`.

---

### 7. Expressions

An expression computes a value. Every expression has a type, known when compiling.

#### 7.1 Form

**Syntax**

```ebnf
Expression     = Operand { BinaryOperator Operand } .
Operand        = { PrefixOperator } Primary .
PrefixOperator = "-" | "NOT" | "_NEGATE" .
BinaryOperator = "^" | "*" | "/" | "\" | "MOD" | "+" | "-"
               | "=" | "<>" | "<" | ">" | "<=" | ">="
               | "AND" | "OR" | "XOR" | "EQV" | "IMP" | "_ANDALSO" | "_ORELSE" .
Primary        = PrimaryStart { "." Name [ Arguments ] | "[" Expression "]" } .
PrimaryStart   = Literal | InterpolatedString | ListLiteral
               | Name [ Arguments ] | "(" Expression ")" .
```

**Legality rules**

- `expr.form.1` There is no prefix `+`. `PRINT +5` and `5 * +3` are errors. **(gap, Q1)**
- `expr.form.2` A `+` directly after a `+` or a `-` is allowed and has no effect: `5 + +3` is 8 and `5 - +3` is 2.
  **(gap, Q1)**
- `expr.form.3` Two `-` directly after a binary operator have no effect, whatever the operand's type: `5 * - -3` is
  15, and `"a" + - -"b"` is `"ab"`. **(gap, Q2)**
- `expr.form.4` `_NEGATE` may not directly follow `^`.

**Not fixed**

- `expr.form.5` An implementation may limit how deep an expression nests. QB64Rust's limit is 1,000 levels. A chain
  such as `a + b + c` nests one level for each operator.

#### 7.2 Precedence

**Legality rules**

- `expr.prec.1` The operators bind in this order, the tightest first. **(gap)**

  | Level | Operators |
  |---|---|
  | 1 | `^` |
  | 2 | prefix `-` |
  | 3 | `*` `/` |
  | 4 | `\` |
  | 5 | `MOD` |
  | 6 | `+` `-` |
  | 7 | `=` `<>` `<` `>` `<=` `>=` |
  | 8 | `NOT` |
  | 9 | `_NEGATE` |
  | 10 | `AND` |
  | 11 | `OR` |
  | 12 | `XOR` |
  | 13 | `EQV` |
  | 14 | `IMP` |
  | 15 | `_ANDALSO` |
  | 16 | `_ORELSE` |

- `expr.prec.2` Binary operators of one level group from the left. `2 ^ 3 ^ 2` is `(2 ^ 3) ^ 2`, 64. `3 > 2 > 1` is
  `(3 > 2) > 1`, 0.
- `expr.prec.3` A prefix operator's operand reaches as far right as operators of its own level or tighter go, also
  when the prefix operator stands to the right of a tighter binary operator. So `-2 ^ 2` is `-(2 ^ 2)`, -4, and
  `2 * NOT 1 + 3` is `2 * (NOT (1 + 3))`, -10. **(gap)**
- `expr.prec.4` Exception: a `-` that is the right operand of `^` takes only what follows up to the next operator
  other than `^`, and so does a `NOT` after that `-`. `2 ^ -3 * 4` is `(2 ^ (-3)) * 4`, .5. `2 ^ -NOT 1 + 3` is
  `(2 ^ (-(NOT 1))) + 3`, 7. **(gap)**

#### 7.3 Types of operands

**Legality rules**

- `expr.type.1` With two strings, `+` joins them, and the six comparisons compare them. Every other operator with a
  string operand is an error. So is a string with a number. **(gap for `+`)**
- `expr.type.2` With numbers, the operator computes in one type, the *computing type*, to which both operands are
  first converted:

  | Operator | Operands | Computing type |
  |---|---|---|
  | `+` `-` `*` | both integers | `expr.type.3` |
  | `+` `-` `*` | one or both floating-point | The widest floating-point type among them; an integer's width does not count **(gap, Q3)** |
  | `/` | both integers | `_FLOAT` |
  | `/` | one or both floating-point | The widest floating-point type among them |
  | `^` | any | `_FLOAT` |
  | `\` `MOD` `AND` `OR` `XOR` `_ANDALSO` `_ORELSE` | any | `expr.type.3`, with a floating-point operand first rounded to `_INTEGER64` |
  | comparisons | both floating-point | The *narrower* of the two types **(Q4)** |
  | comparisons | otherwise | As for `+` |

- `expr.type.3` For two integers the computing type is the first of these that fits: `_UNSIGNED _INTEGER64` if either
  operand has that type; `_INTEGER64` if either has that type; `_UNSIGNED LONG` if either has that type; else `LONG`.
- `expr.type.4` `EQV` and `IMP` work as `AND` does, but first complement the left operand in its own width, or in 32
  bits if it is narrower.
- `expr.type.5` A prefix operator computes in its operand's type, or in `LONG` if that is an integer type of fewer
  than 32 bits. `NOT` and `_NEGATE` first round a floating-point operand to `_INTEGER64`.
- `expr.type.6` A comparison has the type `LONG`.
- `expr.type.7` Every other operator with an integer result *reports* the type `_INTEGER64`, or `_UNSIGNED
  _INTEGER64` when its operands are all unsigned and one has 64 bits. The reported type decides how the value prints
  and what an operation around it gives, but not how wide the operation computes. **(Q5)**
- `expr.type.8` The result of `^` reports the widest of its operands' types, where an integer of up to 16 bits counts
  as `SINGLE`, one of 32 bits as `DOUBLE` and a wider one as `_FLOAT`.

#### 7.4 Order of evaluation

**Dynamic semantics**

- `expr.order.1` The left operand is evaluated before the right one.
- `expr.order.2` A number in a variable is read in that order: if `n` is 1 and `F` sets `n` to 10 and gives 0, then
  `n + F` is 1.
- `expr.order.3` A string in a variable is read when the strings are joined, after both operands are evaluated: if
  `s` is `"old"` and `G` sets `s` to `"new"` and gives `""`, then `s + G` is `"new"`. **(Q6)**
- `expr.order.4` The right operand of `_ANDALSO` is not evaluated when the left one is 0, nor that of `_ORELSE` when
  the left one is not 0. The left one is rounded first, so `0.4 _ANDALSO F` does not call `F`.

#### 7.5 Results

**Dynamic semantics**

- `expr.val.1` `+`, `-` and `*` on integers wrap in two's complement. No error is raised. With `x` a `LONG` holding
  2147483647, `x + 1` is -2147483648. **(Q10)**
- `expr.val.2` `\` divides and drops the fraction, so `-7 \ 2` is -3. `MOD` gives the remainder with the sign of the
  left operand, so `-7 MOD 3` is -1.
- `expr.val.3` A right operand of 0 raises error 11 in `\` and `MOD`. If the program goes on, the result is 0.
- `expr.val.4` The smallest value of a signed computing type divided by -1 raises error 6 with `\`, and gives 0 with `MOD`.
- `expr.val.5` `/` by 0 raises no error. It gives infinity with the sign of the left operand, and 0 / 0 gives NaN.
  **(gap, Q7)**
- `expr.val.6` `^` with a negative left operand and a right one that is not whole raises error 5. So does 0 to a
  negative power.
- `expr.val.7` Wherever a rule rounds, it rounds to the nearest integer, and a half to the even one.
- `expr.val.8` `NOT`, `AND`, `OR`, `XOR`, `EQV` and `IMP` work on each bit. `a IMP b` is `(NOT a) OR b`.
- `expr.val.9` A comparison, `_ANDALSO` and `_ORELSE` give -1 for true and 0 for false. `_NEGATE` gives -1 for 0, and
  0 for any other value.
- `expr.val.10` Strings compare byte by byte. A string that starts a longer one is the smaller.

**Not fixed**

- `expr.val.11` Where `expr.type.2` rounds a floating-point operand that is beyond the range of `_INTEGER64`, the
  result is implementation-defined. On x86-64 Windows, with `d` at 1D+30, `d \ 1` gives -9223372036854775808 and
  `d AND 1` gives 0. No error is raised. **(gap, Q8)**
- `expr.val.12` The text `PRINT` writes for infinity and NaN is implementation-defined. Windows writes `inf` and
  `-nan(ind)`.

**Examples**

```qb64
PRINT 7 \ 2 * 2          ' 1: the same as 7 \ (2 * 2)
PRINT NOT 1 = 2          ' -1: the same as NOT (1 = 2)
PRINT 1 / 3              ' .3333333333333333
PRINT "ab" < "abc"       ' -1
```

---

**How it was checked.** The rules come from the specs named in the table of contents, from `parser\expr.rs` and from
`sema`'s `check\ops.rs`. Four scratch programs in the edition `next` and nine one-line programs were built with
QB64Rust 0.8.0 on Windows on 2026-12-17. For 25 of the 27 lines of the first program the expected values were written
before the run, and all 25 matched. The programs are not kept. The limit in `expr.form.5` was read in the
code and not run. Nothing was run on Linux or the wasm target.

## 7. What writing it showed

**Five subjects have no requirement in the specs:** precedence (the reference has the table, with the parser as its
source); where the signs `+` and `-` may stand; that `+` joins strings at run time; the type of an integer with a
floating-point number; and `/` by 0 together with a floating-point operand beyond `_INTEGER64`. The compiler does
something sensible to describe in each case, but nobody wrote down what.

**Eleven behaviors that `next` has because QB64pe has them.** `next` is free of QB64pe (`AGENTS.md` working rule 20), so
each is a question of what a modern BASIC should do. They were weighed by Kemeny and Kurtz's design rules
(`..\basic-renaissance`, study 04) and by the two ECMA standards for BASIC [6][7], and compared with other languages
(below the table). The last column is Claude's advice.

| | Behavior today | What BASIC's principles say | Advice |
|---|---|---|---|
| Q1 | `PRINT +5` is an error, but `5 + +3` is 8 | Both standards allow a sign, `+` or `-`, at the start of a numeric expression | Allow a prefix `+` on numbers everywhere |
| Q2 | `"a" + - -"b"` is `"ab"` | Clear errors (rule 5). It can only be a slip | An error: `-` needs a number |
| Q3 | `LONG` + `SINGLE` computes in `SINGLE`: 16777217 + 0 in a `SINGLE` prints 1.677722E+07 | "A number is a number is a number" (rule 7). The user should not have to know how many bits a `SINGLE` keeps | Compute in `DOUBLE` whenever one operand is `SINGLE` or `DOUBLE`. `SINGLE` is then a way to store a number, not to compute |
| Q4 | Two floating-point types compare at the narrower one. `s = 2.1` is true for a `SINGLE`, but so is `d = 2.1` for a `DOUBLE` holding 2.10000001. A `SINGLE` can equal two `DOUBLE`s that differ | Rule 7 wants `s = 2.1` true. A false "equal" is a silent wrong answer | Go's rule: a written number takes the type of what it is compared with, and two variables compare in `DOUBLE` |
| Q5 | An operation computes in one type and reports another: `i ^ .5` prints 1.414214 and `(i + 0) ^ .5` prints 1.414213562373095, with `i` an `INTEGER` holding 2 | Rule 7, and "in all cases where there is a choice between simplicity and efficiency, simplicity is chosen" | One type for both, the wide one: `_INTEGER64` for integers, and `DOUBLE` for `^` |
| Q6 | `n + F` reads `n` before `F` runs, `s + G` reads `s` after `G` runs | The standards leave the order open. Rule 1, easy to learn, favors one rule for both | Read both before. Interpolated strings already do |
| Q7 | `1 \ 0` raises error 11, `1 / 0` gives infinity. 1D+308 * 10 prints `INF` | Both standards make these exceptions, and ECMA-55 says all exceptions "shall be reported". ECMA-116 ends the program | Raise error 11 for `/` by 0. Error 6 for a fraction too large is wanted too, but Python gives infinity there, and the check has a cost: measure it first |
| Q8 | 1D+30 in `\`, or stored in an integer, gives a wrong number with no error | As Q7 | Raise error 6 |
| Q9 | `2 ^ 3 ^ 2` is 64, and in a `CONST` 512. `2147483647 * 2` is -2, and in a `CONST` 4294967294 | Both standards say that `A^B^C` is `(A^B)^C` | Group from the left in both, as BASIC does: the `CONST` is wrong. A lint for a chain without parentheses, since Python and JavaScript read it the other way. With Q5, the second one is 4294967294 in both |
| Q10 | Integers wrap with no error: 300 * 300 in an `INTEGER` is 24464, and 3000000000 in a `LONG` is -1294967296 | As Q7: overflow is an exception in both standards | Raise error 6, and give wrapping a form of its own for the line that needs it (rule 3) |
| Q11 | A fraction stored in an integer is rounded with no word: `n = 7 / 2` gives 4 and `n = 5 / 2` gives 2 | Two lines disagree. LESSONS.md says to avoid silent conversions. Rules 1 and 7 say a beginner should not have to convert by hand | A lint first, which names `CLNG`, `INT` and `\`. An error only if the study of numbers finds that it does not get in a beginner's way |

**What other languages do.** Python 3.15, Go 1.24, Rust 1.99, JavaScript (Node 24), C#, Visual Basic .NET and F#
(.NET 9) were run on 2026-12-17. Clojure, Elixir, Swift and FreeBASIC are from their documentation [8].

| Question | An error | Something else |
|---|---|---|
| An integer grows too large (Q10) | Visual Basic .NET, Clojure, Swift; Rust in a debug build | Python: no limit. Go, C#, F# and an optimized Rust build wrap |
| A fraction divided by 0 (Q7) | Python, Elixir | Infinity: Go, Rust, JavaScript, C#, Visual Basic .NET, F#, FreeBASIC |
| 1E+30 made a 64-bit or 32-bit integer (Q8) | Visual Basic .NET; C# in `checked` | Rust, C# and F#: the largest value. Go: a wrong number. Python: exact |
| An integer plus a fraction (Q3) | Go, Rust and F# refuse to mix them | Python and Clojure compute in double precision. C# and Visual Basic .NET keep `Single`, and lose digits as we do |
| `a ^ b ^ c` (Q9) | | From the left, 64: Visual Basic .NET. From the right, 512: Python, JavaScript, F# |
| `n + F`, where `F` changes `n` (Q6) | | All that were run read `n` first, except Go, whose specification leaves it open |
| A `+` before a value (Q1) | Rust | Allowed: Python, Go, C#, Visual Basic .NET |

Four designs say something that the table does not:

- **Python's PEP 238** wants one model of numbers, in which the types "serve mostly as storage optimizations". That
  "removes most of the user's need to be aware of different numerical types. This is good for beginners" [9]. It is
  the advice on Q3 and Q5 in other words.
- **Clojure** computes integers in 64 bits and raises an error when one grows too large. That is Q5 with Q10. Swift
  does the same with other widths, and has separate operators, such as `&+`, for a program that wants wrapping.
- **Visual Basic .NET** is the nearest relative, and raises an error on overflow by default. A compiler option turns the
  check off for speed.
- **Go** gives a written number the type of what it stands beside. `s == 2.1` is true for a 32-bit `s`, and yet a 32-bit
  and a 64-bit 2.1 are not equal.

**What the writers on simplicity say** (`..\basic-renaissance`, study 05):

- *Wirth*, on Oberon's five number types: "The two types integer and real might have been sufficient."
- *Hickey*, Clojure's designer: a thing is simple when it is not braided together with another. Q5, one value with two
  types, is such a braid.
- *The Zen of Python*: "Errors should never pass silently" (Q7, Q8, Q10), and "In the face of ambiguity, refuse the
  temptation to guess" (Q2, Q4).
- *Wirth*, on loopholes: make their use visible. So wrapping is asked for on the line that needs it (Q10), not by a switch
  for a whole file.

`..\language-history\LESSONS.md` has two of the user's own verdicts on this: simplicity over efficiency, "Adopt" (user,
2026-11-11), and silent conversions between types, "Avoid" (user, 2026-12-04). The second one raises Q11.

**Two lines run through the table.**

- **No silent wrong answers** (Q2, Q4, Q7, Q8, Q10, Q11). Kemeny wanted the computer to stop and say so when told to take the
  square root of a negative number. `SQR(-1)` does raise error 5 today. Overflow and `/` by 0 do not.
- **One kind of number, as far as the user can see** (Q3, Q4, Q5, Q9, Q10). The many types stay, for files, memory and
  large arrays. What changes is that a beginner need not know them to get a right result.

**Where the principles cost something.**

- *Speed* (Q5, Q10). 64-bit arithmetic with a check for overflow is slower. By how much is not measured.
- *Programs that rely on wrapping*, such as a hash or a random number generator, need a way to ask for it (Q10). Its
  form is open.
- *Decimal fractions* (Q3, Q4). Full BASIC computes in decimal by default, with at least 10 digits, so that .1 + .2 is
  .3 [7]. We compute in binary, as every language that was run does. With `x` and `y` `DOUBLE`s of .1 and .2,
  `x + y = .3` is true today, by Q4's rule, and would become false, as it is in Python.
- *Large integers with a fraction* (Q3). A `DOUBLE` holds whole numbers exactly up to 2^53. Beyond that Python loses
  digits too.

Q3, Q4, Q5, Q10, Q11, the width in Q9 and the second half of Q7 are one design, how numbers work in `next`. They need
a study of their own, with measurements. Q1, Q2, Q6, Q8, `/` by 0 in Q7 and the grouping of `^` in Q9 can be decided
without it.

**So the specification is also a review of the design.** One chapter of 14 gave eleven questions. The others will not
all give as many, but this chapter suggests that the user's rulings, not the writing, set the pace.

## 8. The order of work, and what it costs

| Step | What | Result |
|---|---|---|
| 1 | Rule on §7 and §9 | The sample chapter becomes true of the language as wanted |
| 2 | The frame: `docs\specification\`, chapters 1, 2 and 7, the rule numbers, the check | The form is settled on three chapters |
| 3 | The grammar of the whole core, and its test | The first full syntax of the language |
| 4 | The other core chapters, each with its list of questions | Rulings a chapter at a time |
| 5 | Conformance programs in the edition `next`, at least one per rule, expected output reviewed by hand | The judge that `next` lacks |
| 6 | The appendixes, and publishing on the website | |

Steps 2 and 3 are an OpenSpec change (`AGENTS.md` working rule 11): they add a tool and a kind of test.

**Claude's time:** a rough guess is a few hours for all six steps. Writing is the small part. Most of it is reading the
sources, about 80,000 words for the core, and running programs to check rules.

**The user's time** is the larger cost. The sample chapter has about 1,200 words, and 14 such chapters with their
questions would be between 20,000 and 40,000 words to read.

**What stays:** every change to the language edits the specification too. The check finds a rule whose source is gone.
It cannot find a sentence that has become wrong.

## 9. The panel's view, and the questions

- *Compiler and languages engineer:* yes, for `next`. The eleven questions are the proof: none of them shows in a test
  that compares with QB64pe. Rule on them before 1.0, since each changes what programs print.
- *Test engineer:* yes, if steps 3 and 5 come with it. A specification with no conformance programs is one more
  document to drift.
- *Rust engineer:* keep the grammar's test simple: a small EBNF reader in a test, not a parser generator.
- *QB64 engineer:* keep `qb64pe` out, except for the appendix. Users who move between the editions need that list more
  than a second full text.
- *Pragmatic engineer:* stop after step 2 and look. If the three chapters are not used, for rulings or by readers, do
  not write the other eleven.
- *Teacher of beginners* (added because a specification can be mistaken for a manual): it must say on its first page
  that it is not for learning, and link to the tutorial.

**Recommendation:** steps 1 and 2, then decide on the rest.

**Questions for the user:**

1. Is a specification wanted, for the edition `next`, in the form of §6? `someday\tools.md` says of a grammar: "Not a
   standalone specification: no one has asked for one" (2026-11-13, after the panel's view). A yes replaces that.
2. Way B of §5: written by hand beside `openspec\specs\`, and ruling for `next` where they disagree?
3. Which of Q1 to Q11 should change in `next`? Each yes is a change to the compiler, separate from the specification.
4. Should how numbers work in `next` (the list at the end of §7) get its own study, aimed at no silent wrong answers
   and one kind of number as far as the user can see?
5. The parts of a section: ECMA-55's, in place of the FLS's?

## Sources

1. Microsoft, [\[MS-VBAL\]: VBA Language Specification](https://learn.microsoft.com/en-us/openspecs/microsoft_general_purpose_programming_languages/MS-VBAL/d5418146-0bd2-45eb-9c7a-fd9502722c74).
   Search extract, 2026-12-17; the revision is from `..\basic-renaissance`, study 17.
2. Microsoft, [Visual Basic language specification](https://learn.microsoft.com/en-us/dotnet/visual-basic/reference/language-specification/)
   and its introduction. Read through a fetch tool, 2026-12-17.
3. [The Go Programming Language Specification](https://go.dev/ref/spec), language version go1.27. The first part read
   through a fetch tool, 2026-12-17.
4. [FLS, "General"](https://rust-lang.github.io/fls/general.html). Read through a fetch tool, 2026-12-17.
5. Rust Blog, [Adopting the FLS](https://blog.rust-lang.org/2025/03/26/adopting-the-fls/). Search extract, 2026-12-17.
6. Ecma, *Standard ECMA-55: Minimal BASIC*, January 1978. A scan of the printed standard, from the user. Read on
   2026-12-17: the history, the contents, §3.3 to §3.10, §6.2 to §6.6, §7.4 (its end) to §9.3, §10.4 (its end) to
   §12.5, and appendixes 1, 3 and 4. Exceptions are "reported": appendix 1, sub-section 5.
7. Ecma, [*Standard ECMA-116: BASIC*](https://archive.org/details/ecma-116-1986), June 1986. Its OCR text read through
   a fetch tool up to §5.6.4, 2026-12-17: §5.3.2 (signs), §5.3.4 (grouping), §5.3.5 (exceptions 1002 and 3001, both
   fatal), §5.3.6 (order) and §5.6 (decimal arithmetic).
8. The languages' own documents, downloaded on 2026-12-17: Clojure,
   [Data Structures](https://clojure.org/reference/data_structures), "Longs" and "Contagion"; Elixir,
   [Kernel](https://hexdocs.pm/elixir/Kernel.html), `/`; *The Swift Programming Language*, "Advanced Operators"; the
   [Go specification](https://go.dev/ref/spec), "Order of evaluation" and "Integer overflow"; Visual Basic .NET,
   [-removeintchecks](https://learn.microsoft.com/en-us/dotnet/visual-basic/reference/command-line-compiler/removeintchecks);
   FreeBASIC's manual, the page of the operator `/`, read in `..\FreeBASIC` (nothing copied).
9. [PEP 238, "Changing the Division Operator"](https://peps.python.org/pep-0238/), "Motivation". Downloaded 2026-12-17.

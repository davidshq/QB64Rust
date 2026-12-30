# 67. A language specification for QB64Rust

**Status:** open (user, 2026-12-17: "yes, write it up as a study with the sample chapter"). Written by Claude. The
specification itself is written, all 14 chapters (user, 2026-12-18: "finish the language specification"). The
questions of §7 are all ruled, those on numbers in `studies\69`, and built. Only publishing on the website is left (§8 step 6).

**Question:** what would it take to build a language specification for QB64Rust?

**Answer:** mostly arranging what exists, and filling gaps that only show when a chapter is written. The
specification should describe the edition `next`. A sample chapter, on expressions, is now `docs\specification\07-expressions.md` (§6). Writing it found five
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
| 7 | Expressions (`07-expressions.md`) | `numeric-semantics`, `evaluation-order`, `string-interpolation` |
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

`REF TYPE` (`studies\archive\65`) has its section in chapter 12, 12.7.

## 6. The sample chapter

The draft of chapter 7 that stood here moved to the specification, as `docs\specification\07-expressions.md`
(OpenSpec change `language-specification`, 2026-12-17). There it has the parts of `01-notation.md`, a source and a
test for each rule, and the open marks Q1 to Q10; Q11 belongs to chapter 6. The draft is in this file's history, at
commit `c072497a`. The design of §5 as built is in `docs\specification\01-notation.md` and in the change's
`design.md`: the grammar is one file, `grammar.md`, which the chapters quote, and a section's parts are *Syntax*,
*Semantics*, *Exceptions*, *Not fixed*, *Examples* and *Remarks*.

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
| Q1 | `PRINT +5` is an error, but `5 + +3` is 8 | Both standards allow a sign, `+` or `-`, at the start of a numeric expression | Built (OpenSpec change `next-numbers`). Ruled (user, 2026-12-18): a prefix `+` is allowed on a number everywhere, and is an error on a string |
| Q2 | `"a" + - -"b"` is `"ab"` | Clear errors (rule 5). It can only be a slip | Built (OpenSpec change `next-numbers`). Ruled (user, 2026-12-18): an error, since `-` needs a number |
| Q3 | `LONG` + `SINGLE` computes in `SINGLE`: 16777217 + 0 in a `SINGLE` prints 1.677722E+07 | "A number is a number is a number" (rule 7). The user should not have to know how many bits a `SINGLE` keeps | Built (OpenSpec change `next-numbers`), by the rules of `studies\69` §4. The advice was: Compute in `DOUBLE` whenever one operand is `SINGLE` or `DOUBLE`. `SINGLE` is then a way to store a number, not to compute |
| Q4 | Two floating-point types compare at the narrower one. `s = 2.1` is true for a `SINGLE`, but so is `d = 2.1` for a `DOUBLE` holding 2.10000001. A `SINGLE` can equal two `DOUBLE`s that differ | Rule 7 wants `s = 2.1` true. A false "equal" is a silent wrong answer | Built (OpenSpec change `next-numbers`), by the rules of `studies\69` §4. The advice was: Go's rule: a written number takes the type of what it is compared with, and two variables compare in `DOUBLE` |
| Q5 | An operation computes in one type and reports another: `i ^ .5` prints 1.414214 and `(i + 0) ^ .5` prints 1.414213562373095, with `i` an `INTEGER` holding 2 | Rule 7, and "in all cases where there is a choice between simplicity and efficiency, simplicity is chosen" | Built (OpenSpec change `next-numbers`), by the rules of `studies\69` §4. The advice was: One type for both, the wide one: `_INTEGER64` for integers, and `DOUBLE` for `^` |
| Q6 | `n + F` reads `n` before `F` runs, `s + G` reads `s` after `G` runs | The standards leave the order open. Rule 1, easy to learn, favors one rule for both | Read both before. Interpolated strings already do |
| Q7 | `1 \ 0` raises error 11, `1 / 0` gives infinity. 1D+308 * 10 prints `INF` | Both standards make these exceptions, and ECMA-55 says all exceptions "shall be reported". ECMA-116 ends the program | Built (OpenSpec change `next-numbers`). Ruled (user, 2026-12-18): `/` by 0 raises error 11; measure its cost. Still open: error 6 for a fraction too large is wanted too, but Python gives infinity there, and the check has a cost: measure it first |
| Q8 | 1D+30 in `\`, or stored in an integer, gives a wrong number with no error. So does 3D+9 stored in a `LONG` | As Q7 | Built (OpenSpec change `next-numbers`). Ruled (user, 2026-12-18): error 6 whenever a floating-point value does not fit the integer type it goes into; measure its cost |
| Q9 | `2 ^ 3 ^ 2` is 64, and in a `CONST` 512. `2147483647 * 2` is -2, and in a `CONST` 4294967294 | Both standards say that `A^B^C` is `(A^B)^C` | Built (OpenSpec change `next-numbers`). Ruled (user, 2026-12-18): group from the left in both, as BASIC does, since the `CONST` is wrong. A lint for a chain without parentheses, since Python and JavaScript read it the other way. With Q5, the second one is 4294967294 in both |
| Q10 | Integers wrap with no error: 300 * 300 in an `INTEGER` is 24464, and 3000000000 in a `LONG` is -1294967296 | As Q7: overflow is an exception in both standards | Built (OpenSpec change `next-numbers`), by the rules of `studies\69` §4. The advice was: Raise error 6, and give wrapping a form of its own for the line that needs it (rule 3) |
| Q11 | A fraction stored in an integer is rounded with no word: `n = 7 / 2` gives 4 and `n = 5 / 2` gives 2 | Two lines disagree. LESSONS.md says to avoid silent conversions. Rules 1 and 7 say a beginner should not have to convert by hand | Built (OpenSpec change `next-numbers`), by the rules of `studies\69` §4. The advice was: A lint first, which names `CLNG`, `INT` and `\`. An error only if the study of numbers finds that it does not get in a beginner's way |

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

Q3, Q4, Q5, Q10, Q11, Q17, Q18, Q28, the width in Q9 and the second half of Q7 are one design, how numbers work in
`next`. The user ruled on them in `studies\69`, whose rules replace the advice here.

**So the specification is also a review of the design.** One chapter of 14 gave eleven questions, and the other
chapters 27.

### The questions of the other chapters

Each behavior below was seen by running a small program in `next`, on 2026-12-18. Other languages were not compared
for these. The last column is Claude's advice, or the user's ruling where it says so. A question stays marked open in
the chapters until the compiler does what was ruled.

**A wrong result, or lost data, with no word about it.** These come first.

| | Behavior today | Advice |
|---|---|---|
| Q23 | `SELECT CASE` rounds a fraction to the selector's type. With an `INTEGER` of 2, `CASE 1.6` matches and `CASE IS > 1.6` does not | Built (OpenSpec change `next-evaluation-order`). Ruled (user, 2026-12-18): compare as `=` and `>` do elsewhere |
| Q33 | `a(9) = p`, a whole record, where `a` ends at 3: error 9 is raised, and `a(0)` is overwritten | Built for an assignment, in a file with `TRYCATCH` on (OpenSpec change `try-catch`). Ruled (user, 2026-12-18): store nothing, as for every other type |
| Q36 | A statement that raises an error still stores. After `x = ASC("")`, `x` is 0, and its old value is gone | Built, in a file with `TRYCATCH` on (OpenSpec change `try-catch`, design D6 with the cost). Ruled (user, 2026-12-18): abandon the statement where the error is raised, so `x` keeps its value. Design it and measure its cost first |
| Q25 | A `FOR` rounds its step to an integer counter's type. `STEP 1.6` counts by 2, and `STEP .5` never ends. The limit is rounded too: `FOR i = 1 TO 7 / 2` runs to 4 | Built (OpenSpec change `next-numbers`). Ruled (user, 2026-12-18): with an integer counter, a step that is or could be a fraction is a compile error, whose message names `\`. The limit is not rounded, so that loop stops at 3. A step of 0 raises error 5 |
| Q32 | An `_UNSIGNED LONG` array may be passed for a `LONG` array, and 4000000000 is then read as -294967296 | Built (OpenSpec change `next-declarations`). Ruled (user, 2026-12-18): a compile error, since the types differ |
| Q17 | A fraction stored in an `INTEGER` is made a `SINGLE` first. 2.5000001 gives 2 there and 3 in a `LONG` | Built (OpenSpec change `next-numbers`), by the rules of `studies\69` §4. The advice was: Round the value itself, once |
| Q28 | `&HFFFF` is -1, and `&HFFFF&` is 65535 | Built (OpenSpec change `next-numbers`), by the rules of `studies\69` §4. The advice was: A number written in hexadecimal is the number written: 65535. The suffix still chooses a type |
| Q18 | `IF .4` is true, and `IF .4 OR 0` is not, since `OR` rounds its operands | Built (OpenSpec change `next-numbers`), by the rules of `studies\69` §4. The advice was: Part of the study of numbers. Until then, a lint for a fraction in `AND`, `OR` and `NOT` |
| Q34 | In `a(F) = b(G)`, with records that hold a string, `F` and `G` are called once per part of the record. An index that differs at each call splits the record over two elements | Built (OpenSpec change `next-evaluation-order`). Ruled (user, 2026-12-18), with Q6, Q21 and Q24: each part of a statement is evaluated once, from left to right, and the store comes last. So each index is evaluated once |

**Two rules where one would do.**

| | Behavior today | Advice |
|---|---|---|
| Q6 | It also holds for arguments: in `s(t$, F)`, `t$` is read after `F` runs, and a number before | Built (OpenSpec change `next-evaluation-order`). Ruled (user, 2026-12-18), the rule of Q34: each operand and argument is read where it stands, from left to right. A `BYREF` argument still passes the variable |
| Q21 | `a(F) = G` evaluates `F` first; `a(F).n = G`, with `n` a number, evaluates `G` first; a string member, `F` first | Built (OpenSpec change `next-evaluation-order`). Ruled (user, 2026-12-18), the rule of Q34: the indexes first, then the value, always |
| Q24 | `SELECT CASE v` reads the variable `v` again at each `CASE`. Any other selector is evaluated once | Built (OpenSpec change `next-evaluation-order`). Ruled (user, 2026-12-18), the rule of Q34: evaluate it once |
| Q26 | After the last pass of a `FOR EACH`, the variable of an enum holds the last member. That of a list holds what the body left in it, though the spec `language/collections` says that the two are alike | Built (OpenSpec change `next-declarations`). Ruled (user, 2026-12-18): `FOR EACH n AS LONG IN items` may declare its variable, known only in the loop, as a `FOR` can. A variable declared before the loop holds what the body left in it, for an enum too |
| Q37 | After an error in a block's header, `RESUME NEXT` goes on after an `IF`, `WHILE` or `DO`, but into the body of a `FOR` and the tests of a `SELECT` | No longer arises: `RESUME` left `next` (user, 2026-12-26) |
| Q35 | `DIM a(5)` makes a static array, `DIM a(2 + 3)` a dynamic one. `REDIM` of a static one compiles and then raises error 10, and so does a second run of a dynamic `DIM` | Built (OpenSpec change `next-declarations`). Ruled (user, 2026-12-18): two types, told apart by the declaration. `DIM a(5)` and `DIM a(n)` are fixed, `DIM a()` is resizable and has no elements yet. `REDIM` only resizes an array declared with `DIM a()`; any other is a compile error. A procedure that resizes the caller's array says so in its header, `BYREF REDIM x() AS LONG`; the call stays `BYREF c()` (user, 2026-12-27). Resizing while an element is passed `BYREF` raises an error. |
| Q13 | In a loop, `DIM n AS LONG` keeps the value of the last pass, and `DIM n AS LONG = 0` does not | Built (OpenSpec change `next-declarations`). Ruled (user, 2026-12-18): a `DIM` that runs gives a new variable, at its first value |

**What a program cannot say, or may say by mistake.**

| | Behavior today | Advice |
|---|---|---|
| Q12 | A `$IF` takes a misspelled name, parentheses and `DEFINED(A)` without a word, and all are false | Built. Ruled (user, 2026-12-18): errors. `name = DEFINED` still asks whether a name is set |
| Q14 | `DIM a, b AS LONG` makes `a` a `SINGLE`, and a FUNCTION with no type gives one. `DEFINT` and its kin change this by the first letter | Built. Ruled (user, 2026-12-18): a declaration names its type, by `AS` or a suffix, or is a compile error whose message shows the fix. `DEFINT` and the rest leave `next`. A type taken from the value, `DIM n = 5`, stays a separate idea (`someday\language.md`) |
| Q15 | A `DIM` in a block declares its variable for the rest of the procedure, also when the block never runs | Built (OpenSpec change `next-declarations`). Ruled (user, 2026-12-18): known in its block only, like a counter that its `FOR` declares. Two separate blocks may use one name. A name of the surrounding code stays an error in a block |
| Q16 | `STATIC n AS LONG = 5` is an error | Built. Ruled (user, 2026-12-18): allow it. The value is a constant, assigned once when the program starts |
| Q19 | An enum value in `$"{h}"` is an error, though `PRINT h` writes its name | Built. Ruled (user, 2026-12-18): write its name there too |
| Q20 | `CONST n AS LONG = 3` is not supported, nor are `_ANDALSO` and `_ORELSE` in a `CONST` | Built. Ruled (user, 2026-12-18): support them. `_NEGATE` came with them |
| Q22 | `a(1), x = F` is an error. Only a variable or a record's member may be the first target | Built. Ruled (user, 2026-12-18): allow it. `a(1), x` could be a call without parentheses, and `next` has none |
| Q27 | `GOTO` may jump into a loop or an `IF`. Into a `FOR` whose header has not run, the limit is 0 | Built. Ruled (user, 2026-12-18): a compile error. A jump out of a block stays |
| Q29 | `DECLARE SUB` is read over, also when it names no procedure or wrong parameters | Built. Ruled (user, 2026-12-18): a compile error in `next`, where nothing needs it. `DECLARE LIBRARY` stays |
| Q30 | A SUB and a FUNCTION may have one name | Built. Ruled (user, 2026-12-18): a compile error |
| Q31 | The `TYPE` of a parameter stands above the procedure. Everywhere else it may stand below | Built. Ruled (user, 2026-12-18): allow it below |
| Q38 | `ON TIMER(1) Tick 3` passes an argument without parentheses, the one call that does | Built. Ruled (user, 2026-12-18): `ON TIMER(1) Tick(3)` only, as every call. It compiles today too |

**What a few of these cost.** Q35 needs a check only for resizable arrays.
The others are small changes in `crates\sema` and the code generator.

## 8. The order of work, and what it costs

| Step | What | Result |
|---|---|---|
| 1 | Rule on §7 and §9 | The sample chapter becomes true of the language as wanted |
| 2 | The frame: `docs\specification\`, chapters 1, 2 and 7, the rule numbers, the check | The form is settled on three chapters |
| 3 | The grammar of the whole core, and its test | The first full syntax of the language |
| 4 | The other core chapters, each with its list of questions | Rulings a chapter at a time |
| 5 | Conformance programs in the edition `next` for the gaps in the rules' tests, expected output reviewed by hand | The judge that `next` lacks |
| 6 | The appendixes, and publishing on the website | |

Steps 2 and 3 are an OpenSpec change (`AGENTS.md` working rule 11): they add a tool and a kind of test.

All steps are done, but for publishing on the website. **Step 5 fills only the gaps** (user, 2026-12-29), not one
program per rule. Of the 403 rules, 394 name a test, and the other 9 leave the behavior open on purpose. The rules of
appendix B, where `next` differs, name a test that runs in `next`, or one of the language extension that `next` turns on.
How these extensions meet the rules on numbers is tested by `crates\driver\tests\it\numbers\features.bas`.

**Claude's time:** a rough guess is a few hours for all six steps. Writing is the small part. Most of it is reading the
sources, about 80,000 words for the core, and running programs to check rules.

**The user's time** is the larger cost. The sample chapter has about 1,200 words, and 14 such chapters with their
questions would be between 20,000 and 40,000 words to read.

**What stays:** every change to the language edits the specification too. The check finds a rule whose source is gone.
It cannot find a sentence that has become wrong.

## 9. The panel's view, and the questions

- *Compiler and languages engineer:* yes, for `next`. The eleven questions are the proof: none of them shows in a test
  that compares with QB64pe. Rule on them before programs come to rely on them, since each changes what programs print.
- *Test engineer:* yes, if steps 3 and 5 come with it. A specification with no conformance programs is one more
  document to drift.
- *Rust engineer:* keep the grammar's test simple: a small EBNF reader in a test, not a parser generator.
- *QB64 engineer:* keep `qb64pe` out, except for the appendix. Users who move between the editions need that list more
  than a second full text.
- *Pragmatic engineer:* stop after step 2 and look. If the three chapters are not used, for rulings or by readers, do
  not write the other eleven.
- *Teacher of beginners* (added because a specification can be mistaken for a manual): it must say on its first page
  that it is not for learning, and link to the tutorial.

**On Q12 to Q38** (2026-12-18):

- *Compiler and languages engineer:* take the first table as one change, since each row is a wrong answer. Q35 with Q13,
  and Q36 with Q37, need a design each.
- *QB64 engineer:* none of these touches the edition `qb64pe`. Each is a difference to add to appendix B.
- *Test engineer:* rule before the conformance programs are written. A program for an open rule would hold the
  compiler to what may change.
- *Rust engineer:* Q23, Q24, Q32, Q33 and Q34 are places where the checker or the generator copies an order of QB64pe's
  C++. `next` can drop that.
- *Pragmatic engineer:* Q12, Q29, Q30 and Q31 are errors or permissions at compile time, and can go in at any time.
- *Teacher of beginners:* Q14 first. `DIM a, b AS LONG` surprises everyone once.

**Recommendation:** rule on Q23, Q33, Q36, Q25, Q32 and Q14 first. Then write the conformance programs for the rules
that are not open.

**Questions for the user:**

1. Is a specification wanted, for the edition `next`, in the form of §6? `someday\tools.md` says of a grammar: "Not a
   standalone specification: no one has asked for one" (2026-11-13, after the panel's view). A yes replaces that.
2. Way B of §5: written by hand beside `openspec\specs\`, and ruling for `next` where they disagree?
3. Which of Q1 to Q38 should change in `next`? Each yes is a change to the compiler, separate from the specification.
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

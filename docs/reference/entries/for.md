# FOR

`FOR` repeats statements while a counter steps from a start value to an end value: `FOR i = 1 TO 10 … NEXT i`.

## Syntax

```text
FOR variable = start TO end [STEP step]
    statements
NEXT [variable [, variable]...]
```

With the language extension `DIMINIT`, the line may declare its counter:

```text
FOR name AS type = start TO end [STEP step]
```

## Arguments

- `variable`: a numeric variable, or a numeric member of a `TYPE` variable such as `r.v`.
- `start`, `end`, `step`: numbers. `step` is 1 when it is left out.

## Behavior

`start`, `end` and `step` are evaluated once, in that order, before the first pass. Changing a variable they name
inside the loop does not change the loop.
<!-- src: language/control-flow "FOR loops" -->

The variable is set to `start`, and the body runs while the variable has not passed `end`: is not above it for a
step of 0 or more, not below it for a negative step. `NEXT` adds `step` to the variable's current value, so a change
made in the body counts.
<!-- src: language/control-flow "FOR loops"; tests\reference\examples\for_1 -->

After the loop the variable holds the first value past `end`: `FOR i = 1 TO 3` leaves `i` at 4. A loop whose start
is already past its end does not run, and leaves the variable at `start`.
<!-- src: language/control-flow "FOR loops"; tests\reference\examples\for_1 -->

The test uses a type wider than the variable's, so a loop to the variable's largest value ends: `FOR i% = 32760 TO
32767 STEP 4` ends with `i%` at -32768, its store having wrapped. A floating-point `end` is rounded to that type
first: `FOR i% = 1 TO 2.6` runs for 1, 2 and 3.
<!-- src: language/control-flow "FOR loops" -->

`NEXT` with no variable closes the innermost `FOR`. `NEXT j, i` closes two loops, the inner one first. A variable is
a name plus a type: `NEXT i` does not close `FOR i%`.
<!-- src: language/control-flow "NEXT variables" -->

A `FOR` may be opened in one file and closed by a `NEXT` in a file it includes.
<!-- src: compiler/pipeline "Included files"; verification\v16_m7_block_across -->

`EXIT FOR` leaves the loop, and `_CONTINUE` goes on with the next pass.
<!-- src: language/control-flow "EXIT from loops"; language/control-flow "_CONTINUE" -->

With the language extension `DIMINIT`, `FOR army AS INTEGER = 1 TO 3 … NEXT` declares its counter: a plain
`INTEGER` variable that counts as declared under `OPTION _EXPLICIT`. The type is any a counter may have, and the
name has no type suffix. The counter is known only from its `FOR` line to its `NEXT`. Each such loop has a
variable of its own, so two loops one after the other may both declare `i`, with any types. A program that reads
the counter after the loop, as after an `EXIT FOR`, declares it before the loop and writes `FOR i = …`. So
does a program whose `GOSUB` routine, written outside the loop, reads the counter: "inside" means between the
two lines in the file, not while the loop runs.
<!-- src: language/control-flow "A FOR line that declares its counter"; language/control-flow "The scope of a declared FOR counter" -->

With the language extension `ENUM`, `FOR EACH c IN Hue … NEXT` runs its body once for each member of an enum, in
the block's order ([`ENUM`](enum.md)).
<!-- src: language/enums "A loop over all members"; verification\v81_e2_for_each -->

With the language extension `COLLECTIONS`, `FOR EACH x IN names … NEXT` runs its body once for each item of a
list, and `FOR EACH k IN ages … NEXT` once for each key of a map, in the order the keys were added. After `IN`
may stand a variable, a member, an element, an item, a list literal, `ages.Keys` or `ages.Values`, or a
FUNCTION's list result, which is called once. The loop goes over the items the list held when it began, and the
variable holds a copy of each ([`LIST`](list.md), [`MAP`](map.md)).
<!-- src: language/collections "FOR EACH over a list or a map"; verification\v85_e8_for_each; verification\v85_f1_function_results -->

With `DIMINIT` on as well, a `FOR EACH` line may declare its variable: `FOR EACH n AS LONG IN [3, 1, 2]`. The variable is
then known only in the loop, as a declared counter is, and the type is one that the loop takes for a variable declared
above it.
<!-- src: crates\driver\tests\it\declarations.rs; tests\frontend\next_for_each_declared_errors.bas -->

With `COLLECTIONS` on, `FOR EACH c IN s$ … NEXT` also runs its body once for each character of a string, with
`c` holding the character's code point: in a UTF-8 program `FOR EACH c IN "Zü"` gives 90 and 252. After `IN`
may stand any string expression, evaluated once. In a code page 437 program each byte is one character, the
code point of its code page 437 character. In a UTF-8 program a byte that is part of no valid sequence is one
character, 65533. The variable is a `LONG`, `_UNSIGNED LONG`, `_INTEGER64`, `_UNSIGNED _INTEGER64`, `SINGLE`,
`DOUBLE` or `_FLOAT` ([Unicode strings](../chapters/unicode-strings.md)).
<!-- src: language/unicode-strings "FOR EACH over a string's characters"; language/unicode-strings "Bytes that are no character"; verification\v88_c1_for_each_chars; verification\v88_c4_invalid_bytes -->

In the edition `next`, a loop with a whole-number counter compares by value
([Numbers in the edition next](../chapters/numeric-semantics.md#numbers-in-the-edition-next)):

- `end` may be a fraction and is not rounded: `FOR i = 1 TO 7 / 2` runs for 1, 2 and 3. It may also lie outside the range
  of the counter's type.
  <!-- src: crates\driver\tests\it\numbers\for.bas -->
- `start` and `step` are whole numbers. One that may be a fraction is a compile error.
  <!-- src: tests\frontend\next_fractions_errors.bas -->
- The loop ends when the next value does not fit the counter, which keeps its last one: with an `_UNSIGNED _BYTE`,
  `FOR b = 250 TO 255` leaves `b` at 255. This holds for a counter of any type.
  A `start` that does not fit the counter raises error 6.
  <!-- src: crates\driver\tests\it\numbers\for.bas -->
- A `step` of 0 raises error 5, with a counter of any type, and the body does not run.
  <!-- src: crates\driver\tests\it\numbers\for.bas -->

## Errors

These are compile errors:

- A string variable, a string `start`, `end` or `step`, a `_BIT` variable, a constant or an array element as the
  variable: "the `FOR` variable `s$` must be a number, not a string" for a string.
  <!-- src: language/control-flow "FOR loops" -->
- A number where the variable stands, as `FOR 5 = 1 TO 2`: "expected a variable after `FOR`".
  <!-- src: verification\v75_a2_for_number_variable -->
- With `DIMINIT`, a declared counter used after its loop, or its name given to a `DIM` or `REDIM` there, of a
  variable or an array: "`i` is the counter of the `FOR` loop of line 2 and is known only inside it". A `SHARED` of a module-level loop's counter in a SUB: "`i` is the counter of the main
  module's `FOR` loop of line 2 and is known only inside it". A `FOR` line that declares a name already a variable there, including one in its own
  start, end or step and the counter of a loop around it: "`i` is already a variable here: a `FOR` line declares
  a new name, so drop `AS` to count in it". A `STRING` type, a type suffix, a dot or indexes on the name are
  errors too.
  <!-- src: language/control-flow "The scope of a declared FOR counter"; language/control-flow "Names a declared FOR counter cannot take"; tests\frontend\diminit_for_errors.bas -->
- A variable that a `FOR EACH` line declares, used after its loop: "`n` is the variable of the `FOR EACH` loop of line 2
  and is known only inside it". With `DIMINIT` off, the type itself: "a `FOR EACH` line that declares its variable needs
  `$EXTENSIONS:DIMINIT`".
  <!-- src: tests\frontend\next_for_each_declared_errors.bas; tests\frontend\for_each_declared_off_errors.bas -->
- A `FOR` with no `NEXT`: "`FOR` without `NEXT`". A `NEXT` with no `FOR`: "`NEXT` without `FOR`".
  <!-- src: compiler/pipeline "Block structure" -->
- A `NEXT` naming another loop's variable, as `NEXT i, j` for loops of `i` and `j` in that order: "`NEXT i` does not
  close `FOR j`".
  <!-- src: language/control-flow "NEXT variables" -->
- In `FOR EACH` over a list or a map, a variable of a type the items or keys do not convert to, as a `SINGLE`
  for a list of strings: "`i` is a `SINGLE`, and the items of `names` are `STRING`: the variable of `FOR EACH`
  takes each one". Something that is no enum, list, map or string after `IN`, and a whole array, are errors too.
  <!-- src: language/collections "FOR EACH over a list or a map"; tests\frontend\coll_for_each_errors.bas -->
- In `FOR EACH` over a string, a variable that cannot hold every code point, as an `INTEGER`: "`i` is an
  `INTEGER`: the variable of a `FOR EACH` over a string holds each character's code point, which needs a `LONG`
  or a larger type". A string variable gets a message that names `Text.Char$`.
  <!-- src: language/unicode-strings "The variable of a loop over a string"; tests\frontend\strings_for_each_errors.bas -->
- With `COLLECTIONS` off, a string variable after `IN`: "`s$` is a string: a `FOR EACH` over a string's
  characters is a language extension, which `$EXTENSIONS:COLLECTIONS` turns on".
  <!-- src: language/unicode-strings "FOR EACH over a string where the feature is off"; tests\frontend\strings_for_each_off_errors.bas -->

## Availability

<!-- begin generated: availability -->
Supported. All 131 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:for_1 -->
```qb64
FOR i = 1 TO 3
    PRINT "i ="; i
NEXT i
PRINT "After the loop, i ="; i
FOR n = 10 TO 0 STEP -5
    PRINT n;
NEXT
PRINT
FOR k = 5 TO 1
    PRINT "never"
NEXT k
PRINT "A loop from 5 to 1 does not run; k ="; k
END
```

Output:

```text
i = 1 
i = 2 
i = 3 
After the loop, i = 4 
 10  5  0 
A loop from 5 to 1 does not run; k = 5 

Press any key to continue
```
<!-- end generated -->

## See also

[`DO`](do.md), [`WHILE`](while.md), [`EXIT`](exit.md), [`_CONTINUE`](_continue.md).

# 79. Changing a variable by an amount: is there something better than `+=`?

**Status:** answered: the language stays as it is for now, with the long form and `+=`, `-=` and `*=` (user,
2026-12-30). None of the options is built. The questions of §7 are for when this is taken up again. Written by Claude
on 2026-12-30.

**Question:** `side_cash(side) = side_cash(side) - cost_fort` names its target twice. `side_cash(side) -= cost_fort`
is short, but the user finds that `-=` is not fully intuitive, and is not a fan of Ada's `@` either. Is there a
form that is both short and clear?

**Answer (Claude's recommendation):** a statement of words, with the target first:

```basic
DECREASE side_cash(side) BY cost_fort
INCREASE event_text_count(row)
```

It would say 203 of the 251 lines that the game now writes with `+=`, `-=` or `*=`. What it cannot say is a change
by a formula, such as a limit. For that the best candidate is the word `OLD`, which waits until the first is tried.

Nothing here is built except `OPASSIGN` (`+=`, `-=` and `*=`) and `REFTYPES`.

## 1. Three problems, not one

The complaint "it is verbose" holds three separate problems.

| Problem | Example | Lines in the game |
|---|---|---|
| **The name is long and stands twice.** The reader has to compare the two to see that they match | `side_victory_points(other_side(side)) = side_victory_points(other_side(side)) + fleet_sunk_points` | 98 of the 251 have an index in the target |
| **The mark has to be learned.** `-=` packs "subtract" and "store" into one sign, and does not say which side is taken from which | `side_cash(side) -= cost_fort` | 62 with `-=`, 169 with `+=`, 20 with `*=` |
| **The change is a formula**, so no single operator says it | `army_supply(army) = at_most(army_supply(army), MAX_SUPPLY)` | 47 lines that keep a target within limits, and the 7 lines that `OPASSIGN` could not take |

Of the 251 lines, 81 change a number by exactly 1, and 28 add to a text. In the 153 lines with a plain name, such as
`count = count + 1`, the long form is short enough, and the second and third problems are the ones that count.

*How it was counted:* by regular expressions on 2026-12-30, over the source of Civil War Strategy with its change to
`OPASSIGN` in the working tree. `tests\`, `tools\` and the generated files were left out. The 47 are assignments
whose value is one call of `at_least`, `at_most`, `kept_between`, `cycle_next`, `_MIN` or `_MAX` with the target as
its first argument.

## 2. What BASIC's authors did

- Dartmouth BASIC and True BASIC have only the long form. True BASIC's manual gives `LET k = k + 1` as an example and
  explains it: the variable's "old value will be used in the expression" [1].
- ECMA-116, the standard for Full BASIC, has no short form in its section on numeric assignment (5.5) [2].
- They did extend `LET` in another way: `LET i, j = 2` sets both [1][2].
- They held that each statement begins with a keyword. The manual advises against leaving out `LET`, since that
  "destroys the simple structure of True BASIC" [1].

No statement of theirs about `+=` was found. By that last rule, a statement that begins with a word fits their
language better than a new sign does.

## 3. What other languages do

`+=` did not come from BASIC. Ken Thompson's language B had it, with the notation taken from Algol 68, and C took it
from B. B and early C wrote it `=+`; it was turned around in 1976 [20].

| Language | Form | Kind |
|---|---|---|
| Python, Go, Visual Basic .NET, FreeBASIC | `x -= 3` [3][4][5][6] | A sign that joins two |
| F# | `x <- x - 3`, for a `mutable` value [7] | The long form, with an arrow for "store" |
| Ada 2022 | `X := @ - 3;` The `@` is the target's value, "to avoid repetition of potentially long names" [8] | A sign for the old value |
| Eiffel | `balance = old balance + sum`, only in a check after a routine [9] | A word for the old value |
| jq | `.foo \|= . + 1` [10] | An update by a formula |
| Elixir | `update_in(users["john"].age, &(&1 + 1))` [11] | An update by a function |
| Clojure | `(update m :age inc)` [12] | The same |
| Inform 7 | `increase the score by 5`, `decrease the score by 1` [13] | Words, target first |
| COBOL | `ADD 1 TO Record-Counter`, `SUBTRACT … FROM …` [14] | Words, target last |
| LiveCode | `subtract 3 from x` [15] | Words, target last |
| Scratch | `change [score] by (1)` [16] | Words, target first, one verb |
| Nim, Free Pascal | `dec(x, 3)`, `Dec(x, 3)` [17][18] | A procedure |

Three ideas repeat: name the operation (`-=`, `decrease`), name the old value (`@`, `old`, `&1`), or pass the target to
something that changes it (`dec(x, 3)`, `update`). The languages written for people who are not programmers, Inform 7,
COBOL, LiveCode and Scratch, all chose words.

## 4. The options

Each is shown on the same lines of the game where it can say them.

### A. `INCREASE` and `DECREASE`

```basic
INCREASE event_text_count(row)
INCREASE side_victory_points(other_side(side)) BY fleet_sunk_points
DECREASE side_cash(side) BY cost_recruit
```

- Without `BY`, the change is 1, which covers 81 lines.
- It begins with a keyword, and it cannot be read the wrong way around.
- It covers the numbers added and subtracted: 203 of the 251 lines. Text and products stay with `+=`, `*=` or the
  long form.
- It is longer to write than `-=`.
- `INCREASE x BY -3` lowers `x`. It is legal arithmetic and reads badly.

### B. `OLD`, the target's value before the assignment

```basic
side_cash(side) = OLD - cost_fort
army_supply(army) = at_most(OLD, MAX_SUPPLY)
leader_rating(leader) = OLD - 3 + 6 * RND
army_size(army) = OLD * amount! + second! * weight
```

- This is Ada's `@` as a word, and the word that True BASIC's manual uses to explain the long form.
- It says every line, those that no operator can say included.
- `=` keeps its one meaning.
- The reader has to know what `OLD` refers to. In a game "old" can also mean last turn's value.
- The name may be taken by a variable, so it would need a rule or a spelling with an underscore.

### C. `CHANGE x BY n`

```basic
CHANGE side_cash(side) BY -cost_fort
```

One verb in place of A's two, as in Scratch. The direction moves back into a sign, which is what makes `-=` hard to read.

### D. `ADD n TO x`, `SUBTRACT n FROM x`

```basic
SUBTRACT cost_fort FROM side_cash(side)
```

The most natural English. But a reader who looks for where `side_cash` changes finds the name at the end of the line,
while every other assignment has it at the start. With a long amount it is pushed far to the right.

### E. Give the long name a short one

```basic
s.cash = s.cash - cost_fort
```

This needs no new form for the change: with the game's sides as a `REF TYPE` (`studies\63` §4), the name is short
enough to write twice. Ada can also rename any object for a stretch of code: `L : Person renames Leftmost_Person` [19].
It answers the first problem of §1 everywhere, not only where a variable changes. It does nothing for the other two.

### F. State the limit once, where the variable is declared

```basic
TYPE Army
    supply AS INTEGER 0 TO 10
END TYPE
```

The 47 lines that keep a value within limits would go. But a store that silently cuts a value can hide a mistake. If
it stops the program instead, the 47 lines have to stay. A large design for one part of the third problem.

### G. A sum or a count as an expression

```basic
troops = SUM(army_size(army) FOR army = first TO last)
```

Many of the additions only exist to total something in a loop. Such a form removes the variable's changes altogether,
as Python's `sum(…)` over a generator does. How many of the 251 lines it would replace was not counted. It is a feature
of its own, not another way to write `-=`.

### H. Let the editor help

The long form stays, completion writes the second name, and the editor dims it when it matches the target. No
change to the language. It helps only in our editor, not in a printed listing or on GitHub.

## 5. Side by side

| Option | Long name once | Clear without learning a sign | Says a formula | Lines of the 251 | Cost to the language |
|---|---|---|---|---|---|
| Long form | No | Mostly: `x = x + 1` looks like false algebra | Yes | 251 | None |
| `+=`, `-=`, `*=` (built) | Yes | No | No | 251 | Built |
| `@` | Yes | No | Yes | 251 | One sign |
| **A. `INCREASE` / `DECREASE`** | Yes | Yes | No | 203 | Two statements |
| **B. `OLD`** | Yes | Partly | Yes | 251 | One word |
| C. `CHANGE … BY` | Yes | Partly | No | 203 | One statement |
| D. `ADD … TO` | Yes | Yes | No | 203 | Two statements |
| E. Shorter names | It is short | As the long form | Yes | 98 | `REFTYPES` is built |

## 6. The panel

- **Pragmatic engineer:** A. It is small and it answers the complaint. Most of the length goes with E, which is worth
  doing in the game for other reasons too.
- **QB64 engineer:** A. BASIC is a language of statements that begin with a verb: `PRINT`, `SWAP`, `ERASE`. `SWAP a, b`
  already names what it does to its variables in this way.
- **Compiler engineer:** A and B are both small, because `OPASSIGN` already finds the target once. The words are the
  risk. `INCREASE x` in an old file can be a call of a SUB named `Increase`, so the words may only count where the
  extension is on, and only where a statement can begin. `OLD` stands inside expressions, where a variable of that
  name is harder to tell apart. So A is the safer one.
- **Rust engineer:** B is the better design: one rule that covers every formula. A needs a new word for each
  operation.
- **Test engineer:** A means what `+=` and `-=` mean, so the tests of `OPASSIGN` can be written again in the new form. B
  needs new ones: `OLD` in an index, inside a FUNCTION's arguments, and used twice.
- **A teacher of beginners** (added, because the question is what reads clearly): A, clearly. A pupil can read it aloud.
  It also removes the puzzle of `x = x + 1`. No study was found that compares how well beginners read these forms, so
  this is a judgment.
- **A functional programmer** (added, because those languages avoid the problem): G. Many of these variables need not
  change at all. After that, B, which is what `&1` is in Elixir.
- **The game's maintainer** (added, because the game's lines are the evidence): A for money, supply and victory points,
  where the line then reads as the rule: "decrease the side's cash by the cost of a fort". For `x += 7` in the drawing
  code, `+=` is better.

**Where they disagree.** The Rust engineer would build B alone and leave out A. The others answer that B keeps the part
that has to be learned: what the word stands for.

**Against A:** it is a third way to write the same change, after the long form and `+=`. A small language has one. The
answer of the majority is that the two short forms have different readers, but it is a real cost.

## 7. Recommendation and questions

1. Build A for `next`, as an extension of its own. It needs a short OpenSpec change for the words.
2. Keep `+=`, `-=` and `*=`. They are built and widely known, and they cover text and products.
3. Do not build `@`. If a form for formulas is wanted later, take the word (B).
4. Leave F and H. G is worth a study of its own.
5. In the game, E comes with the trial of `REF TYPE` that `studies\63` §5 recommends.

Questions for the user:

1. Does `DECREASE side_cash(side) BY cost_fort` read better to you than `-=`? If not, what is wrong with it?
2. If it is built, does `next` keep `+=` and `-=` beside it?
3. Is a form for formulas (B) wanted at all, or is the long form good enough there?

## Sources

Read on 2026-12-30. The files named without a link are in `docs\excluded\`, which git ignores.

1. True BASIC, *Gold Edition* v6 manual, "Assignment Statements" (`True-BASIC-Gold-Edition-v6-Manual.pdf`).
   <https://www.truebasic.com/s/Gold-Edition-v6-Manual.pdf>
2. ECMA-116, *BASIC*, June 1986, section 5.5 (`ECMA-116_june_1986_scan-text.txt`).
   <https://archive.org/details/ecma-116-1986>
3. Python, "Augmented assignment statements". <https://docs.python.org/3/reference/simple_stmts.html>
4. Go, "Assignment statements". <https://go.dev/ref/spec>
5. Visual Basic .NET, "Assignment operators".
   <https://learn.microsoft.com/en-us/dotnet/visual-basic/language-reference/operators/assignment-operators>
6. FreeBASIC, "Operator +=". Only the page on `+=` was opened. <https://www.freebasic.net/wiki/KeyPgOpCombineAdd>
7. F#, "Values". <https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/values/>
8. Ada 2022, 5.2.1. <https://ada-rapporteur-group.github.io/ARM/Ada_2022/RM-5-2-1.html>
9. Eiffel, "Design by Contract, Assertions and Exceptions".
   <https://www.eiffel.org/doc/eiffel/ET-_Design_by_Contract_%28tm%29%2C_Assertions_and_Exceptions>
10. jq, "Update-assignment". <https://jqlang.org/manual/>
11. Elixir, `Kernel.update_in/2`. <https://hexdocs.pm/elixir/Kernel.html>
12. Clojure, `update`. <https://clojuredocs.org/clojure.core/update>
13. Inform 7, *Writing with Inform* 9.2, and the *Inform 7 Handbook*, "Keeping score". Read as search extracts only.
    <https://ganelson.github.io/inform-website/book/WI_9_2.html>
14. GnuCOBOL, *Programmer's Guide*. <https://gnucobol.sourceforge.io/HTML/gnucobpg.html>
15. LiveCode, `subtract`. <https://docs.livecode.com/docs/LiveCode%20Script/Commands/subtract>
16. Scratch Wiki, "Change () by ()". A community wiki. <https://en.scratch-wiki.info/wiki/Change_()_by_()_(block)>
17. Nim, the module `system`. <https://nim-lang.org/docs/system.html>
18. Free Pascal wiki, "Inc and Dec". Read as a search extract only. <https://wiki.freepascal.org/Inc_and_Dec>
19. Ada 2022, 8.5.1. <https://ada-rapporteur-group.github.io/ARM/Ada_2022/RM-8-5-1.html>
20. Dennis Ritchie, "The Development of the C Language", 1993. Read as a search extract only.
    <https://www.nokia.com/bell-labs/about/dennis-m-ritchie/chist.html>

**Not checked:**

- C, C#, JavaScript, Rust, True BASIC's behavior in a running program, Xojo and BlitzMax NG. The first four are known
  for having `+=`, and nothing here rests on them.
- Python's `sum(…)`, named in G from general knowledge.

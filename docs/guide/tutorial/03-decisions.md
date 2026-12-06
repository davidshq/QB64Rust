# 3. Decisions

In this chapter the program asks which way you go, and what happens depends on your answer.

## IF … THEN

So far every line has run, one after the other. A game must choose: if you walk into a wall, you stop; if you
find a gem, you pick it up. [`IF`](../../reference/entries/if.md) runs lines only when a
[condition](../../reference/glossary.md) is true:

<!-- begin generated: tutorial:c03-how-many -->
```qb64
OPTION _EXPLICIT
DIM gems AS INTEGER
INPUT "How many gems will you hunt for"; gems
IF gems > 10 THEN
    PRINT "That is a long hunt."
ELSE
    PRINT "That is a short hunt."
END IF
IF gems < 1 THEN PRINT "But you will not find much."
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
How many gems will you hunt for? 12
That is a long hunt.

Press any key to continue
```
<!-- end generated -->

The lines between `IF gems > 10 THEN` and `ELSE` run when `gems` is more than 10. The lines between `ELSE` and
`END IF` run when it is not. Only one of the two runs. Indent the lines inside, as here, so that you can see where
each part starts and ends. The computer does not need the spaces, but you do.

An `IF` with only one thing to do can stand on one line, with no `END IF`:

```qb64
IF gems < 1 THEN PRINT "But you will not find much."
```

A condition compares two values:

| You write | It means |
|---|---|
| `a = b` | a equals b |
| `a <> b` | a does not equal b |
| `a < b` | a is less than b |
| `a > b` | a is more than b |
| `a <= b` | a is less than or equal to b |
| `a >= b` | a is more than or equal to b |

In a condition, `=` asks whether two values are equal. In an assignment such as `points = gems * 10`, it puts a
value in a variable. BASIC tells the two apart by where they stand.

## More than two ways

[`ELSEIF`](../../reference/entries/if.md) adds another condition, tried only when the ones before it were false:

```qb64
IF answer = "LEFT" OR answer = "L" THEN
    PRINT "The passage ends at a wall. Nothing here."
ELSEIF answer = "RIGHT" OR answer = "R" THEN
```

[`OR`](../../reference/entries/or.md) joins two conditions, and is true when either one is true. So both `LEFT`
and `L` take you left. [`AND`](../../reference/entries/and.md) is true only when both are true. You will use it
in the next chapter.

## Capital letters

A string comparison is exact: `"right"` is not equal to `"RIGHT"`. People type answers in all sorts of ways, so
the program changes the answer to capital letters first, with
[`UCASE$`](../../reference/entries/ucase-str.md):

```qb64
answer = UCASE$(answer)
```

The line takes the value of `answer`, makes it capitals, and puts the result back in `answer`. Then the program
compares it only with capitals.

## The whole program

<!-- begin generated: tutorial:c03-which-way -->
```qb64
' Gem Hunt, chapter 3: a choice of passages.
OPTION _EXPLICIT
DIM answer AS STRING

PRINT "You stand where two passages meet."
LINE INPUT "Do you go left or right? ", answer
answer = UCASE$(answer)

IF answer = "LEFT" OR answer = "L" THEN
    PRINT "The passage ends at a wall. Nothing here."
ELSEIF answer = "RIGHT" OR answer = "R" THEN
    PRINT "A gem shines on the floor. You pick it up!"
ELSE
    PRINT "You stay where you are, and nothing happens."
END IF
END
```

The test types the program's keys, and compares the window it leaves with QB64pe's. At the end the window shows:

```text
You stand where two passages meet.
Do you go left or right? right
A gem shines on the floor. You pick it up!

Press any key to continue
```
<!-- end generated -->

## Try it yourself

- Add a third way, `STRAIGHT` or `S`, with something of its own to find.
- Run the program and type `Right`, then `r`, then `rite`. Which answers does it understand?
- In the first program of this chapter, print a different message when the player asks for exactly 1 gem.

## New words

- [`IF … THEN`](../../reference/entries/if.md), [`ELSE`](../../reference/entries/if.md),
  [`ELSEIF`](../../reference/entries/if.md) and [`END IF`](../../reference/entries/if.md) run lines only when a
  condition is true.
- `=`, `<>`, `<`, `>`, `<=` and `>=` compare two values.
- [`OR`](../../reference/entries/or.md) and [`AND`](../../reference/entries/and.md) join two conditions.
- [`UCASE$`](../../reference/entries/ucase-str.md) gives a string in capital letters.

Back: [2. Variables](02-variables.md). Next: [4. Loops](04-loops.md)

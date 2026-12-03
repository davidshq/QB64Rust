# Show a menu

The program shows a numbered menu, does what the choice asks, and shows the menu again until the choice is Quit.

<!-- begin generated: recipe:menu -->
```qb64
DIM choice AS STRING

DO
    PRINT
    PRINT "1. Start a new game"
    PRINT "2. Show the rules"
    PRINT "3. Quit"
    LINE INPUT "Your choice: "; choice
    PRINT
    SELECT CASE _TRIM$(choice)
        CASE "1"
            PRINT "Starting a new game..."
        CASE "2"
            PRINT "Guess the number from 1 to 100 in seven tries."
        CASE "3"
            PRINT "Goodbye."
        CASE ELSE
            PRINT "Please type 1, 2 or 3."
    END SELECT
LOOP UNTIL _TRIM$(choice) = "3"
SYSTEM
```

Output:

```text

1. Start a new game
2. Show the rules
3. Quit
Your choice: 
Guess the number from 1 to 100 in seven tries.

1. Start a new game
2. Show the rules
3. Quit
Your choice: 
Please type 1, 2 or 3.

1. Start a new game
2. Show the rules
3. Quit
Your choice: 
Starting a new game...

1. Start a new game
2. Show the rules
3. Quit
Your choice: 
Goodbye.
```
<!-- end generated -->

The test types `2`, `7`, `1` and `3`, one per line. The output above does not show them being typed.

## How it works

The [`DO`](../../reference/entries/do.md) … `LOOP UNTIL` loop shows the menu at least once, and again after each
choice, until the choice is 3.

[`LINE INPUT`](../../reference/entries/line-input.md) reads the choice as text, so any answer is accepted.
[`_TRIM$`](../../reference/entries/_trim-str.md) removes spaces around it, so ` 2 ` counts as `2`.
[`SELECT CASE`](../../reference/entries/select-case.md) then runs the lines of the matching `CASE`, and
`CASE ELSE` catches every other answer.

Reading the choice as text, not as a number, keeps a menu simple: a letter or an empty line is just another
answer that `CASE ELSE` handles.

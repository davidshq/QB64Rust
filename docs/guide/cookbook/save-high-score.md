# Save a high score

The program keeps the best score in a file, so that it lasts after the program ends. Three games in a row each
load the best score, compare it with their own, and save it when they beat it.

<!-- begin generated: recipe:save-high-score -->
```qb64
CONST SCORE_FILE = "highscore.txt"

' Start this demonstration with no saved score.
IF _FILEEXISTS(SCORE_FILE) THEN KILL SCORE_FILE

' Three games in a row, each with its final score.
FinishGame 800
FinishGame 1250
FinishGame 1100
SYSTEM

SUB FinishGame (score AS LONG)
    DIM best AS LONG
    best = LoadBest
    PRINT "Score:"; score; "- best so far:"; best
    IF score > best THEN
        SaveBest score
        PRINT "  A new best score, saved."
    END IF
END SUB

FUNCTION LoadBest& ()
    DIM best AS LONG
    IF _FILEEXISTS(SCORE_FILE) THEN
        OPEN SCORE_FILE FOR INPUT AS #1
        INPUT #1, best
        CLOSE #1
    END IF
    LoadBest& = best
END FUNCTION

SUB SaveBest (best AS LONG)
    OPEN SCORE_FILE FOR OUTPUT AS #1
    WRITE #1, best
    CLOSE #1
END SUB
```

Output:

```text
Score: 800 - best so far: 0 
  A new best score, saved.
Score: 1250 - best so far: 800 
  A new best score, saved.
Score: 1100 - best so far: 1250 
```
<!-- end generated -->

## How it works

The score file is named once, by [`CONST`](../../reference/entries/const.md), so every part of the program uses the
same name.

`LoadBest&` reads the score. [`_FILEEXISTS`](../../reference/entries/_fileexists.md) tells whether the file is there
yet. When it is, [`OPEN`](../../reference/entries/open.md) `FOR INPUT` opens it for reading as file number 1,
[`INPUT #`](../../reference/entries/input.md) reads the number, and [`CLOSE`](../../reference/entries/close.md)
closes it. When there is no file, the best score is 0, the value a new variable starts with.

`SaveBest` writes the score. `OPEN … FOR OUTPUT` makes the file empty, or creates it, and
[`WRITE #`](../../reference/entries/write.md) writes the number in a form `INPUT #` reads back.

At its start, the program deletes the file with [`KILL`](../../reference/entries/kill.md), so that each run of the
demonstration begins with no score. A game would leave that line out.

## Tips

`KILL` raises error 53, "File not found", when the file does not exist. Checking with `_FILEEXISTS` first avoids
it.
<!-- src: language/file-io "File-system statements"; tests\reference\examples\kill_1 -->

[`FREEFILE`](../../reference/entries/freefile.md) gives a file number that is not in use. A larger program uses it
instead of a fixed `#1`, so that two parts of the program never open the same number.
<!-- src: language/file-io "File functions"; tests\reference\examples\freefile_1 -->

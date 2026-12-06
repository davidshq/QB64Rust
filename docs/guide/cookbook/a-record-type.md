# Keep related values together

The program keeps each player's nickname, score and lives together in one record, makes an array of three
players, and finds the best one.

<!-- begin generated: recipe:a-record-type -->
```qb64
' A player: several values kept together under one name.
TYPE Player
    nickname AS STRING * 10
    score AS LONG
    lives AS INTEGER
END TYPE

DIM team(1 TO 3) AS Player, best AS Player, i AS INTEGER

team(1).nickname = "Rocket": team(1).score = 1200: team(1).lives = 2
team(2).nickname = "Comet": team(2).score = 3400: team(2).lives = 0
team(3).nickname = "Nova": team(3).score = 2100: team(3).lives = 3

FOR i = 1 TO 3
    PRINT team(i).nickname; team(i).score; team(i).lives
    IF team(i).score > best.score THEN best = team(i)
NEXT
PRINT "Best: "; RTRIM$(best.nickname); ", with"; best.score; "points"
SYSTEM
```

Output:

```text
Rocket     1200  2 
Comet      3400  0 
Nova       2100  3 
Best: Comet, with 3400 points
```
<!-- end generated -->

## How it works

[`TYPE`](../../reference/entries/type.md) `Player` … `END TYPE` defines a new type made of three fields. `DIM team(1
TO 3) AS Player` makes an array of three such records, and `team(2).score` is the score of the second player.

`best = team(i)` copies a whole record, every field at once. The program keeps a copy of the best player so far,
whose score starts at 0.

## Tips

A `STRING * 10` field always holds 10 characters: a shorter text is padded with spaces, and a longer one is cut.
[`RTRIM$`](../../reference/entries/rtrim-str.md) removes the spaces when the text is printed inside a sentence.
<!-- src: language/fixed-length-strings "Assignment to a fixed-length string"; tests\reference\examples\string_1 -->

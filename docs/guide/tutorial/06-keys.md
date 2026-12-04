# 6. Keys

In this chapter the player walks around an empty room with the arrow keys, and the walls keep them in.

## Where the player stands

The room is a grid of tiles, 15 columns across and 11 rows down, with a wall all round the edge. Two variables
say where the player stands: `row`, counted from 1 at the top, and `col`, counted from 1 at the left. The player
starts in the middle:

```qb64
row = 6
col = 8
```

To draw the player, the program turns the row and column into pixels. Column 1 starts at x = 0, column 2 at
x = 32, so column `col` starts at `(col - 1) * TILE`. The rows work the same way down.

## The game loop

Every game has a loop at its heart, called the game loop. Each time round, it draws the screen, waits for the
player, and changes what the player changed. This one goes round until the player presses Esc.

At the top of the loop, [`CLS`](../../reference/entries/cls.md) clears the window, so that the player is not
drawn twice when they move. Then four filled boxes draw the walls along the edges, and a filled circle the
player.

## Waiting for a key

[`INKEY$`](../../reference/entries/inkey-str.md) gives the key the player pressed, as a string. When no key was
pressed, it gives the empty string `""`. It does not wait. So the program asks again and again, until it gets a
key:

```qb64
DO
    k = INKEY$
    _LIMIT 30
LOOP WHILE k = ""
```

[`_LIMIT`](../../reference/entries/_limit.md) `30` slows the loop to at most 30 times a second. Without it, the
loop would ask millions of times a second, and keep the computer busy doing nothing.

## The arrow keys

A letter key gives a string of one character, such as `"q"`. An arrow key gives two: the character with the
number 0, then a number for the key. [`LEN`](../../reference/entries/len.md) gives the length of a string, and
[`ASC`](../../reference/entries/asc.md)`(k, 2)` the number of its second character. Up is 72, down 80, left 75
and right 77. The program gives them names with `CONST`, so that its lines say which key they mean.

[`SELECT CASE`](../../reference/entries/select-case.md) picks one of several ways by a value. It is like a long
`IF` … `ELSEIF`, but easier to read when every condition compares the same value:

```qb64
SELECT CASE ASC(k, 2)
    CASE KEY_UP
        IF row > 2 THEN row = row - 1
    CASE KEY_DOWN
        IF row < ROWS - 1 THEN row = row + 1
```

The `IF` inside each `CASE` is the wall. Row 1 is the top wall, so the player may move up only while they are
below row 2.

[`CHR$`](../../reference/entries/chr-str.md) is the opposite of `ASC`: it gives the character with a number.
Esc is the character 27, so the loop ends with:

```qb64
LOOP UNTIL k = CHR$(KEY_ESC)
```

## SYSTEM, not END

The program ends with [`SYSTEM`](../../reference/entries/system.md) instead of `END`. `SYSTEM` closes the window
at once, without "Press any key to continue". A game uses it, because the player has already pressed Esc to
leave. `END` suits a program whose last lines the reader still has to read.

## The whole program

The test pressed up twice, left eight times and down once, then Esc. The player went up and left, stopped at the
left wall after six steps, and went one down:

<!-- begin generated: tutorial:c06-walk -->
```qb64
' Gem Hunt, chapter 6: walk around an empty room with the arrow keys. Esc ends.
OPTION _EXPLICIT
CONST TILE = 32, COLUMNS = 15, ROWS = 11
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)
DIM row AS INTEGER
DIM col AS INTEGER
DIM k AS STRING

SCREEN _NEWIMAGE(COLUMNS * TILE, ROWS * TILE + TILE, 32)
_TITLE "Gem Hunt"
row = 6
col = 8

DO
    ' Draw the room: a wall along each edge, then the player.
    CLS
    LINE (0, 0)-(COLUMNS * TILE - 1, TILE - 1), WALL_COLOR, BF
    LINE (0, (ROWS - 1) * TILE)-(COLUMNS * TILE - 1, ROWS * TILE - 1), WALL_COLOR, BF
    LINE (0, 0)-(TILE - 1, ROWS * TILE - 1), WALL_COLOR, BF
    LINE ((COLUMNS - 1) * TILE, 0)-(COLUMNS * TILE - 1, ROWS * TILE - 1), WALL_COLOR, BF
    CIRCLE ((col - 1) * TILE + TILE / 2, (row - 1) * TILE + TILE / 2), 12, PLAYER_COLOR
    PAINT ((col - 1) * TILE + TILE / 2, (row - 1) * TILE + TILE / 2), PLAYER_COLOR
    _PRINTSTRING (8, ROWS * TILE + 8), "Arrow keys walk. Esc ends."

    ' Wait for a key, without keeping the computer busy.
    DO
        k = INKEY$
        _LIMIT 30
    LOOP WHILE k = ""

    ' An arrow key gives two characters: CHR$(0), then the key's code.
    IF LEN(k) = 2 THEN
        SELECT CASE ASC(k, 2)
            CASE KEY_UP
                IF row > 2 THEN row = row - 1
            CASE KEY_DOWN
                IF row < ROWS - 1 THEN row = row + 1
            CASE KEY_LEFT
                IF col > 2 THEN col = col - 1
            CASE KEY_RIGHT
                IF col < COLUMNS - 1 THEN col = col + 1
        END SELECT
    END IF
LOOP UNTIL k = CHR$(KEY_ESC)
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's, after it presses `up`, `up`, `left`, `left`, `left`, `left`, `left`, `left`, `left`, `left`, `down`, `esc`.
<!-- end generated -->

## Try it yourself

- Let the player move with the letters `W`, `A`, `S` and `D` as well as the arrow keys. A letter key gives one
  character, so it needs a `SELECT CASE` of its own, after the `IF LEN(k) = 2` … `END IF`. Use `UCASE$`, so that
  `w` works as well as `W`.
- Draw a gem at row 3, column 3, and print "A gem!" when the player stands on it.
- Let the letter `Q` end the game as well as Esc.

## New words

- [`CLS`](../../reference/entries/cls.md) clears the window.
- [`INKEY$`](../../reference/entries/inkey-str.md) gives the key pressed, or `""` when there was none.
- [`_LIMIT`](../../reference/entries/_limit.md) keeps a loop to a number of times a second.
- [`LEN`](../../reference/entries/len.md) gives the length of a string.
- [`ASC`](../../reference/entries/asc.md) gives the number of a character, and
  [`CHR$`](../../reference/entries/chr-str.md) the character of a number.
- [`SELECT CASE`](../../reference/entries/select-case.md), [`CASE`](../../reference/entries/select-case.md) and
  [`END SELECT`](../../reference/entries/select-case.md) pick one of several ways by a value.
- [`SYSTEM`](../../reference/entries/system.md) ends the program and closes the window at once.

Back: [5. A window](05-a-window.md). Next: [7. The map](07-the-map.md)

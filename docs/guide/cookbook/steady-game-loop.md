# Run a game loop at a steady speed

The program bounces a ball around the window for three seconds: 180 frames, 60 to a second.

<!-- begin generated: recipe:steady-game-loop -->
```qb64
' A ball that bounces off the edges, moved 60 times a second for three seconds.
CONST W = 320, H = 200, R = 8, FRAMES = 180
DIM x AS SINGLE, y AS SINGLE, dx AS SINGLE, dy AS SINGLE, frame AS INTEGER

SCREEN _NEWIMAGE(W, H, 32)
x = 40: y = 50: dx = 3: dy = 2

_DISPLAY
FOR frame = 1 TO FRAMES
    ' Move the ball, and turn it round at an edge.
    x = x + dx: y = y + dy
    IF x < R OR x > W - 1 - R THEN dx = -dx: x = x + 2 * dx
    IF y < R OR y > H - 1 - R THEN dy = -dy: y = y + 2 * dy

    ' Draw the frame and show it.
    CLS , _RGB32(0, 40, 0)
    CIRCLE (x, y), R, _RGB32(255, 255, 255)
    PAINT (x, y), _RGB32(255, 255, 255)
    _PRINTSTRING (4, 4), "Frame" + STR$(frame)
    _DISPLAY

    _LIMIT 60 ' wait so that the loop runs 60 times a second
NEXT
SYSTEM
```

The program runs in a window. The test compares the screen it leaves with QB64pe's.
<!-- end generated -->

## How it works

A game loop does the same three things each frame: it moves things, draws the frame, and waits until it is time
for the next one.

Moving: the ball's place `x, y` changes by `dx, dy` each frame. At an edge, the program turns the step round, and
moves the ball back inside the window.

Drawing: [`CLS`](../../reference/entries/cls.md) clears the frame to the background color,
[`CIRCLE`](../../reference/entries/circle.md) and [`PAINT`](../../reference/entries/paint.md) draw the filled
ball, and [`_DISPLAY`](../../reference/entries/_display.md) shows the finished frame, as in
[Move a sprite without flicker](move-a-sprite.md).

Waiting: [`_LIMIT`](../../reference/entries/_limit.md) `60` waits as long as it takes for the loop to run 60 times
a second. A frame that took longer than a sixtieth of a second is not waited for. Without `_LIMIT`, the ball would
cross the window in a moment on a fast computer.

## Tips

`_LIMIT` waits in a way that leaves the processor free for other programs, where an empty loop that watches
[`TIMER`](../../reference/entries/timer.md) keeps it busy.
<!-- src: language/screen-output "Pacing statements"; read: libqb\internal\c\libqb\src\datetime.cpp:110-168 -->

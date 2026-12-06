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

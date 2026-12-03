' Move an @ around the screen with the arrow keys. Esc ends.
CONST KEY_UP = 72, KEY_DOWN = 80, KEY_LEFT = 75, KEY_RIGHT = 77, KEY_ESC = 27
DIM x AS INTEGER, y AS INTEGER, k AS STRING

x = 40: y = 12
DO
    CLS
    PRINT "Arrow keys move the @. Esc ends."
    LOCATE y, x: PRINT "@";

    ' Wait for a key, without keeping the processor busy.
    DO
        k = INKEY$
        _LIMIT 60
    LOOP WHILE k = ""

    ' An arrow key gives two characters: CHR$(0), then its code.
    IF LEN(k) = 2 THEN
        SELECT CASE ASC(k, 2)
            CASE KEY_UP: IF y > 2 THEN y = y - 1
            CASE KEY_DOWN: IF y < 24 THEN y = y + 1
            CASE KEY_LEFT: IF x > 1 THEN x = x - 1
            CASE KEY_RIGHT: IF x < 80 THEN x = x + 1
        END SELECT
    END IF
LOOP UNTIL k = CHR$(KEY_ESC)
SYSTEM

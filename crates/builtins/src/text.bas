$EXTENSIONS:MODULES, COLLECTIONS
' The standard module Text (OpenSpec change utf8-strings, spec library/text): a string's characters, which are
' code points, where the functions of QB64pe count bytes. Its helpers are C++, in the code generator's text_rt.h,
' which a program that imports Text gets. A helper gets a string as the address of its bytes, so each one is also
' given the length.
MODULE Text
EXPORT Count, Left, Right, Mid, Char, Code, Codes, FromCodes, Valid, Cp437ToUtf8, Utf8ToCp437

DECLARE LIBRARY
    FUNCTION qbr_text_chars& (s AS STRING, BYVAL n AS LONG)
    FUNCTION qbr_text_offset& (s AS STRING, BYVAL n AS LONG, BYVAL chars AS LONG)
    FUNCTION qbr_text_valid& (s AS STRING, BYVAL n AS LONG)
    FUNCTION qbr_text_next& (s AS STRING, BYVAL n AS LONG, BYVAL p AS LONG, stp AS LONG)
    FUNCTION qbr_text_next_in& (s AS STRING, BYVAL n AS LONG, BYVAL p AS LONG, stp AS LONG, BYVAL utf8 AS LONG)
    FUNCTION qbr_text_encode& (BYVAL cp AS LONG, nb AS LONG)
    FUNCTION qbr_text_encode_in& (BYVAL cp AS LONG, nb AS LONG, BYVAL utf8 AS LONG)
    FUNCTION qbr_text_cp437_code& (BYVAL b AS LONG)
END DECLARE

' The number of characters of s.
FUNCTION Count (s AS STRING) RETURNS LONG
    Count = qbr_text_chars&(s, LEN(s))
END FUNCTION

' The first n characters of s, or all of it when it has fewer. Inside this module LEFT$, RIGHT$ and MID$ are the
' built-ins, which count bytes; these functions are called as Text.Left$, Text.Right$ and Text.Mid$.
FUNCTION Left$ (s AS STRING, n AS LONG)
    IF n < 0 THEN ERROR 5: EXIT FUNCTION
    Left$ = LEFT$(s, qbr_text_offset&(s, LEN(s), n))
END FUNCTION

' The last n characters of s, or all of it when it has fewer.
FUNCTION Right$ (s AS STRING, n AS LONG)
    DIM skip AS LONG
    IF n < 0 THEN ERROR 5: EXIT FUNCTION
    skip = qbr_text_chars&(s, LEN(s)) - n
    IF skip < 0 THEN skip = 0
    Right$ = MID$(s, qbr_text_offset&(s, LEN(s), skip) + 1)
END FUNCTION

' n characters of s from the character `start`, the first being 1: fewer when s has no more.
FUNCTION Mid$ (s AS STRING, start AS LONG, n AS LONG)
    DIM first AS LONG, last AS LONG, k AS LONG
    IF start < 1 OR n < 0 THEN ERROR 5: EXIT FUNCTION
    k = n
    IF k > LEN(s) THEN k = LEN(s)
    first = qbr_text_offset&(s, LEN(s), start - 1)
    IF start - 1 > LEN(s) THEN last = first ELSE last = qbr_text_offset&(s, LEN(s), start - 1 + k)
    Mid$ = MID$(s, first + 1, last - first)
END FUNCTION

' The bytes of the character `cp` in the program's strings; error 5 when they cannot hold it.
FUNCTION Char$ (cp AS LONG)
    DIM nb AS LONG
    Char$ = Bytes$(qbr_text_encode&(cp, nb), nb)
END FUNCTION

' The code point of the first character of s; error 5 for an empty string, as ASC.
FUNCTION Code (s AS STRING) RETURNS LONG
    DIM stp AS LONG
    IF LEN(s) = 0 THEN ERROR 5: EXIT FUNCTION
    Code = qbr_text_next&(s, LEN(s), 1, stp)
END FUNCTION

' The code points of the characters of s, in order.
FUNCTION Codes (s AS STRING) RETURNS LIST OF LONG
    DIM p AS LONG, stp AS LONG
    p = 1
    DO WHILE p <= LEN(s)
        Codes.Add qbr_text_next&(s, LEN(s), p, stp)
        p = p + stp
    LOOP
END FUNCTION

' The string of the characters the list `points` names; error 5 for a number that names none.
FUNCTION FromCodes$ (points AS LIST OF LONG)
    DIM c AS LONG, r AS STRING
    FOR EACH c IN points
        r = r + Char$(c)
    NEXT
    FromCodes$ = r
END FUNCTION

' -1 when every byte of s is part of a character, else 0.
FUNCTION Valid (s AS STRING) RETURNS LONG
    Valid = qbr_text_valid&(s, LEN(s))
END FUNCTION

' The UTF-8 bytes of the code page 437 text s: a byte above 127 becomes its character's bytes.
FUNCTION Cp437ToUtf8$ (s AS STRING)
    DIM i AS LONG, b AS LONG, nb AS LONG, r AS STRING
    FOR i = 1 TO LEN(s)
        b = ASC(s, i)
        IF b < 128 THEN
            r = r + CHR$(b)
        ELSE
            r = r + Bytes$(qbr_text_encode_in&(qbr_text_cp437_code&(b), nb, 1), nb)
        END IF
    NEXT
    Cp437ToUtf8$ = r
END FUNCTION

' The code page 437 bytes of the UTF-8 text s, with `?` for a character code page 437 has not and for a byte that
' is no character.
FUNCTION Utf8ToCp437$ (s AS STRING)
    DIM p AS LONG, stp AS LONG, c AS LONG, nb AS LONG, v AS LONG, r AS STRING
    p = 1
    DO WHILE p <= LEN(s)
        c = qbr_text_next_in&(s, LEN(s), p, stp, 1)
        v = qbr_text_encode_in&(c, nb, 0)
        IF nb = 0 OR (c = 65533 AND stp = 1) THEN r = r + "?" ELSE r = r + CHR$(v)
        p = p + stp
    LOOP
    Utf8ToCp437$ = r
END FUNCTION

' The `nb` bytes packed in `v` (a helper gives them so), the first in its lowest 8 bits; error 5 when there are none.
FUNCTION Bytes$ (v AS LONG, nb AS LONG)
    DIM u AS _UNSIGNED LONG, i AS LONG, r AS STRING
    IF nb = 0 THEN ERROR 5: EXIT FUNCTION
    u = _CAST(_UNSIGNED LONG, v)
    FOR i = 1 TO nb
        r = r + CHR$(u AND 255)
        u = u \ 256
    NEXT
    Bytes$ = r
END FUNCTION

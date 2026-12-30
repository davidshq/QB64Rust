# Read a number safely

The program asks for an age, and asks again until the answer is a whole number from 1 to 120.

<!-- begin generated: recipe:read-a-number -->
```qb64
DIM answer AS STRING, age AS LONG

' Ask until the answer is a whole number from 1 to 120.
DO
    LINE INPUT "How old are you? "; answer
    PRINT
    IF IsWholeNumber(answer) THEN
        age = VAL(answer, LONG)
        IF age >= 1 AND age <= 120 THEN EXIT DO
    END IF
    PRINT "Please type a whole number from 1 to 120."
LOOP
PRINT "Next year you will be"; age + 1
SYSTEM

' True when s is one or more digits and nothing else, spaces around them aside.
FUNCTION IsWholeNumber% (s AS STRING)
    DIM t AS STRING, i AS INTEGER
    t = _TRIM$(s)
    IF LEN(t) = 0 OR LEN(t) > 9 THEN EXIT FUNCTION
    FOR i = 1 TO LEN(t)
        IF ASC(t, i) < 48 OR ASC(t, i) > 57 THEN EXIT FUNCTION
    NEXT
    IsWholeNumber% = -1
END FUNCTION
```

Output:

```text
How old are you? 
Please type a whole number from 1 to 120.
How old are you? 
Please type a whole number from 1 to 120.
How old are you? 
Please type a whole number from 1 to 120.
How old are you? 
Next year you will be 38 
```
<!-- end generated -->

The test types `thirty`, `12x`, `0` and ` 37`, one per line. The output above does not show them being typed.

## How it works

The program reads the answer as text with [`LINE INPUT`](../../reference/entries/line-input.md), so that any
answer at all is accepted, and checks it before using it.

The function `IsWholeNumber` first removes the spaces around the text with
[`_TRIM$`](../../reference/entries/_trim-str.md). It then looks at each character with
[`ASC`](../../reference/entries/asc.md)`(t, i)`, which gives the code of the character at position `i`. The digits
0 to 9 have the codes 48 to 57. Any other character makes the function return 0, which means false, through
[`EXIT FUNCTION`](../../reference/entries/exit.md). More than nine digits are refused too, so the number always
fits.

Only then does [`VAL`](../../reference/entries/val.md) turn the text into a number, a whole one because of the
`LONG`, and the program checks its range. [`EXIT DO`](../../reference/entries/exit.md) leaves the loop once the answer is good.

## Tips

`VAL` alone does not tell a good answer from a bad one. It reads as far as it can and ignores the rest, so
`VAL("12x")` is 12 and `VAL("thirty")` is 0.
<!-- src: tests\corpus\slice\s26_val_len_radix; tests\reference\examples\val_1 -->

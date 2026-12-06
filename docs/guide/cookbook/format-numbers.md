# Format numbers

The program prints an amount of money, a number with two decimal places, a percentage, a number with no space
before it, and a number with leading zeros.

<!-- begin generated: recipe:format-numbers -->
```qb64
DIM price AS DOUBLE, ratio AS SINGLE, n AS INTEGER

price = 1234.5
PRINT USING "Price:$$#,###.##"; price
PRINT USING "Two places:####.##"; 3.14159
ratio = 0.8765
PRINT USING "Done:###%"; ratio * 100

' A number with no space before it, and with leading zeros.
n = 7
PRINT "Level "; _TRIM$(STR$(n)); " of 20"
PRINT "File: save"; RIGHT$("000" + _TRIM$(STR$(n)), 3); ".dat"
SYSTEM
```

Output:

```text
Price: $1,234.50
Two places:   3.14
Done: 88%
Level 7 of 20
File: save007.dat
```
<!-- end generated -->

## How it works

[`PRINT USING`](../../reference/entries/print-using.md) prints numbers by a pattern. Each `#` is a place for a
digit, `.` places the decimal point, a `,` before the point puts commas between thousands, and `$$` puts a dollar
sign just before the first digit. Text around the pattern, such as `Price:` and `%`, is printed as it is. A number
is rounded to the places the pattern has.

[`STR$`](../../reference/entries/str-str.md) turns a number into text, with a space before it where a minus sign
would go. [`_TRIM$`](../../reference/entries/_trim-str.md) removes that space. For leading zeros, the program puts
`"000"` before the digits and keeps the last three characters with [`RIGHT$`](../../reference/entries/right-str.md).

## Tips

A number too large for its pattern is still printed whole, with a `%` before it to show that it did not fit.
<!-- src: language/print-using "Formats, as the runtime prints them"; tests\reference\examples\print-using_1 -->

# Read a line of text

The program asks for a name, reads the whole line the user types, and answers with it.

<!-- begin generated: recipe:read-a-line -->
```qb64
DIM who$
LINE INPUT "What is your name? "; who$
PRINT
PRINT "Hello, "; who$; "!"
PRINT "Your name has"; LEN(who$); "characters."
SYSTEM
```

Output:

```text
What is your name? 
Hello, Ada Lovelace!
Your name has 12 characters.
```
<!-- end generated -->

The test feeds the program the line `Ada Lovelace`, so the output above does not show it being typed.

## How it works

[`DIM`](../../reference/entries/dim.md) `who$` declares the string variable before it is used, as a new project
asks for every variable.

[`LINE INPUT`](../../reference/entries/line-input.md) prints its prompt, waits for the user to press Enter, and puts
everything typed into the string variable `who$`, commas and quotes included. The `;` after the prompt keeps the
cursor on the prompt's line.

The next [`PRINT`](../../reference/entries/print.md) with nothing after it ends that line. Then `PRINT` joins text and
values with `;`. [`LEN`](../../reference/entries/len.md) gives the number of characters in the string. A number
printed by `PRINT` gets a space before it and one after it.

The program ends with [`SYSTEM`](../../reference/entries/system.md), which closes it at once.
[`END`](../../reference/entries/end.md) would wait for a key first in a console program.

## Tips

To read a number, use [`INPUT`](../../reference/entries/input.md) with a numeric variable instead. `INPUT` splits
the line at commas, so a name such as "Lovelace, Ada" needs `LINE INPUT`.
<!-- src: tests\reference\examples\line-input_1; tests\reference\examples\input_1 -->

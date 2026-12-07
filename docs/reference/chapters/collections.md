# Lists and maps

A list holds any number of items of one type, in order, numbered from 0: the names of the players, the moves of a
turn. It grows and shrinks as a program adds and removes items, so no `REDIM _PRESERVE` is needed. Lists and maps
are a language extension: a file uses them after `$EXTENSIONS:COLLECTIONS`. This chapter covers lists; maps are
being built, and so far a map can be declared but has no operations.

The pages of this area: [LIST](../entries/list.md), [$EXTENSIONS](../entries/meta-extensions.md).

## Declaring a list

`DIM names AS LIST OF STRING` declares an empty list of strings. The item type is any type a variable may have but
`_BIT` and `STRING * n`: a number, a `STRING`, a `TYPE`, an enum, or a list again, as in `LIST OF LIST OF LONG`.
`DIM ages AS MAP OF STRING TO LONG` declares a map, whose key is a `STRING`, an integer type or an enum.
<!-- src: language/collections "The LIST and MAP types"; language/collections "What may be an item"; language/collections "What may be a key" -->

No word is reserved for this. `MAP`, `OF` and the names of the operations stay free for variables, and in a file
with the extension on, so does `LIST`. A list may share its name with an array: `names[0]` is the list's item and
`names(0)` the array's element.
<!-- src: language/collections "LIST, MAP and OF are not reserved"; language/collections "A collection variable's name" -->

<!-- begin generated: example:list_1 -->
```qb64
$EXTENSIONS:COLLECTIONS
DIM names AS LIST OF STRING
names = ["Cy", "Ann"]
names.Add "Bob"
names.Sort
FOR i = 0 TO names.Count - 1
    PRINT i; names[i]
NEXT
names[0] = "Abe"
PRINT names.Find("Bob"); names.Has("Ann")
END
```

Not run: QB64pe rejects a file with a $EXTENSIONS line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v85_d5_list_operations, v85_d2_list_items and v85_d9_list_literal.
<!-- end generated -->

## Items and operations

An item is written in square brackets: `names[0]` reads the first item, and `names[1] = "Bea"` replaces the second.
An index outside the list raises error 9, "Subscript out of range", as an array's subscript does. The operations
are written after a dot: `names.Add "Cy"`, `names.Count`, `names.Sort`. The page [LIST](../entries/list.md) lists
them.
<!-- src: language/collections "A list's items by index"; language/collections "An operation is named after a dot"; language/collections "Adding and removing a list's items"; language/collections "Asking a list"; language/collections "Sorting a list" -->

`ToArray` and `FromArray` copy between a list and a one-dimensional array, so a program can hand a list to code
that takes an array.
<!-- src: language/collections "A list and an array" -->

## A list is a value

`b = a` copies the list: `b` gets its own copy of every item, and a later `b.Add` leaves `a` as it was. This is how
a string behaves, and not how a list behaves in Python or JavaScript, where both names would share one list. A list
passed to a SUB is passed by reference, as a variable is, so the SUB changes the caller's list; in parentheses it
is passed as a copy.
<!-- src: language/collections "A list is a value"; language/collections "A list as an argument" -->

An item passed to a SUB or FUNCTION, as in `CALL Older(people[0])`, is copied in and copied back: the procedure
gets a copy, and when it returns the copy is stored into the same index or key. If the procedure removed that item,
the copy back raises error 9 at the line of the call. An item in its own parentheses, `CALL Older((people[0]))`, is
passed as a copy and is not copied back.
<!-- src: language/collections "An item as an argument" -->

A list literal, `["Ann", "Bob"]`, builds a list where a list is expected: in an assignment, as an argument, and as
the value of `Add` or `Insert`. Its values are converted to the item type of the list it goes to.
<!-- src: language/collections "A list literal"; language/collections "Where a list literal may stand" -->

## What a list is not

A whole list is no number and no string: it cannot be printed, compared, read by `INPUT`, written to a file, or
given to a built-in, and the error names its type. Print its items one by one, and use `.Count` for its length. An
item cannot be the target of `INPUT`, `READ`, `SWAP` and the other statements that store into a variable; read into
a variable and assign it to the item.
<!-- src: language/collections "What a list or a map is refused for"; language/collections "An item is not every statement's target" -->

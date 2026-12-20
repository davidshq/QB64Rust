# Lists and maps

A list holds any number of items of one type, in order, numbered from 0: the names of the players, the moves of a
turn. It grows and shrinks as a program adds and removes items, so no `REDIM _PRESERVE` is needed. Lists and maps
are a language extension: a file uses them after `$EXTENSIONS:COLLECTIONS`. A map holds values found by a key, such
as each player's score by name.

The pages of this area: [LIST](../entries/list.md), [MAP](../entries/map.md),
[$EXTENSIONS](../entries/meta-extensions.md).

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

Where the extension `CALLPARENS` is on too, as in the edition `next`, an operation written as a statement takes
its arguments in parentheses, as a SUB call does there: `names.Add("Cy")`, `grid[0].Add(5)`, `names.Clear()` or
`names.Clear`. `names.Add "Cy"` is then an error that shows `names.Add("Cy")`.
<!-- src: language/collections "An operation statement takes parentheses where CALLPARENS is on"; verification\v86_c1_list_operations -->

`ToArray` and `FromArray` copy between a list and a one-dimensional array, so a program can hand a list to code
that takes an array.
<!-- src: language/collections "A list and an array" -->

## A list is a value

`b = a` copies the list: `b` gets its own copy of every item, and a later `b.Add` leaves `a` as it was. This is how
a string behaves, and not how a list behaves in Python or JavaScript, where both names would share one list. A list
passed to a SUB is passed by reference, as a variable is, so the SUB changes the caller's list; in parentheses it
is passed as a copy. A SUB or FUNCTION defined in a file with the extension `PARAMS` on gets a copy always, so
it changes the caller's list only through a `BYREF` parameter, as `SUB Fill (BYREF names AS LIST OF STRING)`
called by `Fill BYREF names` ([Procedures](procedures.md#copied-arguments-and-byref)).
<!-- src: language/collections "A list and a map are values"; language/collections "A collection as an argument"; tests\frontend\params_ir.bas -->

An item passed to a SUB or FUNCTION, as in `CALL Older(people[0])`, is copied in and copied back: the procedure
gets a copy, and when it returns the copy is stored into the same index or key. If the procedure removed that item,
the copy back raises error 9 at the line of the call. An item in its own parentheses, `CALL Older((people[0]))`, is
passed as a copy and is not copied back. Where the procedure's file has `PARAMS` on, an item is passed as a copy
and not copied back, and a `BYREF` item is copied in and back as above. A whole member array of an item, as in
`CALL Cells(people[0].scores())`, is copied in and back in the same way. Passed twice in one call, the item or
array gives each parameter a copy of its own, and the copy of the last one is what stays.
<!-- src: language/collections "An item as an argument"; tests\frontend\params_ir.bas -->

A list literal, `["Ann", "Bob"]`, builds a list where a list is expected: in an assignment, as an argument, and as
the value of `Add` or `Insert`. Its values are converted to the item type of the list it goes to.
<!-- src: language/collections "A list literal"; language/collections "Where a list literal may stand" -->

## Maps

`ages["Ann"] = 30` stores a value under a key, adding the key when the map does not hold it. `ages["Ann"]` reads
it, and a key the map does not hold raises error 9, so `ages.Has("Bob")` asks first. A map keeps its keys in the
order they were first added, and `Keys` and `Values` give them as new lists in that order. A map is a value as a
list is: `b = a` copies it, and a map passed to a SUB is passed by reference, or as a copy where `PARAMS` is on.
<!-- src: language/collections "A map's values by key"; language/collections "A map's operations"; language/collections "A map keeps the order its keys were added in"; language/collections "A list and a map are values" -->

<!-- begin generated: example:map_1 -->
```qb64
$EXTENSIONS:COLLECTIONS
DIM counts AS MAP OF STRING TO LONG
DIM words AS LIST OF STRING
words = ["red", "blue", "red", "green", "red"]
FOR i = 0 TO words.Count - 1
    w$ = words[i]
    IF counts.Has(w$) THEN counts[w$] = counts[w$] + 1 ELSE counts[w$] = 1
NEXT
DIM k AS LIST OF STRING
k = counts.Keys
FOR i = 0 TO k.Count - 1
    PRINT k[i]; counts[k[i]]
NEXT
PRINT counts.Has("blue"); counts.Count
END
```

Not run: QB64pe rejects a file with a $EXTENSIONS line (DIVERGENCES-QB64PE.md D-085), so this example has no recording; it is built, not run. What it shows is run in verification\v85_e4_maps.
<!-- end generated -->

## An item is a place

An item can be used as the variable it holds. `people[0].age = 40` changes a member of the record in the list,
`grid[0].Add 5` adds to the first list of a list of lists, and `index["a"].Add "apple"` adds to the list stored
under a key. The change goes into the list or map itself, not into a copy. Each index and key on the way is
checked from left to right, and one that is not there raises error 9 and changes nothing. When a FUNCTION in an
index, a key or the value assigned changes the list or map, the item is the one found after the FUNCTION has run.
<!-- src: language/collections "An item is a place" -->

A `TYPE` may have a list or a map as a member, and an array may hold lists or maps. Each starts empty, and copying
the record or the array copies them. A record with a list in it has no fixed bytes, so `GET`, `PUT`, `LEN` and
`_MEM` refuse it.
<!-- src: language/collections "A collection in a TYPE"; language/collections "An array of collections" -->

## Lists of shared records

With the language extension `REFTYPES`, an item may be a shared record, `cities AS LIST OF City` with `City` a
[`REF TYPE`](../entries/ref-type.md). The list holds references. `b = a` copies the list and not the cities, so both
lists hold the same ones. `FOR EACH c IN cities` gives each city itself, and `cities.Find(c)` and `cities.Has(c)` look
for that very record. `Sort` is refused, since records have no order.
<!-- src: verification\v98_i1_game.bas; verification\v98_d1_ways_out.bas; tests\frontend\reftypes_out_errors.bas -->

## What a list is not

A whole list is no number and no string: it cannot be printed, compared, read by `INPUT`, written to a file, or
given to a built-in, and the error names its type. Print its items with `FOR EACH`, and use `.Count` for its length. An
item cannot be the target of `INPUT`, `READ`, `SWAP` and the other statements that store into a variable; read into
a variable and assign it to the item.
<!-- src: language/collections "What a list or a map is refused for"; language/collections "An item is not every statement's target" -->

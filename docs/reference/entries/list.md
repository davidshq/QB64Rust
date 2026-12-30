# LIST

`LIST OF type` is a type that holds any number of items of one type, in order, numbered from 0. It is a language
extension of QB64Rust: a file uses it after the line `$EXTENSIONS:COLLECTIONS`.

## Syntax

```text
$EXTENSIONS:COLLECTIONS
DIM name AS LIST OF type
name[index]
name[index] = value
name.Operation [arguments]
name = [value, value, ...]
```

## Behavior

`LIST OF type` stands after `AS` in `DIM`, `DIM SHARED`, `STATIC`, `SHARED` and a parameter. The item type is a
number type, `STRING`, a `TYPE`, an enum, or a list or map again, so the types nest: `LIST OF LIST OF LONG`. A new
list is empty.
<!-- src: language/collections "The LIST and MAP types"; language/collections "What may be an item"; verification\v85_d1_list_storage -->

The variable's name has no type suffix. A scalar, an array and a FUNCTION of the same name may stand beside it:
`names[0]` is the list's item and `names(0)` the array's element.
<!-- src: language/collections "A collection variable's name"; verification\v85_d4_list_beside_array -->

`list[index]` reads the item at the index, and `list[index] = value` replaces it. The first item has the index 0,
and the index is rounded as an array's subscript is. The value is converted as an assignment to a variable of the
item's type converts it. A built-in reads an item as it reads a variable: `LEN(names[0])`, `UCASE$(names[0])`,
and `PUT` writes one.
<!-- src: language/collections "A list's items by index"; language/collections "An item is not every statement's target"; verification\v85_d2_list_items; verification\v85_e2_item_reads -->

The operations are written after the list's name and a dot, in any letter case. Where a list variable is visible,
`names.Add` is its operation, before a SUB of that dotted name is looked up. `Count`, `Find` and `Has` give a value;
the others are statements.
<!-- src: language/collections "An operation is named after a dot"; verification\v85_d5_list_operations -->

| Operation | What it does |
|---|---|
| `Add value` | Puts the value after the last item. |
| `Insert index, value` | Puts the value before the item at the index, from 0 to the count. |
| `Remove index` | Takes the item at the index out; the later items move down by one. |
| `Clear` | Takes every item out. |
| `Count` | The number of items, a `LONG`. |
| `Find(value)` | The index of the first item equal to the value, or -1. |
| `Has(value)` | -1 when an item is equal to the value, else 0. |
| `Sort` | Orders the items from smallest to largest; equal items keep their order. |
| `Reverse` | Turns the order of the items around. |
| `ToArray a()` | Makes the dynamic array `a()` hold the items, with the bounds 0 to the count less 1. |
| `FromArray a()` | Makes the list hold the elements of `a()`, lowest index first. |
<!-- src: language/collections "Adding and removing a list's items"; language/collections "Asking a list"; language/collections "Sorting a list"; language/collections "A list and an array" -->

Two items are equal when `=` says so for their type. `Sort` orders numbers by value, strings as `<` compares them,
so capital letters come first, and enum values by their number.
<!-- src: language/collections "Asking a list"; language/collections "Sorting a list"; verification\v85_d5_list_operations -->

`ToArray` and `FromArray` take a one-dimensional array of the item's type. `ToArray` gives the array new bounds as
`REDIM` does, so the array must be dynamic, and in the edition `next` one that `REDIM` may resize. `ToArray` of an empty list releases the array as `ERASE` does: `LBOUND`
and `UBOUND` of it then raise error 9, as they do after `ERASE`. `FromArray` of a dynamic array that is not
allocated raises error 9 and leaves the list as it was.
<!-- src: language/collections "A list and an array"; verification\v85_e1_list_array; verification\v85_b4_erased_bounds -->

A list is a value. `b = a` gives `b` its own copy of every item, so a later change of either one leaves the other
as it is, and `a = a` changes nothing. Both sides have exactly the same type.
<!-- src: language/collections "A list and a map are values"; verification\v85_d8_list_values -->

A list literal, `["Ann", "Bob"]`, is a list, and `[]` an empty one. It takes the item type of where it stands: an
assignment to a list, an argument for a list parameter, or the value of `Add` or `Insert`. Each value is converted
to the item's type, so `nums = [1.6, 2]` stores 2 and 2 in a `LIST OF LONG`.
<!-- src: language/collections "A list literal"; language/collections "Where a list literal may stand"; verification\v85_d9_list_literal -->

`FOR EACH n IN names ... NEXT` runs its body once for each item, in order, with `n` holding a copy of it
([`FOR`](for.md)). It loops over the items the list held when the loop started, so an `Add` in the body does not
make it run longer. `n` takes the items as an assignment would: a `LONG` list into a `DOUBLE` variable works, a
`STRING` list into a number variable is an error. After the loop `n` holds the last item, or is unchanged when the
list was empty.
<!-- src: language/collections "FOR EACH over a list or a map"; verification\v85_e8_for_each; verification\v85_e9_for_each_twin -->

A list passed to a parameter of the same type is passed by reference: the procedure changes the caller's list. A
list in parentheses, or a literal, is passed as a copy. Where the procedure's file has the extension `PARAMS` on,
as in the edition `next`, the procedure always gets a copy, and changes the caller's list only through `BYREF` on
both the parameter and the argument: `SUB Fill (BYREF names AS LIST OF STRING)`, called as `Fill BYREF names`
([BYREF](byref.md)).
<!-- src: language/collections "A collection as an argument"; verification\v85_d8_list_values; verification\v97_c1_collections -->

A FUNCTION may return a list: `FUNCTION Pair (a AS STRING, b AS STRING) RETURNS LIST OF STRING`, whose body
fills it with `Pair.Add a`. Each call gives a new list, which is assigned, passed as an argument or looped over with `FOR
EACH`; `Pair("x", "y").Count` is an error that says to store the list in a variable first
([`FUNCTION`](function.md)).
<!-- src: language/collections "A FUNCTION's result written with RETURNS"; language/collections "An operation is used on a place"; verification\v85_f1_function_results -->

A list lives as long as its variable. One declared in a SUB or FUNCTION is empty at each call, unless it is
`STATIC`. `SWAP` of two lists of one type swaps their items.
<!-- src: language/collections "The life of a collection"; language/collections "What a list or a map is refused for"; verification\v85_d7_list_life; verification\v85_d8_list_values -->

An index outside the list raises error 9, "Subscript out of range", for a read, a store, `Insert` and `Remove`, and
the list is left as it was. Under `RESUME NEXT` a read that failed gives 0 or an empty string, and the statement
runs on. In a store, the value is not computed when the index fails.
<!-- src: language/collections "A list's items by index"; language/collections "Adding and removing a list's items"; language/collections "An operation's error behaves as a built-in function's"; verification\v85_d2_list_items -->

`MAP`, `OF` and the operations' names stay ordinary names, and in a file with the extension on `LIST` is one too.
In a file with the extension off, `LIST` stays a reserved word, as in QB64pe.
<!-- src: language/collections "LIST, MAP and OF are not reserved"; verification\v85_c1_list_as_variable; verification\v85_c2_type_named_list -->

A file with the extension off may still use a list that another file declares, such as a `DIM SHARED` list of the
main file used in a SUB of an included file.
<!-- src: language/collections "Collections where the feature is off" -->

## Errors

These are compile errors:

- `LIST OF` in a file with the extension off: "`LIST OF` is a type of the extension `COLLECTIONS`: turn it on with
  `$EXTENSIONS:COLLECTIONS`". Square brackets there: "square brackets need lists and maps: turn them on with
  `$EXTENSIONS:COLLECTIONS`".
  <!-- src: language/collections "Collections where the feature is off" -->
- `AS LIST STRING`: "expected `OF` after `LIST`: the type is written `LIST OF type`".
  <!-- src: language/collections "The LIST and MAP types" -->
- An item type `STRING * n`: "an item cannot be a `STRING * n`; use `STRING`". An item type `_BIT`: "an item
  cannot be a `_BIT`".
  <!-- src: language/collections "What may be an item" -->
- A suffix on the name: "a name with a type suffix cannot have an `AS` clause".
  <!-- src: language/collections "A collection variable's name" -->
- An assignment, an argument or `SWAP` of another list type: "a `LIST OF INTEGER` cannot take a `LIST OF LONG`: the
  two types must be the same".
  <!-- src: language/collections "A list and a map are values"; language/collections "A collection as an argument" -->
- A literal where no list type is known, `PRINT [1, 2]`: "a list literal needs a list to be stored in: assign it to
  a list variable first".
  <!-- src: language/collections "Where a list literal may stand" -->
- Brackets after a variable that is no list: "only a list or a map takes square brackets: `total` is a `LONG`".
  <!-- src: language/collections "A list's items by index" -->
- A name after the dot that is no operation: "`Push` is no operation of a list; a list has Add, Insert, Remove,
  Clear, Count, Find, Has, Sort, Reverse, ToArray and FromArray". The wrong arguments: "`Insert` is written `Insert
  index, value`". A statement operation as a value: "`Clear` gives no value: it is a statement".
  <!-- src: language/collections "An operation is named after a dot" -->
- `Find`, `Has` and `Sort` on a list of records, lists or maps: "`Has` compares items, and records cannot be
  compared".
  <!-- src: language/collections "Asking a list"; language/collections "Sorting a list" -->
- `ToArray` of a static array: "`ToArray` gives the array new bounds, so `s()` must be dynamic: declare it with
  `REDIM`". An array of another type or of two dimensions is an error too.
  <!-- src: language/collections "A list and an array" -->
- A whole list in arithmetic, `WRITE`, `GET`, `PUT`, `_MEM`, `VARPTR` or a built-in's argument: "`a` is a `LIST OF
  LONG`, which cannot be used here as a whole". In `PRINT` the message says to print the items with `FOR EACH`, in a
  comparison that a list cannot be compared, and in `LEN` that the number of items is `.Count`. A list in `COMMON`,
  in a `CONST`, and as a parameter of `DECLARE LIBRARY` is refused too.
  <!-- src: language/collections "What a list or a map is refused for"; language/collections "A collection as an argument" -->
- An item as the target of `INPUT`, `LINE INPUT`, `READ`, `GET`, `SWAP`, `LSET`, `RSET` or the `MID$` statement:
  "`INPUT` cannot store into a list's item: use a variable, then assign it to the item". As a `FOR` counter: "a
  `FOR` counter cannot be a list's item: use a variable, then assign it to the item".
  <!-- src: language/collections "An item is not every statement's target" -->

At run time, an index outside the list raises error 9, "Subscript out of range".
<!-- src: language/collections "A list's items by index"; verification\v85_d2_list_items -->

## Differences

QB64pe has no lists: it rejects a file with a `$EXTENSIONS` line (D-085). It reserves `LIST` for QBasic's `LIST`
command, which it does not implement; QB64Rust keeps it reserved where the extension is off.
<!-- src: D-085; language/collections "LIST, MAP and OF are not reserved"; verification\v85_a2_dim_list; verification\v85_c1_list_as_variable -->

## Availability

<!-- begin generated: availability -->
Supported. All 2 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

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

## See also

[`$EXTENSIONS`](meta-extensions.md), [`DIM`](dim.md), [`SWAP`](swap.md), [`LEN`](len.md), [`REDIM`](redim.md), [`ERASE`](erase.md), [`LBOUND`](lbound.md), [`UBOUND`](ubound.md), [`KEY`](key.md)

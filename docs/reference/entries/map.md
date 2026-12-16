# MAP

`MAP OF keytype TO type` is a type that holds values found by a key, in the order their keys were added. It is a
language extension of QB64Rust: a file uses it after the line `$EXTENSIONS:COLLECTIONS`.

## Syntax

```text
$EXTENSIONS:COLLECTIONS
DIM name AS MAP OF keytype TO type
name[key]
name[key] = value
name.Operation [arguments]
```

## Behavior

`MAP OF keytype TO type` stands after `AS` where a list may: in `DIM`, `DIM SHARED`, `STATIC`, `SHARED`, a
parameter, a `TYPE` member and an array's element type. The key is a `STRING`, an integer type or an enum. The
value is any type a list's item may be, a list or a map too: `MAP OF STRING TO LIST OF STRING`. A new map is empty.
<!-- src: language/collections "The LIST and MAP types"; language/collections "What may be a key"; language/collections "What may be an item"; verification\v85_e4_maps -->

`map[key] = value` stores the value under the key: it adds the key when the map does not hold it, and replaces the
value when it does. `map[key]` reads the value. The key is converted as an assignment to a variable of the key's
type converts it. A string key's letter case counts: `"ann"` and `"Ann"` are two keys.
<!-- src: language/collections "A map's values by key"; language/collections "What may be a key"; verification\v85_e4_maps -->

A map keeps its keys in the order they were first added. Replacing a value keeps its key's place; a key removed and
added again goes last.
<!-- src: language/collections "A map keeps the order its keys were added in"; verification\v85_e4_maps -->

The operations are written after the map's name and a dot, in any letter case:

| Operation | What it does |
|---|---|
| `Has(key)` | -1 when the map holds the key, else 0. |
| `Remove key` | Takes the key and its value out. |
| `Clear` | Takes every key out. |
| `Count` | The number of keys, a `LONG`. |
| `Keys` | A new list of the keys, in the map's order. |
| `Values` | A new list of the values, in the map's order. |
<!-- src: language/collections "A map's operations"; language/collections "An operation is named after a dot"; verification\v85_e4_maps -->

`Keys` and `Values` give a copy: `k = ages.Keys` makes `k` a `LIST OF STRING` that a later change of `ages` does not
change. They stand where a list is taken, in an assignment or as an argument.
<!-- src: language/collections "A map's operations"; verification\v85_e4_maps -->

`FOR EACH k IN ages ... NEXT` runs its body once for each key, in the map's order, with `k` holding a copy of it
([`FOR`](for.md)). It loops over the keys the map held when the loop started.
<!-- src: language/collections "FOR EACH over a list or a map"; verification\v85_e8_for_each -->

An item is a place: `index["a"].Add "apple"` adds to the list stored under `"a"`, and `pets["Rex"].age = 3`
changes a member of a record value, in the map itself.
<!-- src: language/collections "An item is a place"; verification\v85_e4_maps -->

A map is a value, as a list is: `b = a` gives `b` its own copy of every key and value. A map passed to a parameter
of the same type is passed by reference, and in parentheses as a copy. Where the procedure's file has the
extension `PARAMS` on, it always gets a copy, unless the parameter and the argument are both `BYREF`
([BYREF](byref.md)). `SWAP` of two maps of one type swaps their contents.
<!-- src: language/collections "A list and a map are values"; language/collections "A collection as an argument"; verification\v85_e4_maps; verification\v97_c1_collections -->

A key the map does not hold raises error 9, "Subscript out of range", for a read, `Remove`, and an operation or a
member through it: `index["b"].Add "bee"` adds no key. Under `RESUME NEXT` a read that failed gives 0, an empty
string, or an empty value. A store adds the key and never fails for that reason.
<!-- src: language/collections "A map's values by key"; language/collections "An item is a place"; language/collections "An operation's error behaves as a built-in function's"; verification\v85_e4_maps -->

## Errors

These are compile errors:

- `MAP OF` in a file with the extension off: "`MAP OF` is a type of the extension `COLLECTIONS`: turn it on with
  `$EXTENSIONS:COLLECTIONS`".
  <!-- src: language/collections "Collections where the feature is off" -->
- A map without `TO`: "expected `TO` and the values' type: a map is written `MAP OF keytype TO type`". Without
  `OF`: "expected `OF` after `MAP`: the type is written `MAP OF keytype TO type`".
  <!-- src: language/collections "The LIST and MAP types" -->
- A key of another type: "a map's key is a `STRING`, an integer type or an enum, not `SINGLE`".
  <!-- src: language/collections "What may be a key" -->
- A key or a value that its type does not take, such as a number for a `STRING` key: "cannot store a number in a
  string variable".
  <!-- src: language/collections "A map's values by key" -->
- `Keys` or `Values` where no list is taken, as in `PRINT ages.Keys`: "`ages.Keys` gives a new `LIST OF STRING`:
  store it in a list variable first (`k = ages.Keys`)".
  <!-- src: language/collections "A map's operations" -->
- A list's operation on a map: "`Add` is no operation of a map; a map has Has, Remove, Clear, Count, Keys and
  Values".
  <!-- src: language/collections "An operation is named after a dot" -->
- A map literal, `["a": 1]`: "a map literal (`[key: value]`) is not supported yet: store each key with `m[key] =
  value`".
  <!-- src: language/collections "Where a list literal may stand" -->
- A whole map in `PRINT`, a comparison, `LEN`, `GET`, `PUT`, `_MEM`, `VARPTR`, `COMMON` and a built-in's argument,
  as for a list ([`LIST`](list.md)).
  <!-- src: language/collections "What a list or a map is refused for" -->

At run time, a key the map does not hold raises error 9, "Subscript out of range". A map that would pass
2,147,483,647 keys, or that cannot get the memory for a new key, raises error 7, "Out of memory".
<!-- src: language/collections "A map's values by key"; language/collections "A list's count has a limit"; language/collections "An operation's error behaves as a built-in function's" -->

## Differences

QB64pe has no maps: it rejects a file with a `$EXTENSIONS` line (D-085). `MAP` is no reserved word in either.
<!-- src: D-085; language/collections "LIST, MAP and OF are not reserved"; verification\v85_a3_dim_map -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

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

## See also

[`LIST`](list.md), [`$EXTENSIONS`](meta-extensions.md), [`DIM`](dim.md), [`SWAP`](swap.md), [`TYPE`](type.md)

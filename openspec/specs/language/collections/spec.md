# language/collections Specification

## Purpose
Lists and maps: two built-in types with a declared item type, behind the extension `COLLECTIONS`. This spec
says how they are declared, copied, passed, read and changed, and what they are refused for. It is synced from
the OpenSpec change `lists-and-maps` as that change is built: this version holds what lists and maps do, as
values, as items, in a `TYPE` and in an array, `FOR EACH` over them, and a FUNCTION's result written with
`AS`.

## Requirements

### Requirement: The LIST and MAP types
In a file with `COLLECTIONS` on (spec `compiler/extensions`), `LIST OF type` and `MAP OF keytype TO type`
SHALL be types after `AS` in `DIM`, `DIM SHARED`, `STATIC`, `SHARED`, a parameter, a `TYPE` member and a
FUNCTION's result clause. The item type SHALL itself be any such type, so the types nest. A new variable of
either type SHALL be empty.

#### Scenario: A list and a map
- **WHEN** a program holds `DIM names AS LIST OF STRING`, `DIM ages AS MAP OF STRING TO LONG` and
  `PRINT names.Count; ages.Count`
- **THEN** it compiles and prints ` 0  0`

#### Scenario: Nested types
- **WHEN** a program holds `DIM grid AS LIST OF LIST OF LONG` and
  `DIM index AS MAP OF STRING TO LIST OF STRING`
- **THEN** it compiles

#### Scenario: An unsigned item type
- **WHEN** a program holds `DIM sizes AS LIST OF _UNSIGNED LONG`
- **THEN** it compiles

#### Scenario: OF is missing
- **WHEN** a line is `DIM names AS LIST STRING`, and the program has no `TYPE` named `LIST`
- **THEN** the compile fails at that line with an error that shows the form `LIST OF type`

#### Scenario: A map without TO
- **WHEN** a line is `DIM ages AS MAP OF STRING`
- **THEN** the compile fails at that line with an error that shows the form `MAP OF keytype TO type`

### Requirement: LIST, MAP and OF are not reserved
The feature SHALL reserve no word. `MAP` and `OF` SHALL be words of the language only after `AS`, where `OF`
follows `LIST` or `MAP`; everywhere else, in a file with the feature on or off, they SHALL be ordinary names.
`LIST`, which QB64pe reserves, SHALL be an ordinary name in a file with the feature on, and stay reserved in
a file with it off. The operations' names SHALL be ordinary names.

#### Scenario: An array named map
- **WHEN** a file with `COLLECTIONS` on holds `DIM map(40, 40) AS INTEGER`, `of = 1` and
  `DIM names AS LIST OF STRING`
- **THEN** it compiles

#### Scenario: A TYPE named Map
- **WHEN** a file with `COLLECTIONS` on holds a `TYPE Map` block and `DIM a AS Map`
- **THEN** it compiles, and `a` is a variable of the `TYPE`

#### Scenario: LIST is a name where the feature is on
- **WHEN** a file with `COLLECTIONS` on holds `list = 3`, `DIM list(3) AS LONG`, a `TYPE List` block, or
  a `SUB List` and `List 5`
- **THEN** it compiles, and `KEY LIST` still compiles there

#### Scenario: LIST is no name where the feature is off
- **WHEN** a file with no `$EXTENSIONS` line holds `list = 3` or a `TYPE List` block
- **THEN** the compile fails at that line with "name already in use", as QB64pe's
  (`verification\v85_c1`, `v85_c2`)

#### Scenario: A SUB named Add
- **WHEN** a file with `COLLECTIONS` on defines `SUB Add (n AS LONG)` and holds `Add 3` and `names.Add "x"`
- **THEN** it compiles: the first line calls the SUB and the second adds to the list

### Requirement: Collections where the feature is off
In a file with `COLLECTIONS` off, `AS LIST OF`, `AS MAP OF`, an item in square brackets and a list literal
SHALL be compile errors at their line that name `$EXTENSIONS:COLLECTIONS`. A file with the feature off
SHALL still use a list or a map that another file declares, with its operations: a shared variable, a
parameter's argument, a FUNCTION's result.

#### Scenario: A declaration with the feature off
- **WHEN** a program with no `$EXTENSIONS` line holds `DIM names AS LIST OF STRING`
- **THEN** the compile fails at that line with an error that names `$EXTENSIONS:COLLECTIONS`

#### Scenario: Brackets with the feature off
- **WHEN** a file with no `$EXTENSIONS` line holds `PRINT names[0]`
- **THEN** the compile fails at `[` with an error that names `$EXTENSIONS:COLLECTIONS`

#### Scenario: An included file with the feature off
- **WHEN** the main file has `COLLECTIONS` on and holds `DIM SHARED names AS LIST OF STRING`, and an included
  file with no `$EXTENSIONS` line holds `names.Add "x"` in a SUB
- **THEN** the program compiles, and the SUB adds to the list

### Requirement: What may be an item
An item's type SHALL be a numeric type other than `_BIT`, `STRING`, a `TYPE`, an `ENUM`, a list or a map.
`_BIT` and `STRING * n` as an item type SHALL be compile errors. An item type SHALL be a type that is
declared when the line is read, as a variable's type is.

#### Scenario: A list of records
- **WHEN** `TYPE Person` has `name AS STRING` and `age AS LONG`, and a program holds
  `DIM people AS LIST OF Person`
- **THEN** it compiles

#### Scenario: A list of enum values
- **WHEN** `ENUM Hue` is declared and a program holds `DIM tints AS LIST OF Hue`
- **THEN** it compiles

#### Scenario: A fixed-length string
- **WHEN** a line is `DIM codes AS LIST OF STRING * 4`
- **THEN** the compile fails at that line with an error that says to use `STRING`

#### Scenario: A bit
- **WHEN** a line is `DIM flags AS LIST OF _BIT`
- **THEN** the compile fails at that line

### Requirement: What may be a key
A map's key type SHALL be `STRING`, an integer type other than `_BIT`, or an `ENUM`. Any other key type
SHALL be a compile error. Two string keys SHALL be the same key when their bytes are equal, so letter case
counts.

#### Scenario: A key of each kind
- **WHEN** a program holds `DIM a AS MAP OF STRING TO LONG`, `DIM b AS MAP OF LONG TO STRING` and, with
  `ENUM Hue` declared, `DIM c AS MAP OF Hue TO STRING`
- **THEN** it compiles

#### Scenario: A float as a key
- **WHEN** a line is `DIM m AS MAP OF SINGLE TO LONG`
- **THEN** the compile fails at `SINGLE` with an error that lists the key types

#### Scenario: Letter case counts
- **WHEN** `ages["Ann"] = 30` has run and a program holds `PRINT ages.Has("ANN")`
- **THEN** it prints ` 0`

### Requirement: A collection variable's name
A list or map variable SHALL be declared with `AS` and SHALL have no type suffix. It SHALL follow QB64's
rule for names: a scalar, an array and a FUNCTION of the same name may stand beside it, since an item is
written in square brackets and an element in parentheses. Two list or map variables, or one and a scalar,
of one name in one scope SHALL be the error that two scalars of one name are.

#### Scenario: A suffix
- **WHEN** a line is `DIM names$ AS LIST OF STRING`
- **THEN** the compile fails at `names$`

#### Scenario: An array of the same name
- **WHEN** a program holds `DIM names AS LIST OF STRING`, `DIM names(10) AS LONG`, `names.Add "a"` and
  `names(1) = 5`, and `PRINT names[0]; names(1)`
- **THEN** it compiles and prints `a 5`

#### Scenario: A scalar of the same name
- **WHEN** a program holds `DIM names AS LIST OF STRING` and `DIM names AS LONG`
- **THEN** the compile fails at the second line with the error of a name declared twice

### Requirement: A list and a map are values
An assignment of a list or a map SHALL give the target its own copy of every item, and of every item
inside an item. A later change of either side SHALL NOT change the other. Both sides SHALL have exactly the
same type; another item type or key type SHALL be a compile error. A list or a map SHALL never be null.

#### Scenario: A copy is its own
- **WHEN** `a` holds the items 1 and 2, and a program holds `b = a`, `b.Add 3` and `PRINT a.Count; b.Count`
- **THEN** it prints ` 2  3`

#### Scenario: A nested list is copied too
- **WHEN** `grid` is a `LIST OF LIST OF LONG` with one inner list that holds 5, and a program holds
  `copy = grid`, `copy[0].Add 6` and `PRINT grid[0].Count`
- **THEN** it prints ` 1`

#### Scenario: Another item type
- **WHEN** `a` is a `LIST OF LONG`, `b` is a `LIST OF INTEGER`, and a line is `b = a`
- **THEN** the compile fails at that line with an error that names both types

#### Scenario: A list assigned to itself
- **WHEN** `a` holds three items and a program holds `a = a` and `PRINT a.Count`
- **THEN** it prints ` 3`

### Requirement: A list literal
In a file with `COLLECTIONS` on, `[value, value, ...]` SHALL be a list, and `[]` an empty list. Each value
SHALL be converted as an assignment to a variable of the item's type converts it, and refused where that
assignment is. The item type SHALL come from where the literal stands (requirement "Where a list literal
may stand").

#### Scenario: A list of strings
- **WHEN** `names` is a `LIST OF STRING` and a program holds `names = ["Ann", "Bob"]` and
  `PRINT names.Count; names[1]`
- **THEN** it prints ` 2 Bob`

#### Scenario: A nested literal
- **WHEN** `grid` is a `LIST OF LIST OF LONG` and a program holds `grid = [[1, 2], [3]]` and
  `PRINT grid[0][1]; grid[1].Count`
- **THEN** it prints ` 2  1`

#### Scenario: An argument
- **WHEN** `SUB Show (l AS LIST OF LONG)` prints the count, and a program holds `Show [4, 5, 6]`
- **THEN** it prints ` 3`

#### Scenario: Values are converted
- **WHEN** `nums` is a `LIST OF LONG` and a program holds `nums = [1.6, 2]` and `PRINT nums[0]`
- **THEN** it prints ` 2`

#### Scenario: A value of another type
- **WHEN** `names` is a `LIST OF STRING` and a line is `names = ["Ann", 3]`
- **THEN** the compile fails at `3`

#### Scenario: Empty
- **WHEN** `names` holds two items and a program holds `names = []` and `PRINT names.Count`
- **THEN** it prints ` 0`

### Requirement: Where a list literal may stand
A list literal SHALL stand only where a list type is known: an assignment to a list place, an argument
for a list parameter, an item of a literal whose type is known, a value of `Add` or `Insert`, and after
`IN` of `FOR EACH`, where it is a list of the loop variable's type. Anywhere else, and as a map, it SHALL be
a compile error.

#### Scenario: No list type known
- **WHEN** a line is `PRINT [1, 2]`
- **THEN** the compile fails at `[` with an error that says a list literal needs a list to be stored in

#### Scenario: A literal to a map
- **WHEN** `ages` is a map and a line is `ages = ["Ann", "Bob"]`
- **THEN** the compile fails at `[` with an error that says a map has no literal yet

### Requirement: The life of a collection
A list or a map SHALL live as long as its variable. One declared in a SUB or FUNCTION without `STATIC`
SHALL be empty at each call. A `STATIC` one SHALL keep its items between calls. A program SHALL never free
one itself.

#### Scenario: A local list is new on each call
- **WHEN** `SUB Count` holds `DIM l AS LIST OF LONG`, `l.Add 1` and `PRINT l.Count`, and is called twice
- **THEN** it prints ` 1` twice

#### Scenario: A STATIC list keeps its items
- **WHEN** the same SUB declares the list with `STATIC l AS LIST OF LONG` and is called twice
- **THEN** it prints ` 1` and ` 2`

### Requirement: A collection as an argument
A list or map variable passed to a parameter of the same type SHALL be passed by reference: the procedure
changes the caller's. A FUNCTION's result, a literal or another value that is no variable SHALL be passed
as a copy. An argument of another list or map type SHALL be a compile error. A parameter in `DECLARE
LIBRARY` SHALL NOT be a list or a map.

#### Scenario: The SUB changes the caller's list
- **WHEN** `SUB Fill (l AS LIST OF LONG)` holds `l.Add 7`, and a program holds `Fill nums` and
  `PRINT nums.Count`
- **THEN** it prints ` 1`

#### Scenario: In parentheses
- **WHEN** the program holds `Fill (nums)` and `PRINT nums.Count`
- **THEN** it prints ` 0`: the SUB changed a copy

#### Scenario: Another type
- **WHEN** `words` is a `LIST OF STRING` and a line is `Fill words`
- **THEN** the compile fails at `words`

#### Scenario: A library function
- **WHEN** a `DECLARE LIBRARY` block holds `SUB take (l AS LIST OF LONG)`
- **THEN** the compile fails at the parameter's type

### Requirement: A FUNCTION's result written with RETURNS
In a file with `COLLECTIONS` on, a FUNCTION header SHALL take `RETURNS type` after its parameter list, with
any type a variable may have: a number, a `STRING`, a `TYPE`, an `ENUM`, a list or a map. The name SHALL then
have no suffix. Inside the FUNCTION its name SHALL be the result's variable. The caller SHALL get a value
of its own. `AS type` after the parameter list SHALL be a compile error that says to write `RETURNS`.

#### Scenario: A FUNCTION that returns a list
- **WHEN** a program defines `FUNCTION Pair (a AS STRING, b AS STRING) RETURNS LIST OF STRING` whose body is
  `Pair.Add a` and `Pair.Add b`, and holds `names = Pair("x", "y")` and `PRINT names.Count; names[1]`
- **THEN** it prints ` 2 y`

#### Scenario: A FUNCTION that returns a record
- **WHEN** `TYPE Pt` has `x AS LONG` and `y AS LONG`, a program defines `FUNCTION Origin RETURNS Pt` whose
  body is `Origin.x = 3`, and holds `p = Origin` and `PRINT p.x; p.y`
- **THEN** it prints ` 3  0`

#### Scenario: A FUNCTION that returns a number
- **WHEN** a program defines `FUNCTION Twice (n AS LONG) RETURNS LONG` whose body is `Twice = n * 2`, and
  holds `PRINT Twice(4)`
- **THEN** it prints ` 8`

#### Scenario: A suffix and RETURNS
- **WHEN** a line is `FUNCTION Twice& (n AS LONG) RETURNS LONG`
- **THEN** the compile fails at that line with an error that says to write the suffix or `RETURNS`, not both

#### Scenario: A suffix and AS
- **WHEN** a line is `FUNCTION Twice& (n AS LONG) AS LONG`
- **THEN** the compile fails at that line

#### Scenario: The old form
- **WHEN** a file with `COLLECTIONS` on holds `FUNCTION Twice (n AS LONG) AS LONG`
- **THEN** the compile fails at that line, and the message says to write `RETURNS LONG`

#### Scenario: With the feature off
- **WHEN** a file with no `$EXTENSIONS` line holds `FUNCTION Twice (n AS LONG) AS LONG` or
  `FUNCTION Twice (n AS LONG) RETURNS LONG`
- **THEN** the compile fails at `AS` or at `RETURNS`, as before this change

#### Scenario: The result is new on each call
- **WHEN** `Pair` is called twice
- **THEN** each call's result holds two items

### Requirement: A list's items by index
`list[index]` SHALL read the item at that position, and `list[index] = value` SHALL replace it. The first
item SHALL have the index 0. The index SHALL be rounded to an integer as an array's subscript is. An index
below 0 or at or above the count SHALL raise error 9 at run time. The value assigned SHALL be converted as
an assignment to a variable of the item's type converts it, and refused where that assignment is.

#### Scenario: Read and replace
- **WHEN** `names` holds `"Ann"` and `"Bob"`, and a program holds `names[1] = "Bea"` and
  `PRINT names[0]; names[1]`
- **THEN** it prints `AnnBea`

#### Scenario: Past the end
- **WHEN** `names` holds two items and a program holds `PRINT names[2]`
- **THEN** error 9, "Subscript out of range", is raised at that line

#### Scenario: Assigning past the end does not add
- **WHEN** `names` holds two items and a program holds `names[2] = "Cy"`
- **THEN** error 9 is raised, and the list still holds two items

#### Scenario: A number into a list of strings
- **WHEN** `names` is a `LIST OF STRING` and a line is `names[0] = 3`
- **THEN** the compile fails at that line

#### Scenario: Brackets on what is no list or map
- **WHEN** `total` is a `LONG` and a line is `PRINT total[0]`
- **THEN** the compile fails at `[` with an error that says only a list or a map takes square brackets

### Requirement: Adding and removing a list's items
`list.Add value` SHALL put the value after the last item. `list.Insert index, value` SHALL put it before
the item at `index`; `index` SHALL be from 0 to the count. `list.Remove index` SHALL take that item out.
`list.Clear` SHALL take every item out. After `Insert` and `Remove` the later items SHALL move by one. An
index outside its range SHALL raise error 9 and change nothing.

#### Scenario: Add and Insert
- **WHEN** an empty `LIST OF STRING` gets `Add "b"`, `Insert 0, "a"` and `Insert 2, "c"`
- **THEN** its items are `a`, `b`, `c` in that order

#### Scenario: Remove
- **WHEN** a list holds `a`, `b`, `c` and a program holds `l.Remove 1` and `PRINT l.Count; l[1]`
- **THEN** it prints ` 2 c`

#### Scenario: Insert past the end
- **WHEN** a list holds two items and a program holds `l.Insert 3, "x"`
- **THEN** error 9 is raised, and the list still holds two items

#### Scenario: A value of another type
- **WHEN** `names` is a `LIST OF STRING` and a line is `names.Add 3`
- **THEN** the compile fails at `3`

#### Scenario: Clear
- **WHEN** a list holds three items and a program holds `l.Clear` and `PRINT l.Count`
- **THEN** it prints ` 0`

### Requirement: Asking a list
`list.Count` SHALL give the number of items as a `LONG`. `list.Find(value)` SHALL give the index of the
first item equal to the value, or -1. `list.Has(value)` SHALL give -1 when an item is equal to it, else 0.
Two items SHALL be equal when `=` says so for their type, so two shared records (spec
`language/shared-records`) SHALL be equal when they are the same record. `Find` and `Has` SHALL be compile
errors on a list whose items are records of a plain `TYPE`, lists or maps.

#### Scenario: Find and Has
- **WHEN** a list holds `"a"`, `"b"`, `"a"` and a program holds
  `PRINT l.Find("a"); l.Find("z"); l.Has("b"); l.Has("z")`
- **THEN** it prints ` 0 -1 -1  0`

#### Scenario: Count in an expression
- **WHEN** a list holds three items and a program holds `FOR i = 0 TO l.Count - 1: PRINT l[i]: NEXT`
- **THEN** it prints the three items

#### Scenario: A list of records
- **WHEN** `people` is a `LIST OF Person` and a line is `PRINT people.Has(p)`
- **THEN** the compile fails at `Has` with an error that says records cannot be compared

#### Scenario: A list of shared records
- **WHEN** `armies` is a `LIST OF Army` holding `lee` and not `grant`, and a line is
  `PRINT armies.Find(lee); armies.Has(grant)`
- **THEN** it prints ` 0  0`

#### Scenario: Equal fields are not the same record
- **WHEN** `armies` holds one army named `"Lee"`, and a program makes another with
  `NEW Army(name = "Lee", …)` into `twin` and holds `PRINT armies.Has(twin)`
- **THEN** it prints ` 0`

### Requirement: Sorting a list
`list.Sort` SHALL order the items from smallest to largest: numbers by value, strings as `<` compares
them, enum values by their number. Items that are equal SHALL keep their order. `list.Reverse` SHALL turn
the order around. `Sort` SHALL be a compile error on a list whose items are records, lists or maps.

#### Scenario: Strings
- **WHEN** a list holds `"pear"`, `"Apple"`, `"fig"` and a program holds `l.Sort`
- **THEN** its items are `Apple`, `fig`, `pear`: capital letters come first, as `"A" < "f"` says

#### Scenario: Largest first
- **WHEN** a list holds 3, 1, 2 and a program holds `l.Sort` and `l.Reverse`
- **THEN** its items are 3, 2, 1

#### Scenario: A list of lists
- **WHEN** `grid` is a `LIST OF LIST OF LONG` and a line is `grid.Sort`
- **THEN** the compile fails at `Sort`

### Requirement: A list and an array
`list.FromArray a()` SHALL replace the list's items with the elements of a one-dimensional array of the
item's type, lowest index first. `list.ToArray a()` SHALL give a dynamic one-dimensional array of the
item's type the bounds 0 to the count less 1 and copy the items into it. With an empty list `ToArray` SHALL
release the array as `ERASE` does. A static array in `ToArray`, more than one dimension, and another
element type SHALL be compile errors.
In the edition `next` the array of `ToArray` SHALL be one that a `REDIM` there may resize (spec
`language/arrays-and-types`, "REDIM in the edition next"); any other SHALL be a compile error.

#### Scenario: From an array
- **WHEN** `DIM a(1 TO 3) AS LONG` holds 5, 6, 7 and a program holds `l.FromArray a()` and
  `PRINT l.Count; l[0]; l[2]`
- **THEN** it prints ` 3  5  7`

#### Scenario: To an array
- **WHEN** a list holds `"x"`, `"y"`, `REDIM a$(5)` has run, and a program holds `l.ToArray a$()` and
  `PRINT LBOUND(a$); UBOUND(a$); a$(1)`
- **THEN** it prints ` 0  1 y`

#### Scenario: An empty list
- **WHEN** `l` is empty, `REDIM e(1 TO 4) AS LONG` has run, and a program holds `l.ToArray e()` and
  `PRINT UBOUND(e)`
- **THEN** `UBOUND(e)` raises error 9, as it does after `ERASE e`

#### Scenario: An array not allocated
- **WHEN** `l` holds 1 and 2, the dynamic array `e()` is not allocated, and a program holds `l.FromArray e()`
  and `PRINT l.Count`
- **THEN** `FromArray` raises error 9 and the program prints ` 2`

#### Scenario: A static array
- **WHEN** `DIM a(10) AS LONG` is a static array and a line is `l.ToArray a()`
- **THEN** the compile fails at `a()` with an error that says the array must be dynamic

#### Scenario: A resizable array in next
- **WHEN** a list holds `"x"` and `"y"`, and a program of `next` holds `DIM a() AS STRING`, `l.ToArray(a())` and
  `PRINT UBOUND(a); a(1)`
- **THEN** it prints ` 1 y`; with `DIM a(n) AS STRING` the compile fails at `a()`

### Requirement: A map's values by key
`map[key]` SHALL read the value stored under the key. `map[key] = value` SHALL store the value under the
key: it SHALL add the key when the map does not hold it, and replace the value when it does. Reading a key
the map does not hold SHALL raise error 9 at run time. The key and the value SHALL be converted as an
assignment to a variable of their type converts them, and refused where that assignment is.

#### Scenario: Add, replace and read
- **WHEN** a program holds `ages["Ann"] = 30`, `ages["Ann"] = 31` and `PRINT ages.Count; ages["Ann"]`
- **THEN** it prints ` 1  31`

#### Scenario: A key that is not there
- **WHEN** `ages` holds only `"Ann"` and a program holds `PRINT ages["Bob"]`
- **THEN** error 9, "Subscript out of range", is raised at that line

#### Scenario: Counting
- **WHEN** `counts` is a `MAP OF STRING TO LONG`, and for each of the words `a`, `b`, `a` a program runs
  `IF NOT counts.Has(w) THEN counts[w] = 0` and `counts[w] = counts[w] + 1`
- **THEN** `counts["a"]` is 2 and `counts["b"]` is 1

#### Scenario: A key of another type
- **WHEN** `ages` is a `MAP OF STRING TO LONG` and a line is `ages[3] = 1`
- **THEN** the compile fails at `3`

### Requirement: A map's operations
`map.Has(key)` SHALL give -1 when the map holds the key, else 0. `map.Remove key` SHALL take the key and
its value out, and SHALL raise error 9 when the map does not hold the key. `map.Clear` SHALL take every key
out. `map.Count` SHALL give the number of keys as a `LONG`. `map.Keys` SHALL give a new list of the keys,
and `map.Values` a new list of the values, both in the map's order.

#### Scenario: Has and Remove
- **WHEN** `ages` holds `"Ann"` and `"Bob"`, and a program holds `ages.Remove "Ann"` and
  `PRINT ages.Has("Ann"); ages.Count`
- **THEN** it prints ` 0  1`

#### Scenario: Removing a key that is not there
- **WHEN** `ages` holds only `"Ann"` and a program holds `ages.Remove "Bob"`
- **THEN** error 9 is raised, and the map still holds one key

#### Scenario: Keys and Values
- **WHEN** `ages["Bob"] = 41` and then `ages["Ann"] = 30` have run, and a program holds `k = ages.Keys`,
  `v = ages.Values` and `PRINT k[0]; v[0]; k.Count`
- **THEN** it prints `Bob 41  2`

#### Scenario: Keys is a copy
- **WHEN** a program holds `k = ages.Keys` and `k.Clear`
- **THEN** `ages.Count` is unchanged

### Requirement: A map keeps the order its keys were added in
A map's order SHALL be the order in which its keys were first added. Replacing a key's value SHALL keep
its position. A key that is removed and added again SHALL come last. `Keys`, `Values` and `FOR EACH` SHALL
follow this order, so two runs of a program give the same output.

#### Scenario: Replacing keeps the position
- **WHEN** a program holds `m["b"] = 1`, `m["a"] = 2`, `m["b"] = 3` and prints each key of `m.Keys`
- **THEN** it prints `b` and then `a`

#### Scenario: Removed and added again
- **WHEN** the program then holds `m.Remove "b"` and `m["b"] = 4` and prints each key
- **THEN** it prints `a` and then `b`

### Requirement: An operation is named after a dot
An operation SHALL be written after a list or map place and a dot, in any letter case. A name that is no
operation of the place's type SHALL be a compile error that lists the type's operations. Where a list or
map variable is visible, its name and a dot SHALL be read as its operation before a SUB or FUNCTION with
that dotted name is looked up, as a record variable's member is.

#### Scenario: Any letter case
- **WHEN** a program holds `names.ADD "a"` and `PRINT names.count`
- **THEN** it compiles and prints ` 1`

#### Scenario: No such operation
- **WHEN** a line is `names.Push "a"`
- **THEN** the compile fails at `Push` with an error that lists `Add`, `Insert` and the other operations of
  a list

#### Scenario: A list's operation on a map
- **WHEN** `ages` is a map and a line is `ages.Add 3`
- **THEN** the compile fails at `Add` with an error that lists a map's operations

#### Scenario: The wrong number of arguments
- **WHEN** a line is `names.Insert "a"`
- **THEN** the compile fails at that line with an error that shows the form `Insert index, value`

#### Scenario: A value from a statement operation
- **WHEN** a line is `n = names.Clear`
- **THEN** the compile fails at `Clear` with an error that says it gives no value

### Requirement: An item is a place
An item SHALL be usable as the place it holds: a record item's members, a list or map item's own items and
operations, and a member that is a list or a map. An assignment through such a path SHALL change the item
in the list or map, not a copy. A path SHALL be checked from left to right, and an index or key that is
not there SHALL raise error 9. When a FUNCTION in an index, a key or an assigned value changes the lists or
maps on the way, the item SHALL be found in them as they are after it. A string read from an item SHALL
keep its text when a FUNCTION later in the statement, or the procedure it is passed to, removes the item.

#### Scenario: A FUNCTION removes an item that the statement still uses
- **WHEN** `names` holds `"Ann"`, `Wipe$` runs `names.Clear` and gives `"!"`, and a line is
  `PRINT names[0] + Wipe$`
- **THEN** it prints `Ann!`

#### Scenario: A FUNCTION in an index replaces the list
- **WHEN** `grid[0]` is `[1]`, `Renew(0)` replaces `grid` by one whose first row is `[2]` and gives 0, and a
  line is `PRINT grid[0][Renew(0)]`
- **THEN** it prints ` 2`

#### Scenario: A member of a record item
- **WHEN** `people` holds one `Person`, and a program holds `people[0].age = 40` and `PRINT people[0].age`
- **THEN** it prints ` 40`

#### Scenario: A list of lists
- **WHEN** `grid` is a `LIST OF LIST OF LONG`, `row` is a `LIST OF LONG`, and a program holds `grid.Add row`,
  `grid[0].Add 5`, `grid[0][0] = grid[0][0] + 1` and `PRINT grid[0][0]; row.Count`
- **THEN** it prints ` 6  0`: the list holds a copy of `row`

#### Scenario: A map of lists
- **WHEN** `index` is a `MAP OF STRING TO LIST OF STRING`, and a program holds `index["a"] = []`,
  `index["a"].Add "apple"` and `PRINT index["a"].Count`
- **THEN** it prints ` 1`

#### Scenario: A list in a record
- **WHEN** `TYPE Team` has `members AS LIST OF STRING`, `t` is a `Team`, and a program holds
  `t.members.Add "Ann"` and `PRINT t.members.Count; t.members[0]`
- **THEN** it prints ` 1 Ann`

#### Scenario: An operation on a key that is not there
- **WHEN** `index` holds no key `"b"` and a program holds `index["b"].Add "bee"`
- **THEN** error 9 is raised, and no key is added

### Requirement: An item as an argument
An item passed to a parameter of a SUB or FUNCTION of the program SHALL be copied into a temporary value,
which the procedure gets by reference, and copied back into the same index or key when the call returns.
When that index or key is no longer there, the copy back SHALL raise error 9. An item in parentheses SHALL
be passed as a copy and not copied back. A whole member array of an item passed to an array parameter
(`people[0].scores()`) SHALL be passed the same way: the procedure gets a copy of its elements, and of the
bounds of a `_DYNAMIC` member array, which is copied back when the call returns.

#### Scenario: The SUB changes an item
- **WHEN** `SUB Older (p AS Person)` holds `p.age = p.age + 1`, `people[0].age` is 40, and a program holds
  `Older people[0]` and `PRINT people[0].age`
- **THEN** it prints ` 41`

#### Scenario: In parentheses
- **WHEN** the program holds `Older (people[0])` and `PRINT people[0].age`
- **THEN** it prints ` 40`

#### Scenario: The item is removed during the call
- **WHEN** `nums` is a shared list of one item, `SUB Drop (n AS LONG)` holds `nums.Clear`, and a program
  holds `Drop nums[0]`
- **THEN** error 9 is raised at the line of the call

#### Scenario: A member array of an item, while the list grows
- **WHEN** `people[0].scores(1)` is 20, `SUB Cells (a() AS LONG, n AS LONG)` holds `a(1) = a(1) + n`, the
  FUNCTION `Grow` adds 100 items to `people` and returns its argument, and a program holds
  `Cells people[0].scores(), Grow(1)` and `PRINT people[0].scores(1)`
- **THEN** it prints ` 21`

### Requirement: FOR EACH over a list or a map
`FOR EACH variable IN place` SHALL run its body once for each item of a list in index order, or once for
each key of a map in the map's order, with the variable holding a copy of it. It SHALL loop over the items
or keys the list or map held when the loop started. The variable SHALL be one that an assignment of an
item, or of a key, accepts. The loop SHALL be closed and left as the `FOR EACH` of spec `language/enums`
is.

#### Scenario: A list's items
- **WHEN** `names` holds `"Ann"` and `"Bob"`, `n` is a `STRING`, and a program holds
  `FOR EACH n IN names: PRINT n: NEXT`
- **THEN** it prints `Ann` and `Bob` on two lines

#### Scenario: A map's keys
- **WHEN** `ages["Bob"] = 41` and then `ages["Ann"] = 30` have run, `k` is a `STRING`, and a program holds
  `FOR EACH k IN ages: PRINT k; ages[k]: NEXT`
- **THEN** it prints `Bob 41` and `Ann 30`

#### Scenario: Items added in the body
- **WHEN** `nums` holds 1 and 2, and a program holds `FOR EACH n IN nums: nums.Add n * 10: NEXT` and
  `PRINT nums.Count`
- **THEN** the body runs twice, and it prints ` 4`

#### Scenario: The variable is a copy
- **WHEN** `nums` holds 1 and 2, and a program holds `FOR EACH n IN nums: n = 0: NEXT` and `PRINT nums[0]`
- **THEN** it prints ` 1`

#### Scenario: An empty list
- **WHEN** `nums` is empty, `n` holds 9, and a program holds `FOR EACH n IN nums: PRINT "in": NEXT` and
  `PRINT n`
- **THEN** it prints only ` 9`

#### Scenario: After the last pass
- **WHEN** `names` holds `"Ann"` and `"Bob"` and `FOR EACH n IN names: NEXT` has run
- **THEN** `n` holds `Bob`

#### Scenario: A FUNCTION's result
- **WHEN** `Pair("x", "y")` returns a list of two strings and a program holds
  `FOR EACH n IN Pair("x", "y"): PRINT n: NEXT`
- **THEN** it prints `x` and `y`, and the FUNCTION is called once

#### Scenario: A literal
- **WHEN** `n` is a `LONG` and a program holds `FOR EACH n IN [3, 1, 2]: PRINT n;: NEXT`
- **THEN** it prints ` 3  1  2`: the literal's type is a list of the variable's type

#### Scenario: A variable of another type
- **WHEN** `names` is a `LIST OF STRING`, `i` is a `LONG`, and a line is `FOR EACH i IN names`
- **THEN** the compile fails at `i`

#### Scenario: Something that is no list
- **WHEN** `total` is a `LONG` and a line is `FOR EACH n IN total`
- **THEN** the compile fails at `total` with an error that says what `FOR EACH` loops over

### Requirement: A collection in a TYPE
A `TYPE` member SHALL be declarable as a list or a map. A new record's such member SHALL be empty, and an
assignment of the record SHALL copy it. A record that holds one, in itself or in a member, SHALL be a
compile error wherever its bytes are taken: `GET`, `PUT`, `LEN`, `_MEM`, `VARPTR`, `COMMON` and `FIELD`.

#### Scenario: A record is copied with its list
- **WHEN** `TYPE Team` has `members AS LIST OF STRING`, `a.members` holds one item, and a program holds
  `b = a`, `b.members.Add "x"` and `PRINT a.members.Count; b.members.Count`
- **THEN** it prints ` 1  2`

#### Scenario: PUT of such a record
- **WHEN** `t` is a `Team` and a line is `PUT #1, , t`
- **THEN** the compile fails at `t` with an error that names the member `members`

#### Scenario: _MEM of such a record
- **WHEN** a line is `m = _MEM(t)`
- **THEN** the compile fails at `t`

### Requirement: An array of collections
An array's elements SHALL be declarable as a list or a map, in `DIM`, `REDIM` and `STATIC`. Each element
SHALL start empty. `ERASE` SHALL empty each element of a static array. `REDIM _PRESERVE` SHALL keep the
elements it keeps with their items. A whole-array assignment SHALL copy each element.

#### Scenario: An array of lists
- **WHEN** a program holds `DIM rows(2) AS LIST OF LONG`, `rows(1).Add 5` and
  `PRINT rows(0).Count; rows(1).Count; rows(1)[0]`
- **THEN** it prints ` 0  1  5`

#### Scenario: ERASE
- **WHEN** the program then holds `ERASE rows` and `PRINT rows(1).Count`
- **THEN** it prints ` 0`

#### Scenario: REDIM _PRESERVE
- **WHEN** `REDIM rows(2) AS LIST OF LONG` and `rows(1).Add 5` have run, and a program holds
  `REDIM _PRESERVE rows(4) AS LIST OF LONG` and `PRINT rows(1).Count; rows(4).Count`
- **THEN** it prints ` 1  0`

### Requirement: What a list or a map is refused for
A list or a map as a whole SHALL be a compile error in arithmetic, in a comparison, in `PRINT`, `WRITE`,
`INPUT`, `READ`, `GET` and `PUT`, as a `CONST`, in `COMMON`, in `_MEM`, `VARPTR` and `LEN`, and as an
argument of a built-in. So SHALL `_ARRAYCOPY` of an array of them. The error SHALL name the type. `SWAP` of two variables of the same list or map
type SHALL be accepted.

#### Scenario: PRINT of a list
- **WHEN** a line is `PRINT names`
- **THEN** the compile fails at `names` with an error that says to print its items with `FOR EACH`

#### Scenario: A comparison
- **WHEN** `a` and `b` are lists and a line is `IF a = b THEN PRINT "same"`
- **THEN** the compile fails at that line with an error that says lists cannot be compared

#### Scenario: LEN
- **WHEN** a line is `PRINT LEN(names)`
- **THEN** the compile fails at `names` with an error that names `.Count`

#### Scenario: SWAP
- **WHEN** `a` holds one item and `b` three, and a program holds `SWAP a, b` and `PRINT a.Count; b.Count`
- **THEN** it prints ` 3  1`

### Requirement: An item is not every statement's target
An item of a list or a map SHALL be read, assigned with `=`, passed as an argument, and used as a place
(requirement "An item is a place"). As the target of `INPUT`, `LINE INPUT`, `READ`, `GET`, `SWAP`, `LSET`,
`RSET` and the `MID$` statement, and as a `FOR` counter, an item SHALL be a compile error that says to use
a variable and assign it.

#### Scenario: INPUT into an item
- **WHEN** a line is `INPUT names[0]`
- **THEN** the compile fails at `names[0]` with an error that says to read into a variable and assign it

#### Scenario: A built-in reads an item
- **WHEN** `names[0]` holds `"Ann"` and a program holds `PRINT LEN(names[0]); UCASE$(names[0])`
- **THEN** it prints ` 3 ANN`

### Requirement: An operation is used on a place
An operation or an index SHALL stand after a variable, a member, an element or an item. After a FUNCTION
call or a literal, both SHALL be compile errors that say to store the value in a variable first. A
FUNCTION's list or map result SHALL be usable in an assignment, as an argument and after `IN` of `FOR
EACH`.

#### Scenario: An operation on a result
- **WHEN** `Pair("x", "y")` returns a list and a line is `PRINT Pair("x", "y").Count`
- **THEN** the compile fails at `.Count` with an error that says to store the result in a variable first

#### Scenario: Keys of a map, used directly
- **WHEN** `k` is a `STRING` and a program holds `FOR EACH k IN ages.Keys: PRINT k: NEXT`
- **THEN** it compiles and prints each key

### Requirement: An operation's error behaves as a built-in function's
An error that an index, a key or an operation raises SHALL behave as a failing built-in function's does
(spec `language/enums`, "A conversion's error behaves as a built-in function's"): `ERL` is the line, the
statement runs to its end under `RESUME NEXT`, and a read that failed gives 0, an empty string, or an
empty value of the item's type. A list or a map SHALL stay as it was before the failing operation.

#### Scenario: RESUME NEXT after a missing key
- **WHEN** a handler holds `RESUME NEXT`, `ages` has no key `"Bob"`, and a program holds
  `n = ages["Bob"] + 1` and `PRINT n; ERR`
- **THEN** `n` is 1, and the handler saw error 9 at that line

#### Scenario: A store's value after a missing index
- **WHEN** a handler holds `RESUME NEXT`, `names` holds two items, `Side$` prints a line, and a program
  holds `names[5] = Side$()`
- **THEN** the handler sees error 9, `Side$` is not called, and the list is unchanged, as with an array's
  subscript out of range (`verification\v85_b2`)

#### Scenario: An item that is not there as an argument
- **WHEN** a handler holds `RESUME NEXT`, `nums` holds one item, and a program holds `Bump nums[3]`
- **THEN** the handler sees error 9 and `Bump` is not called, as with an array's subscript out of range
  (`verification\v85_b3`)

#### Scenario: Out of memory
- **WHEN** an `Add` cannot get memory for the item
- **THEN** error 7, "Out of memory", is raised, and the list holds what it held before

### Requirement: A list's count has a limit
A list SHALL hold at most 2,147,483,647 items and a map as many keys, so that `Count` and an index are a
`LONG`. An operation that would pass the limit SHALL raise error 7.

#### Scenario: Count is a LONG
- **WHEN** a program holds `DIM n AS LONG` and `n = names.Count`
- **THEN** it compiles

### Requirement: An operation statement takes parentheses where CALLPARENS is on
In a file where the language extension `CALLPARENS` is on, an operation of a list or a map written as a
statement SHALL take its arguments in parentheses, with `()` or nothing when it has none. The form without
parentheses SHALL be a compile error that shows the statement as it is to be written. With `CALLPARENS` off, the
statement SHALL be written as before. An operation used for its value is not changed.

#### Scenario: Adding an item
- **WHEN** a file with `COLLECTIONS` and `CALLPARENS` on holds `DIM names AS LIST OF STRING`, then
  `names.Add("Ann")` and `PRINT names.Count`
- **THEN** it compiles and prints ` 1`

#### Scenario: Two arguments
- **WHEN** the same file holds `names.Insert(0, "Bea")`
- **THEN** it compiles, and `names[0]` is `Bea`

#### Scenario: No argument
- **WHEN** the same file holds `names.Clear()` and, on the next line, `names.Clear`
- **THEN** both lines compile

#### Scenario: The form without parentheses
- **WHEN** the same file holds `names.Add "Ann"`
- **THEN** the compile fails at that line with an error that shows `names.Add("Ann")`

#### Scenario: CALLPARENS off
- **WHEN** a file with `COLLECTIONS` on and `CALLPARENS` off holds `names.Add "Ann"`
- **THEN** it compiles, as before this change

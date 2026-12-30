# 9. Assignment

An assignment stores a value in a place: a variable, an element of an array, a member of a record, or an item of a
list or a map. `READ` stores the program's own data the same way.

## 9.1 One value

### Syntax

<!-- grammar: AssignmentStatement Assignment Target TargetPart -->
```ebnf
AssignmentStatement = Assignment | MultipleAssignment | DataStatement | ReadStatement | RestoreStatement .
Assignment          = [ "LET" ] Target ( "=" | "+=" | "-=" | "*=" ) Expression .
Target              = target_name | indexed_name ( Arguments | TargetPart ) { TargetPart } .
TargetPart          = "." name [ Arguments ] | "[" Expression "]" .
```
<!-- end grammar -->

### Examples

```qb64
DIM n AS LONG, names(1 TO 3) AS STRING
n = 7 / 2           ' 4
names(n - 1) = "Ann"
LET n = n = 4       ' -1: the second = compares
```

### Semantics

- `assign.one.1` The value is converted to the target's type as chapter 6 says, and stored. A value of a type that is not
  converted is an error.
  <!-- src: language/numeric-semantics "Storing into an integer variable" -->
  <!-- test: tests\corpus\slice\s22_store_rules; tests\frontend\store_integer -->
- `assign.one.2` `LET` before an assignment changes nothing.
  <!-- src: crates\syntax\src\parser\mod.rs -->
  <!-- test: crates\syntax\tests\it\parser.rs -->
- `assign.one.3` Only the first `=` assigns. A later one in the statement compares, so `a = b = 0` stores -1 or 0 in `a`.
  <!-- src: docs\specification\grammar.md -->
  <!-- test: crates\syntax\tests\it\parser.rs -->
- `assign.one.4` The target is a place. A constant, a call and an enum's member are none, and an assignment to one is an
  error. The counter of a `FOR` and a parameter are variables like any other.
  <!-- src: language/constants "CONST visibility"; language/collections "An item is a place" -->
  <!-- test: verification\v17_e_err_const_assign; tests\frontend\places_ir; tests\frontend\coll_item_target_errors -->
- `assign.one.5` A string stored in a `STRING * n` is cut to its first n bytes, or filled up with blanks at its end.
  <!-- src: language/fixed-length-strings "Assignment to a fixed-length string" -->
  <!-- test: tests\corpus\slice\s33_fixed_strings -->
- `assign.one.6` A record, a list and a map are copied whole, with every string, list and array they hold. A later change
  to one does not show in the other.
  <!-- src: language/arrays-and-types "Whole user-type values"; language/collections "A list and a map are values" -->
  <!-- test: tests\corpus\slice\s60_type_whole; verification\v85_d8_list_values -->

### Remarks

Arrays are assigned whole with `b() = a()` (chapter 12). Inside a FUNCTION, an assignment to its name sets its result
(chapter 11).

## 9.2 The order

### Semantics

- `assign.order.1` The indexes and keys of the target are evaluated first, from left to right, and then the value. Then it is
  stored. This holds for every target: `a(F) = G` and `a(F).n = G` both evaluate `F` before `G`.
  <!-- src: crates\driver\tests\it\source_order.rs -->
  <!-- test: crates\driver\tests\it\source_order\calls.bas; verification\v85_e3_item_places -->
- `assign.order.3` When the target names no element or item that is there, error 9 is raised and the value is not evaluated.
  When the value makes the target's array or list smaller, so that the place is gone, error 9 is raised and nothing is stored.
  <!-- src: crates\driver\tests\it\source_order.rs -->
  <!-- test: crates\driver\tests\it\source_order\errors.bas -->

## 9.3 Adding to what is there

### Examples

```qb64
total += price * count      ' total = total + (price * count)
stock["apple"] -= 1
```

### Semantics

- `assign.op.1` `target += value` stores what `target = target + (value)` stores. `-=` and `*=` do the same with `-` and
  `*`. The types, the conversion and the run-time errors are those of that assignment. So `+=` also adds to the end
  of a `STRING`.
  <!-- src: language/compound-assignment "Compound assignment" -->
  <!-- test: verification\v94_a1_opassign_numbers; tests\frontend\opassign_check; crates\driver\tests\it\numbers\features.bas -->
- `assign.op.2` The target's indexes and keys are evaluated once, before the value.
  <!-- src: language/compound-assignment "The target of a compound assignment is evaluated once" -->
  <!-- test: verification\v94_b1_opassign_targets; verification\v94_c1_opassign_items -->
- `assign.op.3` In a FUNCTION, its own name is no target for `+=`, `-=` and `*=`. The name of one of its several results
  is one.
  <!-- src: language/compound-assignment "Where a compound assignment is refused" -->
  <!-- test: tests\frontend\opassign_errors; verification\v94_d1_opassign_first_result -->

### Exceptions

- `assign.op.4` `map[key] += value` raises error 9 when the map has no such key. `map[key] = value` adds it.
  <!-- src: language/collections "A map's values by key" -->
  <!-- test: verification\v94_c1_opassign_items; verification\v85_e4_maps -->

### Remarks

There is no `/=`.

## 9.4 Several results

### Syntax

<!-- grammar: MultipleAssignment -->
```ebnf
MultipleAssignment  = Target "," Target { "," Target } "=" Expression .
```
<!-- end grammar -->

### Examples

```qb64
DIM q AS LONG, r AS LONG
q, r = DivMod(17, 5)        ' 3 and 2
```

### Semantics

- `assign.many.1` The right side is a call of a FUNCTION with several results (chapter 11), and nothing else:
  `a, b = b, a` is an error. There are as many targets as results.
  <!-- src: language/procedures "Taking several results"; language/procedures "Where a call with several results may stand" -->
  <!-- test: tests\frontend\returnvalue_errors; verification\v96_b1_several_results; crates\driver\tests\it\numbers\features.bas -->
- `assign.many.2` The indexes and keys of all targets are evaluated first, from left to right, and then the call. Then each
  result is stored, from left to right. With `i` at 1, `i, a(i) = DivMod(17, 5)` stores into `a(1)`.
  <!-- src: crates\driver\tests\it\source_order.rs -->
  <!-- test: crates\driver\tests\it\source_order\calls.bas; verification\v96_b1_several_results -->
- `assign.many.3` Each target, the first one too, is a variable, an element of an array, an item of a list or a map,
  or a member of a record in any of them.
  <!-- src: language/procedures "Taking several results" -->
  <!-- test: verification\v96_f1_first_target; verification\v96_c1_results_items_errors; crates\driver\tests\it\numbers\features.bas -->

## 9.5 The program's data

### Syntax

<!-- grammar: DataStatement ReadStatement RestoreStatement data_text -->
```ebnf
DataStatement       = "DATA" [ data_text ] .
ReadStatement       = "READ" Expression { "," Expression } .
RestoreStatement    = "RESTORE" [ JumpTarget ] .
data_text           = <the items of a DATA statement: the rest of its line, up to a : outside quotes> .
```
<!-- end grammar -->

### Examples

```qb64
DIM who AS STRING, age AS LONG
READ who, age
PRINT who; age      ' Smith, Ann 31
DATA "Smith, Ann", 31
```

### Semantics

- `assign.data.1` The items of all `DATA` statements form one list for the whole program, in the order of the lines,
  those of procedures and of included files too. A `DATA` counts wherever it stands, and does nothing when it runs.
  <!-- src: language/data-read "The program's data" -->
  <!-- test: tests\corpus\slice\s39_data; tests\frontend\data_ir -->
- `assign.data.2` The items of one statement are divided by commas, up to a `:` or the end of the line. An item between
  two `"` is what stands between them, commas, colons and blanks too. Any other item is its text without the blanks
  around it. Nothing between two commas is an empty item. In an item, `'` and `{` are characters like any other: a
  comment does not start there.
  <!-- src: language/data-read "The program's data"; language/string-interpolation "What is not an interpolated string" -->
  <!-- test: tests\corpus\slice\s39_data; tests\frontend\interpolation_data_ir -->
- `assign.data.3` After an item between two `"`, only blanks stand before the next comma or the end of the statement.
  <!-- src: language/data-read "The program's data" -->
  <!-- test: tests\frontend\data_errors -->
- `assign.data.4` `READ` stores the next items into its targets, from left to right. A `STRING` takes an item's text. A
  number takes the number that the item writes, converted as chapter 6 says; an empty item is 0. An enum, a record, a
  list, a map and an item of a list or a map are no targets of `READ`.
  <!-- src: language/data-read "READ"; language/collections "An item is not every statement's target" -->
  <!-- test: tests\corpus\slice\s39_data; tests\frontend\data_typed; tests\frontend\coll_item_target_errors -->
- `assign.data.5` `RESTORE` makes the next `READ` start at the program's first item, and `RESTORE label` at the first
  `DATA` after the label. The label may stand in any body of the program, if only one body has a label of that name.
  <!-- src: language/data-read "RESTORE" -->
  <!-- test: tests\frontend\data_read_restore; tests\corpus\slice\s39_data -->

### Exceptions

- `assign.data.6` `READ` with no item left raises error 4.
  <!-- src: language/data-read "READ" -->
  <!-- test: tests\corpus\slice\s39_data -->
- `assign.data.7` `READ` into a number raises error 2 when the item is between two `"` or writes no number, and error 6
  when the number is out of the target's range. The target is then 0, and the item stays the next one.
  <!-- src: language/data-read "READ" -->
  <!-- test: tests\corpus\slice\s39_data -->

### Remarks

Against the edition `qb64pe`, `next` has `+=`, `-=`, `*=` and the targets of several results. A module may not hold
`DATA`, `READ` or `RESTORE` (chapter 13).

# 12. Arrays, records, lists and maps

This chapter is about the values that hold other values: how an array gets its elements, how a part is named, and
what may be done with a whole one. Their types are in chapter 4 and their declarations in chapter 5.

## 12.1 The bounds of an array

### Examples

```qb64
DIM a(3) AS LONG            ' 0 to 3: four elements
DIM b(1 TO 3, 1 TO 2) AS LONG
DIM c(n * 2) AS LONG        ' made when the line runs
```

### Semantics

- `array.bound.1` An array has 1 or more dimensions, each with a lower and an upper bound. `lower TO upper` gives both.
  A bound alone is the upper one, and the lower one is then 0, or 1 below `OPTION BASE 1`.
  <!-- src: language/arrays-and-types "Static arrays"; language/arrays-and-types "OPTION BASE" -->
  <!-- test: tests\corpus\slice\s20_arrays; tests\corpus\slice\s51_option_base -->
- `array.bound.2` Below `OPTION BASE 1`, a dimension written as the plain number `0` stays `0 TO 0`.
  <!-- src: language/arrays-and-types "OPTION BASE" -->
  <!-- test: verification\v24_e_option_base -->
- `array.bound.3` A bound is a number, rounded to a whole one. An upper bound below its lower bound is an error when both
  are known when compiling.
  <!-- src: language/arrays-and-types "Static arrays"; language/arrays-and-types "Dynamic arrays" -->
  <!-- test: tests\frontend\arrays_errors; tests\frontend\static_bounds_typed -->
- `array.bound.4` The name of an enum may stand for a dimension: `DIM cash(Side) AS LONG`. The dimension runs from the
  smallest value of the enum to the largest, and an index there is a value of that enum.
  <!-- src: language/enums "An array declared by an enum" -->
  <!-- test: verification\v81_c1_enum_arrays; tests\frontend\enum_array_errors -->
- `array.bound.5` `LBOUND(a, d)` and `UBOUND(a, d)` give the bounds of dimension `d`, and of the first without `d`.
  <!-- src: language/arrays-and-types "LBOUND and UBOUND" -->
  <!-- test: tests\corpus\slice\s20_arrays; tests\frontend\arrays_typed -->

### Exceptions

- `array.bound.6` `LBOUND` and `UBOUND` raise error 9 for a dimension that the array does not have, and for an array that
  has no elements now.
  <!-- src: language/arrays-and-types "LBOUND and UBOUND" -->
  <!-- test: tests\corpus\slice\s20_arrays; tests\corpus\slice\s55_erase -->

## 12.2 Static and dynamic arrays

### Syntax

<!-- grammar: RedimStatement RedimRest RedimWord third_name ArrayStatement EraseStatement -->
```ebnf
RedimStatement   = "REDIM" ( [ RedimWord ] ( "AS" LeadingType name | item_name )
                           | RedimWord RedimWord ( "AS" LeadingType name | third_name ) )
                   RedimRest { "," name RedimRest } .
RedimRest        = [ Bounds ] { "." name [ Bounds ] } [ "AS" Type ] [ "=" Expression ] .
RedimWord        = "_PRESERVE" | "_RETAIN" | "SHARED" .
third_name       = <a name other than AS> .
ArrayStatement     = EraseStatement | ArrayCopyStatement | OperationStatement .
EraseStatement     = "ERASE" name [ Arguments ] Postfix { "," name [ Arguments ] Postfix } .
```
<!-- end grammar -->

### Semantics

- `array.make.1` (open: Q35) An array is *static* or *dynamic*. The elements of a static one are there from the program's start to its
  end, and its bounds do not change. Those of a dynamic one are made when its `DIM` or `REDIM` runs.
  <!-- open: Q35 -->
  <!-- src: language/arrays-and-types "Static arrays"; language/arrays-and-types "Dynamic arrays" -->
  <!-- test: tests\corpus\slice\s52_dynamic; tests\frontend\dynamic_bounds_typed -->
- `array.make.2` (open: Q35) A `DIM` in the main module makes a static array when each bound is one number or the name of one
  constant, and `'$DYNAMIC` is not in effect. With any other bound it makes a dynamic one, `DIM a(2 + 3)` too. An
  array is also dynamic when a `REDIM` declares it, and when a procedure declares it with `DIM`.
  <!-- open: Q35 -->
  <!-- src: language/arrays-and-types "Static arrays"; language/arrays-and-types "Dynamic arrays"; language/arrays-and-types "Arrays in procedures" -->
  <!-- test: tests\frontend\dynamic_bounds_typed; tests\corpus\slice\s56_proc_arrays -->
- `array.make.3` The bounds of a dynamic array are evaluated when its statement runs. New elements hold their type's first
  value.
  <!-- src: language/arrays-and-types "Dynamic arrays" -->
  <!-- test: tests\corpus\slice\s52_dynamic -->
- `array.make.4` `REDIM` gives a dynamic array new bounds and new elements. `REDIM _PRESERVE` keeps the old values by
  their place in memory, where the first dimension varies fastest. `REDIM _RETAIN` keeps each value at its indexes,
  where the new bounds still have them.
  <!-- src: language/arrays-and-types "REDIM"; language/arrays-and-types "REDIM _PRESERVE"; language/arrays-and-types "REDIM _RETAIN" -->
  <!-- test: tests\corpus\slice\s53_redim; tests\corpus\slice\s54_redim_preserve; tests\corpus\slice\s112_redim_retain -->
- `array.make.5` A `REDIM` keeps the array's type and its number of dimensions. Another one is an error.
  <!-- src: language/arrays-and-types "REDIM" -->
  <!-- test: tests\frontend\redim_errors -->
- `array.make.6` `ERASE` gives each element of a static array its type's first value. It takes the elements of a dynamic
  array away, until a `DIM` or `REDIM` makes new ones.
  <!-- src: language/arrays-and-types "ERASE" -->
  <!-- test: tests\corpus\slice\s55_erase -->
- `array.make.7` A dynamic array that a procedure declares with `DIM` is new at each call, and gone at its end. One
  declared with `STATIC` is made at the program's start and keeps its elements.
  <!-- src: language/arrays-and-types "Arrays in procedures" -->
  <!-- test: tests\corpus\slice\s56_proc_arrays -->

### Exceptions

- `array.make.8` (open: Q35) A `DIM` of a dynamic array that has elements raises error 10, as a second run of the same `DIM` in a loop
  does. The array is not changed.
  <!-- open: Q35 -->
  <!-- src: language/arrays-and-types "Dynamic arrays" -->
  <!-- test: tests\corpus\slice\s52_dynamic -->
- `array.make.9` (open: Q35) A `REDIM` of a static array compiles, and raises error 10 when it runs.
  <!-- open: Q35 -->
  <!-- src: language/arrays-and-types "REDIM" -->
  <!-- test: tests\corpus\slice\s53_redim -->
- `array.make.10` A `DIM` or `REDIM` whose upper bound is below its lower bound raises error 5. The array then has no
  elements.
  <!-- src: language/arrays-and-types "Dynamic arrays" -->
  <!-- test: tests\corpus\slice\s52_dynamic; tests\corpus\slice\s53_redim -->

### Not fixed

- `array.make.11` How many elements fit in memory is implementation-defined. A `DIM` or `REDIM` of more ends the program
  with the message "Out of memory", which `ON ERROR` does not trap.
  <!-- src: language/arrays-and-types "Dynamic arrays" -->
  <!-- test: none -->

## 12.3 Elements and members

### Examples

```qb64
board(3, 4) = 1
ships(2).cargo(1) = 5
ships(2).title = "Argo"
```

### Semantics

- `array.part.1` `a(i, j)` is an element: one index for each dimension, each a number rounded to a whole one. Another
  count of indexes is an error.
  <!-- src: language/arrays-and-types "Array elements" -->
  <!-- test: tests\corpus\slice\s20_arrays; tests\frontend\arrays_errors -->
- `array.part.2` `r.m` is the member `m` of the record `r`. `r` may itself be an element, a member or an item:
  `fleet(2).lead.x`. A member that the type does not have is an error.
  <!-- src: language/arrays-and-types "Member access and dotted names" -->
  <!-- test: tests\frontend\member_access; tests\corpus\slice\s21_types -->
- `array.part.3` Where no record variable `r` is known, a name `r.m` is one variable whose name has a dot.
  <!-- src: language/arrays-and-types "Member access and dotted names" -->
  <!-- test: tests\frontend\module_dotted_name_errors; verification\v18_h_dotted_before_dim -->
- `array.part.4` A member that is an array has constant bounds, the same in every record of the type. `ERASE` gives its
  elements their first value.
  <!-- src: language/arrays-and-types "Member arrays" -->
  <!-- test: tests\corpus\slice\s61_member_arrays; tests\frontend\member_bound_errors -->
- `array.part.5` Below `$UNSTABLE:TYPEFIELDS`, a member array marked `_DYNAMIC` has its own bounds in each record, which
  `REDIM r.m(…)` changes. They start as the `TYPE` block gives them.
  <!-- src: language/arrays-and-types "Dynamic member arrays" -->
  <!-- test: tests\corpus\slice\s114_dyn_members; tests\frontend\typefields_markers -->
- `array.part.6` A part of what a call gives cannot be named: `F(1).x`, `F[0]` and `F(1).Count` are errors. The value is
  stored in a variable first.
  <!-- src: language/collections "An operation is used on a place" -->
  <!-- test: tests\frontend\coll_op_errors -->

### Exceptions

- `array.part.7` An index outside its dimension's bounds raises error 9, and so does any index of an array that has no
  elements. A store then stores nothing.
  <!-- src: language/arrays-and-types "Array elements" -->
  <!-- test: tests\corpus\slice\s20_arrays; verification\v54_x44_erased_string_read -->
- `array.part.8` (open: Q33) Exception: a whole record stored in an element that does not exist raises error 9, and is stored in the
  array's first element.
  <!-- open: Q33 -->
  <!-- src: language/arrays-and-types "Whole user-type values" -->
  <!-- test: tests\corpus\slice\s60_type_whole -->

## 12.4 Whole arrays and records

### Syntax

<!-- grammar: ArrayCopyStatement ArrayPart -->
```ebnf
ArrayCopyStatement = "_ARRAYCOPY" ArrayPart "TO" ArrayPart .
ArrayPart          = name [ Bounds ] { "." name [ Bounds ] } [ "AS" Type ] .
```
<!-- end grammar -->

### Examples

```qb64
b() = a()                       ' every element
_ARRAYCOPY a(1 TO 2) TO b(3)    ' two elements
```

### Semantics

- `array.whole.1` `b() = a()` copies every element of `a` to `b`. Both have elements of one type and the same number of
  dimensions. `b` keeps its bounds.
  <!-- src: language/arrays-and-types "Whole-array assignment"; language/arrays-and-types "Whole-array assignment checks" -->
  <!-- test: tests\corpus\slice\s119_whole_array; tests\frontend\whole_array_errors -->
- `array.whole.2` `_ARRAYCOPY` copies a part of an array into another array, or into the same one, as if every element
  were read before one is written.
  <!-- src: language/arrays-and-types "_ARRAYCOPY" -->
  <!-- test: tests\corpus\slice\s131_arraycopy; tests\frontend\arraycopy_errors -->
- `array.whole.3` A whole array is also an argument, `name()`, of a parameter that is an array. It stands nowhere else:
  arrays are not compared, printed or given back by a FUNCTION.
  <!-- src: language/procedures "Array parameters"; language/arrays-and-types "A whole array as a value" -->
  <!-- test: tests\frontend\whole_values_errors; tests\frontend\array_params_errors -->
- `array.whole.4` A whole record is assigned to a place of its type, swapped with one, passed, given back by a FUNCTION,
  and added to a list or a map. Records are not compared or printed.
  <!-- src: language/arrays-and-types "Whole user-type values" -->
  <!-- test: tests\corpus\slice\s60_type_whole; tests\frontend\type_whole_errors; verification\v85_f1_function_results -->
- `array.whole.5` (open: Q34) In an assignment of a record that has a `STRING` in it, the indexes on both sides are evaluated again for
  each part of the record. With `F` and `G` FUNCTIONs, `a(F) = b(G)` may call each several times.
  <!-- open: Q34 -->
  <!-- src: language/arrays-and-types "Whole user-type values" -->
  <!-- test: tests\frontend\type_whole_ir -->

### Exceptions

- `array.whole.6` `b() = a()` raises error 9, and copies nothing, when the bounds of the two differ or one has no elements.
  `_ARRAYCOPY` does so when a part lies outside its array.
  <!-- src: language/arrays-and-types "Whole-array assignment at run time"; language/arrays-and-types "_ARRAYCOPY at run time" -->
  <!-- test: tests\corpus\slice\s119_whole_array; tests\corpus\slice\s131_arraycopy -->

## 12.5 Items of lists and maps

### Examples

```qb64
DIM names AS LIST OF STRING, age AS MAP OF STRING TO LONG
names = ["Ann", "Bo"]
names[0] = "Anna"
age["Bo"] = 31
IF age.Has("Bo") THEN PRINT age["Bo"]
```

### Semantics

- `array.item.1` `list[i]` is the item at index `i`, a number that is rounded to a whole one. The first item has index 0,
  whatever `OPTION BASE` says.
  <!-- src: language/collections "A list's items by index" -->
  <!-- test: verification\v85_d2_list_items -->
- `array.item.2` `map[key]` is the value under a key. An assignment to it adds the key if the map does not have it.
  <!-- src: language/collections "A map's values by key" -->
  <!-- test: verification\v85_e4_maps -->
- `array.item.3` A map keeps its keys in the order they were first added. A key that is removed and added again is the
  last.
  <!-- src: language/collections "A map keeps the order its keys were added in" -->
  <!-- test: verification\v85_e4_maps -->
- `array.item.4` An item is a place: its members, its own items and its operations are used as those of a variable, and
  change the item itself, as `m["a"].Add(4)` does. Statements of the library such as `INPUT` and `SWAP` do not take
  one, and neither does `READ`.
  <!-- src: language/collections "An item is a place"; language/collections "An item is not every statement's target" -->
  <!-- test: verification\v85_e3_item_places; tests\frontend\coll_item_target_errors -->
- `array.item.5` An item passed with `BYREF` is copied for the call, and copied back when the procedure ends.
  <!-- src: language/collections "An item as an argument" -->
  <!-- test: verification\v85_e5_item_args -->
- `array.item.6` `[a, b, …]` is a list, and `[]` an empty one. It stands only where the items' type is known: in an
  assignment to a list, as an argument for one, as a `RETURN` value, inside such a list, in `Add` and `Insert`, and
  after the `IN` of a `FOR EACH`. There is no such form of a map.
  <!-- src: language/collections "A list literal"; language/collections "Where a list literal may stand" -->
  <!-- test: verification\v85_d9_list_literal; tests\frontend\coll_literal_errors; tests\frontend\coll_map_literal_errors -->
- `array.item.7` A whole list or map is assigned to one of the same type, passed, given back by a FUNCTION, swapped and
  gone through by `FOR EACH`. Lists and maps are not compared, printed or computed with, and `_ARRAYCOPY` does not
  take an array of them.
  <!-- src: language/collections "What a list or a map is refused for" -->
  <!-- test: tests\frontend\coll_refused_errors -->
- `array.item.10` When a FUNCTION in an index, a key or the value to assign changes the list or the map, the item is found
  in it as it is after the call. A string that was read from an item before the call keeps its text: with `Wipe$` a
  FUNCTION that empties `names`, `names[0] + Wipe$` still starts with the item.
  <!-- src: language/collections "An item is a place" -->
  <!-- test: verification\v85_g3_item_let_go -->

### Exceptions

- `array.item.8` An index below 0 or not below the number of items raises error 9. So does reading a key that the map does
  not have.
  <!-- src: language/collections "A list's items by index"; language/collections "A map's values by key" -->
  <!-- test: verification\v85_d2_list_items; verification\v85_e4_maps -->
- `array.item.9` With `BYREF`, error 9 is raised when the procedure ends and the item is no longer there.
  <!-- src: language/collections "An item as an argument" -->
  <!-- test: verification\v85_e5_item_args -->

## 12.6 Operations of lists and maps

### Syntax

<!-- grammar: OperationStatement -->
```ebnf
OperationStatement = indexed_name ( Arguments | "[" Expression "]" ) { Arguments | "[" Expression "]" | "." name }
                     "." name [ CallArgument { "," CallArgument } | Arguments ] .
```
<!-- end grammar -->

### Semantics

- `array.oper.1` An operation is written after a list or a map and a dot, with its arguments in parentheses. These are
  statements.
  <!-- src: language/collections "Adding and removing a list's items"; language/collections "Sorting a list"; language/collections "A list and an array"; language/collections "A map's operations"; language/collections "An operation statement takes parentheses where CALLPARENS is on" -->
  <!-- test: verification\v85_d5_list_operations; verification\v85_e4_maps; verification\v86_c1_list_operations -->

  | Operation | Of | What it does |
  |---|---|---|
  | `Add(value)` | list | Puts the value after the last item |
  | `Insert(i, value)` | list | Puts the value before the item `i`, or at the end when `i` is the number of items |
  | `Remove(i)` | list | Takes the item `i` out; the later ones move down by one |
  | `Remove(key)` | map | Takes the key and its value out |
  | `Clear` | both | Takes everything out |
  | `Sort` | list | Orders the items from the smallest, equal ones in the order they had |
  | `Reverse` | list | Turns the order around |
  | `FromArray(a())` | list | Takes the elements of an array of one dimension in place of its items |
  | `ToArray(a())` | list | Gives a dynamic array the bounds 0 to the number of items less 1, and the items |

- `array.oper.2` These give a value.
  <!-- src: language/collections "Asking a list"; language/collections "A map's operations" -->
  <!-- test: verification\v85_d5_list_operations; verification\v85_e4_maps -->

  | Operation | Of | What it gives |
  |---|---|---|
  | `Count` | both | The number of items or keys, a `LONG` |
  | `Find(value)` | list | The index of the first item equal to the value, or -1 |
  | `Has(value)` | list | -1 when an item is equal to the value, else 0 |
  | `Has(key)` | map | -1 when the map has the key, else 0 |
  | `Keys`, `Values` | map | A list of the keys, or of the values, in the map's order |

- `array.oper.3` `Sort`, `Find` and `Has` are errors on a list of records, lists or maps. Numbers are ordered by value,
  strings by their bytes and enum values by their numbers. On a list of shared records, `Find` and `Has` look for the
  same record, and `Sort` is an error.
  <!-- src: language/collections "Asking a list"; language/collections "Sorting a list"; language/shared-records "What a reference is refused for" -->
  <!-- test: tests\frontend\coll_op_errors; tests\frontend\reftypes_out_errors; verification\v98_d1_ways_out -->

### Exceptions

- `array.oper.4` `Insert` and `Remove` with an index that is out of range, and `Remove` of a key that the map does not
  have, raise error 9 and change nothing.
  <!-- src: language/collections "Adding and removing a list's items"; language/collections "A map's operations" -->
  <!-- test: verification\v85_d5_list_operations; verification\v85_e4_maps -->
- `array.oper.5` An operation that memory is too small for, or that would pass 2147483647 items, raises error 7.
  <!-- src: language/collections "A list's count has a limit" -->
  <!-- test: verification\v85_e7_memory -->

## 12.7 Shared records

A `TYPE`'s record is a value: `=` copies it. A shared record is one record that several places refer to.

### Syntax

<!-- grammar: NewRecord NewField -->
```ebnf
NewRecord          = "NEW" name [ "(" [ NewField { "," NewField } [ "," ] ] ")" ] .
NewField           = name "=" Expression .
```
<!-- end grammar -->

### Examples

```qb64
REF TYPE City
    title AS STRING
    army AS Army OR NOTHING
END TYPE
REF TYPE Army
    supply AS LONG
    location AS City
END TYPE

DIM cairo AS City = NEW City(title = "Cairo")
DIM grant AS Army = NEW Army(supply = 9, location = cairo)
DIM a AS Army = grant           ' the same army
a.supply = 3
PRINT grant.supply; a = grant   ' 3 -1
cairo.army = grant
IF cairo.army <> NOTHING THEN PRINT cairo.army.location.title
```

### Semantics

- `array.ref.1` `NEW T(field = value, …)` makes a record of the shared record type `T` and gives a reference to it. Each
  run of it makes another record. The fields are named, in any order, each at most once. `NEW T` names none.
  <!-- src: language/shared-records "Making a record with NEW" -->
  <!-- test: verification\v98_a1_share; tests\frontend\reftypes_new_errors -->
- `array.ref.2` A field that `NEW` does not name gets its type's first value. One whose type is a shared record type
  without `OR NOTHING` has none, so leaving it out is an error.
  <!-- src: language/shared-records "Making a record with NEW"; language/shared-records "A field that must refer to a record" -->
  <!-- test: verification\v98_f1_records; tests\frontend\reftypes_new_errors -->
- `array.ref.3` An assignment copies the reference: both places then refer to the same record, and a change made through
  one is seen through the other. A copy of a record, a list, a map or an array copies the references in it, not the
  records they refer to.
  <!-- src: language/shared-records "Assignment shares the record" -->
  <!-- test: verification\v98_a1_share; verification\v98_f1_records -->
- `array.ref.4` A variable of a shared record type without `OR NOTHING` is declared with its value. The elements of an
  array and the members of a `TYPE` are declared `OR NOTHING`. The items of a list and the values of a map need not be.
  <!-- src: language/shared-records "Where a shared record type may stand" -->
  <!-- test: tests\frontend\reftypes_types_errors; tests\frontend\reftypes_types_check -->
- `array.ref.5` `a = b` is -1 when both refer to the same record or both are `NOTHING`, and else 0. `<>` gives the
  reverse. The fields do not count. The other comparisons, and comparing references to two types, are errors.
  <!-- src: language/shared-records "Comparing references" -->
  <!-- test: verification\v98_a1_share; tests\frontend\reftypes_compare_errors -->
- `array.ref.6` Where a record must be, `NOTHING` is an error. A value declared `OR NOTHING` is one too, and so is a field
  of it, unless the value is *known to be a record* there.
  <!-- src: language/shared-records "A reference that may be NOTHING"; language/shared-records "A dot on a value that may be NOTHING needs a test" -->
  <!-- test: tests\frontend\reftypes_test_errors; tests\frontend\reftypes_new_errors -->
- `array.ref.7` A variable `x`, or a dotted name such as `c.army`, is known to be a record in these places. An array's
  element and a FUNCTION's result never are.
  <!-- src: language/shared-records "A dot on a value that may be NOTHING needs a test" -->
  <!-- test: tests\frontend\reftypes_test_check; tests\frontend\reftypes_test_value_errors -->

  | After | Where |
  |---|---|
  | `IF x <> NOTHING`, `IF NOT x = NOTHING` | In the `THEN` part |
  | `IF x = NOTHING` | In the `ELSE` and `ELSEIF` parts, and after the `IF` when its part always leaves or gives `x` a record |
  | `DO WHILE x <> NOTHING`, `DO UNTIL x = NOTHING`, `WHILE x <> NOTHING` | In the body |
  | `DO UNTIL x <> NOTHING`, `LOOP UNTIL x <> NOTHING` and the like | After the loop, when each `EXIT` that leaves it knows `x` too |
  | `x <> NOTHING _ANDALSO` | In the right side, and in the `THEN` part of an `IF` with this condition |
  | `x = NOTHING _ORELSE` | In the right side, and in the `ELSE` part of an `IF` with this condition |
  | An assignment to `x` of a value that is a record | In the statements after it |
  | `FOR EACH x IN list` | In the body, when the items are declared without `OR NOTHING` |

- `array.ref.8` `x` stops being known at an assignment to it or to a part of its dotted name, where that variable is
  passed with `BYREF`, at a label and at `CLEAR`. In a loop whose body does one of these, it is not known at the start
  of a pass either. `AND` and `OR` are no test.
  <!-- src: language/shared-records "A dot on a value that may be NOTHING needs a test" -->
  <!-- test: tests\frontend\reftypes_test_errors -->
- `array.ref.9` A record lives as long as the program can reach it. No statement frees one. Records that only refer to each
  other, in a circle, are freed too.
  <!-- src: language/shared-records "The life of a record"; language/shared-records "Circles of records are freed" -->
  <!-- test: verification\v98_b1_circles; tests\libqb\ref_rt.cpp -->
- `array.ref.10` A reference is an error where a number, a string or the bytes of a value are taken: in arithmetic, as a
  condition, in `PRINT`, `INPUT`, `GET`, `PUT`, `LEN` and `_MEM`, and in a `DECLARE LIBRARY`. So are a record and an
  array that hold one, where their bytes are taken. `SWAP` of two variables of one type is allowed.
  <!-- src: language/shared-records "What a reference is refused for" -->
  <!-- test: tests\frontend\reftypes_out_errors -->

### Exceptions

- `array.ref.11` A use of a field through a reference that is `NOTHING` when the program runs raises error 91. A read then
  gives the field's first value, and a store does nothing. This happens when a procedure that is called after the
  test sets the tested place to `NOTHING`.
  <!-- src: language/shared-records "The check at run time" -->
  <!-- test: verification\v98_c1_nothing; verification\v98_h1_unhandled -->
- `array.ref.12` A FUNCTION whose result must be a record, and that ends without giving one, raises error 91 at the call.
  <!-- src: language/shared-records "A failed read of a reference" -->
  <!-- test: verification\v98_c1_nothing -->
- `array.ref.13` A read that raised an error, as `c = cities[99]`, gives `NOTHING`, also to a place without `OR NOTHING`.
  <!-- src: language/shared-records "A failed read of a reference" -->
  <!-- test: verification\v98_c1_nothing -->

### Not fixed

- `array.ref.14` When a record that cannot be reached is freed is implementation-defined. After an error whose handler ends
  with `RESUME label`, the records that the variables of a procedure left so refer to are kept until the program
  ends.
  <!-- src: language/shared-records "The life of a record"; language/shared-records "Circles of records are freed" -->
  <!-- test: verification\v98_d1_ways_out -->

### Remarks

Against the edition `qb64pe`, `next` has lists, maps, shared records and dimensions by an enum.

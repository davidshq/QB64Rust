# Arrays and user types

An array holds elements of one type in one or more dimensions, static or dynamic. A `TYPE` block defines a user type
of members, single values or arrays.

The pages of this area: [DIM](../entries/dim.md), [REDIM](../entries/redim.md), [ERASE](../entries/erase.md),
[LBOUND](../entries/lbound.md), [UBOUND](../entries/ubound.md), [OPTION](../entries/option.md),
[TYPE](../entries/type.md), [_ARRAYCOPY](../entries/_arraycopy.md), [COMMON](../entries/common.md),
[$DYNAMIC](../entries/meta-dynamic.md), [$STATIC](../entries/meta-static.md), [SWAP](../entries/swap.md).

## Arrays

`DIM name(bounds)` declares an array; each index of an element is converted to an integer, and one outside its
dimension's bounds raises error 9.
<!-- src: language/arrays-and-types "Static arrays"; language/arrays-and-types "Array elements"; tests\reference\examples\dim_1 -->

An array is dynamic when its first declaration is a `REDIM`, a `DIM` with a bound that is no constant, a `DIM` in a
procedure that is not `STATIC`, or a declaration under `$DYNAMIC`. `REDIM` gives it new bounds, `REDIM _PRESERVE`
keeping the values.
<!-- src: language/arrays-and-types "Dynamic arrays"; language/arrays-and-types "REDIM _PRESERVE"; tests\reference\examples\redim_1 -->

`ERASE` sets a static array's elements to zero or empty and releases a dynamic one.
<!-- src: language/arrays-and-types "ERASE"; tests\reference\examples\erase_1 -->

A name used with an index and declared nowhere makes an implicit array, with bounds from `OPTION BASE` to 10 in each
dimension.
<!-- src: language/arrays-and-types "Implicit arrays"; language/arrays-and-types "OPTION BASE" -->

## Arrays in the edition next

In the edition `next` the declaration of an array says whether its bounds can change:

| Declaration | The array |
|---|---|
| `DIM a(9) AS LONG`, `DIM a(n) AS LONG` | Fixed: its bounds stay, also when they are computed |
| `DIM a() AS LONG`, `STATIC a() AS LONG`, `COMMON a() AS LONG` | Resizable: it has no elements until `REDIM a(9)` |
| A parameter `BYREF REDIM a() AS LONG` | The caller's resizable array |
| Any other parameter `a() AS LONG` | Fixed, whatever array is passed |
<!-- src: crates\driver\tests\it\declarations.rs; tests\frontend\next_arrays_errors.bas -->

[REDIM](../entries/redim.md) only resizes. It is an error for a fixed array and for a name that no `DIM` declares, so a
misspelled name makes no second array. It needs no type. [ERASE](../entries/erase.md) clears a fixed array and takes the
elements of a resizable one away. An array is declared once, and a `DIM` in a procedure hides a shared array of the name.
<!-- src: crates\driver\tests\it\declarations.rs; tests\frontend\next_arrays_errors.bas -->

```text
DIM names() AS STRING
REDIM names(2)
names(2) = "Ann"
Grow(BYREF names(), 5)
PRINT UBOUND(names); names(2)

SUB Grow (BYREF REDIM list() AS STRING, last AS LONG)
    REDIM _PRESERVE list(last)
END SUB
```

The program prints ` 5 Ann`.
<!-- src: crates\driver\tests\it\declarations.rs -->

While an element of a resizable array is passed `BYREF`, the array cannot be resized: `REDIM` and `ERASE` of it raise
error 10 until the call has ended, since the procedure still holds the element.
<!-- src: crates\driver\tests\it\declarations.rs -->

## User types

A `TYPE` block's members are numbers, fixed-length strings, `STRING`s and earlier user types, each a single value or
an array.
<!-- src: language/arrays-and-types "User types"; language/arrays-and-types "Member arrays"; tests\reference\examples\type_1 -->

A whole user-type value copies all its members, and `target() = source()` copies a whole array, deeply: strings and
dynamic member arrays are copied, not shared.
<!-- src: language/arrays-and-types "Whole user-type values"; language/arrays-and-types "Whole-array assignment" -->

A whole array `a()` written where a value or a variable goes, as in `PRINT a()` or `READ a()`, stands for its first
element, with no bounds check. That is why `b%() = a%()`, with a suffix on both names, copies only the first element
([LET](../entries/let.md)). With the fix `whole-array-value` on ([Fixes](fixes.md)), a whole array in an expression
is a compile error, as in QuickBASIC 4.5.
<!-- src: language/arrays-and-types "A whole array as a value"; language/arrays-and-types "Whole-array assignment checks" -->

## Shared records

With the language extension `REFTYPES`, which the edition `next` turns on, a `REF TYPE` block defines a record that
is shared and not copied. [`NEW`](../entries/new.md) makes one, and `b = a` makes both names refer to the same
record. Records can then refer to each other, as a city to its army and the army to its city
([REF TYPE](../entries/ref-type.md)).
<!-- src: verification\v98_a1_share.bas; verification\v98_i1_game.bas -->

```qb64
REF TYPE City
    cname AS STRING
    army AS Army OR NOTHING
END TYPE
REF TYPE Army
    supply AS LONG
    location AS City
END TYPE

DIM cairo AS City = NEW City(cname = "Cairo")
cairo.army = NEW Army(supply = 9, location = cairo)
IF cairo.army <> NOTHING THEN cairo.army.supply -= 1
```

A place whose type says `OR NOTHING` may refer to no record. A field of it is used only where a test shows that
there is one, and the compiler checks that ([NOTHING](../entries/nothing.md)). Use a `TYPE` for a plain value, such
as a position, and a `REF TYPE` for a thing that several places refer to.
<!-- src: tests\frontend\reftypes_test_check.bas; tests\frontend\reftypes_test_errors.bas -->

A program never frees a record. It goes away when nothing in the program can reach it, also when records refer to
each other in a circle.
<!-- src: verification\v98_b1_circles.bas; tests\libqb\ref_rt.cpp -->

## Copying elements

`_ARRAYCOPY` copies a range of elements from one array into another, as if every element were read before any is
written.
<!-- src: language/arrays-and-types "_ARRAYCOPY"; tests\reference\examples\_arraycopy_1 -->

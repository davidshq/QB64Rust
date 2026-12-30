# COMMON

`COMMON` declares variables and arrays of the main module, as `DIM` does. `COMMON SHARED` also makes them visible
in every procedure. [`CHAIN`](chain.md) passes their values to the program it starts.

## Syntax

```text
COMMON [SHARED] name [AS type] [, name() [AS type]]...
```

## Behavior

`COMMON name AS type` declares the variable as `DIM` does, and `COMMON SHARED` as `DIM SHARED` does, wherever the
line stands in the main module. Without `SHARED`, a procedure does not see it.
<!-- src: language/arrays-and-types "COMMON"; verification\v24_a_common; tests\reference\examples\common_1 -->

`COMMON name()` declares a dynamic array with no elements yet. What stands between its parentheses is ignored. A
`DIM` of the name and type below gives it its bounds, and `REDIM` gives it new ones. Using it before either raises
error 9.
<!-- src: language/arrays-and-types "COMMON"; tests\reference\examples\common_1 -->

In the edition `next`, only `REDIM` gives the array of `COMMON name()` its bounds. A `DIM` of the name is a second
declaration, which is an error.
<!-- src: tests\frontend\next_arrays_errors.bas -->

Both programs list the same types in the same order; the names may differ. The program chained to has the values
before its first statement. An array comes with its bounds, so a `DIM` of it there raises error 10. An array without
elements stays without. One that a program lists and never gives bounds is passed on to the next program as it came.
<!-- src: language/builtin-statements "CHAIN"; verification\v106_a1_chain_common -->

The array has the number of dimensions of the first index, `DIM` or `REDIM` that names it.
<!-- src: language/arrays-and-types "COMMON" -->

## Errors

These are compile errors:

- `COMMON` in a SUB or FUNCTION: "`COMMON` cannot stand inside a SUB or FUNCTION".
  <!-- src: language/arrays-and-types "COMMON" -->
- A second declaration of a `COMMON` variable: "name already in use: `a`". A `COMMON a` below `COMMON a AS LONG` is
  accepted.
  <!-- src: language/arrays-and-types "COMMON" -->
- A `_BIT`, as a variable or as an array that is given bounds: "a `_BIT` in `COMMON`: `CHAIN` hands on whole bytes".
  <!-- src: language/arrays-and-types "COMMON"; verification\v106_x01_common_bit -->
- A value of a `TYPE` with a `STRING` member, likewise: "a `TYPE T` value in `COMMON`: a UDT with a `STRING` member
  has no fixed size".
  <!-- src: language/arrays-and-types "COMMON"; verification\v106_x02_common_type_string -->
- A value or an array of a `TYPE` with a dynamic member array: "a `TYPE T` value in `COMMON`: a `TYPE` with a
  dynamic member array cannot be passed on".
  <!-- src: language/arrays-and-types "COMMON"; verification\v35_x39_common_shared -->
- A block name, as in `COMMON /name/ a`: "a `COMMON` block name (`/name/`) is not accepted".
  <!-- src: language/arrays-and-types "COMMON" -->
- A `DIM` without `AS` of an array that `COMMON name() AS type` lists: "`DIM g` needs an `AS` clause: `g` is listed
  by `COMMON … AS`".
  <!-- src: language/arrays-and-types "COMMON"; D-063 -->

## Differences

From QB64pe: `COMMON SHARED g() AS DOUBLE` followed by `DIM g(3)` compiles there, and makes a second array `g` of the
default type. QB64Rust rejects the `DIM`, as QuickBASIC 4.5 and BASIC PDS 7.1 do (`DIVERGENCES-QB64PE.md` D-063).
<!-- src: D-063 -->

From QB64pe: an array of fixed-length strings in `COMMON`, given bounds, is an error there. QB64Rust accepts it and
passes it (`DIVERGENCES-QB64PE.md` D-133).
<!-- src: D-133 -->

From QuickBASIC 4.5: named blocks, `COMMON SHARED /name/ x`, are accepted there. QB64Rust rejects them, as QB64pe
(`DIVERGENCES-QB45.md` Q-063).
<!-- src: Q-063; verification\qb45\q45_compile_rules -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:common_1 -->
```qb64
COMMON SHARED level AS INTEGER, names() AS STRING
DIM names(1 TO 2) AS STRING
level = 3
names(1) = "Lannes": names(2) = "Soult"
CALL Show
END

SUB Show
    PRINT "level"; level; names(1); " and "; names(2)
END SUB
```

Output:

```text
level 3 Lannes and Soult

Press any key to continue
```
<!-- end generated -->

## See also

[`DIM`](dim.md), [`SHARED`](shared.md), [`CHAIN`](chain.md).

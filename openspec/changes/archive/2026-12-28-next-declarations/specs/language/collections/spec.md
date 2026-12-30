## MODIFIED Requirements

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

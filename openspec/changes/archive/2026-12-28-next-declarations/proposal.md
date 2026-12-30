# Proposal: next-declarations

## Why

In the edition `next`, a declaration does not always say what a variable is, or how long it lives. A `DIM` in a loop
keeps the value of the last pass. `DIM a(5)` cannot be resized and `DIM a(2 + 3)` can. A `REDIM` of a misspelled name
makes a second array. A `REDIM` while one of the array's elements is passed `BYREF` loses a number, and with a string the
program reads memory that was freed (measured on 2026-12-28).

The user ruled on these on 2026-12-18 and 2026-12-27 (Q13, Q15, Q26, Q32 and Q35 of `studies\67` §7). They are one change
because `DIM` in a block and the two types of array change the same code and depend on each other.

## What Changes

All of it holds in the edition `next` only, but for the first form of `FOR EACH` below. **BREAKING** there.

- **A variable belongs to the block that declares it** (Q15). A `DIM` or `STATIC` in an `IF`, a loop, a `CASE` or a part of
  a `TRY` is known to the end of that block. Two separate blocks may use one name.
- **A `DIM` that runs again gives a new variable**, with its type's first value (Q13).

  ```basic
  FOR i AS LONG = 1 TO 3
      DIM total AS LONG        ' 0 at each pass. Today it keeps the last pass's value
      total = total + i
  NEXT
  PRINT total                  ' an error: total is known only inside the loop
  ```

- **`FOR EACH n AS LONG IN items` declares its variable**, known only in the loop (Q26). It comes with the extension
  `DIMINIT`, as `FOR i AS LONG = …` does. In `next`, a variable declared before the loop holds afterwards what the body
  left in it, for an enum too.
- **There are two types of array, and the declaration tells which** (Q35).

  ```basic
  DIM a(5) AS LONG             ' fixed, and so are DIM a(2 + 3) and DIM a(n)
  DIM b() AS LONG              ' resizable, without elements yet. Today this declares a number b
  REDIM b(5)                   ' REDIM only resizes: an error for a, and for an unknown name

  SUB Grow (BYREF REDIM x() AS LONG)    ' may resize the caller's array. The call is Grow(BYREF b())
  ```

- **A resize while an element of the array is passed `BYREF` raises error 10**, and the array stays as it was.
- `ERASE` of any fixed array sets its elements to their first value and keeps the bounds. Today it takes the elements of
  `DIM a(n)` away.
- `'$DYNAMIC`, `'$STATIC`, `REDIM SHARED`, and `DIM SHARED` or `COMMON` inside a block are compile errors.
- **An array passed to a parameter has exactly its element type** (Q32). An `_UNSIGNED LONG` array for a `LONG` parameter
  is a compile error.

Not in this change: member arrays in a `TYPE`, how numbers compute (`studies\69`), and a `CONST` in a block, which stays
known below the block.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language/control-flow`: the block a variable belongs to, and a `FOR EACH` line that declares its variable.
- `language/enums`: what the variable of a `FOR EACH` over an enum holds after the loop.
- `language/arrays-and-types`: fixed and resizable arrays, `REDIM`, `ERASE`, a `DIM` that runs again, and a resize while
  an element is passed.
- `language/procedures`: `BYREF REDIM`, and the element type of an array argument.
- `language/collections`: the array that `ToArray` takes.
- `compiler/editions`: the older forms that `next` leaves out.
- `editor/language-server`: completion offers a block's variables only inside the block.

## Impact

- **Compiler:** `crates\sema` (`check\decl.rs`, `blocks.rs`, `places.rs`, `proc.rs`, `byref.rs`, `collections.rs`),
  `crates\syntax` (the headers of `FOR EACH` and of a parameter), `crates\ir`, `crates\codegen-cpp`.
- **Runtime:** none in libqb. One small header that only programs which need the check for a resize get.
- **Editor:** `crates\lsp` (completion), `crates\format`.
- **Programs:** one of the edition `qb64pe` keeps its C++ to the byte. Programs of `next` that use `REDIM` as a
  declaration no longer compile. The guide's programs use neither `REDIM` nor `ERASE`.
- **Documents:** about a dozen pages of the reference, seven rules of the specification with its grammar,
  `CHANGELOG.md`.

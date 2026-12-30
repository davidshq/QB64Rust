# _OFFSET

`_OFFSET` is the type of a memory address, as wide as a pointer: 64 bits, or 32 on the
[wasm target](../chapters/wasm-target.md). `_OFFSET(variable)` is the function that gives a
variable's address. The suffix of the type is `%&`.

## Syntax

<!-- begin generated: syntax -->
```text
_OFFSET(variable)
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

```text
DIM name AS _OFFSET
DIM name AS _UNSIGNED _OFFSET
name%&
name~%&
```

## Arguments

- `variable`: a variable, an array element or an array.

## Result

The function gives an `_UNSIGNED _OFFSET`.

## Behavior

An `_OFFSET` takes 8 bytes and holds the values of a signed 64-bit integer. `_UNSIGNED _OFFSET`, suffix `~%&`,
holds those of an unsigned one. On the wasm target it takes 4 bytes and holds the values of a 32-bit integer.
<!-- src: language/numeric-semantics "Numeric types"; compiler/wasm-target "A pointer is 4 bytes on this target"; verification\v21_a_decls; verification\v24_a_define; verification\v73_a_type_layout -->

`_OFFSET(variable)` gives the address of the variable, the element or the array. It is the same address as the
`OFFSET` of a `_MEM` block of the variable.
<!-- src: language/mem-blocks "The address of a reference"; tests\reference\examples\_offset_1 -->

With an `_OFFSET` operand, `+`, `-`, `\`, `MOD` and the bit-by-bit operators work on integers. `*` with a
floating-point operand and `/` are computed in `_FLOAT` and rounded half to even. The result is an `_OFFSET`,
unsigned unless an `_OFFSET` operand is signed.
<!-- src: language/numeric-semantics "_OFFSET operands" -->

In the edition `next`, an `_OFFSET` is a whole number like any other: `o + 1` is an `_INTEGER64`, and `o / 4` a DOUBLE
([Numbers in the edition next](../chapters/numeric-semantics.md#numbers-in-the-edition-next)).
<!-- src: crates\driver\tests\it\numbers\generated_operators.bas; crates\sema\src\check\numbers.rs -->

## Errors

These are compile errors:

- `^` with an `_OFFSET` operand: "`^` cannot be used with an `_OFFSET`".
  <!-- src: language/numeric-semantics "_OFFSET operands"; verification\v21_x28_offset_power -->
- The suffix `%&` after a number, as in `5%&`: "an `_OFFSET` suffix cannot follow a number".
  <!-- src: language/numeric-semantics "Integer literal typing"; verification\v21_x10_offset_literal -->
- `_OFFSET` of a value that is no variable, as in `_OFFSET(5)`: "`_OFFSET` needs a variable, an element or an
  array". `_OFFSET` of a `_BIT` array is an error too, and so is `_OFFSET` of a `STRING` member of a variable or of
  a whole array of variable-length strings.
  <!-- src: language/mem-blocks "The address of a reference" -->

## Differences

From QB64pe: on macOS a program that prints an `_OFFSET`, or gives one to `STR$`, `ABS` or another built-in that
takes any number, does not compile ("call to 'qbs_str' is ambiguous"). QB64Rust compiles it and prints it as
Windows and Linux do (D-088).
<!-- src: D-088 -->

## Availability

<!-- begin generated: availability -->
Supported. All 24 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_offset_1 -->
```qb64
DIM a AS LONG
DIM o AS _OFFSET
o = _OFFSET(a)
PRINT "An _OFFSET takes"; LEN(o); "bytes"
PRINT "The address of a is not 0:"; o <> 0
END
```

Output:

```text
An _OFFSET takes 8 bytes
The address of a is not 0:-1 

Press any key to continue
```
<!-- end generated -->

## See also

[`_MEM`](_mem.md), [`_MEMGET`](_memget.md), [`_INTEGER64`](_integer64.md).

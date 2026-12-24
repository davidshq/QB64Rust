# VARPTR$

`VARPTR$(variable)` gives a string of three bytes: a type byte, then the variable's offset.

## Syntax

<!-- begin generated: syntax -->
```text
VARPTR(variable_name[(reference_index%)])
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Result

A STRING of 3 bytes.

## Behavior

The type byte is 2 for an INTEGER and 3 for a STRING; the other two bytes are the offset, the low byte first.
<!-- src: language/conventional-memory "VARPTR$"; tests\corpus\slice\s158_varptr_strings; tests\reference\examples\varptr-str_1 -->

For a fixed-length string the offset is its descriptor's, and for a member its variable's.
<!-- src: language/conventional-memory "VARPTR$"; tests\corpus\slice\s158_varptr_strings -->

Its use is in a command string of `DRAW`: `"X" + VARPTR$(s$)` runs the commands in `s$`, and `"=" + VARPTR$(v)`
stands for the value of `v`, as `"TA=" + VARPTR$(angle%)` ([`DRAW`](draw.md)).
<!-- src: verification\v82_b1_draw_commands -->

## Errors

- `VARPTR$` of an element of an array that is not of variable-length strings is QB64pe's error, and so is
  `VARPTR$` of a number member of an element (`VARPTR$(a(1).n)`). `VARPTR$` of a `STRING` member is a compile error.
  <!-- src: language/conventional-memory "VARPTR$"; language/conventional-memory "What VARPTR and VARSEG accept" -->

## Differences

From QB64pe: a `TYPE` variable of the main module that holds a `STRING` member, and that `VARPTR`, `VARSEG`, `SADD`
or `VARPTR$` names, lives in conventional memory there with its strings never made, so its first use crashes the
program. QB64Rust makes its strings, empty, and keeps QB64pe's place and member offsets
(`DIVERGENCES-QB64PE.md` D-037).
<!-- src: D-037 -->

A number or string variable passed to a parameter whose address is taken stops QB64pe with "UNEXPECTED INTERNAL
COMPILER ERROR!". QB64Rust compiles it, and what the procedure writes through the address reaches the caller's
variable (`DIVERGENCES-QB64PE.md` D-124).
<!-- src: D-124 -->

## Availability

<!-- begin generated: availability -->
Supported. All 5 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:varptr-str_1 -->
```qb64
DIM i AS INTEGER, s AS STRING
v$ = VARPTR$(i)
PRINT "VARPTR$ of an INTEGER:"; LEN(v$); "bytes, type"; ASC(v$, 1)
v$ = VARPTR$(s)
PRINT "VARPTR$ of a STRING:"; LEN(v$); "bytes, type"; ASC(v$, 1)
END
```

Output:

```text
VARPTR$ of an INTEGER: 3 bytes, type 2 
VARPTR$ of a STRING: 3 bytes, type 3 

Press any key to continue
```
<!-- end generated -->

## See also

[`VARPTR`](varptr.md), [`PLAY`](play.md), [`DRAW`](draw.md).

# _DECODEURL

`_DECODEURL$(text$)` turns the percent codes of a URL back into the bytes they stand for.

## Syntax

```text
plain$ = _DECODEURL$(text$)
plain$ = _DECODEURL(text$)
```

## Arguments

- `text$`: the encoded text, a STRING.

## Result

A STRING.

## Behavior

It is a function of every program, also under `OPTION _EXPLICIT`, and may be written without its `$`. It is a
FUNCTION of the BASIC file that QB64pe includes after a program's last line.
<!-- src: language/network "The URL functions"; tests\corpus\slice\s140_url -->

A `%` and the two characters after it become one byte, the value of those characters read as hexadecimal. The
digits may be upper or lower case: `%4a` and `%4A` both give `J`. Every other byte is kept as it is, so a `+` stays
a `+` and is not a blank.
<!-- src: read: crates\builtins\src\afterlastline.bm:97-117; verification\v44_d_url -->

A `%` is not checked. It always takes the next two characters, and reads them as `VAL` reads `&H`: `%zz` gives
`CHR$(0)`, a `%4` at the end gives `CHR$(4)`, and a `%` at the end gives `CHR$(0)`. No error is raised.
<!-- src: read: crates\builtins\src\afterlastline.bm:97-117; verification\v44_d_url -->

## Errors

- An argument that is a number, `_DECODEURL$(5)`: "a string is required for this parameter of a FUNCTION".
  <!-- src: language/network "The URL functions"; verification\v44_x56 -->
- A procedure of its name, `FUNCTION _DecodeURL$ (u$)`: "names starting with `_` are reserved", as for
  `_ENCODEURL$`.
  <!-- src: language/network "The URL functions" -->

## Availability

<!-- begin generated: availability -->
Supported. All 2 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: a$ = _DECODEURL$("a%20b") + _DECODEURL("c%20d") -->

## Example

<!-- begin generated: example:_decodeurl_1 -->
```qb64
PRINT _DECODEURL$("my%20page?q=%5B1%5D")
PRINT _DECODEURL$("a+b%2bc")
END
```

Output:

```text
my page?q=[1]
a+b+c

Press any key to continue
```
<!-- end generated -->

## See also

[`_ENCODEURL`](_encodeurl.md), [`_OPENCLIENT`](_openclient.md).

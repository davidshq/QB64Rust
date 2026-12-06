# _ENCODEURL

`_ENCODEURL$(text$)` gives `text$` percent-encoded for use in a URL, such as one given to `_OPENCLIENT("HTTP:…")`.

## Syntax

```text
encoded$ = _ENCODEURL$(text$)
encoded$ = _ENCODEURL(text$)
```

## Arguments

- `text$`: the text to encode, a STRING.

## Result

A STRING.

## Behavior

It is a function of every program, also under `OPTION _EXPLICIT`, and may be written without its `$`. It is a
FUNCTION of the BASIC file that QB64pe includes after a program's last line.
<!-- src: language/network "The URL functions"; verification\v44_x54; verification\v44_x55 -->

The text is read byte by byte, from left to right. Letters, digits, `-`, `.`, `_` and `~` are kept as they are.
<!-- src: read: crates\builtins\src\afterlastline.bm:59-93; verification\v44_d_url -->

`#`, `/`, `:`, `?`, `@`, `[` and `]` are kept until the first `?`. The first `?` starts the query, and after it
these characters are encoded.
<!-- src: read: crates\builtins\src\afterlastline.bm:59-93; verification\v44_d_url; tests\corpus\slice\s140_url -->

In the query, an `=` that ends a key and an `&` that ends a value are kept. Any other `=` or `&`, and every `=` or
`&` before the query, is encoded: `?a&b=c=d&&e` gives `?a%26b=c%3Dd&%26e`.
<!-- src: read: crates\builtins\src\afterlastline.bm:59-93; verification\v44_d_url -->

Every other byte becomes `%` and two upper-case hexadecimal digits. A blank becomes `%20`, not `+`. Bytes 0 to 31
and 127 to 255 are encoded the same way: `CHR$(0) + CHR$(255)` gives `%00%FF`.
<!-- src: read: crates\builtins\src\afterlastline.bm:59-93; verification\v44_d_url -->

An empty string gives an empty string. `_DECODEURL$` of the result gives the text back.
<!-- src: verification\v44_d_url; tests\corpus\slice\s140_url -->

## Errors

- An argument that is a number: "a string is required for this parameter of a FUNCTION".
  <!-- src: language/network "The URL functions"; verification\v44_x56 -->
- A call as a statement, `_ENCODEURL$ "a b"`: "`_ENCODEURL$` is a function, not a statement".
  <!-- src: verification\v44_x57 -->
- A store to it, `_ENCODEURL$(1) = "a"`: "`_ENCODEURL$` is a function of the language, which cannot be stored to".
  <!-- src: verification\v66_c20_auto_include_function_place -->
- A procedure of its name, `FUNCTION _EncodeURL$ (u$)`: "names starting with `_` are reserved". QB64pe gives
  "Invalid name".
  <!-- src: language/network "The URL functions"; verification\v44_x50 -->

## Availability

<!-- begin generated: availability -->
Supported. All 2 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: a$ = _ENCODEURL$("a b") + _ENCODEURL("c d") -->

## Example

<!-- begin generated: example:_encodeurl_1 -->
```qb64
url$ = "http://example.com/my page?name=Ann Lee&city=St. Paul"
PRINT _ENCODEURL$(url$)
PRINT _ENCODEURL$("50% off")
END
```

Output:

```text
http://example.com/my%20page?name=Ann%20Lee&city=St.%20Paul
50%25%20off

Press any key to continue
```
<!-- end generated -->

## See also

[`_DECODEURL`](_decodeurl.md), [`_OPENCLIENT`](_openclient.md).

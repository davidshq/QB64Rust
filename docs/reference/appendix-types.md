# Types

<!-- Written by tools/reference/reference.py render; do not edit. -->

Each numeric type: the suffix that gives a name the type, its size in bytes (`LEN` of a variable), and its
largest and smallest value. The sizes and values are the output of `verification/v82_o1_types`, recorded
with QB64pe and compared with QB64Rust: an integer variable set to its largest value and then to one more
wraps to the smallest. `LEN` of a `_BIT` variable is a compile error, so its size is given in bits.
`_FLOAT`'s range is not printed: in QB64pe the literal of its largest value is infinite. A `STRING`
holds any number of bytes, and a `STRING * n` exactly n ([Numbers](chapters/numeric-semantics.md),
[Fixed-length strings](chapters/fixed-length-strings.md)).

| Type | Suffix | Bytes | Largest | Smallest |
|---|---|---|---|---|
| [`_BYTE`](entries/_byte.md) | `%%` | 1 | 127 | -128 |
| `_UNSIGNED _BYTE` | `~%%` | 1 | 255 | 0 |
| [`INTEGER`](entries/integer.md) | `%` | 2 | 32767 | -32768 |
| `_UNSIGNED INTEGER` | `~%` | 2 | 65535 | 0 |
| [`LONG`](entries/long.md) | `&` | 4 | 2147483647 | -2147483648 |
| `_UNSIGNED LONG` | `~&` | 4 | 4294967295 | 0 |
| [`_INTEGER64`](entries/_integer64.md) | `&&` | 8 | 9223372036854775807 | -9223372036854775808 |
| `_UNSIGNED _INTEGER64` | `~&&` | 8 | 18446744073709551615 | 0 |
| [`_OFFSET`](entries/_offset.md) | `%&` | 8 | 9223372036854775807 | -9223372036854775808 |
| `_UNSIGNED _OFFSET` | `~%&` | 8 | 18446744073709551615 | 0 |
| [`_BIT`](entries/_bit.md) | `` ` `` | 1 bit | 0 | -1 |
| `_UNSIGNED _BIT` | `` ~` `` | 1 bit | 1 | 0 |
| `_BIT * 4` | `` `4 `` | 4 bits | 7 | -8 |
| `_UNSIGNED _BIT * 4` | `` ~`4 `` | 4 bits | 15 | 0 |
| [`SINGLE`](entries/single.md) | `!` | 4 | 3.402823E+38 | -3.402823E+38 |
| [`DOUBLE`](entries/double.md) | `#` | 8 | 1.797693134862315D+308 | -1.797693134862315D+308 |
| [`_FLOAT`](entries/_float.md) | `##` | 32 | not printed | not printed |

`_OFFSET` is as wide as a pointer: 8 bytes on Windows and Linux, 4 on the wasm target.

## In a library declaration

The C type of each numeric type, as QB64Rust's C++ declares a value of it (`c_type` in
`crates/codegen-cpp/src/names.rs`, with libqb's names of the types spelled out by `libqb/internal/c/os.h`).
In [`DECLARE LIBRARY`](entries/declare-library.md), a `BYVAL` parameter takes its value in this C type,
and any other parameter takes a pointer to it: a LONG is `int32_t*`. A `STRING` reaches C as a pointer to
its bytes and a `TYPE` as a pointer to the value; a `STRING` FUNCTION returns a `char*`
([Libraries](chapters/external-libraries.md)).

| Type | C type |
|---|---|
| `_BYTE` | `int8_t` |
| `_UNSIGNED _BYTE` | `uint8_t` |
| `INTEGER` | `int16_t` |
| `_UNSIGNED INTEGER` | `uint16_t` |
| `LONG` | `int32_t` |
| `_UNSIGNED LONG` | `uint32_t` |
| `_INTEGER64` | `int64_t` |
| `_UNSIGNED _INTEGER64` | `uint64_t` |
| `_OFFSET` | `intptr_t` |
| `_UNSIGNED _OFFSET` | `uintptr_t` |
| `SINGLE` | `float` |
| `DOUBLE` | `double` |
| `_FLOAT` | `long double` |

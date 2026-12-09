# _MEM

`_MEM` is the type of a memory block, and `_MEM(variable)` gives the block of a variable, an array or an element.
`_MEM(offset, size)` gives a block at an address.

## Syntax

```text
DIM block AS _MEM
block = _MEM(reference)
block = _MEM(offset, size)
```

## Behavior

A `_MEM` has the members `OFFSET`, `SIZE`, `TYPE`, `ELEMENTSIZE` (`_OFFSET` values), `IMAGE` and `SOUND` (LONG). It
may be used wherever a user type may, and a whole value copies.
<!-- src: language/mem-blocks "The _MEM type"; tests\corpus\slice\s88_mem_new_image -->

The block of a LONG has `SIZE` 4, `TYPE` 132 and `ELEMENTSIZE` 4, and its `OFFSET` is `_OFFSET` of the LONG. A
`STRING * 6` has `SIZE` 6 and `TYPE` 512.
<!-- src: language/mem-blocks "The _MEM type"; language/mem-blocks "A block of a reference"; language/mem-blocks "The address of a reference"; tests\reference\examples\_mem_1 -->

The block of an element reaches from it to the array's end; `_MEMELEMENT` gives the element alone. A member, a member
array and a whole array `a()` each have a block.
<!-- src: language/mem-blocks "A block of a reference"; tests\corpus\slice\s89_mem_references -->

In a value of a `TYPE` with a `STRING` member, the member counts 8 bytes, the size of a pointer. On the
[wasm target](../chapters/wasm-target.md) it counts 4, and `LEN` of a `_MEM` variable is 40, not 56.
<!-- src: language/mem-blocks "A block of a reference"; compiler/wasm-target "Layouts with pointers on this target"; verification\v73_b_mem -->

`_MEM(_OFFSET(a), 4)` is a block of 4 bytes at that address, of `TYPE` 16384.
<!-- src: language/mem-blocks "A block of an address" -->

`TYPE` is a sum of bits that say what the block holds, so a program can test it with `AND`.
<!-- src: verification\v32_a_blocks; language/mem-blocks "The _MEM type" -->

<!-- begin generated: memtype -->
`TYPE AND 127` is the size in bytes of one number, or of one pixel or one sample; it is 0 for a
string, a user type, a `_MEM` and memory with no type. Each other bit says what the block holds:

| Bit | Meaning |
|---|---|
| 128 | an integer |
| 256 | a floating-point number |
| 512 | a fixed-length string; its length is not added |
| 1024 | unsigned |
| 2048 | the pixels of an image (`_MEMIMAGE`) |
| 4096 | a `_MEM` |
| 8192 | an `_OFFSET` |
| 16384 | memory with no type: `_MEM(offset, size)` and `_MEMNEW` |
| 32768 | a user type, or a member of one reached by `_MEM` |
| 65536 | an array, or an element of one |

A `TYPE` of 0 is no block: the result of a failed `_MEMNEW` or `_MEMIMAGE`.

The value of each kind of block, from the recorded output of `verification/v32_a_blocks` and, for
`_MEMIMAGE` and `_MEMSOUND`, from `libqb/internal/c/libqb.cpp` and `libqb/internal/c/parts/audio/audio.cpp`:

| Block | `TYPE` | Parts |
|---|---|---|
| `_BYTE` | 129 | 1 + 128 |
| `_UNSIGNED _BYTE` | 1153 | 1 + 128 + 1024 |
| `INTEGER` | 130 | 2 + 128 |
| `_UNSIGNED INTEGER` | 1154 | 2 + 128 + 1024 |
| `LONG` | 132 | 4 + 128 |
| `_UNSIGNED LONG` | 1156 | 4 + 128 + 1024 |
| `_INTEGER64` | 136 | 8 + 128 |
| `_UNSIGNED _INTEGER64` | 1160 | 8 + 128 + 1024 |
| `_OFFSET` | 8328 | 8 + 128 + 8192 |
| `_UNSIGNED _OFFSET` | 9352 | 8 + 128 + 1024 + 8192 |
| `SINGLE` | 260 | 4 + 256 |
| `DOUBLE` | 264 | 8 + 256 |
| `_FLOAT` | 288 | 32 + 256 |
| `STRING * 6` | 512 | 512 |
| `_MEM` | 4096 | 4096 |
| a user type | 32768 | 32768 |
| `_MEM` of an `INTEGER` member of a user type | 32768 | 32768 |
| `_MEMELEMENT` of the same member | 130 | 2 + 128 |
| an array of `INTEGER`, or one of its elements | 65666 | 2 + 128 + 65536 |
| an array of `STRING * 3` | 66048 | 512 + 65536 |
| an array of a user type | 98304 | 32768 + 65536 |
| an element of an array of `_MEM` | 69632 | 4096 + 65536 |
| `_MEM(offset, 10)` | 16384 | 16384 |
| `_MEMNEW(16)` | 16384 | 16384 |
| `_MEMIMAGE` of a 256-color image | 3201 | 1 + 128 + 1024 + 2048 |
| `_MEMIMAGE` of a 32-bit image | 3204 | 4 + 128 + 1024 + 2048 |
| `_MEMSOUND` of samples in 32-bit floating point | 260 | 4 + 256 |
| `_MEMSOUND` of samples in signed 32-bit integer | 132 | 4 + 128 |
| `_MEMSOUND` of samples in signed 16-bit integer | 130 | 2 + 128 |
| `_MEMSOUND` of samples in unsigned 8-bit integer | 1153 | 1 + 128 + 1024 |

An `_OFFSET` is as wide as a pointer, so on the wasm target its size part is 4, not 8.
<!-- end generated -->

A block stops being valid when `_MEMFREE` frees it, when the SUB or FUNCTION whose variable it describes returns, and
when its array is redimensioned or erased.
<!-- src: language/mem-blocks "A block that is no longer valid" -->

## Errors

- A store to a member, such as `m.SIZE = 4`, is the compile error "Cannot set read-only element of _MEM TYPE".
  <!-- src: language/mem-blocks "The _MEM type" -->
- `_MEM` of a variable-length string is the compile error "_MEM cannot reference variable-length strings".
  <!-- src: language/mem-blocks "A block of a reference" -->
- `_MEM` of a list or a map (language extension `COLLECTIONS`), or of a `TYPE` value with one in it, is a compile
  error: "`_MEM` cannot take a `TEAM` value: its member `MEMBERS` is a `LIST OF STRING`, which has no fixed
  address".
  <!-- src: language/collections "A collection in a TYPE"; language/collections "What a list or a map is refused for"; tests\frontend\coll_type_member_errors.bas -->
- `_MEM(5, 4)`, whose address is not an `_OFFSET` value, is the compile error "Expected _MEM(_OFFSET-value,...)".
  <!-- src: language/mem-blocks "A block of an address" -->
- A negative size, `_MEM(o, -1)`, raises error 301, "Invalid size", which ends the program even under `ON ERROR`.
  <!-- src: language/mem-blocks "A block that is no longer valid"; tests\corpus\slice\s92_mem_error_301 -->

## Differences

`_MEM(p())` of an array parameter whose number of dimensions nothing above it has given takes the array's own
lock. QB64pe read the array's first 8 bytes as the lock there, so its block stopped being valid when element 0
changed.
<!-- src: D-016 -->

The block of a dynamic array that `ERASE` releases stops being valid, as after `REDIM`; QB64pe keeps it valid and
writes into freed memory.
<!-- src: language/mem-blocks "A block that is no longer valid"; D-043 -->

`_MEM(x.v())` of a `_DYNAMIC` member array that is not allocated, as after `ERASE x.v`, raises error 9 and gives a
block for which `_MEMEXISTS` is 0. QB64pe's program crashes there (`DIVERGENCES-QB64PE.md` D-021).
<!-- src: D-021 -->

## Availability

<!-- begin generated: availability -->
Supported. All 29 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_mem_1 -->
```qb64
DIM a AS LONG, m AS _MEM
m = _MEM(a)
PRINT "SIZE, TYPE, ELEMENTSIZE:"; m.SIZE; m.TYPE; m.ELEMENTSIZE
PRINT "OFFSET is the address of a:"; m.OFFSET = _OFFSET(a)
DIM s AS STRING * 6
m = _MEM(s)
PRINT "A STRING * 6:"; m.SIZE; m.TYPE
END
```

Output:

```text
SIZE, TYPE, ELEMENTSIZE: 4  132  4 
OFFSET is the address of a:-1 
A STRING * 6: 6  512 

Press any key to continue
```
<!-- end generated -->

## See also

[`_MEMELEMENT`](_memelement.md), [`_MEMGET`](_memget.md), [`_MEMPUT`](_memput.md), [`_MEMCOPY`](_memcopy.md), [`_MEMNEW`](_memnew.md), [`_OFFSET`](_offset.md).

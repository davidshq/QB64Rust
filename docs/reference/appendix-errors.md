# Run-time errors

<!-- Written by tools/reference/reference.py render; do not edit. -->

The run-time errors and their messages, as libqb gives them (`ERR` and `_ERRORMESSAGE$`), from
`libqb/internal/c/libqb/src/error_handle.cpp`. Any other number prints "Unprintable error". `ERROR 0` and a negative
number raise error 5 (`verification\v82_s3_error_numbers`).

`ON ERROR` and a `TRY` block take every error but these, which end the program: 300 to 315, and 256, 257, 259, 260, 261, 270, 271 and 502 to 518, which have messages of their own, such as
"Out of stack space" ([Memory blocks](chapters/mem-blocks.md),
[Assertions and $DEBUG](chapters/asserts-and-debug.md), `verification\v14_error_256`).

The column "Raised by" says whether libqb or the C++ that QB64Rust writes raises the error, read from
their calls of `error(n)` under `libqb/internal/c`, `crates/codegen-cpp/src`. The others are
QuickBASIC's numbers that only `ERROR n` raises, which `ON ERROR` traps as any other
(`verification\v82_s3_error_numbers`).

| Number | Message | Raised by |
|---|---|---|
| 1 | NEXT without FOR | only `ERROR n` |
| 2 | Syntax error | the runtime |
| 3 | RETURN without GOSUB | the runtime |
| 4 | Out of DATA | the runtime |
| 5 | Illegal function call | the runtime |
| 6 | Overflow | the runtime |
| 7 | Out of memory | the runtime |
| 8 | Label not defined | only `ERROR n` |
| 9 | Subscript out of range | the runtime |
| 10 | Duplicate definition | the runtime |
| 11 | Division by zero | the runtime |
| 12 | Illegal in direct mode | only `ERROR n` |
| 13 | Type mismatch | the runtime |
| 14 | Out of string space | only `ERROR n` |
| 16 | String formula too complex | only `ERROR n` |
| 17 | Cannot continue | only `ERROR n` |
| 18 | Function not defined | only `ERROR n` |
| 19 | No RESUME | only `ERROR n` |
| 20 | RESUME without error | the runtime |
| 24 | Device timeout | only `ERROR n` |
| 25 | Device fault | only `ERROR n` |
| 26 | FOR without NEXT | only `ERROR n` |
| 27 | Out of paper | only `ERROR n` |
| 29 | WHILE without WEND | only `ERROR n` |
| 30 | WEND without WHILE | only `ERROR n` |
| 33 | Duplicate label | only `ERROR n` |
| 35 | Subprogram not defined | only `ERROR n` |
| 37 | Argument-count mismatch | only `ERROR n` |
| 38 | Array not defined | only `ERROR n` |
| 40 | Variable required | only `ERROR n` |
| 50 | FIELD overflow | the runtime |
| 51 | Internal error | the runtime |
| 52 | Bad file name or number | the runtime |
| 53 | File not found | the runtime |
| 54 | Bad file mode | the runtime |
| 55 | File already open | the runtime |
| 56 | FIELD statement active | only `ERROR n` |
| 57 | Device I/O error | only `ERROR n` |
| 58 | File already exists | only `ERROR n` |
| 59 | Bad record length | the runtime |
| 61 | Disk full | only `ERROR n` |
| 62 | Input past end of file | the runtime |
| 63 | Bad record number | the runtime |
| 64 | Bad file name | the runtime |
| 67 | Too many files | only `ERROR n` |
| 68 | Device unavailable | the runtime |
| 69 | Communication-buffer overflow | only `ERROR n` |
| 70 | Permission denied | the runtime |
| 71 | Disk not ready | only `ERROR n` |
| 72 | Disk-media error | only `ERROR n` |
| 73 | Feature unavailable | only `ERROR n` |
| 74 | Rename across disks | only `ERROR n` |
| 75 | Path/File access error | the runtime |
| 76 | Path not found | the runtime |
| 91 | Object variable not set | the runtime |
| 258 | Invalid handle | the runtime |
| 300 | Memory region out of range | the runtime |
| 301 | Invalid size | the runtime |
| 302 | Source memory region out of range | the runtime |
| 303 | Destination memory region out of range | the runtime |
| 304 | Source and destination memory regions out of range | the runtime |
| 305 | Source memory has been freed | the runtime |
| 306 | Destination memory has been freed | the runtime |
| 307 | Memory already freed | the runtime |
| 308 | Memory has been freed | the runtime |
| 309 | Memory not initialized | the runtime |
| 310 | Source memory not initialized | the runtime |
| 311 | Destination memory not initialized | the runtime |
| 312 | Source and destination memory not initialized | the runtime |
| 313 | Source and destination memory have been freed | the runtime |
| 314 | _ASSERT failed | the runtime |
| 315 | _ASSERT failed (check console for description) | the runtime |

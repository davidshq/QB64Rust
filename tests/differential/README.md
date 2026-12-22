# Differential programs

Generated BASIC programs that compare the new compiler's numeric, string and array results with the old
compiler's (spec `testing/differential-tests`, design D2 of the OpenSpec change `m2-numeric-types`; the string and
array groups from `DECISIONS.md` 2026-11-07). Each `<group>\<name>.bas` has its
expected output in `<name>.output` beside it, recorded once with `qb64pe.exe`; running the programs needs no old
compiler. **The `.bas` files are generated: never edit them by hand** (tier 1 fails when one differs from the
generator).

## Groups

65 programs: 59 numeric ones, each for all numeric types, and 6 of strings and arrays (below the table). The numeric types (`crates\difftest\src\lib.rs`, `TYPES`): `_BYTE`, `INTEGER`, `LONG`, `_INTEGER64`,
`_OFFSET`, each also `_UNSIGNED`; `_BIT`, `_UNSIGNED _BIT * 7`, `_BIT * 24`, `_UNSIGNED _BIT * 40` (four widths stand
for `_BIT * n`: 1 bit, narrow, `int32` storage, `int64` storage); `SINGLE`, `DOUBLE`, `_FLOAT`. Each type has seven
value slots: its extremes, -1 (an unsigned type's largest value, the bits of -1), 0, 1 (0 for the 1-bit `_BIT`,
whose range is -1 to 0) and two seeded random values. A float's extremes are its largest finite literal and its
negative: `3.402823E+38`, `1.797693134862315D+308`, and for `_FLOAT` `1.797693134862315F+308`, because the old
compiler writes a `_FLOAT` literal as a C++ double (`1.18973149535723176F+4932` is infinite; it is `_FLOAT`'s
"beyond" value in `fold` and `print`).

| Group | Programs | What each line prints |
|---|---|---|
| `ops` | one per binary operator: `+ - * / \ MOD ^`, the six comparisons, `AND OR XOR EQV IMP _ANDALSO _ORELSE` (20) | `a op b` for every ordered pair of the 17 types and eight value pairs: min/min, max/max, min/max, max/min, -1/1, 0/1 and two random pairs; operands in variables |
| `fold` | one per binary operator (20) | the same with the operands written as literals (the 15 types with a literal suffix), plus two pairs one step beyond the range (above/below, below/above) of the integer types narrower than 64 bits and of `_FLOAT`: constant folding and literal typing against the old compiler, which does not fold |
| `unary` | `unary.bas` | `-`, `NOT`, `_NEGATE` on every type's slots |
| `store` | one per target type (17) | every type's slots stored into a variable of the target type, then printed |
| `print` | `print.bas` | `PRINT` and `STR$` of every type's slots from variables, and of every literal of the `fold` group |
| `str` | `concat`, `compare`, `funcs`, `mid_stmt` | for the three string kinds and eleven string values (below): `+` and the six comparisons on every ordered pair of kinds and values; `LEN`, `INSTR`, `ASC`, `UCASE$`, `LCASE$`, `LTRIM$`, `RTRIM$`, `LEFT$`, `RIGHT$` and `MID$` with counts and places below, at and beyond each value's ends (-1, 0, 100: error 5 where the old compiler raises it); the `MID$` statement into each kind |
| `array` | `numeric`, `string` | for every numeric type and every string kind: a one-dimensional array with a negative lower bound, a two-dimensional one and a dynamic one; their bounds and elements, reads and stores outside the bounds (error 9), `UBOUND` of a dimension that is not there, `REDIM _PRESERVE` that grows, shrinks and moves the lower bound, `REDIM`, and `ERASE` |

**The string kinds** (`STR_KINDS`): `STRING`, `STRING * 1` (truncates nearly every value) and `STRING * 4` (pads
the short values with spaces, truncates the long ones). **The string values** (`STR_SLOTS`): `""`, `"a"`, `"A"`,
`"ab"`, `"abc"`, `"abcde"`, `" a"`, `"a "`, `"b"`, `"a" + CHR$(0) + "b"` and `CHR$(255) + "a"`. The last two show
NUL and a byte above 127 in comparisons. Their text is never printed: a line shows the length and the places of
`CHR$(0)` and `CHR$(255)` instead. `array\string` uses the nine printable values only. One exception: after
`REDIM`, QB64pe fills a new `STRING * n` element with NUL bytes, and `array\string.output` holds those bytes as
printed.

The string groups found one difference when they were added (2026-11-07). `LEN(a(ix))` of a `STRING * n` array
with `ix` out of range was error 9 in the new compiler. QB64pe gives n without evaluating the index, as it does
for numeric elements. The compiler now does the same (spec `language/fixed-length-strings`).

A six-type group `old6` (the same programs for `INTEGER`, `LONG`, `_INTEGER64`, `SINGLE`, `DOUBLE`, `_FLOAT`
only, 48) let tier 2 check today's types while the full programs could not compile (`DECISIONS.md` 2026-10-08); it
went with task 10.1 of `m2-numeric-types` (2026-10-09), once all 59 passed.

<!-- counts:differential-membership -->
`pass.list` names **65** of the 65 programs.
<!-- /counts:differential-membership -->

Each line is labelled with the operator, the types and the value pair (`^ LONG SINGLE 7:`), so a differing line
names its case. Values are stored into their variables from literals of the variable's own type (the `_OFFSET`
types, which have no literal suffix, from `&&` and `~&&` literals; the smallest `_INTEGER64` as
`(-9223372036854775807&& - 1)`), so the store under test is not the one that creates the value.

Rules (spec "Safe programs"; each program's header names what it leaves out):

- `ON ERROR GOTO h` at the start; the handler prints ` error` and `ERR` and resumes next, so an error inside a line
  shows in that line's place (`^ BYTE SINGLE 8: error 5`).
- `\` and `MOD`: no divisor that rounds to 0; no smallest LONG or `_INTEGER64`, or float beyond LONG, divided by a
  divisor that rounds to -1 (the old program crashes, `DIVERGENCES-QB64PE.md` D-006).
- `^`: no type pair with an `_OFFSET` operand (a compile error in the old compiler).
- A `_BIT * 32` pad is DIMmed just before every `_BIT * 40`, so the old compiler's overlap hits the pad
  (`DIVERGENCES-QB64PE.md` D-009).
- No signed radix literal wider than its type (no radix literals at all), no `PRINT` comma, `SYSTEM` at the end (no
  key press needed).

## Regenerate, record, run

```text
cargo run -p qb64rust-difftest -- gen            # writes the programs that changed
cargo run -p qb64rust-difftest -- gen --check    # writes nothing; fails if a program is missing, differs or is extra
python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\differential --record
python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\differential ^
    --qb64 target\release\qb64rust.exe --list tests\differential\pass.list
```

`--record` uses `qb64pe.exe` (default build), runs each program twice and writes the `.output` only when both runs
agree. A program whose text changed must be recorded again before it is committed. Recorded 2026-10-08 against the
reference clone (`qb64pe.exe` 4.7.0): all 59 compile and run to their last line; 211 s for the whole set; a second
`--record` changed no file. `--category <group>` and `--glob <name>.bas` record or run a part.

The outputs are kept byte for byte (`.gitattributes` marks them `-text`). One change was made by hand: an infinite
or NaN result reads ` INF`, `-INF`, ` NAN` or `-NAN`, as QB64Rust prints it (`DIVERGENCES-QB64PE.md` D-010). The old
compiler wrote NUL bytes and the remains of an earlier number after `INF` (`+ SINGLE SINGLE 1:-INF<NUL>2979E+11`), or
the C library's ` inf` and `-nan(ind)`; on 2026-12-21 the `ops`, `fold`, `print` and `store` outputs were rewritten.
A new `--record` writes QB64pe's text again, and those lines must be rewritten the same way:
- after `INF`, `NAN` or `NAN(IND)`, cut the NUL and everything up to the next blank or line end, and `NAN(IND)`
  becomes `NAN`;
- `inf`, `nan` and `nan(ind)` become `INF`, `NAN` and `NAN`, keeping the blank or minus before them.

`gen --out <dir> --types <KEY,...>` writes the same programs for some of the types only (keys as in the labels,
e.g. `BYTE,UBYTE,LONG`), to record and run elsewhere. Such a subset is never written into this folder (`gen`
refuses).

## Tiers

- Tier 1 (`cargo test`): `crates\difftest\tests\it\fresh.rs` regenerates in memory and compares with these files, and
  requires a recording for each; `crates\driver\tests\it\inputs.rs` runs the front end over them (no panic, exact
  round trip, no false error) and requires every program that compiles cleanly to be in `pass.list`.
- Tier 2 and CI (`rust.yml`, job `tier2`, started by hand): the programs of `pass.list` built and run with `qb64rust`.

`pass.list` names the programs the new compiler passes, one `<group>/<name>` per line. It only grows; by the end of
`m2-numeric-types` it names every program. On 2026-10-08 it named 27 of the six-type group `old6`; since
2026-10-09 (design D7, task group 4: a suffixed literal held as C++ types its digits, believed the suffix's type) all
48 of it, which also fixed the 14 lines of its `fold` add, subtract and multiply programs where `-2147483648&` must be
held in 64 bits. Since 2026-10-09 (task group 5: the typing rules, conversions and C++ of the new types, corrected
against these programs, `studies\00` §5) it names all 59 programs; the 40 `fold` programs also pass with folding off
(`QB64RUST_NO_FOLD=1`). `old6` went with task 10.1 (above).

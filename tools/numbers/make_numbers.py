#!/usr/bin/env python3
"""Writes BASIC programs that compute with random whole numbers, and what each must print by Python's integers.

Run:  python tools/numbers/make_numbers.py            writes the programs and their output again
      python tools/numbers/make_numbers.py --check    says whether the files are what it would write

Python's integers have no limit, so they say whether a result fits (spec `language/numeric-semantics`; design D9 of
the OpenSpec change `next-numbers`). The seed is fixed: each run writes the same files. The programs are

- `generated_operators`: one operator, each type on each side of each;
- `generated_stores`: the same, stored in a variable of each type;
- `generated_nested`: several operators in one expression, with numbers written in the program among the operands.

Each case is one line of a `SELECT CASE` that runs in a `TRY` block. It prints its number, and then its result or the
number of its error.
"""

from __future__ import annotations

import argparse
import random
import sys
from dataclasses import dataclass
from pathlib import Path

SEED = 20261228
CASES = 380
FOLDER = Path(__file__).resolve().parents[2] / "crates/driver/tests/it/numbers"


class BasicError(Exception):
    """An error the program raises, with its number."""

    def __init__(self, number: int):
        """Keep the error's number."""
        super().__init__(number)
        self.number = number


@dataclass(frozen=True)
class Whole:
    """A whole-number type: the variables' name, how BASIC writes it, its bits, and whether it has a sign."""

    name: str
    basic: str
    bits: int
    signed: bool

    @property
    def low(self) -> int:
        """The smallest number it holds."""
        return -(1 << (self.bits - 1)) if self.signed else 0

    @property
    def high(self) -> int:
        """The largest number it holds."""
        return (1 << (self.bits - self.signed)) - 1

    def holds(self, n: int) -> bool:
        """Whether `n` is one of its numbers."""
        return self.low <= n <= self.high


INT64 = Whole("q", "_INTEGER64", 64, True)
UINT64 = Whole("uq", "_UNSIGNED _INTEGER64", 64, False)
TYPES = [
    Whole("b", "_BYTE", 8, True),
    Whole("ub", "_UNSIGNED _BYTE", 8, False),
    Whole("i", "INTEGER", 16, True),
    Whole("ui", "_UNSIGNED INTEGER", 16, False),
    Whole("l", "LONG", 32, True),
    Whole("ul", "_UNSIGNED LONG", 32, False),
    INT64,
    UINT64,
    Whole("four", "_BIT * 4", 4, True),
    Whole("ufour", "_UNSIGNED _BIT * 4", 4, False),
    Whole("bits", "_BIT * 13", 13, True),
    Whole("o", "_OFFSET", 64, True),
    Whole("uo", "_UNSIGNED _OFFSET", 64, False),
]

ARITHMETIC = ["+", "-", "*", "\\", "MOD"]
COMPARISONS = {
    "=": lambda a, b: a == b,
    "<>": lambda a, b: a != b,
    "<": lambda a, b: a < b,
    ">": lambda a, b: a > b,
    "<=": lambda a, b: a <= b,
    ">=": lambda a, b: a >= b,
}
BITS = {
    "AND": lambda a, b: a & b,
    "OR": lambda a, b: a | b,
    "XOR": lambda a, b: a ^ b,
    "EQV": lambda a, b: ~(a ^ b),
    "IMP": lambda a, b: ~a | b,
}
OPERATORS = [*ARITHMETIC, *COMPARISONS, *BITS]


@dataclass(frozen=True)
class Value:
    """An operand or a result: its number, its type, its text, and whether it is a number written in the program."""

    n: int
    type: Whole
    text: str
    written: bool = False


def in_bits(n: int, t: Whole) -> int:
    """The number of type `t` that has the low bits of `n`."""
    n &= (1 << t.bits) - 1
    return n - (1 << t.bits) if t.signed and n >> (t.bits - 1) else n


def bits_type(a: Value, b: Value) -> Whole:
    """The type of a bit operation (spec, "The type of a bit operation in the edition next")."""
    for x, y in ((a, b), (b, a)):
        if x.written and not y.written and not y.type.signed and y.type.holds(x.n):
            return y.type
    if not a.written and not b.written and not a.type.signed and not b.type.signed:
        return max(a.type, b.type, key=lambda t: t.bits)
    return UINT64 if UINT64 in (sized(a), sized(b)) else INT64


def sized(v: Value) -> Whole:
    """`_UNSIGNED _INTEGER64` for a value of 64 bits without a sign, else `_INTEGER64`."""
    return UINT64 if v.type.bits == 64 and not v.type.signed else INT64


def compute(op: str, a: Value, b: Value) -> tuple[int, Whole]:
    """What `a op b` is, and its type; raises the error the program raises."""
    if op in COMPARISONS:
        return -COMPARISONS[op](a.n, b.n), INT64
    if op in BITS:
        t = bits_type(a, b)
        return in_bits(BITS[op](a.n, b.n), t), t
    t = UINT64 if UINT64 in (sized(a), sized(b)) else INT64
    if op in ("\\", "MOD"):
        if b.n == 0:
            raise BasicError(11)
        # BASIC divides toward 0, Python toward minus infinity.
        q = abs(a.n) // abs(b.n) * (1 if (a.n < 0) == (b.n < 0) else -1)
        n = q if op == "\\" else a.n - q * b.n
    else:
        n = {"+": a.n + b.n, "-": a.n - b.n, "*": a.n * b.n}[op]
    if not t.holds(n):
        raise BasicError(6)
    return n, t


def a_number(r: random.Random, t: Whole) -> int:
    """A number of type `t`: often one at the edge of its range or near 0."""
    kind = r.randrange(6)
    if kind == 0:
        return r.choice([t.low, t.high])
    if kind == 1:
        return r.choice([n for n in (0, 1, -1, 2, -2, 3) if t.holds(n)])
    if kind == 2:
        return max(t.low, min(t.high, r.randrange(-10, 11)))
    # Of any size, not nearly always of the largest.
    n = r.getrandbits(r.randrange(1, t.bits + 1))
    return in_bits(-n if t.signed and r.randrange(2) else n, t)


def number_text(r: random.Random, n: int) -> str:
    """How the program writes `n`: now and then in another base."""
    if n >= 0 and r.randrange(4) == 0:
        return r.choice([f"&H{n:X}", f"&O{n:o}", f"&B{n:b}"])
    return str(n)


class Case:
    """One line of a program: the variables it sets, and what it prints."""

    def __init__(self, r: random.Random):
        """Start with no variables set."""
        self.r = r
        self.sets: list[str] = []
        self.used: dict[str, int] = {}

    def variable(self, t: Whole) -> Value:
        """A variable of type `t`, set to a random number."""
        n = a_number(self.r, t)
        self.used[t.name] = self.used.get(t.name, 0) + 1
        name = f"{t.name}{self.used[t.name]}"
        self.sets.append(f"{name} = {number_text(self.r, n)}")
        return Value(n, t, name)

    def written(self) -> Value:
        """A number written in the program, which counts as an `_INTEGER64` where that holds it."""
        n = a_number(self.r, self.r.choice(TYPES))
        text = number_text(self.r, n)
        return Value(n, INT64 if INT64.holds(n) else UINT64, f"({text})" if n < 0 else text, True)

    def line(self, k: int, action: str) -> str:
        """The `CASE` line `k`."""
        return ": ".join([f"        CASE {k}", *self.sets, action]) + "\n"


def shown(n: int) -> str:
    """A number as `PRINT` writes it."""
    return f"{n} " if n < 0 else f" {n} "


def result_line(k: int, result: int | BasicError) -> str:
    """What the program prints for case `k`."""
    return (
        shown(k)
        + (f"error{shown(result.number)}" if isinstance(result, BasicError) else shown(result))
        + "\n"
    )


def operator_case(r: random.Random, k: int, store: bool) -> tuple[str, str]:
    """A case of one operator, printed or stored. The operator and one operand's type go round, so each meets each."""
    case = Case(r)
    op = OPERATORS[k % len(OPERATORS)]
    turn = k // len(OPERATORS)
    sides = [case.variable(TYPES[turn % len(TYPES)]), case.variable(r.choice(TYPES))]
    if turn // len(TYPES) % 2:
        sides.reverse()
    a, b = sides
    text = f"{a.text} {op} {b.text}"
    target = TYPES[(k + turn) % len(TYPES)]
    result: int | BasicError
    try:
        result, _ = compute(op, a, b)
        if store and not target.holds(result):
            result = BasicError(6)
    except BasicError as e:
        result = e
    action = f"{target.name}0 = {text}: PRINT {target.name}0" if store else f"PRINT {text}"
    return case.line(k, action), result_line(k, result)


def expression(case: Case, depth: int) -> tuple[str, Value | BasicError]:
    """An expression of up to `depth` operators in depth: its text, and its value or the first error it raises."""
    r = case.r
    if depth == 0 or r.randrange(5) == 0:
        v = case.written() if r.randrange(3) == 0 else case.variable(r.choice(TYPES))
        return v.text, v
    if r.randrange(6) == 0:
        return negated(*expression(case, depth - 1))
    # Mostly arithmetic: a comparison hides how large its operands were.
    op = r.choice(ARITHMETIC if r.randrange(4) else OPERATORS)
    left, a = expression(case, depth - 1)
    right, b = expression(case, depth - 1)
    text = f"({left} {op} {right})"
    for v in (a, b):
        if isinstance(v, BasicError):
            return text, v
    try:
        n, t = compute(op, a, b)
    except BasicError as e:
        return text, e
    return text, Value(n, t, text)


def negated(text: str, v: Value | BasicError) -> tuple[str, Value | BasicError]:
    """A `-` before an expression: before a written number it is part of the number."""
    text = f"(-{text})"
    if isinstance(v, BasicError):
        return text, v
    written = v.written
    t = UINT64 if written and not INT64.holds(-v.n) and UINT64.holds(-v.n) else INT64
    return text, (Value(-v.n, t, text, written) if t.holds(-v.n) else BasicError(6))


def nested_case(r: random.Random, k: int) -> tuple[str, str]:
    """A case with a nested expression."""
    while True:
        case = Case(r)
        text, v = expression(case, 3)
        # A number alone, or one that no type holds, is a compile error or shows nothing.
        if " " not in text:
            continue
        return case.line(k, f"PRINT {text}"), result_line(
            k, v if isinstance(v, BasicError) else v.n
        )


def declarations(lines: list[str]) -> str:
    """The `DIM` lines of the variables that `lines` use."""
    words = set(
        " ".join(lines)
        .replace("(", " ")
        .replace(")", " ")
        .replace("-", " ")
        .replace(":", " ")
        .split()
    )
    out = ""
    for t in TYPES:
        names = [f"{t.name}{i}" for i in range(20) if f"{t.name}{i}" in words]
        if names:
            out += "DIM " + ", ".join(f"{n} AS {t.basic}" for n in names) + "\n"
    return out


def program(title: str, cases: list[tuple[str, str]]) -> tuple[str, str]:
    """The program of `cases` and what it prints."""
    lines = [line for line, _ in cases]
    source = (
        f"' {title}\n"
        "' Written by tools\\numbers\\make_numbers.py: do not edit.\n"
        "$CONSOLE:ONLY\n"
        "DIM k AS LONG\n"
        f"{declarations(lines)}"
        f"FOR k = 0 TO {len(cases) - 1}\n"
        "    PRINT k;\n"
        "    TRY\n"
        "        SELECT CASE k\n"
        f"{''.join('    ' + line for line in lines)}"
        "        END SELECT\n"
        "    CATCH\n"
        '        PRINT "error"; ERR\n'
        "    END TRY\n"
        "NEXT\n"
        "SYSTEM\n"
    )
    return source, "".join(out for _, out in cases)


def files() -> dict[str, str]:
    """The name and text of every file."""
    r = random.Random(SEED)
    programs = {
        "generated_operators": program(
            "One operator on two whole numbers, in the edition `next`.",
            [operator_case(r, k, False) for k in range(CASES)],
        ),
        "generated_stores": program(
            "The result of an operator stored in a variable, in the edition `next`.",
            [operator_case(r, k, True) for k in range(CASES)],
        ),
        "generated_nested": program(
            "Several operators in one expression, and written numbers, in the edition `next`.",
            [nested_case(r, k) for k in range(CASES)],
        ),
    }
    out = {}
    for name, (source, printed) in programs.items():
        out[f"{name}.bas"] = source
        out[f"{name}.out"] = printed
    return out


def main(argv: list[str]) -> int:
    """Write the files, or with `--check` say which of them differ."""
    parser = argparse.ArgumentParser(
        description="Programs of random whole numbers for the edition `next`."
    )
    parser.add_argument(
        "--check", action="store_true", help="write nothing; end with 1 when a file differs"
    )
    check = parser.parse_args(argv).check
    stale = []
    for name, text in files().items():
        path = FOLDER / name
        if check:
            if not path.exists() or path.read_text("utf8") != text:
                stale.append(name)
        else:
            path.write_text(text, "utf8", newline="\n")
    for name in stale:
        print(f"{name} is not what make_numbers.py writes")
    return 1 if stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

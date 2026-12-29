#!/usr/bin/env python3
"""Tests of make_numbers.py: its arithmetic against results worked out by hand, and that its files are up to date.

Run:  python -m unittest discover -s tools/numbers -p "test_*.py"
"""

from __future__ import annotations

import unittest

import make_numbers as mn

BY_NAME = {t.name: t for t in mn.TYPES}


def var(name: str, n: int) -> mn.Value:
    """A variable of the type called `name` that holds `n`."""
    return mn.Value(n, BY_NAME[name], name)


def lit(n: int) -> mn.Value:
    """A number written in the program."""
    return mn.Value(n, mn.INT64 if mn.INT64.holds(n) else mn.UINT64, str(n), True)


def said(op: str, a: mn.Value, b: mn.Value) -> int | str:
    """What `a op b` gives, or its error."""
    try:
        return mn.compute(op, a, b)[0]
    except mn.BasicError as e:
        return f"error {e.number}"


class Computing(unittest.TestCase):
    """The rules of the spec `language/numeric-semantics`."""

    def test_ranges(self):
        """The range of a type."""
        self.assertEqual((BY_NAME["i"].low, BY_NAME["i"].high), (-32768, 32767))
        self.assertEqual((BY_NAME["ufour"].low, BY_NAME["ufour"].high), (0, 15))

    def test_arithmetic(self):
        """Results in 64 bits, toward 0, and what does not fit."""
        top = mn.INT64.high
        self.assertEqual(said("*", var("i", 300), var("i", 300)), 90000)
        self.assertEqual(said("+", var("q", top), var("b", 1)), "error 6")
        self.assertEqual(said("+", var("uq", top), var("b", 1)), top + 1)
        self.assertEqual(said("-", var("uq", 5), var("i", 6)), "error 6")
        self.assertEqual(said("\\", var("l", -7), var("l", 2)), -3)
        self.assertEqual(said("MOD", var("l", -7), var("l", 2)), -1)
        self.assertEqual(said("MOD", var("l", 7), var("l", -2)), 1)
        self.assertEqual(said("\\", var("q", mn.INT64.low), var("i", -1)), "error 6")
        self.assertEqual(said("MOD", var("q", mn.INT64.low), var("i", -1)), 0)
        self.assertEqual(said("\\", var("q", 1), var("i", 0)), "error 11")

    def test_comparisons(self):
        """By value, whatever the types."""
        self.assertEqual(said("<", var("l", -2), var("uq", 1)), -1)
        self.assertEqual(said("=", var("b", -1), var("ub", 255)), 0)

    def test_bits(self):
        """The type of a bit operation, which says what a negative operand and `EQV` give."""
        self.assertEqual(said("AND", var("l", -1), lit(0xFFFFFFFF)), 0xFFFFFFFF)
        self.assertEqual(said("OR", var("l", -1), var("uq", 0)), mn.UINT64.high)
        self.assertEqual(said("EQV", var("ub", 0), var("ui", 0)), 65535)
        self.assertEqual(said("EQV", var("ub", 0), lit(0)), 255)
        self.assertEqual(said("EQV", var("ub", 0), lit(256)), -257)
        self.assertEqual(said("IMP", var("i", 1), var("i", 0)), -2)

    def test_minus(self):
        """A `-` before a value is a 64-bit result; before a written number it is part of it."""
        self.assertEqual(mn.negated("uq", var("uq", 5))[1].n, -5)
        self.assertEqual(mn.negated("q", var("q", mn.INT64.low))[1].number, 6)
        self.assertTrue(mn.negated("5", lit(5))[1].written)


class Files(unittest.TestCase):
    """The programs."""

    def test_same_each_time(self):
        """Two runs give the same text, and the files hold it."""
        self.assertEqual(mn.files(), mn.files())
        self.assertEqual(mn.main(["--check"]), 0)

    def test_each_type_meets_each_operator(self):
        """`generated_operators` has each operator with a variable of each type."""
        source = mn.files()["generated_operators.bas"]
        for op in mn.OPERATORS:
            lines = [
                line for line in source.splitlines() if f" {op} " in line.rpartition("PRINT")[2]
            ]
            for t in mn.TYPES:
                self.assertTrue(any(f"{t.name}1 = " in line for line in lines), (op, t.name))


if __name__ == "__main__":
    unittest.main()

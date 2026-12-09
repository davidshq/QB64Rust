"""Tests of old_wording.py's rules that need no compiler: python -m unittest discover -s tools/diagnostics"""

import unittest

import old_wording


class NamesFile(unittest.TestCase):
    """Tests of names file."""

    def test_words_joined_by_a_slash_are_no_path(self):
        """Words joined by a slash are no path."""
        for old in (
            "Illegal SUB/FUNCTION parameter",
            "Expected variable/value after 'NOT'",
            "Expected STRING * number/constant",
            "Embed-Handle 'h' has invalid chars, use Aa-Zz/0-9 only",
        ):
            self.assertFalse(old_wording.names_file(old), old)

    def test_recorded_paths_are_files(self):
        """Recorded paths are files."""
        for old in (
            "File v16_only_main.bi not found in line 2 of <verification>\\v16_inc/x2.bi included",
            "File '<verification>\\v29_inc/missing.ico' not found",
            "Could not find sub/function 'nothing_here' in 'internal\\c\\parts\\core\\core.a'",
            "Syntax error in line 1 of x.bm included",
        ):
            self.assertTrue(old_wording.names_file(old), old)


# The pattern of a message (placeholders, numbers, keyword spans) is made by the compiler and tested there:
# `crates\base\src\old_wording.rs`, tests `keys` and `the_word_list_is_a_parameter`.


class Template(unittest.TestCase):
    """Tests of template."""

    def test_forms_in_the_compilers_order(self):
        """Forms in the compilers order."""
        forms = [
            ("=", "count"),
            ("U", "COUNT"),
            ("P", "count"),
            ("PU", "COUNT"),
            ("S", "count"),
            ("SU", "COUNT"),
        ]
        text, marks = old_wording.template("Variable 'count' (LONG) not defined", [forms])
        self.assertEqual(text, "Variable '\x000\x00' (LONG) not defined")
        self.assertEqual(marks, [(1, ("=", "P", "S"))])
        self.assertEqual(
            old_wording.merge([(text, marks)]), "Variable '{1:=|P|S}' (LONG) not defined"
        )


class Patterns(unittest.TestCase):
    """Tests of patterns."""

    def test_a_message_that_spans_lines_is_refused(self):
        # The compiler reads one message per line, so a message holding a line break would become two keys.
        # The check comes before the compiler is started, so no compiler is needed here.
        """A message that spans lines is refused."""
        for message in ("first\nsecond", "first\rsecond"):
            with self.assertRaisesRegex(ValueError, "spans lines"):
                old_wording.patterns(["one line", message])

    def test_no_messages_need_no_compiler(self):
        """No messages need no compiler."""
        self.assertEqual(old_wording.patterns([]), [])


NO_KEYWORDS: frozenset[str] = frozenset()


class OneProgram(unittest.TestCase):
    """Tests of one program."""

    def test_a_number_the_pattern_does_not_carry(self):
        """A number the pattern does not carry."""
        for old in (
            "Syntax error in line 4",
            "1st sub argument requires a number",
            "Value 1.5 out of range",
        ):
            self.assertTrue(
                old_wording.one_program(old, "a number is required here", NO_KEYWORDS), old
            )

    def test_a_name_the_pattern_does_not_carry(self):
        """A name the pattern does not carry."""
        self.assertTrue(
            old_wording.one_program("Cannot convert type (FOO)", "a value of `{}`", NO_KEYWORDS)
        )

    def test_a_keyword_is_no_name_of_one_program(self):
        """A keyword is no name of one program."""
        self.assertFalse(
            old_wording.one_program(
                "Cannot convert type (FOO)", "a value of `{}`", frozenset({"FOO"})
            )
        )

    def test_an_ordinal_the_pattern_holds(self):
        """An ordinal the pattern holds."""
        old = "2nd sub argument requires a number"
        self.assertFalse(
            old_wording.one_program(old, "a number is required for the 2nd argument", NO_KEYWORDS)
        )
        self.assertTrue(
            old_wording.one_program(old, "a number is required for the 3rd argument", NO_KEYWORDS)
        )

    def test_placeholders_and_plain_text(self):
        """Placeholders and plain text."""
        old = "Variable '{1}' ({2:U}) not defined"
        self.assertFalse(old_wording.one_program(old, "variable `{}` is `{}`", NO_KEYWORDS))


if __name__ == "__main__":
    unittest.main()

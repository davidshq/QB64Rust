"""Tests of specification.py (tools/specification/README.md).

Run: python -m unittest discover -s tools/specification -p "test_*.py"

The check runs on pages given as text, with a made-up set of requirements and divergence rows and a made-up list of
files, so that each cause of a failure is tried alone. One test runs the check on the repository's own pages.
"""

import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import specification as s

GRAMMAR = """# The grammar

## 7. Expressions

```ebnf
Expression = Operand { BinaryOperator Operand } .
Operand    = number .
BinaryOperator = "+" | "-"
               | "*" .
```
"""

CHAPTER = """# 7. Expressions

## 7.1 Form

### Syntax

<!-- grammar: Expression Operand -->
```ebnf
Expression = Operand { BinaryOperator Operand } .
Operand    = number .
```
<!-- end grammar -->

### Semantics

- `expr.form.1` There is no prefix `+`.
  <!-- src: language/numeric-semantics "Power" -->
  <!-- test: crates/syntax/tests/it/parser.rs -->
- `expr.form.2` (open: Q7) A `/` by 0 gives infinity.
  <!-- src: D-001 -->
  <!-- test: none -->
  <!-- open: Q7 -->

### Not fixed

- `expr.form.3` How deep it nests is
  implementation-defined.
  <!-- src: D-001 -->
  <!-- test: none -->

### Remarks

Nothing here rules.
"""

REQUIREMENTS = {("language/numeric-semantics", "Power")}
ROWS = {"D-001"}
FILES = {"crates/syntax/tests/it/parser.rs", "verification/v1.bas"}


def readme_for(folder: pathlib.Path, chapter: str) -> str:
    """A first page whose lists are up to date for the one chapter given."""
    rules = s.rules_of("07-expressions.md", chapter)
    text = "# Spec\n\n<!-- begin generated: chapters -->\n<!-- end generated -->\n\n"
    text += "<!-- begin generated: open -->\n<!-- end generated -->\n"
    text += "<!-- begin generated: notfixed -->\n<!-- end generated -->\n"
    return s.refresh_readme(text, folder, rules)


class CheckTest(unittest.TestCase):
    """Each cause the requirements name makes the check fail, and the good pages pass."""

    def setUp(self):
        """A folder that holds the chapter, so that the first page's list sees it as written."""
        self.tmp = tempfile.TemporaryDirectory()
        self.folder = pathlib.Path(self.tmp.name)
        (self.folder / "07-expressions.md").write_text(CHAPTER, encoding="utf-8")
        (self.folder / "grammar.md").write_text(GRAMMAR, encoding="utf-8")

    def tearDown(self):
        """Removes the folder."""
        self.tmp.cleanup()

    def run_check(self, chapter: str = CHAPTER, retired: str = "", readme: str | None = None):
        """The problems and rules of the check on one chapter and its first page."""
        if readme is None:
            readme = readme_for(self.folder, chapter)
        pages = {"07-expressions.md": chapter, "README.md": readme}
        return s.check_pages(
            pages, GRAMMAR, retired, self.folder, REQUIREMENTS, ROWS, FILES.__contains__
        )

    def problems(self, chapter: str = CHAPTER, **kw) -> str:
        """The problems as one text, to search."""
        return "\n".join(self.run_check(chapter, **kw)[0])

    def test_good_pages_pass_and_count(self):
        """The chapter above has no problem; one rule has no test and one is open."""
        problems, rules = self.run_check()
        self.assertEqual(problems, [])
        self.assertEqual([r.name for r in rules], ["expr.form.1", "expr.form.2", "expr.form.3"])
        self.assertEqual(rules[1].tests, ["none"])
        self.assertEqual(rules[1].open, "Q7")

    def test_name_used_twice(self):
        """A name given to two rules."""
        bad = CHAPTER.replace("`expr.form.2`", "`expr.form.1`")
        self.assertIn("expr.form.1: the name is used already", self.problems(bad))

    def test_retired_name(self):
        """A name of the list of retired names."""
        self.assertIn("is retired", self.problems(retired="- `expr.form.2` removed\n"))

    def test_name_of_the_wrong_form(self):
        """A name of four parts, a number 0, and the wrong chapter's word."""
        for name in ("expr.form.x.1", "expr.form.0", "Expr.form.1"):
            bad = CHAPTER.replace("`expr.form.1`", f"`{name}`")
            self.assertIn("a name is <chapter>.<section>.<number>", self.problems(bad), name)
        bad = CHAPTER.replace("`expr.form.1`", "`flow.form.1`")
        self.assertIn("starts with expr.", self.problems(bad))

    def test_no_source(self):
        """A rule without a `src:` comment."""
        bad = CHAPTER.replace('  <!-- src: language/numeric-semantics "Power" -->\n', "")
        self.assertIn("expr.form.1: names no source", self.problems(bad))

    def test_a_renamed_requirement(self):
        """A source that names a requirement the spec does not have."""
        bad = CHAPTER.replace('"Power"', '"Order of operands"')
        self.assertIn('no requirement "Order of operands"', self.problems(bad))

    def test_a_source_that_does_not_exist(self):
        """A file and a divergence row that do not exist."""
        bad = CHAPTER.replace("<!-- src: D-001 -->", "<!-- src: D-002; tools/none.py -->")
        found = self.problems(bad)
        self.assertIn("no divergence row D-002", found)
        self.assertIn("no file tools/none.py", found)

    def test_a_source_with_line_numbers(self):
        """A file named with its lines."""
        bad = CHAPTER.replace("<!-- src: D-001 -->", "<!-- src: verification/v1.bas:3 -->")
        self.assertIn("without line numbers", self.problems(bad))

    def test_a_test_that_does_not_exist(self):
        """A test that is no file, with or without `.bas`."""
        bad = CHAPTER.replace("crates/syntax/tests/it/parser.rs", "crates/syntax/tests/it/gone.rs")
        self.assertIn("no test crates/syntax/tests/it/gone.rs", self.problems(bad))
        good = CHAPTER.replace("crates/syntax/tests/it/parser.rs", "verification\\v1")
        self.assertEqual(self.run_check(good)[0], [])

    def test_no_test_named(self):
        """A rule with neither a test nor `none`, and one with both."""
        bad = CHAPTER.replace("  <!-- test: none -->\n", "")
        self.assertIn("expr.form.2: names no test", self.problems(bad))
        bad = CHAPTER.replace("<!-- test: none -->", "<!-- test: none; verification/v1 -->")
        self.assertIn("`none` and a test", self.problems(bad))

    def test_a_rule_under_examples(self):
        """A rule under Remarks."""
        bad = CHAPTER.replace(
            "Nothing here rules.",
            "- `expr.form.3` A rule.\n  <!-- src: D-001 -->\n  <!-- test: none -->",
        )
        self.assertIn("no rule may stand under Remarks", self.problems(bad))

    def test_an_unknown_heading(self):
        """A heading of the FLS's parts."""
        bad = CHAPTER.replace("### Semantics", "### Legality rules")
        self.assertIn("07-expressions.md: unknown heading 'Legality rules'", self.problems(bad))

    def test_headings_out_of_order(self):
        """Remarks before Semantics, and a heading twice."""
        bad = CHAPTER.replace("### Semantics", "### Remarks\n\n### Semantics", 1)
        self.assertIn("heading 'Semantics' out of order", self.problems(bad))

    def test_syntax_differs_from_the_grammar(self):
        """A chapter whose block is not what grammar.md holds names the chapter."""
        bad = CHAPTER.replace("Operand    = number .", "Operand    = name .")
        self.assertIn("07-expressions.md: its grammar or its open marks differ", self.problems(bad))

    def test_syntax_of_a_production_that_is_not_defined(self):
        """A block that names a production grammar.md does not have."""
        bad = CHAPTER.replace(
            "<!-- grammar: Expression Operand -->", "<!-- grammar: Expression CaseItem -->"
        )
        self.assertIn("shows production CaseItem", self.problems(bad))

    def test_open_mark_missing(self):
        """An open rule whose name is not followed by its mark."""
        bad = CHAPTER.replace("`expr.form.2` (open: Q7)", "`expr.form.2`")
        self.assertIn("open marks differ", self.problems(bad))

    def test_first_page_out_of_date(self):
        """A first page whose lists do not match the chapters."""
        readme = readme_for(self.folder, CHAPTER).replace("expr.form.2", "expr.form.9")
        self.assertIn(
            "README.md: its list of chapters, of open rules", self.problems(readme=readme)
        )

    def test_what_is_not_fixed_is_listed_with_its_text(self):
        """The first page holds the text of a rule under Not fixed, on one line and without its comments."""
        self.assertIn(
            "- `expr.form.3`, in [07-expressions.md](07-expressions.md): "
            "How deep it nests is implementation-defined.\n",
            readme_for(self.folder, CHAPTER),
        )

    def test_a_rule_named_that_does_not_exist(self):
        """A text that names a rule no chapter holds, in a chapter and in appendix B."""
        bad = CHAPTER.replace("Nothing here rules.", "See `expr.form.1` and `expr.form.8`.")
        self.assertIn("names rule expr.form.8, which no chapter holds", self.problems(bad))
        (self.folder / s.APPENDIX).write_text("`expr.gone.1`, [x](gone.md)\n", encoding="utf-8")
        pages = {"07-expressions.md": CHAPTER, "README.md": readme_for(self.folder, CHAPTER)}
        pages[s.APPENDIX] = "`expr.gone.1`, [x](gone.md)\n"
        problems, _ = s.check_pages(
            pages, GRAMMAR, "", self.folder, REQUIREMENTS, ROWS, FILES.__contains__
        )
        self.assertEqual(len(problems), 2, problems)

    def test_a_dead_link(self):
        """A link to a file that is not there, in a chapter and on the first page."""
        bad = CHAPTER.replace("Nothing here rules.", "See [the reference](../nowhere.md).")
        self.assertIn("a link leads nowhere: ../nowhere.md", self.problems(bad))
        readme = readme_for(self.folder, CHAPTER) + "\n[x](gone.md)\n"
        self.assertIn("README.md: a link leads nowhere: gone.md", self.problems(readme=readme))


class GrammarTest(unittest.TestCase):
    """Reading the productions, and writing blocks and marks."""

    def test_productions_and_their_lines(self):
        """A production's indented lines belong to it."""
        prods, twice = s.productions(GRAMMAR)
        self.assertEqual(sorted(prods), ["BinaryOperator", "Expression", "Operand"])
        self.assertEqual(prods["BinaryOperator"].splitlines()[1].strip(), '| "*" .')
        self.assertEqual(twice, [])

    def test_a_production_twice(self):
        """The same name defined twice is reported."""
        _, twice = s.productions(
            GRAMMAR.replace("Operand    = number .", "Operand = number .\nOperand = name .")
        )
        self.assertEqual(twice, ["Operand"])

    def test_render_writes_the_block_and_the_marks(self):
        """An empty block is filled, and a mark is added and removed."""
        stale = CHAPTER.replace("```ebnf\nExpression", "```ebnf\nOld").replace(" (open: Q7)", "")
        stale = stale.replace("- `expr.form.1` There", "- `expr.form.1` (open: Q1) There")
        prods, _ = s.productions(GRAMMAR)
        self.assertEqual(s.refresh_chapter(stale, prods), CHAPTER)


class RepositoryTest(unittest.TestCase):
    """The repository's own specification."""

    def test_the_specification_checks(self):
        """`--check` finds no problem in docs/specification."""
        problems, rules = s.check()
        self.assertEqual(problems, [])
        self.assertTrue(rules)


if __name__ == "__main__":
    unittest.main()

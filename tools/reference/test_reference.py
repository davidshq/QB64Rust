"""Tests of reference.py (tools/reference/README.md).

Run: python -m unittest discover -s tools/reference -p "test_*.py"

The pure functions are tested alone. The page check and the overlap check run on pages written for the test under
target/scratch, with the module's folders pointed there; the inventory and the sources are the repository's own.
"""

import os
import pathlib
import shutil
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import reference as r

GOOD_PAGE = """# LEFT$

`LEFT$` gives the first characters of a string.

## Syntax

<!-- begin generated: syntax -->
<!-- end generated -->

## Behavior

A count of 0 gives `""`.
<!-- src: verification\\v20_c_string_edges -->

## Errors

These are compile errors:

- One argument.
  <!-- src: language/builtin-functions "Names and arity" -->

## Availability

<!-- begin generated: availability -->
<!-- end generated -->

## See also

`RIGHT$`.
"""


class Words(unittest.TestCase):
    """Tests of words."""

    def test_page_names(self):
        """Page names."""
        self.assertEqual(r.page_name("LEFT$"), "left-str")
        self.assertEqual(r.page_name("$INCLUDE"), "meta-include")
        self.assertEqual(r.page_name("_MEMCOPY"), "_memcopy")
        self.assertEqual(r.page_name("LINE INPUT"), "line-input")
        self.assertEqual(r.page_name("INPUT$"), "input-str")

    def test_a_compound_is_one_word(self):
        """A compound is one word."""
        self.assertEqual(r.words_in("LINE INPUT a$"), {"LINE INPUT", "A$"})
        self.assertEqual(r.words_in("LINE (1, 2)-(3, 4)"), {"LINE"})

    def test_in_a_spec_only_capitals_count(self):
        """In a spec only capitals count."""
        self.assertEqual(r.code_words("`RUN line` and `PRINT x`"), {"RUN", "PRINT"})

    def test_the_statement_of_a_callsite_program(self):
        """The statement of a callsite program."""
        text = "$CONSOLE:ONLY\n' comment\nDIM n AS LONG\nLINE (n, n)-(n, n)\nEND\n"
        self.assertEqual(r.callsite_statement(text), "LINE (n, n)-(n, n)")

    def test_the_form_of_a_special_format(self):
        """The form of a special format."""
        entry = {
            "name": "Foo",
            "kind": "sub",
            "arg_types": ["LONG", "STRING"],
            "specialformat": "?{To}?",
        }
        self.assertEqual(r.form(entry), "FOO LONGToSTRING")
        entry = {
            "name": "Bar",
            "kind": "function",
            "arg_types": ["LONG"],
            "ret": "STRING",
            "musthave": "$",
        }
        self.assertEqual(r.form(entry), "BAR$(LONG) AS STRING")

    def test_the_syntax_writes_keywords_in_capitals_and_one_form_per_line(self):
        """The syntax writes keywords in capitals and one form per line."""
        entry = {
            "name": "_ScreenMove",
            "kind": "sub",
            "hr_syntax": "_SCREENMOVE x, y or _SCREENMOVE _Middle",
        }
        self.assertEqual(r.syntax_forms(entry), ["_SCREENMOVE x, y", "_SCREENMOVE _MIDDLE"])
        entry = {"name": "Key", "kind": "sub", "hr_syntax": "KEY(number) {On|Off|Stop}"}
        self.assertEqual(r.syntax_forms(entry), ["KEY(number) {ON|OFF|STOP}"])
        # An argument name keeps its spelling, `Array` of graphics PUT included.
        entry = {
            "name": "Put",
            "kind": "sub",
            "hr_syntax": "PUT (column, row), Array([index]), omitColor",
        }
        self.assertEqual(r.syntax_forms(entry), ["PUT (column, row), Array([index]), omitColor"])

    def test_a_hand_written_syntax_keeps_the_words_of_the_table(self):
        """A hand written syntax keeps the words of the table."""
        forms = ["_PUTIMAGE [STEP](dx1, dy1)[, source][_SMOOTH]"]
        self.assertEqual(
            r.syntax_words_left_out("_PUTIMAGE (dx1, dy1)[, source]", forms), ["STEP", "_SMOOTH"]
        )
        self.assertEqual(
            r.syntax_words_left_out("_PUTIMAGE [STEP](x, y)[, s][, _SMOOTH]", forms), []
        )
        # Capitals that are expressions or a string's text are not required.
        self.assertEqual(
            r.syntax_words_left_out("RANDOMIZE [seed]", ["RANDOMIZE [USING] {seednumber|TIMER}"]),
            [],
        )


class Inventory(unittest.TestCase):
    """Tests of inventory."""

    @classmethod
    def setUpClass(cls):
        """Prepare what the tests of this class share."""
        cls.words = r.inventory()

    def test_built_ins_and_keywords(self):
        """Built ins and keywords."""
        self.assertEqual(self.words["LEFT$"].page, "left-str")
        self.assertIn("function", self.words["LEFT$"].kinds)
        self.assertIn("keyword", self.words["IF"].kinds)
        self.assertIn("metacommand", self.words["$INCLUDE"].kinds)

    def test_a_word_covered_on_another_page_takes_its_batch(self):
        """A word covered on another page takes its batch."""
        self.assertEqual(self.words["THEN"].page, "if")
        self.assertEqual(self.words["THEN"].batch, self.words["IF"].batch)

    def test_skipped_words_have_no_page(self):
        """Skipped words have no page."""
        self.assertNotIn("OFF", self.words)

    def test_every_word_has_a_batch_with_a_name(self):
        """Every word has a batch with a name."""
        for w in self.words.values():
            self.assertTrue(w.area, w.word)


class Availability(unittest.TestCase):
    """Tests of availability."""

    def test_texts(self):
        """Texts."""
        self.assertIn("Not checked", r.availability_text("p", {}))
        one = {"p": {"programs": 1, "ok": 1, "unsupported": [], "rejected": []}}
        self.assertIn("The one program", r.availability_text("p", one))
        part = {
            "p": {"programs": 3, "ok": 1, "unsupported": ["not supported yet: x"], "rejected": []}
        }
        self.assertIn("Partly supported: 1 of 3", r.availability_text("p", part))
        rejected = {
            "p": {
                "programs": 2,
                "ok": 0,
                "unsupported": [],
                "rejected": ["`FRE` is not implemented"],
            }
        }
        self.assertTrue(r.availability_text("p", rejected).startswith("Rejected, as in QB64pe"))


class OpenGl(unittest.TestCase):
    """Tests of open gl."""

    def test_a_routine_with_and_without_a_helper(self):
        """A routine with and without a helper."""
        text = """
    GlRoutine {
        name: "_glAccum",
        c_name: "call_glAccum",
        ret: None,
        args: &[Ty::U32, Ty::F32],
    },
    GlRoutine {
        name: "_glFlush",
        c_name: "glFlush",
        ret: None,
        args: &[],
    },
    GlRoutine {
        name: "_glGetString",
        c_name: "call_glGetString",
        ret: Some(Ty::Str),
        args: &[Ty::U32],
    },
"""
        self.assertEqual(
            r.gl_routines(text),
            [
                ("_glAccum", True, None, ["_UNSIGNED LONG", "SINGLE"]),
                ("_glFlush", False, None, []),
                ("_glGetString", True, "STRING", ["_UNSIGNED LONG"]),
            ],
        )

    def test_the_table_reads_the_repository_s_list(self):
        """The table reads the repository s list."""
        block = r.gl_block()
        self.assertIn(
            "| [`_glViewport`](https://learn.microsoft.com/en-us/windows/win32/opengl/glviewport) | Sets the viewport: "
            "the rectangle of the window that drawing maps to. | SUB | LONG, LONG, LONG, LONG | error 270 |",
            block,
        )
        self.assertIn("337 routines", block)
        self.assertIn(
            "(https://learn.microsoft.com/en-us/windows/win32/opengl/glindex-functions)", block
        )

    def test_a_routine_takes_its_family_s_summary(self):
        """A routine takes its family s summary."""
        summaries = {"glColor": "color", "glColorMask": "mask", "glMap1": "map", "glEnd": "end"}
        self.assertEqual(r.gl_summary("glColor3ubv", summaries), "color")
        self.assertEqual(r.gl_summary("glColorMask", summaries), "mask")
        self.assertEqual(r.gl_summary("glMap1d", summaries), "map")
        self.assertEqual(r.gl_summary("glEnd", summaries), "end")
        self.assertIsNone(r.gl_summary("glColorPointer", summaries))
        self.assertIsNone(r.gl_summary("glEndList", summaries))


class Appendices(unittest.TestCase):
    """Tests of appendices."""

    def test_the_error_messages(self):
        """The error messages."""
        texts = dict(r.error_texts())
        self.assertEqual(texts[5], "Illegal function call")
        self.assertEqual(texts[315], "_ASSERT failed (check console for description)")
        self.assertNotIn(0, texts)

    def test_the_deferred_rows(self):
        """The deferred rows."""
        rows = r.deferred_rows()
        self.assertTrue(rows)
        self.assertTrue(all(form and form != "Form" for _, form in rows))

    def test_the_index_lists_every_appendix(self):
        """The index lists every appendix."""
        index = r.index_md(r.inventory())
        for file, title in r.APPENDICES:
            self.assertIn(f"[{title}]({file})", index)


class LookupTables(unittest.TestCase):
    """The appendices of types, key codes and code page 437 (studies\\58 R4) read their sources rightly."""

    def test_the_types_program(self):
        """The types program."""
        rows = {row[0]: row for row in r.type_rows()}
        self.assertEqual(rows["INTEGER"], ["INTEGER", "%", "2", "32767", "-32768"])
        self.assertEqual(rows["_BIT"][2], "-")
        self.assertEqual(len(rows), 17)

    def test_the_c_types(self):
        """The c types."""
        types = dict(r.c_types())
        self.assertEqual(types["LONG"], "int32_t")
        self.assertEqual(types["_OFFSET"], "intptr_t")
        self.assertEqual(types["_FLOAT"], "long double")
        self.assertEqual(set(types), set(r.TY_NAMES.values()))

    def test_the_scan_code_table_is_read_by_position(self):
        """The scan code table is read by position."""
        rows = r.scancode_rows()
        consts = r.keyboard_constants()
        # libqb finds a key that types no character at row 256 plus its code's high byte, and the keypad at 512.
        self.assertEqual(rows[256 + (consts["QBKC_F1"] >> 8)][:2], [59, 0x3B])
        self.assertEqual(rows[256 + (consts["QBKC_F11"] >> 8)][:2], [133, 0x57])
        self.assertEqual(rows[512][:3], [512, 0x52, 0x5200])
        self.assertEqual(rows[ord("a")][2:6], [0x61, 0x61, 0x01, 0x1E00])
        self.assertTrue(all(len(row) == 10 for row in rows))

    def test_the_key_codes(self):
        """The key codes."""
        self.assertIn(("F1", 15104), r.direct_keys())
        self.assertIn(("LeftShift", 100304), r.direct_keys())
        cases, off = r.keypad_keyhit()
        self.assertEqual(cases[100000 + 266], 46)
        self.assertEqual(off[0], 82 << 8)
        self.assertIn((["Escape"], 1), r.dos_scancodes())
        self.assertEqual(r.inkey_text(0x3B00), "0, 59")
        self.assertEqual(r.inkey_text(97), "97")
        self.assertEqual(r.inkey_text(0), "")

    def test_the_inkey_table_agrees_with_the_screen_program(self):
        # tests\corpus\screen\k07_inkey_modifiers measured these with QB64pe.
        """The inkey table agrees with the screen program."""
        keys = r.keys_md()
        self.assertIn("| `A` | 97 | 65 | 1 | 0, 30 |", keys)
        self.assertIn("| F1 | 0, 59 | 0, 84 | 0, 94 | 0, 104 |", keys)
        self.assertIn("| Up | 0, 72 | 0, 72 | 0, 141 | 0, 152 |", keys)

    def test_code_page_437(self):
        """Code page 437."""
        codes = r.cp437_table()
        self.assertEqual(len(codes), 256)
        self.assertEqual((codes[1], codes[65], codes[255]), (0x263A, 0x41, 0xA0))


class Sources(unittest.TestCase):
    """Tests of sources."""

    @classmethod
    def setUpClass(cls):
        """Prepare what the tests of this class share."""
        cls.reqs = r.source_requirements()
        cls.rows = {"D-001", "Q-002"}

    def check(self, item):
        """The problems of one source comment, against the real requirements and the fixture's
        rows."""
        return r.check_src(item, self.reqs, self.rows)

    def test_a_requirement(self):
        """A requirement."""
        self.assertIsNone(self.check('language/builtin-functions "Names and arity"'))
        self.assertIn("no requirement", self.check('language/builtin-functions "No such thing"'))

    def test_a_requirement_of_a_tool_spec(self):
        # A source may be any spec; evidence still lists only the language specs.
        """A requirement of a tool spec."""
        self.assertIsNone(self.check('compiler/format "Lines the rewrites leave alone"'))
        self.assertNotIn("compiler/format", {q.spec for q in r.load_requirements()})

    def test_a_file_with_or_without_bas(self):
        """A file with or without bas."""
        self.assertIsNone(self.check("verification\\v20_c_string_edges"))
        self.assertIsNone(self.check("read: libqb\\internal\\c\\libqb.cpp:490-509"))
        self.assertIn("no file", self.check("verification\\v99_nothing"))

    def test_a_line_range_inside_the_file(self):
        """A cited line range must lie inside the file: one past its end means the code moved."""
        self.assertIsNone(self.check("read: libqb\\internal\\c\\libqb.cpp:1"))
        self.assertIn("which has", self.check("read: libqb\\internal\\c\\libqb.cpp:999990-999999"))
        self.assertIn("which has", self.check("read: libqb\\internal\\c\\libqb.cpp:999999"))
        self.assertIn("bad line range", self.check("read: libqb\\internal\\c\\libqb.cpp:20-10"))
        self.assertIn("bad line range", self.check("read: libqb\\internal\\c\\libqb.cpp:0-5"))

    def test_a_row(self):
        """A row."""
        self.assertIsNone(self.check("D-001"))
        self.assertIn("no divergence row", self.check("D-999"))


class Pages(unittest.TestCase):
    """The page check on pages written for the test."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        scratch = r.REPO / "target" / "scratch"
        scratch.mkdir(parents=True, exist_ok=True)
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="reference-tests-", dir=scratch))
        base = self.tmp.relative_to(r.REPO)
        self.entries = self.tmp / "entries"
        self.entries.mkdir()
        # The page that GOOD_PAGE's "See also" links to.
        (self.entries / "right-str.md").write_text("", encoding="utf-8")
        (self.tmp / "examples").mkdir()
        self.patch = mock.patch.multiple(r, ENTRIES=base / "entries", EXAMPLES=base / "examples")
        self.patch.start()
        self.words = r.inventory()
        self.reqs = r.source_requirements()

    def tearDown(self):
        """Remove what setUp made."""
        self.patch.stop()
        shutil.rmtree(self.tmp)

    def problems(self, text, name="left-str"):
        """Renders the text as the page of LEFT$ (or `name`) and returns its problems."""
        path = self.entries / f"{name}.md"
        text = r.refresh(text, "LEFT$", self.words, {})
        path.write_text(text, encoding="utf-8")
        return r.check_page(path, self.words, {}, self.reqs, {"Q-037"})

    def test_a_good_page(self):
        """A good page."""
        self.assertEqual(self.problems(GOOD_PAGE), [])

    def test_see_also_links_each_word_with_a_page_of_its_own(self):
        """See also links each word with a page of its own."""
        text = r.refresh(
            GOOD_PAGE.replace("`RIGHT$`.", "`RIGHT$`, `LEFT$`, `NOSUCHWORD`."),
            "LEFT$",
            self.words,
            {},
        )
        self.assertIn("[`RIGHT$`](right-str.md), `LEFT$`, `NOSUCHWORD`.", text)
        self.assertEqual(r.refresh(text, "LEFT$", self.words, {}), text)

    def test_a_rule_without_a_source(self):
        """A rule without a source."""
        text = GOOD_PAGE.replace("<!-- src: verification\\v20_c_string_edges -->", "")
        self.assertTrue(any("names no source" in p for p in self.problems(text)))

    def test_a_source_that_does_not_exist(self):
        """A source that does not exist."""
        text = GOOD_PAGE.replace("v20_c_string_edges", "v20_c_nothing")
        self.assertTrue(any("no file" in p for p in self.problems(text)))

    def test_a_missing_heading_and_a_todo(self):
        """A missing heading and a todo."""
        text = GOOD_PAGE.replace("## See also\n\n`RIGHT$`.\n", "TODO\n")
        found = self.problems(text)
        self.assertTrue(any("missing `## See also`" in p for p in found))
        self.assertTrue(any("TODO" in p for p in found))

    def test_headings_out_of_order(self):
        """Headings out of order."""
        text = (
            GOOD_PAGE.replace("## Behavior", "## Tmp")
            .replace("## Errors", "## Behavior")
            .replace("## Tmp", "## Errors")
        )
        self.assertTrue(any("out of order" in p for p in self.problems(text)))

    def test_a_generated_block_edited_by_hand(self):
        """A generated block edited by hand."""
        path = self.entries / "left-str.md"
        path.write_text(
            r.refresh(GOOD_PAGE, "LEFT$", self.words, {}).replace("LEFT$(stringValue$", "LEFT$(s$")
        )
        found = r.check_page(path, self.words, {}, self.reqs, set())
        self.assertTrue(any("out of date" in p for p in found))

    def test_a_link_that_leads_nowhere(self):
        """A link that leads nowhere."""
        text = GOOD_PAGE.replace("`RIGHT$`.", "[RIGHT$](no-such-page.md).")
        self.assertTrue(any("leads nowhere" in p for p in self.problems(text)))

    def test_a_page_no_word_has(self):
        """A page no word has."""
        found = self.problems(GOOD_PAGE, name="no-such-word")
        self.assertTrue(any("no word of the inventory" in p for p in found))

    def chapter_problems(self, text, name="control-flow"):
        """Writes the text as a chapter and returns its problems."""
        path = self.tmp / f"{name}.md"
        path.write_text(text, encoding="utf-8")
        return r.check_chapter(path, self.reqs, set())

    def test_a_good_chapter(self):
        """A good chapter."""
        text = (
            "# Control flow\n\nHow a program chooses and repeats.\n\n## Loops\n\n"
            'A `FOR` loop counts.\n<!-- src: language/control-flow "FOR loops" -->\n'
        )
        self.assertEqual(self.chapter_problems(text), [])

    def test_a_chapter_rule_without_a_source_and_a_chapter_of_no_spec(self):
        """A chapter rule without a source and a chapter of no spec."""
        text = "# Odd\n\nA summary.\n\n## Part\n\nA rule with no source.\n"
        self.assertTrue(any("names no source" in p for p in self.chapter_problems(text)))
        self.assertTrue(
            any(
                "no spec language/no-such-area" in p
                for p in self.chapter_problems(text, "no-such-area")
            )
        )

    def test_a_chapter_of_a_standard_module(self):
        # A standard module's chapter is `<name>-module`, after `library/<name>` (OpenSpec change utf8-strings);
        # a library spec is a source as a language spec is.
        """A chapter of a standard module."""
        text = (
            '# Odd\n\nA summary.\n\n## Part\n\nA rule.\n<!-- src: library/no-such "Counting" -->\n'
        )
        found = self.chapter_problems(text, "no-such-module")
        self.assertTrue(
            any(p.endswith("no-such-module.md: no spec library/no-such") for p in found), found
        )
        self.assertTrue(
            any('no requirement "Counting" in spec library/no-such' in p for p in found), found
        )

    def test_a_chapter_of_a_compiler_spec_it_names(self):
        # The wasm target's chapter is named after `compiler/wasm-target` (OpenSpec change wasm-console).
        """A chapter of a compiler spec it names."""
        text = '# The wasm target\n\nA summary.\n\n## Part\n\nA rule.\n<!-- src: language/control-flow "FOR loops" -->\n'
        self.assertEqual(self.chapter_problems(text, "wasm-target"), [])

    def test_an_example_is_embedded_with_its_output(self):
        """An example is embedded with its output."""
        (self.tmp / "examples" / "left-str_1.bas").write_text(
            '$CONSOLE:ONLY\nPRINT LEFT$("ab", 1)\nEND\n'
        )
        (self.tmp / "examples" / "left-str_1.output").write_bytes(b"a\r\n")
        block = r.example_block("left-str_1")
        self.assertIn('PRINT LEFT$("ab", 1)', block)
        self.assertNotIn("$CONSOLE:ONLY", block)
        self.assertIn("Output:\n\n```text\na\n```", block)

    def test_overlap_finds_copied_prose_and_code(self):
        """Overlap finds copied prose and code."""
        wiki = self.tmp / "wiki"
        wiki.mkdir()
        (wiki / "1_LEFT$.wikitext").write_text(
            "The [[LEFT$]] function returns a part of a string from the start, counted in bytes always.\n"
            "{{CodeStart}}\n{{Cl|PRINT}} 1\n{{Cl|PRINT}} 2\n{{Cl|PRINT}} 3\n{{Cl|PRINT}} 4\n"
            "{{Cl|PRINT}} 5\n{{Cl|PRINT}} 6\n{{CodeEnd}}\n",
            encoding="utf-8",
        )
        self.problems(GOOD_PAGE)
        self.assertEqual(r.overlap(wiki), [])
        copied = GOOD_PAGE.replace(
            "A count of 0",
            "The LEFT$ function returns a part of a string from the start, counted in bytes. A count of 0",
        )
        self.problems(copied)
        (self.tmp / "examples" / "left-str_1.bas").write_text(
            "PRINT 1\nPRINT 2\nPRINT 3\nPRINT 4\nPRINT 5\nPRINT 6\n"
        )
        found = r.overlap(wiki)
        self.assertTrue(any("shares 10 words" in p for p in found), found)
        self.assertTrue(any("shares 6 lines" in p for p in found), found)


GOOD_RECIPE = (
    "# Say hello\n\nThe program prints a greeting.\n\n"
    "<!-- begin generated: recipe:say-hello -->\n<!-- end generated -->\n\n"
    "## How it works\n\n`PRINT` writes a line.\n\n"
    "## Tips\n\nA tip with a source.\n<!-- src: verification\\v20_c_string_edges -->\n"
)


class Guide(unittest.TestCase):
    """The guide's check (OpenSpec change guide-cookbook), on a guide written for the test."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        scratch = r.REPO / "target" / "scratch"
        scratch.mkdir(parents=True, exist_ok=True)
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="guide-tests-", dir=scratch))
        base = self.tmp.relative_to(r.REPO)
        self.cookbook = self.tmp / "guide" / "cookbook"
        self.cookbook.mkdir(parents=True)
        self.recipes = self.tmp / "recipes"
        self.recipes.mkdir()
        (self.recipes / "say-hello.bas").write_text('$CONSOLE:ONLY\nPRINT "hello"\nEND\n')
        (self.recipes / "say-hello.output").write_bytes(b"hello\r\n")
        (self.tmp / "guide" / "README.md").write_text(
            "# Guide\n\n- [Say hello](cookbook/say-hello.md)\n"
        )
        self.patch = mock.patch.multiple(
            r,
            GUIDE=base / "guide",
            RECIPES=base / "recipes",
            TUTORIAL=base / "tutorial",
            TOPICS=base / "topics",
        )
        self.patch.start()
        self.reqs = r.source_requirements()

    def tearDown(self):
        """Remove what setUp made."""
        self.patch.stop()
        shutil.rmtree(self.tmp)

    def problems(self, text, render=True):
        """Writes the text as a cookbook page, rendered first unless `render` is False, and returns
        the guide's problems."""
        path = self.cookbook / "say-hello.md"
        path.write_text(r.refresh_guide_page(text) if render else text, encoding="utf-8")
        return r.check_guide(self.reqs, set())

    def test_a_good_recipe_shows_its_program_and_output(self):
        """A good recipe shows its program and output."""
        self.assertEqual(self.problems(GOOD_RECIPE), [])
        text = (self.cookbook / "say-hello.md").read_text(encoding="utf-8")
        self.assertIn('PRINT "hello"', text)
        self.assertNotIn("$CONSOLE:ONLY", text)
        self.assertIn("Output:\n\n```text\nhello\n```", text)

    def test_a_window_recipe_names_its_keys_instead_of_an_empty_output(self):
        """A window recipe names its keys instead of an empty output."""
        (self.recipes / "say-hello.output").write_bytes(b"")
        (self.recipes / "say-hello.screen").write_text("screen-state 1\n")
        (self.recipes / "say-hello.keys").write_text("# two keys\nkey right\nkey esc\n")
        self.problems(GOOD_RECIPE)
        text = (self.cookbook / "say-hello.md").read_text(encoding="utf-8")
        self.assertNotIn("Output:", text)
        self.assertIn(
            "compares the screen it leaves with QB64pe's, after it presses `right`, `esc`.", text
        )

    def test_a_program_edited_after_render(self):
        """A program edited after render."""
        self.problems(GOOD_RECIPE)
        (self.recipes / "say-hello.bas").write_text('$CONSOLE:ONLY\nPRINT "bye"\nEND\n')
        found = r.check_guide(self.reqs, set())
        self.assertTrue(any("out of date" in p for p in found), found)

    def test_a_recipe_with_no_program(self):
        """A recipe with no program."""
        found = self.problems(GOOD_RECIPE.replace("recipe:say-hello", "recipe:no-such-recipe"))
        self.assertTrue(any("recipe no-such-recipe has no program" in p for p in found), found)
        self.assertTrue(any("no page of the guide shows it" in p for p in found), found)

    def test_a_tip_without_a_source_and_a_todo(self):
        """A tip without a source and a todo."""
        found = self.problems(
            GOOD_RECIPE.replace("<!-- src: verification\\v20_c_string_edges -->", "TODO")
        )
        self.assertTrue(any("under Tips names no source" in p for p in found), found)
        self.assertTrue(any("TODO" in p for p in found), found)

    def test_how_it_works_needs_no_source(self):
        """How it works needs no source."""
        found = self.problems(
            GOOD_RECIPE.replace(
                "## Tips\n\nA tip with a source.\n<!-- src: verification\\v20_c_string_edges -->\n",
                "",
            )
        )
        self.assertEqual(found, [])

    def test_a_tip_whose_source_does_not_exist(self):
        """A tip whose source does not exist."""
        found = self.problems(GOOD_RECIPE.replace("v20_c_string_edges", "v20_c_nothing"))
        self.assertTrue(any("no file" in p for p in found), found)

    def test_a_link_that_leads_nowhere(self):
        """A link that leads nowhere."""
        found = self.problems(
            GOOD_RECIPE.replace("`PRINT` writes", "[`PRINT`](no-such-page.md) writes")
        )
        self.assertTrue(any("leads nowhere" in p for p in found), found)

    def test_a_recipe_missing_from_the_index(self):
        """A recipe missing from the index."""
        (self.tmp / "guide" / "README.md").write_text("# Guide\n\nNo recipes yet.\n")
        found = self.problems(GOOD_RECIPE)
        self.assertTrue(any("not listed in" in p for p in found), found)

    def test_overlap_finds_a_copied_recipe(self):
        """Overlap finds a copied recipe."""
        wiki = self.tmp / "wiki"
        wiki.mkdir()
        (wiki / "1_PRINT.wikitext").write_text(
            "{{CodeStart}}\n{{Cl|PRINT}} 1\n{{Cl|PRINT}} 2\n{{Cl|PRINT}} 3\n{{Cl|PRINT}} 4\n"
            "{{Cl|PRINT}} 5\n{{Cl|PRINT}} 6\n{{CodeEnd}}\n",
            encoding="utf-8",
        )
        self.problems(GOOD_RECIPE)
        self.assertFalse(any("say-hello" in p for p in r.overlap(wiki)))
        (self.recipes / "say-hello.bas").write_text(
            "PRINT 1\nPRINT 2\nPRINT 3\nPRINT 4\nPRINT 5\nPRINT 6\n"
        )
        found = r.overlap(wiki)
        self.assertTrue(any("say-hello.bas: shares 6 lines" in p for p in found), found)


def chapter(title, prog, quoted, new_words, last):
    """The text of a tutorial chapter with the given title, program, quoted line, new words and last
    paragraph."""
    return (
        f"# {title}\n\nThe reader makes something.\n\n## A step\n\nAdd this line:\n\n```qb64\n{quoted}\n```\n\n"
        f"## The whole program\n\n<!-- begin generated: tutorial:{prog} -->\n<!-- end generated -->\n\n"
        f"## Try it yourself\n\n- Change the text.\n\n## New words\n\n{new_words}\n\n{last}\n"
    )


class Tutorial(unittest.TestCase):
    """The tutorial's check (OpenSpec change guide-tutorial), on two chapters written for the test."""

    def setUp(self):
        """Prepare what each test of this class uses."""
        scratch = r.REPO / "target" / "scratch"
        scratch.mkdir(parents=True, exist_ok=True)
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="tutorial-tests-", dir=scratch))
        base = self.tmp.relative_to(r.REPO)
        self.pages = self.tmp / "guide" / "tutorial"
        self.pages.mkdir(parents=True)
        self.progs = self.tmp / "tutorial"
        self.progs.mkdir()
        (self.tmp / "recipes").mkdir()
        (self.progs / "c01-hello.bas").write_text('$CONSOLE:ONLY\nPRINT "hello"\nEND\n')
        (self.progs / "c01-hello.output").write_bytes(b"hello\r\n")
        (self.progs / "c02-count.bas").write_text(
            "$CONSOLE:ONLY\nDIM n AS INTEGER\nFOR n = 1 TO 3\n    PRINT n\nNEXT\nEND\n"
        )
        (self.progs / "c02-count.output").write_bytes(b" 1\r\n 2\r\n 3\r\n")
        self.index("01-first.md", "02-count.md")
        self.patch = mock.patch.multiple(
            r,
            GUIDE=base / "guide",
            RECIPES=base / "recipes",
            TUTORIAL=base / "tutorial",
            TOPICS=base / "topics",
        )
        self.patch.start()
        self.reqs = r.source_requirements()
        self.one = chapter(
            "First",
            "c01-hello",
            'PRINT "hello"',
            "[`PRINT`](01-first.md), [`END`](01-first.md)",
            "[Next](02-count.md)",
        )
        self.two = chapter(
            "Count",
            "c02-count",
            "FOR n = 1 TO 3\nNEXT",
            "[`DIM … AS INTEGER`](01-first.md), [`FOR … TO`](01-first.md), [`NEXT`](01-first.md)",
            "[Back](01-first.md)",
        )

    def tearDown(self):
        """Remove what setUp made."""
        self.patch.stop()
        shutil.rmtree(self.tmp)

    def index(self, *pages):
        """Writes the guide's index, linking the given tutorial pages."""
        links = "".join(f"- [{p}](tutorial/{p})\n" for p in pages)
        (self.tmp / "guide" / "README.md").write_text(f"# Guide\n\n{links}")

    def problems(self, one=None, two=None):
        """Writes the two tutorial chapters, rendered, and returns the guide's problems."""
        for name, text in (("01-first.md", one or self.one), ("02-count.md", two or self.two)):
            (self.pages / name).write_text(r.refresh_guide_page(text), encoding="utf-8")
        return r.check_guide(self.reqs, set())

    def test_good_chapters_show_their_programs(self):
        """Good chapters show their programs."""
        self.assertEqual(self.problems(), [])
        text = (self.pages / "02-count.md").read_text(encoding="utf-8")
        self.assertIn("FOR n = 1 TO 3", text)
        self.assertNotIn("$CONSOLE:ONLY", text)

    def test_a_text_window_shows_its_rows(self):
        """A text window shows its rows."""
        (self.progs / "c01-hello.output").write_bytes(b"")
        (self.progs / "c01-hello.screen").write_text(
            "screen-state 1\npages 2 display 0 write 0 read 0\n"
            "page 0 mode 0 text 80x25 bits 16 font 16 cursor 1,1 on color 7 background 0\n"
            't "hello \\x22x\\x22   "\na 07*80\nt "   "\na 07*80\n= 3\nt "Press any key"\na 07*80\n'
            'page 1 mode 0 text 80x25 bits 16 font 16 cursor 1,1 on color 7 background 0\nt "other"\nend\n'
        )
        self.assertEqual(self.problems(), [])
        text = (self.pages / "01-first.md").read_text(encoding="utf-8")
        self.assertIn('the window shows:\n\n```text\nhello "x"\n\nPress any key\n```', text)

    def test_a_quoted_line_no_program_holds(self):
        """A quoted line no program holds."""
        found = self.problems(
            one=self.one.replace('```qb64\nPRINT "hello"', '```qb64\nPRINT "bye"')
        )
        self.assertTrue(any("quoted code" in p and "bye" in p for p in found), found)

    def test_quoted_lines_out_of_order(self):
        """Quoted lines out of order."""
        found = self.problems(two=self.two.replace("FOR n = 1 TO 3\nNEXT", "NEXT\nFOR n = 1 TO 3"))
        self.assertTrue(any("quoted code" in p for p in found), found)

    def test_a_word_used_too_early(self):
        """A word used too early."""
        (self.progs / "c01-hello.bas").write_text(
            '$CONSOLE:ONLY\nFOR k = 1 TO 1: PRINT "hello": NEXT\nEND\n'
        )
        found = self.problems()
        self.assertTrue(any("c01-hello.bas: uses FOR" in p for p in found), found)
        self.assertFalse(any("c02-count.bas: uses" in p for p in found), found)

    def test_a_new_word_without_a_link_does_not_count(self):
        """A new word without a link does not count."""
        found = self.problems(two=self.two.replace("[`NEXT`](01-first.md)", "`NEXT`"))
        self.assertTrue(any("c02-count.bas: uses NEXT" in p for p in found), found)

    def test_an_empty_quoted_block_on_a_page_with_no_program(self):
        """An empty quoted block on a page with no program."""
        one = self.one.replace('```qb64\nPRINT "hello"\n```', "```qb64\n```").replace(
            "<!-- begin generated: tutorial:c01-hello -->\n<!-- end generated -->\n", ""
        )
        found = self.problems(one=one)
        self.assertFalse(any("quoted code" in p for p in found), found)

    def test_words_in_strings_and_comments_do_not_count(self):
        """Words in strings and comments do not count."""
        (self.progs / "c01-hello.bas").write_text('$CONSOLE:ONLY\nPRINT "hello" \' FOR NEXT\nEND\n')
        self.assertEqual(
            self.problems(
                one=self.one.replace('PRINT "hello"\n```', 'PRINT "hello" \' FOR NEXT\n```')
            ),
            [],
        )

    def test_a_chapter_out_of_the_chain(self):
        """A chapter out of the chain."""
        found = self.problems(one=self.one.replace("[Next](02-count.md)", "The end."))
        self.assertTrue(
            any("01-first.md: its last line does not link to 02-count.md" in p for p in found),
            found,
        )

    def test_chapters_missing_from_the_index_or_out_of_order(self):
        """Chapters missing from the index or out of order."""
        self.index("02-count.md")
        found = self.problems()
        self.assertTrue(any("01-first.md: not listed in" in p for p in found), found)
        self.index("02-count.md", "01-first.md")
        found = self.problems()
        self.assertTrue(any("out of order" in p for p in found), found)

    def test_a_program_no_chapter_shows(self):
        """A program no chapter shows."""
        (self.progs / "c05-old.bas").write_text("PRINT 1\n")
        found = self.problems()
        self.assertTrue(
            any("c05-old.bas: no chapter of the tutorial shows it" in p for p in found), found
        )

    def test_a_program_edited_after_render(self):
        """A program edited after render."""
        self.problems()
        (self.progs / "c01-hello.bas").write_text('$CONSOLE:ONLY\nPRINT "bye"\nEND\n')
        found = r.check_guide(self.reqs, set())
        self.assertTrue(any("out of date" in p for p in found), found)

    def test_a_block_with_no_program_and_a_missing_heading(self):
        """A block with no program and a missing heading."""
        found = self.problems(
            one=self.one.replace("tutorial:c01-hello", "tutorial:c01-none").replace(
                "## Try it yourself", "## Try"
            )
        )
        self.assertTrue(any("tutorial program c01-none has no program" in p for p in found), found)
        self.assertTrue(any("has no heading 'Try it yourself'" in p for p in found), found)


class Topics(unittest.TestCase):
    """The topic guides' check (OpenSpec change guide-topics), on one guide written for the test."""

    def setUp(self):
        """Prepare a topic guide with a program split into a module, and a transcript."""
        scratch = r.REPO / "target" / "scratch"
        scratch.mkdir(parents=True, exist_ok=True)
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="topics-tests-", dir=scratch))
        base = self.tmp.relative_to(r.REPO)
        self.pages = self.tmp / "guide" / "topics"
        self.pages.mkdir(parents=True)
        self.progs = self.tmp / "topics"
        self.progs.mkdir()
        (self.tmp / "recipes").mkdir()
        (self.progs / "walk.bas").write_text(
            "$CONSOLE:ONLY\nIMPORT maze\nPRINT maze.CanWalk(1)\nEND\n"
        )
        (self.progs / "walk.output").write_bytes(b"-1\r\n")
        files = self.progs / "walk.files"
        files.mkdir()
        (files / "maze.bas").write_text(
            "MODULE maze\nEXPORT CanWalk\nFUNCTION CanWalk (x AS LONG)\n    CanWalk = x > 0\nEND FUNCTION\n"
        )
        (files / "qb64rust.toml").write_text('[project]\nedition = "next"\n')
        (self.progs / "walk-test.cmd").write_text("# builds\nqb64rust test walk.bas\n")
        (self.progs / "walk-test.transcript").write_text("1 test passed\n")
        (self.tmp / "guide" / "README.md").write_text("# Guide\n\n- [Walking](topics/walking.md)\n")
        self.patch = mock.patch.multiple(
            r,
            GUIDE=base / "guide",
            RECIPES=base / "recipes",
            TUTORIAL=base / "tutorial",
            TOPICS=base / "topics",
        )
        self.patch.start()
        self.reqs = r.source_requirements()
        chapter = os.path.relpath(r.REPO / r.CHAPTERS / "modules.md", self.pages).replace("\\", "/")
        self.good = (
            "# Walking\n\nThe reader builds a maze that a player walks.\n\n"
            "## A module\n\nThe function that says where the player may walk:\n\n"
            "```qb64\nFUNCTION CanWalk (x AS LONG)\nEND FUNCTION\n```\n\n"
            "<!-- begin generated: topic:walk -->\n<!-- end generated -->\n\n"
            "**Tip.** Keep the maze's rules in one module.\n"
            "<!-- src: verification\\v20_c_string_edges -->\n\n"
            "## A test\n\n<!-- begin generated: transcript:walk-test -->\n<!-- end generated -->\n\n"
            f"## In the reference\n\n- [Modules]({chapter})\n"
        )

    def tearDown(self):
        """Remove what setUp made."""
        self.patch.stop()
        shutil.rmtree(self.tmp)

    def problems(self, text=None, render=True):
        """Writes the topic guide, rendered first unless `render` is False, and returns the guide's problems."""
        text = self.good if text is None else text
        path = self.pages / "walking.md"
        path.write_text(r.refresh_guide_page(text) if render else text, encoding="utf-8")
        return r.check_guide(self.reqs, set())

    def page(self):
        """The topic guide's text as written."""
        return (self.pages / "walking.md").read_text(encoding="utf-8")

    def test_a_good_topic_guide_shows_its_program_modules_and_transcript(self):
        """A good topic guide shows its program, its module, its project file and its transcript."""
        self.assertEqual(self.problems(), [])
        text = self.page()
        self.assertIn("PRINT maze.CanWalk(1)", text)
        self.assertNotIn("$CONSOLE:ONLY", text)
        self.assertIn("The file `maze.bas`:", text)
        self.assertIn(
            'The file `qb64rust.toml`:\n\n```toml\n[project]\nedition = "next"\n```', text
        )
        self.assertIn("Output:\n\n```text\n-1\n```", text)
        # The `.cmd` file's `# builds` line steers the transcripts' test and is not shown.
        self.assertIn("```text\n> qb64rust test walk.bas\n1 test passed\n```", text)
        self.assertNotIn("# builds", text)

    def test_a_window_program_is_compared_with_its_reviewed_recording(self):
        """A topic guide's window program names its reviewed recording, not QB64pe's."""
        (self.progs / "walk.output").write_bytes(b"")
        (self.progs / "walk.screen").write_text("screen-state 1\n")
        (self.progs / "walk.keys").write_text("key esc\n")
        self.problems()
        self.assertIn(
            "compares the screen it leaves with its reviewed recording, after it presses `esc`.",
            self.page(),
        )

    def test_a_script_with_mouse_steps_is_named_not_listed(self):
        """A window program whose keys file holds mouse steps names the file instead of listing presses."""
        (self.progs / "walk.output").write_bytes(b"")
        (self.progs / "walk.screen").write_text("screen-state 1\n")
        (self.progs / "walk.keys").write_text("mouse 30 40\npress 1\nrelease 1\nread\ntext q\n")
        self.problems()
        self.assertIn("after the steps of its script, `walk.keys`.", self.page())

    def test_a_quoted_sub_the_program_no_longer_holds(self):
        """A quoted SUB of a module that has since changed a line."""
        found = self.problems(
            self.good.replace("CanWalk (x AS LONG)\nEND", "CanWalk (y AS LONG)\nEND")
        )
        self.assertTrue(
            any("walking.md: quoted code" in p and "CanWalk (y AS LONG)" in p for p in found), found
        )

    def test_a_tip_without_a_source(self):
        """A paragraph that begins with **Tip.** and names no source."""
        found = self.problems(
            self.good.replace("<!-- src: verification\\v20_c_string_edges -->\n", "")
        )
        self.assertTrue(
            any(
                "walking.md" in p and "names no source" in p and "**Tip.** Keep" in p for p in found
            ),
            found,
        )

    def test_a_topic_guide_without_its_last_heading(self):
        """A topic guide without the heading "In the reference", or one with no link to a chapter."""
        found = self.problems(self.good.replace("## In the reference", "## Read more"))
        self.assertTrue(
            any("walking.md: has no last heading 'In the reference'" in p for p in found), found
        )
        found = self.problems(
            self.good.split("## In the reference")[0] + "## In the reference\n\nNone.\n"
        )
        self.assertTrue(any("links to no chapter" in p for p in found), found)

    def test_a_topic_guide_not_listed(self):
        """A topic guide the index does not link to."""
        (self.tmp / "guide" / "README.md").write_text("# Guide\n\nNo topics yet.\n")
        found = self.problems()
        self.assertTrue(any("walking.md: not listed in" in p for p in found), found)

    def test_a_topic_program_no_page_shows(self):
        """A program of the topics folder that no page embeds."""
        (self.progs / "old.bas").write_text("PRINT 1\n")
        found = self.problems()
        self.assertTrue(any("old.bas: no topic guide shows it" in p for p in found), found)

    def test_a_stale_topic_block(self):
        """A topic program edited after render, and a block that names no program."""
        self.problems()
        (self.progs / "walk.files" / "maze.bas").write_text("MODULE maze\n")
        found = r.check_guide(self.reqs, set())
        self.assertTrue(any("out of date" in p for p in found), found)
        found = self.problems(self.good.replace("topic:walk", "topic:none"))
        self.assertTrue(any("topic program none has no program" in p for p in found), found)

    def test_a_stale_transcript_block(self):
        """A transcript recorded again after render."""
        self.problems()
        (self.progs / "walk-test.transcript").write_text("2 tests passed\n")
        found = r.check_guide(self.reqs, set())
        self.assertTrue(any("out of date" in p for p in found), found)

    def test_a_transcript_with_no_cmd(self):
        """A transcript whose commands are missing, and a block that names no transcript."""
        (self.progs / "walk-test.cmd").unlink()
        found = self.problems()
        self.assertTrue(
            any("walk-test.transcript: has no walk-test.cmd" in p for p in found), found
        )
        self.assertTrue(
            any("transcript walk-test has no file walk-test.cmd" in p for p in found), found
        )

    def test_a_transcript_no_page_shows(self):
        """A transcript that no page embeds."""
        found = self.problems(
            self.good.replace(
                "<!-- begin generated: transcript:walk-test -->\n<!-- end generated -->\n", ""
            )
        )
        self.assertTrue(
            any("walk-test.transcript: no topic guide shows it" in p for p in found), found
        )


class HelpTable(unittest.TestCase):
    """The language server's table of first sentences, made from the repository's own pages."""

    def test_the_first_sentence(self):
        """The first sentence."""
        page = "# X\n\n<!-- a note -->\n\n`A.B` is [one](a.md) thing. Two\nthings.\n\n## Syntax\n"
        self.assertEqual(r.first_sentence(page), "`A.B` is one thing.")
        self.assertEqual(r.first_sentence("# X\n\nNo stop at all\n"), "No stop at all")

    def test_a_sentence_names_a_word_at_the_start_of_a_code_span(self):
        """A sentence names a word at the start of a code span."""
        self.assertTrue(r.names_word("`_MIN` gives the lesser and `_MAX` the greater.", "_MAX"))
        self.assertTrue(r.names_word("`SELECT CASE` runs one block.", "SELECT"))
        self.assertFalse(r.names_word("`FOR` repeats: `FOR i = 1 TO 10`.", "TO"))
        self.assertFalse(r.names_word("`_MAXIMUM` is another word.", "_MAX"))
        self.assertFalse(r.names_word("`LEFT$(a$, 2)` gives", "LEFT"))

    def test_the_table_of_the_language_server(self):
        """The table of the language server."""
        text = r.help_table_rs(r.inventory())
        self.assertIn(
            '("_clamp", "`_CLAMP(value, low, high)` holds a value between two bounds', text
        )
        self.assertRegex(text, r'\("CASE", \d+, true, QuickBasic\)')
        self.assertRegex(text, r'\("TO", \d+, false, QuickBasic\)')
        self.assertRegex(text, r'\("_CLAMP", \d+, true, Qb64pe\)')
        self.assertRegex(text, r'\("TRY", \d+, true, Qb64rust\)')

    def test_an_origin_of_no_word_is_refused(self):
        """An origin of no word is refused."""
        words = dict(r.inventory())
        del words["TRY"]
        with self.assertRaisesRegex(SystemExit, "TRY"):
            r.origins_of(words)


if __name__ == "__main__":
    unittest.main()

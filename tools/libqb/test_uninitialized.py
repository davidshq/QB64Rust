"""Tests of uninitialized.py on a small libqb of their own (OpenSpec change libqb-static-locals, design D4).

They need the reference clone's toolchain (../QB64pe beside this repository), whose compiler is clang, as the
tests of same.py do. Without it, and off Windows, the tests that compile are skipped.
"""

import os
import tempfile
import unittest
from pathlib import Path

import same
import uninitialized

CLONE_TOOLCHAIN = same.REPO.parent / "QB64pe" / "internal" / "c" / "c_compiler"
HAVE_TOOLCHAIN = os.name == "nt" and (CLONE_TOOLCHAIN / "bin" / "clang++.exe").is_file()

# A libqb with libqb.cpp, one file of libqb/src that only the features build, and one other source that is not
# libqb's own, laid out as the real one is. The -w and -Wall of the build must not decide what the check sees.
MAKEFILE = """\
SHELL := cmd
CXXFLAGS := -Iinternal/c -w -Wall
ifeq ($(DEP_GL),y)
FEATURE_OBJS := internal/c/libqb/src/feature.o
endif
QBLIB := internal/c/libqb_make_0.o
EXE_LIBS := internal/c/libqb/src/plain.o $(FEATURE_OBJS) internal/c/parts/other.o
QB_QBX_OBJ := $(patsubst %.cpp,%.o,$(QB_QBX_SRC))
internal/c/libqb_make_%.o: internal/c/libqb.cpp
\t$(CXX) $(CXXFLAGS) $< -c -o $@
%.o: %.cpp
\t$(CXX) $(CXXFLAGS) $< -c -o $@
"""

CLEAN = "int f(int a) { int n; if (a) n = 1; else n = 2; return n; }\n"
UNSET = "int g(int a) {\n    int n;\n    if (a)\n        n = 1;\n    return n;\n}\n"

FILES = {
    "Makefile": MAKEFILE,
    "internal/c/libqb.cpp": CLEAN,
    "internal/c/libqb/src/plain.cpp": CLEAN,
    "internal/c/libqb/src/feature.cpp": CLEAN,
    "internal/c/parts/other.cpp": UNSET,
}


class CheckCommand(unittest.TestCase):
    """How a unit's build command becomes the check's."""

    def test_warning_flags_are_replaced_and_the_rest_kept(self):
        """-w and the build's -W flags go; the defines, includes and source stay; the three warnings are errors."""
        cmd = uninitialized.check_command(
            ["clang++", "-DX=1", "-Iinc", "-w", "-Wall", "-Wno-conversion-null", "-O2", "a.cpp"]
        )
        self.assertEqual(cmd[:5], ["clang++", "-DX=1", "-Iinc", "-O2", "a.cpp"])
        self.assertIn("-fsyntax-only", cmd)
        self.assertLess(
            cmd.index("-Wno-everything"), cmd.index("-Werror=conditional-uninitialized")
        )
        self.assertNotIn("-w", cmd)


class WarningsOf(unittest.TestCase):
    """Reading clang's output."""

    def test_an_error_form_is_read_with_its_file_and_line(self):
        """clang's `[-Werror,-W…]` form gives the file relative to libqb, the line and the message."""
        tree = Path(tempfile.gettempdir()) / "libqb"
        text = (
            f"{tree / 'internal' / 'c' / 'libqb.cpp'}:351:31: error: variable 'x' may be uninitialized when used "
            "here [-Werror,-Wconditional-uninitialized]\n  351 |   *p = x;\n"
        )
        expected = (
            "internal/c/libqb.cpp:351: variable 'x' may be uninitialized when used here "
            "[-Wconditional-uninitialized]"
        )
        self.assertEqual(uninitialized.warnings_of(text, tree), [expected])

    def test_other_diagnostics_are_not_warnings_of_the_check(self):
        """A note, or an error of another kind, is not counted."""
        text = "a.cpp:3:1: note: initialize the variable 'n' to silence this warning\na.cpp:4:2: error: expected ';'\n"
        self.assertEqual(uninitialized.warnings_of(text, Path(".")), [])


@unittest.skipUnless(HAVE_TOOLCHAIN, "needs the reference clone's toolchain, on Windows")
class Check(unittest.TestCase):
    """uninitialized.check on the small libqb."""

    def setUp(self):
        """Writes the small libqb."""
        self.tmp = tempfile.TemporaryDirectory()
        self.tree = Path(self.tmp.name) / "libqb"
        for name, text in FILES.items():
            p = self.tree / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text)
        self.make = same.make_args(CLONE_TOOLCHAIN)

    def tearDown(self):
        """Removes the small libqb."""
        self.tmp.cleanup()

    def check(self) -> list[str]:
        """The check's warnings on the small libqb."""
        return uninitialized.check(self.tree, self.make, Path(self.tmp.name) / "work")

    def test_clean_sources_pass_and_other_sources_are_not_read(self):
        """No warning: libqb's own files are clean, and parts/other.cpp, which has one, is not libqb's own."""
        self.assertEqual(self.check(), [])

    def test_a_read_before_set_is_found_with_its_file_and_line(self):
        """A local read on a path that does not set it fails, despite the build's -w. clang names the line of the
        `if` that leaves it unset."""
        (self.tree / "internal/c/libqb/src/plain.cpp").write_text(UNSET)
        found = self.check()
        self.assertEqual(len(found), 1)
        self.assertTrue(
            found[0].startswith("internal/c/libqb/src/plain.cpp:3: variable 'n'"), found[0]
        )
        self.assertTrue(found[0].endswith("[-Wsometimes-uninitialized]"), found[0])

    def test_a_file_built_only_with_a_feature_is_checked(self):
        """feature.cpp, built only with DEP_GL, is read with every feature on."""
        (self.tree / "internal/c/libqb/src/feature.cpp").write_text(UNSET)
        self.assertEqual(len(self.check()), 1)

    def test_a_unit_that_does_not_compile_is_an_error(self):
        """A syntax error is not a warning of the check: it raises Failed."""
        (self.tree / "internal/c/libqb.cpp").write_text("int f( {\n")
        with self.assertRaises(same.Failed):
            self.check()


if __name__ == "__main__":
    unittest.main()

"""Tests of same.py on a small libqb of their own, in a git repository each test makes (design D5 of own-libqb).

They need a C++ toolchain: on Windows the reference clone's (../QB64pe beside this repository), elsewhere make and
g++ on PATH. Without one they are skipped, but for the test of a missing toolchain.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import same

CLONE_TOOLCHAIN = same.REPO.parent / "QB64pe" / "internal" / "c" / "c_compiler"
HAVE_TOOLCHAIN = (
    (CLONE_TOOLCHAIN / "bin" / "mingw32-make.exe").is_file()
    if os.name == "nt"
    else bool(shutil.which("make") and shutil.which("g++"))
)

MAKEFILE = """\
ifeq ($(OS),win)
SHELL := cmd
endif
CXXFLAGS := -Iinternal/c
ifeq ($(DEP_GL),y)
CXXFLAGS += -DDEPENDENCY_GL
endif
QBLIB := internal/c/libqb_make_0.o
EXE_LIBS := $(patsubst %.cpp,%.o,$(wildcard internal/c/src/*.cpp))
QB_QBX_OBJ := $(patsubst %.cpp,%.o,$(QB_QBX_SRC))
internal/c/libqb_make_%.o: internal/c/libqb.cpp
\t$(CXX) $(CXXFLAGS) $< -c -o $@
%.o: %.cpp
\t$(CXX) $(CXXFLAGS) $< -c -o $@
"""

FILES = {
    "libqb/Makefile": MAKEFILE,
    "libqb/internal/c/common.h": (
        "// common\nvoid log_at(const char *f, int l, const char *m);\n"
        "#define LOG(m) log_at(__FILE__, __LINE__, m)\n"
    ),
    "libqb/internal/c/qbx.cpp": '#include "../temp/global.txt"\n#include "common.h"\nint main() { return g; }\n',
    "libqb/internal/c/libqb.cpp": (
        '#include "common.h"\n'
        "static const int table[] = {1, 2, 3};\n"
        "int f() { return table[1]; }\n"
        'int h() { LOG("h"); return 0; }\n'
        "int k() { return 5; }\n"
        "#ifdef __linux__\nint lin() { return 1; }\n#endif\n"
    ),
    "libqb/internal/c/src/a.cpp": '#include "common.h"\nint a() { return 2; }\n',
}


def git(repo: Path, *args: str) -> None:
    """Runs git in the test's repository."""
    subprocess.run(
        ["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-C", str(repo), *args],
        check=True,
        capture_output=True,
    )


@unittest.skipUnless(HAVE_TOOLCHAIN, "needs a C++ toolchain (the reference clone's on Windows)")
class Same(unittest.TestCase):
    """same.py's answer for each kind of change."""

    def setUp(self):
        """A repository with the small libqb committed, and the program's files for qbx.cpp."""
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = Path(self.tmp.name) / "repo"
        for name, text in FILES.items():
            self.write(name, text)
        git(self.repo, "init", "-q")
        git(self.repo, "add", "-A")
        git(self.repo, "commit", "-q", "-m", "base")
        self.temp = Path(self.tmp.name) / "temp"
        self.temp.mkdir()
        (self.temp / "global.txt").write_text("int g = 0;\n")

    def tearDown(self):
        """Removes the repository."""
        self.tmp.cleanup()

    def write(self, name: str, text: str) -> None:
        """Writes a file of the test's repository."""
        p = self.repo / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    def edit(self, name: str, old: str, new: str) -> None:
        """Replaces `old` by `new` in a file of the test's repository."""
        p = self.repo / name
        text = p.read_text()
        self.assertIn(old, text)
        p.write_text(text.replace(old, new))

    def run_same(self, toolchain: Path = CLONE_TOOLCHAIN) -> tuple[int, str]:
        """same.py's exit status and output on the test's repository."""
        out = []
        with (
            mock.patch.object(same, "program_temp", return_value=self.temp),
            mock.patch(
                "builtins.print", side_effect=lambda *a, **k: out.append(" ".join(map(str, a)))
            ),
        ):
            status = same.main(
                ["--repo", str(self.repo), "--toolchain", str(toolchain), "--qb64", sys.executable]
            )
        return status, "\n".join(out)

    def test_nothing_changed_is_same(self):
        """The tree as committed is the same."""
        self.assertEqual(self.run_same(), (0, "same"))

    def test_an_array_moved_into_a_header_is_same(self):
        """An array moved into a new header that libqb.cpp includes at its place is the same."""
        self.write("libqb/internal/c/table.h", "static const int table[] = {1, 2, 3};\n")
        self.edit(
            "libqb/internal/c/libqb.cpp",
            "static const int table[] = {1, 2, 3};\n",
            '#include "table.h"\n',
        )
        self.assertEqual(self.run_same(), (0, "same"))

    def test_a_changed_comment_is_same(self):
        """A comment changed in a header every unit includes is the same."""
        self.edit("libqb/internal/c/common.h", "// common", "// common, and more words")
        self.assertEqual(self.run_same(), (0, "same"))

    def test_a_function_moved_into_a_new_unit_is_different(self):
        """A function moved out of libqb.cpp into a new unit is never the same: the new unit is named."""
        self.edit("libqb/internal/c/libqb.cpp", "int k() { return 5; }\n", "")
        self.write("libqb/internal/c/src/k.cpp", "int k() { return 5; }\n")
        status, out = self.run_same()
        self.assertEqual(status, 1)
        self.assertIn("internal/c/src/k.cpp (features off): new", out)

    def test_a_changed_constant_is_different_with_its_unit_and_line(self):
        """A changed constant is different, naming the unit and the line."""
        self.edit("libqb/internal/c/libqb.cpp", "return 5;", "return 6;")
        status, out = self.run_same()
        self.assertEqual(status, 1)
        self.assertIn("internal/c/libqb.cpp (features off): line ", out)
        self.assertIn("return 6;", out)

    def test_a_new_log_call_is_different(self):
        """A new log call is different, though its line number is not counted."""
        self.edit("libqb/internal/c/libqb.cpp", "int k() {", 'int k() { LOG("k");')
        self.assertEqual(self.run_same()[0], 1)

    def test_code_for_linux_only_is_seen_on_linux_only(self):
        """A change inside `#ifdef __linux__` is the same where the preprocessor drops it, and different on Linux:
        why same.py runs in WSL too (`--linux`)."""
        self.edit(
            "libqb/internal/c/libqb.cpp", "int lin() { return 1; }", "int lin() { return 2; }"
        )
        self.assertEqual(self.run_same()[0], 1 if sys.platform.startswith("linux") else 0)

    def test_a_missing_toolchain_is_status_2(self):
        """No toolchain in the folder given: status 2."""
        if os.name != "nt":
            self.skipTest("the toolchain folder is read on Windows only")
        self.assertEqual(self.run_same(Path(self.tmp.name) / "none")[0], 2)


class Features(unittest.TestCase):
    """same.py's list of features against the driver's."""

    def test_every_flag_of_own_parts_is_a_feature(self):
        """Each flag of the driver's OWN_PARTS is in FEATURES, so that same.py builds every part of libqb."""
        text = (same.REPO / "crates" / "driver" / "src" / "build.rs").read_text(encoding="utf-8")
        table = re.search(r"pub const OWN_PARTS\b.*?\n\};", text, re.DOTALL)
        self.assertIsNotNone(table, "OWN_PARTS in crates/driver/src/build.rs")
        flags = re.findall(r'"(DEP_[A-Z0-9_]+=y)"', table.group(0))
        self.assertTrue(flags, "no flags read from OWN_PARTS")
        self.assertEqual([f for f in flags if f not in same.FEATURES], [])


class MissingToolchain(unittest.TestCase):
    """The error status without any toolchain."""

    def test_no_compiler_build_is_status_2(self):
        """A compiler that does not exist: status 2, before anything is read."""
        with tempfile.TemporaryDirectory() as d:
            status = same.main(["--repo", d, "--qb64", str(Path(d) / "none.exe")])
        self.assertEqual(status, 2)


if __name__ == "__main__":
    unittest.main()

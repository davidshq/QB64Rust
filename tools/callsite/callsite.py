#!/usr/bin/env python3
"""The call-site check (OpenSpec change m2-builtin-statements, design D8; spec testing/call-site-check).

For each program of tests/callsite, both compilers write their C++ without building it (-z). The lines
of the statement under test (the last statement before the closing END or SYSTEM) are taken from each
compiler's main-module fragment, normalised and compared. Whole files are never compared.

Output: one line per program (equal, differ with both token lists, not compared with the reason) and
a summary line. No local path is printed. Nothing is written inside this repository; qb64pe writes its
C++ into the clone's git-ignored internal/temp (emptied first, as the corpus runner does), qb64rust
into a scratch folder that is removed at the end. qb64rust runs as a copy made at the start under the
git-ignored target/test-bin (tools/legacy_tests/compiler_copy.py), so that a build during the check
changes nothing it reads; the first line, "[compiler] <path> sha256 <hash> started <time>", names it.

Usage:
    python tools/callsite/callsite.py [--qb-root DIR] [--qb64rust EXE] [--glob PATTERN] [--jobs N] [--verbose]
                                      [--wait]
    python tools/callsite/callsite.py --self-test

Exit code: 0 when every program compared equal, 1 otherwise; 2 when a compiler is missing; 3 when
another run is building in the clone (tools/legacy_tests/clone_lock.py; --wait waits for it
instead).
"""

from __future__ import annotations

import argparse
import concurrent.futures
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]

# One run at a time builds in the clone; the lock is the test runner's.
sys.path.insert(0, str(REPO / "tools" / "legacy_tests"))
from clone_lock import (  # pylint: disable=wrong-import-position,import-error
    BUSY_EXIT,
    CLONE_BUSY,
    clear_temp,
    lock_clone,
)
from compiler_copy import RELEASE, header, run_copy  # pylint: disable=wrong-import-position,import-error
from digest import framed  # pylint: disable=wrong-import-position,import-error

# ---- normalisation -------------------------------------------------------------------------------

# Lines of the statement frame, which the emitter's design calls free: the statement loop, its event
# check, the old compiler's statement label, the cleanup of string temporaries.
FRAME = [
    re.compile(r"^do\{$"),
    re.compile(r"^if\(!qbevent\)break;evnt\(.*\);\}while\(r\);$"),
    re.compile(r"^S_\d+:;$"),
    re.compile(r"^qbs_cleanup\(qbs_tmp_base,0\);$"),
    re.compile(r"^$"),
]

TOKEN = re.compile(
    r"""
    "(?:\\.|[^"\\])*"                         # a string literal
  | \d+(?:\.\d+)?(?:[eE][+-]?\d+)?[A-Za-z]*   # a number, with a C suffix
  | [A-Za-z_]\w*                              # a name
  | ->|==|!=|<=|>=|&&|\|\||<<|>>|::
  | \S
    """,
    re.VERBOSE,
)

# C types an explicit cast may name. A cast to an integer type around a whole call argument is dropped
# (rule 4): C++ converts the argument to the parameter's type anyway.
INT_TYPES = {
    "int8",
    "uint8",
    "int16",
    "uint16",
    "int32",
    "uint32",
    "int64",
    "uint64",
    "ptrszint",
    "uptrszint",
}
TYPES = INT_TYPES | {"float", "double", "long", "qbs"}
# Words before a `(` that do not make it a call.
NOT_CALLS = {"if", "while", "for", "switch", "return", "else", "goto"}
# Numbered temporaries and labels: renumbered in order of first use (rule 2).
NUMBERED = re.compile(
    r"^(pass|skip_pu|skip|sc_|RETURN_|temp_\w*?|L_|byte_element_|print_using_format)(\d+)$"
)
# An integer literal with the `long long`, the `unsigned` or the `unsigned long long` suffix (rule 5).
SUFFIXED = re.compile(r"^(\d+)(ull|ll|u)$")
# The new compiler's wrappers that trace a row of DIVERGENCES-QB64PE.md on every call, and the libqb function each calls
# with the same arguments (rule 7).
WRAPPERS = {"qbr_coth": "func_coth"}

# Rule 8: the scratch folder the programs are compiled in, where a string literal starts with it (a log statement
# names its file by its full path). The old compiler's answer may come from the cache, written in another folder.
# The run's scratch folder and, with --jobs, the program's folder in it (a number).
WORK = re.compile(r'"[^"\n]*?qb64rust-callsite-[A-Za-z0-9_]+(?:\\\\|/)(?:\d+(?:\\\\|/))?')


def tokenize(text: str) -> list[str]:
    """Splits C++ text into its tokens."""
    return TOKEN.findall(text)


class Group:
    """A parenthesised token sequence. `call` is true when a name stands before it."""

    def __init__(self, items: list, call: bool) -> None:
        """Hold the group's items and whether it is a call."""
        self.items = items
        self.call = call


def parse(tokens: list[str]) -> list:
    """Tokens to a tree of tokens and groups."""

    def seq(i: int) -> tuple[list, int]:
        out: list = []
        while i < len(tokens):
            t = tokens[i]
            if t == ")":
                return out, i
            if t == "(":
                prev = out[-1] if out else None
                call = (
                    isinstance(prev, str)
                    and re.match(r"[A-Za-z_]\w*$", prev) is not None
                    and prev not in NOT_CALLS
                )
                inner, j = seq(i + 1)
                out.append(Group(inner, call and prev not in TYPES))
                i = j + 1
            else:
                out.append(t)
                i += 1
        return out, i

    tree, _ = seq(0)
    return tree


def split_args(items: list) -> list[list]:
    """Splits a group's items into its arguments at the top-level commas."""
    args: list[list] = [[]]
    for it in items:
        if it == ",":
            args.append([])
        else:
            args[-1].append(it)
    return args


def is_simple(items: list) -> bool:
    """One token that is no type name, or a minus sign and a number."""
    if len(items) == 1 and isinstance(items[0], str):
        return items[0] not in TYPES
    return (
        len(items) == 2 and items[0] == "-" and isinstance(items[1], str) and items[1][:1].isdigit()
    )


def is_cast(node) -> bool:
    """Whether the node is a C-style cast: a group, not a call, of type names only."""
    return (
        isinstance(node, Group)
        and not node.call
        and all(isinstance(t, str) and t in TYPES for t in node.items)
    )


def norm_seq(items: list, whole_arg: bool) -> list:
    """Normalises a token sequence. `whole_arg`: the sequence is one whole argument of a call."""
    while True:
        # Rule 3a: parentheses around a whole argument.
        if whole_arg and len(items) == 1 and isinstance(items[0], Group) and not items[0].call:
            items = items[0].items
            continue
        # Rule 4: an integer cast around a whole argument: `(T)(x)`, `(T)x` or `(T)f(...)`.
        if whole_arg and len(items) >= 2 and is_cast(items[0]) and set(items[0].items) <= INT_TYPES:
            rest = items[1:]
            one = len(rest) == 1
            call = (
                len(rest) == 2
                and isinstance(rest[0], str)
                and isinstance(rest[1], Group)
                and rest[1].call
            )
            if one or call:
                items = rest
                continue
        break
    # Rule 5: the `ll`, `u` or `ull` suffix of an integer literal that is a whole argument.
    if whole_arg and is_simple(items) and SUFFIXED.match(items[-1]):
        items = [*items[:-1], SUFFIXED.match(items[-1]).group(1)]
    # Rule 6: a whole argument that is integer literals joined by `|` is their value (`0|1` is `1`).
    if (
        whole_arg
        and len(items) >= 3
        and len(items) % 2 == 1
        and all(isinstance(t, str) and t.isdigit() for t in items[0::2])
        and all(t == "|" for t in items[1::2])
    ):
        value = 0
        for t in items[0::2]:
            value |= int(t)
        items = [str(value)]
    out: list = []
    for it in items:
        if not isinstance(it, Group):
            out.append(it)
        elif it.call:
            args = [norm_seq(a, True) for a in split_args(it.items)] if it.items else []
            flat: list = []
            for k, a in enumerate(args):
                if k:
                    flat.append(",")
                flat.extend(a)
            out.append(Group(flat, True))
        elif is_cast(it):
            out.append(it)
        else:
            inner = norm_seq(it.items, False)
            # Rule 3b: parentheses around a single token or a negative number.
            if is_simple(inner):
                out.extend(inner)
            else:
                out.append(Group(inner, False))
    return out


def flatten(items: list) -> list[str]:
    """The tokens of a tree again, with each group's parentheses put back."""
    out: list[str] = []
    for it in items:
        if isinstance(it, Group):
            out.append("(")
            out.extend(flatten(it.items))
            out.append(")")
        else:
            out.append(it)
    return out


def rename(tokens: list[str]) -> list[str]:
    """Rule 2: numbered temporaries and labels become <prefix>#1, #2, ... in order of first use."""
    seen: dict[str, str] = {}
    out = []
    for t in tokens:
        m = NUMBERED.match(t)
        if m:
            if t not in seen:
                seen[t] = f"{m.group(1)}#{len(seen) + 1}"
            t = seen[t]
        out.append(t)
    return out


# Rule 9: the code of an always-on fix of `studies\39` that the old compiler does not write (OpenSpec change
# fixes-switch): a whole array's guard on a file's GET and PUT and its index test (row 7, D-042) read as what they
# guard, the console selected again after RUN (row 14, D-046) dropped, and the _CAST helpers (row 16, D-047) read as
# the value they convert.
WHOLE_GUARD = re.compile(
    r"^if \(!\((\w+)\[2\]&1\)\|\|\(!\1\[0\]\)\|\|\(\1\[0\]==\(ptrszint\)nothingvalue\)\)"
    r"\{qbr_diverged\(42\);error\(9\);\}else\{(.*)\}$"
)
WHOLE_INDEX = re.compile(
    r"\(\(!\((\w+)\[2\]&1\)\|\|\(!\1\[0\]\)\|\|\(\1\[0\]==\(ptrszint\)nothingvalue\)\)"
    r"\?\(qbr_diverged\(42\),error\(9\),0\):0\)"
)
RUN_CONSOLE = ["qbr_diverged(46);", "sub__dest(func__console());", "sub__source(func__console());"]
CAST_HELPERS = {"qbr_cast_f_i32", "qbr_cast_f_i64", "qbr_cast_f_u64"}
# Rule 10: a whole line that calls a part of libqb the new compiler split out of a function every program links, and
# the old compiler's line for it: RANDOMIZE without a seed asks for one in input.cpp, not in libqb.cpp's sub_randomize.
SPLIT_CALLS = {"sub_randomize_prompt();": "sub_randomize(NULL,0);"}


def fix_code(kept: list[str]) -> list[str]:
    """Rules 9 and 10 on a statement's lines (but the _CAST helpers, which `normalise` drops as tokens)."""
    out: list[str] = []
    for ln in kept:
        ln = SPLIT_CALLS.get(ln, ln)
        m = WHOLE_GUARD.match(ln)
        if m:
            ln = m.group(2)
        out.append(WHOLE_INDEX.sub("0", ln))
    for i in range(len(out) - len(RUN_CONSOLE), -1, -1):
        if out[i : i + len(RUN_CONSOLE)] == RUN_CONSOLE:
            del out[i : i + len(RUN_CONSOLE)]
    return out


def drop_cast_helpers(tokens: list[str]) -> list[str]:
    """Rule 9: a _CAST helper's call is its argument: the name and its own parentheses go."""
    out = list(tokens)
    i = 0
    while i < len(out):
        if out[i] in CAST_HELPERS and out[i + 1 : i + 2] == ["("]:
            depth, j = 0, i + 1
            while j < len(out):
                depth += {"(": 1, ")": -1}.get(out[j], 0)
                if depth == 0:
                    break
                j += 1
            del out[j]
            del out[i : i + 2]
        else:
            i += 1
    return out


def normalise(lines: list[str]) -> list[str]:
    """The normalised tokens of a statement's C++ lines."""
    kept = [ln.strip() for ln in lines]
    kept = [ln for ln in kept if not any(f.match(ln) for f in FRAME)]
    kept = [WORK.sub('"<work>/', ln) for ln in kept]
    kept = fix_code(kept)
    tokens = [WRAPPERS.get(t, t) for t in tokenize("\n".join(kept))]
    tokens = drop_cast_helpers(tokens)
    return rename(flatten(norm_seq(parse(tokens), False)))


# ---- extraction ----------------------------------------------------------------------------------

LINE = re.compile(r'^#line (\d+) "(.*)"$')


def statement_line(source: bytes) -> int:
    """The 1-based line of the statement under test: the last line with code before the closing END or
    SYSTEM line."""
    lines = source.decode("latin-1").splitlines()

    def code(s: str) -> str:
        s = s.strip()
        return "" if s.startswith("'") or s.upper().startswith("REM") else s

    last = max(
        (i for i, ln in enumerate(lines) if code(ln).upper() in ("END", "SYSTEM")), default=None
    )
    if last is None:
        raise ValueError("no closing END or SYSTEM line")
    for i in range(last - 1, -1, -1):
        if code(lines[i]):
            return i + 1
    raise ValueError("no statement before the closing END")


def extract(fragment: str, line: int, name: str) -> list[str]:
    """The C++ lines of source line `line` of file `name` in a main-module fragment."""
    out = []
    here = False
    for ln in fragment.splitlines():
        m = LINE.match(ln.strip())
        if m:
            file = m.group(2).replace("\\\\", "/").replace("\\", "/")
            here = int(m.group(1)) == line and file.rsplit("/", 1)[-1] == name
        elif here:
            out.append(ln)
    return out


# ---- the two compilers ---------------------------------------------------------------------------


def last_line(text: str) -> str:
    """The last line of the text that is not blank, or "no output"."""
    lines = [ln.strip() for ln in text.splitlines() if ln.strip()]
    return lines[-1] if lines else "no output"


def cache_key(qb_root: Path, source: bytes, name: str) -> str:
    """The key of the old compiler's answer for a program: the program, its file name (the C++ names
    it in #line) and the compiler's executable by size and time. The old compiler's C++ for a program
    changes only when one of these does."""
    exe = (qb_root / "qb64pe.exe").stat()
    h = hashlib.sha256()
    framed(
        h, b"callsite cache 1", name.encode(), source, f"{exe.st_size} {exe.st_mtime_ns}".encode()
    )
    return h.hexdigest()


def old_cpp_cached(
    qb_root: Path, work: Path, name: str, source: bytes, cache: Path | None
) -> tuple[str | None, str]:
    """`old_cpp`, kept per program in `cache` (a folder; None: no cache): an accepted program's
    main-module fragment is `<key>.txt`. A rejection is never kept: the compiler also fails for
    reasons that pass (a file in use), and a kept failure would never be tried again. The file is
    written under another name and renamed, so a run that is stopped leaves no half answer."""
    if cache is None:
        return old_cpp(qb_root, work, name)
    hit = cache / f"{cache_key(qb_root, source, name)}.txt"
    if hit.is_file():
        return hit.read_text(encoding="latin-1"), ""
    text, why = old_cpp(qb_root, work, name)
    if text is not None:
        cache.mkdir(parents=True, exist_ok=True)
        part = hit.with_suffix(f".{os.getpid()}.part")
        part.write_text(text, encoding="latin-1", newline="")
        os.replace(part, hit)
    return text, why


# The old compiler writes its C++ in the clone's internal/temp, one program at a time: with --jobs the programs'
# old sides take this lock in turn (the new sides, each in a folder of its own, go on beside them).
OLD_SIDE = threading.Lock()


def old_cpp(qb_root: Path, work: Path, name: str) -> tuple[str | None, str]:
    """The C++ that `qb64pe.exe` writes for the program (its main0.txt), or None and the reason it
    rejected the program."""
    with OLD_SIDE:
        clear_temp(qb_root)
        r = subprocess.run(
            [str(qb_root / "qb64pe.exe"), "-z", "-q", "-m", name],
            cwd=work,
            capture_output=True,
            text=True,
            errors="replace",
            timeout=300,
            check=False,
        )
        main0 = qb_root / "internal" / "temp" / "main0.txt"
        if r.returncode != 0 or not main0.is_file():
            return None, "the old compiler rejects it: " + " / ".join(
                ln.strip() for ln in r.stdout.splitlines() if ln.strip()
            )
        return main0.read_text(encoding="latin-1"), ""


def new_cpp(qb64rust: Path, work: Path, name: str) -> tuple[str | None, str]:
    """The C++ that qb64rust writes for the program (its main0.txt), or None and its first error."""
    r = subprocess.run(
        [str(qb64rust), "-z", name, "-o", str(work / (name + ".exe"))],
        cwd=work,
        capture_output=True,
        text=True,
        errors="replace",
        timeout=300,
        check=False,
    )
    if r.returncode != 0:
        errors = [ln.strip() for ln in r.stdout.splitlines() if ": error: " in ln]
        return None, errors[0] if errors else last_line(r.stdout + r.stderr)
    folder = Path(last_line(r.stdout))
    return (folder / "main0.txt").read_text(encoding="latin-1"), ""


def compare(
    path: Path, qb_root: Path, qb64rust: Path, work: Path, cache: Path | None = None
) -> tuple[str, str]:
    """(verdict, detail) for one program: equal, differ or not compared."""
    name = path.name
    source = path.read_bytes()
    try:
        line = statement_line(source)
    except ValueError as e:
        return "not compared", str(e)
    shutil.copyfile(path, work / name)
    # The files a program names (the icon of `$EXEICON`) lie in `<name>.files` and are copied beside
    # it, as the corpus runner does. Their bytes are in no C++, so the cache key leaves them out.
    # They are taken away again: `work` is one folder for all programs, and the next program must
    # not find them.
    copied = place_files(path, work)
    try:
        return compare_in(path, qb_root, qb64rust, work, cache, source, line)
    finally:
        remove_files(copied)


def place_files(path: Path, work: Path) -> list[Path]:
    """Copies what lies in the program's `<name>.files` folder into `work`; returns the copies."""
    files = path.with_suffix(".files")
    copied = [work / p.name for p in files.iterdir()] if files.is_dir() else []
    if copied:
        shutil.copytree(files, work, dirs_exist_ok=True)
    return copied


def remove_files(copied: list[Path]) -> None:
    """Removes the files and folders `place_files` copied beside a program."""
    for p in copied:
        if p.is_dir():
            shutil.rmtree(p, ignore_errors=True)
        else:
            p.unlink(missing_ok=True)


def programs_of(folder: Path, glob: str) -> list[Path]:
    """The programs of `folder` that `glob` names. Files only: a glob without `.bas` also matches a
    program's `<name>.files` folder."""
    return sorted(p for p in folder.glob(glob) if p.is_file())


def compare_in(
    path: Path,
    qb_root: Path,
    qb64rust: Path,
    work: Path,
    cache: Path | None,
    source: bytes,
    line: int,
) -> tuple[str, str]:
    """`compare`, once the program and its files lie in `work`."""
    name = path.name
    new, why = new_cpp(qb64rust, work, name)
    if new is None:
        return "not compared", why
    old, why = old_cpp_cached(qb_root, work, name, source, cache)
    if old is None:
        return "not compared", why
    a, b = normalise(extract(old, line, name)), normalise(extract(new, line, name))
    if not a or not b:
        return "not compared", f"no C++ line for the statement (line {line})"
    if a == b:
        return "equal", " ".join(a)
    return "differ", "old: " + " ".join(a) + "\n    new: " + " ".join(b)


# ---- self-test -----------------------------------------------------------------------------------

# Recorded pairs: the old compiler's lines and the new compiler's for one statement, as each wrote
# them (qb64pe -z and qb64rust -z, 2026-10-10). Each must compare equal.
PAIRS = [
    # Rule 9: the code of the always-on fixes of fixes-switch.
    (
        "PUT #1, , a() (row 7)",
        [
            "sub_put(1,NULL,byte_element((uint64)(&(((int32*)(__ARRAY_LONG_A[0]))[0])),4,byte_element_1),0);"
        ],
        [
            (
                "if (!(__ARRAY_LONG_A[2]&1)||(!__ARRAY_LONG_A[0])||(__ARRAY_LONG_A[0]==(ptrszint)nothingvalue))"
                "{qbr_diverged(42);error(9);}else{sub_put(1,NULL,byte_element((uint64)(&(((int32*)"
                "(__ARRAY_LONG_A[0]))[((!(__ARRAY_LONG_A[2]&1)||(!__ARRAY_LONG_A[0])||"
                "(__ARRAY_LONG_A[0]==(ptrszint)nothingvalue))?(qbr_diverged(42),error(9),0):0)])),4,"
                "byte_element_1),0);}"
            )
        ],
    ),
    (
        "RUN lab in a $CONSOLE:ONLY program (row 14)",
        ["sub_run_init();", "sub_clear(NULL,NULL,NULL,NULL);", "goto LABEL_LAB;"],
        [
            "sub_run_init();",
            "sub_clear(NULL,NULL,NULL,NULL);",
            "qbr_diverged(46);",
            "sub__dest(func__console());",
            "sub__source(func__console());",
            "goto LABEL_LAB;",
        ],
    ),
    (
        "PRINT _CAST(INTEGER, d) (row 16)",
        ['qbs_set(tqbs,qbs_add(qbs_str(*__DOUBLE_D),qbs_new_txt(" ")));'],
        [
            'qbs_set(tqbs,qbs_add(qbs_str((int16)(((int16)(qbr_cast_f_i32(*__DOUBLE_D))))),qbs_new_txt(" ")));'
        ],
    ),
    (
        "KILL s + CHR$(d)",
        [
            "do{",
            "sub_kill(qbs_add(__STRING_S,func_chr(qbr(*__DOUBLE_D))));",
            "qbs_cleanup(qbs_tmp_base,0);",
        ],
        ["do{", "sub_kill(qbs_add(__STRING_S,func_chr(((int32)(qbr(*__DOUBLE_D))))));"],
    ),
    (
        "SEEK 1.4, 2.5",
        ["sub_seek(qbr( 1.4E+0 ),qbr( 2.5E+0 ));", "if(!qbevent)break;evnt(3);}while(r);"],
        ["sub_seek(((int32)(qbr(1.4E+0))),qbr(2.5E+0));"],
    ),
    (
        "SEEK 1, 2",
        ["sub_seek( 1 , 2 );"],
        ["sub_seek(1,2ll);"],
    ),
    (
        "sg = RND(n)",
        ["*__SINGLE_SG=func_rnd(*__LONG_N,0|1);"],
        ["*__SINGLE_SG=func_rnd(*__LONG_N,1);"],
    ),
    (
        "SEEK n, -2",
        ["sub_seek(*__LONG_N, -2 );"],
        ["sub_seek(*__LONG_N,(-2ll));"],
    ),
    (
        "OPEN f FOR OUTPUT AS #1",
        ['sub_open(qbs_new_txt_len("t.txt",5), 4 ,NULL,NULL, 1 ,NULL,0);'],
        ['sub_open(qbs_new_txt_len("t.txt",5),4,NULL,NULL,1,NULL,0);'],
    ),
    (
        "NAME a AS b",
        ["S_12:;", "sub_name(__STRING_A,__STRING_B);"],
        ["sub_name(__STRING_A,__STRING_B);"],
    ),
    (
        "KILL CHR$(-1)",
        ["sub_kill(func_chr( -1 ));"],
        ["sub_kill(func_chr((-1)));"],
    ),
    (
        "PUT (1, 2), a",
        [
            (
                "sub_graphics_put( 1 , 2 ,byte_element((uint64)(&(((int16*)(__ARRAY_INTEGER_A[0]))[0])),"
                "((2*(__ARRAY_INTEGER_A[2]&1)*__ARRAY_INTEGER_A[5])-(2*(0))),byte_element_9),NULL,NULL,0);"
            )
        ],
        [
            (
                "sub_graphics_put(1,2,byte_element((uint64)(&(((int16*)(__ARRAY_INTEGER_A[0]))[0])),"
                "((2*(__ARRAY_INTEGER_A[2]&1)*__ARRAY_INTEGER_A[5])-(2*(0))),byte_element_1),NULL,NULL,0);"
            )
        ],
    ),
    (
        "CLS , 1",
        ["sub_clsDest(NULL, 1 ,NULL,2);"],
        ["sub_clsDest(NULL,1u,NULL,2);"],
    ),
    (
        "CIRCLE (1, 2), 3, 4294967295",
        ["sub_circle( 1 , 2 , 3 , 4294967295ll ,NULL,NULL,NULL,2);"],
        ["sub_circle(1,2,3,4294967295u,NULL,NULL,NULL,2);"],
    ),
    (
        "uq = _SHL(1, 40)",
        ["*__UINTEGER64_UQ=func__shl( 1 , 40 );"],
        ["*__UINTEGER64_UQ=func__shl(1ull,40);"],
    ),
    (
        "PAINT (n, n), d",
        ["sub_paint(*__LONG_N,*__LONG_N,(uint32)qbr(*__DOUBLE_D),NULL,NULL,2);"],
        ["sub_paint(*__LONG_N,*__LONG_N,(uint32)qbr(*__DOUBLE_D),NULL,NULL,2);"],
    ),
    (
        "PRINT with numbered labels",
        ["if (is_error_pending()) goto skip7;", "skip7:"],
        ["if (is_error_pending()) goto skip2;", "skip2:"],
    ),
    (
        "PRINT USING f; d",
        [
            "tqbs=qbs_new(0,0);",
            "tmp_long=0;",
            "print_using_format7=qbs_new(0,0); qbs_set(print_using_format7,__STRING_F);",
            "if (is_error_pending()) goto skip_pu7;",
            "tmp_long=print_using_double(print_using_format7,*__DOUBLE_D,tmp_long,tqbs);",
            "if (is_error_pending()) goto skip_pu7;",
            "skip_pu7:",
            "qbs_free(print_using_format7);",
            "skip7:",
        ],
        [
            "tqbs=qbs_new(0,0);",
            "tmp_long=0;",
            "print_using_format2=qbs_new(0,0); qbs_set(print_using_format2,__STRING_F);",
            "if (is_error_pending()) goto skip_pu2;",
            "tmp_long=print_using_double(print_using_format2,*__DOUBLE_D,tmp_long,tqbs);",
            "if (is_error_pending()) goto skip_pu2;",
            "skip_pu2:",
            "qbs_free(print_using_format2);",
            "skip2:",
        ],
    ),
]


def seeded(lines: list[str]) -> list[tuple[str, list[str]]]:
    """Deliberate mistakes made on the new compiler's lines: (what, the changed lines)."""
    text = "\n".join(lines)
    out = []
    if "qbr(" in text:
        out.append(("a missing rounding call", text.replace("qbr(", "(", 1).split("\n")))
    m = re.search(r",(\d+)\);", text)
    if m:
        wrong = str(int(m.group(1)) ^ 1)
        out.append(("a wrong mask", (text[: m.start(1)] + wrong + text[m.end(1) :]).split("\n")))
    m = re.search(r"^(\w+)\((.*)\);$", text, re.MULTILINE)
    if m:
        args = split_args(parse(tokenize(m.group(2))))
        if len(args) >= 2 and flatten(args[0]) != flatten(args[1]):
            args[0], args[1] = args[1], args[0]
            swapped = m.group(1) + "(" + ",".join("".join(flatten(a)) for a in args) + ");"
            out.append(
                ("swapped arguments", (text[: m.start()] + swapped + text[m.end() :]).split("\n"))
            )
    return out


def self_test() -> int:
    """Checks the normalizer on the recorded pairs, and that seeded mistakes and distinct pairs are
    still reported; returns 1 when a check fails."""
    failures = []
    kinds: set[str] = set()
    for what, old, new in PAIRS:
        a, b = normalise(old), normalise(new)
        if a != b:
            failures.append(f"{what}: not equal\n    old: {' '.join(a)}\n    new: {' '.join(b)}")
        for kind, changed in seeded(new):
            kinds.add(kind)
            if normalise(changed) == a:
                failures.append(f"{what}: {kind} is not reported")
    for kind in ("a missing rounding call", "a wrong mask", "swapped arguments"):
        if kind not in kinds:
            failures.append(f"no recorded pair is tried with {kind}")
    # The normaliser must not hide these.
    distinct = [
        (["f(a,b);"], ["f(b,a);"]),
        (["f((double)(x));"], ["f(x);"]),
        (["f(g(x));"], ["f(x);"]),
        (["x=(int32)(y);"], ["x=y;"]),
        (["f((a+b)*c);"], ["f(a+b*c);"]),
        (["f(1,NULL,2);"], ["f(1,0,2);"]),
        (["f(a*2ll);"], ["f(a*2);"]),
        (["x=2ll;"], ["x=2;"]),
        (["f(a*2u);"], ["f(a*2);"]),
        (["x=2u;"], ["x=2;"]),
        (["f(1u);"], ["f(2u);"]),
        (["f(a*2ull);"], ["f(a*2);"]),
        (["x=2ull;"], ["x=2;"]),
        (["f(1ull);"], ["f(2ull);"]),
        (["f(x,0|2);"], ["f(x,1);"]),
        (["f(a|1);"], ["f(1);"]),
    ]
    for x, y in distinct:
        if normalise(x) == normalise(y):
            failures.append(f"{x[0]} and {y[0]} compare equal")
    # Rule 7: a trace wrapper is its libqb function, and only that one, with the same arguments.
    if normalise(["d=func_coth(e);"]) != normalise(["d=qbr_coth(e);"]):
        failures.append("qbr_coth(e) and func_coth(e) compare unequal")
    for other in (["d=func_sec(e);"], ["d=func_coth(f);"]):
        if normalise(other) == normalise(["d=qbr_coth(e);"]):
            failures.append(f"qbr_coth(e) and {other[0]} compare equal")
    # Rule 10: the split call is the old call, and only as a whole line.
    if normalise(["sub_randomize_prompt();"]) != normalise(["sub_randomize(NULL,0);"]):
        failures.append("sub_randomize_prompt() and sub_randomize(NULL,0) compare unequal")
    if normalise(["sub_randomize_prompt();"]) == normalise(["sub_randomize(NULL,1);"]):
        failures.append("sub_randomize_prompt() and sub_randomize(NULL,1) compare equal")
    # Rule 8: the scratch folder, from any run, and only at the start of a string literal.
    a = 'sub__loginfo("<tmp>\\\\qb64rust-callsite-ab_1\\\\p.bas", "Main QB64 Code", 4, s);'
    b = 'sub__loginfo("<tmp>\\\\qb64rust-callsite-cd_2\\\\p.bas", "Main QB64 Code", 4, s);'
    if normalise([a]) != normalise([b]):
        failures.append("the scratch folders of two runs compare unequal")
    for other in (a.replace("p.bas", "q.bas"), a.replace(", 4,", ", 5,")):
        if normalise([other]) == normalise([a]):
            failures.append(f"{other} and {a} compare equal")
    src = b"$CONSOLE:ONLY\nDIM s AS STRING\n' a comment\nKILL s\n\nEND\n"
    if statement_line(src) != 4:
        failures.append("statement_line: expected line 4")
    frag = '#line 4 "t.bas"\ndo{\n#line 4 "t.bas"\nsub_kill(__STRING_S);\n#line 5 "t.bas"\nsub_end();\n'
    if extract(frag, 4, "t.bas") != ["do{", "sub_kill(__STRING_S);"]:
        failures.append("extract: wrong lines")
    # The cache of the old compiler's answers: keyed by the program, its name and the compiler; an
    # entry is read without running the compiler (the folder here holds no working one).
    with tempfile.TemporaryDirectory(prefix="qb64rust-callsite-") as tmp:
        root, cache = Path(tmp) / "qb", Path(tmp) / "cache"
        root.mkdir()
        (root / "qb64pe.exe").write_bytes(b"one")
        key = cache_key(root, src, "t.bas")
        if key in (cache_key(root, src + b" ", "t.bas"), cache_key(root, src, "u.bas")):
            failures.append("cache_key: the same key for another program or name")
        cache.mkdir()
        (cache / f"{key}.txt").write_text(frag, encoding="latin-1", newline="")
        if old_cpp_cached(root, root, "t.bas", src, cache) != (frag, ""):
            failures.append("old_cpp_cached: a kept answer is not read back")
        (root / "qb64pe.exe").write_bytes(b"another compiler")
        if cache_key(root, src, "t.bas") == key:
            failures.append("cache_key: the same key for another compiler")
        # A rejection is not kept, and an answer is written whole: with the compiler replaced by a
        # stand-in, a rejection leaves no file and is asked for again, an answer leaves one .txt.
        answers = [(None, "rejected"), (frag, "")]
        asked = []

        def stand_in(_root, _work, name):
            asked.append(name)
            return answers[len(asked) - 1]

        real = globals()["old_cpp"]
        globals()["old_cpp"] = stand_in
        try:
            first = old_cpp_cached(root, root, "v.bas", src, cache)
            between = sorted(p.name for p in cache.iterdir())
            second = old_cpp_cached(root, root, "v.bas", src, cache)
            third = old_cpp_cached(root, root, "v.bas", src, cache)
        finally:
            globals()["old_cpp"] = real
        if first != (None, "rejected") or len(between) != 1:
            failures.append("old_cpp_cached: a rejection is kept")
        if second != (frag, "") or third != (frag, "") or len(asked) != 2:
            failures.append("old_cpp_cached: an answer is not kept after a rejection")
        if any(not p.name.endswith(".txt") for p in cache.iterdir()):
            failures.append("old_cpp_cached: a file that is no whole answer is left")
    # A program's files lie beside it for its comparison only, and its `.files` folder is no program.
    with tempfile.TemporaryDirectory() as tmp:
        programs, work = Path(tmp) / "programs", Path(tmp) / "work"
        (programs / "icon.files" / "sub").mkdir(parents=True)
        work.mkdir()
        (programs / "icon.bas").write_text("BEEP\n")
        (programs / "icon.files" / "a.ico").write_bytes(b"icon")
        (programs / "icon.files" / "sub" / "b.ico").write_bytes(b"icon")
        if programs_of(programs, "icon*") != [programs / "icon.bas"]:
            failures.append("programs_of: a `.files` folder is taken for a program")
        (work / "icon.bas").write_text("BEEP\n")
        copied = place_files(programs / "icon.bas", work)
        if not ((work / "a.ico").is_file() and (work / "sub" / "b.ico").is_file()):
            failures.append("place_files: a program's files are not beside it")
        remove_files(copied)
        if sorted(p.name for p in work.iterdir()) != ["icon.bas"]:
            failures.append("remove_files: a program's files are left for the next program")
        if place_files(work / "icon.bas", work):
            failures.append("place_files: files for a program that has none")
    for f in failures:
        print("self-test FAILED:", f)
    print(
        f"self-test: {len(PAIRS)} recorded pairs, {len(distinct)} distinct pairs, {len(failures)} failures"
    )
    return 1 if failures else 0


# ---- main ----------------------------------------------------------------------------------------


def main() -> int:
    """Compiles each program with both compilers and compares the libqb calls they write; see the
    options for what it runs."""
    ap = argparse.ArgumentParser(
        description="Compare the libqb calls both compilers write for one statement."
    )
    ap.add_argument("--qb-root", type=Path, default=REPO.parent / "QB64pe", help="the QB64pe clone")
    ap.add_argument("--qb64rust", type=Path, default=RELEASE)
    ap.add_argument("--programs", type=Path, default=REPO / "tests" / "callsite")
    ap.add_argument("--glob", default="*.bas")
    ap.add_argument(
        "--verbose", action="store_true", help="print the normalised tokens of equal programs too"
    )
    ap.add_argument(
        "--wait",
        action="store_true",
        help="wait for another run to leave the clone instead of stopping with exit code 3",
    )
    ap.add_argument(
        "--cache",
        type=Path,
        default=REPO / "target" / "callsite-cache",
        help="folder that keeps the old compiler's C++ per program (default: target/callsite-cache)",
    )
    ap.add_argument(
        "--no-cache", action="store_true", help="run the old compiler for every program"
    )
    ap.add_argument(
        "--jobs",
        type=int,
        default=1,
        help="compare this many programs at a time, as the test runner's --jobs; the old compiler's side, when "
        "its cache has no answer, is written one program at a time",
    )
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    programs = programs_of(args.programs, args.glob)
    if not programs:
        print("no programs")
        return 1
    # Before the lock: --wait must not wait for a run that cannot start.
    for exe in (args.qb_root / "qb64pe.exe", args.qb64rust):
        if not exe.is_file():
            print(f"compiler not found: {exe}", file=sys.stderr)
            return 2
    clone_lock = lock_clone(args.wait)  # held until the process ends
    if clone_lock is None:
        print(CLONE_BUSY, file=sys.stderr)
        return BUSY_EXIT
    started = time.time()
    named = args.qb64rust.resolve()
    try:
        shown = Path(os.path.relpath(named, REPO)).as_posix()
    except ValueError:  # another drive
        shown = named.name
    shown = shown if not shown.startswith("..") else named.name
    try:
        qb64rust, digest = run_copy(named)
    except OSError as e:
        # The error's own text names the full path (module docstring: no local path is printed).
        print(
            f"could not copy {shown} for the run: {e.strerror or type(e).__name__}", file=sys.stderr
        )
        return 1
    print(header(shown, digest, started), flush=True)
    counts = {"equal": 0, "differ": 0, "not compared": 0}
    work = Path(tempfile.mkdtemp(prefix="qb64rust-callsite-"))
    qb_root = args.qb_root.resolve()
    cache = None if args.no_cache else args.cache

    def one(item: tuple[int, Path]) -> tuple[str, str]:
        # A folder per program: the files of one never meet another's.
        i, p = item
        folder = work / str(i)
        folder.mkdir()
        try:
            return compare(p, qb_root, qb64rust, folder, cache)
        finally:
            shutil.rmtree(folder, ignore_errors=True)

    try:
        with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
            # In the programs' order, whatever the number of jobs.
            verdicts = pool.map(one, enumerate(programs))
            for p, (verdict, detail) in zip(programs, verdicts):
                counts[verdict] += 1
                if verdict == "equal" and not args.verbose:
                    print(f"equal         {p.stem}", flush=True)
                else:
                    print(f"{verdict:<13} {p.stem}\n    {detail}", flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(
        f"{len(programs)} programs: {counts['equal']} equal, {counts['differ']} differ, "
        f"{counts['not compared']} not compared"
    )
    return 0 if counts["equal"] == len(programs) else 1


if __name__ == "__main__":
    sys.exit(main())

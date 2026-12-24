"""Whether a change to libqb is a pure move: the same code before and after (OpenSpec change own-libqb, design D5).

    python tools/libqb/same.py [--base <rev>] [--toolchain <folder>] [--qb64 <exe>] [--linux]

With --linux it runs in WSL, in the Linux copy the check's Linux steps use (tools/linux/run.sh), where the
preprocessor sees libqb's code for Linux; libqb.cpp has 55 conditionals on the platform.

Compares libqb at <rev> (default HEAD) with the working tree's. `make -n -B` of each tree lists every unit a build
compiles and its flags, with every feature off and with every one on. Each unit that can differ is run through the
preprocessor (`-E -P`, with `__LINE__` and `__FILE__` fixed, so a log call's line number does not count), and the
texts are compared without blank lines. A unit can differ when its command differs, when it is in one tree only, or
when its source or a file it includes changed; files are matched to `#include` lines by name, which may check more
units than need it, never fewer. `qbx.cpp` is preprocessed with the generated files of
tests/corpus/slice/s01_literals.bas.

Prints "same", or each unit that differs with its first differing line. Exit status 0 for same, 1 for different,
2 for an error (no toolchain, a unit that does not preprocess). This mode is a check by hand while working; neither
`check` nor the pass cache uses it.

    python tools/libqb/same.py --flags-out [--toolchain <folder>] [--qb64 <exe>]

Whether `libqb.cpp`, one object for every program, depends on a program's flags (OpenSpec change libqb-flags-out,
design D1). It preprocesses the working tree's `libqb.cpp` with every flag of FEATURES and DEP_CONSOLE_ONLY, and
with none, each time with the `-DDEPENDENCY_` macros that the Makefile's CXXFLAGS hold for those flags, and with
`QB64_GUI` defined in both (GUI_PINNED). Only the text of libqb's own files is compared, by the line markers:
system headers, such as the `winspool.h` that `common.h` includes for DEPENDENCY_PRINTER, are left out. Prints
"same", or the file and line of the first difference; an error when either text holds no line of libqb's own
files. The `check` step `libqb-flags-out` runs this mode.
"""

import argparse
import concurrent.futures
import io
import os
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
PROGRAM = Path("tests/corpus/slice/s01_literals.bas")
# The features a program can ask for (crates/driver/src/build.rs, make_flags), all on; not those that need files a
# program writes (DEP_ICON_RC, DEP_EMBED), nor DEP_CONSOLE_ONLY, which takes the window's code out. Every flag of
# the driver's OWN_PARTS is here (test_same.py checks it).
FEATURES = [
    "DEP_GL=y",
    "DEP_IMAGE_CODEC=y",
    "DEP_SOCKETS=y",
    "DEP_HTTP=y",
    "DEP_PRINTER=y",
    "DEP_ICON=y",
    "DEP_SCREENIMAGE=y",
    "DEP_FONT=y",
    "DEP_DEVICEINPUT=y",
    "DEP_ZLIB=y",
    "DEP_CONSOLE=y",
    "DEP_AUDIO_MINIAUDIO=y",
    "DEP_PRINT_USING=y",
    "DEP_CALL_ABSOLUTE=y",
    "DEP_DRAW=y",
    "DEP_GRAPHICS_GET_PUT=y",
    "DEP_PUTIMAGE=y",
    "DEP_COLORS=y",
    "DEP_GRAPHICS=y",
    "DEP_ARRAY_COPY=y",
    "DEP_MK_CV=y",
    "DEP_HEX_OCT_BIN=y",
    "DEP_TOSTR=y",
    "DEP_ENVIRON=y",
    "DEP_SHELL=y",
    "DEP_INPUT=y",
]
# --flags-out: the flags of the variants libqb.cpp's object had, all on, DEP_CONSOLE_ONLY too.
FLAGS_ON = [*FEATURES, "DEP_CONSOLE_ONLY=y"]
# With every flag, QB64_GUI is still defined as common.h defines it without DEPENDENCY_CONSOLE_ONLY, as libqb.cpp's
# one object is built. Otherwise common.h's own choice (GLAD and GL, windows.h, `int64`) would differ, which is no
# test in libqb.cpp; a test of DEPENDENCY_CONSOLE_ONLY anywhere else is still found.
GUI_PINNED = "-DQB64_GUI="
# Asks make for the command of libqb.cpp's object, and prints the DEPENDENCY_ macros of CXXFLAGS.
FLAGS_MK = (
    "$(info qb64rust-flags $(filter -DDEPENDENCY_%,$(CXXFLAGS)))\nqb64rust-flags-out: $(QBLIB)\n"
)
LINE_MARKER = re.compile(r'^#\s*(\d+)\s+"((?:[^"\\]|\\.)*)"')
FIXED = ["-E", "-P", "-D__LINE__=0", '-D__FILE__="libqb"', "-Wno-builtin-macro-redefined"]
SOURCE_SUFFIXES = (".c", ".cc", ".cpp", ".m", ".mm")
INCLUDE = re.compile(rb'^\s*#\s*include\s*[<"]([^>"]+)[>"]', re.MULTILINE)
OBJECTS_MK = "qb64rust-same-objects: $(QBLIB) $(EXE_LIBS) $(QB_QBX_OBJ)\n"
# In WSL the repository is the Windows tree's, owned by another user as git sees it.
GIT = ["git", "-c", "safe.directory=*"]
# The Linux steps' entry (tools/check/steps.py, LINUX_SYNC and IN_COPY): sync this tree's Linux copy, then run a
# command there.
LINUX_SYNC = 'wsl --cd "$(pwd -W)" -e bash tools/linux/sync.sh'
IN_COPY = 'wsl --cd "$(pwd -W)" -e bash tools/linux/run.sh '


class Failed(Exception):
    """An error that ends the run with status 2."""


def toolchain_folder(qb64: Path) -> Path:
    """The C++ toolchain the compiler builds with: the first line of `qb64rust toolchain path`."""
    try:
        out = subprocess.run(
            [str(qb64), "toolchain", "path"], capture_output=True, text=True, timeout=60
        )
    except (OSError, subprocess.TimeoutExpired) as e:
        raise Failed(f"cannot run {qb64}: {e}") from e
    lines = out.stdout.splitlines()
    if out.returncode != 0 or not lines:
        raise Failed(f"{qb64} toolchain path: {out.stdout}{out.stderr}".strip())
    return Path(lines[0].strip())


def make_args(folder: Path) -> list[str]:
    """`make` and its toolchain arguments, as the driver passes them (toolchain_make_args in build.rs)."""
    if os.name == "nt":
        b = folder / "bin"
        make = b / "mingw32-make.exe"
        tools = {
            "CXX": b / "clang++.exe",
            "CC": b / "clang.exe",
            "AR": b / "llvm-ar.exe",
            "OBJCOPY": b / "llvm-objcopy.exe",
            "WINDRES": b / "windres.exe",
        }
        if not make.is_file() or not tools["CXX"].is_file():
            raise Failed(f"no toolchain in {folder}")
        return [str(make), "OS=win", "BITS=64", *(f"{k}={v}" for k, v in tools.items())]
    if not shutil.which("make") or not shutil.which("g++"):
        raise Failed("no make or g++ on PATH")
    return ["make", "OS=lnx", "BITS=64", "CXX=g++", "CC=gcc", "AR=ar", "OBJCOPY=objcopy"]


def base_tree(repo: Path, rev: str, work: Path) -> Path:
    """libqb at `rev`, written by `git archive` to `work/base/libqb`."""
    dest = work / "base"
    shutil.rmtree(dest, ignore_errors=True)
    dest.mkdir(parents=True)
    out = subprocess.run(
        [*GIT, "-C", str(repo), "archive", "--format=tar", rev, "libqb"], capture_output=True
    )
    if out.returncode != 0:
        raise Failed(f"git archive {rev}: {out.stderr.decode(errors='replace').strip()}")
    with tarfile.open(fileobj=io.BytesIO(out.stdout)) as tar:
        tar.extractall(dest, filter="data")
    return dest / "libqb"


def program_temp(qb64: Path, work: Path) -> Path:
    """The generated files of PROGRAM (`-z`), whose path the compiler prints, for `qbx.cpp`."""
    out = subprocess.run(
        [str(qb64), "-q", "-z", str(REPO / PROGRAM), "-o", str(work / "program.exe")],
        capture_output=True,
        text=True,
    )
    lines = out.stdout.splitlines()
    if out.returncode != 0 or not lines or not Path(lines[-1].strip()).is_dir():
        raise Failed(f"{qb64} -z {PROGRAM}: {out.stdout}{out.stderr}".strip())
    return Path(lines[-1].strip())


def program_folder(tree: Path, temp: Path, dest: Path) -> Path:
    """A build folder for `qbx.cpp` of `tree`: its `c/qbx.cpp` and the program's `temp` files beside it."""
    shutil.rmtree(dest, ignore_errors=True)
    (dest / "c").mkdir(parents=True)
    shutil.copyfile(tree / "internal" / "c" / "qbx.cpp", dest / "c" / "qbx.cpp")
    shutil.copytree(temp, dest / "temp")
    return dest


def commands(
    make: list[str], tree: Path, build: Path, features: list[str], work: Path
) -> dict[str, list[str]]:
    """Each unit `make -n -B` would compile in `tree`, by its path relative to the tree, and its command."""
    mk = work / "objects.mk"
    mk.write_text(OBJECTS_MK)
    out = subprocess.run(
        [
            *make[:1],
            "-n",
            "-B",
            "-C",
            str(tree),
            *make[1:],
            *features,
            f"EXE={(build / 'program.exe').as_posix()}",
            f"QB_QBX_SRC={(build / 'c' / 'qbx.cpp').as_posix()}",
            f"PATH_INTERNAL_TEMP={(build / 'temp').as_posix()}",
            "-f",
            "Makefile",
            "-f",
            mk.as_posix(),
            "qb64rust-same-objects",
        ],
        capture_output=True,
        text=True,
    )
    if out.returncode != 0:
        raise Failed(f"make -n in {tree}: {out.stdout}{out.stderr}".strip())
    return units_of(out.stdout, tree, build)


def units_of(text: str, tree: Path, build: Path) -> dict[str, list[str]]:
    """The compile commands of `make -n` output, by unit (see `commands`)."""
    units = {}
    for line in text.splitlines():
        words = [w.strip('"') for w in shlex.split(line, posix=False)]
        if "-c" not in words or "-o" not in words:
            continue
        output = words.index("-o")
        sources = [
            w for i, w in enumerate(words) if w.endswith(SOURCE_SUFFIXES) and i != output + 1
        ]
        if len(sources) != 1:
            continue
        unit = unit_name(sources[0], tree, build)
        # Without -MMD and -MP too: with no -o the compiler would write each unit's .d file into the tree.
        dropped = ("-c", "-MMD", "-MP")
        cmd = [w for i, w in enumerate(words) if w not in dropped and i not in (output, output + 1)]
        if unit == "qbx.cpp":
            # As the driver's program.mk adds it: qbx.cpp includes libqb's headers from the build folder.
            cmd.append(f"-I{(tree / 'internal' / 'c').as_posix()}")
        units[unit] = cmd
    return units


def libqb_command(make: list[str], tree: Path, features: list[str], work: Path) -> list[str]:
    """The command of `libqb.cpp`'s object for a program with `features`, with that program's DEPENDENCY_ macros
    put in: the command from `make -n -B`, its own DEPENDENCY_ macros (if any) replaced by those of CXXFLAGS."""
    mk = work / "flags.mk"
    mk.write_text(FLAGS_MK)
    build = work / "flags-program"
    out = subprocess.run(
        [
            *make[:1],
            "-n",
            "-B",
            "-C",
            str(tree),
            *make[1:],
            *features,
            f"EXE={(build / 'program.exe').as_posix()}",
            f"QB_QBX_SRC={(build / 'c' / 'qbx.cpp').as_posix()}",
            f"PATH_INTERNAL_TEMP={(build / 'temp').as_posix()}",
            "-f",
            "Makefile",
            "-f",
            mk.as_posix(),
            "qb64rust-flags-out",
        ],
        capture_output=True,
        text=True,
    )
    if out.returncode != 0:
        raise Failed(f"make -n in {tree}: {out.stdout}{out.stderr}".strip())
    flags = next(
        (line.split()[1:] for line in out.stdout.splitlines() if line.startswith("qb64rust-flags")),
        None,
    )
    cmd = units_of(out.stdout, tree, build).get("internal/c/libqb.cpp")
    if flags is None or cmd is None:
        raise Failed(f"make -n in {tree} named no command for libqb.cpp:\n{out.stdout}".strip())
    return [w for w in cmd if not w.startswith("-DDEPENDENCY_")] + flags


def own_lines(text: str, tree: Path) -> list[tuple[str, int, str]]:
    """The non-blank lines of preprocessed text that come from files of libqb's `tree`, not system headers, as
    (file relative to the tree, line, text), read from the line markers."""
    root = tree.resolve()
    lines = []
    name, number, own = "", 0, False
    for line in text.splitlines():
        if m := LINE_MARKER.match(line):
            path = Path(re.sub(r"\\(.)", r"\1", m.group(2)))
            path = (path if path.is_absolute() else tree / path).resolve()
            own = root in path.parents
            name = path.relative_to(root).as_posix() if own else ""
            number = int(m.group(1))
            continue
        if own and line.strip():
            lines.append((name, number, line.rstrip()))
        number += 1
    return lines


def flags_out(tree: Path, make: list[str], work: Path) -> str | None:
    """Where `libqb.cpp`'s text first differs between every flag and none, as `<file>:<line>: …`; None when it is
    the same."""
    texts = []
    for label, features, extra in (("on", FLAGS_ON, [GUI_PINNED]), ("off", [], [])):
        out = work / f"libqb-flags-{label}.i"
        cmd = libqb_command(make, tree, features, work) + extra
        run = subprocess.run([*cmd, "-E", "-o", str(out)], cwd=tree, capture_output=True, text=True)
        if run.returncode != 0:
            raise Failed(f"preprocessing in {tree}: {' '.join(cmd)}\n{run.stderr.strip()}")
        texts.append(own_lines(out.read_text(encoding="utf-8", errors="replace"), tree))
    on, off = texts
    if not on or not off:
        # No line markers matched the tree: comparing nothing would pass.
        raise Failed(f"preprocessing in {tree}: no line of libqb's own files in the text")
    for a, b in zip(on, off):
        if a != b:
            return f"{a[0]}:{a[1]}: with every flag {a[2][:120]!r}, with none {b[0]}:{b[1]} {b[2][:120]!r}"
    if len(on) == len(off):
        return None
    longer, label = (on, "every flag") if len(on) > len(off) else (off, "none")
    name, number, line = longer[min(len(on), len(off))]
    return f"{name}:{number}: only with {label}: {line[:120]!r}"


def unit_name(source: str, tree: Path, build: Path) -> str:
    """A unit's source as a path relative to its tree with `/`; the program's `qbx.cpp` as `qbx.cpp`."""
    p = Path(source)
    if p.is_absolute() and build in p.parents:
        return "qbx.cpp"
    return (p if not p.is_absolute() else p.relative_to(tree)).as_posix().replace("\\", "/")


def changed_files(repo: Path, rev: str) -> set[str]:
    """The files of libqb that differ between `rev` and the working tree, or are new there, relative to libqb."""
    names = set()
    for args in (
        ["diff", "--name-only", rev, "--", "libqb"],
        ["ls-files", "--others", "--exclude-standard", "--", "libqb"],
    ):
        out = subprocess.run([*GIT, "-C", str(repo), *args], capture_output=True, text=True)
        if out.returncode != 0:
            raise Failed(f"git {' '.join(args)}: {out.stderr.strip()}")
        names |= {n.removeprefix("libqb/") for n in out.stdout.split()}
    return names


def affected_names(tree: Path, changed: set[str]) -> set[str]:
    """The file names (without folders) of the changed files and of every file of `tree` that includes one of them,
    directly or through others."""
    includes: dict[str, set[str]] = {}
    for p in tree.rglob("*"):
        if p.is_file() and p.suffix.lower() in (
            *SOURCE_SUFFIXES,
            ".h",
            ".hpp",
            ".hh",
            ".inc",
            ".inl",
        ):
            for m in INCLUDE.finditer(p.read_bytes()):
                name = Path(m.group(1).decode(errors="replace")).name
                includes.setdefault(name, set()).add(p.name)
    names = {Path(c).name for c in changed}
    todo = list(names)
    while todo:
        for includer in includes.get(todo.pop(), ()):
            if includer not in names:
                names.add(includer)
                todo.append(includer)
    return names


def preprocess(cmd: list[str], cwd: Path, out: Path) -> list[str]:
    """The unit's text through the preprocessor, without blank lines and trailing spaces."""
    run = subprocess.run([*cmd, *FIXED, "-o", str(out)], cwd=cwd, capture_output=True, text=True)
    if run.returncode != 0:
        raise Failed(f"preprocessing in {cwd}: {' '.join(cmd)}\n{run.stderr.strip()}")
    text = out.read_text(encoding="utf-8", errors="replace")
    return [line.rstrip() for line in text.splitlines() if line.strip()]


def first_difference(a: list[str], b: list[str]) -> str:
    """Where two texts first differ: the line number (of the texts without blank lines) and both lines."""
    for i, (x, y) in enumerate(zip(a, b), 1):
        if x != y:
            return f"line {i}: before {x[:120]!r}, after {y[:120]!r}"
    i = min(len(a), len(b)) + 1
    return f"line {i}: {'before ends' if len(a) < len(b) else 'after ends'}"


def compare(
    base: Path, tree: Path, make: list[str], temp: Path, work: Path, changed: set[str]
) -> list[str]:
    """The differences between the two trees' units, one line each; empty when they are the same."""
    builds = {
        side: program_folder(t, temp, work / f"{side}-program")
        for side, t in (("base", base), ("work", tree))
    }
    affected = affected_names(tree, changed) | affected_names(base, changed)
    differences = []
    jobs = []
    for label, features in (("features off", []), ("features on", FEATURES)):
        before = commands(make, base, builds["base"], features, work)
        after = commands(make, tree, builds["work"], features, work)
        for unit in sorted(before.keys() | after.keys()):
            if unit not in after:
                differences.append(f"{unit} ({label}): gone")
            elif unit not in before:
                differences.append(f"{unit} ({label}): new")
            else:
                same_command = normal(before[unit], base, builds["base"]) == normal(
                    after[unit], tree, builds["work"]
                )
                if not same_command or Path(unit).name in affected or unit in changed:
                    jobs.append((unit, label, before[unit], after[unit]))
    out = work / "text"
    out.mkdir(exist_ok=True)

    def one(n: int, job: tuple[str, str, list[str], list[str]]) -> str | None:
        """The difference of one unit, or None."""
        unit, label, cmd_before, cmd_after = job
        a = preprocess(cmd_before, base, out / f"{n}-base.i")
        b = preprocess(cmd_after, tree, out / f"{n}-work.i")
        return None if a == b else f"{unit} ({label}): {first_difference(a, b)}"

    with concurrent.futures.ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        for result in pool.map(one, range(len(jobs)), jobs):
            if result:
                differences.append(result)
    return differences


def normal(cmd: list[str], tree: Path, build: Path) -> list[str]:
    """A command with its tree's and build folder's paths taken out, to compare two trees' commands."""
    roots = [(build.as_posix(), "<build>"), (tree.as_posix(), "<tree>")]
    words = []
    for w in cmd:
        w = w.replace("\\", "/")
        for path, name in roots:
            w = w.replace(path, name)
        words.append(w)
    return words


def git_bash() -> str:
    """Git's bash, which the Linux steps' commands need (`pwd -W`): on Windows the PATH's `bash` is WSL's. Found as
    tools/check/check.py's `bash` finds it, from `git --exec-path`."""
    exec_path = subprocess.run(
        ["git", "--exec-path"], capture_output=True, text=True
    ).stdout.strip()
    parents = Path(exec_path).parents if exec_path else []
    for rel in ("bin/bash.exe", "usr/bin/bash.exe"):
        if len(parents) > 2 and (parents[2] / rel).is_file():
            return str(parents[2] / rel)
    raise Failed("no Git bash found (git --exec-path)")


def in_linux(base: str) -> int:
    """Runs the check in WSL, in this tree's Linux copy (synced first), where the preprocessor sees the Linux side
    of libqb's platform code. git runs on the Windows tree, which the copy has no history of."""
    try:
        bash = git_bash()
    except Failed as e:
        print(f"same.py: {e}", file=sys.stderr)
        return 2
    sync = subprocess.run([bash, "-c", LINUX_SYNC], cwd=REPO)
    if sync.returncode != 0:
        print("same.py: the sync of the Linux copy failed", file=sys.stderr)
        return 2
    command = (
        'cargo build --release --locked -q && python3 tools/libqb/same.py --git "$QB64RUST_TREE" '
        f"--qb64 target/release/qb64rust --base {shlex.quote(base)}"
    )
    return subprocess.run([bash, "-c", f"{IN_COPY}{shlex.quote(command)}"], cwd=REPO).returncode


def main(argv: list[str] | None = None) -> int:
    """Runs the check; returns the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n", maxsplit=1)[0])
    parser.add_argument(
        "--base", default="HEAD", help="the commit or tree to compare with (default HEAD)"
    )
    parser.add_argument(
        "--toolchain", type=Path, help="the C++ toolchain's folder (default: the compiler's)"
    )
    parser.add_argument(
        "--qb64", type=Path, help="the compiler (default: target/release, else target/debug)"
    )
    parser.add_argument(
        "--linux",
        action="store_true",
        help="run in WSL, in the Linux copy the check's Linux steps use",
    )
    parser.add_argument(
        "--git", type=Path, help="the repository git reads (default: the tree's own)"
    )
    parser.add_argument(
        "--flags-out",
        action="store_true",
        help="check instead that libqb.cpp's text is the same with every program flag and with none",
    )
    parser.add_argument("--repo", type=Path, default=REPO, help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    if args.linux:
        return in_linux(args.base)
    exe = "qb64rust.exe" if os.name == "nt" else "qb64rust"
    qb64 = args.qb64 or next(
        (p for p in (REPO / "target" / d / exe for d in ("release", "debug")) if p.is_file()), None
    )
    args.repo = args.repo.resolve()
    work = args.repo / "target" / "libqb-same"
    try:
        if qb64 is None:
            raise Failed(
                "no qb64rust build in target/release or target/debug; give one with --qb64"
            )
        make = make_args(args.toolchain or toolchain_folder(qb64))
        work.mkdir(parents=True, exist_ok=True)
        if args.flags_out:
            difference = flags_out(args.repo / "libqb", make, work)
            print(
                f"libqb.cpp depends on the program's flags: {difference}" if difference else "same"
            )
            return 1 if difference else 0
        git_dir = args.git or args.repo
        base = base_tree(git_dir, args.base, work)
        temp = program_temp(qb64, work)
        changed = changed_files(git_dir, args.base)
        differences = compare(base, args.repo / "libqb", make, temp, work, changed)
    except Failed as e:
        print(f"same.py: {e}", file=sys.stderr)
        return 2
    if not differences:
        print("same")
        return 0
    for d in differences:
        print(d)
    return 1


if __name__ == "__main__":
    sys.exit(main())

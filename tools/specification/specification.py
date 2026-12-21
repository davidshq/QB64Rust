"""The language specification's tool (tools/specification/README.md; OpenSpec change language-specification).

    python tools/specification/specification.py render     # refresh the grammar in the chapters, and the lists
    python tools/specification/specification.py --check    # fail when anything is out of date or wrong

The specification is in docs/specification/. Its grammar has one home, grammar.md, and each chapter shows the
productions of its sections in a block that `render` writes (design D2). Its rules are list items with a `src:` and
a `test:` comment (design D7); `--check` holds them to their sources and tests, and to the form of a section.
"""

from __future__ import annotations

import argparse
import re
import sys
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "reference"))
# check_src, the requirements and the divergence rows, as the reference reads them
import reference

SPEC = Path("docs/specification")
GRAMMAR = SPEC / "grammar.md"
README = SPEC / "README.md"
RETIRED = SPEC / "retired.md"


@dataclass(frozen=True)
class Chapter:
    """One of the 14 planned chapters: its number, the first part of its rules' names, its file and title."""

    number: int
    word: str
    file: str
    title: str


# The plan of `studies\67` §5. A chapter is written when its file exists.
CHAPTERS = (
    Chapter(1, "notation", "01-notation.md", "Notation, conformance, editions"),
    Chapter(2, "source", "02-source-text.md", "Source text, lines, tokens, names"),
    Chapter(3, "meta", "03-metacommands.md", "Metacommands and conditional compilation"),
    Chapter(4, "type", "04-types.md", "Types and values"),
    Chapter(5, "decl", "05-declarations.md", "Declarations and scope"),
    Chapter(6, "conv", "06-conversions.md", "Conversions"),
    Chapter(7, "expr", "07-expressions.md", "Expressions"),
    Chapter(8, "const", "08-constant-expressions.md", "Constant expressions"),
    Chapter(9, "assign", "09-assignment.md", "Assignment"),
    Chapter(10, "flow", "10-control-flow.md", "Control flow"),
    Chapter(11, "proc", "11-procedures.md", "Procedures"),
    Chapter(12, "array", "12-arrays-records-lists-maps.md", "Arrays, records, lists and maps"),
    Chapter(13, "module", "13-modules.md", "Modules"),
    Chapter(14, "error", "14-run-time-errors.md", "Run-time errors"),
)

# The headings a section may use, in this order (spec testing/language-specification, "The form of a section").
# Appendix B, written by hand: it names rules, and holds none of its own.
APPENDIX = "appendix-qb64pe.md"

HEADINGS = ("Syntax", "Examples", "Semantics", "Exceptions", "Not fixed", "Remarks")
# The headings under which no rule may stand.
NO_RULES = ("Examples", "Remarks")

RULE_ITEM = re.compile(r"^- `([A-Za-z0-9_]+(?:\.[A-Za-z0-9_]+)+)`")
RULE_NAME = re.compile(r"^([a-z]+)\.([a-z]+)\.([1-9][0-9]*)$")
NAMED = re.compile(r"`([a-z]+)(\.[a-z]+\.[1-9][0-9]*)`")
COMMENT = re.compile(r"\s*<!--.*?-->", re.DOTALL)
OPEN_MARK = re.compile(r"^(- `[^`]+`)(?: \(open: [^)]*\))?")
SRC = re.compile(r"<!-- src: (.*?) -->", re.DOTALL)
TEST = re.compile(r"<!-- test: (.*?) -->", re.DOTALL)
OPEN = re.compile(r"<!-- open: (.*?) -->")
GRAMMAR_BLOCK = re.compile(
    r"(<!-- grammar: ([A-Za-z0-9_ ]+) -->\n)(.*?)(<!-- end grammar -->)", re.DOTALL
)
GENERATED = re.compile(
    r"(<!-- begin generated: ([a-z]+) -->\n)(.*?)(<!-- end generated -->)", re.DOTALL
)
PRODUCTION = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*)\s*=")


@dataclass
class Rule:
    """A numbered rule: its name, the file and heading it stands under, its sources, tests and open mark."""

    name: str
    file: str
    line: int
    heading: str | None
    text: str
    sources: list[str] = field(default_factory=list)
    tests: list[str] = field(default_factory=list)
    open: str | None = None


def chapter_files(folder: Path) -> list[Path]:
    """The chapters that are written, in order."""
    return [folder / c.file for c in CHAPTERS if (folder / c.file).is_file()]


def productions(grammar: str) -> tuple[dict[str, str], list[str]]:
    """The productions of grammar.md, by name, each as its lines of text; and the names defined twice. A production
    starts at the start of a line inside an `ebnf` block, and its lines that follow are indented."""
    out: dict[str, str] = {}
    twice = []
    in_block = False
    current: list[str] | None = None
    name = ""
    for line in grammar.splitlines():
        if line.startswith("```"):
            if current is not None:
                out[name] = "\n".join(current)
                current = None
            in_block = line.strip() == "```ebnf"
            continue
        if not in_block:
            continue
        m = PRODUCTION.match(line)
        if m:
            if current is not None:
                out[name] = "\n".join(current)
            name = m.group(1)
            if name in out:
                twice.append(name)
            current = [line.rstrip()]
        elif current is not None and line.startswith((" ", "\t")) and line.strip():
            current.append(line.rstrip())
        elif current is not None:
            out[name] = "\n".join(current)
            current = None
    if current is not None:
        out[name] = "\n".join(current)
    return out, twice


def grammar_block(names: list[str], prods: dict[str, str]) -> str:
    """The text of a chapter's block that shows the productions `names`."""
    return "```ebnf\n" + "\n".join(prods.get(n, f"(no production {n})") for n in names) + "\n```\n"


def rules_of(name: str, text: str) -> list[Rule]:
    """The rules of one page: each list item whose first code span is a dotted name, with the comments of its
    lines."""
    out = []
    heading = None
    lines = text.splitlines()
    fence = False
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("```"):
            fence = not fence
        if fence:
            i += 1
            continue
        if line.startswith("### "):
            heading = line[4:].strip()
        elif line.startswith("## "):
            heading = None
        m = RULE_ITEM.match(line)
        if m:
            body = [line]
            j = i + 1
            while j < len(lines) and lines[j].startswith("  ") and lines[j].strip():
                body.append(lines[j])
                j += 1
            whole = "\n".join(body)
            rule = Rule(m.group(1), name, i + 1, heading, whole)
            for s in SRC.findall(whole):
                rule.sources += [x.strip() for x in s.split(";") if x.strip()]
            for t in TEST.findall(whole):
                rule.tests += [x.strip() for x in t.split(";") if x.strip()]
            opened = OPEN.findall(whole)
            rule.open = opened[0].strip() if opened else None
            out.append(rule)
            i = j
            continue
        i += 1
    return out


def mark_open(text: str) -> str:
    """Writes `(open: Q7)` after the name of each rule marked open by a comment, and removes it from the others."""
    lines = text.splitlines(keepends=True)
    out = []
    i = 0
    while i < len(lines):
        line = lines[i]
        if RULE_ITEM.match(line):
            j = i + 1
            while j < len(lines) and lines[j].startswith("  ") and lines[j].strip():
                j += 1
            opened = OPEN.findall("".join(lines[i:j]))
            mark = f" (open: {opened[0].strip()})" if opened else ""
            out.append(OPEN_MARK.sub(lambda m, mark=mark: m.group(1) + mark, line, count=1))
            out.extend(lines[i + 1 : j])
            i = j
            continue
        out.append(line)
        i += 1
    return "".join(out)


def chapters_list(folder: Path) -> str:
    """The first page's table of the chapters: each one linked when it is written."""
    rows = ["| | Chapter | State |", "|---|---|---|"]
    for c in CHAPTERS:
        if (folder / c.file).is_file():
            rows.append(f"| {c.number} | [{c.title}]({c.file}) | written |")
        else:
            rows.append(f"| {c.number} | {c.title} | planned, not written |")
    rows.append("| A | [The grammar](grammar.md) | the whole core language |")
    if (folder / APPENDIX).is_file():
        rows.append(f"| B | [Where the edition `qb64pe` differs]({APPENDIX}) | written |")
    rows.append("| C | What is not fixed | the list below |")
    return "\n".join(rows) + "\n"


def not_fixed_list(rules: list[Rule]) -> str:
    """The first page's list of the rules that stand under Not fixed, with their text (appendix C)."""
    found = [r for r in rules if r.heading == "Not fixed"]
    if not found:
        return "Everything is fixed.\n"
    out = []
    for r in found:
        text = OPEN_MARK.sub("", COMMENT.sub("", r.text), count=1)
        out.append(f"- `{r.name}`, in [{r.file}]({r.file}): {' '.join(text.split())}\n")
    return "".join(out)


def unknown_names(name: str, text: str, rules: list[Rule]) -> list[str]:
    """The rules that a page's text names and that no chapter holds."""
    words = {c.word for c in CHAPTERS}
    known = {r.name for r in rules}
    return [
        f"{name}: names rule {w}{rest}, which no chapter holds"
        for w, rest in NAMED.findall(text)
        if w in words and w + rest not in known
    ]


def open_list(rules: list[Rule]) -> str:
    """The first page's list of the open rules, by question."""
    marked = [r for r in rules if r.open]
    if not marked:
        return "No rule is open.\n"
    return "".join(
        f"- `{r.name}` (open: {r.open}), in [{r.file}]({r.file})\n"
        for r in sorted(marked, key=lambda r: (question_key(r.open or ""), r.name))
    )


def question_key(q: str) -> tuple[int, str]:
    """Sorts Q2 before Q10."""
    m = re.match(r"Q(\d+)", q)
    return (int(m.group(1)) if m else 999, q)


def refresh_chapter(text: str, prods: dict[str, str]) -> str:
    """A chapter with its grammar blocks written from grammar.md and its open marks written."""

    def one(m: re.Match) -> str:
        """One grammar block, written again."""
        return m.group(1) + grammar_block(m.group(2).split(), prods) + m.group(4)

    return mark_open(GRAMMAR_BLOCK.sub(one, text))


def refresh_readme(text: str, folder: Path, rules: list[Rule]) -> str:
    """The first page with its lists written."""

    def one(m: re.Match) -> str:
        """One generated list, written again."""
        kind = m.group(2)
        if kind == "chapters":
            body = chapters_list(folder)
        elif kind == "open":
            body = open_list(rules)
        elif kind == "notfixed":
            body = not_fixed_list(rules)
        else:
            return m.group(0)
        return m.group(1) + body + m.group(4)

    return GENERATED.sub(one, text)


def headings_problems(name: str, text: str) -> list[str]:
    """The headings of a chapter's sections that are unknown, or out of order."""
    problems = []
    fence = False
    last = -1
    for line in text.splitlines():
        if line.startswith("```"):
            fence = not fence
        if fence:
            continue
        if line.startswith("## "):
            last = -1
        elif line.startswith("#### "):
            problems.append(f"{name}: a heading below a section's parts: {line.strip()!r}")
        elif line.startswith("### "):
            h = line[4:].strip()
            if h not in HEADINGS:
                problems.append(
                    f"{name}: unknown heading {h!r}; a section uses {', '.join(HEADINGS)}"
                )
            elif HEADINGS.index(h) <= last:
                problems.append(f"{name}: heading {h!r} out of order")
            else:
                last = HEADINGS.index(h)
    return problems


def retired_names(text: str) -> list[str]:
    """The names listed in retired.md."""
    return [m.group(1) for m in (RULE_ITEM.match(line) for line in text.splitlines()) if m]


def test_problem(item: str, exists: Callable[[str], bool]) -> str | None:
    """None when a test a rule names exists, else why not."""
    path = item.replace("\\", "/")
    if exists(path) or exists(path + ".bas"):
        return None
    return f"no test {item}"


def rule_problems(
    rules: list[Rule],
    retired: list[str],
    chapter_word: dict[str, str],
    requirements,
    rows,
    exists: Callable[[str], bool],
) -> list[str]:
    """What is wrong with the rules: names used twice, retired or of the wrong form; missing or unknown sources and
    tests; rules where no rule may stand."""
    problems = []
    seen: dict[str, Rule] = {}
    for r in rules:
        where = f"{r.file}:{r.line}: rule {r.name}"
        m = RULE_NAME.match(r.name)
        if not m:
            problems.append(f"{where}: a name is <chapter>.<section>.<number>, such as expr.prec.2")
        elif r.file in chapter_word and m.group(1) != chapter_word[r.file]:
            problems.append(f"{where}: a rule of this chapter starts with {chapter_word[r.file]}.")
        if r.name in seen:
            other = seen[r.name]
            problems.append(f"{where}: the name is used already, at {other.file}:{other.line}")
        seen.setdefault(r.name, r)
        if r.name in retired:
            problems.append(f"{where}: the name is retired (retired.md)")
        if r.heading in NO_RULES:
            problems.append(f"{where}: no rule may stand under {r.heading}")
        if not r.sources:
            problems.append(f"{where}: names no source")
        for s in r.sources:
            if re.search(r":\d+(-\d+)?$", s):
                problems.append(f"{where}: name the file without line numbers: {s}")
                continue
            why = reference.check_src(s, requirements, rows)
            if why:
                problems.append(f"{where}: {why}")
        if not r.tests:
            problems.append(f"{where}: names no test; write <!-- test: none --> if it has none")
        for t in r.tests:
            if t == "none":
                if len(r.tests) > 1:
                    problems.append(f"{where}: `none` and a test")
                continue
            why = test_problem(t, exists)
            if why:
                problems.append(f"{where}: {why}")
    return problems


def check_pages(
    pages: dict[str, str],
    grammar: str,
    retired: str,
    folder: Path,
    requirements,
    rows,
    exists: Callable[[str], bool],
) -> tuple[list[str], list[Rule]]:
    """Every problem of the specification's pages, and their rules. `pages` maps a chapter's file name to its text,
    and holds README.md too."""
    problems = []
    prods, twice = productions(grammar)
    for n in twice:
        problems.append(f"grammar.md: production {n} is defined twice")
    chapter_word = {c.file: c.word for c in CHAPTERS}
    rules: list[Rule] = []
    for name, text in pages.items():
        if name in ("README.md", APPENDIX):
            continue
        if name not in chapter_word:
            problems.append(f"{name}: no chapter of the plan has this file name")
            continue
        problems += headings_problems(name, text)
        for m in GRAMMAR_BLOCK.finditer(text):
            for n in m.group(2).split():
                if n not in prods:
                    problems.append(
                        f"{name}: shows production {n}, which grammar.md does not define"
                    )
        if refresh_chapter(text, prods) != text:
            problems.append(
                f"{name}: its grammar or its open marks differ from grammar.md (run render)"
            )
        rules += rules_of(name, text)
        problems += [
            f"{name}: a link leads nowhere: {t}" for t in reference.dead_links(folder / name, text)
        ]
    problems += rule_problems(
        rules, retired_names(retired), chapter_word, requirements, rows, exists
    )
    for name, text in pages.items():
        problems += unknown_names(name, text, rules)
    if APPENDIX in pages:
        problems += [
            f"{APPENDIX}: a link leads nowhere: {t}"
            for t in reference.dead_links(folder / APPENDIX, pages[APPENDIX])
        ]
    readme = pages.get("README.md")
    if readme is None:
        problems.append("README.md: missing")
    else:
        if refresh_readme(readme, folder, rules) != readme:
            problems.append(
                "README.md: its list of chapters, of open rules or of what is not fixed is out of date (run render)"
            )
        problems += [
            f"README.md: a link leads nowhere: {t}"
            for t in reference.dead_links(folder / "README.md", readme)
        ]
    return problems, rules


def divergence_rows() -> set[str]:
    """The rows of the two divergence lists, which a `src:` may name."""
    return {
        m
        for path in reference.DIVERGENCES
        for m in re.findall(r"^\| ([DQ]-\d{3}) \|", reference.read(path), re.MULTILINE)
    }


def read_pages(folder: Path) -> dict[str, str]:
    """The first page, the written chapters and appendix B, by file name."""
    pages = {p.name: p.read_text(encoding="utf-8") for p in chapter_files(folder)}
    for name in (APPENDIX, "README.md"):
        if (folder / name).is_file():
            pages[name] = (folder / name).read_text(encoding="utf-8")
    return pages


def repo_exists(path: str) -> bool:
    """Whether a repo-relative path exists."""
    return (REPO / path).exists()


def check() -> tuple[list[str], list[Rule]]:
    """Every problem of the specification in the repository, and its rules."""
    folder = REPO / SPEC
    retired = (REPO / RETIRED).read_text(encoding="utf-8") if (REPO / RETIRED).is_file() else ""
    return check_pages(
        read_pages(folder),
        (REPO / GRAMMAR).read_text(encoding="utf-8"),
        retired,
        folder,
        reference.source_requirements(),
        divergence_rows(),
        repo_exists,
    )


def render() -> list[str]:
    """Refreshes the grammar blocks and open marks of the chapters, then the first page's lists. Returns the
    chapters' files that changed."""
    folder = REPO / SPEC
    prods, _ = productions((REPO / GRAMMAR).read_text(encoding="utf-8"))
    changed = []
    rules: list[Rule] = []
    for path in chapter_files(folder):
        text = path.read_text(encoding="utf-8")
        new = refresh_chapter(text, prods)
        if new != text:
            path.write_text(new, encoding="utf-8", newline="\n")
            changed.append(path.name)
        rules += rules_of(path.name, new)
    readme = folder / "README.md"
    text = readme.read_text(encoding="utf-8")
    new = refresh_readme(text, folder, rules)
    if new != text:
        readme.write_text(new, encoding="utf-8", newline="\n")
        changed.append(readme.name)
    return changed


def main(argv: list[str] | None = None) -> int:
    """Runs `render`, or with `--check` reports every problem and the counts of rules; returns 1 when there are
    problems."""
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("command", nargs="?", choices=("render",))
    ap.add_argument(
        "--check", action="store_true", help="write nothing; exit 1 when anything is wrong"
    )
    args = ap.parse_args(argv)
    if args.check:
        problems, rules = check()
        for p in problems:
            print(p)
        untested = sum(1 for r in rules if r.tests == ["none"])
        opened = sum(1 for r in rules if r.open)
        print(
            f"specification: {len(rules)} rules, {untested} without a test, {opened} open; "
            f"{len(problems)} problems"
        )
        return 1 if problems else 0
    if args.command == "render":
        for name in render():
            print(f"wrote {SPEC.as_posix()}/{name}")
        return 0
    ap.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())

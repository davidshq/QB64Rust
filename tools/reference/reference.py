"""The language reference's tool (tools/reference/README.md; OpenSpec change language-reference; studies/49).

    python tools/reference/reference.py inventory              # write docs/reference/inventory.json
    python tools/reference/reference.py evidence <WORD>        # what the repository knows about one word
    python tools/reference/reference.py skeleton <WORD>        # write the word's page with its generated blocks
    python tools/reference/reference.py render [--compiler <qb64rust>]   # refresh generated blocks and files
    python tools/reference/reference.py --check [--compiler <qb64rust>]  # fail when anything is out of date
    python tools/reference/reference.py overlap [--wiki <folder>]        # compare the pages with the wiki cache

The pages are written from the repository's own sources, never from memory (studies/49 §2). This tool lists the
words, gathers a word's sources, fills the parts of a page that come from data, and checks the rest.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import functools
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
REF = Path("docs/reference")
ENTRIES = REF / "entries"
CHAPTERS = REF / "chapters"
EXAMPLES = Path("tests/reference/examples")
# The guide beside the reference (OpenSpec change guide-cookbook): its pages, and each recipe's program.
GUIDE = Path("docs/guide")
RECIPES = Path("tests/guide/recipes")
# The guide's tutorial (OpenSpec change guide-tutorial): each chapter's programs.
TUTORIAL = Path("tests/guide/tutorial")
# The guide's topic guides (OpenSpec change guide-topics): their programs, written for the edition `next`, and
# their transcripts.
TOPICS = Path("tests/guide/topics")
# Each page's first sentence and each word's page, for the language server's hover.
HELP_TABLE = Path("crates/lsp/src/help_table.rs")
AVAILABILITY = Path("tests/reference/availability.json")
INVENTORY = REF / "inventory.json"
WORDS_TOML = Path("tools/reference/words.toml")
BUILTINS = Path("tools/builtins/builtins.json")
KEYWORDS_RS = Path("crates/syntax/src/parser/keywords.rs")
WORDS_RS = Path("crates/format/src/words.rs")
GRAMMAR = Path("vscode/syntaxes/qb64rust.tmLanguage.json")
SPECS = Path("openspec/specs")
# The specs a page may cite besides `language/*`: the others are about tools and tests, not the language.
# `compiler/wasm-target` (OpenSpec change wasm-console): the chapter on the wasm target, which says what a program
# may use there.
# `compiler/extensions` (OpenSpec change extensions-switch-enum): the switch that turns the language extensions on.
# `compiler/editions` (OpenSpec change edition-next): the edition, which names the language a project is written in.
LANGUAGE_SPECS = (
    "compiler/pipeline",
    "compiler/fixes",
    "compiler/lints",
    "compiler/wasm-target",
    "compiler/extensions",
    "compiler/editions",
)
CALLSITE = Path("tests/callsite")
DIVERGENCES = (
    Path("docs/divergences/DIVERGENCES-QB64PE.md"),
    Path("docs/divergences/DIVERGENCES-QB45.md"),
)
SOMEDAY_DIR = Path("docs/todo/someday")
SOMEDAY_DEFERRED = SOMEDAY_DIR / "qb64pe-features.md"
VERIFICATION_README = Path("verification/README.md")
# The recorded programs searched for a word, by folder (recursively for the corpus).
PROGRAM_DIRS = (
    Path("verification"),
    Path("verification/qb45"),
    Path("tests/corpus"),
    Path("tests/differential"),
    Path("tests/upstream"),
    # The built-ins that act on the desktop, the clipboard or the console, run in the test VM (tests/sandbox/README.md).
    Path("tests/sandbox"),
)
WIKI = Path("tools/wiki/cache/pages")

# The headings of an entry page, in order; the required ones are marked True.
HEADINGS = (
    ("Syntax", True),
    ("Arguments", False),
    ("Result", False),
    ("Behavior", True),
    ("Errors", False),
    ("Differences", False),
    # The page of SUB _GL only: the table render writes from crates/sema/src/gl_table.rs.
    ("The OpenGL routines", False),
    ("Availability", True),
    ("Example", False),
    ("See also", True),
)
# The sections whose every paragraph and list item names its source.
SOURCED = ("Behavior", "Errors")
# The grammar's hand-written lists of the language's own words (vscode/DEVELOPMENT.md, "Grammar").
GRAMMAR_SCOPES = (
    "keyword.control.qb64rust",
    "storage.modifier.qb64rust",
    "storage.type.qb64rust",
    "keyword.operator.word.qb64rust",
)
TOKEN = re.compile(r"\$?_?[A-Za-z][A-Za-z0-9_]*\$?")
CODE_SPAN = re.compile(r"`([^`\n]+)`")
BEGIN = re.compile(r"<!-- begin generated: ([a-z]+(?::[A-Za-z0-9_.-]+)?) -->")
END_MARK = "<!-- end generated -->"
SRC = re.compile(r"<!-- src: (.*?) -->", re.DOTALL)
PROBE = re.compile(r"<!-- probe: (.*?) -->")
EXAMPLE_ID = re.compile(r"^[a-z0-9_-]+_[0-9]+$")


def read(path: Path) -> str:
    """The text of a file of the repository."""
    return (REPO / path).read_text(encoding="utf-8", errors="replace")


def rel(path: Path) -> str:
    """A repository path as the documents write it: backslashes, as in the rest of docs/."""
    return path.as_posix().replace("/", "\\")


# ---------------------------------------------------------------------------------------------------------------
# Words and pages


def page_name(word: str) -> str:
    """The page file of a word, without `.md`: lower case, a leading `$` as `meta-`, a trailing `$` as `-str`, a
    blank as `-` (studies/49 §4)."""
    w = word.lower()
    if w.startswith("$"):
        w = "meta-" + w[1:]
    if w.endswith("$"):
        w = w[:-1] + "-str"
    return w.replace(" ", "-")


@dataclass
class Word:
    """A word of the language: its kinds, the sources that name it, its page, and the batch and area
    of pages it belongs to."""

    word: str
    kinds: list[str] = field(default_factory=list)  # function, statement, keyword, metacommand
    sources: list[str] = field(default_factory=list)  # builtins, keywords.rs, words.rs, grammar
    page: str = ""
    batch: int = 0
    area: str = ""

    def as_json(self) -> dict:
        """The word as an entry of inventory.json."""
        return {
            "word": self.word,
            "kinds": self.kinds,
            "sources": self.sources,
            "page": self.page,
            "batch": self.batch,
            "area": self.area,
        }


def builtin_word(entry: dict) -> str:
    """The word of a built-in table entry: its name in upper case with its required suffix."""
    return entry["name"].upper() + (entry.get("musthave") or "")


@functools.cache
def load_builtins() -> dict:
    """The built-in table, builtins.json."""
    return json.loads(read(BUILTINS))


def keywords_rs() -> list[str]:
    """The keywords of the parser's KEYWORDS list."""
    text = read(KEYWORDS_RS)
    body = text[text.index("const KEYWORDS") :]
    body = body[: body.index("];")]
    return re.findall(r'"([^"]+)"', body)


def words_rs() -> list[str]:
    """The upper-case words of the formatter's spellings: metacommands kept whole (`$INCLUDE`), and the words of a
    spelling of several (`END IF`) one by one. A metacommand's argument (`:ON`, `:'`) is dropped."""
    out = []
    for upper in re.findall(r'\("([^"]+)", "', read(WORDS_RS)):
        if upper.startswith("$"):
            out.append(upper.split(":")[0])
        else:
            out.extend(TOKEN.findall(upper))
    return out


def grammar_words() -> list[str]:
    """The words of the VS Code grammar's keyword lists."""
    grammar = json.loads(read(GRAMMAR))
    out: list[str] = []

    def walk(node):
        if isinstance(node, dict):
            if node.get("name") in GRAMMAR_SCOPES and "match" in node:
                m = re.search(r"\(\?:([^)]*)\)", node["match"])
                if m:
                    out.extend(m.group(1).split("|"))
            for v in node.values():
                walk(v)
        elif isinstance(node, list):
            for v in node:
                walk(v)

    walk(grammar)
    return out


@functools.cache
def load_words_toml() -> dict:
    """The tool's table of words, pages and batches."""
    return tomllib.loads(read(WORDS_TOML))


def spec_name(path: Path) -> str:
    """`language/data-read` for `openspec/specs/language/data-read/spec.md`."""
    return path.parent.relative_to(REPO / SPECS).as_posix()


@dataclass
class Requirement:
    """A requirement of a language spec, with the words that its heading, its text and its whole
    body name in code spans."""

    spec: str
    heading: str
    text: str  # the whole requirement, scenarios included
    heading_words: set[str]  # words of its heading, in code spans or in capitals
    body_words: set[str]  # words in code spans of the requirement's text before its scenarios
    words: set[str]  # words in code spans anywhere in it


def words_in(code: str, capitals: bool = False) -> set[str]:
    """The upper-case words of a piece of code, a compound of words.toml (`LINE INPUT`) taken as one word. With
    `capitals`, only words written in capitals count: a spec writes BASIC's words so, and a placeholder (`RUN
    line`) in lower case."""
    tokens = [t.upper() if not capitals or t == t.upper() else "" for t in TOKEN.findall(code)]
    compounds = compound_words()
    out = set()
    i = 0
    while i < len(tokens):
        pair = f"{tokens[i]} {tokens[i + 1]}" if i + 1 < len(tokens) else ""
        if pair in compounds:
            out.add(pair)
            i += 2
        else:
            out.add(tokens[i])
            i += 1
    out.discard("")
    return out


@functools.cache
def compound_words() -> frozenset[str]:
    """The words of several parts that the table lists as one word, in upper case."""
    return frozenset(w.upper() for w in load_words_toml().get("compounds", []))


def code_words(text: str) -> set[str]:
    """The words in the code spans of the text."""
    return {w for span in CODE_SPAN.findall(text) for w in words_in(span, capitals=True)}


@functools.cache
def load_requirements() -> tuple[Requirement, ...]:
    """The requirements of the language specs."""
    out = []
    for path in sorted((REPO / SPECS).glob("*/*/spec.md")):
        name = spec_name(path)
        if not (name.startswith("language/") or name in LANGUAGE_SPECS):
            continue
        parts = re.split(
            r"^### Requirement: ", path.read_text(encoding="utf-8"), flags=re.MULTILINE
        )
        for part in parts[1:]:
            heading, _, rest = part.partition("\n")
            rest = re.split(r"^## ", rest, flags=re.MULTILINE)[0]
            body = rest.split("#### Scenario")[0]
            heading = heading.strip()
            capitals = {t for t in TOKEN.findall(heading) if t.upper() == t and len(t) > 1}
            out.append(
                Requirement(
                    name,
                    heading,
                    rest.strip(),
                    code_words(heading) | capitals,
                    code_words(body),
                    code_words(rest),
                )
            )
    return tuple(out)


@functools.cache
def source_requirements() -> frozenset[tuple[str, str]]:
    """Every requirement of every spec, as (spec, heading): what a `src:` comment may cite. `evidence` reads
    only the language specs (`load_requirements`); a page may also cite a tool's spec for what the tool does."""
    out = set()
    for path in sorted((REPO / SPECS).glob("*/*/spec.md")):
        name = spec_name(path)
        for heading in re.findall(
            r"^### Requirement: (.+)$", path.read_text(encoding="utf-8"), flags=re.MULTILINE
        ):
            out.add((name, heading.strip()))
    return frozenset(out)


def inventory() -> dict[str, Word]:
    """Every word that needs a page or is covered on one (studies/49 §5 item 1)."""
    table = load_words_toml()
    skip = {w.upper() for w in table.get("skip", {})}
    words: dict[str, Word] = {}

    def add(word: str, kind: str, source: str):
        word = word.upper()
        if word in skip:
            return
        w = words.setdefault(word, Word(word))
        if kind and kind not in w.kinds:
            w.kinds.append(kind)
        if source not in w.sources:
            w.sources.append(source)

    data = load_builtins()
    for e in data["entries"]:
        add(builtin_word(e), "statement" if e["kind"] == "sub" else "function", "builtins")
    for f in data["auto_include"]:
        if f["kind"] == "function":
            # By the name a program calls it with: `_IKW_ENCODEURL` is `_ENCODEURL` (crates/builtins is_auto_include_function).
            name = f["name"]
            add(name[len("_IKW") :] if name.startswith("_IKW_") else name, "function", "builtins")
    for k in keywords_rs():
        add(k, "keyword", "keywords.rs")
    for k in words_rs():
        add(k, "metacommand" if k.startswith("$") else "", "words.rs")
    for k in grammar_words():
        add(k, "keyword", "grammar")
    for k, kind in table.get("extra", {}).items():
        add(k, kind, "words.toml")

    pages = {k.upper(): v for k, v in table.get("page", {}).items()}
    areas = {k.upper(): v for k, v in table.get("area", {}).items()}
    prefixes = {k.upper(): v for k, v in table.get("prefix", {}).items()}
    spec_batch = table["spec_batch"]
    batch_names = {int(k): v for k, v in table["batches"].items()}
    requirements = load_requirements()
    strings = {builtin_word(e) for e in data["entries"] if string_builtin(e)}
    for w in words.values():
        w.page = pages.get(w.word) or page_name(w.word)
        if not w.kinds:
            w.kinds.append("keyword")
        prefix = max((p for p in prefixes if w.word.startswith(p)), key=len, default=None)
        if w.word in areas:
            w.batch = int(areas[w.word])
        elif prefix:
            w.batch = int(prefixes[prefix])
        else:
            counts: dict[str, list[int]] = {}
            for r in requirements:
                if w.word in r.words:
                    c = counts.setdefault(r.spec, [0, 0])
                    c[0] += 10 if w.word in r.heading_words else 2 if w.word in r.body_words else 0
                    c[1] += 1
            ranked = sorted((-c[0], -c[1], s) for s, c in counts.items() if s in spec_batch)
            w.batch = int(spec_batch[ranked[0][2]]) if ranked else int(table["default_batch"])
            if w.batch == int(table["math_batch"]) and w.word in strings:
                w.batch = int(table["string_batch"])
    # A word covered on another word's page goes with the page's own word.
    owners = {w.page: w.batch for w in words.values() if page_name(w.word) == w.page}
    for w in words.values():
        w.batch = owners.get(w.page, w.batch)
        w.area = batch_names.get(w.batch, "")
    return dict(sorted(words.items()))


def string_builtin(entry: dict) -> bool:
    """Whether a built-in returns a string or takes one as its first argument."""
    return entry.get("ret") == "STRING" or (entry.get("arg_types") or [None])[0] == "STRING"


def inventory_json(words: dict[str, Word]) -> str:
    """The text of inventory.json: every word, and the words that only one source other than the
    built-in table names."""
    one_source = [
        w.word
        for w in words.values()
        if len(w.sources) == 1
        and w.sources[0] != "builtins"
        and not w.word.startswith("$")
        and w.word not in load_words_toml().get("page", {})
    ]
    doc = {
        "comment": "Written by tools/reference/reference.py inventory; do not edit. A word is covered on its page.",
        "words": [w.as_json() for w in words.values()],
        "one_source": one_source,
    }
    return json.dumps(doc, indent=1) + "\n"


# ---------------------------------------------------------------------------------------------------------------
# Evidence


def program_files() -> list[Path]:
    """The .bas files of the test folders of PROGRAM_DIRS, where the evidence of a word is looked
    for."""
    out = []
    for d in PROGRAM_DIRS:
        base = REPO / d
        if not base.is_dir():
            continue
        pattern = "*.bas" if d.name in ("verification", "qb45") else "**/*.bas"
        out.extend(sorted(base.glob(pattern)))
    return out


def code_tokens(text: str) -> set[str]:
    """The upper-case words of a program's code, comments and string literals left out."""
    out = set()
    for line in text.splitlines():
        line = re.sub(r'"[^"]*"?', " ", line)
        line = re.split(r"'|(?i:^\s*REM\b)", line)[0]
        out.update(words_in(line))
    return out


def first_comment(text: str) -> str:
    """The first comment in the first four lines of a program, cut to 160 characters; empty when
    there is none."""
    for line in text.splitlines()[:4]:
        s = line.strip()
        if s.startswith("'"):
            return s.lstrip("' ").strip()[:160]
    return ""


def callsite_statement(text: str) -> str:
    """The statement under test of a call-site program: its last line of code before `END` or `SYSTEM`."""
    lines = [l.strip() for l in text.splitlines() if l.strip() and not l.strip().startswith("'")]
    while lines and lines[-1].upper() in ("END", "SYSTEM"):
        lines.pop()
    return lines[-1] if lines else ""


@functools.cache
def callsite_index() -> tuple[tuple[Path, str, frozenset[str]], ...]:
    """Each call-site program with its statement under test and that statement's words, read once."""
    out = []
    for path in sorted((REPO / CALLSITE).glob("*.bas")):
        stmt = callsite_statement(path.read_text(encoding="utf-8", errors="replace"))
        out.append((path, stmt, frozenset(words_in(re.sub(r'"[^"]*"', " ", stmt)))))
    return tuple(out)


def callsite_programs(word: str) -> list[tuple[Path, str]]:
    """The call-site programs that use the word, with their statement."""
    return [(path, stmt) for path, stmt, words in callsite_index() if word in words]


def table_rows(path: Path, prefix: str) -> list[str]:
    """The lines of a file that start with the prefix."""
    return [l for l in read(path).splitlines() if l.startswith(prefix)]


def family_lines() -> dict[str, str]:
    """`v22` -> its line in verification/README.md."""
    out = {}
    for line in read(VERIFICATION_README).splitlines():
        m = re.match(r"- `(v\d+)\*?`", line)
        if m and m.group(1) not in out:
            out[m.group(1)] = line[2:]
    return out


def evidence(word: str, limit: int = 40) -> str:
    """Everything the repository knows about one word, as text for the writer of its page (studies/49 §5 item 2)."""
    word = word.upper()
    words = inventory()
    out = []
    w = words.get(word)
    if w is None:
        out.append(f"{word}: not in the inventory (run `inventory`, or see words.toml's [skip])")
    else:
        covered = [x.word for x in words.values() if x.page == w.page]
        out.append(f"# {word}\nkinds: {', '.join(w.kinds)}; sources: {', '.join(w.sources)}")
        out.append(f"page: {rel(ENTRIES / (w.page + '.md'))}, covering {', '.join(covered)}")
        out.append(f"batch {w.batch}: {w.area}")

    data = load_builtins()
    entries = [e for e in data["entries"] if builtin_word(e) == word or e["name"].upper() == word]
    out.append(f"\n## The built-in table ({rel(BUILTINS)}): {len(entries)} entries")
    for e in entries:
        out.append(
            json.dumps({k: v for k, v in e.items() if k not in ("line", "compiler_mentions")})
        )
    consts = [
        c
        for c in data["auto_include"]
        if word in c.get("value", "").upper().replace("(", " ").split()
    ]
    if consts:
        out.append(
            f"auto-included constants whose value names it: {', '.join(c['name'] for c in consts[:20])}"
        )

    reqs = [r for r in load_requirements() if word in r.words]  # a new list: sorted below
    # The most specific first: the word in the heading, then in the text, then by how few other words it names.
    reqs.sort(
        key=lambda r: (word not in r.heading_words, word not in r.body_words, len(r.words), r.spec)
    )
    out.append(f"\n## Spec requirements that name it in code: {len(reqs)}")
    for r in reqs[:12]:
        out.append(f'\n### {r.spec} "{r.heading}"\n{r.text}')
    for r in reqs[12:]:
        out.append(f'- {r.spec} "{r.heading}"')

    families = family_lines()
    progs = []
    # A metacommand may stand in a comment (`'$INCLUDE: 'x.bi'`), so it is looked for there too.
    meta = (
        re.compile(r"(?im)^\s*(?:'|REM\s+)?\s*" + re.escape(word) + r"(?![A-Z0-9_])")
        if word.startswith("$")
        else None
    )
    for p in program_files():
        text = p.read_text(encoding="utf-8", errors="replace")
        if word in code_tokens(text) or (meta and meta.search(text)):
            progs.append((p, first_comment(text)))
    out.append(f"\n## Recorded programs that use it: {len(progs)} (first {limit} listed)")
    seen = set()
    for p, comment in progs[:limit]:
        out.append(f"- {rel(p.relative_to(REPO))}: {comment}")
        fam = re.match(r"(v\d+)", p.name)
        if fam and fam.group(1) in families:
            seen.add(fam.group(1))
    for f in sorted(seen, key=lambda s: int(s[1:])):
        out.append(f"  family {families[f][:300]}")

    sites = callsite_programs(word)
    out.append(f"\n## Call-site programs (one form each): {len(sites)}")
    for p, stmt in sites:
        out.append(f"- {p.stem}: {stmt}")

    for path in DIVERGENCES:
        rows = [
            r
            for r in table_rows(path, "| ")
            if word in code_words(r) and re.match(r"\| [DQ]-\d+", r)
        ]
        out.append(f"\n## {path.name}: {len(rows)} rows")
        out.extend(r[:600] for r in rows)
    found = 0
    for path in sorted((REPO / SOMEDAY_DIR).glob("*.md")):
        path = path.relative_to(REPO)
        rows = [r for r in table_rows(path, "| P") if word in code_words(r)]
        if rows:
            found += len(rows)
            out.append(f"\n## someday/{path.name} rows: {len(rows)}")
            out.extend(r[:400] for r in rows)
    if not found:
        out.append("\n## someday rows: 0")

    if w is not None:
        examples = sorted((REPO / EXAMPLES).glob(f"{w.page}_*.bas"))
        out.append(
            f"\n## Examples of the page so far: {', '.join(p.stem for p in examples) or 'none'}"
        )
    return "\n".join(out) + "\n"


# ---------------------------------------------------------------------------------------------------------------
# Generated blocks


def form(entry: dict) -> str:
    """A built-in's form from the table when it has no `hr_syntax`, as the hover writes it
    (crates/lsp/src/hover.rs, `form`)."""
    name = entry["name"].upper() + (entry.get("musthave") or "")
    types = iter(entry.get("arg_types") or [])
    if entry.get("specialformat"):
        args = ""
        for c in entry["specialformat"]:
            args += next(types, "?") if c == "?" else ", " if c == "," else "" if c in "{}" else c
    else:
        args = ", ".join(entry.get("arg_types") or [])
    if entry["kind"] == "function":
        text = f"{name}({args})" if args else name
        return text + (f" AS {entry['ret']}" if entry.get("ret") else "")
    return f"{name} {args}".rstrip()


# A word of the table's `hr_syntax` written in mixed case (`_Middle`, `{On|Off|Stop}`): a keyword, which the page
# writes in capitals. Argument names start in lower case, except `Array` in the forms of graphics PUT.
MIXED_KEYWORD = re.compile(
    r"(?<![A-Za-z0-9_])(_[A-Z][A-Za-z0-9]*|On|Off|Stop|Free|Lock|Wait|Resume)(?![A-Za-z0-9_])"
)


def syntax_forms(entry: dict) -> list[str]:
    """A built-in's forms as a page shows them: keywords in capitals, and one form per line where the table joins
    two with " or " (`STICK(direction%) or STICK(direction%, axis_number%)`)."""
    line = entry.get("hr_syntax") or form(entry)
    line = MIXED_KEYWORD.sub(lambda m: m.group(1).upper(), line)
    return [part.strip() for part in line.split(" or ")]


def table_forms(word: str, words: dict[str, Word]) -> list[str]:
    """The forms of the page's built-ins, statements first; empty when no word of the page is a built-in."""
    data = load_builtins()
    page = words[word].page
    covered = [w for w in words.values() if w.page == page]
    lines = []
    for w in covered:
        for kind in ("sub", "function"):
            for e in data["entries"]:
                if builtin_word(e) == w.word and e["kind"] == kind and e.get("category") != "stub":
                    for line in syntax_forms(e):
                        if line not in lines:
                            lines.append(line)
    return lines


def syntax_block(word: str, words: dict[str, Word]) -> str | None:
    """The generated "Syntax" block of the page's built-ins; None when no word of the page is a built-in."""
    lines = table_forms(word, words)
    if not lines:
        return None
    return (
        "```text\n"
        + "\n".join(lines)
        + "\n```\n\nFrom the built-in table (`tools\\builtins\\builtins.json`)."
    )


def availability_text(page: str, avail: dict) -> str:
    """The Availability section of a page: whether the programs that use its words compile, and the
    messages of those that do not."""
    a = avail.get(page)
    if not a or not a["programs"]:
        return "Not checked: no call-site program, example or probe uses it."
    n, ok = a["programs"], a["ok"]
    if ok == n:
        if n == 1:
            return "Supported. The one program that uses it compiles (a call-site program, an example or a probe)."
        return f"Supported. All {n} programs that use it compile (call-site programs, examples and probes)."
    parts = []
    if a["unsupported"]:
        head = (
            "Not supported yet"
            if ok == 0
            else f"Partly supported: {ok} of {n} programs that use it compile"
        )
        parts.append(
            head
            + ". The compiler gives for the others:\n\n"
            + "\n".join(f"- {m}" for m in a["unsupported"])
        )
    if a["rejected"]:
        head = "Rejected" if ok == 0 and not a["unsupported"] else "Some forms are rejected"
        parts.append(
            head
            + ", as in QB64pe. The compiler gives:\n\n"
            + "\n".join(f"- {m}" for m in a["rejected"])
        )
    return "\n\n".join(parts)


def screen_text(screen: Path) -> list[str] | None:
    """The rows of text a recorded screen state (tools/screen/README.md) shows at exit, trailing blanks and blank
    rows at the end left out; None when the page displayed is not a text page."""
    states = screen.read_text(encoding="utf-8").replace("\r\n", "\n").split("screen-state 1\n")
    last = states[-1].split("\n")
    head = re.match(r"pages \d+ display (\d+)", last[0]) if last else None
    if not head:
        return None
    rows: list[str] = []
    inside = False
    for line in last[1:]:
        if line.startswith("page "):
            inside = line.startswith(f"page {head.group(1)} ") and " text " in line
            if not inside and rows:
                break
        elif inside and line.startswith('t "'):
            raw = line[3:-1]
            rows.append(
                re.sub(
                    r"\\x([0-9A-F]{2})", lambda m: bytes([int(m.group(1), 16)]).decode("cp437"), raw
                )
            )
        elif inside and line.startswith("= ") and rows:
            rows += [rows[-1]] * int(line[2:])
    if not rows:
        return None
    rows = [r.rstrip() for r in rows]
    while rows and not rows[-1]:
        rows.pop()
    # A run of blank rows, such as those above END's prompt in the bottom row, is shown as one.
    return [r for i, r in enumerate(rows) if r or i == 0 or rows[i - 1]]


def example_block(
    ex_id: str, folder: Path | None = None, show_screen: bool = False, against: str = "QB64pe's"
) -> str:
    """A program shown on a page: the reference's example `ex_id`, or the program of that name in `folder` (a
    recipe of the guide). With `show_screen`, a program whose recorded screen is a text page shows that text.
    `against` names the recording a window is compared with: QB64pe's, or a topic guide's reviewed one."""
    folder = folder or EXAMPLES
    bas = REPO / folder / f"{ex_id}.bas"
    if not bas.is_file():
        return f"Missing example program `{rel(folder / (ex_id + '.bas'))}`."
    lines = bas.read_text(encoding="utf-8").replace("\r\n", "\n").rstrip("\n").split("\n")
    if lines and lines[0].upper().startswith("$CONSOLE:ONLY"):
        lines = lines[1:]
    out = "```qb64\n" + "\n".join(lines) + "\n```\n"
    # The program's own source files in its folder of data files (an included file), each shown after it.
    files = bas.with_suffix(".files")
    if files.is_dir():
        for f in sorted(files.rglob("*")):
            # A project file (a topic guide's program split into modules) is shown too.
            lang = "toml" if f.name == "qb64rust.toml" else "qb64"
            if f.suffix.lower() in (".bi", ".bm", ".bas") or lang == "toml":
                text = f.read_text(encoding="utf-8").replace("\r\n", "\n").rstrip("\n")
                out += (
                    f"\nThe file `{f.relative_to(files).as_posix()}`:\n\n```{lang}\n{text}\n```\n"
                )
    output = bas.with_suffix(".output")
    text = (
        output.read_bytes().decode("cp437").replace("\r\n", "\n").rstrip("\n")
        if output.is_file()
        else ""
    )
    rows = (
        screen_text(bas.with_suffix(".screen"))
        if show_screen and bas.with_suffix(".screen").is_file()
        else None
    )
    if output.is_file() and not text and rows:
        # A chapter of the tutorial: the window's text at the end, typed answers and all.
        out += (
            f"\nThe test types the program's keys, and compares the window it leaves with {against}. At the end"
            " the window shows:\n\n```text\n" + "\n".join(rows) + "\n```\n"
        )
    elif output.is_file() and not text and bas.with_suffix(".screen").is_file():
        # A program with a window (a recipe of the guide): its recording is the screen it leaves.
        out += (
            f"\nThe program runs in a window. The test compares the screen it leaves with {against}"
        )
        keys = bas.with_suffix(".keys")
        if keys.is_file():
            lines = [s.strip() for s in keys.read_text(encoding="utf-8").splitlines()]
            lines = [s for s in lines if s and not s.startswith("#")]
            steps = [s.split(" ", 1)[1] for s in lines if " " in s]
            kinds = {s.split(" ", 1)[0] for s in lines} - {"read", "state", "prompt", "digest"}
            if not kinds <= {"key", "text"}:
                # Keys held down or the mouse (a topic guide): the page says what the script does.
                out += f", after the steps of its script, `{keys.name}`"
            elif show_screen and len(steps) > 12:
                # A chapter's game played to its end: too many keys to list.
                out += f", after the {len(steps)} keys of its script, `{keys.name}`"
            else:
                out += ", after it presses " + ", ".join(f"`{s}`" for s in steps)
        out += ".\n"
    elif output.is_file():
        out += "\nOutput:\n\n```text\n" + text + "\n```\n"
    elif bas.with_suffix(".norun").is_file():
        # An example that is built and not run, such as one of a language extension, which QB64pe rejects: its
        # `.norun` file says why.
        why = bas.with_suffix(".norun").read_text(encoding="utf-8").strip()
        out += f"\nNot run: {why}\n"
    else:
        out += "\nNot recorded yet.\n"
    return out


GL_TABLE = Path("crates/sema/src/gl_table.rs")
GL_TYPES = {
    "I8": "_BYTE",
    "I16": "INTEGER",
    "I32": "LONG",
    "I64": "_INTEGER64",
    "U8": "_UNSIGNED _BYTE",
    "U16": "_UNSIGNED INTEGER",
    "U32": "_UNSIGNED LONG",
    "U64": "_UNSIGNED _INTEGER64",
    "F32": "SINGLE",
    "F64": "DOUBLE",
    "Off": "_OFFSET",
    "Str": "STRING",
}
GL_ROUTINE = re.compile(
    r'GlRoutine \{\s*name: "([^"]+)",\s*c_name: "([^"]+)",\s*ret: (None|Some\(Ty::(\w+)\)),\s*args: &\[([^\]]*)\]'
)


def gl_routines(text: str) -> list[tuple[str, bool, str | None, list[str]]]:
    """The OpenGL routines of `gl_table.rs`: each name, whether a call goes through a helper (and so raises error
    270 outside `SUB _GL`), the result's BASIC type (None for a SUB) and the arguments' types."""
    out = []
    for name, c_name, _, ret, args in GL_ROUTINE.findall(text):
        types = [GL_TYPES[t.strip().removeprefix("Ty::")] for t in args.split(",") if t.strip()]
        out.append((name, c_name.startswith("call_"), GL_TYPES[ret] if ret else None, types))
    return out


GL_SUMMARIES = Path("tools/reference/gl_summaries.toml")
GL_DOCS = "https://learn.microsoft.com/en-us/windows/win32/opengl/"
# What may follow a family's name in a routine's name: the count of values and their type (`3f`, `2dv`, `ubv`).
GL_VARIANT = re.compile(r"[1-4]?(?:b|s|i|f|d|ub|us|ui)?v?")


def gl_summary(name: str, summaries: dict[str, str]) -> str | None:
    """The summary of a routine (`glColor3f`): its own, or that of the longest family name it starts with."""
    for key in sorted(summaries, key=len, reverse=True):
        if name.startswith(key) and GL_VARIANT.fullmatch(name[len(key) :]):
            return summaries[key]
    return None


def gl_block() -> str:
    """The table of the OpenGL routines and the count of the constants, for the page of `SUB _GL`."""
    text = read(REPO / GL_TABLE)
    routines = gl_routines(text)
    consts = len(re.findall(r'GlConst \{ name: "', text))
    data = tomllib.loads(read(REPO / GL_SUMMARIES))
    out = [
        (
            f"{len(routines)} routines and {consts} constants, from `{GL_TABLE.as_posix()}` (QB64pe's copy of `gl.h`). "
            "Each constant `_GL_…` is an `_INTEGER64`. Every argument is passed by value; a pointer is an `_OFFSET`."
        ),
        "",
        (
            "Each routine links to its page in Microsoft's Windows OpenGL reference. What it does is written in "
            f"`{GL_SUMMARIES.as_posix()}`."
        ),
        "",
        "| Routine | What it does | Result | Arguments | Outside `SUB _GL` |",
        "|---|---|---|---|---|",
    ]
    for name, helper, ret, args in routines:
        gl = name.removeprefix("_")
        summary = gl_summary(gl, data["summary"])
        if summary is None:
            raise ValueError(f"{GL_SUMMARIES.as_posix()}: no summary for {name}")
        link = GL_DOCS + data["link"].get(gl, gl.lower())
        out.append(
            f"| [`{name}`]({link}) | {summary} | {ret or 'SUB'} | {', '.join(args) or 'none'} "
            f"| {'error 270' if helper else 'no error'} |"
        )
    return "\n".join(out)


# The `TYPE` member of a `_MEM` block. The values are read from the recorded output of `MEM_PROGRAM` and from the
# lines of libqb that set the type of `_MEMIMAGE`'s and `_MEMSOUND`'s blocks; only the meaning of each bit is
# written here, and a value with a bit that has no meaning stops `render`.
MEM_PROGRAM = Path("verification/v32_a_blocks")
MEMIMAGE_SOURCE = Path("libqb/internal/c/libqb.cpp")
MEMSOUND_SOURCE = Path("libqb/internal/c/parts/audio/audio.cpp")
MEM_SIZE_BITS = 127
MEM_BITS = {
    128: "an integer",
    256: "a floating-point number",
    512: "a fixed-length string; its length is not added",
    1024: "unsigned",
    2048: "the pixels of an image (`_MEMIMAGE`)",
    4096: "a `_MEM`",
    8192: "an `_OFFSET`",
    16384: "memory with no type: `_MEM(offset, size)` and `_MEMNEW`",
    32768: "a user type, or a member of one reached by `_MEM`",
    65536: "an array, or an element of one",
}
# The lines of `MEM_PROGRAM`'s output shown, by the heading above them ("" for the first) and their label.
MEM_ROWS = [
    ("", "by", "`_BYTE`"),
    ("", "ub", "`_UNSIGNED _BYTE`"),
    ("", "i", "`INTEGER`"),
    ("", "ui", "`_UNSIGNED INTEGER`"),
    ("", "a", "`LONG`"),
    ("", "ul", "`_UNSIGNED LONG`"),
    ("", "i64", "`_INTEGER64`"),
    ("", "ui64", "`_UNSIGNED _INTEGER64`"),
    ("", "o", "`_OFFSET`"),
    ("", "uo", "`_UNSIGNED _OFFSET`"),
    ("", "s1", "`SINGLE`"),
    ("", "d1", "`DOUBLE`"),
    ("", "fl", "`_FLOAT`"),
    ("", "f", "`STRING * 6`"),
    ("", "m2", "`_MEM`"),
    ("", "u", "a user type"),
    ("", "u.a", "`_MEM` of an `INTEGER` member of a user type"),
    ("_MEMELEMENT", "u.a", "`_MEMELEMENT` of the same member"),
    ("", "b()", "an array of `INTEGER`, or one of its elements"),
    ("", "fs()", "an array of `STRING * 3`"),
    ("", "ut()", "an array of a user type"),
    ("", "z(1)", "an element of an array of `_MEM`"),
    ("an address, new memory", "_MEM(o, 10)", "`_MEM(offset, 10)`"),
    ("an address, new memory", "_MEMNEW(16)", "`_MEMNEW(16)`"),
]
# `_MEMSOUND`'s formats (miniaudio's names in libqb) as a sound holds its samples.
MEMSOUND_FORMATS = {
    "f32": "32-bit floating point",
    "s32": "signed 32-bit integer",
    "s16": "signed 16-bit integer",
    "u8": "unsigned 8-bit integer",
}


def mem_sum(expr: str) -> int:
    """The sum of a `+`-separated list of integers."""
    return sum(int(part) for part in expr.split("+"))


def mem_parts(value: int) -> str:
    """`value` as the sum of its size and its bits (`4 + 128`); an error for a bit with no meaning."""
    parts = [str(value & MEM_SIZE_BITS)] if value & MEM_SIZE_BITS else []
    for bit in sorted(MEM_BITS):
        if value & bit:
            parts.append(str(bit))
    rest = value & ~MEM_SIZE_BITS & ~sum(MEM_BITS)
    if rest:
        raise ValueError(
            f"a _MEM TYPE {value} has the bits {rest}, which have no meaning in MEM_BITS"
        )
    return " + ".join(parts)


def mem_recorded() -> dict[tuple[str, str], int]:
    """(heading, label) to `TYPE`, from the recorded output of `MEM_PROGRAM`: `label: offset size type …`."""
    out, heading = {}, ""
    for line in recorded_output(MEM_PROGRAM).splitlines():
        m = re.fullmatch(r"(.+?):\s*(-?\d+)\s+(\d+)\s+(\d+)\s.*", line)
        if m:
            out.setdefault((heading, m.group(1)), int(m.group(4)))
        elif ":" not in line:
            heading = line.strip()
    return out


def mem_type_block() -> str:
    """The bits of a `_MEM` block's `TYPE` and the value of each kind of block, for the page of `_MEM`."""
    recorded = mem_recorded()
    image = re.search(r"b\.type = im->bytes_per_pixel \+ ([\d +]+);", read(REPO / MEMIMAGE_SOURCE))
    sounds = re.findall(
        r"case ma_format::ma_format_(\w+):\s*mb\.type = ([\d +]+);", read(REPO / MEMSOUND_SOURCE)
    )
    if image is None or not sounds:
        raise ValueError(
            "the lines of libqb that set _MEMIMAGE's and _MEMSOUND's TYPE were not found"
        )
    out = [
        f"`TYPE AND {MEM_SIZE_BITS}` is the size in bytes of one number, or of one pixel or one sample; it is 0 for a",
        "string, a user type, a `_MEM` and memory with no type. Each other bit says what the block holds:",
        "",
        "| Bit | Meaning |",
        "|---|---|",
    ]
    out += [f"| {bit} | {meaning} |" for bit, meaning in sorted(MEM_BITS.items())]
    out += [
        "",
        "A `TYPE` of 0 is no block: the result of a failed `_MEMNEW` or `_MEMIMAGE`.",
        "",
        f"The value of each kind of block, from the recorded output of `{MEM_PROGRAM.as_posix()}` and, for",
        f"`_MEMIMAGE` and `_MEMSOUND`, from `{MEMIMAGE_SOURCE.as_posix()}` and `{MEMSOUND_SOURCE.as_posix()}`:",
        "",
        "| Block | `TYPE` | Parts |",
        "|---|---|---|",
    ]
    for heading, label, what in MEM_ROWS:
        if (heading, label) not in recorded:
            raise ValueError(f"{MEM_PROGRAM.as_posix()}: no line {label!r} under {heading!r}")
        value = recorded[(heading, label)]
        out.append(f"| {what} | {value} | {mem_parts(value)} |")
    for bpp, kind in ((1, "a 256-color image"), (4, "a 32-bit image")):
        value = bpp + mem_sum(image.group(1))
        out.append(f"| `_MEMIMAGE` of {kind} | {value} | {mem_parts(value)} |")
    for fmt, expr in sounds:
        value = mem_sum(expr)
        out.append(
            f"| `_MEMSOUND` of samples in {MEMSOUND_FORMATS.get(fmt, fmt)} | {value} | {mem_parts(value)} |"
        )
    out += [
        "",
        "An `_OFFSET` is as wide as a pointer, so on the wasm target its size part is 4, not 8.",
    ]
    return "\n".join(out)


def block_text(name: str, page_word: str, words: dict[str, Word], avail: dict) -> str | None:
    """The text of a page's generated block by its name, or None for a name with no generated
    text."""
    if name == "syntax":
        return syntax_block(page_word, words)
    if name == "opengl":
        return gl_block()
    if name == "memtype":
        return mem_type_block()
    if name == "availability":
        return availability_text(words[page_word].page, avail)
    if name.startswith("example:"):
        return example_block(name.split(":", 1)[1])
    return None


def refresh(text: str, page_word: str, words: dict[str, Word], avail: dict) -> str:
    """The page with each generated block written again."""

    def one(m: re.Match) -> str:
        name = m.group(1)
        body = block_text(name, page_word, words, avail)
        if body is None:
            body = f"(no generated text for `{name}`)"
        return f"<!-- begin generated: {name} -->\n{body.rstrip()}\n{END_MARK}"

    pattern = re.compile(BEGIN.pattern + r".*?" + re.escape(END_MARK), re.DOTALL)
    text = pattern.sub(one, text)
    # "See also" is written by hand; render makes each word that has a page of its own a link to it.
    page = words[page_word].page
    return re.sub(
        r"(^## See also\n)(.*?)(?=^## |\Z)",
        lambda m: m.group(1) + link_see_also(m.group(2), page, words),
        text,
        flags=re.DOTALL | re.MULTILINE,
    )


def page_word_of(text: str) -> str:
    """The first word of a page's title, in upper case; empty when it has none."""
    m = re.match(r"# (.+)\n", text)
    return m.group(1).strip().split(",")[0].strip().upper() if m else ""


def skeleton(word: str) -> Path:
    """Writes a new page for the word with its headings and generated blocks; exits when the page
    exists. Returns its path."""
    words = inventory()
    w = words[word.upper()]
    path = REPO / ENTRIES / f"{w.page}.md"
    if path.exists():
        raise SystemExit(f"{rel(path.relative_to(REPO))} exists; skeleton writes only a new page")
    covered = [x.word for x in words.values() if x.page == w.page]
    syntax = (
        "<!-- begin generated: syntax -->\n<!-- end generated -->"
        if syntax_block(w.word, words)
        else "TODO: the forms, written by hand."
    )
    has_function = any("function" in x.kinds for x in words.values() if x.page == w.page)
    parts = [
        f"# {', '.join(covered)}\n\nTODO: one or two sentences.\n",
        f"## Syntax\n\n{syntax}\n",
        "## Arguments\n\nTODO\n",
    ]
    if has_function:
        parts.append("## Result\n\nTODO\n")
    parts += [
        "## Behavior\n\nTODO <!-- src: TODO -->\n",
        "## Errors\n\nTODO <!-- src: TODO -->\n",
        "## Differences\n\nTODO\n",
        "## Availability\n\n<!-- begin generated: availability -->\n<!-- end generated -->\n",
        f"## Example\n\n<!-- begin generated: example:{w.page}_1 -->\n<!-- end generated -->\n",
        "## See also\n\nTODO\n",
    ]
    path.parent.mkdir(parents=True, exist_ok=True)
    text = "\n".join(parts)
    path.write_text(
        refresh(text, w.word, words, load_availability()), encoding="utf-8", newline="\n"
    )
    return path


# ---------------------------------------------------------------------------------------------------------------
# Availability


def load_availability() -> dict:
    """The stored availability of each page, or none when it was never computed."""
    path = REPO / AVAILABILITY
    return json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def page_files() -> list[Path]:
    """The word pages of the reference."""
    return sorted((REPO / ENTRIES).glob("*.md"))


def probes_of(page: Path, words: dict[str, Word]) -> list[tuple[str, str, Path | None]]:
    """(label, program text, its folder of data files) for each program that shows whether the page's words
    compile: the call-site programs of its words, its examples and its `probe:` lines."""
    text = page.read_text(encoding="utf-8")
    covered = [w.word for w in words.values() if w.page == page.stem]
    out = []
    seen = set()
    for word in covered:
        for path, _ in callsite_programs(word):
            if path not in seen:
                seen.add(path)
                files = path.with_suffix(".files")
                out.append(
                    (
                        f"callsite:{path.stem}",
                        path.read_text(encoding="utf-8"),
                        files if files.is_dir() else None,
                    )
                )
    for path in sorted((REPO / EXAMPLES).glob(f"{page.stem}_*.bas")):
        files = path.with_suffix(".files")
        out.append(
            (
                f"example:{path.stem}",
                path.read_text(encoding="utf-8"),
                files if files.is_dir() else None,
            )
        )
    for i, line in enumerate(PROBE.findall(text), 1):
        program = "$CONSOLE:ONLY\n" + line.replace(" : ", "\n") + "\nEND\n"
        out.append((f"probe:{i}", program, None))
    return out


def compile_probe(
    compiler: Path, label: str, program: str, files: Path | None
) -> tuple[str, str, list[str]]:
    """(label, ok|unsupported|error, the compiler's error messages)."""
    with tempfile.TemporaryDirectory(prefix="qbref") as tmp:
        tmp = Path(tmp)
        if files:
            shutil.copytree(files, tmp, dirs_exist_ok=True)
        bas = tmp / "p.bas"
        bas.write_text(program, encoding="utf-8")
        r = subprocess.run(
            [str(compiler), "-z", "--no-settings", str(bas), "-o", str(tmp / "p.cpp")],
            capture_output=True,
            text=True,
            errors="replace",
        )
    messages = [
        m.split("error: ", 1)[1].strip()
        for m in r.stdout.splitlines() + r.stderr.splitlines()
        if "error: " in m
    ]
    if r.returncode == 0:
        return label, "ok", []
    if messages and all(m.startswith("not supported yet") for m in messages):
        return label, "unsupported", messages
    return label, "error", messages or [f"exit status {r.returncode}"]


def compute_availability(compiler: Path, words: dict[str, Word]) -> tuple[dict, list[str]]:
    """The availability of every page, and the problems found (a probe with a real error)."""
    jobs = [(page.stem, probe) for page in page_files() for probe in probes_of(page, words)]
    result: dict[str, dict] = {
        page.stem: {"programs": 0, "ok": 0, "unsupported": [], "rejected": []}
        for page in page_files()
    }
    problems = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        futures = [(stem, pool.submit(compile_probe, compiler, *probe)) for stem, probe in jobs]
        for stem, fut in futures:
            label, verdict, messages = fut.result()
            a = result[stem]
            a["programs"] += 1
            if verdict == "ok":
                a["ok"] += 1
                continue
            if verdict == "error" and not label.startswith("probe:"):
                # A call-site program or an example must compile; only a probe may show a rejection.
                problems.append(f"{stem}: {label} does not compile: {'; '.join(messages)}")
                continue
            kind = "unsupported" if verdict == "unsupported" else "rejected"
            for m in messages:
                if m not in a[kind]:
                    a[kind].append(m)
    for a in result.values():
        a["unsupported"].sort()
        a["rejected"].sort()
    return result, problems


def availability_json(avail: dict) -> str:
    """The text of the availability file, sorted by page."""
    return json.dumps(dict(sorted(avail.items())), indent=1) + "\n"


# ---------------------------------------------------------------------------------------------------------------
# Index and appendices


def index_md(words: dict[str, Word]) -> str:
    """The reference's README.md: the index of its pages."""
    pages = {p.stem: p for p in page_files()}
    lines = [
        "# QB64Rust language reference",
        "",
        "<!-- Written by tools/reference/reference.py render; do not edit. -->",
        "",
        "One page per statement, function, keyword and metacommand. Each page says what QB64Rust does, which",
        "errors it gives, and where it differs from QB64pe 4.7.0 and QuickBASIC 4.5. Every rule on a page names",
        "its source, and every example is a test program whose output was recorded (`tools\\reference\\README.md`).",
        "",
        "The examples start with `$CONSOLE:ONLY` so that their output can be recorded; the pages leave that line",
        "out. Run in a window, an example prints the same text there. Each recorded output ends with an empty line",
        'and "Press any key to continue": the example\'s [`END`](entries/end.md) prints them in a console program.',
        "",
        f"{len(pages)} pages written; the inventory names {len({w.page for w in words.values()})}.",
        "",
    ]
    chapters = chapter_files()
    if chapters:
        lines += ["## Chapters", "", "How each area of the language works as a whole.", ""]
        lines += [f"- [{title_of(c)}](chapters/{c.name})" for c in chapters]
        lines.append("")
    lines += ["## By area", ""]
    by_batch: dict[int, list[str]] = {}
    for w in words.values():
        if w.page in pages:
            by_batch.setdefault(w.batch, [])
            if w.page not in by_batch[w.batch]:
                by_batch[w.batch].append(w.page)
    names = {int(k): v for k, v in load_words_toml()["batches"].items()}
    for batch in sorted(by_batch):
        links = ", ".join(
            f"[{title_of(pages[p])}](entries/{p}.md)" for p in sorted(by_batch[batch])
        )
        lines.append(f"- **{names.get(batch, batch)}**: {links}")
    lines += ["", "## Appendices", ""]
    lines += [f"- [{title}]({file})" for file, title in APPENDICES]
    lines.append("")
    return "\n".join(lines)


def title_of(page: Path) -> str:
    """The title of a page, or its file name when it has none."""
    m = re.match(r"# (.+)\n", page.read_text(encoding="utf-8"))
    return m.group(1).strip() if m else page.stem


# The type a constant's suffix in the auto-included files gives it.
SUFFIX_TYPES = {
    "%%": "_BYTE",
    "~%%": "_UNSIGNED _BYTE",
    "%": "INTEGER",
    "~%": "_UNSIGNED INTEGER",
    "&": "LONG",
    "~&": "_UNSIGNED LONG",
    "&&": "_INTEGER64",
    "~&&": "_UNSIGNED _INTEGER64",
    "%&": "_OFFSET",
    "~%&": "_UNSIGNED _OFFSET",
    "!": "SINGLE",
    "#": "DOUBLE",
    "##": "_FLOAT",
    "$": "STRING",
    "`": "_BIT",
    "~`": "_UNSIGNED _BIT",
}


def constants_md() -> str:
    """The appendix of the constants defined in every program and after `$COLOR`."""
    data = load_builtins()
    files = (
        (
            "include/beforefirstline.bi",
            "Always defined",
            "Defined in every program, before its first line.",
        ),
        (
            "color/color0.bi",
            "`$COLOR:0`",
            "Defined after `$COLOR:0`: the 16 colors of the 16-color palette, and `BLINK`.",
        ),
        (
            "color/color32.bi",
            "`$COLOR:32`",
            "Defined after `$COLOR:32`: 32-bit colors, `_RGB32` values.",
        ),
    )
    out = [
        "# The auto-included constants",
        "",
        "<!-- Written by tools/reference/reference.py render; do not edit. -->",
        "",
        "The constants QB64pe's auto-included files define, with the text of each value, from the built-in table",
        "(`tools\\builtins\\builtins.json`, `auto_include`).",
        "",
    ]
    for file, title, what in files:
        rows = [c for c in data["auto_include"] if c["file"] == file and c["kind"] == "const"]
        out += [
            f"## {title}",
            "",
            f"{what} {len(rows)} constants.",
            "",
            "| Name | Type | Value |",
            "|---|---|---|",
        ]
        for c in rows:
            value = c["value"].replace("|", "\\|")
            suffix = c.get("suffix", "")
            kind = SUFFIX_TYPES.get(suffix, f"`{suffix}`") if suffix else "by its value"
            out.append(f"| `{c['name']}` | {kind} | `{value}` |")
        out.append("")
        if file == "include/beforefirstline.bi":
            out += [
                "The table gives the values of a Windows build. On every other platform `_STR_NAT_EOL` is",
                "`CHR$(10)`, as the file's `$IF WIN` gives it. On macOS, where `_FLOAT` is a `DOUBLE`, `_FLOAT_MIN`,",
                "`_FLOAT_MAX` and `_FLOAT_MIN_FRAC` are `DOUBLE`'s limits (`DIVERGENCES-QB64PE.md` D-089). On the wasm",
                "target, where a pointer is 4 bytes, `_SIZE_OF_OFFSET` is `4`, `_OFFSET_MIN` and `_OFFSET_MAX` are",
                "`LONG`'s limits and `_UOFFSET_MIN` and `_UOFFSET_MAX` are `_UNSIGNED LONG`'s, as the file's",
                "`$IF 32BIT` gives them.",
                "",
            ]
    return "\n".join(out)


ERROR_TEXTS = Path("libqb/internal/c/libqb/src/error_handle.cpp")
GENERATED_NOTE = "<!-- Written by tools/reference/reference.py render; do not edit. -->"


def page_link(word: str, words: dict[str, Word], prefix: str = "entries/") -> str:
    """`WORD` as a link to its page when the page is written, else as code."""
    w = words.get(word)
    if w and (REPO / ENTRIES / f"{w.page}.md").is_file():
        return f"[`{word}`]({prefix}{w.page}.md)"
    return f"`{word}`"


def error_texts() -> list[tuple[int, str]]:
    """The run-time errors libqb names, from `error_code_to_text` in its `error_handle.cpp`."""
    text = read(REPO / ERROR_TEXTS)
    body = text[text.index("error_code_to_text") :]
    body = body[: body.index("default:")]
    return [
        (int(n), msg) for n, msg in re.findall(r'case (\d+): return "([^"]*)";', body) if n != "0"
    ]


ERROR_MACROS = Path("libqb/internal/c/libqb/include/error_handle.h")
# Where a run-time error can be raised from: libqb, and the C++ the back end writes.
ERROR_RAISERS = (Path("libqb/internal/c"), Path("crates/codegen-cpp/src"))
# The errors that end the program even under ON ERROR: `fix_error` and `error` in ERROR_TEXTS.
FATAL_ERRORS = "300 to 315, and 256, 257, 259, 260, 261, 270, 271 and 502 to 518, which have messages of their own"


def raised_errors() -> set[int]:
    """The error numbers libqb or the back end's C++ raise with `error(n)` (`QBR_REF_ERROR(n)` in `ref_rt.h`), a
    number or a `QB_ERROR_` name."""
    macros = {
        m: int(n) for m, n in re.findall(r"#define (QB_ERROR_\w+) (\d+)", read(REPO / ERROR_MACROS))
    }
    call = re.compile(r"\b(?:error|QBR_REF_ERROR)\(\s*(QB_ERROR_\w+|\d+)\s*\)")
    raised: set[int] = set()
    for root in ERROR_RAISERS:
        for p in sorted((REPO / root).rglob("*")):
            if p.suffix not in {".cpp", ".h", ".c", ".hpp", ".rs"} or not p.is_file():
                continue
            for line in read(p).splitlines():
                if line.lstrip().startswith("//"):
                    continue
                for m in call.finditer(line):
                    v = m.group(1)
                    n = macros.get(v) if v.startswith("QB_") else int(v)
                    if n is not None:
                        raised.add(n)
    return raised


def errors_md() -> str:
    """The appendix of run-time errors and their messages."""
    raised = raised_errors()
    out = [
        "# Run-time errors",
        "",
        GENERATED_NOTE,
        "",
        "The run-time errors and their messages, as libqb gives them (`ERR` and `_ERRORMESSAGE$`), from",
        f'`{ERROR_TEXTS.as_posix()}`. Any other number prints "Unprintable error". `ERROR 0` and a negative',
        "number raise error 5 (`verification\\v82_s3_error_numbers`).",
        "",
        "`ON ERROR` and a `TRY` block take every error but these, which end the program: "
        + FATAL_ERRORS
        + ", such as",
        '"Out of stack space" ([Memory blocks](chapters/mem-blocks.md),',
        "[Assertions and $DEBUG](chapters/asserts-and-debug.md), `verification\\v14_error_256`).",
        "",
        'The column "Raised by" says whether libqb or the C++ that QB64Rust writes raises the error, read from',
        f"their calls of `error(n)` under `{'`, `'.join(r.as_posix() for r in ERROR_RAISERS)}`. The others are",
        "QuickBASIC's numbers that only `ERROR n` raises, which `ON ERROR` traps as any other",
        "(`verification\\v82_s3_error_numbers`).",
        "",
        "| Number | Message | Raised by |",
        "|---|---|---|",
    ]
    out += [
        f"| {n} | {msg} | {'the runtime' if n in raised else 'only `ERROR n`'} |"
        for n, msg in error_texts()
    ]
    out.append("")
    return "\n".join(out)


def reserved_md(words: dict[str, Word]) -> str:
    """The appendix of reserved words."""
    keywords = sorted(set(keywords_rs()), key=lambda k: (k.lstrip("_$"), k))
    out = [
        "# Reserved words",
        "",
        GENERATED_NOTE,
        "",
        f"The {len(keywords)} keywords of the language (`{KEYWORDS_RS.as_posix()}`). A variable, a parameter or",
        "a procedure may not take one of them, without a suffix, as its name; nor the name of a built-in written",
        "without a required suffix ([Procedures](chapters/procedures.md)).",
        "",
    ]
    out.append(", ".join(page_link(k, words) for k in keywords))
    out.append("")
    return "\n".join(out)


def metacommands_md(words: dict[str, Word]) -> str:
    """The appendix of metacommands."""
    metas = sorted({w.word for w in words.values() if w.word.startswith("$")})
    out = [
        "# Metacommands",
        "",
        GENERATED_NOTE,
        "",
        f"The {len(metas)} metacommands and preprocessor words. Each stands on a line of its own, also in a",
        "comment where its page says so.",
        "",
    ]
    out += [f"- {page_link(m, words)}" for m in metas]
    out.append("")
    return "\n".join(out)


def deferred_rows() -> list[tuple[str, str]]:
    """(group, form) of each row of "Deferred QB64pe features" in `someday\\qb64pe-features.md`."""
    text = read(SOMEDAY_DEFERRED)
    body = text[text.index("## Deferred QB64pe features") :]
    body = body[len("## Deferred QB64pe features") :]
    end = body.find("\n## ")
    if end >= 0:
        body = body[:end]
    rows = []
    for line in body.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if (
            len(cells) >= 3
            and cells[2]
            and cells[0] != "Priority"
            and not (cells[0] and set(cells[0]) <= set("-"))
        ):
            rows.append((cells[1], cells[2]))
    return rows


def unsupported_md(words: dict[str, Word]) -> str:
    """The appendix of what is not supported yet, from the someday list's deferred rows."""
    rows = deferred_rows()
    out = [
        "# What is not supported yet",
        "",
        GENERATED_NOTE,
        "",
        'The forms QB64pe accepts that QB64Rust still rejects with "not supported yet", and the forms it builds',
        'that no test runs, from `docs/todo/someday/qb64pe-features.md` ("Deferred QB64pe features", where each',
        f"row says why it waits). {len(rows)} rows.",
        "",
        "| Group | Form |",
        "|---|---|",
    ]
    out += [f"| {g} | {f} |" for g, f in rows]
    linux = load_words_toml().get("linux_less", [])
    out += [
        "",
        "## Other limits, the same as QB64pe's",
        "",
        "- QuickBASIC's words that QB64pe dropped, which QB64Rust rejects too, are in",
        "  [Coming from QuickBASIC 4.5](coming-from-qb45.md).",
        f"- On Linux, these {len(linux)} words compile and run but do less than on Windows, or nothing. The",
        '  paragraph "On Linux" of each page says what: '
        + ", ".join(page_link(w, words) for w in linux)
        + ".",
        "",
    ]
    return "\n".join(out)


# ---------------------------------------------------------------------------------------------------------------
# The appendices of lookup tables (studies\58 R4): the types, the key codes and code page 437. Each is written from
# a recorded program's output or from the source that decides the values, never by hand.

TYPES_PROGRAM = Path("verification/v82_o1_types")
CP437_PROGRAM = Path("verification/v82_p1_mapunicode_table")
C_TYPE_SOURCE = Path("crates/codegen-cpp/src/names.rs")
LIBQB_TYPES = Path("libqb/internal/c/os.h")
KEYBOARD_H = Path("libqb/internal/c/libqb/include/keyboard.h")
KEYBOARD_CPP = Path("libqb/internal/c/libqb/src/keyboard.cpp")
# The `AS` name of each of the compiler's value types (`Ty` of `crates\ir`) that a library parameter may have.
TY_NAMES = {
    "I8": "_BYTE",
    "U8": "_UNSIGNED _BYTE",
    "I16": "INTEGER",
    "U16": "_UNSIGNED INTEGER",
    "I32": "LONG",
    "U32": "_UNSIGNED LONG",
    "I64": "_INTEGER64",
    "U64": "_UNSIGNED _INTEGER64",
    "Off": "_OFFSET",
    "UOff": "_UNSIGNED _OFFSET",
    "F32": "SINGLE",
    "F64": "DOUBLE",
    "F80": "_FLOAT",
}


def recorded_output(program: Path) -> str:
    """The recorded output of a program."""
    return read(REPO / program.with_name(program.name + ".out.txt"))


def code_span(text: str) -> str:
    """The text as a Markdown code span, with doubled backticks when it holds one."""
    return f"`` {text} ``" if "`" in text else f"`{text}`"


def type_rows() -> list[list[str]]:
    """[type, suffix, bytes, largest, smallest] of each line `type …` of the types program's recorded output."""
    rows = []
    for line in recorded_output(TYPES_PROGRAM).splitlines():
        if line.startswith("type "):
            rows.append([c.strip() for c in line[len("type ") :].split("|")])
    return rows


def c_types() -> list[tuple[str, str]]:
    """(BASIC type, C type) of each value type: `c_type` of the C++ back end, with libqb's names of the integer
    types (`int32`) spelled out by the defines of its `os.h` (`int32_t`)."""
    text = read(REPO / C_TYPE_SOURCE)
    body = text[text.index("pub fn c_type") :]
    body = body[: body.index("\n}\n")]
    defines = dict(
        re.findall(r"^#\s*define (\w+) (\w+)\s*$", read(REPO / LIBQB_TYPES), re.MULTILINE)
    )
    out = []
    for arm, ctype in re.findall(r"^\s*(Ty::[^=\n]*?)=> \"([^\"]+)\"", body, re.MULTILINE):
        for ty in re.findall(r"Ty::(\w+)", arm):
            if ty in TY_NAMES:
                out.append((TY_NAMES[ty], defines.get(ctype, ctype)))
    return out


def types_md(words: dict[str, Word]) -> str:
    """The appendix of numeric types: suffixes, sizes and ranges."""
    out = [
        "# Types",
        "",
        GENERATED_NOTE,
        "",
        "Each numeric type: the suffix that gives a name the type, its size in bytes (`LEN` of a variable), and its",
        f"largest and smallest value. The sizes and values are the output of `{TYPES_PROGRAM.as_posix()}`, recorded",
        "with QB64pe and compared with QB64Rust: an integer variable set to its largest value and then to one more",
        "wraps to the smallest. `LEN` of a `_BIT` variable is a compile error, so its size is given in bits.",
        "`_FLOAT`'s range is not printed: in QB64pe the literal of its largest value is infinite. A `STRING`",
        "holds any number of bytes, and a `STRING * n` exactly n ([Numbers](chapters/numeric-semantics.md),",
        "[Fixed-length strings](chapters/fixed-length-strings.md)).",
        "",
        "| Type | Suffix | Bytes | Largest | Smallest |",
        "|---|---|---|---|---|",
    ]
    for name, suffix, size, largest, smallest in type_rows():
        kind = page_link(name, words) if " " not in name else f"`{name}`"
        if size == "-":
            size = f"{name.split('*')[1].strip()} bits" if "*" in name else "1 bit"
        largest = "not printed" if largest == "-" else largest
        smallest = "not printed" if smallest == "-" else smallest
        out.append(f"| {kind} | {code_span(suffix)} | {size} | {largest} | {smallest} |")
    out += [
        "",
        "`_OFFSET` is as wide as a pointer: 8 bytes on Windows and Linux, 4 on the wasm target.",
        "",
        "## In a library declaration",
        "",
        "The C type of each numeric type, as QB64Rust's C++ declares a value of it (`c_type` in",
        f"`{C_TYPE_SOURCE.as_posix()}`, with libqb's names of the types spelled out by `{LIBQB_TYPES.as_posix()}`).",
        "In [`DECLARE LIBRARY`](entries/declare-library.md), a `BYVAL` parameter takes its value in this C type,",
        "and any other parameter takes a pointer to it: a LONG is `int32_t*`. A `STRING` reaches C as a pointer to",
        "its bytes and a `TYPE` as a pointer to the value; a `STRING` FUNCTION returns a `char*`",
        "([Libraries](chapters/external-libraries.md)).",
        "",
        "| Type | C type |",
        "|---|---|",
    ]
    out += [f"| `{name}` | `{ctype}` |" for name, ctype in c_types()]
    out.append("")
    return "\n".join(out)


def keyboard_constants() -> dict[str, int]:
    """The values `keyboard.h` defines: `QBK`, `VK` and the enums `QBKC_…` and `QBVK_…`."""
    text = read(REPO / KEYBOARD_H)
    values = {k: int(v) for k, v in re.findall(r"^#define (\w+) (\d+)\s*$", text, re.MULTILINE)}
    values.update(
        {
            k: int(v, 0)
            for k, v in re.findall(r"^\s*(QB\w+) = (0x[0-9A-Fa-f]+|\d+),", text, re.MULTILINE)
        }
    )
    return values


def key_value(expr: str, consts: dict[str, int]) -> int:
    """The value of a key code in libqb's source: a name, a number, or a sum of them (`VK + QBVK_CAPSLOCK`)."""
    return sum(
        consts[part] if part in consts else int(part, 0)
        for part in (p.strip() for p in expr.split("+"))
    )


# libqb's names of the keys (`GLUTEmu_KeyboardKey`) that are not written as the key's label.
KEY_LABELS = {
    "One": "1", "Two": "2", "Three": "3", "Four": "4", "Five": "5",
    "Six": "6", "Seven": "7", "Eight": "8", "Nine": "9", "Zero": "0",
    "Minus": "-", "Equal": "=", "LeftBracket": "[", "RightBracket": "]", "Semicolon": ";",
    "Apostrophe": "'", "GraveAccent": "`", "Backslash": "\\", "Comma": ",", "Period": ".", "Slash": "/",
    "KPDecimal": "Keypad .", "KPDivide": "Keypad /", "KPMultiply": "Keypad *", "KPSubtract": "Keypad -",
    "KPAdd": "Keypad +", "KPEnter": "Keypad Enter", "KPEqual": "Keypad =",
    "LeftSuper": "Left Windows", "RightSuper": "Right Windows",
}  # fmt: skip


def key_label(name: str) -> str:
    """The label of a key in the key code tables, from its constant's name."""
    if name in KEY_LABELS:
        label = KEY_LABELS[name]
    elif re.fullmatch(r"KP\d", name):
        label = f"Keypad {name[2]}"
    else:
        label = re.sub(r"(?<=[a-z])(?=[A-Z])", " ", name)
    return code_span(label) if len(label) == 1 else label


def keyboard_source() -> str:
    """The text of libqb's keyboard.cpp."""
    return read(REPO / KEYBOARD_CPP)


def direct_keys() -> list[tuple[str, int]]:
    """(libqb's name, code) of each key of `kDirectKeyMap`: the keys that type no character."""
    text = keyboard_source()
    body = text[text.index("kDirectKeyMap[] = {") :]
    body = body[: body.index("};")]
    consts = keyboard_constants()
    return [
        (n, key_value(e, consts))
        for n, e in re.findall(r"\{GLUTEmu_KeyboardKey::(\w+), ([^}]+)\}", body)
    ]


def keypad_keyhit() -> tuple[dict[int, int], list[int]]:
    """How `_KEYHIT` reports a key of the keypad: the code of each key with Num Lock on that is not a digit (its
    digits give 48 to 57), and the codes of the keys 0 to 9 and `.` with Num Lock off."""
    text = keyboard_source()
    body = text[text.index("keyboard_try_translate_numpad_keyhit(") :]
    body = body[: body.index("\n}\n")]
    consts = keyboard_constants()
    cases = {
        key_value(k, consts): int(v)
        for k, v in re.findall(r"case (VK \+ QBVK_\w+):\s*\*normalizedKey = (\d+);", body)
    }
    lookup = re.search(r"kQbkNumpadLookup\[\] = \{([^}]*)\}", body).group(1)
    off = [int(a) << int(b) for a, b in re.findall(r"(\d+) << (\d+)", lookup)]
    return cases, off


def scancode_rows() -> list[list[int]]:
    """The rows of libqb's `keyboard_scancode_lookup_table`, in order: [label, scan code, alone, Shift, Ctrl,
    Alt, Num Lock, Caps Lock, Shift and Caps Lock, Shift and Num Lock]."""
    text = keyboard_source()
    body = text[text.index("keyboard_scancode_lookup_table[] = {") :]
    body = body[body.index("\n") : body.index("};")]
    rows = []
    for line in body.splitlines():
        line = re.sub(r"/\*.*?\*/", "", line).split("//")[0]
        numbers = [
            int(v, 16) if v.startswith("0x") else int(v)
            for v in re.findall(r"0x[0-9A-Fa-f]+|\d+", line)
        ]
        if numbers:
            rows.append(numbers)
    return rows


def dos_scancodes() -> list[tuple[list[str], int]]:
    """(libqb's names of the keys, scan code) of each `return` of `glfw_key_to_dos_scancode`."""
    text = keyboard_source()
    body = text[text.index("glfw_key_to_dos_scancode(GLUTEmu_KeyboardKey key) {") :]
    body = body[: body.index("default:")]
    out: list[tuple[list[str], int]] = []
    names: list[str] = []
    for line in body.splitlines():
        if m := re.search(r"case GLUTEmu_KeyboardKey::(\w+):", line):
            names.append(m.group(1))
        elif (m := re.search(r"return (0x[0-9A-Fa-f]+|\d+);", line)) and names:
            out.append((names, int(m.group(1), 0)))
            names = []
    return out


def inkey_text(code: int) -> str:
    """What `INKEY$` gives for a value of the scan code table: nothing, one character's code, or `0, n` for
    `CHR$(0) + CHR$(n)`."""
    if not code:
        return ""
    return f"0, {code >> 8}" if code & 0xFF00 else str(code)


def keys_md() -> str:
    """The appendix of key codes."""
    consts = keyboard_constants()
    vk, qbk = consts["VK"], consts["QBK"]
    rows = scancode_rows()
    cases, off = keypad_keyhit()
    release = int(re.search(r"kScancodeReleaseBias = (\d+);", keyboard_source()).group(1))
    src = f"`{KEYBOARD_CPP.as_posix()}`"
    out = [
        "# Key codes",
        "",
        GENERATED_NOTE,
        "",
        "The codes a key gives to [`_KEYHIT`](entries/_keyhit.md) and [`_KEYDOWN`](entries/_keydown.md), to",
        "[`INKEY$`](entries/inkey-str.md), and to `INP(&H60)`, as libqb makes them, read from",
        f"`{KEYBOARD_H.as_posix()}` and {src}. The codes are for a US keyboard layout. The screen programs",
        "`tests/corpus/screen/k02_keyhit` and `k07_inkey_modifiers`, recorded with QB64pe and compared with",
        "QB64Rust, measure a part of each of the first two tables.",
        "",
        "## `_KEYHIT` and `_KEYDOWN`",
        "",
        "A key that types a character gives the character's code: `a` is 97 and, with Shift, `A` is 65. `_KEYHIT`",
        "gives the code when the key goes down and its negative when it comes up. `_KEYDOWN(code)` is -1 while the",
        "key is down. The keys that type no character give these codes (`kDirectKeyMap`):",
        "",
        "| Key | Code |",
        "|---|---|",
    ]
    out += [f"| {key_label(n)} | {c} |" for n, c in direct_keys() if not n.startswith("KP")]
    out += [
        "",
        "The keypad's keys give `_KEYHIT` the code of the main key they copy: with Num Lock on the digits are 48 to",
        "57, with it off they are the codes of Insert, End, the arrows and the others. `_KEYDOWN` tells them apart",
        "with codes of their own, and `_KEYDOWN` of the main key's code is also -1 while the keypad's key is down",
        "(`keyboard_try_translate_numpad_keyhit` and `keyheld`):",
        "",
        "| Key | `_KEYHIT`, Num Lock on | `_KEYDOWN`, Num Lock on | `_KEYHIT`, Num Lock off | `_KEYDOWN`, Num Lock off |",
        "|---|---|---|---|---|",
    ]
    labels = [*(f"Keypad {d}" for d in range(10)), "Keypad ."]
    for i, label in enumerate(labels):
        on = vk + consts["QBVK_KP0"] + i
        out.append(f"| {label} | {48 + i if i < 10 else cases[on]} | {on} | {off[i]} | {qbk + i} |")
    for name, code in direct_keys():
        if name.startswith("KP"):
            hit = cases.get(code, code)
            out.append(f"| {key_label(name)} | {hit} | {code} | {hit} | {code} |")
    out += [
        "",
        "## `INKEY$`",
        "",
        "`INKEY$` gives one character, or two for a key that types none: `CHR$(0)` and a second code. The tables",
        "write a number n for `CHR$(n)`, `0, n` for `CHR$(0) + CHR$(n)`, and nothing where the key with that",
        "modifier gives nothing (`keyboard_scancode_lookup_table`).",
        "",
        "| Key | Alone | Shift | Ctrl | Alt |",
        "|---|---|---|---|---|",
    ]

    def cells(row: list[int], alone: int = 2, shift: list[int] | None = None) -> str:
        shift_code = (shift or row)[3]
        return f"| {inkey_text(row[alone])} | {inkey_text(shift_code)} | {inkey_text(row[4])} | {inkey_text(row[5])} |"

    for label, code in (("Backspace", 8), ("Tab", 9), ("Enter", 13), ("Escape", 27), ("Space", 32)):
        out.append(f"| {label} {cells(rows[code])}")
    shifted = re.search(r'kShiftedDigits\[\] = "([^"]+)"', keyboard_source()).group(1)
    for d in range(10):
        out.append(f"| `{d}` {cells(rows[48 + d], shift=rows[ord(shifted[d])])}")
    for c in range(26):
        upper = chr(ord("A") + c)
        out.append(f"| `{upper}` {cells(rows[ord(upper.lower())], shift=rows[ord(upper)])}")
    for name, value in consts.items():
        if name.startswith("QBKC_"):
            label = re.sub(
                r"(?<=[a-z])(?=[A-Z])",
                " ",
                name[5:].title().replace("Pageup", "PageUp").replace("Pagedown", "PageDown"),
            )
            out.append(f"| {label} {cells(rows[256 + (value >> 8)])}")
    out += [
        "",
        "The keypad: with Num Lock off, a key gives what Insert, End and the others give; with Num Lock on, the",
        "digit or the `.`.",
        "",
        "| Key | Num Lock off | Shift | Ctrl | Alt | Num Lock on | Num Lock on, Shift |",
        "|---|---|---|---|---|---|---|",
    ]
    pad = [
        *(f"Keypad {d}" for d in range(10)),
        "Keypad .",
        "Keypad /",
        "Keypad *",
        "Keypad -",
        "Keypad +",
    ]
    for i, label in enumerate([*pad, "Keypad Enter"]):
        r = rows[512 + i]
        # Num Lock changes the digits and `.` only (libqb's `numlock`); the other keys give what they give alone.
        on, on_shift = (r[6], r[9]) if i <= 10 else (r[2], r[3])
        out.append(
            f"| {label} | {inkey_text(r[2])} | {inkey_text(r[3])} | {inkey_text(r[4])} | {inkey_text(r[5])} "
            f"| {inkey_text(on)} | {inkey_text(on_shift)} |"
        )
    out += [
        "",
        "## `INP(&H60)`",
        "",
        "`INP(&H60)` gives the scan code of the last key that went down, as the IBM PC's keyboard port gave it, and",
        f"the scan code plus {release} when it comes up. The codes (`glfw_key_to_dos_scancode`):",
        "",
        "| Key | Down | Up |",
        "|---|---|---|",
    ]
    for names, code in sorted(dos_scancodes(), key=lambda item: item[1]):
        out.append(f"| {', '.join(key_label(n) for n in names)} | {code} | {code + release} |")
    out.append("")
    return "\n".join(out)


# Characters that would be read as Markdown in a table's cell, and the entity written in their place.
MD_ENTITIES = {"|": "&#124;", "\\": "&#92;", "`": "&#96;", "*": "&#42;", "_": "&#95;", "<": "&lt;", ">": "&gt;",
               "&": "&amp;", "[": "&#91;", "]": "&#93;"}  # fmt: skip


def cp437_table() -> list[int]:
    """The Unicode character of each byte 0 to 255, from the code page program's recorded output."""
    codes = []
    for line in recorded_output(CP437_PROGRAM).splitlines():
        if m := re.fullmatch(r"\s*\d+:((?: [0-9A-F]{4}){16})", line):
            codes += [int(v, 16) for v in m.group(1).split()]
    return codes


def cp437_md() -> str:
    """The appendix of code page 437."""
    codes = cp437_table()
    out = [
        "# Code page 437",
        "",
        GENERATED_NOTE,
        "",
        "The 256 characters of code page 437, the character set of the IBM PC that `CHR$` and `ASC` number. Each",
        "cell gives the character and its Unicode number in hexadecimal; the byte is the row's number plus the",
        "column's. The table is what [`_MAPUNICODE`](entries/_mapunicode.md) gives for each byte before a program",
        f"changes it, from the output of `{CP437_PROGRAM.as_posix()}`, recorded with QB64pe and compared with",
        "QB64Rust. A font loaded with `_LOADFONT` draws each byte as the Unicode character of this table (libqb's",
        "`codepage437_to_unicode16`, which `_MAPUNICODE` reads and changes).",
        "",
        "| | " + " | ".join(f"+{c}" for c in range(16)) + " |",
        "|---|" + "---|" * 16,
    ]
    for r in range(16):
        cells = []
        for c in range(16):
            u = codes[r * 16 + c]
            if u == 0:
                char = "NUL"
            elif u == 0x20:
                char = "space"
            elif u == 0xA0:
                char = "NBSP"
            else:
                char = MD_ENTITIES.get(chr(u), chr(u))
            cells.append(f"{char}<br>{u:04X}")
        out.append(f"| **{r * 16}** | " + " | ".join(cells) + " |")
    out.append("")
    return "\n".join(out)


APPENDICES = (
    ("coming-from-qb64pe.md", "Coming from QB64pe"),
    ("coming-from-qb45.md", "Coming from QuickBASIC 4.5"),
    ("glossary.md", "Glossary of BASIC terms"),
    ("appendix-constants.md", "The auto-included constants"),
    ("appendix-errors.md", "Run-time errors"),
    ("appendix-reserved.md", "Reserved words"),
    ("appendix-metacommands.md", "Metacommands"),
    ("appendix-unsupported.md", "What is not supported yet"),
    ("appendix-types.md", "Types"),
    ("appendix-keys.md", "Key codes"),
    ("appendix-cp437.md", "Code page 437"),
)


# ---------------------------------------------------------------------------------------------------------------
# The language server's table of first sentences, for the hover

MD_LINK = re.compile(r"\[([^\]]+)\]\([^)\s]+\)")


def summary_of(text: str) -> str:
    """The summary of a page: its first paragraph after the title, a comment such as the note of a generated file
    passed over."""
    m = re.match(r"# .+\n\n", text)
    if not m:
        return ""
    for para in text[m.end() :].split("\n\n"):
        para = para.strip()
        if para and not para.startswith("<!--"):
            return "" if para.startswith("#") else para
    return ""


def first_sentence(text: str) -> str:
    """The first sentence of a page's summary, on one line and with its links as plain text: up to the first full
    stop outside a code span that ends the text or is followed by a blank."""
    para = MD_LINK.sub(r"\1", summary_of(text)).replace("\n", " ")
    in_code = False
    for i, c in enumerate(para):
        if c == "`":
            in_code = not in_code
        elif c == "." and not in_code and (i + 1 == len(para) or para[i + 1] == " "):
            return para[: i + 1]
    return para.strip()


def names_word(sentence: str, word: str) -> bool:
    """Whether a page's first sentence is about `word`: a code span of it starts with the word (`_MAX` on the page
    of `_MIN`, `CASE` on the page of `SELECT CASE`), not a word inside an example (`TO` in `FOR i = 1 TO 10`)."""
    for span in CODE_SPAN.findall(sentence):
        span = span.upper()
        if span == word or (
            span.startswith(word) and not re.match(r"[A-Z0-9_$%&!#~`]", span[len(word)])
        ):
            return True
    return False


def rust_str(text: str) -> str:
    """The text as a Rust string literal."""
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def origins_of(words: dict[str, Word]) -> dict[str, str]:
    """Where each word comes from, as the names of `Origin` in `hover.rs`: `[origin]` of words.toml lists the words
    of QuickBASIC 4.5 and this project's own; every other word is QB64's."""
    listed = load_words_toml()["origin"]
    quickbasic, own = (set(listed[key]) for key in ("quickbasic", "qb64rust"))
    unknown = sorted((quickbasic | own) - set(words)) + sorted(quickbasic & own)
    if unknown:
        raise SystemExit(
            f"[origin] in {rel(WORDS_TOML)}: no word, or listed twice: {', '.join(unknown)}"
        )
    return {
        w: "QuickBasic" if w in quickbasic else "Qb64rust" if w in own else "Qb64pe" for w in words
    }


def help_table_rs(words: dict[str, Word]) -> str:
    """`crates\\lsp\\src\\help_table.rs`: each entry page with its first sentence, and each word that has a page,
    for the hover."""
    pages = sorted(p.stem for p in page_files())
    sentences = {p.stem: first_sentence(p.read_text(encoding="utf-8")) for p in page_files()}
    number = {p: i for i, p in enumerate(pages)}
    rows = sorted((w.word, w.page) for w in words.values() if w.page in number)
    out = [
        "//! Written by `tools\\reference\\reference.py render` from the pages of `docs\\reference\\entries`; do not",
        "//! edit. `reference.py --check` fails when it is stale.",
        "",
        "use crate::hover::Origin::{self, *};",
        "",
        "/// Each page of the language reference: its name (the file name without `.md`) and the first sentence of its",
        "/// summary, as Markdown. In order of name.",
        f"pub(crate) static PAGES: [(&str, &str); {len(pages)}] = [",
    ]
    out += [f"    ({rust_str(p)}, {rust_str(sentences[p])})," for p in pages]
    out += [
        "];",
        "",
        "/// Each word that has a page: the word in capitals, the index of its page in [`PAGES`], whether the page's",
        "/// first sentence is about the word (`_MAX` on the page of `_MIN`) and not only beside it (`TO` on the page of",
        "/// `FOR`), and where the word comes from. In order of word, for [`slice::binary_search_by`].",
        f"pub(crate) static WORDS: [(&str, u16, bool, Origin); {len(rows)}] = [",
    ]
    origins = origins_of(words)
    for word, page in rows:
        about = page == page_name(word) or names_word(sentences[page], word)
        out.append(
            f"    ({rust_str(word)}, {number[page]}, {'true' if about else 'false'}, {origins[word]}),"
        )
    out += ["];", ""]
    return "\n".join(out)


def generated_files(words: dict[str, Word]) -> dict[Path, str]:
    """Every file the tool writes whole, with its text."""
    return {
        HELP_TABLE: help_table_rs(words),
        INVENTORY: inventory_json(words),
        REF / "README.md": index_md(words),
        REF / "appendix-constants.md": constants_md(),
        REF / "appendix-errors.md": errors_md(),
        REF / "appendix-reserved.md": reserved_md(words),
        REF / "appendix-metacommands.md": metacommands_md(words),
        REF / "appendix-unsupported.md": unsupported_md(words),
        REF / "appendix-types.md": types_md(words),
        REF / "appendix-keys.md": keys_md(),
        REF / "appendix-cp437.md": cp437_md(),
    }


# ---------------------------------------------------------------------------------------------------------------
# Checks


def sections(text: str) -> list[tuple[str, str]]:
    """(heading, body) of each `## ` section of a page; the text before the first is ("", ...)."""
    parts = re.split(r"^## (.+)\n", text, flags=re.MULTILINE)
    out = [("", parts[0])]
    for i in range(1, len(parts), 2):
        out.append((parts[i].strip(), parts[i + 1]))
    return out


def blocks(body: str) -> list[str]:
    """The paragraphs and list items of a section, code fences and generated blocks left out."""
    body = re.sub(r"```.*?```", "", body, flags=re.DOTALL)
    body = re.sub(BEGIN.pattern + r".*?" + re.escape(END_MARK), "", body, flags=re.DOTALL)
    out = []
    for para in re.split(r"\n\s*\n", body):
        para = para.strip()
        if not para:
            continue
        items = re.split(r"\n(?=[-*] |\d+\. )", para)
        out.extend(i.strip() for i in items if i.strip())
    return out


def source_problems(
    name: str, h: str, body: str, requirements: set[tuple[str, str]], rows: set[str]
) -> list[str]:
    """What is wrong with the sources of the blocks under heading `h` of page `name`: a block that names none, and
    each source named that does not exist."""
    problems = []
    for b in blocks(body):
        srcs = SRC.findall(b)
        # A sentence that introduces the list after it ("These are compile errors:") states nothing.
        if not srcs and not b.endswith(":"):
            problems.append(f"{name}: a block under {h} names no source: {b[:70]!r}")
        for s in srcs:
            for item in s.split(";"):
                why = check_src(item, requirements, rows)
                if why:
                    problems.append(f"{name}: {why}")
    return problems


def check_src(item: str, requirements: set[tuple[str, str]], rows: set[str]) -> str | None:
    """None when one source named by a `src:` comment exists, else why not."""
    item = item.strip()
    if re.fullmatch(r"[DQ]-\d{3}", item):
        return None if item in rows else f"no divergence row {item}"
    m = re.fullmatch(r'((?:language|compiler|editor|testing|library)/[a-z0-9-]+) "(.+)"', item)
    if m:
        if (m.group(1), m.group(2)) in requirements:
            return None
        return f'no requirement "{m.group(2)}" in spec {m.group(1)}'
    m = re.fullmatch(r"(?:read: )?([A-Za-z0-9_.\\/$-]+?)(?::(\d+)(?:-(\d+))?)?", item)
    if m:
        path = Path(m.group(1).replace("\\", "/"))
        for candidate in (path, path.with_name(path.name + ".bas")):
            if (REPO / candidate).exists():
                if not m.group(2):
                    return None
                start = int(m.group(2))
                return check_line_range(
                    REPO / candidate, m.group(1), start, int(m.group(3) or start)
                )
        return f"no file {m.group(1)}"
    return f"cannot read the source `{item}`"


@functools.cache
def line_count(path: Path) -> int:
    """The number of lines of a file, read once per run."""
    with path.open("rb") as f:
        return len(f.read().splitlines())


def check_line_range(path: Path, name: str, start: int, end: int) -> str | None:
    """None when the lines start to end of a cited file exist, else why not.

    A range past the file's end means the code moved since the page cited it (the split of `libqb.cpp`,
    2026-12-10). A range still inside the file may point at moved code too; only reading it shows that.
    """
    if start < 1 or end < start:
        return f"bad line range {start}-{end} of {name}"
    if end > line_count(path):
        return f"lines {start}-{end} of {name}, which has {line_count(path)}"
    return None


# The words of a built-in's form that a hand-written syntax must keep: QB64's own (`_SMOOTH`, `_CLIP`) and `STEP`.
# Other capitals in the table's forms are expressions (`TIMER`, `VARSEG`) or the text of a string argument
# (`MONOSPACE` of `_LOADFONT`), which a page may write as an argument instead.
SYNTAX_WORD = re.compile(r"(?<![A-Za-z0-9_$])(_[A-Z][A-Z0-9_]*\$?|STEP)(?![A-Za-z0-9_])")


def syntax_words_left_out(syntax: str, forms: list[str]) -> list[str]:
    """The words of the table's forms that a hand-written "Syntax" section does not show."""
    have = set(SYNTAX_WORD.findall(syntax))
    return sorted({w for f in forms for w in SYNTAX_WORD.findall(f)} - have)


# Under "See also", a link to a page ([`GET`](get.md)), kept as it is, or a word written as code (`GET`, group 1).
SEE_ALSO_TOKEN = re.compile(r"\[`[^`\n]+`\]\([^)\s]+\)|`([^`\n]+)`")


def link_see_also(body: str, page: str, words: dict[str, Word]) -> str:
    """The "See also" section with each word that has a page of its own written as a link to that page."""

    titles = page_titles(str(REPO / ENTRIES))

    def link(m: re.Match) -> str:
        w = (m.group(1) or "").upper()
        target = words[w].page if w in words else titles.get(w)
        if target and target != page:
            return f"[`{m.group(1)}`]({target}.md)"
        return m.group(0)

    return SEE_ALSO_TOKEN.sub(link, body)


@functools.cache
def page_titles(folder: str) -> dict[str, str]:
    """Each page's title in capitals (`SELECT CASE`, `SUB _GL`) -> the page, for the titles that are no word."""
    return {title_of(p).upper(): p.stem for p in sorted(Path(folder).glob("*.md"))}


def check_page(path: Path, words: dict[str, Word], avail: dict, requirements, rows) -> list[str]:
    """The problems of a word page: stale generated blocks, missing or misordered headings, sources,
    links and examples."""
    name = rel(path.relative_to(REPO))
    text = path.read_text(encoding="utf-8")
    problems = []
    if path.stem not in {w.page for w in words.values()}:
        problems.append(f"{name}: no word of the inventory has this page")
        return problems
    word = next(w.word for w in words.values() if w.page == path.stem)
    if refresh(text, word, words, avail) != text:
        problems.append(f"{name}: a generated block or an example is out of date (run render)")
    if "TODO" in text:
        problems.append(f"{name}: has a TODO")
    secs = sections(text)
    if not re.match(r"# .+\n\n\S", secs[0][1]):
        problems.append(f"{name}: no title and summary before the first heading")
    order = [h for h, _ in HEADINGS]
    seen = [h for h, _ in secs[1:]]
    for h in seen:
        if h not in order:
            problems.append(f"{name}: unknown heading `## {h}`")
    known = [h for h in seen if h in order]
    if known != sorted(known, key=order.index) or len(set(known)) != len(known):
        problems.append(f"{name}: headings out of order or repeated")
    for h, required in HEADINGS:
        if required and h not in seen:
            problems.append(f"{name}: missing `## {h}`")
    syntax = dict(secs[1:]).get("Syntax", "")
    if "begin generated: syntax" not in syntax:
        for missing in syntax_words_left_out(syntax, table_forms(word, words)):
            problems.append(
                f"{name}: the syntax leaves out `{missing}`, which the built-in table's form has"
            )
    for h, body in secs[1:]:
        if h in SOURCED:
            problems += source_problems(name, h, body, requirements, rows)
    problems += [f"{name}: link to {t} leads nowhere" for t in dead_links(path, text)]
    for ex in re.findall(r"<!-- begin generated: example:([^ ]+) -->", text):
        if not EXAMPLE_ID.match(ex) or not ex.startswith(path.stem + "_"):
            problems.append(f"{name}: example {ex} is not named <page>_<n>")
        elif not (REPO / EXAMPLES / f"{ex}.bas").is_file():
            problems.append(f"{name}: example {ex} has no program")
    return problems


def chapter_files() -> list[Path]:
    """The chapters of the reference."""
    return sorted((REPO / CHAPTERS).glob("*.md"))


def refresh_chapter(text: str) -> str:
    """A chapter with each embedded example written again; a chapter has no other generated block."""

    def one(m: re.Match) -> str:
        name = m.group(1)
        if name.startswith("example:"):
            body = example_block(name.split(":", 1)[1])
        else:
            body = f"(no generated text for `{name}` in a chapter)"
        return f"<!-- begin generated: {name} -->\n{body.rstrip()}\n{END_MARK}"

    pattern = re.compile(BEGIN.pattern + r".*?" + re.escape(END_MARK), re.DOTALL)
    return pattern.sub(one, text)


def check_chapter(path: Path, requirements, rows) -> list[str]:
    """A chapter (studies/49 §4): named after a language spec, or `<name>-module` after the spec `library/<name>` of
    a standard module, with a title and a summary, and every paragraph and list item under its headings naming its
    source, as on a page."""
    name = rel(path.relative_to(REPO))
    text = path.read_text(encoding="utf-8")
    problems = []
    specs = {p.parent.name for p in (REPO / SPECS / "language").glob("*/spec.md")}
    specs |= {s.split("/")[1] for s in LANGUAGE_SPECS}
    specs |= {f"{p.parent.name}-module" for p in (REPO / SPECS / "library").glob("*/spec.md")}
    if path.stem not in specs:
        spec = (
            f"library/{path.stem.removesuffix('-module')}"
            if path.stem.endswith("-module")
            else f"language/{path.stem}"
        )
        problems.append(f"{name}: no spec {spec}")
    if refresh_chapter(text) != text:
        problems.append(f"{name}: an example is out of date (run render)")
    if "TODO" in text:
        problems.append(f"{name}: has a TODO")
    secs = sections(text)
    if not re.match(r"# .+\n\n\S", secs[0][1]):
        problems.append(f"{name}: no title and summary before the first heading")
    for h, body in secs[1:]:
        problems += source_problems(name, h, body, requirements, rows)
    problems += [f"{name}: link to {t} leads nowhere" for t in dead_links(path, text)]
    for ex in re.findall(r"<!-- begin generated: example:([^ ]+) -->", text):
        if not (REPO / EXAMPLES / f"{ex}.bas").is_file():
            problems.append(f"{name}: example {ex} has no program")
    return problems


# ---------------------------------------------------------------------------------------------------------------
# The guide (OpenSpec change guide-cookbook): its pages in docs/guide/, each recipe's program in
# tests/guide/recipes/. A recipe page shows its program in a `recipe:<name>` block; only its advice, under "Tips",
# names a source, since the program and its recorded output stand behind the rest.

GUIDE_SOURCED = ("Tips",)
RECIPE_BLOCK = re.compile(r"<!-- begin generated: recipe:([^ ]+) -->")
# The tutorial (OpenSpec change guide-tutorial): chapters `docs/guide/tutorial/<nn>-<name>.md`, each showing its
# programs from tests/guide/tutorial/ in `tutorial:<name>` blocks.
TUTORIAL_BLOCK = re.compile(r"<!-- begin generated: tutorial:([^ ]+) -->")
CHAPTER_PAGE = re.compile(r"^\d\d-[a-z0-9-]+\.md$")
CHAPTER_HEADINGS = ("The whole program", "Try it yourself", "New words")
# A word listed under "New words" as a link to its page: [`WORD`](...).
LINKED_SPAN = re.compile(r"\[(`[^`\n]+`)\]\([^)\s]+\)")
# The topic guides (OpenSpec change guide-topics): pages `docs/guide/topics/<name>.md`, each showing its programs
# from tests/guide/topics/ in `topic:<name>` blocks, and what a tool prints in `transcript:<name>` blocks. A
# paragraph of advice begins with `**Tip.**` and names its source, in any section.
TOPIC_BLOCK = re.compile(r"<!-- begin generated: topic:([^ ]+) -->")
TRANSCRIPT_BLOCK = re.compile(r"<!-- begin generated: transcript:([^ ]+) -->")
TIP_MARK = "**Tip.**"
TOPIC_LAST_HEADING = "In the reference"
# What a topic guide's recording is compared with: qb64rust's own, read before it was accepted.
TOPIC_AGAINST = "its reviewed recording"


def guide_files() -> list[Path]:
    """The guide's pages, its index `README.md` among them."""
    root = REPO / GUIDE
    return sorted(root.rglob("*.md")) if root.is_dir() else []


def refresh_guide_page(text: str) -> str:
    """A page of the guide with each recipe's program written again."""

    def one(m: re.Match) -> str:
        """One generated block, written again from the program or transcript it names."""
        name = m.group(1)
        if name.startswith("recipe:"):
            body = example_block(name.split(":", 1)[1], RECIPES)
        elif name.startswith("tutorial:"):
            body = example_block(name.split(":", 1)[1], TUTORIAL, show_screen=True)
        elif name.startswith("topic:"):
            body = example_block(
                name.split(":", 1)[1], TOPICS, show_screen=True, against=TOPIC_AGAINST
            )
        elif name.startswith("transcript:"):
            body = transcript_block(name.split(":", 1)[1])
        else:
            body = f"(no generated text for `{name}` in the guide)"
        return f"<!-- begin generated: {name} -->\n{body.rstrip()}\n{END_MARK}"

    pattern = re.compile(BEGIN.pattern + r".*?" + re.escape(END_MARK), re.DOTALL)
    return pattern.sub(one, text)


def transcript_block(name: str) -> str:
    """What a tool prints, shown on a topic guide: the commands of `<name>.cmd`, each after a `>` prompt, then the
    text of `<name>.transcript`, in one text block. A `.cmd` line that starts with `#` steers the transcripts' test
    (`crates/driver/tests/it/guide_transcripts.rs`) and is not shown."""
    cmd = REPO / TOPICS / f"{name}.cmd"
    got = REPO / TOPICS / f"{name}.transcript"
    if not cmd.is_file() or not got.is_file():
        return f"Missing transcript `{rel(TOPICS / (name + '.transcript'))}` or its `.cmd`."
    commands = [
        c.strip()
        for c in cmd.read_text(encoding="utf-8").splitlines()
        if c.strip() and not c.strip().startswith("#")
    ]
    text = got.read_text(encoding="utf-8").replace("\r\n", "\n").rstrip("\n")
    lines = [f"> {c}" for c in commands] + ([text] if text else [])
    return "```text\n" + "\n".join(lines) + "\n```\n"


def dead_links(path: Path, text: str) -> list[str]:
    """The relative links of a page that lead to no file."""
    out = []
    for target in re.findall(r"\]\(([^)\s]+)\)", text):
        if re.match(r"[a-z]+:", target) or target.startswith("#"):
            continue
        if not (path.parent / target.split("#")[0]).exists():
            out.append(target)
    return out


def check_guide_page(path: Path, requirements, rows) -> list[str]:
    """The problems of a guide page: stale programs, a TODO, missing programs, sources and dead
    links."""
    name = rel(path.relative_to(REPO))
    text = path.read_text(encoding="utf-8")
    problems = []
    if refresh_guide_page(text) != text:
        problems.append(f"{name}: a program is out of date (run render)")
    if "TODO" in text:
        problems.append(f"{name}: has a TODO")
    for recipe in RECIPE_BLOCK.findall(text):
        if not (REPO / RECIPES / f"{recipe}.bas").is_file():
            problems.append(f"{name}: recipe {recipe} has no program")
    for prog in TUTORIAL_BLOCK.findall(text):
        if not (REPO / TUTORIAL / f"{prog}.bas").is_file():
            problems.append(f"{name}: tutorial program {prog} has no program")
    for prog in TOPIC_BLOCK.findall(text):
        if not (REPO / TOPICS / f"{prog}.bas").is_file():
            problems.append(f"{name}: topic program {prog} has no program")
    for t in TRANSCRIPT_BLOCK.findall(text):
        for ext in (".cmd", ".transcript"):
            if not (REPO / TOPICS / f"{t}{ext}").is_file():
                problems.append(f"{name}: transcript {t} has no file {t}{ext}")
    for h, body in sections(text):
        if h in GUIDE_SOURCED:
            problems += source_problems(name, h, body, requirements, rows)
        else:
            # A paragraph of advice in any other section: it begins with **Tip.** and names its source.
            tips = [b for b in blocks(body) if b.startswith(TIP_MARK)]
            if tips:
                problems += source_problems(
                    name, h or "the title", "\n\n".join(tips), requirements, rows
                )
    problems += [f"{name}: link to {t} leads nowhere" for t in dead_links(path, text)]
    return problems


def check_guide(requirements, rows) -> list[str]:
    """Each page of the guide; every recipe program shown on a page; every recipe page listed in the index."""
    pages = guide_files()
    problems = []
    shown = set()
    for page in pages:
        problems += check_guide_page(page, requirements, rows)
        shown |= set(RECIPE_BLOCK.findall(page.read_text(encoding="utf-8")))
    for bas in sorted((REPO / RECIPES).glob("*.bas")):
        if bas.stem not in shown:
            problems.append(f"{rel(RECIPES / bas.name)}: no page of the guide shows it")
    chapters = chapter_pages()
    problems += check_tutorial(chapters)
    topics = topic_pages()
    problems += check_topics(topics)
    cookbook = [p for p in pages if p.parent == REPO / GUIDE / "cookbook"]
    index = REPO / GUIDE / "README.md"
    if (cookbook or chapters or topics) and not index.is_file():
        problems.append(f"{rel(GUIDE / 'README.md')}: missing")
    elif cookbook or chapters or topics:
        links = [
            (index.parent / t.split("#")[0]).resolve()
            for t in re.findall(r"\]\(([^)\s]+)\)", index.read_text("utf-8"))
        ]
        for page in cookbook + chapters + topics:
            if page.resolve() not in links:
                problems.append(
                    f"{rel(page.relative_to(REPO))}: not listed in {rel(GUIDE / 'README.md')}"
                )
        order = [links.index(p.resolve()) for p in chapters if p.resolve() in links]
        if order != sorted(order):
            problems.append(
                f"{rel(GUIDE / 'README.md')}: lists the tutorial's chapters out of order"
            )
    return problems


def chapter_pages() -> list[Path]:
    """The tutorial's chapters, in their order."""
    root = REPO / GUIDE / "tutorial"
    return (
        sorted(p for p in root.glob("*.md") if CHAPTER_PAGE.match(p.name)) if root.is_dir() else []
    )


@functools.cache
def language_words() -> frozenset[str]:
    """Every word of the inventory."""
    return frozenset(inventory())


def program_lines(bas: Path) -> list[str]:
    """A program's lines as a page shows them: without a first `$CONSOLE:ONLY`, and without leading blanks."""
    lines = bas.read_text(encoding="utf-8").replace("\r\n", "\n").split("\n")
    if lines and lines[0].upper().startswith("$CONSOLE:ONLY"):
        lines = lines[1:]
    return [line.strip() for line in lines]


def quoted_code_problems(name: str, text: str, held: list[list[str]]) -> list[str]:
    """Each fenced `qb64` block of page `name` outside a generated block whose lines, leading blanks aside, are
    not all found in order in one of the `held` programs (each a list of lines, as `program_lines` gives)."""
    problems = []
    prose = re.sub(BEGIN.pattern + r".*?" + re.escape(END_MARK), "", text, flags=re.DOTALL)
    for fence in re.findall(r"```qb64\n(.*?)```", prose, flags=re.DOTALL):
        quoted = [line.strip() for line in fence.split("\n") if line.strip()]
        if not quoted:
            continue
        best = None
        for lines in held:
            j = 0
            for line in lines:
                if j < len(quoted) and line == quoted[j]:
                    j += 1
            best = j if best is None else max(best, j)
        if best is None or best < len(quoted):
            problems.append(
                f"{name}: quoted code that no program of the page holds: {quoted[best or 0]!r}"
            )
    return problems


def topic_pages() -> list[Path]:
    """The topic guides' pages, `docs/guide/topics/*.md`."""
    root = REPO / GUIDE / "topics"
    return sorted(root.glob("*.md")) if root.is_dir() else []


def topic_sources(bas: Path) -> list[Path]:
    """A topic guide's program and the source files of its `.files` folder (the modules it imports, its test
    file), each of which the page's text may quote."""
    files = bas.with_suffix(".files")
    extra = (
        sorted(f for f in files.rglob("*") if f.suffix.lower() in (".bas", ".bi", ".bm"))
        if files.is_dir()
        else []
    )
    return [bas] + extra


def check_topics(pages: list[Path]) -> list[str]:
    """What a topic guide needs beyond a recipe page's rules: a last heading "In the reference" that links to a
    chapter of the reference; code quoted in its text that its programs hold; and every program and transcript
    of tests/guide/topics/ shown by a page."""
    problems = []
    shown: set[str] = set()
    shown_transcripts: set[str] = set()
    chapters_dir = (REPO / CHAPTERS).resolve()
    for page in pages:
        name = rel(page.relative_to(REPO))
        text = page.read_text(encoding="utf-8")
        progs = TOPIC_BLOCK.findall(text)
        shown |= set(progs)
        shown_transcripts |= set(TRANSCRIPT_BLOCK.findall(text))
        parts = sections(text)
        if len(parts) < 2 or parts[-1][0] != TOPIC_LAST_HEADING:
            problems.append(f"{name}: has no last heading {TOPIC_LAST_HEADING!r}")
        else:
            targets = [
                (page.parent / t.split("#")[0]).resolve()
                for t in re.findall(r"\]\(([^)\s]+)\)", parts[-1][1])
            ]
            if not any(t.parent == chapters_dir for t in targets):
                problems.append(
                    f"{name}: {TOPIC_LAST_HEADING!r} links to no chapter of the reference"
                )
        held = [
            program_lines(f)
            for p in progs
            if (REPO / TOPICS / f"{p}.bas").is_file()
            for f in topic_sources(REPO / TOPICS / f"{p}.bas")
        ]
        problems += quoted_code_problems(name, text, held)
    root = REPO / TOPICS
    if root.is_dir():
        for bas in sorted(root.glob("*.bas")):
            if bas.stem not in shown:
                problems.append(f"{rel(TOPICS / bas.name)}: no topic guide shows it")
        for t in sorted(root.glob("*.transcript")):
            if not t.with_suffix(".cmd").is_file():
                problems.append(f"{rel(TOPICS / t.name)}: has no {t.stem}.cmd")
            if t.stem not in shown_transcripts:
                problems.append(f"{rel(TOPICS / t.name)}: no topic guide shows it")
        for c in sorted(root.glob("*.cmd")):
            if not c.with_suffix(".transcript").is_file():
                problems.append(f"{rel(TOPICS / c.name)}: has no {c.stem}.transcript")
    return problems


def check_tutorial(chapters: list[Path]) -> list[str]:
    """What a chapter needs beyond a recipe page's rules: its headings; code quoted in its text that its programs
    hold; words of the language used only once a chapter has introduced them; links to the chapters before and
    after; and every program of tests/guide/tutorial/ shown by a chapter."""
    problems = []
    shown = set()
    introduced: set[str] = set()
    for i, page in enumerate(chapters):
        name = rel(page.relative_to(REPO))
        text = page.read_text(encoding="utf-8")
        progs = TUTORIAL_BLOCK.findall(text)
        shown |= set(progs)
        parts = dict(sections(text)[1:])
        for h in CHAPTER_HEADINGS:
            if h not in parts:
                problems.append(f"{name}: has no heading {h!r}")
        # Code quoted in the text: its lines, in order, in one of the programs the page shows.
        files = [REPO / TUTORIAL / f"{p}.bas" for p in progs]
        problems += quoted_code_problems(
            name, text, [program_lines(bas) for bas in files if bas.is_file()]
        )
        # Words of the language, in the order the chapters introduce them.
        # Only a word whose code span is a link to its page counts as introduced.
        linked = " ".join(LINKED_SPAN.findall(parts.get("New words", "")))
        introduced |= code_words(linked)
        for bas in files:
            if not bas.is_file():
                continue
            used = code_tokens("\n".join(program_lines(bas))) & language_words()
            for word in sorted(used - introduced):
                problems.append(
                    f"{rel(TUTORIAL / bas.name)}: uses {word}, which no chapter up to {page.name}"
                    " lists under New words"
                )
        # The chain: the last paragraph links to the chapters before and after.
        paras = [b for b in re.split(r"\n\s*\n", text.strip()) if b.strip()]
        last = paras[-1] if paras else ""
        targets = {
            (page.parent / t.split("#")[0]).resolve() for t in re.findall(r"\]\(([^)\s]+)\)", last)
        }
        for k in (i - 1, i + 1):
            if 0 <= k < len(chapters) and chapters[k].resolve() not in targets:
                problems.append(f"{name}: its last line does not link to {chapters[k].name}")
    for bas in sorted((REPO / TUTORIAL).glob("*.bas")) if (REPO / TUTORIAL).is_dir() else []:
        if bas.stem not in shown:
            problems.append(f"{rel(TUTORIAL / bas.name)}: no chapter of the tutorial shows it")
    return problems


def check(compiler: Path | None) -> list[str]:
    """Every problem of the reference: stale generated files, availability, pages, chapters, the
    guide, missing pages and examples."""
    words = inventory()
    table = load_words_toml()
    problems = []
    for path, want in generated_files(words).items():
        full = REPO / path
        if not full.is_file() or full.read_text(encoding="utf-8") != want:
            problems.append(f"{rel(path)}: out of date (run render)")
    avail = load_availability()
    if compiler:
        fresh, probe_problems = compute_availability(compiler, words)
        problems += probe_problems
        if availability_json(fresh) != availability_json(avail):
            problems.append(f"{rel(AVAILABILITY)}: out of date (run render --compiler)")
    stems = {p.stem for p in page_files()}
    if set(avail) != stems:
        problems.append(
            f"{rel(AVAILABILITY)}: does not list exactly the pages (run render --compiler)"
        )
    requirements = source_requirements()
    rows = {
        m
        for path in DIVERGENCES
        for m in re.findall(r"^\| ([DQ]-\d{3}) \|", read(path), re.MULTILINE)
    }
    for page in page_files():
        problems += check_page(page, words, avail, requirements, rows)
    for chapter in chapter_files():
        problems += check_chapter(chapter, requirements, rows)
    problems += check_guide(requirements, rows)
    done = set(table.get("done", []))
    required = {w.page for w in words.values() if w.batch in done} | set(table.get("pilot", []))
    for page in sorted(required - stems):
        problems.append(
            f"{rel(ENTRIES / (page + '.md'))}: missing (its batch is done, or it is a pilot page)"
        )
    names = {p.stem for p in (REPO / EXAMPLES).glob("*.bas")}
    chapters = {p.stem: p for p in chapter_files()}
    for ex in sorted(names):
        page = ex.rsplit("_", 1)[0]
        # A standard module's functions have no word pages: their examples are named after its chapter.
        if page not in stems and page.endswith("-module") and page in chapters:
            if f"example:{ex} " not in chapters[page].read_text(encoding="utf-8"):
                problems.append(f"{rel(EXAMPLES / (ex + '.bas'))}: its chapter does not show it")
        elif page not in stems:
            problems.append(f"{rel(EXAMPLES / (ex + '.bas'))}: no page {page}")
        elif f"example:{ex} " not in (REPO / ENTRIES / f"{page}.md").read_text(encoding="utf-8"):
            problems.append(f"{rel(EXAMPLES / (ex + '.bas'))}: its page does not show it")
    return problems


def render(compiler: Path | None) -> list[str]:
    """Writes the generated files and refreshes the generated blocks of every page, chapter and
    guide page. With a compiler, computes the availability first. Returns its problems."""
    words = inventory()
    problems = []
    if compiler:
        avail, problems = compute_availability(compiler, words)
        (REPO / AVAILABILITY).parent.mkdir(parents=True, exist_ok=True)
        (REPO / AVAILABILITY).write_text(availability_json(avail), encoding="utf-8", newline="\n")
    avail = load_availability()
    for path, text in generated_files(words).items():
        (REPO / path).parent.mkdir(parents=True, exist_ok=True)
        (REPO / path).write_text(text, encoding="utf-8", newline="\n")
    for page in page_files():
        text = page.read_text(encoding="utf-8")
        word = next((w.word for w in words.values() if w.page == page.stem), None)
        if word:
            new = refresh(text, word, words, avail)
            if new != text:
                page.write_text(new, encoding="utf-8", newline="\n")
    for chapter in chapter_files():
        text = chapter.read_text(encoding="utf-8")
        new = refresh_chapter(text)
        if new != text:
            chapter.write_text(new, encoding="utf-8", newline="\n")
    for page in guide_files():
        text = page.read_text(encoding="utf-8")
        new = refresh_guide_page(text)
        if new != text:
            page.write_text(new, encoding="utf-8", newline="\n")
    return problems


# ---------------------------------------------------------------------------------------------------------------
# Overlap with the wiki


def wiki_plain(text: str) -> tuple[str, list[str]]:
    """The prose and the code lines of a wiki page, markup removed."""
    code: list[str] = []
    for block in re.findall(r"\{\{CodeStart\}\}(.*?)\{\{CodeEnd\}\}", text, flags=re.DOTALL):
        code.extend(strip_wiki(block).splitlines())
    prose = re.sub(r"\{\{CodeStart\}\}.*?\{\{CodeEnd\}\}", " ", text, flags=re.DOTALL)
    return strip_wiki(prose), code


def strip_wiki(text: str) -> str:
    """Wikitext with its templates, links, tags and quote marks reduced to plain text."""
    text = re.sub(r"\{\{[A-Za-z]+\|([^}|]*)(?:\|[^}]*)?\}\}", r"\1", text)
    text = re.sub(r"\{\{[^}]*\}\}", " ", text)
    text = re.sub(r"\[\[(?:[^|\]]*\|)?([^\]]*)\]\]", r"\1", text)
    text = re.sub(r"<[^>]+>", " ", text)
    return text.replace("'''", "").replace("''", "")


def shingles(text: str, n: int) -> set[tuple[str, ...]]:
    """The runs of `n` words of the text, in lower case."""
    words = re.findall(r"[a-z0-9$_]+", text.lower())
    return {tuple(words[i : i + n]) for i in range(len(words) - n + 1)}


def norm_code(lines: list[str]) -> list[str]:
    """The program's lines in lower case with spaces folded, without blank lines and comments."""
    out = []
    for line in lines:
        s = " ".join(line.strip().lower().split())
        if s and not s.startswith("'"):
            out.append(s)
    return out


def page_prose(text: str) -> str:
    """A page's text without its generated blocks, comments and code blocks."""
    text = re.sub(BEGIN.pattern + r".*?" + re.escape(END_MARK), " ", text, flags=re.DOTALL)
    text = re.sub(r"<!--.*?-->", " ", text, flags=re.DOTALL)
    return re.sub(r"```.*?```", " ", text, flags=re.DOTALL)


def overlap(wiki: Path, prose_words: int = 10, code_lines: int = 6) -> list[str]:
    """The places where a page shares `prose_words` words, or an example program `code_lines` lines,
    with the wiki cache."""
    if not wiki.is_dir():
        raise SystemExit(
            f"no wiki cache at {wiki}: fetch it with tools/wiki/fetch_wiki.py (local only)"
        )
    wiki_prose: set[tuple[str, ...]] = set()
    wiki_runs: set[tuple[str, ...]] = set()
    owner: dict[tuple[str, ...], str] = {}
    for page in wiki.glob("*.wikitext"):
        prose, code = wiki_plain(page.read_text(encoding="utf-8", errors="replace"))
        for s in shingles(prose, prose_words):
            wiki_prose.add(s)
            owner.setdefault(s, page.name)
        lines = norm_code(code)
        for i in range(len(lines) - code_lines + 1):
            run = tuple(lines[i : i + code_lines])
            wiki_runs.add(run)
            owner.setdefault(run, page.name)
    problems = []
    for page in page_files() + guide_files():
        name = rel(page.relative_to(REPO))
        hits = shingles(page_prose(page.read_text(encoding="utf-8")), prose_words) & wiki_prose
        for s in sorted(hits)[:3]:
            problems.append(
                f"{name}: shares {prose_words} words with wiki {owner[s]}: {' '.join(s)}"
            )
    progs = [sorted((REPO / folder).glob("*.bas")) for folder in (EXAMPLES, RECIPES, TUTORIAL)]
    # A topic guide's programs, with the modules and test files of their `.files` folders.
    progs.append(sorted((REPO / TOPICS).rglob("*.bas")))
    for bas in [b for group in progs for b in group]:
        lines = norm_code(bas.read_text(encoding="utf-8").splitlines())
        for i in range(len(lines) - code_lines + 1):
            run = tuple(lines[i : i + code_lines])
            if run in wiki_runs:
                problems.append(
                    f"{rel(bas.relative_to(REPO))}: shares {code_lines} lines with wiki {owner[run]}"
                )
                break
    return problems


# ---------------------------------------------------------------------------------------------------------------


def main(argv: list[str] | None = None) -> int:
    """Runs the command, or with `--check` reports every problem; returns 1 when there are
    problems."""
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument(
        "command", nargs="?", choices=("inventory", "evidence", "skeleton", "render", "overlap")
    )
    ap.add_argument("word", nargs="?")
    ap.add_argument(
        "--check", action="store_true", help="write nothing; exit 1 when anything is out of date"
    )
    ap.add_argument("--compiler", type=Path, help="qb64rust, to compute which forms compile")
    ap.add_argument("--wiki", type=Path, default=REPO / WIKI)
    args = ap.parse_args(argv)
    if args.check:
        problems = check(args.compiler)
        for p in problems:
            print(p)
        print(f"reference: {len(page_files())} pages, {len(problems)} problems")
        return 1 if problems else 0
    if args.command == "inventory":
        words = inventory()
        (REPO / INVENTORY).parent.mkdir(parents=True, exist_ok=True)
        (REPO / INVENTORY).write_text(inventory_json(words), encoding="utf-8", newline="\n")
        print(
            f"{len(words)} words on {len({w.page for w in words.values()})} pages: {rel(INVENTORY)}"
        )
        return 0
    if args.command in ("evidence", "skeleton") and not args.word:
        ap.error(f"{args.command} needs a word")
    if args.command == "evidence":
        sys.stdout.reconfigure(encoding="utf-8")
        sys.stdout.write(evidence(args.word))
        return 0
    if args.command == "skeleton":
        print(rel(skeleton(args.word).relative_to(REPO)))
        return 0
    if args.command == "render":
        problems = render(args.compiler)
        for p in problems:
            print(p)
        return 1 if problems else 0
    if args.command == "overlap":
        problems = overlap(args.wiki)
        for p in problems:
            print(p)
        print(f"overlap: {len(problems)} problems")
        return 1 if problems else 0
    ap.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())

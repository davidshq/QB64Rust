# The language specification's tool

`specification.py` refreshes the parts of the specification in `docs\specification\` that come from elsewhere, and
checks the rest. The plan is `docs\studies\67-language-specification.md`; the OpenSpec change is
`language-specification`.

```
python tools\specification\specification.py render    # refresh the chapters' grammar, the open marks, the lists
python tools\specification\specification.py --check   # what check's step `specification` runs
```

## What `render` writes

- **The grammar in a chapter.** A chapter shows productions between `<!-- grammar: Expression Operand -->` and
  `<!-- end grammar -->`. `render` writes there the productions named, as `docs\specification\grammar.md` holds
  them. The grammar has one home: edit `grammar.md`, then run `render`.
- **The open marks.** A rule with `<!-- open: Q7 -->` gets `(open: Q7)` after its name, so that a reader sees it.
- **The first page's lists**: which chapters are written, the rules under Not fixed with their text (appendix C),
  and the open rules.

## What `--check` finds

It fails, naming the file and the rule or the heading, when:

- a rule's name is not of the form `<chapter>.<section>.<number>`, does not start with its chapter's word, is used
  twice, or is in `retired.md`;
- a rule names no source, or a source that does not exist. A source is what a reference page's `src:` may name:
  a requirement of a spec, a divergence row or a file. A file is named without line numbers, so that
  `tools\reference\shift_citations.py` has nothing to move here;
- a rule names no test and does not say `none`, or names a test file or program that does not exist;
- a rule stands under Examples or Remarks;
- a section has a heading other than Syntax, Examples, Semantics, Exceptions, Not fixed and Remarks, or has them
  out of order;
- a chapter's grammar, an open mark or a list of the first page is not what `render` would write;
- the text of a page names a rule that no chapter holds;
- a link leads nowhere.

Appendix B, `docs\specification\appendix-qb64pe.md`, is written by hand. `--check` reads it for its links and the
rules it names.

It prints the number of rules, of rules without a test and of open rules.

It cannot find a rule whose sentence has become wrong. Only a test of that rule does.

## The form of a rule

```
- `expr.prec.2` Binary operators of one level group from the left. `2 ^ 3 ^ 2` is 64.
  <!-- src: language/numeric-semantics "Power" -->
  <!-- test: crates\syntax\tests\it\parser.rs -->
```

A rule is a list item whose first code span is a name with dots. Its comments are on the indented lines below it.
`src:` and `test:` take several items separated by `;`. A list item that is no rule must not start with a code span
that holds a dot.

The chapters' words: `notation`, `source`, `meta`, `type`, `decl`, `conv`, `expr`, `const`, `assign`, `flow`,
`proc`, `array`, `module`, `error` (`CHAPTERS` in `specification.py`).

## Tests

```
python -m unittest discover -s tools\specification -p "test_*.py"
```

The grammar's own test, which holds `grammar.md` to the parser, is in Rust: `crates\syntax\tests\it\grammar.rs`.

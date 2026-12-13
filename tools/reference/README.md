# The language reference's tool

`reference.py` lists the words the language reference needs, gathers what the repository knows about each one,
fills the parts of a page that come from data, and checks the rest. The plan is `studies\49`; the OpenSpec change
is `language-reference`, whose `tasks.md` holds the batches.

The pages are in `docs\reference\entries\`, one per word. The examples are in `tests\reference\examples\`, one
program each, recorded with `qb64pe.exe` (`tests\reference\README.md`).

```
python tools\reference\reference.py inventory          # write docs\reference\inventory.json
python tools\reference\reference.py evidence LEFT$     # what the repository knows about one word
python tools\reference\reference.py skeleton LEFT$     # write a new page with its generated blocks
python tools\reference\reference.py render --compiler target\release\qb64rust.exe   # refresh what is generated
python tools\reference\reference.py --check --compiler target\release\qb64rust.exe  # what check's step runs
python tools\reference\reference.py overlap            # compare with the wiki cache (local only)
```

## The one rule

**Nothing on a page is written from memory.** Every rule under "Behavior" and "Errors" names its source in a
`<!-- src: … -->` comment, and every example is a program that was compiled, run and recorded. When the sources
do not answer a question, measure it with a new verification program, or leave the sentence out. *Why:* a
model's memory of QB64 is the QB64 wiki, which is partly wrong for this compiler and has no license, so its text
must not be copied (`DECISIONS.md` 2026-10-02).

## The words

`inventory` takes the words from four sources:

- the built-in table, `tools\builtins\builtins.json` (statements and functions);
- the parser's reserved words, `crates\syntax\src\parser\keywords.rs`;
- the formatter's spellings, `crates\format\src\words.rs` (the metacommands come from here);
- the hand-written word lists of the VS Code grammar, `vscode\syntaxes\qb64rust.tmLanguage.json`.

`words.toml` holds what those cannot say:

| Table | What it holds |
|---|---|
| `done` | The batches whose pages must all exist. `--check` fails on a missing page of a batch named here |
| `pilot` | Pages required whatever `done` says |
| `compounds` | Two words that are one statement (`LINE INPUT`). The first word alone does not match them |
| `linux_less` | The words that do less on Linux, each with a paragraph "On Linux" on its page; the appendix of what is not supported lists them |
| `batches` | The name of each batch of `studies\49` §7 |
| `spec_batch` | The batch of each spec. A word goes to the batch of the spec that names it most |
| `prefix` | The batch of every word that starts so (`_SND`, `_MOUSE`) |
| `area` | The batch of one word, where neither a prefix nor the specs give it rightly |
| `page` | A word covered on another word's page (`THEN` on `if`) |
| `extra` | Words no source lists (`$NOPREFIX`, the compounds) |
| `skip` | Words that get no page, each with why |

The batch a word gets is a first guess. A batch's session moves a word with `[area]` when its page belongs
elsewhere, and adds `[page]` rows for helper words. `inventory.json`'s `one_source` lists the words only one
source names: a person decides whether each needs a page.

A page's file name is the word in lower case, a leading `$` written `meta-` and a trailing `$` written `-str`:
`left-str.md`, `meta-include.md`, `_memcopy.md`, `line-input.md`.

## Writing a page

1. Run `evidence <WORD>` for each word of the page and read the whole pack. It holds the word's entries in the
   built-in table, every requirement of the language specs that names it (the most specific first), the recorded
   programs that use it with each family's line from `verification\README.md`, its call-site programs, and the
   rows of the two divergence registers and of the someday list (`docs\todo\someday\`) that name it.
2. Open the recorded programs the page will rest on: the `.bas`, its `.out.txt` or `.output`, and for a
   rejection its `.compile.txt`. Compile a rejected program with `qb64rust -z --no-settings <file> -o <scratch>`
   to get QB64Rust's own message: the page gives that one, not QB64pe's.
3. Run `skeleton <WORD>`, then write the page. Its layout:

   | Heading | Required | What goes there |
   |---|---|---|
   | `# WORD` and a summary | yes | One or two sentences: what it does. A hover will show this |
   | `## Syntax` | yes | Generated for a built-in, or written by hand where the table's form reads badly; written by hand for a keyword |
   | `## Arguments` | | Each argument: what it is, its type |
   | `## Result` | | A function's result |
   | `## Behavior` | yes | One rule per paragraph or list item, each with its `src:` |
   | `## Errors` | | Compile errors with QB64Rust's message, run-time errors with their numbers, each with its `src:` |
   | `## Differences` | | From QB64pe (a `D-0nn` row), QB 4.5 (a `Q-0nn` row), with a fix on, on Linux |
   | `## The OpenGL routines` | | On `_gl.md` only: the block `opengl`, generated from `crates\sema\src\gl_table.rs` |
   | `## Availability` | yes | Generated |
   | `## Example` | | Generated from the example programs |
   | `## See also` | yes | Related words, each as code: `render` makes each one that has a page a link to it |

4. Write the example as `tests\reference\examples\<page>_<n>.bas`: `$CONSOLE:ONLY` on its first line (the page
   leaves it out), the common use, a few lines, ending with `END`. A file it includes goes in
   `<page>_<n>.files\`, and the page shows it. Build and run it with `qb64rust` first and read its output.
   An example that needs a window can draw on an image and print its pixels (`line_1.bas`).
5. Record the examples with `qb64pe.exe`, add them to `tests\reference\pass.list`, and compare them with
   `qb64rust` (`tests\reference\README.md`).
6. Run `render --compiler …`, `--check --compiler …` and `overlap`.

### The `src:` comment

It ends the paragraph or list item it belongs to, with no blank line between. It names one source or several,
separated by `;`:

| Form | Example | Checked |
|---|---|---|
| A spec requirement | `language/builtin-functions "Names and arity"` | The spec has a requirement of that heading |
| A recorded program, without `.bas` | `verification\v20_c_string_edges` | The file exists |
| Code read, not measured | `read: libqb\internal\c\libqb.cpp:490-509` | The file exists, and has the lines, so a range past its end (code moved away) fails; a range inside it is not compared with the code |
| A divergence row | `D-012`, `Q-037` | The row exists |

Only `language/*` specs and `compiler/pipeline`, `compiler/fixes` and `compiler/lints` are about the language;
`evidence` reads only those. A source may still be a requirement of any spec, such as `compiler/format`; cite a
tool's spec only for what that tool does, as the page `$FORMAT` does for the formatter. A sentence that ends
with a colon and introduces a list needs no source. A source that is only code read (`read:`) says so: the
page should not present it as measured.

### A probe

`<!-- probe: PRINT FRE(-1) -->` on a page is one more line that `render --compiler` compiles for the
availability (`" : "` separates statements). It may be rejected: the availability then says so. A call-site
program or an example must compile; one that does not is a problem.

## Writing a chapter

A chapter, `docs\reference\chapters\<spec>.md`, tells how one area of the language works as a whole. It is
named after its spec under `openspec\specs\language\`, or `pipeline`, `fixes` or `lints` for the compiler specs
`evidence` reads, and written from that spec and the area's pages. It has a
title and a summary, then headings of its own choosing. Every paragraph, list item and table under a heading
ends with its `src:` comment, as on a page. It links to the pages (`../entries/<page>.md`) rather than
repeating them. It may embed an existing example with `<!-- begin generated: example:<id> -->` and
`<!-- end generated -->`; it has no other generated block. The index lists the chapters.

## The guide

The guide, `docs\guide\`, stands beside the reference: it shows one good way to do a task, and links to the
reference for the rules (`studies\59`; OpenSpec change `guide-cookbook`; spec `testing/guide`). Its index is
`docs\guide\README.md`. A recipe is a page `docs\guide\cookbook\<name>.md` with a title that names the task, one
sentence on what the program does, its program in `<!-- begin generated: recipe:<name> -->` and
`<!-- end generated -->`, then "How it works" and, where it gives advice, "Tips". The program is
`tests\guide\recipes\<name>.bas`, recorded as an example is (`tests\guide\README.md`); `render` writes it into
the block with its output, or the reason it is not run.

Only "Tips" needs sources: each of its paragraphs and list items ends with a `src:` comment, as a rule on a page
does. "How it works" explains the program shown above it. `--check` fails when a page's program is out of date or
missing, when a program in `tests\guide\recipes\` is shown on no page, when a link leads nowhere, when a tip has
no source or a source does not exist, when a page holds `TODO`, and when a recipe page is not linked from the
index. `overlap` compares the guide's pages and programs with the wiki cache too.

The tutorial (OpenSpec change `guide-tutorial`) is a page per chapter, `docs\guide\tutorial\<nn>-<name>.md`,
read in order. A chapter shows its programs in `<!-- begin generated: tutorial:<name> -->` blocks, from
`tests\guide\tutorial\<name>.bas`. Every one runs in a window with a `.keys` script, and when the window ends as
text, `render` writes the text it shows at the end, typed answers included, below the program. A chapter has the
headings "The whole program", "Try it yourself" and "New words". On top of a recipe page's rules, `--check` fails:

- when a `qb64` block in the chapter's own text holds a line that is not in one of the chapter's programs, in the
  same order (leading blanks aside);
- when a program uses a word of the language that no "New words" of its chapter or an earlier one names in a code
  span that links to the word's page;
- when the chapter's last paragraph does not link to the chapters before and after it;
- when the index lists a chapter out of order or not at all, or a program of `tests\guide\tutorial\` is shown in
  no chapter.

A topic guide (OpenSpec change `guide-topics`) is a page `docs\guide\topics\<name>.md` that teaches one area in
steps: a title, a first paragraph that says what the reader will build, sections that each add one step, and a
last heading "In the reference" that links to the reference's chapters. Its programs are
`tests\guide\topics\<name>.bas`, written for the edition `next` and judged by `qb64rust`'s own recordings
(`tests\guide\README.md`). A page shows a program in `<!-- begin generated: topic:<name> -->` and
`<!-- end generated -->`. `render` writes the program, the source files and the `qb64rust.toml` of its `.files`
folder, and its output, or the screen it leaves and its keys, compared with "its reviewed recording".

A page shows what a tool prints in `<!-- begin generated: transcript:<name> -->` and `<!-- end generated -->`.
`render` writes the commands of `tests\guide\topics\<name>.cmd`, each after a `>` prompt, then the text of
`<name>.transcript`, in one `text` block. A line of the `.cmd` that starts with `#` steers the transcripts' test
and is not shown. The test, `crates\driver\tests\it\guide_transcripts.rs`, runs the commands and compares; its
first comment says how.

A paragraph of advice may stand in any section of any page of the guide. It begins with `**Tip.**` and ends with
a `src:` comment, as a paragraph under "Tips" does. On top of a recipe page's rules, `--check` fails:

- when a paragraph that begins with `**Tip.**` has no source, or a source that does not exist;
- when a topic guide's last heading is not "In the reference", or that section links to no chapter of
  `docs\reference\chapters\`;
- when a `qb64` block in the page's own text holds a line that is not in one of its programs, in the same order
  (leading blanks aside). The source files of a program's `.files` folder count as programs too, so the text may
  quote a `SUB` of a module;
- when a `topic:` block names no program, or a `transcript:` block no `.cmd` or `.transcript`;
- when a program or a transcript of `tests\guide\topics\` is shown on no page, or a `.transcript` has no `.cmd`
  (or the other way round);
- when the index does not list a topic guide.

## What is generated

`render` writes the blocks between `<!-- begin generated: … -->` and `<!-- end generated -->` (`syntax`,
`availability`, `example:<id>`, and `opengl`, the table of the OpenGL routines), the index
`docs\reference\README.md`, `inventory.json` and the appendices of `docs\reference\`: `appendix-constants.md`
(from `builtins.json`), `appendix-errors.md` (from libqb's `error_handle.cpp`, and the calls of `error(n)` in
libqb and `crates\codegen-cpp`, which say which errors only `ERROR n` raises), `appendix-reserved.md` (from
`keywords.rs`), `appendix-metacommands.md` (from the inventory), `appendix-unsupported.md` (from
`docs\todo\someday\qb64pe-features.md`, "Deferred QB64pe features", and `words.toml`'s `linux_less`, the words that do less on Linux), `appendix-types.md` (from the output of `verification\v82_o1_types` and the C++ back
end's `c_type`), `appendix-keys.md` (from libqb's `keyboard.h` and `keyboard.cpp`) and `appendix-cp437.md` (from
the output of `verification\v82_p1_mapunicode_table`). The table `opengl` takes what each routine does from
`gl_summaries.toml`, written by hand, and links each to Microsoft's page of it.
`coming-from-qb64pe.md` and `coming-from-qb45.md` are hand-written, brief overviews; update them when a new
divergence changes what a user moving from either compiler needs to know. `glossary.md`, the glossary of BASIC
terms for readers new to BASIC, is hand-written too; each term links to the page or chapter that has its rules. An edit of a generated file's source needs a `render`, or `--check` fails. With `--compiler` it
also writes `tests\reference\availability.json`: for each page, how many of the programs that use its words
compile, and the messages of the others. Never edit a generated block by hand: `--check` fails on it.

`--check` fails when a generated block, an embedded example or a generated file is out of date; when a rule has no
source or a source does not exist; when a required heading is missing, the headings are out of order or a page
holds `TODO`; when a hand-written "Syntax" of a built-in leaves out a word of the built-in table's form (a word
that starts with `_`, such as `_SMOOTH`, or `STEP`); when a link leads nowhere; when a page has no word or an
example has no page; and when a page of a `done` batch or a pilot page is missing. It checks a chapter in the
same way: its sources, its links, its embedded examples, a `TODO`, and that a spec of its name exists. With `--compiler` it computes the availability
again and fails when it changed.

`render` also writes `crates\lsp\src\help_table.rs`, for the language server's hover. It holds each page of
`entries\` with the first sentence of its summary, and each word of the inventory with its page. The hover shows a
word's sentence only when the sentence is about the word: the page is the word's own, or a code span of the
sentence starts with the word (`_MAX` on the page of `_MIN`, but not `TO` on the page of `FOR`). So the first
sentence of a summary is what a hover shows: keep it whole and plain.

## The overlap check

`overlap` reads the wiki cache (`tools\wiki\cache\pages`, fetched by `tools\wiki\fetch_wiki.py`, not in the
repository) only to compare. It fails when a page shares a run of 10 words of prose with a wiki page, or an
example shares 6 lines of code with a wiki example. Run it before handing over a batch. It writes nothing.

## What a batch reports

The pages written; each sentence left out for want of a source; the programs added; and what writing the pages
found. A recording that `qb64rust` does not match, a spec that says the opposite of a recording, or a measured
difference that no divergence row records is not fixed in the batch: it is a line in the report, a `SOMEDAY.md`
row where it is a compiler matter, and the page says what the compiler does today.

## When cited lines move

A page cites code by line: `read: libqb\internal\c\libqb.cpp:454-473`. When a change adds or removes lines of a
cited file above a citation, run this before the commit:

    python tools\reference\shift_citations.py

It compares each cited file at `HEAD` (`--base <rev>` for another commit) with the working tree's, and rewrites
the citations in the pages' `src:` comments. A renamed file gets its new name. It prints each citation it
rewrites. Two notes need a reader:

- "read it again": lines inside the cited range changed. The range was kept around them.
- "not moved": the file is gone, or the range's first or last line was removed. The citation is left as it was.

A citation is moved only while it is as `HEAD` left it; one edited by hand is taken to cite the working tree. A
run that rewrites keeps a record, `target\reference\citations.json`: the pages it rewrote and the cited files as
they were. So when more lines change before the commit, the next run moves those pages by the new changes only.
The record counts only at the `HEAD` it was made at.

A second run with nothing new changes nothing. `--check` writes no page and no record, and exits with 1 when a
citation would move; it is the `check` step `citations`, in the quick layer. Then run `reference.py --check`,
which holds every cited range to exist.

## Tests

`test_shift_citations.py` for the script above, and `test_reference.py`, in the `tools` step of `check`. The page check and the overlap check run on pages written
under `target\scratch`.

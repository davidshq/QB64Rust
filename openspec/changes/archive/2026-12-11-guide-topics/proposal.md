# Proposal: guide-topics

## Why

The guide has a tutorial and a cookbook of 28 recipes, and each stops early. The tutorial ends with shapes, arrow
keys and one score file. A recipe answers one task and does not say how its words work together, or which of
several words to choose. Topic guides are the guide's third part (`studies\59` §6 step 3; user, 2026-12-03). The
user asked on 2026-12-08 for guides 1 to 5 and 10 of the list in `studies\59` §9 and §9.1.

## What Changes

- A new folder `docs\guide\topics\` holds six topic guides, one page each:

  | Page | What it covers |
  |---|---|
  | `pictures-and-sprites.md` | Loading images, a sprite sheet, transparency, drawing on an off-screen image, layers, freeing |
  | `keyboard-mouse-controllers.md` | Which of `INKEY$`, `_KEYHIT` and `_KEYDOWN` to use when, the mouse loop, a game controller, one input layer for all three |
  | `sound-and-music.md` | Effects against music, playing a sound over itself, volume, `PLAY` in the background, freeing |
  | `saving-and-loading.md` | Text, binary and record files and when to use each, a settings file, a saved game, a missing or damaged file |
  | `growing-a-program.md` | SUBs and types as a program grows, a project file with `edition = "next"`, splitting it into modules, lints, unit tests |
  | `finding-a-bug.md` | From a program that goes wrong: warnings, `_ASSERT`, the call stack of a run-time error, recorded values, a unit test, the debugger |

- **The programs are written for the `next` edition**, the modern language, and are not recorded with
  `qb64pe.exe` (user, 2026-12-08; `DECISIONS.md`). Each lives in `tests\guide\topics\` and is judged by an output
  or a screen of `qb64rust` that was reviewed before it was accepted (`design.md`, decision 4). A program uses a
  list, a map, an `ENUM` or a module where that is the good way to do the task. There are about 23 programs. A
  program that needs a person or a device (a sound played aloud, a game controller) is shown and marked as not
  run. The recipes and the tutorial's programs keep their QB64pe recordings.
- Gem Hunt, the tutorial's game, is the worked example of four guides: pictures, saving, growing and finding a
  bug. Each of those guides first teaches its idea with small programs that stand alone, then applies it to the
  game in its last section. The keyboard and sound guides use small programs only, and say in words what to
  change in the game (`design.md`, decision 1; the user chose this form on 2026-12-08).
- A guide may show what a tool prints: the compiler's warnings, a call stack, the result of `qb64rust test`. Such
  a text is a transcript: a file beside the program, which a test of the driver compares with what the command
  prints, and which `render` writes into the page (`design.md`, decision 5).
- `tools\reference\reference.py` learns a topic guide:
  - `render` embeds each program in a `topic:<name>` block and each transcript in a `transcript:<name>` block.
  - `--check` holds a topic guide to a recipe page's rules, and to three more. Code quoted in the text must be
    lines of a program the page shows. A paragraph of advice, marked `**Tip.**`, names its source. The page ends
    with the heading "In the reference", which links to the reference's chapters.
- `docs\guide\README.md` lists the topic guides between the tutorial and the cookbook.
- A new `full` check step, `guide-topics`, runs the topic guides' programs from a list of their own.
- A fact a guide needs that the reference lacks goes into the reference's page first, with its source. Advice
  that rests on a timing (such as "`_DONTBLEND` draws faster") is measured first, and dropped when the
  difference is small (`studies\59` §4).

Not in this change: guides 6, 7, 9, 11 and 12 of `studies\59` §9.1 (the browser, lists and maps, moving a
program to the `next` edition, a bigger game, text screens), and the guides that wait on Unicode strings and on
dependencies. Guide 8, splitting a program into modules, becomes part of `growing-a-program.md`, since modules
are the `next` edition's way to split a program. Also not in this change: rewriting the tutorial and the cookbook
for `next` (a change of its own; user, 2026-12-08), a reference example written for `next`, and the kept copy
of the documentation as it was at release 0.5.0, which the website builds (`design.md`, Open Questions, 4).

One question is open: how a program calls a SUB. The user wants no `CALL`, and a call with parentheses needs an
extension that is not built (`design.md`, Open Questions, 6).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `testing/guide`: gains the topic guides. What a topic guide's page holds, where its programs live and that
  they are judged by a reviewed output of `qb64rust` in the `next` edition, what a transcript is and how it is
  kept right, what `render` writes on the page, what the check rejects on it, and
  where the index lists it.
- `testing/screen-state`: a keys file's step `read`, which waits for the program's next read of its input.

## Impact

- New files: `docs\guide\topics\` (6 pages) and `tests\guide\topics\` (about 23 programs with their recordings,
  their picture and data files, and about 6 transcripts).
- `tools\reference\reference.py`, `tools\reference\test_reference.py` and `tools\reference\README.md`.
- `crates\driver\tests\it\`: a new test file for the transcripts, and `editions.rs`, whose test
  `guide_programs_compile_in_the_next_edition` also reads `tests\guide\topics\`.
- A script that writes the guides' picture files, beside `tools\screen\make_images.py`.
- `tools\screen\screen_state.cpp`: a step `read` for a keys file, which waits for the program's next read of its
  input, so that a state shows Gem Hunt's maze without test lines in the game (`testing/screen-state`).
- `tests\guide\README.md` and `tests\guide\pass.list`.
- `tools\check\steps.py` and `tools\legacy_tests\`: a new step `guide-topics` runs `tests\guide\topics\`, built
  with the runner's new option `--edition next` and compared with its reviewed recordings.
- `docs\guide\README.md`, `docs\QUICKSTART.md`, the reference's pages and glossary where a fact or a term is
  missing, `docs\LAYOUT.md`, `CHANGELOG.md`, `studies\59`.
- `..\qb64rust-website`: its `build.py` already builds every page under `docs\guide\`. A task checks the topic
  guides on the built site. Its branches `guide-cookbook` and `guide-tutorial` are committed and not merged into
  its `main`.
- Machine time: about 23 more programs in the `full` run, in the suites VM, about 10 of them with a window.

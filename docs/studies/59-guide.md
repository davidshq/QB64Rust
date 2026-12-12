# 59 — A guide beside the language reference

**Status:** §8 answered on 2026-12-03; active until the guide is built. The cookbook, step 1 of §6, was built on
2026-12-03 by the OpenSpec change `guide-cookbook`: 28 recipes in `docs\guide\cookbook\`, their programs in
`tests\guide\recipes\`, checked by `reference.py`. The tutorial, step 2, was built on 2026-12-03 by the OpenSpec
change `guide-tutorial`: 10 chapters in `docs\guide\tutorial\` to a maze game, their 20 programs in
`tests\guide\tutorial\`. The topic guides, step 3, are half built: guides 1 to 5 and 10 of §9 were built on
2026-12-11 by the OpenSpec change `guide-topics`, six pages in `docs\guide\topics\`, their 24 programs in
`tests\guide\topics\`. Guides 6, 7, 9, 11 and 12 wait. Next, the tutorial and the cookbook are rewritten for the
`next` edition where that fits (`STATUS.md`).
Started 2026-12-03, when the user decided that the language reference
stays a description of the language, and asked for a study of a separate guide for advice and how-to material
(`studies\58` §6 question 1).

**Question:** what should a guide hold that the reference does not, who is it for, where does it live, how are its
programs kept right, and in what order should it be written?

## 1. What there is now

| Document | What it does |
|---|---|
| `docs\QUICKSTART.md` | Installs the extension or the compiler, then writes, builds, runs, fixes and debugs a first program |
| `docs\MANUAL.md` | The compiler on its own: its options, projects, the settings file, a game in a browser, warnings, tests, coverage, recorded values, the call stack |
| `vscode\README.md` | The VS Code extension |
| `docs\reference\` | One page per word, a chapter per area, the appendices, the two "Coming from" pages and a glossary of BASIC terms |
| `docs\PORTING-PDS.md`, `DIVERGENCES-QB45.md`, `DIVERGENCES-QB64PE.md` | Moving an old program here |

`..\qb64rust-website`'s `build.py` builds the site from these files of a QB64Rust checkout. Nothing is written in
the website's repo itself.

None of them teaches the language from the first line, answers "how do I …?", or gives working advice. The quick
start stops once a program runs. The reference says what each word does in every case, but not which words to
combine for a task.

## 2. What has been asked for

- **`SOMEDAY.md`, group `release`** (user, 2026-11-29): a tutorial from the first line to a small game, and a
  cookbook of short answers ("read a file", "move a sprite", "save a high score"), for people and for AI
  assistants. Each example would be compiled and run by the tests, as the reference's are.
- **`..\basic-renaissance\01-basic-revival.md` §5.3 and §5.4.** I wrote this study on 2026-11-29. It asks for the
  same tutorial and cookbook, and a guide to its proposed modern mode, which is not built. It names the audiences
  (§2.3): learners and teachers, hobby game makers, people who grew up on BASIC, and owners of old programs.
- **`studies\58` §4.2 h**: the working advice the QB64pe wiki gives and the reference will not hold. Examples:
  - keep 32-bit colors in an `_UNSIGNED LONG`;
  - a color written to a file comes out in the byte order B, G, R, A;
  - free images, since they outlive the SUB that made them;
  - `_DONTBLEND` draws faster;
  - `SHELL _HIDE` output can go to a file.
- **`studies\58` §3.2**: the wiki's 45 or so guides and demos. Their subjects show what readers look for: arrays,
  bitmaps, icons and cursors, GIF files, sprite masks, hardware images, game controllers, the DAC palette,
  libraries and the Windows API, the registry, printer settings, an SQL client, e-mail, screen savers.

## 3. Kinds of guide material

| Kind | What it is | Example |
|---|---|---|
| Tutorial | Chapters in order, each building on the last, from the first line to a finished small program | Chapter 6: "Moving a shape with the arrow keys" |
| Cookbook | Short, separate answers to one task each, each a complete program that runs | "Save a high score to a file" |
| Topic guide | A longer explanation of one area and how its words work together | "Images: handles, pages, blending and freeing" |
| Advice | A practice that is not a rule of the language, with its reason | "Free an image when done: it outlives the SUB that made it" |

Advice does not need a section of its own. Each piece belongs in the recipe or topic guide where a reader meets the
problem.

The line between the guide and the reference: **the reference says what a word does in every case; the guide shows
one good way to do a task**, and links to the reference for the rules. A fact the guide needs and the reference
lacks goes into the reference first.

## 4. How to keep it right

The reference's rules carry over:

- **Every program is a test.** Each tutorial step and recipe is a complete program in the repo. It is compiled and
  run by the tests, and its output is recorded with `qb64pe.exe` and compared with `qb64rust`, as the reference's
  examples are (`tests\reference\examples\`). A program that draws is compared by its screen. A program that needs
  a person (a window, a dialog, the network) is shown but marked as not run, as 58 of the reference's pages have no
  example for the same reason.
- **Every claim of advice has a source.** "The byte order B, G, R, A" needs a probe program. "`_DONTBLEND` draws
  faster" needs a timing, and if the difference is small, the advice is dropped.
- **No wiki text.** The QB64pe wiki states no license (`DECISIONS.md` 2026-10-02), and our help does not use it
  (`DECISIONS.md` 2026-12-01). The wiki's subjects may guide what to write; its words and programs do not.
- **A check like the reference's `--check`**: every link leads somewhere, every program exists and is on a test
  list, and no page holds `TODO`.

## 5. Where it lives

| Option | For | Against |
|---|---|---|
| **A. `docs\guide\` in this repo**, built into the website like `MANUAL.md` | Its programs are tested with the compiler that they describe, in the same checkout and change. The site already builds from this repo | More files in this repo |
| B. Written in `..\qb64rust-website` | Keeps this repo smaller | Its README says no pages are written there. Its programs would be tested against a separate checkout |
| C. A VS Code walkthrough | Seen inside the editor | Only a few short steps. It can link to the tutorial, but it cannot hold it |

**Recommended: A.** Option C can come later, as a few steps that link into the tutorial.

Later, the website could run the examples in the browser, since the web target is built (`studies\51`, M9). That
is not needed for a first guide.

## 6. Order and size

1. **The cookbook first**: 25 to 30 recipes on the commonest tasks. Each is short and stands alone. It is quick
   to write and check, and it is what an AI assistant needs most. Candidates, by area:
   - Text and input: read a line, read a number safely, a menu, wait for a key, read the arrow keys.
   - Files: read a whole file, write lines, append a line, save and load a high score, list the files in a folder.
   - Screen: a window of a chosen size, draw shapes, load and show an image, move a sprite without flicker
     (`_DISPLAY`), a frame rate (`_LIMIT`), full screen.
   - Sound: play a sound file, a beep or a tune with `PLAY`.
   - Data: sort an array, split a string, a user type for a record, random numbers.
   - Time: measure time, a countdown.
   - Errors: catch a missing file.
2. **The tutorial next**: about 8 to 10 chapters to a small game of our own design, written for someone who has
   never programmed. Each chapter ends with a program that runs.
3. **Topic guides last**, where the cookbook shows that a short recipe is not enough: images, sound, files and
   records, game controllers, libraries.

Effort, counted in my time (working rule 4): a recipe with its program and recording takes minutes. What stays is
the test time of each program on every run, and the user's time to read each page. Graphics programs cost the most
test time, so the cookbook keeps their number small.

The guide adds a mechanism: its own test list and a check. So it would be an OpenSpec change (working rule 11).

## 7. The panel

The roles: a pragmatic engineer, a QB64 engineer, a compiler/languages engineer, a Rust engineer, a test engineer,
a **technical writer** (the subject is documentation) and a **teacher of beginners** (the tutorial's reader is
new to programming).

- **Pragmatic engineer.** The cookbook first. It is useful from its first recipe, while a tutorial is useful only
  once it reaches its end.
- **QB64 engineer.** People who know QB64 ask about images, `_DISPLAY`, `_LIMIT`, sound and controllers. The
  recipes should cover those.
- **Compiler/languages engineer.** Write the recipes against the language as it is. When the proposed modern mode
  is built, its guide is separate work.
- **Rust engineer.** No Rust is needed. The check is a small extension of `reference.py`, or a sibling of it.
- **Test engineer.** No program without a recording. Graphics recipes are compared by their screen, and kept few.
- **Technical writer.** Short pages, one task each, with the full program first and the explanation after. Link
  to the reference rather than repeating it. One voice and one layout for all recipes.
- **Teacher of beginners.** The tutorial needs a goal from the start (the game), small steps, and a visible result
  at every step. Avoid line numbers and `GOTO` in the tutorial: they are in the reference for old programs.

## 8. Questions for the user

1. Should the guide be written in this repo under `docs\guide\`, and built into the website (option A, §5)?
   Recommended: yes.
2. What order: the cookbook first, then the tutorial, then topic guides (§6)? Recommended: yes.
3. Who is the tutorial for: someone who has never programmed, or a programmer new to BASIC? Recommended: someone
   who has never programmed, since the cookbook already serves programmers.
4. When should it start: now, as an OpenSpec change, or as a `SOMEDAY.md` row after the current work?
   Recommended: the cookbook as the next documentation change.

**The answers** (user, 2026-12-03: "1. Yes 2. Yes 3. someone 4. openspec change"):

1. The guide lives in `docs\guide\` in this repo, and the website builds it.
2. The cookbook comes first, then the tutorial, then topic guides.
3. The tutorial is for someone who has never programmed.
4. The work starts now, as an OpenSpec change.

## 9. Which topic guides

I proposed guides 1 to 6 on 2026-12-03 and guides 7 to 12 on 2026-12-08. The user chose on 2026-12-08
(`DECISIONS.md`): guides 1 to 5 and 10 are the OpenSpec change `guide-topics`, with guide 8 inside guide 5.
They are built (2026-12-11), as `docs\guide\topics\pictures-and-sprites.md`, `keyboard-mouse-controllers.md`,
`sound-and-music.md`, `saving-and-loading.md`, `growing-a-program.md` and `finding-a-bug.md`. Guides 6, 7, 9, 11
and 12 wait for a later change. The panel's views, the recommendations and the questions are
in `archive\59-guide-completed.md`.

The reference already has a chapter per area (`images`, `sound`, `file-io`, `keyboard`, `mouse`, `device-input`,
`external-libraries` and more), and those give the rules. So a topic guide does not describe an area again. It
covers something a reader builds that crosses several areas, and holds the advice that the reference leaves out
(§2). The tutorial stops at shapes, arrow keys and one score file, so the guides pick up from there.

| # | Guide | What it covers | Why |
|---|---|---|---|
| 1 | Pictures and sprites | Loading images, sprite sheets, transparency, drawing on an off-screen image, layers, freeing | The most asked area. It is the home for most of the advice in §2: colors in an `_UNSIGNED LONG`, images outlive their SUB, `_DONTBLEND` if a timing supports it |
| 2 | Keyboard, mouse and controllers | Which of `INKEY$`, `_KEYHIT` and `_KEYDOWN` to use when, the mouse loop, a game controller, one input layer for all three | Three reference chapters and no page that says which to choose |
| 3 | Sound and music | Effects against music, playing a sound over itself, volume, `PLAY` in the background, freeing, what differs in a browser | The two sound recipes stop at "play one file" |
| 4 | Saving and loading data | Text, binary or record files and when to use each, a save-game format, a settings file, a missing or damaged file | The home for the B, G, R, A byte-order advice |
| 5 | Growing a program | SUBs and types as a program grows, `$INCLUDE`, `OPTION _EXPLICIT`, the project file and its `edition = "next"`, modules (guide 8), lints, tests | Nothing stands between the tutorial's one-file game and `MANUAL.md` |
| 6 | Putting a game in a browser | What to change in a desktop game's loop, files, sound and keys. Installing, building, `qb64rust serve` and the hosts are in `MANUAL.md` ("A game in a browser") and the chapter `wasm-target.md` | Only this compiler has it. Those pages give the steps but not the changes to the game |
| 7 | Lists and maps | Which of an array, a list and a map to use, items in square brackets, `FOR EACH`, a list is copied on assignment, counting words | The chapter `collections.md` gives the rules, and no page says when to choose which |
| 8 | Splitting a program into modules | When a file should be a module, what to export, the ways to import, moving an `$INCLUDE` file to a module. Part of guide 5 | Civil War Strategy's trial is a worked case |
| 9 | Moving a program to the `next` edition | What `next` turns on, declaring every variable, the fixes that change what a program does, keeping a name that an extension takes | A new project gets `next`, and an old program fails at each undeclared variable |
| 10 | Finding a bug | The debugger in VS Code, recording the values of variables, the call stack of a run-time error, lints, tests, which lines ran | `QUICKSTART.md` and `MANUAL.md` describe each tool alone. No page starts from a program that goes wrong |
| 11 | Building a bigger game | A title screen, play and game over as states, movement by time and not by frame, collisions, a tile map that scrolls | It crosses guides 1 to 4. The tutorial's game moves a tile per key and has no clock |
| 12 | Text screens | Menus, boxes and forms in `SCREEN 0` | For people who grew up on BASIC |

How the guides are written (user, 2026-12-08): each teaches with small programs that stand alone, and the
guides on pictures, saving, growing a program and finding a bug end with a section that applies the idea to Gem
Hunt. The programs are written for the `next` edition and are not recorded with QB64pe first; this replaces
§4's "recorded with `qb64pe.exe`" for new programs. They use modules and the other new features, and call a SUB
as `Show(3, 4)` (the extension `CALLPARENS`). The rule for a reviewed recording is design 4 of `guide-topics`.

Left out or waiting:

- **Libraries, dependencies and calling C**: until dependencies per project are built (the `[dependencies]`
  table and `qb64rust fetch`).
- **Text and Unicode**: after the three stages of Unicode strings (`studies\62` §7), which change what it says.
- **Moving an old program here**: `PORTING-PDS.md` and the two "Coming from" pages already cover it.
- **The network**: its programs run only in the suites VM, and few readers need it.
- **The QB64pe wiki's Windows subjects** (the registry, printer settings, e-mail, an SQL client, screen savers,
  icons): a small audience, Windows only, and they cannot be run as tests.

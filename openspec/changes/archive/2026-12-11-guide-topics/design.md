# Design: guide-topics

## Context

See `proposal.md` for why. The cookbook and the tutorial (OpenSpec changes `guide-cookbook` and
`guide-tutorial`, both archived 2026-12-03) left what the topic guides build on:

- `tools\reference\reference.py`, section "The guide". `refresh_guide_page` writes `recipe:` and `tutorial:`
  blocks with `example_block`. `check_guide_page` checks a page's blocks, links, tips and `TODO`s. `check_guide`
  checks the index and that every program is shown. `check_tutorial` holds the check of code quoted in a
  chapter's text.
- `tests\guide\`: `recipes\`, `tutorial\`, one `pass.list`, and the step `guide-recipes`, which runs the corpus
  suite with `--corpus-root tests\guide` in the suites VM. The runner finds programs in every folder under that
  root, and runs `qb64rust` with `--no-settings`, so a `qb64rust.toml` beside a program changes no result.
- `tools\screen\`: a window program is compared by the state of its screen at exit, after the steps of its
  `.keys` file. The file has steps for keys (`key`, `hold`, `lift`, `text`) and for the mouse (`mouse`, `press`,
  `release`, `wheel`). It has no step for a game controller.
- A `.norun` program is compiled and never run. The two sound recipes are `.norun`, because the tests would play
  them aloud.
- `editions::guide_programs_compile_in_the_next_edition` (`crates\driver\tests\it\editions.rs`) compiles every
  program of `tests\guide\recipes\` and `tests\guide\tutorial\` with `--edition next`.

- The edition `next` turns on every fix, the extensions group `QB64RUST`, UTF-8 source and declared variables
  (`docs\reference\chapters\editions.md`). So a program built with `--edition next` needs no `$EXTENSIONS` line
  and no `OPTION _EXPLICIT`. `qb64pe.exe` rejects a program that uses an extension.
- A program that differs from QB64pe on purpose is judged today by an output of our own, written only after a
  review: `tests\verification\diverged\<name>.out.txt` (`tests\verification\README.md`). The reference's examples
  of `ENUM`, lists, maps and modules are built and not run, for want of such a rule there.

What is decided:

- The guide lives in `docs\guide\`, and topic guides follow the cookbook and the tutorial (user, 2026-12-03,
  `studies\59` §8).
- The user asked for guides 1 to 5 and 10 on 2026-12-08. The list of guides and what each covers (`studies\59`
  §9 and §9.1) is my proposal; this change takes those six rows as its scope.
- The documentation's programs are written for the `next` edition and are not recorded with QB64pe first. The
  programs recorded until now may stay. Compatibility with QB64pe is still kept, by the compiler and its suites
  (user, 2026-12-08, after the first version of this design; `DECISIONS.md`). This change is the first to follow
  it. The first version of this design recorded every program with `qb64pe.exe` and used no extension.

## Goals / Non-Goals

**Goals:**

- A reader who finished the tutorial, or who knows some BASIC, can build the next thing: a game with pictures,
  sound, more than one way to play it, a saved game, more than one file, and a way to find its bugs.
- Every program a guide shows is written in the modern language, as a new project's program is.
- Every program is run by the tests and compared with a recording that was reviewed, or is marked as not run
  with the reason.
- No tool output on a page that no test compares.
- Every piece of advice names a program or a page that shows it.

**Non-Goals:**

- Describing an area again. The reference's chapters give the rules, and each guide links to them.
- A guide to lists and maps, or to moving an old program to `next` (guides 7 and 9 of `studies\59` §9.1). These
  six guides use a list, a map or an `ENUM` where it is the good way, and link to the reference for its rules.
- Rewriting the tutorial, the cookbook or the reference's examples for `next` (Open Questions, 5).
- A rule for the reference's examples. Decision 4 is written so that it can serve them later, and changes only
  the guide's topic programs now.
- The browser. `sound-and-music.md` does not say what differs in a browser, though `studies\59` §9 row 3 listed
  it: that belongs to guide 6, which is not in this change.

## Decisions

### 1. Small programs first, then Gem Hunt where a test can play it

Each guide teaches its idea with small programs that stand alone, one per step. Four guides then apply the idea
to Gem Hunt in a last section, "In Gem Hunt":

| Guide | What its Gem Hunt does |
|---|---|
| Pictures and sprites | Draws its tiles from a sheet of pictures in place of `LINE` and `CIRCLE` |
| Saving and loading data | Saves the maze, the player's place, the gems left and the moves on a key, and loads them at the start |
| Growing a program | Is split into a main file and modules, with a project file and a test file |
| Finding a bug | Has a planted bug in `CanWalk`, such as a wall at the maze's edge that does not stop the player. A unit test of `CanWalk` finds it |

The other two guides end with "Try it in Gem Hunt": two or three changes described in words, with no code, as
the tutorial's "Try it yourself" does.

- **Keyboard, mouse and controllers.** Gem Hunt waits for one key per move. Keys held down, the mouse and a
  controller want a loop that runs by frames, which is another game.
- **Sound and music.** A Gem Hunt with sound could not be run by the tests, so its 300 lines would be shown
  untested.

Why this form:

- A reader who comes from a search, and skipped the tutorial, can read every guide's small programs without
  learning the game.
- A reader who finished the tutorial has a next step for their own game in every guide.
- Gem Hunt has no clock and no chance, so a `.keys` script still plays each new version to the door, and the
  screen is compared (`guide-tutorial`, design 1).
- Gem Hunt ends on a text screen, "Play again? (Y/N)", so the screen at exit never shows the maze. A new step of
  the keys file, `read`, takes it (the user chose this on 2026-12-11, over a game cut to one maze, test lines in
  the game, or the end screen alone). After the last move's key, `read` waits until the program has taken the
  key and reads its input again, so the maze and "Out in 79 moves!" are drawn, and a `state` after it is
  compared with the rest. It works with QB64Rust's libqb only, which counts the program's reads for `prompt`;
  the guide's topic programs are only built with `qb64rust`. The code is `next_read` in
  `tools\screen\screen_state.cpp`, the step's row is in `tools\screen\README.md`, and the CLI test
  `screen_state_read_after_a_key` shows that a `state` without it comes too early.

In the "In Gem Hunt" section, the text quotes only the `SUB`s that changed. The whole program is in a generated
block at the end of the section, as chapter 10's is. The check of decision 4 holds the quoted `SUB`s to the
program.

*Alternative A: every guide continues Gem Hunt and has no small programs.* Fewer programs. But a reader who
skipped the tutorial must learn a 260-line game first, and two guides do not fit it (above).

*Alternative B: no Gem Hunt at all.* Each guide stands alone, and about 4 fewer window programs run in `full`.
But the tutorial's reader gets no next step, which the teacher's role asked for (`studies\59` §9).

The panel (the roles of `studies\59` §7):

- **Pragmatic engineer.** The mixed form. The four Gem Hunt programs are small changes to a program that exists.
- **QB64 engineer.** Small programs matter most to a reader who knows QB64 and wants one answer. Keep them first.
- **Compiler/languages engineer.** No view on the game. Splitting it into modules (guide 5) is the first use of
  modules in a program a reader can follow whole, and it will show what a module cannot hold yet.
- **Rust engineer.** No Rust view.
- **Test engineer.** The mixed form. Gem Hunt with sound would be an untested program of 300 lines, so leaving
  it out of guide 3 is right.
- **Technical writer.** Quote only what changed, with the whole program at the end. A page that repeats 260
  lines to show 20 new ones is not read.
- **Teacher of beginners.** The "In Gem Hunt" section is what a tutorial reader will turn to. "Try it in Gem
  Hunt" in the other two guides keeps the thread.

Recommended: the mixed form. **Decided by the user on 2026-12-08: the mixed form** ("1. Yes").

### 2. The six guides and their programs

A plan, as the tutorial's table of chapters was. Writing a guide may add, drop or rename a program. The names
are `tests\guide\topics\<name>.bas`.

| Guide | Program | What it shows | How it is tested |
|---|---|---|---|
| `pictures-and-sprites.md` | `sprites-sheet` | One picture file that holds several tiles, each drawn with `_PUTIMAGE` and a source rectangle. `_LOADIMAGE`'s result checked | Screen |
| | `sprites-transparent` | A picture with transparent pixels drawn over a background. A color made transparent with `_CLEARCOLOR` for a picture that has none. `_DONTBLEND` and `_BLEND` | Screen |
| | `sprites-layers` | A background drawn once on an off-screen image (`_NEWIMAGE`, `_DEST`), then copied each frame under the sprites. `_FREEIMAGE`. An image made in a SUB still exists after the SUB returns | Screen, after a fixed number of frames |
| | `sprites-gem-hunt` | Gem Hunt with tiles from a sheet | Screen, after the keys of a maze |
| `keyboard-mouse-controllers.md` | `input-three-ways` | What `INKEY$`, `_KEYHIT` and `_KEYDOWN` each give for the same keys: a letter, an arrow key, a key held | Screen, with `key`, `hold` and `lift` steps |
| | `input-held-keys` | A box that moves while a key is held, with `_KEYDOWN` in a frame loop | Screen. The run ends when the box reaches the wall, so the count of frames does not matter |
| | `input-mouse` | The mouse loop (`WHILE _MOUSEINPUT`), the position, a click on a tile | Screen, with mouse steps |
| | `input-controller` | `_DEVICES`, `_BUTTON` and `_AXIS` for a game controller | `.norun`: needs a controller |
| | `input-layer` | One `FUNCTION` that answers "which way?" from the keys, the mouse or a controller, so the game's loop asks once | Screen, with keys and mouse steps |
| `sound-and-music.md` | `sound-effects` | A sound loaded once, played over itself with `_SNDPLAYCOPY`, its volume, `_SNDCLOSE` | `.norun`: plays aloud |
| | `sound-music` | Music that loops under the effects, paused and stopped | `.norun`: plays aloud |
| | `sound-play-background` | `PLAY` with `MB` while the game's loop goes on | `.norun`: plays aloud |
| `saving-and-loading.md` | `save-settings` | A text file of `name=value` lines, read with defaults when the file or a line is missing | Output |
| | `save-binary` | A `TYPE` written and read with `PUT` and `GET` in a `BINARY` file, with a version number first. The bytes of a 32-bit color in the file | Output |
| | `save-records` | A `RANDOM` file of records: read record n, change it in place | Output |
| | `save-damaged` | A file that is too short or has another version: checked with `LOF` and the version before reading, and the program starts fresh | Output |
| | `save-gem-hunt` | Gem Hunt that saves on a key and loads at the start | Screen. Its `.files` folder holds a saved game, and the keys play from there to the door |
| `growing-a-program.md` | `grow-parameters` | A SUB that takes what it needs as parameters, beside one that reads `DIM SHARED` variables | Output |
| | `grow-type` | One array of a `TYPE` in place of three arrays side by side | Output |
| | `grow-gem-hunt` | Gem Hunt as a main file that imports the modules `maze.bas` and `draw.bas` of its `.files` folder, with a `qb64rust.toml` and `maze_test.bas` | Screen, equal to `c10-gem-hunt`'s after the same keys |
| `finding-a-bug.md` | `bug-average` | A program that prints a wrong average because it divides by the wrong count. Before it, the page shows a misspelled name, which `next` refuses to compile | Output, which is the wrong answer. A transcript `bug-misspelled` shows the compile error |
| | `bug-stack` | A run-time error in a SUB that two places call | A transcript shows the message and the call stack |
| | `bug-assert` | `$ASSERTS` and `_ASSERT` state what must be true, and stop the program where it is not | Output |
| | `bug-gem-hunt` | Gem Hunt, split as in `grow-gem-hunt`, with a planted bug in `CanWalk` and a test of `CanWalk` | Screen, after keys that show the bug. A transcript shows `qb64rust test` failing. The fixed game is `grow-gem-hunt` |

23 programs in this plan: 10 with a window, 8 that print, 4 not run, and `bug-stack`, which only its transcript
runs.

Where the plan uses the modern language (decision 4):

- `input-layer` and the versions of Gem Hunt name the four directions with an `ENUM`.
- `save-settings` keeps the settings in a map from a name to its value, and `save-records` reads its records
  into a list.
- `grow-type` puts its records in a list of a `TYPE`, after showing the array.
- `grow-gem-hunt` and `bug-gem-hunt` are split into modules.
- Every program declares its variables, since the edition asks for it.

What each guide says beyond its programs:

- **Pictures and sprites** is the home of the advice of `studies\59` §2: keep a 32-bit color in an
  `_UNSIGNED LONG`, free an image when done, and `_DONTBLEND` (decision 6). It closes with a short section on
  hardware images, in words, with links to the reference.
- **Keyboard, mouse and controllers** opens with a table: which of the three key words to use for typing text,
  for a menu, for one move per press, and for moving while held.
- **Sound and music** says first that its three programs are not run by the tests, and why.
- **Saving and loading data** opens with a table: text, `BINARY` or `RANDOM`, by what is stored. It is the home
  of the advice that a color written to a file comes out as the bytes B, G, R, A, which `save-binary` prints.
- **Growing a program** follows one path: parameters, a `TYPE`, a project file with `edition = "next"` and what
  it turns on, a module with its `EXPORT` list and `IMPORT`, the warnings, and a first unit test. It links to
  `MANUAL.md` for the options and to the chapter `modules.md` for the rules. One paragraph says that an old
  program splits its files with `$INCLUDE`, with a link to that page. This takes in guide 8 of `studies\59`
  §9.1, "Splitting a program into modules".
- **Finding a bug** starts from a program that goes wrong and uses one tool per section, the cheapest first:
  read the message, turn on the warnings, add an `_ASSERT`, build with `--call-trace`, write a test, step in the
  debugger. The debugger's section is steps in words with a link to `QUICKSTART.md`, "Debug it". Recorded values
  (`--trace-values`) get a paragraph and a link to `MANUAL.md`, with no output shown, since their report comes
  from a Python tool of the repository.

### 3. A topic guide's page

`docs\guide\topics\<name>.md` holds, in this order:

1. A title, and a first paragraph that says what the reader will build and what they should know first, with
   links to the tutorial's chapters or the recipes that teach it.
2. Sections that each add one step. A section explains, shows its program in a `topic:<name>` block, and says
   what to look at in it. A program with a window gets a picture of its recorded screen,
   `docs\guide\topics\<name>.png`, drawn by `tools\screen\state_to_png.py` (the user, 2026-12-11). No check
   finds a picture that is out of date; `tests\guide\README.md` says how to draw one again.
3. For four guides "In Gem Hunt", for the other two "Try it in Gem Hunt" (decision 1).
4. `## In the reference`: links to the reference's chapters for the area, and to the pages of the words the guide
   used most.

Advice stands where the reader meets the problem, not in a section of its own (`studies\59` §3). A paragraph of
advice begins with `**Tip.**` and ends with a `src:` comment, as a paragraph under a recipe's "Tips" does. The
check reads the mark, so advice may stand in any section.

*Alternative: a heading "Tips" at the end, as a recipe has.* A recipe is one screen long, so its tips are near
the program. A topic guide is several screens long, and a tip about freeing images belongs beside the program
that loads them.

Where the code lives: `tools\reference\reference.py`, section "The guide". A new function `check_topics` beside
`check_tutorial` holds the checks of a topic guide's page. `check_guide_page` learns the `**Tip.**` mark, since
it already calls `source_problems` for "Tips".

### 4. The programs and the check

- **Written for `next`.** A program is what a reader would write in a new project, whose `qb64rust.toml` says
  `edition = "next"`. It has no `$EXTENSIONS` line and no `OPTION _EXPLICIT`, and declares every variable. It
  uses a list, a map, an `ENUM` or a module where that is the good way, and an array or an `$INCLUDE` file
  where that is. The guide does not say "QB64pe does this otherwise"; the two "Coming from" pages do.
- **Judged by a reviewed recording of our own.** `qb64pe.exe` records nothing here.
  - A second run of the runner, the `full` step `guide-topics` in `tools\check\steps.py`: corpus root
    `tests\guide`, list `tests\guide\topics\pass.list` (lines `topics/<name>`, as the recipes' list names
    `recipes/<name>`), built with `--edition next`, results in `target\legacy-tests-guide-topics`. It is a step
    of its own, not a second command of `guide-recipes`, since a step is one command.
  - What task 1.4 found in `tools\legacy_tests\run_legacy_tests.py` (2026-12-11): every compile of `qb64rust`
    gets `--fixes off --no-settings` from `fixes_args`, and no option passed an edition. `--fixes off` would also
    turn off the fixes `next` turns on. So the runner gained `--edition next`: with it, a compile gets `--edition
    next --no-settings` in place of `--fixes off`, and the log's first line says `edition next`. `--record`
    takes `--qb64 qb64rust.exe` as it takes `qb64pe.exe`: it runs each program twice and writes what it printed
    or left on the screen.
  - The two commands:

    ```text
    python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\guide --edition next ^
        --qb64 target\release\qb64rust.exe --record --glob "<name>.bas" --results target\legacy-tests-guide-topics
    python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\guide --edition next ^
        --qb64 target\release\qb64rust.exe --list tests\guide\topics\pass.list --results target\legacy-tests-guide-topics
    ```
  - A recording is made by that run with `--record`. It is accepted only after it is read: an `.output` line by
    line against what the page says, a `.screen` as the picture `state_to_png.py` draws from it. The task that
    writes a program names what was looked at.
  - `tests\guide\README.md` says that the folder's recordings are `qb64rust`'s own, how to make one again, and
    that a recording that changes must be read again before it is accepted.
  - A recording made again shows as a diff of its file, which the user sees when staging.
- **What stands behind an output that only we produce.** The suites still compare `qb64rust` with QB64pe on
  every word these programs share with QB64pe, and the families `v81`, `v84` and `v85` judge `ENUM`, modules,
  lists and maps. A guide's recording adds that the page's program, as a whole, does what the page says.
  `grow-gem-hunt` must also leave the screen `c10-gem-hunt` leaves, which QB64pe recorded.

*Alternative: record with `qb64pe.exe` wherever a program happens to use no extension.* It would catch a
difference from QB64pe in those programs. But two kinds of program in one folder need a marker for each, and the
user ruled that the documentation is not recorded with QB64pe first. The suites are where compatibility is held.

*Alternative: a twin in plain QB64 for each program*, as the verification families have. A twin is one more
program per page that no reader sees. The families already have them for each feature.

- **Embedding.** A page embeds a program with `<!-- begin generated: topic:<name> -->`. `refresh_guide_page`
  writes it with `example_block(name, TOPICS)`, where `TOPICS = tests/guide/topics`. A program with a `.files`
  folder shows its source files too, as a recipe does. That is how `grow-gem-hunt`'s modules and its test file reach
  the page. `example_block` shows only `.bas`, `.bi` and `.bm` files today, so it learns `qb64rust.toml`.
- **Quoted code.** The check of code quoted in a chapter's text moves out of `check_tutorial` into a function
  that both `check_tutorial` and `check_topics` call. For a topic guide, the lines of the source files in a
  program's `.files` folder count as the program's lines too, so the text can quote a `SUB` of the module `maze.bas`.
- **Every program is shown, every page is listed.** `check_guide` treats `tests\guide\topics\*.bas` and the pages
  of `docs\guide\topics\` as it treats recipes.
- **No word-order check.** A topic guide is not read in order with the tutorial, and its reader may know BASIC.
- **Style of the programs**, as in the tutorial (`guide-tutorial`, design 5): every variable declared with
  `DIM … AS`, no line numbers, no `GOTO`, no type suffixes. The edition holds the first of these.
- **How a SUB is called.** No program uses `CALL` (user, 2026-12-08). The form the programs use waits for an
  answer: Open Questions, 6. The recommended answer is `Name(args)`, once the extension `call-parens` is built.
  The versions of Gem Hunt then use it too, and differ from `c10-gem-hunt` in their calls until the tutorial is
  rewritten for `next`.
- **Picture and sound files.** The guides' pictures (a sheet of tiles, a sprite with transparent pixels) and
  sounds (a short tone, a few bars) are our own. A script `tools\guide\make_assets.py` writes them into the
  programs' `.files` folders, with the standard library only, as `tools\screen\make_images.py` does. So no file
  comes from elsewhere, and a file can be made again.
- **The lists.** `tests\guide\pass.list` keeps the recipes and the tutorial's programs, recorded with QB64pe.
  `tests\guide\topics\pass.list` holds the topic guides' programs.

### 5. Transcripts

Guides 5 and 10 must show what a tool prints: a warning, a failed test, a call stack. `MANUAL.md` shows such
text by hand, and nothing compares it. In the guide, every shown output is compared (`studies\59` §4).

- A transcript is two files in `tests\guide\topics\`: `<name>.cmd` and `<name>.transcript`.
- `<name>.cmd` holds one command per line, as the reader would type it. A line starts with `qb64rust`, or
  names the program a line before it built. Example, for `bug-stack`:

  ```text
  # builds
  qb64rust bug-stack.bas --call-trace
  bug-stack
  ```

- `<name>.transcript` holds what the commands print: each command's standard output, then its standard error.
  Two pipes cannot keep the order between them, and no command the guides need writes to both.
- A test in a new file `crates\driver\tests\it\guide_transcripts.rs` copies the files of `tests\guide\topics\`
  to a scratch folder of each `.cmd`, runs its commands there and compares. A built program runs with
  `QB64PE_NOPROMPT=y`, so that a run-time error prints its message and ends. Setting `QB64RUST_BLESS=1` writes
  the transcripts in place of comparing them. The folder holds a `qb64rust.toml` with `edition = "next"` under
  `[project]`, so that a reader's command builds in `next` as the page says.
- A `.cmd` line that starts with `#` is not shown on the page. `# builds` marks commands that build a program,
  and `# in <program>` copies the contents of `<program>.files` into the scratch folder (for `qb64rust test` on
  `grow-gem-hunt`'s `maze_test.bas`).
- What the three kinds of command print (task 1.3, 2026-12-11, read by hand):
  - A compile error, such as a misspelled name in `next`: standard output, exit status 1, paths relative to the
    folder, nothing built. Warnings cannot be had without a build: `-z -w` prints the full path of its C++
    folder, and `--report warnings` prints a table of every warning's count. So only a compile error builds
    nothing.
  - `qb64rust -w` with a settings file: `settings from <full path>\qb64rust.toml`, then the warnings, on
    standard output; the build itself prints `building <full path>\<name>.exe` and the executable's path.
  - A program built with `--call-trace` that stops: the message and the call stack on standard error, with
    paths relative to the folder and no time.
  - `qb64rust test`: on standard output, one line per test with its time, `(0.18 s)`, in the order the tests
    end, so two runs of several tests can differ. A failed test adds `its folder is kept: <full path>`, under
    the temporary folder and the user's name.
- So the test writes the same text on every machine (the user chose this on 2026-12-11, against changing the
  compiler's output): the scratch folder's path is left out (`settings from qb64rust.toml`, `building
  bug-stack.exe`); the kept folder is written `<temp>\qb64rust-test\…\tests\<test>\temp`; and a time is kept as
  recorded but compared masked. A `.cmd` that runs several tests adds `--jobs 1`, so their order is fixed.
- A transcript whose commands build nothing, which is only a compile error, is compared in the ordinary test
  run. One marked `# builds` is in a test marked `#[ignore]`, as the tests of `call_trace.rs` and
  `unit_tests.rs` are, and runs with the CLI tests that build.
- A page embeds a transcript with `<!-- begin generated: transcript:<name> -->`. `render` writes the commands,
  each after a `>` prompt, and the text below them, in one `text` block.
- Transcripts are recorded and compared on Windows. A path in a transcript is relative to the program's folder.
  The test fails for a transcript that holds a drive letter or a path above that folder, so no local path
  reaches the repo (`AGENTS.md`, human rule 2).

*Alternative: show tool output by hand, as `MANUAL.md` does.* It costs nothing now. But a message's words can change with any change
to the compiler, and a guide whose reader compares their screen with the page should not show old words.

*Alternative: a check step of its own.* The driver's tests already build and run programs and compare text. A
test file there is less to keep than a new step.

This mechanism is small and general: a later change can use it for `MANUAL.md`. That is not in this change.

### 6. Advice and its sources

| Advice | Source |
|---|---|
| Keep a 32-bit color in an `_UNSIGNED LONG` | The reference's page `_rgb32.md`, and a line of `sprites-sheet` that shows the value |
| An image outlives the SUB that made it; free it | `sprites-layers`, which prints or draws from a handle a SUB returned |
| A color written to a file comes out as B, G, R, A | `save-binary`'s recorded output |
| Check `_LOADIMAGE`'s result before drawing | The reference's page `_loadimage.md` |
| Read `_MOUSEINPUT` until it is empty in each frame | The reference's chapter `mouse.md`, and `input-mouse` |
| `_DONTBLEND` draws faster | A timing, made once on the host and written into `tests\guide\README.md` with the program that made it. The advice is written only if the difference is at least two to one; otherwise it is dropped |
| `SHELL _HIDE` output can go to a file | Not in these six guides. It stays in `studies\59` §2 for a later guide |

A fact a guide needs that the reference lacks goes into the reference's page first, with its source, then
`reference.py render` (`AGENTS.md` working rule 16). The compiler/languages role expects the keyboard guide to
find some: what `_KEYHIT` gives for a key that also writes to `INKEY$`'s buffer, and what `_KEYDOWN` takes as a
code.

### 7. Every program compiles in the `next` edition

`guide_programs_compile_in_the_next_edition` reads `tests\guide\topics\` as well. The step `guide-topics`
builds these programs with `--edition next` too, but it runs only in `full`. The test is in `just quick`, so a
program that stops compiling is seen the same day. It compiles the `.bas` files of the folder itself, which
brings in the modules a program imports from its `.files` folder if the test copies that folder beside it, as
the runner does; task 1.5 makes it do so. The transcript of `qb64rust test` covers `maze_test.bas`.

### 8. The index, the quick start and the website

- `docs\guide\README.md` gains a section "Topic guides" between the tutorial and the cookbook, with one line per
  guide. Its first paragraph says when to read which part.
- `docs\QUICKSTART.md`, "Next steps", gains one line for the topic guides.
- Chapter 10's "Where next" links to the topic guides.
- `..\qb64rust-website\build.py` already builds every page under `docs\guide\`. The task there is to build the
  site against this checkout and confirm the six pages, their links and their place in the guide's section. If
  `build.py` must change, that is a branch `guide-topics` there, made from `guide-tutorial`, since that branch
  and `guide-cookbook` are not merged into the website's `main`.

## Risks / Trade-offs

- **[Risk] A recording of our own compares `qb64rust` with itself.** A wrong output that is accepted stays
  wrong until someone reads the page. → The review of decision 4, at the first recording and at every change of
  one. The page shows the output, so the reader of the page is a second reviewer. Where a number or a file's
  bytes matter (`save-binary`), the program prints them and the page states them, so the review has something
  exact to compare.
- **[Risk] The `next` edition moves** (`editions.md`, "The next edition moves"): a later release may add a fix
  or an extension that changes what a guide's program does. → That is the purpose of building them in `next`:
  the step fails, and the page is brought up to date in the change that moved the edition.
- **[Risk] A module cannot hold what Gem Hunt's split needs.** A module file has no `DATA`, `READ` or
  `RESTORE` yet, and Gem Hunt's mazes are `DATA` lines. → The mazes stay in the main file, or the module holds
  them as a list of strings. If the split still does not work, the guide shows a smaller program split into
  modules, says what a module does not hold yet with a link to `modules.md`, and Gem Hunt stays in one file.
  Task 3.4 tries the split first, before the page is written. The split worked, with the mazes as a list of
  lists of strings in `maze.bas` (2026-12-11). It found two bugs in the compiler, fixed in the same task: an
  exported variable was "not declared" in a procedure of the importing file, and so was a member of an
  exported record anywhere.
- **[Trade-off] These pages are the first where a reader meets a list, a map, an `ENUM` or a module outside
  the reference**, and no guide explains them yet (guide 7 is not in this change). → Each first use on a page
  has one sentence and a link to its chapter.
- **[Trade-off] The guide is now of two kinds**: the tutorial and the cookbook in the language QB64pe takes,
  the topic guides in `next`. A tutorial reader's `c10-gem-hunt` still compiles in `next` (the edition test).
  → The index says it in one line. Whether the first two are rewritten is Open Questions, 5.

- **[Risk] `input-held-keys` depends on frames.** A `hold` step, a frame loop and a `lift` could leave the box
  at another place on each run. → The program ends when the box reaches the wall, and the keys file holds the
  key until then. Task 3.1 records it first and runs it five times. If it still varies, the program is shown as
  `.norun` and the guide says so.
- **[Risk] Mouse steps and a real mouse.** The user's mouse over a shown window adds events
  (`tools\screen\README.md`). → The guide's programs run on the hidden desktop and in the suites VM, as
  `u01_mouse_queue` does, and follow its pattern: empty the queue, announce the wait, read a key.
- **[Trade-off] The sound guide's three programs are only compiled.** → The page says so in its first
  paragraph. The edition test compiles them, and each is run once in the suites VM, where nobody hears it, and
  must end without an error (user, 2026-12-08).
- **[Risk] A transcript changes with every reworded message.** → That is its purpose. `QB64RUST_BLESS=1` writes
  it again, and the diff shows the new words on the page.
- **[Risk] A transcript's text differs between machines**: a path, a time, the order of tests. → Decision 5
  says what task 1.3 found and how the test writes each the same way.
- **[Trade-off] Four more versions of Gem Hunt, each about 300 lines, with moves worked out for their keys.** →
  The mazes do not change, so the keys of `c09-level` and `c10-gem-hunt` are used again. `grow-gem-hunt` must
  leave the same screen as `c10-gem-hunt`, which is a check that the split changed nothing.
- **[Trade-off] The `full` run grows by about 23 programs**, 10 with a window. → They run in the suites VM, only
  in `full`. The tutorial's 20 window programs and the 28 recipes took 209 s there.
- **[Risk] A guide says something the reference does not.** → The fact goes into the reference first
  (decision 6).
- **[Trade-off] Six long pages for the user to read.** → Task 2.2 puts the first guide to the user before the
  other five are written, so that a change of voice or size costs one page.

## Open Questions

1. **Gem Hunt** (decision 1): small programs first, and Gem Hunt as the last section of four guides
   (recommended), every guide built on Gem Hunt, or no Gem Hunt. The tasks follow the recommendation. Another
   answer changes which programs tasks 2.1 and 3.1 to 3.5 write, and nothing in the tool or the spec except the
   scenario "The game with pictures". **Answered on 2026-12-08: yes, the recommended form** (user: "1. Yes").
2. **The sound guide's check** (Risks, third item): does the user listen to the three programs once, or do I
   run them once in the suites VM, where nobody hears them, and check only that they end without an error?
   Either answer leaves the tasks as they are. **Answered on 2026-12-08: the suites VM** (user: "2. VM").
3. **Calls in the tutorial.** The tutorial's 20 programs call a SUB without `CALL` and without parentheses
   (`c10-gem-hunt` has no `CALL`). The user's ruling of 2026-12-07 named the reference's examples. Should the
   tutorial's programs, and then the Gem Hunt versions here, be rewritten to `CALL Name(args)`? That would be a
   change of its own, with 20 recordings made again. **Answered on 2026-12-08** (user: "We should be covering
   modules and other new features we've added, use them instead of CALL unless its for showing QB64Pe backwards
   compatiubility"): the programs use the new features and no `CALL`. That leaves question 6.
4. **A kept copy of the documentation up to 0.5.0** (user, 2026-12-08: "It may be worthwhile to create a
   version of the documentation we keep and mark as being for up to version 0.x.0"). Release 0.5.0 (tag
   `v0.5.0`) is the last one before this ruling: every documentation program in it that runs was recorded with
   QB64pe. Three ways:
   - **A. The website builds a second copy from the tag `v0.5.0`**, under a path such as `/0.5/`, with a line
     at the top of each page: "For QB64Rust up to 0.5.0, written in the language QB64pe takes." Nothing is
     copied into this repo. The website's README already says to publish from a release tag.
   - **B. A copy of `docs\reference\` and `docs\guide\` in this repo**, under `docs\archived\`. About 500 pages
     that `reference.py --check` must either skip or keep right.
   - **C. No copy.** The tag is the record, and the pages kept in the repo say which edition each program is
     written for.

   The panel: the pragmatic engineer, the Rust engineer and the test engineer choose A, since it costs one
   build and nothing to maintain. The QB64 engineer chooses A too: a QB64pe user gets pages where every program
   runs in QB64pe. The compiler/languages engineer says the "Coming from QB64pe" page should link to it. The
   technical writer warns that two sets of pages confuse a search, so the old set needs its line at the top and
   a link to the current page. The teacher of beginners has no view. Recommended: A, as a change in
   `..\qb64rust-website` after its two guide branches are merged. It is not part of this change.
   **Answered on 2026-12-08: A** (user: "Do A", "4. Aa"). Built on the website's branch `earlier-docs`.
5. **The tutorial, the cookbook and the reference's examples.** The user's ruling lets the QB64pe recordings
   stay. Should the tutorial and the cookbook be rewritten for `next` (the word-count recipe with a list and a
   map is a `SOMEDAY.md` row), and when does a reference example get written for `next`? The reference
   describes both editions, so most of its examples are right as they are. Recommended: new recipes and new
   examples in `next` from now on, and no rewrite of the old ones until a page is edited for another reason.
   Not part of this change either way. **Answered on 2026-12-08** (user: "I'd rewrite in the new version where
   appropriate, create new wheere appropriate"): the tutorial and the cookbook are rewritten for `next` where
   that fits, and new pages are written where that fits better. It is a change of its own, after this one.
6. **How a guide's program calls a SUB, until a call with parentheses exists.** Answered on 2026-12-08: A.
   The user said of `Show(3, 4)` and `Bump(n)`, "we need to support this". The extension is the OpenSpec change
   `call-parens`, proposed the same day and not built. What was asked: the user wants no
   `CALL` (question 3) and dislikes `Show 3, 4` (2026-12-07: "I hate it that way"). The form `Show(3, 4)` does
   not compile today, and `Bump(n)` passes a copy. The extension that would allow them is a `SOMEDAY.md` row,
   group `call-parens`, with its own open point: `Bump(n)` would change meaning when the extension is on. Three
   ways:
   - **A. Build the extension `call-parens` first**, as an OpenSpec change, and put it in the group `QB64RUST`
     so that `next` has it. Then write the guides with `Show(3, 4)`. Group 1 of the tasks (the tool) does not
     wait for it.
   - **B. Write the guides now with `Show 3, 4`**, and rewrite every call when the extension exists. About 23
     programs would be changed and recorded again.
   - **C. Write the guides now with `CALL Show(3, 4)`**, against the answer to question 3.

   The panel: the pragmatic engineer and the test engineer choose A, since B records every program twice. The
   compiler/languages engineer chooses A and notes that the extension's open point must be settled first, and
   that it changes what the `next` edition means for an old program moved to it. The QB64 engineer accepts A if
   the old forms keep working with the extension off. The technical writer and the teacher of beginners choose
   A: a beginner should learn one form of a call, the one the language will keep. The Rust engineer has no
   view. Recommended: A. The tasks follow it: task 2.1 waits for the extension.

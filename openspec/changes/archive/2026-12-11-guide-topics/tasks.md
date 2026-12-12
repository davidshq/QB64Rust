# Tasks

Standing rules: AGENTS.md. What this change does differently:

- Every program is written for the edition `next` and is not recorded with `qb64pe.exe` (user, 2026-12-08). Its
  recording is `qb64rust`'s own, and is accepted only after it is read (design 4). Each task that records a
  program says what was looked at.
- Every program, picture and sound is made for these guides, with no QB64pe wiki text or code.
- A fact a guide needs that the reference lacks goes into the reference's page first, with its source. A term a
  guide uses that `docs\reference\glossary.md` lacks goes into the glossary first.

The user chose design decision 1 on 2026-12-08: small programs first, and Gem Hunt as the last section of four
guides.

**Task 2.1 and group 3 needed the OpenSpec change `call-parens`** (design Open Questions 6, answered
2026-12-08), which is built. No program uses `CALL` (user, 2026-12-08): a SUB is called as `Show(3, 4)`, which
compiles in `next`.

## 1. The tool

- [x] 1.1 `tools\reference\reference.py`, section "The guide": the constant `TOPICS = tests/guide/topics`, and
  `topic:<name>` blocks written by `refresh_guide_page` (design 4). `example_block` also shows a `qb64rust.toml`
  of a `.files` folder. A new `check_topics` (design 3 and 4): the heading "In the reference" with a link to a
  chapter, code quoted in the text (the check moved out of `check_tutorial` into a function both call, and for a
  topic guide reading the `.files` sources too), and a program of `tests\guide\topics\` that no page shows.
  `check_guide_page` asks a source of a paragraph that begins with `**Tip.**`. `check_guide` asks that the index
  lists each page of `docs\guide\topics\`. `overlap()` adds the topic guides' programs.
  Verify: new cases in `tools\reference\test_reference.py`, one per new scenario of
  `specs\testing\guide\spec.md` (a quoted `SUB` the program no longer holds, a `**Tip.**` without a source, a
  topic guide without its last heading, a topic guide not listed, a topic program no page shows, a stale `topic:`
  block); `python -m unittest tools\reference\test_reference.py` passes, the tutorial's cases still pass, and
  `reference.py --check` passes with no topic guide yet.
- [x] 1.2 Transcripts in the tool (design 5): `transcript:<name>` blocks written by `refresh_guide_page` from
  `tests\guide\topics\<name>.cmd` and `<name>.transcript`, the commands after a `>` prompt and the text below.
  The check fails for a block with no files and for a `.transcript` no page shows.
  Verify: new cases in `test_reference.py` (a stale `transcript:` block, a transcript with no `.cmd`, a
  transcript no page shows); the unit tests pass.
- [x] 1.3 The transcripts' test: a new file `crates\driver\tests\it\guide_transcripts.rs`, named in `main.rs`
  (design 5). Before writing it, run by hand the three kinds of command the guides need (`qb64rust` with `-w`
  on a program with an `unused-procedure` warning, `qb64rust test` on a failing test, a program built with
  `--call-trace` that stops with a run-time error) and read what each prints: which stream, whether a time or
  a full path is in it, and whether warnings can be asked for without a build. Write what was found into design
  5, replacing its "if that is how". The test runs each `.cmd` in a scratch copy of `tests\guide\topics\`,
  compares, writes the files when `QB64RUST_BLESS=1`, and fails for a transcript that holds a drive letter or a
  path above its folder. Commands that build are in an `#[ignore]`d test, as in `call_trace.rs`.
  Verify: with a scratch `.cmd` of each kind in a temporary folder, the test passes after a bless and fails
  after one word of the `.transcript` is changed; `cargo test -p qb64rust-driver --test it guide_transcripts`
  passes with no transcript in the repo yet.
- [x] 1.4 Programs of `next` in the runner and the step (design 4). Read in
  `tools\legacy_tests\run_legacy_tests.py` how compiler options reach `qb64rust` and what `--record` does with
  `--qb64 qb64rust.exe`. Add an option for the edition only if none can pass it. The step `guide-recipes` of
  `tools\check\steps.py` gains its second run: corpus root `tests\guide\topics`, list
  `tests\guide\topics\pass.list`, `--edition next`. Write what was found, and the two commands (record, run),
  into design 4 and `tests\guide\README.md`.
  Verify: a scratch program with a list and no `$EXTENSIONS` line, put in `tests\guide\topics\`, is recorded
  with `qb64rust`, passes the run, and fails it after one character of its `.output` is changed; a scratch
  program with an undeclared variable fails to build in the run; both are then removed. The first run of the
  step (recipes and tutorial, QB64pe's recordings) still passes for three programs named one by one on the host.
- [x] 1.5 `crates\driver\tests\it\editions.rs`, `guide_programs_compile_in_the_next_edition`: it reads
  `tests\guide\topics\` too, when the folder exists, with each program's `.files` folder copied beside it so
  that its imports are found (design 7). Verify: the test passes now, and fails when a scratch program with an
  undeclared variable is put in `tests\guide\topics\` (then removed).
- [x] 1.6 `tools\guide\make_assets.py` (design 4): writes the guides' picture files (a sheet of tiles for Gem
  Hunt and for `sprites-sheet`, a sprite with transparent pixels, a picture with a background color and no
  alpha) and sound files (a short tone, a few bars as a WAV) into the `.files` folders that need them, with
  the standard library only. A `README.md` beside it, and the row of `tools\guide\` in `docs\LAYOUT.md`.
  Verify: run twice, the files are byte for byte equal; `_LOADIMAGE` loads each picture in a scratch program
  built with `qb64rust` on the host.
- [x] 1.7 `tools\reference\README.md`, "The guide": the topic guide's page, `topic:` and `transcript:` blocks,
  the `**Tip.**` mark and what the check rejects. `tests\guide\README.md`: rows for `topics\<name>.bas`,
  `<name>.cmd` and `<name>.transcript`, `topics\pass.list`, that the folder's recordings are `qb64rust`'s own in
  the edition `next` and must be read before they are accepted, the command that blesses the transcripts, and
  the command that makes the pictures and sounds. Verify: `reference.py --check` passes.

## 2. The first guide

- [x] 2.1 `docs\guide\topics\pictures-and-sprites.md`, with `sprites-sheet`, `sprites-transparent`,
  `sprites-layers` and `sprites-gem-hunt` (design 2), and the section "Topic guides" of `docs\guide\README.md`
  (design 8), with its line on which parts of the guide are written for `next`. Record the programs with the
  command of task 1.4 and add them to `topics\pass.list`. The keys of `sprites-gem-hunt` are those of one maze
  of `c10-gem-hunt`. Each `**Tip.**` has its source (design 6). The timing of `_DONTBLEND` is made on the host,
  three runs each way, and written into `tests\guide\README.md` with its program; the tip is written only if
  blending off is at least twice as fast. Reference pages to read and correct where the guide finds them wrong
  or silent: `docs\reference\chapters\images.md`, and the entries `_loadimage.md`, `_putimage.md`,
  `_newimage.md`, `_freeimage.md`, `_clearcolor.md`, `_blend.md` (`_DONTBLEND` has no page of its own),
  `_rgb32.md`; then `reference.py render`.
  Verify: `reference.py render` and `--check` pass; the four programs pass the run of task 1.4,
  `sprites-layers` on three runs in a row; each `.screen` was drawn with `state_to_png.py` and looked at, and
  this task lists what each picture shows (for `sprites-gem-hunt`, the maze drawn with the tiles of the sheet
  and the count of moves `c10-gem-hunt` records for that maze).
  What each picture shows (2026-12-11):
  - `sprites-sheet`: the six tiles of the sheet as in the file, then the gem three times and the player once,
    each 32 by 32, so a source rectangle with only a destination point copies at its own size.
  - `sprites-transparent`: four panels over stripes. The ball with its half-transparent ring blended; the ship
    on its magenta square; the ship with the magenta gone after `_CLEARCOLOR`; the ball under `_DONTBLEND`
    in a black square with a plain white ring.
  - `sprites-layers`: the sky, the sun and the ground, three red balls where frame 90 puts them, and
    "Done after 90 frames.".
  - `sprites-gem-hunt`: three states. Maze 1 after 4 moves, drawn with the sheet's tiles (wall, floor, four
    gems, the shut door, the player), "Gems left: 4 Moves: 4"; maze 1 with the player in the open door,
    "Out in 79 moves!", the count `c10-gem-hunt` records; the end screen, "You gave up in maze 2.".

  Found on the way, in the reference: `_PUTIMAGE` blends only when both images blend (`_blend_2`);
  `_CLEARCOLOR` on a 32-bit image sets the alpha of matching pixels once and its function gives 0
  (`_clearcolor_2`); `_PUTIMAGE` from the -1 of a failed `_LOADIMAGE` raises error 258 (`_loadimage_2`);
  an unscaled source rectangle (`_putimage.md`). `_DONTBLEND` was 11 to 38 times as fast, so the tip went in.
  `sprites-layers` makes its images in `FUNCTION`s and needs no picture file.
- [x] 2.2 The user reads `pictures-and-sprites.md` for its voice, its length, the form of "In Gem Hunt" and
  how the modern language reads in it, before the other five guides are written. Verify: the user's answer, and
  what it changes written into design 1, 2, 3 or 4 and into the page.
  The user's answer (2026-12-11): pictures of the recorded screens in the page ("do it"), then "continue",
  with no other change. Written into design 3; the four pictures are in `docs\guide\topics\`.

## 3. The other guides

Each task records its programs as task 2.1 does, adds them to `topics\pass.list`, adds the guide's line to
`docs\guide\README.md`, and lists what was looked at in each recording. Verify for each, unless it says
otherwise: `reference.py render` and `--check` pass, and the programs pass the run of task 1.4.

- [x] 3.1 `keyboard-mouse-controllers.md`, with `input-three-ways`, `input-held-keys`, `input-mouse`,
  `input-controller` (`.norun`) and `input-layer`, which names the directions with an `ENUM`, and "Try it in Gem
  Hunt" in words. Record `input-held-keys` first (design, risk "`input-held-keys` depends on frames"). The mouse
  programs follow `tests\corpus\screen\u01_mouse_queue`. Reference pages to read and correct: the chapters
  `keyboard.md`, `mouse.md`, `device-input.md` and `enums.md`, and the entries `inkey-str.md`, `_keyhit.md`,
  `_keydown.md`, `_mouseinput.md`, `_devices.md`, `_button.md`, `_axis.md`; then `render`. Verify: as above, and
  `input-held-keys`, `input-mouse` and `input-layer` each pass five runs in a row. If `input-held-keys` varies,
  it becomes `.norun`, the page says so, and the finding is written into that risk.
  What each recording shows (2026-12-11), all five passing five runs in a row:
  - `input-three-ways`, a text screen, so the page shows it as text: three columns. `INKEY$` gave `"a"`,
    `CHR$(0) + "H"`, `CHR$(0) + "M"`; `_KEYHIT` gave 97, -97, 18432, -18432, 19712, -19712; `_KEYDOWN(19712)`
    became -1, then 0. Each word has a column of its own, so a key that arrives mid-frame cannot change the
    order of a column; the program ends once the held key is lifted.
  - `input-held-keys`: the box against the wall and "The box reached the wall.". It did not vary.
  - `input-mouse`: one tile lit (column 3, row 1), the first tile turned on and off again, "Clicks: 3 Mouse at
    250, 150". The program reads `INKEY$` before the mouse queue, so the Q comes after every mouse event.
  - `input-layer`: the player on the door, "At the door in 6 moves.", three moves by keys and three by clicks.
  - `input-controller`: `.norun`, built only.

  Found on the way: the codes of the arrow keys for `_KEYHIT` and `_KEYDOWN` (256 times `INKEY$`'s second
  character), and a held key's one character in `INKEY$`, written into `_keyhit.md` and `_keydown.md`; a
  controller's axis clipped to -1 to 1, into `_axis.md`. `render` named a script with mouse or held-key steps
  as presses (`30 40`, `1`); it now names the script (`reference.py`, a test in `Topics`).
- [x] 3.2 `sound-and-music.md`, with `sound-effects`, `sound-music` and `sound-play-background`, all `.norun`,
  and "Try it in Gem Hunt" in words. The page's first paragraph says the programs are not run by the tests. The
  sound files come from task 1.6. Reference pages to read and correct: the chapter `sound.md`, and the entries
  `_sndopen.md`, `_sndplay.md`, `_sndplaycopy.md`, `_sndloop.md`, `_sndvol.md`, `_sndclose.md`, `play.md`; then
  `render`. Verify: `render` and `--check` pass; the three programs compile in `next` (the test of task 1.5);
  and each is run once in the suites VM and ends without an error (user, 2026-12-08), with the result written
  here.
  The run in the suites VM (2026-12-11): a scratch copy of the three programs with keys and no `.norun`, run
  by the runner with `--record` (job `target\check\vm\claude-sound.json`), so each ran twice. All three passed:
  `sound-effects` ended at "Volume: 0.5" after Space three times, + and -; `sound-music` "The music is
  playing." after P, P, S, L and Space; `sound-play-background` on "The tune has ended." after the tune.
  Afterwards `sound-music`'s status line got one more space, so that "playing" covers "not playing", a change
  to a printed string only, not run in the VM again. `sound-play-background` clears the screen before its
  last line, so its last screen does not depend on the frames.
  Found on the way: the runner refuses data files beside a `.norun` program, so the sounds are in
  `tests\guide\topics\sounds\`, and the page tells the reader to copy them. `_SNDPLAY` of a paused sound turns
  its looping off, and `_SNDLOOP` goes on with it looping: written into `_sndloop.md`, and the reason
  `sound-music` resumes with `_SNDLOOP`.
- [x] 3.3 `saving-and-loading.md`, with `save-settings` (a map from a name to its value), `save-binary`,
  `save-records` (the records read into a list), `save-damaged` and `save-gem-hunt`. `save-binary`'s output
  shows the four bytes of a color in the file, the source of the B, G, R, A tip. `save-gem-hunt`'s `.files`
  folder holds a saved game in the middle of a maze, and its keys play from there to the door, save, and end.
  Reference pages to read and correct: the chapters `file-io.md`, `record-files.md` and `collections.md`, and
  the entries `open.md`, `put.md`, `get.md`, `lof.md`, `_fileexists.md`, `list.md`, `map.md`; then `render`.
  Verify: as above; each `.output` was read against the page line by line; `save-gem-hunt`'s recorded screen
  shows the count of moves carried on from the saved game.
  What was read (2026-12-11):
  - `save-settings`: the defaults with no file; volume 3 and name Ann from `settings.txt`, whose comment,
    unknown `colour` and line without `=` are skipped; volume 5 after it was saved and read again.
  - `save-binary`: 16 bytes, `01 00 00 00 02 00 05 00 07 00 29 00 00 D2 FF FF`; the color `FFFFD200` is
    `00 D2 FF FF`, blue, green, red, alpha. The byte order is written into `put.md`.
  - `save-records`: 4 records of 10 bytes; record 3 was Cy 120 and is 79 after `PUT`; the list of 4.
  - `save-damaged`: `good.sav` loaded; the short file, the later version and the missing file not loaded.
  - `save-gem-hunt`: three states. The title offers "C goes on with the game saved in maze 1."; maze 1 ends
    "Out in 79 moves!", 30 moves from the save and 49 played; the end screen after giving up in maze 2. The
    save file in `.files` was made by the program itself: 30 moves of maze 1, then S
    (`target\scratch\savegen\make.py`, run on the hidden desktop).
- [x] 3.4 `growing-a-program.md`. First try the split: Gem Hunt as a main file that imports the modules
  `maze.bas` and `draw.bas`, built with `--edition next`, leaving `c10-gem-hunt`'s screen after its keys. If a
  module cannot hold what the split needs (design, risk "A module cannot hold"), write the finding into that
  risk and follow its fallback. Then the page, with `grow-parameters`, `grow-type` (an array of a `TYPE`, then a
  list of it) and `grow-gem-hunt`, whose `.files` folder holds the two modules, `qb64rust.toml` with
  `edition = "next"`, and `maze_test.bas`, which imports `maze`. Two transcripts: `grow-test` (`qb64rust test`
  passing) and `grow-warnings` (a warning the split brought out, such as `unused-procedure`). The page links to
  `MANUAL.md` for the settings file, the warnings and the tests. Reference pages to read and correct: the
  chapters `procedures.md`, `modules.md`, `editions.md` and `collections.md`, and the entries `module.md`,
  `export.md`, `import.md`, `meta-include.md`, `type.md`, `dim.md`; then `render`.
  Verify: as above; `grow-gem-hunt.screen` is byte for byte equal to `c10-gem-hunt.screen` after the same keys;
  the transcripts' test passes with
  `cargo test -p qb64rust-driver --test it guide_transcripts -- --include-ignored`.
  - Done 2026-12-11. The split works: the mazes are a list of lists of strings in `maze.bas`, since a module
    holds no `DATA`; the tile array is hidden behind `Maze.TileAt$`. The screen and output equal `c10-gem-hunt`'s
    byte for byte. The split found two compiler bugs, fixed here (`crates\sema\src\check\modules.rs`,
    `places.rs`; test `modules::an_exported_variable_in_a_procedure`; spec `language/modules`, two scenarios;
    `export.md`, `modules.md`, CHANGELOG). `grow-warnings` shows `leftover.bas`, the main file with its old
    `CanWalk` left at the end: a module's own unused procedures get no warning. `grow-test` names
    `maze_test.bas` and `--jobs 1`, so its lines are in order and have no `.\`. The pages to read needed no
    change beyond `export.md` and `modules.md`.
- [x] 3.5 `finding-a-bug.md`, with `bug-average`, `bug-stack`, `bug-assert` and `bug-gem-hunt`. `bug-average`
  must go wrong in a way `next` allows: every variable is declared there, so a misspelled name is a compile
  error and not a wrong answer. The page shows that error first, as the bug the edition catches, in a
  transcript `bug-misspelled`; `bug-average` then has a bug of logic (such as dividing by the wrong count). Two
  more transcripts: `bug-stack` (the message and the call stack of a
  build with `--call-trace`) and `bug-test` (`qb64rust test` failing on the planted bug of `CanWalk`). The
  debugger's section is steps in words with a link to `docs\QUICKSTART.md`, "Debug it"; recorded values are a
  paragraph with a link to `MANUAL.md`. Reference pages to read and correct: the chapters
  `asserts-and-debug.md`, `error-handling.md`, `lints.md` and `run-time-checks.md`, and the entries `_assert.md`
  and `meta-asserts.md`; then `render`.
  Verify: as above; `bug-average.output` holds the wrong average and the page says so; `bug-gem-hunt.screen`
  shows the player where a wall should have stopped them; the transcripts' test passes.
  - Done 2026-12-11. `bug-average`'s bug is `DIM moves(5)`, six elements, so it prints 75.5 for an average of
    90.6; `bug-misspelled` builds `bug-average.files\misspelled.bas`. The planted bug of `bug-gem-hunt` is
    `tile(c, r)` in `CanWalk`: down 4, right 2, up puts the player in the wall at row 5, column 4 (the
    picture is the keys' `state`, `--state 1`). The test of that wall went into both `maze_test.bas` files;
    `bug-test` shows two failures and an error at `maze.bas:87`. `bug-stack` is `.norun`, run only by its
    transcript. Reading `lints.md` found that the five lints that skip included files skip imported modules
    too (`span.file == main`): written into `lints.md`, `MANUAL.md` and spec `compiler/lints`.
- [x] 3.6 Chapter 10's "Where next" in `docs\guide\tutorial\10-levels-and-a-best-score.md` links to the four
  guides that continue Gem Hunt, and `docs\QUICKSTART.md`, "Next steps", gains a line for the topic guides
  (design 8). Verify: `reference.py --check` passes.
- [x] 3.7 Read the six guides as their reader would, each from its first line, in a scratch project made with
  `edition = "next"`, with every command typed and every "Try it in Gem Hunt" change made in a scratch copy of
  `c10-gem-hunt.bas` and built with `qb64rust -c`. Verify: each change builds, and each step that could not be
  followed is reworded; what changed is listed here.
  - Done 2026-12-11. The keyboard guide's "Try it" was made in a copy of `sprites-gem-hunt`, the guide it names,
    and could not be followed as written: `WhichWay` needs the four arrow constants and a `Direction.None`, and a
    `SELECT CASE` over an enum must then name `None` in `MovePlayer`. A new step 2 says so, and the copy builds.
    The sound guide's "Try it" builds in a copy of `sprites-gem-hunt` (in `next`) and of `c10-gem-hunt` (no
    settings file). `growing-a-program.md` said `qb64rust init` writes the file; in a folder with a program it
    keeps `qb64pe` without `--edition next` (tried), so the paragraph now says to rewrite the calls first, then
    `init --edition next`. `sprites-gem-hunt` tested `LEN(k) = 2`, against the keyboard guide's tip: now
    `ASC(k) = 0`, and it still passes against its recording.
- [x] 3.8 `reference.py overlap` on the guide. Verify: it reports nothing.
  - Done 2026-12-11: "overlap: 0 problems"; it reads the reference's pages and the guide's.

## 4. The whole guide in the suites VM

- [x] 4.1 `check guide-recipes guide-topics --where vm`: 28 recipes, 20 chapter programs and 24 topic programs, more
  than 20 programs, so in the VM (working rule 6). Say first how long it will take: the 48 programs of
  2026-12-03 took 209 s. Then the CLI tests that build, for the transcripts marked `#[ignore]`, in the VM too.
  Verify: all pass, or each failure is fixed or explained in `tests\guide\README.md`.
  Done 2026-12-11 in the VM: `guide-recipes` passed (204.7 s), `guide-topics` passed (173.6 s), `cli` 172 of 173
  (532 s). The one failure, `cli::dap_stepping`, has nothing to do with the guide: lldb-server's step race of the
  m5-dap-proxy design, and it passes when run alone.

## 5. The website

- [x] 5.1 Build `..\qb64rust-website` against this checkout (design 8). If `build.py` must change (a section
  for the topic guides, a picture or a sound file to copy), change it on a branch `guide-topics` there, made
  from `guide-tutorial`, following its rules. Verify: the built site shows the six guides in the guide's
  section with working links to the reference's chapters and to each other; the website's tests pass.
  - Done 2026-12-11, from the website's branch `earlier-docs`, which holds `guide-tutorial`'s build. `build.py`
    needed no change: it takes every page under `docs\guide\` and copies the pictures a page shows. 526 pages;
    the guide's index links the six guides; every link and picture of the six pages and the index leads to a
    file of the site; the website's 89 tests pass. No branch was made there.

## 6. Records

- [x] 6.1 `docs\LAYOUT.md`: the rows of `docs\guide\` and `tests\guide\`. `CHANGELOG.md`, "Unreleased": the
  topic guides, and that they are written for the edition `next`. `DECISIONS.md`: a row for each answer the user
  gave to the design's open questions, and `DECISIONS-SMALL.md` for the rest. `SOMEDAY.md`: the row "A cookbook
  recipe with a list and a map" no longer waits for a rule; say that the rule is design 4 of this change.
  `studies\59`: what this change built, in its status and beside §9. `STATUS.md`, "Next": the topic guides' line
  names what is left. Verify: `just quick` passes.
  - Done 2026-12-11. The answers of 2026-12-08 were already rows; the three of 2026-12-11 (transcripts masked in
    the test, the `read` step, pictures) are one new `DECISIONS.md` row. No row went to `DECISIONS-SMALL.md`.
    `just quick`: 11 passed, 0 failed, 4 standing.

## Workflow follow-up

- Archive the change once the user has reviewed it.
- The tutorial's and the cookbook's move to `next` (design, Open Questions, 5) is a change of its own.

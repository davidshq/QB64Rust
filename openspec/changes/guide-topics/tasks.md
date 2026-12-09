# Tasks

Standing rules: CLAUDE.md. What this change does differently:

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

- [ ] 1.1 `tools\reference\reference.py`, section "The guide": the constant `TOPICS = tests/guide/topics`, and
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
- [ ] 1.2 Transcripts in the tool (design 5): `transcript:<name>` blocks written by `refresh_guide_page` from
  `tests\guide\topics\<name>.cmd` and `<name>.transcript`, the commands after a `>` prompt and the text below.
  The check fails for a block with no files and for a `.transcript` no page shows.
  Verify: new cases in `test_reference.py` (a stale `transcript:` block, a transcript with no `.cmd`, a
  transcript no page shows); the unit tests pass.
- [ ] 1.3 The transcripts' test: a new file `crates\driver\tests\it\guide_transcripts.rs`, named in `main.rs`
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
- [ ] 1.4 Programs of `next` in the runner and the step (design 4). Read in
  `tools\legacy_tests\run_legacy_tests.py` how compiler options reach `qb64rust` and what `--record` does with
  `--qb64 qb64rust.exe`. Add an option for the edition only if none can pass it. The step `guide-recipes` of
  `tools\check\steps.py` gains its second run: corpus root `tests\guide\topics`, list
  `tests\guide\topics\pass.list`, `--edition next`. Write what was found, and the two commands (record, run),
  into design 4 and `tests\guide\README.md`.
  Verify: a scratch program with a list and no `$EXTENSIONS` line, put in `tests\guide\topics\`, is recorded
  with `qb64rust`, passes the run, and fails it after one character of its `.output` is changed; a scratch
  program with an undeclared variable fails to build in the run; both are then removed. The first run of the
  step (recipes and tutorial, QB64pe's recordings) still passes for three programs named one by one on the host.
- [ ] 1.5 `crates\driver\tests\it\editions.rs`, `guide_programs_compile_in_the_next_edition`: it reads
  `tests\guide\topics\` too, when the folder exists, with each program's `.files` folder copied beside it so
  that its imports are found (design 7). Verify: the test passes now, and fails when a scratch program with an
  undeclared variable is put in `tests\guide\topics\` (then removed).
- [ ] 1.6 `tools\guide\make_assets.py` (design 4): writes the guides' picture files (a sheet of tiles for Gem
  Hunt and for `sprites-sheet`, a sprite with transparent pixels, a picture with a background color and no
  alpha) and sound files (a short tone, a few bars as a WAV) into the `.files` folders that need them, with
  the standard library only. A `README.md` beside it, and the row of `tools\guide\` in `docs\LAYOUT.md`.
  Verify: run twice, the files are byte for byte equal; `_LOADIMAGE` loads each picture in a scratch program
  built with `qb64rust` on the host.
- [ ] 1.7 `tools\reference\README.md`, "The guide": the topic guide's page, `topic:` and `transcript:` blocks,
  the `**Tip.**` mark and what the check rejects. `tests\guide\README.md`: rows for `topics\<name>.bas`,
  `<name>.cmd` and `<name>.transcript`, `topics\pass.list`, that the folder's recordings are `qb64rust`'s own in
  the edition `next` and must be read before they are accepted, the command that blesses the transcripts, and
  the command that makes the pictures and sounds. Verify: `reference.py --check` passes.

## 2. The first guide

- [ ] 2.1 `docs\guide\topics\pictures-and-sprites.md`, with `sprites-sheet`, `sprites-transparent`,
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
- [ ] 2.2 The user reads `pictures-and-sprites.md` for its voice, its length, the form of "In Gem Hunt" and
  how the modern language reads in it, before the other five guides are written. Verify: the user's answer, and
  what it changes written into design 1, 2, 3 or 4 and into the page.

## 3. The other guides

Each task records its programs as task 2.1 does, adds them to `topics\pass.list`, adds the guide's line to
`docs\guide\README.md`, and lists what was looked at in each recording. Verify for each, unless it says
otherwise: `reference.py render` and `--check` pass, and the programs pass the run of task 1.4.

- [ ] 3.1 `keyboard-mouse-controllers.md`, with `input-three-ways`, `input-held-keys`, `input-mouse`,
  `input-controller` (`.norun`) and `input-layer`, which names the directions with an `ENUM`, and "Try it in Gem
  Hunt" in words. Record `input-held-keys` first (design, risk "`input-held-keys` depends on frames"). The mouse
  programs follow `tests\corpus\screen\u01_mouse_queue`. Reference pages to read and correct: the chapters
  `keyboard.md`, `mouse.md`, `device-input.md` and `enums.md`, and the entries `inkey-str.md`, `_keyhit.md`,
  `_keydown.md`, `_mouseinput.md`, `_devices.md`, `_button.md`, `_axis.md`; then `render`. Verify: as above, and
  `input-held-keys`, `input-mouse` and `input-layer` each pass five runs in a row. If `input-held-keys` varies,
  it becomes `.norun`, the page says so, and the finding is written into that risk.
- [ ] 3.2 `sound-and-music.md`, with `sound-effects`, `sound-music` and `sound-play-background`, all `.norun`,
  and "Try it in Gem Hunt" in words. The page's first paragraph says the programs are not run by the tests. The
  sound files come from task 1.6. Reference pages to read and correct: the chapter `sound.md`, and the entries
  `_sndopen.md`, `_sndplay.md`, `_sndplaycopy.md`, `_sndloop.md`, `_sndvol.md`, `_sndclose.md`, `play.md`; then
  `render`. Verify: `render` and `--check` pass; the three programs compile in `next` (the test of task 1.5);
  and each is run once in the suites VM and ends without an error (user, 2026-12-08), with the result written
  here.
- [ ] 3.3 `saving-and-loading.md`, with `save-settings` (a map from a name to its value), `save-binary`,
  `save-records` (the records read into a list), `save-damaged` and `save-gem-hunt`. `save-binary`'s output
  shows the four bytes of a color in the file, the source of the B, G, R, A tip. `save-gem-hunt`'s `.files`
  folder holds a saved game in the middle of a maze, and its keys play from there to the door, save, and end.
  Reference pages to read and correct: the chapters `file-io.md`, `record-files.md` and `collections.md`, and
  the entries `open.md`, `put.md`, `get.md`, `lof.md`, `_fileexists.md`, `list.md`, `map.md`; then `render`.
  Verify: as above; each `.output` was read against the page line by line; `save-gem-hunt`'s recorded screen
  shows the count of moves carried on from the saved game.
- [ ] 3.4 `growing-a-program.md`. First try the split: Gem Hunt as a main file that imports the modules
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
- [ ] 3.5 `finding-a-bug.md`, with `bug-average`, `bug-stack`, `bug-assert` and `bug-gem-hunt`. `bug-average`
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
- [ ] 3.6 Chapter 10's "Where next" in `docs\guide\tutorial\10-levels-and-a-best-score.md` links to the four
  guides that continue Gem Hunt, and `docs\QUICKSTART.md`, "Next steps", gains a line for the topic guides
  (design 8). Verify: `reference.py --check` passes.
- [ ] 3.7 Read the six guides as their reader would, each from its first line, in a scratch project made with
  `edition = "next"`, with every command typed and every "Try it in Gem Hunt" change made in a scratch copy of
  `c10-gem-hunt.bas` and built with `qb64rust -c`. Verify: each change builds, and each step that could not be
  followed is reworded; what changed is listed here.
- [ ] 3.8 `reference.py overlap` on the guide. Verify: it reports nothing.

## 4. The whole guide in the suites VM

- [ ] 4.1 `check guide-recipes --where vm`: 28 recipes, 20 chapter programs and about 23 topic programs, more
  than 20 programs, so in the VM (working rule 6). Say first how long it will take: the 48 programs of
  2026-12-03 took 209 s. Then the CLI tests that build, for the transcripts marked `#[ignore]`, in the VM too.
  Verify: all pass, or each failure is fixed or explained in `tests\guide\README.md`.

## 5. The website

- [ ] 5.1 Build `..\qb64rust-website` against this checkout (design 8). If `build.py` must change (a section
  for the topic guides, a picture or a sound file to copy), change it on a branch `guide-topics` there, made
  from `guide-tutorial`, following its rules. Verify: the built site shows the six guides in the guide's
  section with working links to the reference's chapters and to each other; the website's tests pass.

## 6. Records

- [ ] 6.1 `docs\LAYOUT.md`: the rows of `docs\guide\` and `tests\guide\`. `CHANGELOG.md`, "Unreleased": the
  topic guides, and that they are written for the edition `next`. `DECISIONS.md`: a row for each answer the user
  gave to the design's open questions, and `DECISIONS-SMALL.md` for the rest. `SOMEDAY.md`: the row "A cookbook
  recipe with a list and a map" no longer waits for a rule; say that the rule is design 4 of this change.
  `studies\59`: what this change built, in its status and beside §9. `STATUS.md`, "Next": the topic guides' line
  names what is left. Verify: `just quick` passes.

## Workflow follow-up

- Archive the change once the user has reviewed it.
- The tutorial's and the cookbook's move to `next` (design, Open Questions, 5) is a change of its own.

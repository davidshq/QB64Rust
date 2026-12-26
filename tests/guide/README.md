# The guide's recipes

Each recipe of the guide (`docs\guide\cookbook\`) shows one program, and each program is here, recorded with
`qb64pe.exe` and compared with `qb64rust` as a corpus program is (`tests\corpus\README.md` gives the conventions:
`.output`, `.err`, `.norun`, `.stdin`, `.files`, `.external`, `.screen`, `.keys`). `tools\reference\reference.py`
embeds each program in its page (`tools\reference\README.md`, "The guide"; OpenSpec change `guide-cookbook`).

| Path | Content |
|---|---|
| `recipes\<name>.bas` | The program of the page `docs\guide\cookbook\<name>.md`, with its recording beside it. A console program starts with `$CONSOLE:ONLY` |
| `recipes\<name>.files\` | The files a recipe reads, copied beside it before it is built |
| `tutorial\c<nn>-<name>.bas` | A program of the tutorial's chapter `<nn>` (`docs\guide\tutorial\`). Each runs in a window, with no `$CONSOLE:ONLY`, so that the test runs what the reader types. Its `.keys` types the reader's answers and ends with `repeat space`, which answers `END`'s "Press any key to continue" |
| `pass.list` | The recipes and tutorial programs the new compiler passes, as `recipes/<name>` and `tutorial/<name>`. Only grows |
| `topics\<name>.bas` | A program of a topic guide (`docs\guide\topics\`), written for the edition `next`, with its recording beside it. A console program starts with `$CONSOLE:ONLY` |
| `topics\<name>.files\` | The files a topic program reads, its modules, and its `qb64rust.toml`, copied beside it before it is built. The pictures come from `tools\guide\make_assets.py` |
| `topics\sounds\` | `blip.wav` and `tune.wav`, the sounds the programs of `sound-and-music.md` open, from `tools\guide\make_assets.py`. Those programs are not run (`.norun`), and the runner refuses data files beside such a program, so the sounds are not in a `.files` folder; the page tells the reader to copy them |
| `topics\<name>.cmd`, `topics\<name>.transcript` | A transcript: commands as the reader types them, one per line, and what they print. A line that starts with `#` is not shown on the page: `# builds` marks commands that build a program, and `# in <program>` runs them beside that program's `.files` |
| `topics\pass.list` | The topic programs the new compiler passes, as `topics/<name>`. Only grows |
| `topics\qb64rust.toml` | `edition = "next"`, for the transcripts' commands and the editor. The test runner reads no settings file |

One recipe, `catch-a-missing-file`, uses the language extension `TRYCATCH`, which `qb64pe.exe` rejects. Its `.output` is
what `qb64rust` printed, read before it was accepted.

## The topic guides' programs

The topic guides' programs are written for the edition `next`, as a reader's new project is: no `$EXTENSIONS`
line, no `OPTION _EXPLICIT`, every variable declared, and a list, a map, an `ENUM` or a module where that is the
good way (OpenSpec change `guide-topics`, design 4). `qb64pe.exe` records nothing here. A recording is what
`qb64rust` printed or left on the screen, made with `--record` and accepted only after it was read: an `.output`
line by line against what the page says, a `.screen` as the picture `tools\screen\state_to_png.py` draws from
it. A recording that changes is read again before it is accepted; its diff shows when it is staged.

The `full` step `guide-topics` runs them in the suites VM. The runner's `--edition next` builds each with
`--edition next --no-settings`, so the edition's fixes stay on and no settings file counts:

```
python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\guide --edition next ^
    --qb64 target\release\qb64rust.exe --record --glob "<name>.bas" --results target\legacy-tests-guide-topics
python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\guide --edition next ^
    --qb64 target\release\qb64rust.exe --list tests\guide\topics\pass.list --results target\legacy-tests-guide-topics
```

The transcripts are compared by `crates\driver\tests\it\guide_transcripts.rs`; those marked `# builds` by its
`#[ignore]`d test, which runs with the CLI tests that build. Write them again after a message changes, then run
`reference.py render`:

```
set QB64RUST_BLESS=1
cargo test -p qb64rust-driver --test it guide_transcripts -- --include-ignored
```

The pictures and sounds are written by `python tools\guide\make_assets.py` (`tools\guide\README.md`).

The pictures in `docs\guide\topics\` are recorded screens. Draw one again when its `.screen` changes:
`python tools\screen\state_to_png.py tests\guide\topics\<name>.screen -o docs\guide\topics\<name>.png`, with
`--state 1` for `sprites-gem-hunt` and `bug-gem-hunt`, whose pictures are their first states. No check finds a picture that is out of
date.

The tip on `_DONTBLEND` in `pictures-and-sprites.md` rests on `tools\guide\blend_timing.bas`, which puts a 32 by
32 sprite 200,000 times on a 640 by 480 image with blending on, then off. Built with `--edition next` and run
three times on the host on 2026-12-11, it took 2.435, 2.269 and 2.442 s with blending on, and 0.217, 0.060 and
0.094 s with it off: 11 to 38 times as fast with blending off. The tip was to be written only at twice as fast
or more.

A recipe's output must not depend on the clock, the machine or chance: a random recipe seeds `RANDOMIZE` with a
fixed number, and a timing recipe prints only whether the time stayed under a bound. A recipe that needs a person
(full screen, a sound) has a `.norun` file that says why, and its page says that it is not run.

```
python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\guide --record ^
    --glob "save-high-score.bas" --results target\legacy-tests-guide
python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\guide ^
    --list tests\guide\pass.list --qb64 target\release\qb64rust.exe --results target\legacy-tests-guide
```

The picture in chapter 1, `docs\guide\tutorial\gem-hunt.png`, is chapter 7's recorded screen. Draw it again when
`c07-maze.screen` changes: `python tools\screen\state_to_png.py tests\guide\tutorial\c07-maze.screen -o
docs\guide\tutorial\gem-hunt.png`. The keys scripts of `c09-level` and `c10-gem-hunt` play every maze to its door;
when a maze changes, its moves must be worked out again.

A tutorial program does not read a `.stdin` file. A program whose standard input is a file never gets past `END`'s
"Press any key to continue" (`tools\legacy_tests\README.md`), and a tutorial program ends with `END` until chapter
6 introduces `SYSTEM`.

A run of more than about 20 recipes goes to the suites VM: `just check guide-recipes --where vm` (`AGENTS.md`
working rule 6).

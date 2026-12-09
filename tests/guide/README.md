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

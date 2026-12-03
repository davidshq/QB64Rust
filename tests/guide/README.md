# The guide's recipes

Each recipe of the guide (`docs\guide\cookbook\`) shows one program, and each program is here, recorded with
`qb64pe.exe` and compared with `qb64rust` as a corpus program is (`tests\corpus\README.md` gives the conventions:
`.output`, `.err`, `.norun`, `.stdin`, `.files`, `.external`, `.screen`, `.keys`). `tools\reference\reference.py`
embeds each program in its page (`tools\reference\README.md`, "The guide"; OpenSpec change `guide-cookbook`).

| Path | Content |
|---|---|
| `recipes\<name>.bas` | The program of the page `docs\guide\cookbook\<name>.md`, with its recording beside it. A console program starts with `$CONSOLE:ONLY` |
| `recipes\<name>.files\` | The files a recipe reads, copied beside it before it is built |
| `pass.list` | The recipes the new compiler passes. Only grows |

A recipe's output must not depend on the clock, the machine or chance: a random recipe seeds `RANDOMIZE` with a
fixed number, and a timing recipe prints only whether the time stayed under a bound. A recipe that needs a person
(full screen, a sound) has a `.norun` file that says why, and its page says that it is not run.

```
python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\guide --record ^
    --glob "save-high-score.bas" --results target\legacy-tests-guide
python tools\legacy_tests\run_legacy_tests.py --suite corpus --corpus-root tests\guide ^
    --list tests\guide\pass.list --qb64 target\release\qb64rust.exe --results target\legacy-tests-guide
```

A run of more than about 20 recipes goes to the suites VM: `just check guide-recipes --where vm` (`CLAUDE.md`
working rule 6).

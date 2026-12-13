# The guide's pictures and sounds, and a timing

`blend_timing.bas` times `_PUTIMAGE` with blending on and off, for the tip on `_DONTBLEND` in
`docs\guide\topics\pictures-and-sprites.md`. Its results are in `tests\guide\README.md`. It is not a test: build
it with `qb64rust --edition next` and run it by hand.

`make_assets.py` writes the picture and sound files that the topic guides' programs load
(`docs\guide\topics\`, `tests\guide\topics\`; OpenSpec change `guide-topics`, design 4). Each file is made by
the script, so no picture or sound from elsewhere goes into the repository, and each can be made again.

```
python tools\guide\make_assets.py            # into tests\guide\topics\
python tools\guide\make_assets.py <folder>   # into <folder>\
```

A picture goes into the `.files` folder of the program that loads it. The sounds go into `sounds\`: their
programs are not run, and the test runner refuses data files beside a program it does not run.

It uses the standard library only, and integer arithmetic only, so two runs on any machine write the same
bytes. The files are committed. Run the script again only when it changes, and record again the programs that
load what changed.

| File | Loaded by | What it holds |
|---|---|---|
| `sprites-sheet.files\tiles.png`, `sprites-gem-hunt.files\tiles.png` | `sprites-sheet`, `sprites-gem-hunt` | Gem Hunt's six tiles of 32 x 32 pixels side by side, 192 x 32, RGBA: the floor (black), a wall of bricks, a green gem, a closed door, an open door, and the player, a yellow face on transparent pixels. Tile n starts at x = 32 * n. Its colors are those `c10-gem-hunt` draws with |
| `sprites-transparent.files\ball.png` | `sprites-transparent` | 32 x 32, RGBA: a red ball of radius 11, a ring of white with alpha 128 out to radius 14, and transparent pixels beyond |
| `sprites-transparent.files\ship.bmp` | `sprites-transparent` | 32 x 32, 24 bits, no alpha: a white and blue arrow pointing up, on magenta (255, 0, 255), the color `_CLEARCOLOR` makes transparent |
| `sounds\blip.wav` | `sound-effects`, `sound-music` | Mono, 16 bits, 22,050 samples a second: 0.12 s of a triangle wave of 880 Hz that fades out over its last two thirds |
| `sounds\tune.wav` | `sound-music` | The same format: eight notes (C, E, G, E, F, A, G, then a long C), each eighth note a quarter of a second, 2.5 s in all, made to loop |

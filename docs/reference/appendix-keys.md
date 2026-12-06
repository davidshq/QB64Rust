# Key codes

<!-- Written by tools/reference/reference.py render; do not edit. -->

The codes a key gives to [`_KEYHIT`](entries/_keyhit.md) and [`_KEYDOWN`](entries/_keydown.md), to
[`INKEY$`](entries/inkey-str.md), and to `INP(&H60)`, as libqb makes them, read from
`libqb/internal/c/libqb/include/keyboard.h` and `libqb/internal/c/libqb/src/keyboard.cpp`. The codes are for a US keyboard layout. The screen programs
`tests/corpus/screen/k02_keyhit` and `k07_inkey_modifiers`, recorded with QB64pe and compared with
QB64Rust, measure a part of each of the first two tables.

## `_KEYHIT` and `_KEYDOWN`

A key that types a character gives the character's code: `a` is 97 and, with Shift, `A` is 65. `_KEYHIT`
gives the code when the key goes down and its negative when it comes up. `_KEYDOWN(code)` is -1 while the
key is down. The keys that type no character give these codes (`kDirectKeyMap`):

| Key | Code |
|---|---|
| Escape | 27 |
| Enter | 13 |
| Tab | 9 |
| Backspace | 8 |
| Insert | 20992 |
| Delete | 21248 |
| Right | 19712 |
| Left | 19200 |
| Down | 20480 |
| Up | 18432 |
| Page Up | 18688 |
| Page Down | 20736 |
| Home | 18176 |
| End | 20224 |
| Caps Lock | 100301 |
| Scroll Lock | 100302 |
| Num Lock | 100300 |
| Print Screen | 100316 |
| Pause | 100019 |
| F1 | 15104 |
| F2 | 15360 |
| F3 | 15616 |
| F4 | 15872 |
| F5 | 16128 |
| F6 | 16384 |
| F7 | 16640 |
| F8 | 16896 |
| F9 | 17152 |
| F10 | 17408 |
| F11 | 34048 |
| F12 | 34304 |
| Left Shift | 100304 |
| Left Control | 100306 |
| Left Alt | 100308 |
| Left Windows | 100311 |
| Right Shift | 100303 |
| Right Control | 100305 |
| Right Alt | 100307 |
| Right Windows | 100312 |
| Menu | 100319 |

The keypad's keys give `_KEYHIT` the code of the main key they copy: with Num Lock on the digits are 48 to
57, with it off they are the codes of Insert, End, the arrows and the others. `_KEYDOWN` tells them apart
with codes of their own, and `_KEYDOWN` of the main key's code is also -1 while the keypad's key is down
(`keyboard_try_translate_numpad_keyhit` and `keyheld`):

| Key | `_KEYHIT`, Num Lock on | `_KEYDOWN`, Num Lock on | `_KEYHIT`, Num Lock off | `_KEYDOWN`, Num Lock off |
|---|---|---|---|---|
| Keypad 0 | 48 | 100256 | 20992 | 200000 |
| Keypad 1 | 49 | 100257 | 20224 | 200001 |
| Keypad 2 | 50 | 100258 | 20480 | 200002 |
| Keypad 3 | 51 | 100259 | 20736 | 200003 |
| Keypad 4 | 52 | 100260 | 19200 | 200004 |
| Keypad 5 | 53 | 100261 | 19456 | 200005 |
| Keypad 6 | 54 | 100262 | 19712 | 200006 |
| Keypad 7 | 55 | 100263 | 18176 | 200007 |
| Keypad 8 | 56 | 100264 | 18432 | 200008 |
| Keypad 9 | 57 | 100265 | 18688 | 200009 |
| Keypad . | 46 | 100266 | 21248 | 200010 |
| Keypad / | 47 | 100267 | 47 | 100267 |
| Keypad * | 42 | 100268 | 42 | 100268 |
| Keypad - | 45 | 100269 | 45 | 100269 |
| Keypad + | 43 | 100270 | 43 | 100270 |
| Keypad Enter | 13 | 100271 | 13 | 100271 |
| Keypad = | 100272 | 100272 | 100272 | 100272 |

## `INKEY$`

`INKEY$` gives one character, or two for a key that types none: `CHR$(0)` and a second code. The tables
write a number n for `CHR$(n)`, `0, n` for `CHR$(0) + CHR$(n)`, and nothing where the key with that
modifier gives nothing (`keyboard_scancode_lookup_table`).

| Key | Alone | Shift | Ctrl | Alt |
|---|---|---|---|---|
| Backspace | 8 | 8 | 127 | 0, 14 |
| Tab | 9 | 0, 15 | 0, 148 |  |
| Enter | 13 | 13 | 10 |  |
| Escape | 27 | 27 | 27 |  |
| Space | 32 | 32 | 32 |  |
| `0` | 48 | 41 |  | 0, 129 |
| `1` | 49 | 33 |  | 0, 120 |
| `2` | 50 | 64 | 0, 3 | 0, 121 |
| `3` | 51 | 35 |  | 0, 122 |
| `4` | 52 | 36 |  | 0, 123 |
| `5` | 53 | 37 |  | 0, 124 |
| `6` | 54 | 94 | 30 | 0, 125 |
| `7` | 55 | 38 |  | 0, 126 |
| `8` | 56 | 42 |  | 0, 127 |
| `9` | 57 | 40 |  | 0, 128 |
| `A` | 97 | 65 | 1 | 0, 30 |
| `B` | 98 | 66 | 2 | 0, 48 |
| `C` | 99 | 67 | 3 | 0, 46 |
| `D` | 100 | 68 | 4 | 0, 32 |
| `E` | 101 | 69 | 5 | 0, 18 |
| `F` | 102 | 70 | 6 | 0, 33 |
| `G` | 103 | 71 | 7 | 0, 34 |
| `H` | 104 | 72 | 8 | 0, 35 |
| `I` | 105 | 73 | 9 | 0, 23 |
| `J` | 106 | 74 | 10 | 0, 36 |
| `K` | 107 | 75 | 11 | 0, 37 |
| `L` | 108 | 76 | 12 | 0, 38 |
| `M` | 109 | 77 | 13 | 0, 50 |
| `N` | 110 | 78 | 14 | 0, 49 |
| `O` | 111 | 79 | 15 | 0, 24 |
| `P` | 112 | 80 | 16 | 0, 25 |
| `Q` | 113 | 81 | 17 | 0, 16 |
| `R` | 114 | 82 | 18 | 0, 19 |
| `S` | 115 | 83 | 19 | 0, 31 |
| `T` | 116 | 84 | 20 | 0, 20 |
| `U` | 117 | 85 | 21 | 0, 22 |
| `V` | 118 | 86 | 22 | 0, 47 |
| `W` | 119 | 87 | 23 | 0, 17 |
| `X` | 120 | 88 | 24 | 0, 45 |
| `Y` | 121 | 89 | 25 | 0, 21 |
| `Z` | 122 | 90 | 26 | 0, 44 |
| F1 | 0, 59 | 0, 84 | 0, 94 | 0, 104 |
| F2 | 0, 60 | 0, 85 | 0, 95 | 0, 105 |
| F3 | 0, 61 | 0, 86 | 0, 96 | 0, 106 |
| F4 | 0, 62 | 0, 87 | 0, 97 | 0, 107 |
| F5 | 0, 63 | 0, 88 | 0, 98 | 0, 108 |
| F6 | 0, 64 | 0, 89 | 0, 99 | 0, 109 |
| F7 | 0, 65 | 0, 90 | 0, 100 | 0, 110 |
| F8 | 0, 66 | 0, 91 | 0, 101 | 0, 111 |
| F9 | 0, 67 | 0, 92 | 0, 102 | 0, 112 |
| F10 | 0, 68 | 0, 93 | 0, 103 | 0, 113 |
| F11 | 0, 133 | 0, 133 | 0, 137 | 0, 139 |
| F12 | 0, 134 | 0, 134 | 0, 138 | 0, 140 |
| Home | 0, 71 | 0, 71 | 0, 119 | 0, 151 |
| Up | 0, 72 | 0, 72 | 0, 141 | 0, 152 |
| Page Up | 0, 73 | 0, 73 | 0, 132 | 0, 153 |
| Left | 0, 75 | 0, 75 | 0, 115 | 0, 155 |
| Right | 0, 77 | 0, 77 | 0, 116 | 0, 157 |
| End | 0, 79 | 0, 79 | 0, 117 | 0, 159 |
| Down | 0, 80 | 0, 80 | 0, 145 | 0, 160 |
| Page Down | 0, 81 | 0, 81 | 0, 118 | 0, 161 |
| Insert | 0, 82 | 0, 82 | 0, 146 | 0, 162 |
| Delete | 0, 83 | 0, 83 | 0, 147 | 0, 163 |

The keypad: with Num Lock off, a key gives what Insert, End and the others give; with Num Lock on, the
digit or the `.`.

| Key | Num Lock off | Shift | Ctrl | Alt | Num Lock on | Num Lock on, Shift |
|---|---|---|---|---|---|---|
| Keypad 0 | 0, 82 | 48 | 0, 146 |  | 48 | 0, 82 |
| Keypad 1 | 0, 79 | 49 | 0, 117 |  | 49 | 0, 79 |
| Keypad 2 | 0, 80 | 50 | 0, 145 |  | 50 | 0, 80 |
| Keypad 3 | 0, 81 | 51 | 0, 118 |  | 51 | 0, 81 |
| Keypad 4 | 0, 75 | 52 | 0, 115 |  | 52 | 0, 75 |
| Keypad 5 | 0, 76 | 53 | 0, 143 |  | 53 | 0, 76 |
| Keypad 6 | 0, 77 | 54 | 0, 116 |  | 54 | 0, 77 |
| Keypad 7 | 0, 71 | 55 | 0, 119 |  | 55 | 0, 71 |
| Keypad 8 | 0, 72 | 56 | 0, 141 |  | 56 | 0, 72 |
| Keypad 9 | 0, 73 | 57 | 0, 132 |  | 57 | 0, 73 |
| Keypad . | 0, 83 | 46 | 0, 147 |  | 46 | 0, 83 |
| Keypad / | 47 | 47 | 0, 149 | 0, 164 | 47 | 47 |
| Keypad * | 42 | 42 | 0, 150 | 0, 55 | 42 | 42 |
| Keypad - | 45 | 45 | 0, 142 | 0, 74 | 45 | 45 |
| Keypad + | 43 | 43 | 0, 144 | 0, 78 | 43 | 43 |
| Keypad Enter | 13 | 13 | 10 | 0, 166 | 13 | 13 |

## `INP(&H60)`

`INP(&H60)` gives the scan code of the last key that went down, as the IBM PC's keyboard port gave it, and
the scan code plus 128 when it comes up. The codes (`glfw_key_to_dos_scancode`):

| Key | Down | Up |
|---|---|---|
| Escape | 1 | 129 |
| `1` | 2 | 130 |
| `2` | 3 | 131 |
| `3` | 4 | 132 |
| `4` | 5 | 133 |
| `5` | 6 | 134 |
| `6` | 7 | 135 |
| `7` | 8 | 136 |
| `8` | 9 | 137 |
| `9` | 10 | 138 |
| `0` | 11 | 139 |
| `-` | 12 | 140 |
| `=` | 13 | 141 |
| Backspace | 14 | 142 |
| Tab | 15 | 143 |
| `Q` | 16 | 144 |
| `W` | 17 | 145 |
| `E` | 18 | 146 |
| `R` | 19 | 147 |
| `T` | 20 | 148 |
| `Y` | 21 | 149 |
| `U` | 22 | 150 |
| `I` | 23 | 151 |
| `O` | 24 | 152 |
| `P` | 25 | 153 |
| `[` | 26 | 154 |
| `]` | 27 | 155 |
| Enter | 28 | 156 |
| Keypad Enter | 28 | 156 |
| Left Control | 29 | 157 |
| Right Control | 29 | 157 |
| `A` | 30 | 158 |
| `S` | 31 | 159 |
| `D` | 32 | 160 |
| `F` | 33 | 161 |
| `G` | 34 | 162 |
| `H` | 35 | 163 |
| `J` | 36 | 164 |
| `K` | 37 | 165 |
| `L` | 38 | 166 |
| `;` | 39 | 167 |
| `'` | 40 | 168 |
| `` ` `` | 41 | 169 |
| Left Shift | 42 | 170 |
| `\` | 43 | 171 |
| `Z` | 44 | 172 |
| `X` | 45 | 173 |
| `C` | 46 | 174 |
| `V` | 47 | 175 |
| `B` | 48 | 176 |
| `N` | 49 | 177 |
| `M` | 50 | 178 |
| `,` | 51 | 179 |
| `.` | 52 | 180 |
| `/` | 53 | 181 |
| Keypad / | 53 | 181 |
| Right Shift | 54 | 182 |
| Keypad * | 55 | 183 |
| Print Screen | 55 | 183 |
| Left Alt | 56 | 184 |
| Right Alt | 56 | 184 |
| Space | 57 | 185 |
| Caps Lock | 58 | 186 |
| F1 | 59 | 187 |
| F2 | 60 | 188 |
| F3 | 61 | 189 |
| F4 | 62 | 190 |
| F5 | 63 | 191 |
| F6 | 64 | 192 |
| F7 | 65 | 193 |
| F8 | 66 | 194 |
| F9 | 67 | 195 |
| F10 | 68 | 196 |
| Num Lock | 69 | 197 |
| Scroll Lock | 70 | 198 |
| Pause | 70 | 198 |
| Keypad 7 | 71 | 199 |
| Home | 71 | 199 |
| Keypad 8 | 72 | 200 |
| Up | 72 | 200 |
| Keypad 9 | 73 | 201 |
| Page Up | 73 | 201 |
| Keypad - | 74 | 202 |
| Keypad 4 | 75 | 203 |
| Left | 75 | 203 |
| Keypad 5 | 76 | 204 |
| Keypad 6 | 77 | 205 |
| Right | 77 | 205 |
| Keypad + | 78 | 206 |
| Keypad 1 | 79 | 207 |
| End | 79 | 207 |
| Keypad 2 | 80 | 208 |
| Down | 80 | 208 |
| Keypad 3 | 81 | 209 |
| Page Down | 81 | 209 |
| Keypad 0 | 82 | 210 |
| Insert | 82 | 210 |
| Keypad . | 83 | 211 |
| Delete | 83 | 211 |
| F11 | 87 | 215 |
| F12 | 88 | 216 |
| Keypad = | 89 | 217 |
| Left Windows | 91 | 219 |
| Right Windows | 92 | 220 |
| Menu | 93 | 221 |
| F13 | 100 | 228 |
| F14 | 101 | 229 |
| F15 | 102 | 230 |

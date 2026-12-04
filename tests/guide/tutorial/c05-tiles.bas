' Gem Hunt, chapter 5: the three things the game draws.
OPTION _EXPLICIT
CONST TILE = 32
CONST WALL_COLOR = _RGB32(110, 110, 120)
CONST GEM_COLOR = _RGB32(0, 220, 120)
CONST PLAYER_COLOR = _RGB32(255, 210, 0)

SCREEN _NEWIMAGE(15 * TILE, 12 * TILE, 32)
_TITLE "Gem Hunt"

' A wall: a filled square.
LINE (1 * TILE, 1 * TILE)-(2 * TILE - 1, 2 * TILE - 1), WALL_COLOR, BF

' A gem: a small circle, filled in.
CIRCLE (3 * TILE + TILE / 2, 1 * TILE + TILE / 2), 8, GEM_COLOR
PAINT (3 * TILE + TILE / 2, 1 * TILE + TILE / 2), GEM_COLOR

' The player: a larger circle, filled in.
CIRCLE (5 * TILE + TILE / 2, 1 * TILE + TILE / 2), 12, PLAYER_COLOR
PAINT (5 * TILE + TILE / 2, 1 * TILE + TILE / 2), PLAYER_COLOR

_PRINTSTRING (1 * TILE, 3 * TILE), "A wall, a gem and the player."
END

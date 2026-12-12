"""Writes the picture and sound files of the guide's topic programs (OpenSpec change guide-topics, design 4), into the
`.files` folders of the programs that load them, and the sounds into `sounds/`. Each file is made here, so no picture
or sound from elsewhere goes into the repository, and each can be made again.

    python tools/guide/make_assets.py            # into tests/guide/topics/
    python tools/guide/make_assets.py <folder>   # into <folder>/

Standard library only, and integer arithmetic only, so that two runs on any machine write the same bytes. The files
are committed; run the script again only when it changes. What each file holds is in `tools/guide/README.md`.
"""

import io
import struct
import sys
import wave
import zlib
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
TOPICS = REPO / "tests" / "guide" / "topics"

# Gem Hunt's tile (tests/guide/tutorial/c10-gem-hunt.bas) and its colors.
TILE = 32
BLACK = (0, 0, 0, 255)
CLEAR = (0, 0, 0, 0)
WALL = (110, 110, 120, 255)
MORTAR = (70, 70, 80, 255)
GEM = (0, 220, 120, 255)
GEM_LIGHT = (150, 255, 200, 255)
DOOR = (150, 90, 40, 255)
KNOB = (255, 210, 0, 255)
PLAYER = (255, 210, 0, 255)
EYE = (40, 30, 0, 255)
# The color a picture with no alpha channel keeps for its background, which `_CLEARCOLOR` makes transparent.
MAGENTA = (255, 0, 255, 255)

RATE = 22050


def png(width: int, rows: list[list[tuple[int, int, int, int]]]) -> bytes:
    """An RGBA PNG `width` pixels wide; `rows` are lists of (r, g, b, a), top row first."""

    def chunk(kind: bytes, body: bytes) -> bytes:
        """One chunk of the file: its length, kind, body and CRC."""
        return (
            struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
        )

    raw = b"".join(b"\0" + b"".join(bytes(p) for p in r) for r in rows)
    ihdr = struct.pack(">IIBBBBB", width, len(rows), 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def bmp24(width: int, rows: list[list[tuple[int, int, int, int]]]) -> bytes:
    """A bottom-up 24-bit BMP with no alpha channel; `rows` are lists of (r, g, b, a), top row first, alpha
    dropped."""
    stride = (width * 3 + 3) // 4 * 4
    data = b"".join(
        b"".join(bytes((b, g, r)) for r, g, b, _ in row) + b"\0" * (stride - width * 3)
        for row in reversed(rows)
    )
    info = struct.pack("<IiiHHIIiiII", 40, width, len(rows), 1, 24, 0, len(data), 2835, 2835, 0, 0)
    head = struct.pack("<2sIHHI", b"BM", 14 + 40 + len(data), 0, 0, 14 + 40)
    return head + info + data


def inside_circle(x: int, y: int, cx: int, cy: int, r: int) -> bool:
    """Whether the pixel (x, y) lies within `r` of (cx, cy), measured from the pixel's center in half pixels."""
    dx, dy = 2 * x + 1 - 2 * cx, 2 * y + 1 - 2 * cy
    return dx * dx + dy * dy <= 4 * r * r


def tile(kind: str) -> list[list[tuple[int, int, int, int]]]:
    """One 32 x 32 tile of Gem Hunt: `floor`, `wall`, `gem`, `door`, `open` (an open door) or `player`."""

    def pixel(x: int, y: int) -> tuple[int, int, int, int]:
        """The tile's pixel (x, y)."""
        if kind == "wall":
            # Bricks of 16 x 8 with lines of mortar, each row of bricks set off by half a brick.
            shift = 8 if (y // 8) % 2 else 0
            return MORTAR if y % 8 == 7 or (x + shift) % 16 == 15 else WALL
        if kind == "gem":
            # A diamond: |x - 16| + |y - 16| <= 10, lighter in its top left quarter.
            d = abs(2 * x + 1 - TILE) + abs(2 * y + 1 - TILE)
            if d > 20:
                return BLACK
            return GEM_LIGHT if x < 16 and y < 16 and d < 12 else GEM
        if kind in ("door", "open"):
            edge = x in (4, 27) or y in (0, 31)
            if not 4 <= x <= 27:
                return BLACK
            if kind == "open":
                return DOOR if edge else BLACK
            return KNOB if inside_circle(x, y, 22, 17, 2) else DOOR
        if kind == "player":
            # A face with two eyes on a transparent background, so that it is drawn over the floor.
            if not inside_circle(x, y, 16, 16, 12):
                return CLEAR
            if inside_circle(x, y, 12, 13, 2) or inside_circle(x, y, 20, 13, 2):
                return EYE
            return PLAYER
        return BLACK

    return [[pixel(x, y) for x in range(TILE)] for y in range(TILE)]


SHEET = ("floor", "wall", "gem", "door", "open", "player")


def sheet() -> bytes:
    """Gem Hunt's tiles side by side in one PNG, in the order of SHEET: tile n starts at x = 32 * n."""
    tiles = [tile(k) for k in SHEET]
    return png(TILE * len(tiles), [[p for t in tiles for p in t[y]] for y in range(TILE)])


def ball() -> bytes:
    """A 32 x 32 PNG with transparent pixels: a red ball, a ring of half-transparent white around it, and nothing
    beyond."""
    rows = []
    for y in range(TILE):
        row = []
        for x in range(TILE):
            if inside_circle(x, y, 16, 16, 11):
                row.append((220, 40, 40, 255))
            elif inside_circle(x, y, 16, 16, 14):
                row.append((255, 255, 255, 128))
            else:
                row.append(CLEAR)
        rows.append(row)
    return png(TILE, rows)


def ship() -> bytes:
    """A 32 x 32 24-bit BMP with no alpha: a white arrow pointing up, with a blue body, on magenta."""
    rows = []
    for y in range(TILE):
        row = []
        for x in range(TILE):
            half = abs(2 * x + 1 - TILE) // 2
            if 4 <= y <= 27 and half <= (y - 4) // 2:
                row.append((255, 255, 255, 255) if y < 14 else (40, 80, 220, 255))
            else:
                row.append(MAGENTA)
        rows.append(row)
    return bmp24(TILE, rows)


def triangle(freq: int, count: int, volume: int) -> list[int]:
    """`count` samples of a triangle wave of `freq` Hz at RATE, each from -volume to volume, in integers."""
    step = freq * (1 << 32) // RATE
    out = []
    phase = 0
    for _ in range(count):
        p = phase >> 16
        level = (p if p < 32768 else 65535 - p) * 2 - 32767
        out.append(level * volume // 32767)
        phase = (phase + step) & 0xFFFFFFFF
    return out


def fade(samples: list[int], start: int) -> list[int]:
    """The samples with a straight fade to silence from sample `start` to the end."""
    n = len(samples) - start
    return samples[:start] + [s * (n - i) // n for i, s in enumerate(samples[start:])]


def wav(samples: list[int]) -> bytes:
    """A mono 16-bit WAV file at RATE."""
    buf = io.BytesIO()
    with wave.open(buf, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<h", s) for s in samples))
    return buf.getvalue()


def blip() -> bytes:
    """A short blip: 0.12 s of 880 Hz that fades out over its last two thirds."""
    n = RATE * 12 // 100
    return wav(fade(triangle(880, n, 12000), n // 3))


# The tune: C, E, G, E, F, A, G and a long C, each eighth note a quarter of a second (120 beats a minute).
TUNE = ((262, 1), (330, 1), (392, 1), (330, 1), (349, 1), (440, 1), (392, 1), (262, 3))


def tune() -> bytes:
    """A few bars that loop: the notes of TUNE, each fading out over its last fifth so that notes do not click."""
    samples: list[int] = []
    for freq, eighths in TUNE:
        n = RATE * eighths // 4
        samples += fade(triangle(freq, n, 8000), n * 4 // 5)
    return wav(samples)


def files() -> dict[str, bytes]:
    """The bytes of each file, by its path below the topics folder."""
    tiles = sheet()
    return {
        "sprites-sheet.files/tiles.png": tiles,
        "sprites-gem-hunt.files/tiles.png": tiles,
        "sprites-transparent.files/ball.png": ball(),
        "sprites-transparent.files/ship.bmp": ship(),
        # The sound programs are not run (.norun), and the runner refuses data files beside a .norun program, so
        # their sounds are in a folder of their own; the guide tells the reader to copy them beside the program.
        "sounds/blip.wav": blip(),
        "sounds/tune.wav": tune(),
    }


def main(argv: list[str]) -> int:
    """Writes every file into the topics folder, or the folder given; prints each path."""
    root = Path(argv[1]) if len(argv) > 1 else TOPICS
    for name, data in files().items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        print(path.relative_to(root).as_posix(), len(data), "bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

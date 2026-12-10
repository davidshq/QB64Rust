"""The hashes the tools share: the framing of the cache keys of the test runner
(run_legacy_tests.py) and the call-site check (tools/callsite/callsite.py), and the SHA-256 of a
file (the runner, compiler_copy.py, tools/clean/clean.py).

Each part goes into the hash after its length, as 8 bytes little-endian, so two different lists
of parts never feed the hash the same bytes.
"""

from __future__ import annotations

import hashlib
from pathlib import Path


def file_sha256(path: Path) -> str:
    """The SHA-256 of the file, as hex digits."""
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def framed(h, *parts: bytes) -> None:
    """Feeds each of parts to the hash object h, each after its length."""
    for part in parts:
        h.update(len(part).to_bytes(8, "little"))
        h.update(part)

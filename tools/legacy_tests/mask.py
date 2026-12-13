"""The masking of a local folder in recorded output: the test runner (run_legacy_tests.py) and the
scripts that record the old compiler's output (verification/v40_rc.py, verification/v68_warnings.py)
write the folder as <verification>, so that no local path goes into the repo (AGENTS.md, rule 2).
"""

from __future__ import annotations

import os
import re
from pathlib import Path


def short_path(folder: Path) -> str | None:
    """The folder's 8.3 spelling on Windows (VERIFI~1 for verification), which FILES prints; None when it has
    none or is the same, or outside Windows."""
    if os.name != "nt":
        return None
    import ctypes  # pylint: disable=import-outside-toplevel

    buf = ctypes.create_unicode_buffer(1024)
    n = ctypes.windll.kernel32.GetShortPathNameW(str(folder), buf, len(buf))
    if n == 0 or n >= len(buf):
        return None
    short = buf.value
    return None if short.lower() == str(folder).lower() else short


def mask_folder(data: bytes, folder: Path) -> bytes:
    """data with every spelling of folder (either slash, any letter case, its 8.3 form) replaced by
    <verification>.

    The compiler names an included file by its full path, and a program may print its own (FILES prints the
    8.3 form, verification/v58_s02_files); no local path goes into the repo (AGENTS.md, rule 2), and a compare
    runs in another folder."""
    for spelling in filter(None, (str(folder), short_path(folder))):
        pattern = re.compile(
            rb"[\\/]+".join(re.escape(p.encode()) for p in re.split(r"[\\/]+", spelling)),
            re.IGNORECASE,
        )
        data = pattern.sub(b"<verification>", data)
    return data

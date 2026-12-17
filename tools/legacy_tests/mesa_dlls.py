"""Mesa's software OpenGL beside a test program, for a machine whose own OpenGL cannot make a window.

Shared by run_legacy_tests.py and tools/libqb/unit_tests.py, which imports this file alone so that a change to the
runner does not rerun libqb's unit tests.
"""

import os
import shutil
from pathlib import Path

# QB64RUST_OPENGL_DIR names a folder holding Mesa's software OpenGL, for a machine whose own OpenGL cannot make a
# QB64 program's window: the suites VM, whose display is Hyper-V's synthetic adapter (OpenSpec change vm-suites,
# design D7; tools/winvm/README.md). Unset, nothing is linked.
OPENGL_DIR_VAR = "QB64RUST_OPENGL_DIR"
OPENGL_DLLS = ("opengl32.dll", "libgallium_wgl.dll")


def link_opengl(exe: Path) -> None:
    """With QB64RUST_OPENGL_DIR set, puts Mesa's two DLLs beside exe, where Windows looks first for a DLL a program
    loads. Hard links, so that thousands of programs take no space and no time; a copy when the folder is on
    another volume. A DLL already there is kept. Call it after the folder is reset and before the program starts.
    Nothing for a build of the wasm target (<name>.js), which loads no DLL: tools/wasm/browser.mjs writes every file
    of a page's folder into the page, and the 59 MB of Mesa's DLL made each page start 15 s or more later."""
    folder = os.environ.get(OPENGL_DIR_VAR)
    if not folder or exe.suffix == ".js":
        return
    for name in OPENGL_DLLS:
        target = exe.parent / name
        if target.exists():
            continue
        source = Path(folder) / name
        try:
            os.link(source, target)
        except FileExistsError:
            pass  # another worker's program in the same folder
        except OSError:
            shutil.copyfile(source, target)

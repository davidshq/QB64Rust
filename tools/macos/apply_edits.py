"""Applies edit files of tools/libqb/edits to a QB64pe checkout, in place (openspec change m8-macos).

tools/macos/build_qb64pe.sh uses it so that the QB64pe built for the macOS recordings has the edits named here,
read and applied by copy_libqb.py's own code, so that the two cannot differ. An edit's `file:` path under libqb/
is the same path in a QB64pe checkout.

Usage: python3 tools/macos/apply_edits.py <QB64pe checkout> <edit file>...
"""

import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "libqb"))
import copy_libqb  # noqa: E402


def main(argv):
    """Applies each named edit file to its file in the checkout, in place; returns 1 when an edit
    file holds no edit."""
    if len(argv) < 2:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        return 2
    tree = pathlib.Path(argv[0])
    for path in argv[1:]:
        edit = pathlib.Path(path)
        # load_edits reads a folder; read the one file through a folder that holds only it.
        edits = [e for e in copy_libqb.load_edits(edit.parent) if e[0] == edit.name]
        if not edits:
            print(f"{edit}: no such edit", file=sys.stderr)
            return 1
        target = edits[0][1]
        files = {target: (tree / target).read_bytes()}
        (tree / target).write_bytes(copy_libqb.apply_edits(files, edits)[target])
        print(f"applied {edit.name} to {target}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

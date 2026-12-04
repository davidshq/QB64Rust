#!/usr/bin/env bash
# Build QB64pe's own compiler on macOS at the reference commit, in a scratch folder (openspec change m8-macos,
# design D9). The twin of tools/linux/build_qb64pe.sh. The result records the macOS sidecars
# (run_legacy_tests.py --record --platform macos --qb-root <scratch>).
#
# It runs on a GitHub macOS runner (macos-suites.yml), where there is no reference clone beside this repository.
# So the source is a clone given as the second argument, or else QB64pe's repository on GitHub. Either way the
# scratch folder checks out the commit `libqb/SOURCE.md` names and builds there, as QB64pe's `setup_osx.command`
# does (`make OS=osx BUILD_QB64=y`), with one edit of this project applied (D-086, below).
#
# Usage: tools/macos/build_qb64pe.sh <scratch> [clone]
#   <scratch>  a folder that does not exist yet or is empty
#   [clone]    a clone of QB64pe, or its URL; default: QB64pe beside this repository if there is one, else
#              https://github.com/QB64-Phoenix-Edition/QB64pe.git
# Writes the build's output to <scratch>/build.log. Prints the folder of the built qb64pe on its last line.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
scratch="${1:?usage: build_qb64pe.sh <scratch> [clone]}"
clone="${2:-}"
if [[ -z "$clone" ]]; then
    if [[ -d "$here/../QB64pe/.git" ]]; then
        clone="$here/../QB64pe"
    else
        clone="https://github.com/QB64-Phoenix-Edition/QB64pe.git"
    fi
fi

commit="$(sed -n 's/^Commit: `\([0-9a-f]*\)`.*/\1/p' "$here/libqb/SOURCE.md")"
[[ -n "$commit" ]] || { echo "no commit in $here/libqb/SOURCE.md" >&2; exit 1; }
if [[ -e "$scratch" && -n "$(ls -A "$scratch")" ]]; then
    echo "$scratch is not empty" >&2
    exit 1
fi

git clone --quiet --no-checkout "$clone" "$scratch"
cd "$scratch"
git -c advice.detachedHead=false checkout --quiet "$commit"
# The one edit of this project's libqb that the recordings need on a runner: without it, no window opens there
# (DIVERGENCES-QB64PE.md D-086). Only that edit: the others would change what QB64pe prints.
python3 "$here/tools/macos/apply_edits.py" . "$here/tools/libqb/edits/d086-macos-software-renderer.edit"

make OS=osx BUILD_QB64=y -j3 >build.log 2>&1 || { tail -40 build.log >&2; exit 1; }
[[ -x qb64pe ]] || { echo "no qb64pe was built (build.log)" >&2; exit 1; }
pwd

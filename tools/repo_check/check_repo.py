"""Checks tracked files for two project rules (AGENTS.md):

* Rule 2: nothing private goes into the repo. Flags full local paths (any drive path such as C:\\Users\\... or
  D:\\work\\..., and /c/Users/..., /c/code/...), home folders (/home/<name>/, /Users/<name>/), temp folders
  (AppData\\Local\\Temp) and network shares (\\\\host\\share). Host names cannot be recognised; check by eye.
* Rule 7: text passed through a shell can collapse backslash escapes into control characters. Flags bytes
  0x00-0x1F other than tab, LF and the CR of CR LF.

Files marked -text in .gitattributes (recorded program output, byte-exact test programs), other recorded
output (RECORDED below) and binary files are not checked for control bytes; every file is checked for paths. A line that must show such a path as an example
(as AGENTS.md does) is allowed by ALLOWED below, by file and text.

Usage: python tools/repo_check/check_repo.py [--untracked]   (from anywhere in the repo; exit status 1 on
findings; --untracked also checks new files that are not staged yet, unless git ignores them)
"""

import fnmatch
import re
import subprocess
import sys

PATH_PATTERNS = [
    (re.compile(rb"(?<![\w%])[A-Za-z]:[\\/]+[\w$ .-]+[\\/]"), "local path"),
    (re.compile(rb"(?<![\w.])/[a-z]/(Users|code)/", re.IGNORECASE), "local path (POSIX form)"),
    (re.compile(rb"(?<![\w.])/(home|Users)/[\w.-]+/"), "home folder"),
    (re.compile(rb"AppData[\\/]+Local[\\/]+Temp", re.IGNORECASE), "temp folder"),
    (re.compile(rb"(?<![\\\w])\\\\[A-Za-z][\w.-]*\\[\w$]"), "network share"),
]

# (file glob, bytes the line contains): paths that are not private. The examples in the rules themselves; a path
# made up to not exist; GitHub's runner folder (public); and the compiler-discovery unit tests, which are about
# made-up paths (C:\qb, /home/u/proj).
ALLOWED = [
    ("AGENTS.md", rb"o full local paths"),  # "No" or "no": the rule's line may start either way
    ("tools/repo_check/check_repo.py", rb""),
    ("tools/repo_check/test_check_repo.py", rb""),
    ("*", rb"does\\not\\exist"),
    ("*", rb"does/not/exist"),
    ("*", rb"/home/runner/"),
    ("vscode/test/unit/discovery.test.ts", rb""),
    # The `qb64rust test --format json` parsing tests: a made-up file path (C:\ws\lib\math_test.bas).
    ("vscode/test/unit/testOutput.test.ts", rb""),
    # Upstream's test of its relative-path function, copied unedited (design D1 of m2-upstream-tests): made-up
    # paths (/home/user/proj, C:\proj).
    ("tests/upstream/compile_tests/qb64pe/file.bas", rb""),
    ("tests/upstream/compile_tests/qb64pe/file.output", rb""),
    # The old compiler's -y output of that test (tests/format/README.md): the same made-up paths.
    ("tests/format/upstream/qb64pe/file.bas", rb""),
    # The folder every Windows Sandbox of the sandbox family sees its run in, inside the sandbox, not the host's
    # (tools/sandbox/README.md), in the sandbox's files and its change's documents only (archived too: the glob's
    # `*` takes the archive's dated folder); and the made-up host paths of the runner's tests, each by itself.
    ("tools/sandbox/*", rb"C:\run"),
    ("openspec/*desktop-sandbox/*", rb"C:\run"),
    # The same folder inside the test VM, the guest's, not the host's (tools/winvm/README.md).
    ("tools/winvm/*", rb"C:\run"),
    ("tools/self_build/ide_inside.ps1", rb"C:\run"),
    ("openspec/*windows-vm/*", rb"C:\run"),
    ("tools/sandbox/test_run.py", rb"X:\some & where"),
    ("tools/sandbox/test_run.py", rb"Q:\only\this"),
    ("tools/sandbox/test_run.py", rb"Z:\no\WindowsSandbox.exe"),
    # The community check's tests of how a message is cleaned of paths outside the clone: made-up paths.
    ("tools/community/test_community.py", rb"C:\\secret\\dir"),
    ("tools/community/test_community.py", rb"C:/work/community/draw"),
    # The hook's tests: a command that cds into a made-up folder.
    ("tools/hooks/test_hooks.py", rb'cd "/c/code/x"'),
    # The browser launcher's tests of where it looks for Chrome: made-up folders on a drive X:.
    ("tools/wasm/test_find_chrome.py", rb'"X:\\'),
    # The make line's and the include comments' unit tests: made-up toolchain and build folders.
    ("crates/driver/src/build.rs", rb"C:\\tc\\bin\\"),
    ("crates/driver/src/build.rs", rb"C:/other/build/"),
    ("crates/driver/src/build.rs", rb"C:\\other\\build\\"),
    # The printer's folder inside each Windows Sandbox, not the host's (tools/sandbox/README.md, "The printer").
    ("tools/sandbox/*", rb"C:\print"),
    ("openspec/*sandbox-printer-dialogs/*", rb"C:\print"),
    # libqb's text from QB64pe and curl (checked since OpenSpec change own-libqb): example paths in comments, a
    # made-up debug file name, and a format string the drive pattern takes for a path. None is private.
    ("libqb/internal/c/libqb/src/filesystem.cpp", rb"%USERPROFILE%\AppData\Local\Temp"),
    ("libqb/internal/c/libqb/src/filesystem.cpp", rb"(i.e. C:/Windows/*.* or /usr/lib/* etc.)"),
    ("libqb/internal/c/libqb/src/graphics.cpp", rb'"c:\\qb64\\20c.txt"'),
    ("libqb/internal/c/parts/network/http/curl/lib/curlx/win32-fopen.c", rb"C:\foo\bar"),
    ("libqb/internal/c/parts/network/http/curl/lib/curlx/win32-fopen.c", rb"\\server\c$\longpath"),
    # Windows' own fonts, at the same path on every machine.
    ("tests/libqb/whole/*.h", rb"C:/Windows/Fonts"),
    # Made-up profiles and folders: paths with a space or a symbol (OpenSpec change build-path-spaces).
    ("CHANGELOG.md", rb"C:\Users\John Smith"),
    ("CHANGELOG.md", rb"C:\Tools\QB64Rust IDE"),
    ("crates/driver/src/build.rs", rb"C:/Users/John Smith/"),
    ("docs/todo/STATUS.md", rb"C:\Users\Tom & Ann"),
    ("openspec/*build-path-spaces/*", rb"C:\Users\Tom & Ann"),
    ("openspec/*build-path-spaces/*", rb"C:\Users\Jane Doe"),
    # The dependency cache's place, the profile left out.
    ("openspec/*project-dependencies/*", rb"\AppData\Local\qb64rust\dependencies\checkouts"),
    # A backslash in a string is plain text: the programs that measure it, and the documents that say so.
    ("verification/v95_a*", rb"C:\temp\n"),
    ("tests/verification/diverged/v95_a1_*", rb"C:\temp\n"),
    ("docs/todo/someday/language.md", rb'"C:\temp\new"'),
    ("openspec/*string-interpolation/*", rb"C:\games\{f$}"),
    # Unit tests' made-up paths, and a BASIC label before an escaped line end, which reads as a drive.
    ("crates/driver/tests/it/guide_transcripts.rs", rb"C:\scratch\qb64rust-tx-a"),
    ("crates/driver/tests/it/guide_transcripts.rs", rb"C:\\scratch\\qb64rust-tx-a"),
    ("crates/driver/tests/it/guide_transcripts.rs", rb"C:\\Users\\x\\Temp\\"),
    ("crates/driver/tests/it/guide_transcripts.rs", rb"C:\\x\\p.exe"),
    ("crates/driver/tests/it/guide_transcripts.rs", rb"see ..\\lib.bm"),
    ("crates/driver/tests/it/editions.rs", rb"other:\nEND IF\n"),
    ("crates/syntax/src/program.rs", rb'"C:/lib/a.bi"'),
    # The workspace of GitHub's Windows runner (public), and a made-up profile.
    ("tools/check/fetch_merge.py", rb"(D:\a\..."),
    ("tools/check/test_fetch_merge.py", rb"D:\\a\\"),
    ("tools/check/test_fetch_merge.py", rb"C:/Users/someone/x"),
]

BINARY_SUFFIXES = (".bin", ".exe", ".png", ".ico", ".7z", ".zip", ".vsix")

# Output recorded from the old compiler or its programs: control bytes there are measured behaviour (NULs after
# `INF` in v02, a 0x01 in a qb64pe include message, the `-x` progress bar's CRs).
RECORDED = [
    "verification/*.out.txt",
    # The new compiler's own reviewed output for a program that differs from QB64pe on purpose: measured too.
    "tests/verification/diverged/*.out.txt",
    "verification/*.compile.txt",
    "vscode/test-fixtures/compiler/*.out.txt",
]

# Programs saved as code page 437 on purpose, whose strings hold byte 3 (the heart).
CODE_PAGE_437 = [
    "tests/frontend/encoding_cp437_ir.bas",
    "verification/v74_f1_twin_cp437.bas",
    # The code page 437 include of `v88_b3_cp437_include` (OpenSpec change `utf8-strings`).
    "verification/v88_inc/box.bi",
]


def git(*args: str, stdin: bytes = b"", cwd: str | None = None) -> bytes:
    """The stdout of a git command; raises when git fails."""
    return subprocess.run(
        ["git", *args], input=stdin, cwd=cwd, check=True, capture_output=True
    ).stdout


def unchecked_text(root: str, paths: list[str]) -> set[str]:
    """Paths whose `text` attribute is unset (-text)."""
    out = git(
        "check-attr", "--stdin", "-z", "text", stdin="\0".join(paths).encode(), cwd=root
    ).split(b"\0")
    triples = zip(out[0::3], out[1::3], out[2::3])
    return {p.decode() for p, _, v in triples if v == b"unset"}


def allowed(path: str, line: bytes) -> bool:
    """Whether the line of the file is a listed exception."""
    return any(fnmatch.fnmatch(path, f) and text in line for f, text in ALLOWED)


def control_bytes(data: bytes) -> list[tuple[int, int]]:
    """(line number, byte) for each control byte other than tab, LF and the CR of CR LF."""
    found = []
    line = 1
    for i, b in enumerate(data):
        if b == 0x0A:
            line += 1
        elif b < 0x20 and b != 0x09 and not (b == 0x0D and data[i + 1 : i + 2] == b"\n"):
            found.append((line, b))
    return found


def file_findings(path: str, data: bytes, not_text: bool) -> list[str]:
    """The findings in one file's bytes: private paths, and control bytes unless the file is marked -text
    (`not_text`), recorded output, code page 437 on purpose or binary."""
    findings = []
    for n, line in enumerate(data.split(b"\n"), 1):
        for pattern, what in PATH_PATTERNS:
            if pattern.search(line) and not allowed(path, line):
                findings.append(f"{path}:{n}: {what}")
    recorded = any(fnmatch.fnmatch(path, g) for g in RECORDED)
    if not_text or recorded or path in CODE_PAGE_437 or path.endswith(BINARY_SUFFIXES):
        return findings
    for n, b in control_bytes(data):
        findings.append(f"{path}:{n}: control byte 0x{b:02X}")
    return findings


def main() -> int:
    """Checks the tracked files (and new ones with `--untracked`) for private paths and control
    bytes; prints the findings and returns 1 when there are any."""
    root = git("rev-parse", "--show-toplevel").decode().strip()
    listing = ["ls-files", "-z"]
    if "--untracked" in sys.argv[1:]:
        # Also new files not yet staged (and not ignored), to check them before staging (AGENTS.md rule 2).
        listing += ["--cached", "--others", "--exclude-standard"]
    paths = [p for p in git(*listing, cwd=root).decode().split("\0") if p]
    skip_bytes = unchecked_text(root, paths) if paths else set()
    findings = []
    for path in paths:
        try:
            with open(f"{root}/{path}", "rb") as f:
                data = f.read()
        except FileNotFoundError:
            continue  # deleted in the working tree
        findings += file_findings(path, data, path in skip_bytes)
    for f in findings:
        print(f)
    print(f"{len(paths)} files checked, {len(findings)} findings")
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())

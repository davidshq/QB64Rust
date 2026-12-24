#!/usr/bin/env python3
"""The sandbox family, run in the test VM or in Windows Sandbox (spec testing/desktop-sandbox; OpenSpec changes
desktop-sandbox, design D3, and windows-vm, design D5).

    python tools/sandbox/run.py                    # build with qb64rust --coverage, run, judge, check coverage
    python tools/sandbox/run.py --record           # build with qb64pe.exe, run, write the recordings
    python tools/sandbox/run.py --glob 'screenmove_*'
    python tools/sandbox/run.py --where sandbox    # in Windows Sandbox instead of the test VM

The programs of tests/sandbox/ act on the desktop (_SCREENMOVE, _MOUSEMOVE, _SCREENCLICK, ...), so they run in a
throwaway machine, never on the host's desktop. By default that is the test VM (tools/winvm/README.md):
tools/winvm/run.ps1 restores its checkpoint, copies the run's folder in, runs inside.ps1 on its desktop, copies the
results out and turns it off. Nothing appears on the host's screen, and the host's display scale is never read or
changed; the VM's is 100%. The rest of this text is about Windows Sandbox, --where sandbox.

In Windows Sandbox the runner builds each program into target/sandbox/run/bin/, writes
target/sandbox/run/sandbox.wsb (that folder mapped to C:\\run; the clipboard, networking, the printer, audio and
video input not shared) and starts it; inside.ps1 runs the executables one at a time, each in its own
results/<name>/ with a time limit, and shuts the sandbox down. The runner waits for that, up to the run's limit,
then compares each program's out.txt and exit code with tests/sandbox/<name>.out.txt and <name>.exit.txt (0 when
there is none), and holds the coverage counts to the `sandbox` rows of tests/never_run.list: each must have run in
a program of the family.

It refuses to start (exit 2) when Windows Sandbox is not installed or a sandbox is already running, and a recording
run when the display scale cannot be set to 100% (the sandbox takes the host's, and qb64pe.exe's _SCREENCLICK misses
under another, D-056: a recording run, or --scale N, sets the host's scale for the run and puts it back after); a
refusal is no pass. Exit 1 when a program fails or the coverage check does; 0 when all pass. The sandbox's window takes the
screen for about a minute: run it alone, after any other test run.

In the test VM it refuses (exit 2) as run.ps1 does: Hyper-V not usable, no VM or no checkpoint, the VM running, a
console window of it open, its license run out; and for --scale, which has no host scale to set there.
"""

from __future__ import annotations

import argparse
import csv
import difflib
import fnmatch
import hashlib
import io
import os
import re
import shutil
import subprocess
import sys
import time
import zlib
from dataclasses import dataclass
from pathlib import Path
from xml.sax.saxutils import escape

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "legacy_tests"))
sys.path.insert(0, str(REPO / "tools" / "coverage"))
# pylint: disable=wrong-import-position,import-error
from builtin_runs import LIST, Builtins, read_list
from clone_lock import clear_temp, lock_clone, name_objects_lock
from compiler_copy import RELEASE, header, run_copy
from coverage import CoverageError

FAMILY = REPO / "tests" / "sandbox"
RUN = REPO / "target" / "sandbox" / "run"
INSIDE = Path(__file__).resolve().with_name("inside.ps1")
ANSWER = Path(__file__).resolve().with_name("answer.ps1")
EXE = RELEASE
QB_ROOT = REPO.parent / "QB64pe"
INCLUDE_ROOT = REPO / "tests" / "upstream" / "root"
# Windows Sandbox's program, and the Windows feature that installs it.
SANDBOX = Path(os.environ.get("SystemRoot", r"C:\Windows")) / "System32" / "WindowsSandbox.exe"
FEATURE = "Containers-DisposableClientVM"
# The host's processes of a sandbox (design.md, "Context", measured in task 1.2): the virtual machine's, which end
# when it shuts down, and the client's window, which stays open after that until it is closed. Any of them: a sandbox
# is open. (WindowsSandbox.exe, the launcher, ends within a second; ManagedWindowsVM.exe stays after any sandbox.)
VM_PROCESSES = ("WindowsSandboxServer.exe", "vmmemWindowsSandbox")
CLIENT = "WindowsSandboxRemoteSession.exe"
PROCESSES = VM_PROCESSES + (CLIENT,)
# The run's limit: the sandbox's start and shutdown, plus the programs' limits.
START_LIMIT = 120
COMPILE_TIMEOUT = 600
# Where the sandbox sees the run's folder (inside.ps1).
INSIDE_FOLDER = r"C:\run"
# The test VM's runner (tools/winvm/README.md), run with Windows PowerShell, which every Windows has. Its exits.
VM_RUN = REPO / "tools" / "winvm" / "run.ps1"
VM_DONE, VM_LIMIT, VM_REFUSED = 0, 1, 2
# The limit of run.ps1 -Check and -Stop, in seconds: neither starts the VM.
VM_CHECK_LIMIT = 60
# `here`: on the desktop of the machine the runner runs on, which only GitHub's runner may be (OpenSpec change
# merge-on-github, design D4): a machine thrown away after the job, with an interactive desktop and the PDF printer.
HERE = "here"
WHERE = ("vm", "sandbox", HERE)
# The run's folder there: inside.ps1 works from C:\run.
HERE_RUN = Path(INSIDE_FOLDER)
# What the test VM's run.ps1 copies in, and so here_run too.
RUN_ITEMS = ("bin", "list.txt", "timeout.txt", "inside.ps1", "answer.ps1", "answers")
# The printed pages kept for a person to look at: a recording's under qb64pe\<name>\, a differing run's under
# qb64rust\<name>\ (design D2 of sandbox-printer-dialogs). The results folder is emptied by the next run.
PRINTS = REPO / "target" / "sandbox" / "prints"
# What the VM's run may take beyond the limits of the programs that have their own (the print programs): printing
# each job again after the program (inside.ps1's Save-RunPrints).
PRINT_MARGIN = 30


def wsb(host_folder: Path) -> str:
    """The sandbox's configuration: host_folder mapped read-write to C:\\run, nothing else shared, inside.ps1 run at
    logon. The one host path in it is host_folder's."""
    command = (
        rf"powershell -NoProfile -ExecutionPolicy Bypass -File {INSIDE_FOLDER}\inside.ps1 -Shutdown"
    )
    return f"""<Configuration>
  <Networking>Disable</Networking>
  <ClipboardRedirection>Disable</ClipboardRedirection>
  <PrinterRedirection>Disable</PrinterRedirection>
  <AudioInput>Disable</AudioInput>
  <VideoInput>Disable</VideoInput>
  <MappedFolders>
    <MappedFolder>
      <HostFolder>{escape(str(host_folder))}</HostFolder>
      <SandboxFolder>{INSIDE_FOLDER}</SandboxFolder>
      <ReadOnly>false</ReadOnly>
    </MappedFolder>
  </MappedFolders>
  <LogonCommand>
    <Command>{escape(command)}</Command>
  </LogonCommand>
</Configuration>
"""


def running_processes(which: tuple[str, ...] = PROCESSES) -> list[str]:
    """The sandbox's processes of `which` running on the host."""
    out = subprocess.run(
        ["tasklist", "/fo", "csv", "/nh"],
        capture_output=True,
        text=True,
        errors="replace",
        check=False,
    ).stdout
    names = {row[0].lower() for row in csv.reader(io.StringIO(out)) if row}
    return [p for p in which if p.lower() in names]


def display_scale() -> int | None:
    """The primary monitor's display scale in percent, as it is now (the registry's AppliedDPI keeps the value of
    the logon), or None when it cannot be read. The sandbox's desktop takes the host's."""
    try:
        import ctypes  # pylint: disable=import-outside-toplevel
        from ctypes import wintypes  # pylint: disable=import-outside-toplevel

        user32, shcore = ctypes.windll.user32, ctypes.windll.shcore  # type: ignore[attr-defined]
        # Per-monitor aware for this thread, so the DPI read is the monitor's effective one, not 96.
        before = user32.SetThreadDpiAwarenessContext(ctypes.c_void_p(-4))
        try:
            monitor = user32.MonitorFromPoint(wintypes.POINT(0, 0), 1)  # MONITOR_DEFAULTTOPRIMARY
            x, y = ctypes.c_uint(), ctypes.c_uint()
            if (
                shcore.GetDpiForMonitor(
                    ctypes.c_void_p(monitor), 0, ctypes.byref(x), ctypes.byref(y)
                )
                != 0
            ):
                return None
        finally:
            user32.SetThreadDpiAwarenessContext(ctypes.c_void_p(before))
        return round(x.value * 100 / 96)
    except (AttributeError, OSError):
        return None


# Windows' display scales, in the order of its Settings page: the override below counts steps along it.
SCALES = (100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500)
# SystemParametersInfo's SPI_SETLOGICALDPIOVERRIDE (not documented; what Settings > Display > Scale calls): the
# primary monitor's scale as a number of steps along SCALES from the one Windows recommends for it, in effect at
# once, no logoff. The step in effect is read from nowhere (the registry's PerMonitorSettings said 0 while -1 was
# in effect, 2026-10-30): one call with step 0 shows the recommended scale, and the step for any other follows.
# README, "The display scale".
SPI_SETLOGICALDPIOVERRIDE = 0x009F


def scale_offset(recommended: int, target: int) -> int | None:
    """The override that gives `target` when `recommended` is the monitor's recommended scale; None off SCALES."""
    if recommended not in SCALES or target not in SCALES:
        return None
    return SCALES.index(target) - SCALES.index(recommended)


def set_override(step: int, read, sleep) -> int | None:
    """Sets the override to `step` and reads the scale back once it has changed (up to five seconds)."""
    import ctypes  # pylint: disable=import-outside-toplevel

    before = read()
    ctypes.windll.user32.SystemParametersInfoW(SPI_SETLOGICALDPIOVERRIDE, step, None, 1)  # type: ignore[attr-defined]
    for _ in range(10):
        sleep(0.5)
        now = read()
        if now != before:
            return now
    return read()


def set_display_scale(target: int, read=None, sleep=time.sleep) -> bool:
    """Sets the primary monitor's scale to `target` percent and reads it back; False when it cannot be set. Step 0
    first, which shows the recommended scale (and is the target's own step when that is it), then the target's."""
    read = read or display_scale
    if read() == target:
        return True
    recommended = set_override(0, read, sleep)
    if recommended == target:
        return True
    step = scale_offset(recommended, target) if recommended is not None else None
    if step is None:
        return False
    return set_override(step, read, sleep) == target


def refusal(
    installed: bool, running: list[str], scale: int | None = 100, recording: bool = False
) -> str | None:
    """Why the run cannot start, or None. The display scale is held to 100% for a recording only: qb64pe.exe's libqb
    has no D-056, so its _SCREENCLICK misses under another scale (main sets it first, so a refusal means it could not
    be set)."""
    if not installed:
        return (
            f"Windows Sandbox is not installed ({SANDBOX} not found): turn on the Windows feature {FEATURE} "
            "(Windows 10/11 Pro or Enterprise; tools/sandbox/README.md), then restart"
        )
    if running:
        return (
            f"a sandbox is running ({', '.join(running)}): one runs at a time; close it, or wait for its run "
            "to end. It is left open"
        )
    if recording and scale != 100:
        shown = "could not be read" if scale is None else f"is {scale}%"
        return (
            f"the display scale {shown} and could not be set to 100%: the sandbox takes the host's, and qb64pe.exe's "
            "_SCREENCLICK misses under any but 100% (DIVERGENCES-QB64PE.md D-056); set Settings > System > Display > "
            "Scale to 100% to record"
        )
    return None


def programs(glob: str | None, family: Path = FAMILY) -> list[Path]:
    """The family's programs, by name, those matching glob (on the name without .bas) only when given."""
    out = sorted(family.glob("*.bas"))
    if glob:
        out = [p for p in out if fnmatch.fnmatch(p.stem, glob)]
    return out


def qb64pe_rejects(src: Path) -> bool:
    """Whether QB64pe rejects the program: it has a `$STRINGS` or `$EXTENSIONS` line (DIVERGENCES-QB64PE.md D-094,
    D-085). Its recording is a reviewed output of QB64Rust's, which a recording run leaves as it is."""
    for line in src.read_text(encoding="utf-8", errors="replace").splitlines():
        word = line.strip().upper()
        if word.startswith(("$STRINGS", "$EXTENSIONS")):
            return True
    return False


def build_new(compiler: Path, src: Path, out: Path, log: Path) -> bool:
    """Builds src with qb64rust --coverage, the fixes off as every suite builds (spec testing/verification-suite)."""
    cmd = [
        str(compiler),
        "--coverage",
        "-q",
        "-m",
        "-x",
        "--include-root",
        str(INCLUDE_ROOT),
        "--fixes",
        "off",
        "--no-settings",
    ]
    return compile_to(cmd + [src.name, "-o", str(out)], src.parent, out, log)


def build_old(qb_root: Path, src: Path, out: Path, log: Path) -> bool:
    """Builds src with qb64pe.exe in the clone, whose lock the caller holds (it builds in internal/temp)."""
    clear_temp(qb_root)
    return compile_to(
        [str(qb_root / "qb64pe.exe"), "-q", "-m", "-x", src.name, "-o", str(out)],
        src.parent,
        out,
        log,
    )


def compile_to(cmd: list[str], cwd: Path, out: Path, log: Path) -> bool:
    """Runs a compile command and writes its output to `log`; True when it succeeded within the
    time limit and wrote `out`."""
    out.unlink(missing_ok=True)
    try:
        r = subprocess.run(
            cmd,
            cwd=cwd,
            capture_output=True,
            text=True,
            errors="replace",
            timeout=COMPILE_TIMEOUT,
            check=False,
        )
        log.write_text(r.stdout + r.stderr, encoding="utf-8")
        return r.returncode == 0 and out.is_file()
    except subprocess.TimeoutExpired:
        log.write_text(f"no build within {COMPILE_TIMEOUT} s\n", encoding="utf-8")
        return False


def own_limits(names: list[str], family: Path = FAMILY) -> dict[str, int]:
    """The programs that have their own limit, `<name>.limit.txt` in seconds (design D3 of sandbox-printer-dialogs:
    a print program takes 7 to 20 s in the VM)."""
    out = {}
    for n in names:
        path = family / f"{n}.limit.txt"
        if path.is_file():
            out[n] = int(path.read_text(encoding="ascii").strip())
    return out


def run_limit(names: list[str], timeout: int, limits: dict[str, int]) -> int:
    """The programs' part of a run's limit: each one's limit, and PRINT_MARGIN for each with its own."""
    return sum(limits.get(n, timeout) for n in names) + PRINT_MARGIN * sum(
        n in limits for n in names
    )


def prepare(
    run: Path,
    names: list[str],
    timeout: int,
    sandbox: bool = True,
    limits: dict[str, int] | None = None,
    family: Path = FAMILY,
) -> Path | None:
    """Writes the run's folder but for the executables: results/ emptied, list.txt (a name, and a tab and its limit
    when it has its own), timeout.txt, inside.ps1 and, for Windows Sandbox, the .wsb. Returns the .wsb, or None for
    the test VM."""
    limits = limits or {}
    results = run / "results"
    if results.exists():
        shutil.rmtree(results)
    results.mkdir(parents=True)
    (run / "list.txt").write_text(
        "".join(f"{n}\t{limits[n]}\n" if n in limits else f"{n}\n" for n in names), encoding="ascii"
    )
    (run / "timeout.txt").write_text(f"{timeout}\n", encoding="ascii")
    shutil.copy2(INSIDE, run / "inside.ps1")
    # The dialogs' answers (design D4 of sandbox-printer-dialogs): answer.ps1, and the steps of the programs run.
    shutil.copy2(ANSWER, run / "answer.ps1")
    answers = run / "answers"
    if answers.exists():
        shutil.rmtree(answers)
    answers.mkdir()
    for n in names:
        steps = family / f"{n}.answers.txt"
        if steps.is_file():
            shutil.copy2(steps, answers / steps.name)
    path = run / "sandbox.wsb"
    if not sandbox:
        path.unlink(missing_ok=True)
        return None
    path.write_text(wsb(run), encoding="utf-8")
    return path


def vm_command(*args: str) -> list[str]:
    """run.ps1 with `args`, under Windows PowerShell."""
    return [
        "powershell.exe",
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        str(VM_RUN),
        *args,
    ]


def vm_check(runner=subprocess.run) -> int:
    """run.ps1 -Check: the refusals that need no VM started, which print their own message. 0 or 2. A check that
    does not end within VM_CHECK_LIMIT (Hyper-V's cmdlets hung) is a refusal too, so that `just full` does not wait
    for it."""
    try:
        code = runner(vm_command("-Check"), check=False, timeout=VM_CHECK_LIMIT).returncode
    except subprocess.TimeoutExpired:
        print(
            f"winvm: refused: run.ps1 -Check did not end within {VM_CHECK_LIMIT} s; is Hyper-V working?",
            flush=True,
        )
        return VM_REFUSED
    return VM_DONE if code == VM_DONE else VM_REFUSED


def vm_run(run: Path, limit: int, runner=subprocess.run) -> int:
    """One run in the test VM, run.ps1 printing its own lines: VM_DONE, VM_LIMIT or VM_REFUSED. Any other exit
    (run.ps1 not started, or killed past a margin over its own limits) counts as VM_LIMIT. Killing run.ps1 skips its
    own turning off of the VM, so then run.ps1 -Stop turns it off."""
    try:
        code = runner(
            vm_command("-Folder", str(run), "-Limit", str(limit)),
            check=False,
            timeout=limit + 2 * START_LIMIT + 60,
        ).returncode
    except subprocess.TimeoutExpired:
        print("winvm: run.ps1 did not end; turning the VM off", flush=True)
        try:
            stopped = (
                runner(vm_command("-Stop"), check=False, timeout=VM_CHECK_LIMIT).returncode == 0
            )
        except subprocess.TimeoutExpired:
            stopped = False
        if not stopped:
            print("winvm: the VM could not be turned off; it may still be on", flush=True)
        return VM_LIMIT
    return code if code in (VM_DONE, VM_LIMIT, VM_REFUSED) else VM_LIMIT


def here_run(run: Path, limit: int, inside_run: Path = HERE_RUN, runner=subprocess.run) -> int:
    """One run on this machine's own desktop, as run.ps1 does one in the VM: the run's files copied to `inside_run`,
    inside.ps1 run there in this session (with Mesa's software OpenGL from QB64RUST_OPENGL_DIR, as in the VM), and
    its results copied back to run/results. VM_DONE when inside.ps1 wrote results/done, else VM_LIMIT. The printer
    is granted to the job's own account first, as run.ps1 does in the VM: that also makes the spooler's folder
    C:\\print, without which inside.ps1 gives no program the printer."""
    if inside_run.exists():
        shutil.rmtree(inside_run)
    inside_run.mkdir(parents=True)
    for item in RUN_ITEMS:
        src = run / item
        if src.is_dir():
            shutil.copytree(src, inside_run / item)
        else:
            shutil.copy2(src, inside_run / item)
    script = [
        "powershell.exe",
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        str(inside_run / "inside.ps1"),
    ]
    try:
        runner(
            [*script, "-Grant", os.environ.get("USERNAME", "")],
            cwd=inside_run,
            check=False,
            timeout=VM_CHECK_LIMIT,
        )
    except subprocess.TimeoutExpired:
        print(f"here: inside.ps1 -Grant did not end within {VM_CHECK_LIMIT} s", flush=True)
    opengl = os.environ.get("QB64RUST_OPENGL_DIR")
    cmd = [*script, *(("-OpenGL", opengl) if opengl else ())]
    try:
        runner(cmd, cwd=inside_run, check=False, timeout=limit)
    except subprocess.TimeoutExpired:
        print(f"here: inside.ps1 did not end within {limit} s", flush=True)
    if (inside_run / "results").is_dir():
        shutil.copytree(inside_run / "results", run / "results", dirs_exist_ok=True)
    return VM_DONE if (run / "results" / "done").is_file() else VM_LIMIT


def start_vm(
    names: list[str], timeout: int, limits: dict[str, int] | None = None, here: bool = False
) -> int:
    """One run of `names` in the test VM, or on this desktop when `here`, into RUN/results/ (emptied first):
    vm_run's or here_run's exit."""
    limits = limits or {}
    prepare(RUN, names, timeout, sandbox=False, limits=limits)
    # run.ps1 has its own limit for the VM's start; this one is the programs'.
    limit = run_limit(names, timeout, limits) + 60
    place = "the programs on this desktop" if here else "the test VM"
    print(f"starting {place}: {len(names)} program(s), up to {limit} s for them", flush=True)
    started = time.monotonic()
    code = here_run(RUN, limit) if here else vm_run(RUN, limit)
    if code == VM_DONE:
        print(f"the run ended after {time.monotonic() - started:.0f} s", flush=True)
    return code


def timed_out(results: Path, name: str) -> bool:
    """Whether the program ended at its limit: inside.ps1 writes `timeout` as its exit."""
    done = results / name / "exit"
    return (
        done.is_file() and done.read_text(encoding="ascii", errors="replace").strip() == "timeout"
    )


def end_sandbox(which: tuple[str, ...] = PROCESSES) -> None:
    """Ends the sandbox's processes of `which`: the run's own, since a run refuses to start beside a sandbox."""
    for p in which:
        subprocess.run(["taskkill", "/f", "/im", p], capture_output=True, check=False)


def wait(
    results: Path,
    limit: float,
    running=lambda: running_processes(VM_PROCESSES),
    clock=time.monotonic,
    sleep=time.sleep,
) -> bool:
    """Waits for results/done and for the virtual machine's processes to end; False past limit seconds."""
    end = clock() + limit
    while clock() < end:
        if (results / "done").is_file() and not running():
            return True
        sleep(1)
    return False


@dataclass
class Verdict:
    """The verdict on one program: whether it passed, why not, and the difference from its
    recording."""

    name: str
    ok: bool
    why: str
    diff: str = ""
    # Not judged: a print program where there is no printer (Windows Sandbox; design D1 of sandbox-printer-dialogs).
    skipped: bool = False


def read_text(path: Path) -> str:
    """A program's output or recording with LF line ends: git stores the recordings so (.gitattributes), and a
    program writes CRLF."""
    return path.read_bytes().decode("latin-1").replace("\r\n", "\n")


class PdfError(ValueError):
    """A printed file this reader cannot follow."""


PDF_REF = rb"(\d+)\s+\d+\s+R"
# Whitespace first: "Microsoft Print to PDF" gives each object's offset one byte early, at the line end before it.
PDF_OBJ = re.compile(rb"\s*(\d+)\s+\d+\s+obj\b")
PDF_SUBSECTION = re.compile(rb"\s*(\d+)\s+(\d+)[ \t]*\r?\n")
PDF_ENTRY = re.compile(rb"(\d{10}) (\d{5}) ([nf])(?:\r\n| \n| \r|\n)")


def pdf_xref(data: bytes) -> tuple[dict[int, int], int]:
    """The objects' offsets from the file's cross-reference table, and the catalog's number. The table, not a search
    for `obj`, so that bytes inside a JPEG stream are never taken for an object."""
    end = re.search(rb"startxref\s+(\d+)\s+%%EOF\s*$", data)
    if not end:
        raise PdfError("no startxref at the end")
    pos = int(end.group(1))
    if not data.startswith(b"xref", pos):
        raise PdfError(
            "no cross-reference table at startxref (a cross-reference stream is not read)"
        )
    i = pos + 4
    offsets: dict[int, int] = {}
    while m := PDF_SUBSECTION.match(data, i):
        first, count = int(m.group(1)), int(m.group(2))
        i = m.end()
        for k in range(count):
            e = PDF_ENTRY.match(data, i)
            if not e:
                raise PdfError(f"a cross-reference entry cannot be read at byte {i}")
            if e.group(3) == b"n":
                offsets[first + k] = int(e.group(1))
            i = e.end()
    root = re.search(rb"/Root\s+" + PDF_REF, data[i:])
    if not root:
        raise PdfError("no /Root in the trailer")
    return offsets, int(root.group(1))


def pdf_object(data: bytes, offsets: dict[int, int], num: int) -> tuple[bytes, bytes | None]:
    """Object `num`: its dictionary (or value), and its stream as stored, or None."""
    if num not in offsets:
        raise PdfError(f"object {num} is not in the cross-reference table")
    m = PDF_OBJ.match(data, offsets[num])
    if not m or int(m.group(1)) != num:
        raise PdfError(f"no object {num} at byte {offsets[num]}")
    start = m.end()
    end = data.find(b"endobj", start)
    s = data.find(b"stream", start)
    if s < 0 or 0 <= end < s:
        return data[start:end], None
    head = data[start:s]
    length = re.search(rb"/Length\s+(\d+)(\s+\d+\s+R)?", head)
    if not length:
        raise PdfError(f"object {num} has a stream with no /Length")
    n = int(length.group(1))
    if length.group(2):
        n = int(pdf_object(data, offsets, n)[0].strip())
    body = s + len(b"stream")
    body += 2 if data.startswith(b"\r\n", body) else 1
    return head, data[body : body + n]


def short_hash(data: bytes) -> str:
    """The first 16 hex digits of the SHA-256 of the bytes."""
    return hashlib.sha256(data).hexdigest()[:16]


def pdf_summary(data: bytes, job: int) -> list[str]:
    """One printed file's summary (design D2 of sandbox-printer-dialogs): its pages; for each page, the hash of its
    content stream decoded (which places the images), and each image it holds by name, size and the hash of its
    stream as stored (the driver writes JPEG, the same bytes for the same pixels)."""
    offsets, root = pdf_xref(data)

    def get(num: int) -> tuple[bytes, bytes | None]:
        return pdf_object(data, offsets, num)

    def ref(head: bytes, key: bytes) -> int:
        m = re.search(re.escape(key) + rb"\s+" + PDF_REF, head)
        if not m:
            raise PdfError(f"no {key.decode()} reference")
        return int(m.group(1))

    pages: list[int] = []

    def walk(num: int, depth: int = 0) -> None:
        head = get(num)[0]
        if depth > 32:
            raise PdfError("the page tree is too deep")
        if re.search(rb"/Type\s*/Pages\b", head):
            kids = re.search(rb"/Kids\s*\[(.*?)\]", head, re.DOTALL)
            for kid in re.findall(PDF_REF, kids.group(1) if kids else b""):
                walk(int(kid), depth + 1)
        else:
            pages.append(num)

    walk(ref(get(root)[0], b"/Pages"))
    lines = [f"job {job} pages {len(pages)}"]
    for p, num in enumerate(pages, 1):
        head = get(num)[0]
        contents = re.search(rb"/Contents\s*(\[(.*?)\]|" + PDF_REF + rb")", head, re.DOTALL)
        content = b""
        for c in re.findall(PDF_REF, contents.group(1)) if contents else []:
            chead, stream = get(int(c))
            stream = stream or b""
            content += zlib.decompress(stream) if b"/FlateDecode" in chead else stream
        lines.append(f"job {job} page {p} content {short_hash(content)}")
        resources = head
        if re.search(rb"/Resources\s+" + PDF_REF, head):
            resources = get(ref(head, b"/Resources"))[0]
        xobjects = re.search(rb"/XObject\s*(?:" + PDF_REF + rb"|<<(.*?)>>)", resources, re.DOTALL)
        if not xobjects:
            continue
        table = get(int(xobjects.group(1)))[0] if xobjects.group(1) else xobjects.group(2)
        for image, inum in re.findall(rb"/([^\s/<>\[\]()]+)\s+" + PDF_REF, table):
            ihead, stream = get(int(inum))
            if not re.search(rb"/Subtype\s*/Image\b", ihead):
                continue
            w = re.search(rb"/Width\s+(\d+)", ihead)
            h = re.search(rb"/Height\s+(\d+)", ihead)
            size = f"{w.group(1).decode() if w else '?'}x{h.group(1).decode() if h else '?'}"
            lines.append(
                f"job {job} page {p} image {image.decode('latin-1')} {size} {short_hash(stream or b'')}"
            )
    return lines


def printed(folder: Path) -> list[Path]:
    """A program's printed files, print-1.pdf, print-2.pdf, … in the order of its jobs (inside.ps1)."""
    files = [p for p in folder.glob("print-*.pdf") if p.stem[len("print-") :].isdigit()]
    return sorted(files, key=lambda p: int(p.stem[len("print-") :]))


def print_summary(files: list[Path]) -> str:
    """The summary of a program's printed files; a file that cannot be read says so in its line, which then differs
    from any recording."""
    lines = []
    for k, path in enumerate(files, 1):
        try:
            lines += pdf_summary(path.read_bytes(), k)
        except (PdfError, zlib.error, ValueError) as e:
            lines.append(f"job {k} unreadable: {e}")
    return "".join(f"{line}\n" for line in lines)


def keep_prints(files: list[Path], to: Path) -> None:
    """Copies the printed files to `to`, emptied first, for a person to look at."""
    if to.exists():
        shutil.rmtree(to)
    to.mkdir(parents=True)
    for f in files:
        shutil.copy2(f, to / f.name)


def judge_prints(
    name: str, results: Path, family: Path = FAMILY, where: str = "vm", kept: Path = PRINTS
) -> tuple[str | None, str, bool]:
    """The printed pages of one program against `<name>.print.txt`: why it fails (None when it does not), a diff,
    and whether it is skipped: a print program where inside.ps1 found no printer, in Windows Sandbox. In the test VM
    the same fails, since there the printer is expected (design D1 of sandbox-printer-dialogs)."""
    recording = family / f"{name}.print.txt"
    folder = results / name
    none = results / "noprinter"
    if none.is_file():
        if not recording.is_file():
            return None, "", False
        reason = none.read_text(encoding="ascii", errors="replace").strip()
        if where == "sandbox":
            return f"skipped: it needs the test VM's printer ({reason})", "", True
        return f"no printer: {reason}", "", False
    fail = folder / "print.fail"
    if fail.is_file():
        lines = fail.read_text(encoding="ascii", errors="replace").split("\n")
        return "printing failed: " + "; ".join(x.strip() for x in lines if x.strip()), "", False
    files = printed(folder)
    if not files:
        if recording.is_file():
            return f"printed nothing, but {recording.name} records a page", "", False
        return None, "", False
    if not recording.is_file():
        shown = ", ".join(f.name for f in files)
        return (
            f"printed {shown}, but there is no {recording.name}: record it with --record",
            "",
            False,
        )
    got, want = print_summary(files), read_text(recording)
    if got == want:
        return None, "", False
    keep_prints(files, kept / "qb64rust" / name)
    diff = "".join(
        difflib.unified_diff(
            want.splitlines(keepends=True),
            got.splitlines(keepends=True),
            recording.name,
            f"{name}/print-*.pdf",
        )
    )
    shown = kept.relative_to(REPO).as_posix() if kept.is_relative_to(REPO) else str(kept)
    return f"printed pages differ (the PDFs are kept in {shown}/qb64rust/{name}/)", diff, False


def judge(
    name: str, results: Path, family: Path = FAMILY, where: str = "vm", kept: Path = PRINTS
) -> Verdict:
    """One program's result against its recording."""
    why, diff, skipped = judge_prints(name, results, family, where, kept)
    if skipped:
        return Verdict(name, True, why or "skipped", skipped=True)
    verdict = judge_output(name, results, family)
    unanswered = answers_failed(results / name)
    if why is None and unanswered is None:
        return verdict
    problems = ([] if verdict.ok else [verdict.why]) + [w for w in (unanswered, why) if w]
    return Verdict(name, False, "; ".join(problems), verdict.diff + diff)


def answers_failed(folder: Path) -> str | None:
    """The step answer.ps1 could not do, from answers.fail, or None (design D4 of sandbox-printer-dialogs)."""
    fail = folder / "answers.fail"
    if not fail.is_file():
        return None
    return "dialog not answered: " + fail.read_text(encoding="ascii", errors="replace").strip()


def judge_output(name: str, results: Path, family: Path = FAMILY) -> Verdict:
    """One program's output and exit code against its recording."""
    expected = family / f"{name}.out.txt"
    if not expected.is_file():
        return Verdict(name, False, f"no recording ({expected.name}): record it with --record")
    done = results / name / "exit"
    if not done.is_file():
        return Verdict(name, False, "no result: the sandbox did not run it")
    code = done.read_text(encoding="ascii", errors="replace").strip()
    if code == "timeout":
        return Verdict(name, False, "timed out: ended at the per-program limit")
    exit_file = family / f"{name}.exit.txt"
    want = exit_file.read_text(encoding="ascii").strip() if exit_file.is_file() else "0"
    out = results / name / "out.txt"
    if not out.is_file():
        return Verdict(name, False, f"no out.txt (exit {code})")
    got, rec = read_text(out), read_text(expected)
    problems = []
    if code != want:
        problems.append(f"exit {code}, recorded {want}")
    diff = ""
    if got != rec:
        problems.append("output differs")
        diff = "".join(
            difflib.unified_diff(
                rec.splitlines(keepends=True),
                got.splitlines(keepends=True),
                f"{expected.name}",
                f"{name}/out.txt",
            )
        )
    if problems:
        return Verdict(name, False, "; ".join(problems), diff)
    return Verdict(name, True, "pass")


def record(name: str, results: Path, family: Path = FAMILY, kept: Path = PRINTS) -> Verdict:
    """Writes one program's recording from qb64pe's run: out.txt, its exit code when it is not 0, and the summary of
    its printed pages when it printed (whose PDFs are kept under `kept`/qb64pe/<name>/). Where there was no
    printer, a recorded summary is left as it is."""
    done = results / name / "exit"
    if not done.is_file():
        return Verdict(name, False, "no result: the sandbox did not run it; nothing recorded")
    code = done.read_text(encoding="ascii", errors="replace").strip()
    out = results / name / "out.txt"
    if code == "timeout" or not out.is_file():
        why = "timed out" if code == "timeout" else f"no out.txt (exit {code})"
        return Verdict(name, False, f"{why}; nothing recorded")
    fail = results / name / "print.fail"
    if fail.is_file():
        lines = fail.read_text(encoding="ascii", errors="replace").split("\n")
        return Verdict(
            name, False, "printing failed: " + "; ".join(x.strip() for x in lines if x.strip())
        )
    if unanswered := answers_failed(results / name):
        return Verdict(name, False, f"{unanswered}; nothing recorded")
    (family / f"{name}.out.txt").write_bytes(read_text(out).encode("latin-1"))
    notes = []
    print_file = family / f"{name}.print.txt"
    if (results / "noprinter").is_file():
        if print_file.is_file():
            notes.append(f"no printer here, {print_file.name} left as it was")
    elif files := printed(results / name):
        # Bytes, not write_text, which would write CRLF on Windows; git keeps LF.
        print_file.write_bytes(print_summary(files).encode("ascii"))
        keep_prints(files, kept / "qb64pe" / name)
        notes.append(f"{len(files)} printed file(s)")
    else:
        print_file.unlink(missing_ok=True)
    exit_file = family / f"{name}.exit.txt"
    if code != "0":
        exit_file.write_text(f"{code}\n", encoding="ascii")
        notes.insert(0, f"exit {code}")
    else:
        exit_file.unlink(missing_ok=True)
    return Verdict(name, True, ", ".join(["recorded"] + notes))


def left_out(skipped: list[str], list_path: Path = LIST) -> list[str]:
    """The built-ins listed as `sandbox` whose note names a program that was skipped (design D1 of
    sandbox-printer-dialogs: the print programs in Windows Sandbox). A row's note names its programs."""
    out = []
    for line in list_path.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        name, _, rest = line.partition("\t")
        reason, _, note = rest.partition(" ")
        words = set(re.findall(r"[A-Za-z0-9_]+", note))
        if reason == "sandbox" and words & set(skipped):
            out.append(name)
    return out


def coverage_check(
    counts: list[Path], list_path: Path = LIST, exempt: frozenset[str] = frozenset()
) -> list[str]:
    """What fails the coverage check (design D6): a built-in listed as `sandbox` that ran in no program, or a list
    that cannot be read. A built-in in `exempt` (left out with its skipped programs) is not asked for."""
    b = Builtins()
    problems = []
    for c in counts:
        try:
            b.add(c)
        except (CoverageError, OSError, ValueError) as e:
            # A counts file cut short (a program ended at its limit): named, and the check fails.
            problems.append(f"{c.parent.name}: counts not read: {e}")
    listed, bad = read_list(list_path)
    problems += bad
    for name, reason in sorted(listed.items()):
        if reason == "sandbox" and not b.ran.get(name) and name not in exempt:
            problems.append(
                f"`{name}` is listed for the sandbox but did not run in the sandbox family"
            )
    return problems


def coverage(
    recording: bool,
    glob: str | None,
    results: Path,
    list_path: Path = LIST,
    skipped: list[str] | None = None,
) -> tuple[list[str], str]:
    """The coverage check of a run, or why it is skipped, and its summary line, which names the built-ins left out
    with the skipped programs."""
    if recording:
        return (
            [],
            "coverage: not checked (a recording run is built by qb64pe.exe and has no counts)",
        )
    if glob:
        return [], "coverage: not checked (--glob runs a part of the family)"
    out = left_out(skipped or [], list_path)
    problems = coverage_check(sorted(results.glob("*/counts")), list_path, frozenset(out))
    summary = f"coverage: {'FAIL' if problems else 'PASS'} ({len(problems)} problem(s))"
    if out:
        summary += f"; left out with the skipped programs: {', '.join(out)}"
    return problems, summary


def main(argv: list[str] | None = None) -> int:
    """Runs the sandbox family, setting the display scale for the run when asked and putting it back
    after."""
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument(
        "--record", action="store_true", help="build with qb64pe.exe and write the recordings"
    )
    ap.add_argument("--glob", help="only the programs whose name (without .bas) matches")
    ap.add_argument(
        "--timeout", type=int, default=20, help="the limit of one program, in seconds (default 20)"
    )
    ap.add_argument(
        "--scale",
        type=int,
        choices=SCALES,
        help="the host's display scale to set for the run (put back after it); a recording run sets 100",
    )
    ap.add_argument(
        "--where",
        choices=WHERE,
        default="vm",
        help="the test VM (default; tools/winvm/README.md), Windows Sandbox, or here: this machine's own desktop, "
        "which only GitHub's runner may be",
    )
    ap.add_argument(
        "--qb64", type=Path, default=EXE, help="the new compiler (default: %(default)s)"
    )
    ap.add_argument(
        "--qb-root", type=Path, default=QB_ROOT, help="the reference clone (default: %(default)s)"
    )
    a = ap.parse_args(argv)

    if a.where == HERE:
        # Never on the user's desktop: the programs move the mouse, use the clipboard and print.
        if not os.environ.get("GITHUB_ACTIONS"):
            print(
                "sandbox: refused: --where here runs the programs on this machine's own desktop, which only "
                "GitHub's runner may do (GITHUB_ACTIONS is not set)",
                file=sys.stderr,
            )
            return 2
        if a.scale is not None:
            print("sandbox: refused: --scale is for --where sandbox", file=sys.stderr)
            return 2
        return run_family(a)

    if a.where == "vm":
        # The VM's display is its own, at 100%: the host's scale is neither read nor changed (design D5).
        if a.scale is not None:
            print(
                "sandbox: refused: --scale sets the host's display scale, which a run in the test VM does not "
                "use (the VM's is 100%); use --where sandbox to run at another scale",
                file=sys.stderr,
            )
            return 2
        return run_family(a)

    # The scale the run asks for (a recording: 100%), set for the run and put back after it (README, "The display
    # scale"); the scale found stands when none is asked for.
    wanted = 100 if a.record else a.scale
    before = display_scale()
    if wanted is not None and before != wanted:
        if set_display_scale(wanted):
            print(f"display scale: {before}% set to {wanted}% for the run", flush=True)
        elif not a.record:
            # A recording refuses below; a judging run goes on at the scale found, and says so.
            print(
                f"display scale: {wanted}% could not be set; the run is at the scale found",
                flush=True,
            )
    try:
        return run_family(a)
    finally:
        if (
            wanted is not None
            and before is not None
            and before != wanted
            and display_scale() != before
        ):
            print(
                f"display scale: {'put back to' if set_display_scale(before) else 'NOT put back to'} {before}%"
            )


def run_family(a: argparse.Namespace) -> int:
    """Builds the programs, runs them in the test VM or Windows Sandbox, judges them (or writes the
    recordings) and checks the coverage. Returns 2 when the run is refused, 1 when a program or the
    coverage check fails."""
    # Here runs as the VM does, on this machine's desktop in place of the VM's (here_run).
    here = a.where == HERE
    in_vm = a.where == "vm" or here
    if here:
        print("where: this machine's own desktop (GitHub's runner)", flush=True)
    elif in_vm:
        # run.ps1 prints the refusal itself.
        if vm_check() != VM_DONE:
            return 2
        print("where: the test VM (its display scale is 100%; the host's is not read)", flush=True)
    else:
        scale = display_scale()
        why = refusal(SANDBOX.is_file(), running_processes(), scale, a.record)
        if why:
            print(f"sandbox: refused: {why}", file=sys.stderr)
            return 2
        # Measured at 100% and 125% (README): a failure at another scale may be the scale's.
        print(
            f"where: Windows Sandbox; display scale: {'not read' if scale is None else f'{scale}%'}",
            flush=True,
        )
    progs = programs(a.glob)
    if a.record:
        for src in [p for p in progs if qb64pe_rejects(p)]:
            print(
                f"{src.stem}: skipped: QB64pe rejects it; its recording is reviewed by hand",
                flush=True,
            )
            progs.remove(src)
    if not progs:
        print(f"sandbox: no program of {FAMILY.relative_to(REPO)} matches", file=sys.stderr)
        return 2

    bin_dir = RUN / "bin"
    # The results too: a run whose builds all fail starts no sandbox, and its coverage check reads no earlier run's.
    for d in (bin_dir, RUN / "results"):
        if d.exists():
            shutil.rmtree(d)
    bin_dir.mkdir(parents=True)
    logs = RUN / "logs"
    logs.mkdir(exist_ok=True)
    verdicts: dict[str, Verdict] = {}
    if a.record:
        print(f"[compiler] {a.qb_root.name}/qb64pe.exe (recording)", flush=True)
        lock = lock_clone(wait=True)
        try:
            for src in progs:
                if not build_old(
                    a.qb_root.resolve(), src, bin_dir / f"{src.stem}.exe", logs / f"{src.stem}.txt"
                ):
                    verdicts[src.stem] = Verdict(
                        src.stem, False, f"build failed (target/sandbox/run/logs/{src.stem}.txt)"
                    )
        finally:
            lock.close()
    else:
        compiler, digest = run_copy(a.qb64.resolve())
        try:
            shown = a.qb64.resolve().relative_to(REPO).as_posix()
        except ValueError:
            shown = a.qb64.name
        print(header(shown, digest, time.time()), flush=True)
        name_objects_lock()
        for src in progs:
            if not build_new(compiler, src, bin_dir / f"{src.stem}.exe", logs / f"{src.stem}.txt"):
                verdicts[src.stem] = Verdict(
                    src.stem, False, f"build failed (target/sandbox/run/logs/{src.stem}.txt)"
                )

    names = [p.stem for p in progs if p.stem not in verdicts]
    limits = own_limits(names)
    results = RUN / "results"
    retried: list[str] = []
    if names and in_vm:
        code = start_vm(names, a.timeout, limits, here)
        if code == VM_REFUSED:
            return 2
        if code == VM_LIMIT:
            have = [n for n in names if (results / n / "exit").is_file()]
            where = "on this desktop" if here else "in the test VM"
            print(f"sandbox: the run {where} did not finish", flush=True)
            print(f"  with results: {', '.join(have) or 'none'}")
            print(f"  without: {', '.join(n for n in names if n not in have) or 'none'}")
            return 1
        # A program that ended at its limit runs once more, in a fresh start of the VM: a loaded host slows the VM
        # enough that a program may miss its limit (tests/sandbox/README.md). A wrong output is not run again.
        retried = [n for n in names if timed_out(results, n)]
        if retried:
            print(f"timed out, run once more: {', '.join(retried)}", flush=True)
            first = RUN / "results.first"
            if first.exists():
                shutil.rmtree(first)
            results.rename(first)
            code = start_vm(retried, a.timeout, limits, here)
            if code == VM_REFUSED:
                return 2
            if code == VM_LIMIT:
                where = "on this desktop" if here else "in the test VM"
                print(f"sandbox: the second run {where} did not finish", flush=True)
            # The other programs' results, and the first run's done, come back beside the second run's.
            for d in first.iterdir():
                if d.name not in retried and not (results / d.name).exists():
                    shutil.move(str(d), str(results / d.name))
            shutil.rmtree(first)
    elif names:
        wsb_path = prepare(RUN, names, a.timeout, limits=limits)
        limit = START_LIMIT + run_limit(names, a.timeout, limits)
        print(f"starting the sandbox: {len(names)} program(s), up to {limit} s", flush=True)
        started = time.monotonic()
        os.startfile(wsb_path)  # type: ignore[attr-defined]  # pylint: disable=no-member  # Windows only
        if not wait(results, limit):
            end_sandbox()
            have = [n for n in names if (results / n / "exit").is_file()]
            print(f"sandbox: did not shut down within {limit} s; closed", flush=True)
            print(f"  with results: {', '.join(have) or 'none'}")
            print(f"  without: {', '.join(n for n in names if n not in have) or 'none'}")
            return 1
        # The client's window stays open on the host after the shutdown.
        end_sandbox((CLIENT,))
        print(f"the sandbox ended after {time.monotonic() - started:.0f} s", flush=True)

    for n in names:
        verdicts[n] = record(n, results) if a.record else judge(n, results, where=a.where)
    failed = 0
    skipped = []
    for p in progs:
        v = verdicts[p.stem]
        again = " (on its second run: the first timed out)" if v.name in retried else ""
        if v.skipped:
            skipped.append(v.name)
        print(f"{'SKIP' if v.skipped else 'PASS' if v.ok else 'FAIL'}  {v.name}: {v.why}{again}")
        if v.diff:
            # A program's output may hold bytes the console's code page cannot print (garbage from a bug): they are
            # shown escaped rather than ending the run before its verdicts.
            diff = v.diff.encode(sys.stdout.encoding or "utf-8", "backslashreplace").decode(
                sys.stdout.encoding or "utf-8"
            )
            print(diff, end="" if diff.endswith("\n") else "\n")
        failed += not v.ok

    problems, summary = coverage(a.record, a.glob, results, skipped=skipped)
    for pr in problems:
        print(f"[coverage] {pr}")
    print(summary)
    print(
        f"sandbox: {len(progs) - failed - len(skipped)} pass, {failed} fail"
        + (f", {len(skipped)} skipped" if skipped else "")
    )
    return 1 if failed or problems else 0


if __name__ == "__main__":
    sys.exit(main())

# Drives QB64pe's IDE on the test VM's desktop (tools\self_build\README.md, "The IDE check"). ide.py puts it in the
# run's folder as inside.ps1, which tools\winvm\run.ps1 starts in the VM, first with -Grant, then with -OpenGL.
#
#   C:\run\bin\tree.tar.zst   the QB64pe tree, without qb64pe.exe
#   C:\run\bin\ide.exe        the QB64pe to drive
#   C:\run\bin\typed.txt      the program to type, one line per line
#   C:\run\bin\shots\*.png    the recorded pictures; no such folder: a recording, which writes them
#
# Every step sends keys or a click and then waits until the window's client area is, pixel for pixel, the step's
# recorded picture. So nothing waits longer than the IDE takes, and a blinking cursor matches in one of its two
# phases. C:\run\results\ide\ gets log.txt (one line per step: "ok <step>" or "FAIL <step>: <why>"), failed.png (or
# every step's picture, when recording), and the files the host compares. The first failure ends it.

param([string]$OpenGL, [string]$Grant)
$run = 'C:\run'
$results = "$run\results"
# run.ps1's first call, for the printer of the desktop family: there is nothing to grant here.
if ($Grant) { exit 0 }

Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing @'
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Threading;
public static class Ide {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref POINT p);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int how);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
  [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, uint f, UIntPtr e);
  [DllImport("user32.dll")] static extern uint MapVirtualKey(uint code, uint type);
  [DllImport("user32.dll")] public static extern short VkKeyScan(char c);
  [DllImport("kernel32.dll")] public static extern IntPtr GetConsoleWindow();

  public static IntPtr Find(string title) { return FindWindow(null, title); }

  // The keys from Page Up to Delete are the extended ones: without the flag they are the number pad's.
  public static void Key(int vk, bool down) {
    uint flags = (vk >= 0x21 && vk <= 0x2E ? 1u : 0u) | (down ? 0u : 2u);
    keybd_event((byte)vk, (byte)MapVirtualKey((uint)vk, 0), flags, UIntPtr.Zero);
    Thread.Sleep(30);
  }

  // A click at a point of the window's client area; a negative y is on its title bar.
  public static void Click(IntPtr h, int x, int y) {
    var p = new POINT { X = x, Y = y };
    ClientToScreen(h, ref p);
    SetCursorPos(p.X, p.Y); Thread.Sleep(150);
    mouse_event(2, 0, 0, 0, UIntPtr.Zero); Thread.Sleep(80);
    mouse_event(4, 0, 0, 0, UIntPtr.Zero); Thread.Sleep(150);
  }

  // The window's client area as it is on the screen, or null when it has none.
  public static Bitmap Grab(IntPtr h) {
    RECT r; var p = new POINT();
    if (!GetClientRect(h, out r) || r.R <= 0 || r.B <= 0) return null;
    ClientToScreen(h, ref p);
    var b = new Bitmap(r.R, r.B, PixelFormat.Format24bppRgb);
    using (var g = Graphics.FromImage(b)) g.CopyFromScreen(p.X, p.Y, 0, 0, b.Size);
    return b;
  }

  static byte[] Bytes(Bitmap b) {
    var d = b.LockBits(new Rectangle(0, 0, b.Width, b.Height), ImageLockMode.ReadOnly, PixelFormat.Format24bppRgb);
    var row = b.Width * 3;
    var all = new byte[row * b.Height];
    for (int y = 0; y < b.Height; y++) Marshal.Copy(d.Scan0 + y * d.Stride, all, y * row, row);
    b.UnlockBits(d);
    return all;
  }

  // "" when the pictures are the same, else how they differ.
  public static string Difference(Bitmap a, Bitmap b) {
    if (a == null) return "the window has no picture";
    if (a.Width != b.Width || a.Height != b.Height)
      return a.Width + "x" + a.Height + " pixels, recorded " + b.Width + "x" + b.Height;
    byte[] x = Bytes(a), y = Bytes(b);
    int row = a.Width * 3, n = 0, left = a.Width, top = a.Height, right = 0, bottom = 0;
    for (int i = 0; i < x.Length; i += 3) {
      if (x[i] == y[i] && x[i + 1] == y[i + 1] && x[i + 2] == y[i + 2]) continue;
      int px = i % row / 3, py = i / row; n++;
      left = Math.Min(left, px); right = Math.Max(right, px); top = Math.Min(top, py); bottom = Math.Max(bottom, py);
    }
    return n == 0 ? "" : n + " pixels differ, from " + left + "," + top + " to " + right + "," + bottom;
  }
}
'@

$SHIFT = 0x10; $CTRL = 0x11; $ALT = 0x12
$BACK = 0x08; $ENTER = 0x0D; $ESC = 0x1B; $SPACE = 0x20; $END = 0x23; $HOMEKEY = 0x24; $DELETE = 0x2E
$F3 = 0x72; $F5 = 0x74
# Seconds a picture, a window or a file may take to come, and the build of the program that F5 starts.
$SOON = 20
$BUILD = 150
# Seconds the window is left alone before a recorded picture is taken.
$SETTLE = 2.5

$out = "$results\ide"
$tree = "$run\tree"
$shots = "$run\bin\shots"
$recording = -not (Test-Path -LiteralPath $shots)
$clock = [Diagnostics.Stopwatch]::StartNew()
New-Item -ItemType Directory -Force $out, $tree | Out-Null

function Write-Log([string]$line) { Add-Content "$out\log.txt" $line -Encoding ascii }
function Write-Passed([string]$step) { Write-Log ('ok {0} ({1:N0} s)' -f $step, $clock.Elapsed.TotalSeconds) }

function Send-Key([int]$key, [int]$with = 0) {
    if ($with) { [Ide]::Key($with, $true) }
    [Ide]::Key($key, $true); [Ide]::Key($key, $false)
    if ($with) { [Ide]::Key($with, $false) }
}
function Send-Text([string]$text) {
    foreach ($c in $text.ToCharArray()) {
        $k = [Ide]::VkKeyScan($c)
        Send-Key ($k -band 0xFF) $(if ($k -band 0x100) { $SHIFT } else { 0 })
    }
}

# Until the block gives something, or a failure of the step.
function Wait-For([string]$step, [int]$seconds, [scriptblock]$what) {
    $end = $clock.Elapsed.TotalSeconds + $seconds
    while ($true) {
        $got = & $what
        if ($got) { return $got }
        if ($clock.Elapsed.TotalSeconds -gt $end) { throw "${step}: not within $seconds s" }
        Start-Sleep -Milliseconds 100
    }
}
function Wait-Window([string]$step, [string]$title) {
    Wait-For $step $SOON { $w = [Ide]::Find($title); if ($w -ne [IntPtr]::Zero) { $w } }
}

# The step's picture: recorded, or waited for.
function Confirm-Picture([string]$step, [IntPtr]$window) {
    if ($recording) {
        Start-Sleep -Seconds $SETTLE
        $now = [Ide]::Grab($window)
        $now.Save("$out\$step.png")
        # Keys that did not arrive would record the step before again.
        if ($script:last -and -not [Ide]::Difference($now, $script:last)) { throw "${step}: nothing changed" }
        $script:last = $now
        Write-Passed $step
        return
    }
    $want = [Drawing.Bitmap]::FromFile("$shots\$step.png")
    $end = $clock.Elapsed.TotalSeconds + $SOON
    while ($true) {
        $now = [Ide]::Grab($window)
        $why = [Ide]::Difference($now, $want)
        if (-not $why) { break }
        if ($clock.Elapsed.TotalSeconds -gt $end) {
            throw "${step}: $why"
        }
        if ($now) { $now.Dispose() }
        Start-Sleep -Milliseconds 50
    }
    Write-Passed $step
}

$ide = $null
$window = $null
$program = $null
# The last picture recorded.
$last = $null
try {
    [Ide]::ShowWindow([Ide]::GetConsoleWindow(), 6) | Out-Null
    & tar.exe -xf "$run\bin\tree.tar.zst" -C $tree
    if ($LASTEXITCODE) { throw "unpack: tar's exit code $LASTEXITCODE" }
    Copy-Item "$run\bin\ide.exe" "$tree\qb64pe.exe"
    # Mesa's OpenGL beside the IDE, and so beside the program it builds there.
    if ($OpenGL) { Copy-Item "$OpenGL\*.dll" $tree; $env:GALLIUM_DRIVER = 'llvmpipe' }
    Write-Passed 'unpack'

    $ide = Start-Process "$tree\qb64pe.exe" -WorkingDirectory $tree -PassThru
    # Windows PowerShell gives no ExitCode later unless the handle was taken while the process ran.
    $null = $ide.Handle
    $window = Wait-Window 'start' 'QB64 Phoenix Edition (x64)'
    Confirm-Picture 'welcome' $window
    # Only now: the IDE moves its window while it starts, and a click would miss it.
    [Ide]::Click($window, 200, -15)
    $null = Wait-For 'front' $SOON { [Ide]::GetForegroundWindow() -eq $window }
    Send-Key $ESC
    Confirm-Picture 'antivirus' $window
    Send-Key $ENTER
    Confirm-Picture 'empty' $window

    # Typing: the layout, the colors and the check of each line.
    foreach ($line in Get-Content "$run\bin\typed.txt") { Send-Text $line; Send-Key $ENTER }
    Confirm-Picture 'typed' $window
    Send-Text 'x = (1 +'; Send-Key $ENTER
    Confirm-Picture 'error' $window
    Send-Key 0x5A $CTRL
    Confirm-Picture 'undone' $window
    Send-Key $HOMEKEY; Send-Key $END $SHIFT; Send-Key $DELETE
    Confirm-Picture 'deleted' $window

    # The clipboard, both ways.
    Send-Key 0x41 $CTRL; Send-Key 0x43 $CTRL
    $copied = Wait-For 'copy' $SOON { Get-Clipboard -Raw }
    Set-Content "$out\copied.txt" $copied -Encoding ascii -NoNewline
    Write-Passed 'copy'
    Send-Key $END $CTRL; Send-Key 0x56 $CTRL
    Confirm-Picture 'pasted' $window
    Send-Key 0x5A $CTRL
    Confirm-Picture 'unpasted' $window

    # The window's size, 3 to maximize and 9 to restore.
    [Ide]::ShowWindow($window, 3) | Out-Null
    Confirm-Picture 'maximized' $window
    [Ide]::ShowWindow($window, 9) | Out-Null
    Confirm-Picture 'restored' $window

    # The menu by mouse, and Find.
    [Ide]::Click($window, 32, 8)
    Confirm-Picture 'file-menu' $window
    Send-Key $ESC; Send-Key $ESC
    Send-Key $F3 $CTRL
    Confirm-Picture 'find' $window
    Send-Text 'line'; Send-Key $ENTER
    Confirm-Picture 'found' $window

    # Windows' own dialog: its picture is Windows' and is not compared. It takes the keys only once it is drawn.
    Send-Key 0x53 $CTRL
    $dialog = Wait-Window 'save-dialog' 'Save Source File'
    $null = Wait-For 'save-dialog' $SOON { [Ide]::GetForegroundWindow() -eq $dialog }
    Start-Sleep -Seconds 3
    Send-Text 'idetest.bas'; Send-Key $ENTER
    $null = Wait-For 'save' $SOON { Test-Path "$tree\idetest.bas" }
    Confirm-Picture 'saved' $window
    Copy-Item "$tree\idetest.bas" "$out\saved.bas"

    # F5: the IDE translates, builds and starts the program.
    Send-Key $F5
    Confirm-Picture 'run-dialog' $window
    Send-Key $ENTER
    try {
        $program = Wait-For 'build' $BUILD { Get-Process -Name idetest -ErrorAction SilentlyContinue | Select-Object -First 1 }
    } finally {
        Copy-Item "$tree\internal\temp\compilelog.txt" $out -ErrorAction SilentlyContinue
    }
    $null = $program.Handle
    Write-Passed 'build'
    $programWindow = Wait-Window 'program' 'Untitled'
    Confirm-Picture 'program' $programWindow
    Send-Key $SPACE
    if (-not $program.WaitForExit($SOON * 1000)) { throw 'program-end: still running after a key' }
    Copy-Item "$tree\result.txt" $out
    Write-Passed 'program-end'
    Confirm-Picture 'back' $window

    Send-Key 0x46 $ALT; Start-Sleep -Milliseconds 700; Send-Key 0x58
    if (-not $ide.WaitForExit($SOON * 1000)) { throw 'exit: the IDE is still open' }
    if ($ide.ExitCode -ne 0) { throw "exit: exit code $($ide.ExitCode)" }
    Write-Passed 'exit'
} catch {
    Write-Log "FAIL $_"
    # What the IDE showed then, also when a step without a picture failed.
    $now = if ($window) { [Ide]::Grab($window) }
    if ($now) { $now.Save("$out\failed.png") }
    if ($ide -and $ide.HasExited) { Write-Log "the IDE had ended, exit code $($ide.ExitCode)" }
} finally {
    foreach ($p in $program, $ide) { if ($p -and -not $p.HasExited) { Stop-Process -Id $p.Id -Force } }
    Set-Content "$results\done" 'done' -Encoding ascii
}

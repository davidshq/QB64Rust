# Runs the sandbox family's executables inside Windows Sandbox (tools\sandbox\README.md; OpenSpec change
# desktop-sandbox, design D3 step 4). The .wsb that run.py writes starts it at logon, from C:\run, the host's
# target\sandbox\run mapped read-write.
#
#   C:\run\list.txt      the programs' names, one per line, in the order to run them; a name may be followed by a
#                        tab and the program's own limit in seconds
#   C:\run\timeout.txt   the limit of one program, in seconds
#   C:\run\bin\<name>.exe
#   C:\run\answers\<name>.answers.txt   the steps that answer a program's dialogs, run by C:\run\answer.ps1
#
# Each program is copied to its own folder C:\run\results\<name>\ and run there, where it writes out.txt, with its coverage
# counts (QB64RUST_COVERAGE) in that folder's counts. Its exit code, or "timeout" when it was ended at the limit,
# goes to that folder's exit. Then C:\run\results\done is written.
#
# -Shutdown then shuts the machine down, as Windows Sandbox needs. In the test VM (tools\winvm\run.ps1; OpenSpec
# change windows-vm, design D5) the script runs without it, and the host turns the VM off.
#
# -OpenGL <folder> is given in the test VM, whose display has no OpenGL that can make a QB64 program's window. The
# folder's DLLs, Mesa's software OpenGL, are copied beside each program for its run and removed after it, and Mesa
# is told to use llvmpipe.
#
# The printer (OpenSpec change sandbox-printer-dialogs, design D1 to D3). "Microsoft Print to PDF" is the default
# printer and keeps its printed jobs. After each program, each of its jobs is printed again to a file-path port of its
# own and moved to results\<name>\print-<k>.pdf; a job that does not finish writes results\<name>\print.fail. The test
# account may not set a port, so the administrator first runs this script with -Grant <user> (run.ps1 does, in its
# PowerShell Direct session): that lets <user> manage this one printer. Where there is no such printer (Windows
# Sandbox), results\noprinter says why and no program gets the printer.

param([switch]$Shutdown, [string]$OpenGL, [string]$Grant)

$run = 'C:\run'
$results = Join-Path $run 'results'
$printer = 'Microsoft Print to PDF'
# The spooler writes the files here: a local folder, which the test account may write too.
$prints = 'C:\print'
$scratch = Join-Path $prints 'scratch.pdf'
# The limit of each wait for the printer, in seconds.
$printLimit = 30

# Lets $user manage the PDF printer and its jobs, and nothing else: an ACE added to its security descriptor
# (0xF000C, PRINTER_ALL_ACCESS, on the printer; GA on the jobs it holds). Run as the administrator.
function Grant-RunPrinter([string]$user) {
    if (-not (Get-Printer -Name $printer -ErrorAction SilentlyContinue)) { return "no printer '$printer'" }
    try {
        New-Item -ItemType Directory -Force $prints | Out-Null
        & icacls $prints /grant "${user}:(OI)(CI)M" /Q | Out-Null
        $sid = (New-Object Security.Principal.NTAccount $user).Translate([Security.Principal.SecurityIdentifier]).Value
        $sddl = (Get-Printer -Name $printer -Full -ErrorAction Stop).PermissionSDDL
        Set-Printer -Name $printer -PermissionSDDL ($sddl + "(A;;0xF000C;;;$sid)(A;OIIO;GA;;;$sid)") -ErrorAction Stop
        return "granted to $user"
    } catch {
        return "not granted: $($_.Exception.Message)"
    }
}

if ($Grant) {
    New-Item -ItemType Directory -Force $results | Out-Null
    Set-Content -Path (Join-Path $results 'grant') -Value (Grant-RunPrinter $Grant) -Encoding ascii
    exit 0
}

function Get-RunJobs { @(Get-PrintJob -PrinterName $printer -ErrorAction SilentlyContinue | Sort-Object Id) }

function Set-RunPort([string]$file) {
    if (-not (Get-PrinterPort -Name $file -ErrorAction SilentlyContinue)) { Add-PrinterPort -Name $file -ErrorAction Stop }
    Set-Printer -Name $printer -PortName $file -ErrorAction Stop
}

# Once per run: the PDF printer made the default and set to keep its printed jobs. Returns why it cannot be used, or
# nothing.
function Initialize-RunPrinter {
    if (-not (Get-Printer -Name $printer -ErrorAction SilentlyContinue)) { return "no printer '$printer' here" }
    if (-not (Test-Path -LiteralPath $prints)) { return "$prints is missing: inside.ps1 -Grant was not run" }
    try {
        # "Let Windows manage my default printer" off, which would otherwise pick the default itself.
        $key = 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Windows'
        Set-ItemProperty $key -Name LegacyDefaultPrinterMode -Value 1 -Type DWord -ErrorAction Stop
        $p = Get-CimInstance Win32_Printer -Filter "Name='$printer'"
        $r = (Invoke-CimMethod -InputObject $p -MethodName SetDefaultPrinter).ReturnValue
        if ($r -ne 0) { return "SetDefaultPrinter returned $r" }
        Set-Printer -Name $printer -KeepPrintedJobs $true -ErrorAction Stop
        Set-RunPort $scratch
    } catch {
        return "the printer could not be set: $($_.Exception.Message)"
    }
}

# Before each program: an empty queue, and the scratch port, to which its jobs print first.
function Set-RunPrinter {
    foreach ($j in Get-RunJobs) { Remove-PrintJob -PrinterName $printer -ID $j.Id -ErrorAction SilentlyContinue }
    Remove-Item -LiteralPath $scratch -ErrorAction SilentlyContinue
    Set-RunPort $scratch
}

# Until the file exists with a size that has stayed the same for one second, or the limit.
function Wait-RunFile([string]$file, [datetime]$since) {
    $size = -1
    $stable = 0
    while (((Get-Date) - $since).TotalSeconds -lt $printLimit -and $stable -lt 5) {
        $n = if (Test-Path -LiteralPath $file) { (Get-Item -LiteralPath $file).Length } else { -1 }
        if ($n -gt 0 -and $n -eq $size) { $stable++ } else { $stable = 0 }
        $size = $n
        Start-Sleep -Milliseconds 200
    }
    return $stable -ge 5
}

# After each program: each kept job printed again to a port of its own, the file moved to $dir\print-<k>.pdf. The
# printer reads its port when it writes the file, at the end of a job, so the jobs go one at a time (design D1).
function Save-RunPrints([string]$name, [string]$dir) {
    $since = Get-Date
    while (((Get-Date) - $since).TotalSeconds -lt $printLimit -and
        (Get-RunJobs | Where-Object { "$($_.JobStatus)" -match 'Spooling|Printing' })) {
        Start-Sleep -Milliseconds 200
    }
    # @(): a function's one-item array comes back as the item, and a CIM object may have no Count.
    $jobs = @(Get-RunJobs)
    # What the queue held, for a person reading a failure.
    $log = @(("after {0:N1} s: " -f ((Get-Date) - $since).TotalSeconds) +
        (($jobs | ForEach-Object { "job $($_.Id) $($_.JobStatus)" }) -join ', '))
    $fail = @()
    for ($k = 1; $k -le $jobs.Count; $k++) {
        $job = $jobs[$k - 1]
        $file = Join-Path $prints "$name-$k.pdf"
        try {
            Remove-Item -LiteralPath $file -ErrorAction SilentlyContinue
            Set-RunPort $file
            # Adding the port may leave an empty file; the wait asks for one that is not empty.
            Restart-PrintJob -PrinterName $printer -ID $job.Id -ErrorAction Stop
            if (Wait-RunFile $file (Get-Date)) {
                Move-Item -LiteralPath $file (Join-Path $dir "print-$k.pdf") -Force -ErrorAction Stop
            } else {
                $status = (Get-RunJobs | Where-Object Id -eq $job.Id).JobStatus
                $fail += "job ${k}: no file within $printLimit s (job status: $status)"
            }
        } catch {
            $fail += "job ${k}: $($_.Exception.Message)"
        }
    }
    $first = if (Test-Path -LiteralPath $scratch) { (Get-Item -LiteralPath $scratch).Length } else { 0 }
    if ($first -gt 0) {
        # A job printed to the scratch port that the queue no longer held: it cannot be printed again.
        if (-not $jobs) { $fail += "a page was printed, but its job was not kept in the queue" }
        $log += "scratch.pdf $first bytes"
    }
    if ($jobs -or $first -gt 0) { Set-Content -Path (Join-Path $dir 'print.log') -Value $log -Encoding ascii }
    if ($fail) { Set-Content -Path (Join-Path $dir 'print.fail') -Value $fail -Encoding ascii }
    try { Set-RunPrinter } catch {}
}

$limit = [int](Get-Content (Join-Path $run 'timeout.txt') -TotalCount 1)
New-Item -ItemType Directory -Force $results | Out-Null
$dlls = if ($OpenGL) { @(Get-ChildItem -LiteralPath $OpenGL -Filter *.dll) } else { @() }
if ($OpenGL) { $env:GALLIUM_DRIVER = 'llvmpipe' }
$noPrinter = Initialize-RunPrinter
if ($noPrinter) { Set-Content -Path (Join-Path $results 'noprinter') -Value $noPrinter -Encoding ascii }

foreach ($line in Get-Content (Join-Path $run 'list.txt')) {
    if (-not $line) { continue }
    $name, $own = $line -split "`t", 2
    $wait = if ($own) { [int]$own } else { $limit }
    $dir = Join-Path $results $name
    New-Item -ItemType Directory -Force $dir | Out-Null
    $env:QB64RUST_COVERAGE = Join-Path $dir 'counts'
    try {
        if (-not $noPrinter) { Set-RunPrinter }
        # A QB64 program makes its executable's folder the current one at its start: each runs from its own folder.
        $exe = Join-Path $dir "$name.exe"
        Copy-Item (Join-Path $run "bin\$name.exe") $exe -ErrorAction Stop
        foreach ($dll in $dlls) { Copy-Item -LiteralPath $dll.FullName $dir -ErrorAction Stop }
        $p = Start-Process -FilePath $exe -WorkingDirectory $dir -PassThru -ErrorAction Stop
        # Windows PowerShell 5.1 gives no ExitCode for a process started this way unless its handle was taken
        # while it ran.
        $null = $p.Handle
        # Its dialogs answered by answer.ps1 from C:\run\answers\<name>.answers.txt, in a window not shown.
        $steps = Join-Path $run "answers\$name.answers.txt"
        $answer = $null
        if (Test-Path -LiteralPath $steps) {
            $answer = Start-Process -FilePath 'powershell.exe' -WindowStyle Hidden -PassThru -ArgumentList @(
                '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $run 'answer.ps1'),
                '-ProcessId', $p.Id, '-Steps', "`"$steps`"", '-Folder', "`"$dir`"", '-Limit', $wait)
        }
        if ($p.WaitForExit($wait * 1000)) {
            $code = "$($p.ExitCode)"
        } else {
            Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
            # Until it has ended, its files are in use and cannot be removed.
            $null = $p.WaitForExit(5000)
            $code = 'timeout'
        }
        # answer.ps1 ends by itself once the program has: when its steps are done, or with answers.fail.
        if ($answer -and -not $answer.WaitForExit(10000)) {
            Stop-Process -Id $answer.Id -Force -ErrorAction SilentlyContinue
            Set-Content -Path (Join-Path $dir 'answers.fail') -Value 'answer.ps1 did not end' -Encoding ascii
        }
    } catch {
        $code = "not started: $($_.Exception.Message)"
    }
    if (-not $noPrinter) { Save-RunPrints $name $dir }
    foreach ($dll in $dlls) { Remove-Item -LiteralPath (Join-Path $dir $dll.Name) -ErrorAction SilentlyContinue }
    Set-Content -Path (Join-Path $dir 'exit') -Value $code -Encoding ascii
}

Set-Content -Path (Join-Path $results 'done') -Value 'done' -Encoding ascii
if ($Shutdown) { shutdown /s /t 0 }

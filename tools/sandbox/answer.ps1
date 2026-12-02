# Answers a program's dialogs from its steps file (tools\sandbox\README.md, "Dialogs"; OpenSpec change
# sandbox-printer-dialogs, design D4). inside.ps1 starts it beside a program that has tests\sandbox\<name>.answers.txt:
#
#   answer.ps1 -ProcessId <the program's> -Steps <answers file> -Folder <the program's results folder> -Limit <s>
#
# One step per line; an empty line or one starting with # is skipped:
#
#   window <title>     wait for a dialog (#32770) of the program's process with this title, other than the last one
#   set <id> <text>    put the text in the dialog's Edit control whose AutomationId (control id) is <id>
#   press <button>     press the dialog's Button of that name
#
# UI Automation finds the windows and controls; window messages act on them (WM_SETTEXT, BM_CLICK), since UI
# Automation's patterns are not offered for these Win32 controls (design.md, "Context"). Only the windows of the
# program's process are searched, so no other window is ever touched. Each step waits for its window or control,
# enabled, polling every 100 ms, until the limit. Each done step is added to answers.log; a step that cannot be done
# (the limit passed, or the program ended first) writes answers.fail with the step's line and why, and the script
# ends.

param(
    [Parameter(Mandatory = $true)][int]$ProcessId,
    [Parameter(Mandatory = $true)][string]$Steps,
    [Parameter(Mandatory = $true)][string]$Folder,
    [Parameter(Mandatory = $true)][int]$Limit
)

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class AnswerWin32 {
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr w, string l);
    [DllImport("user32.dll")]
    public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
}
'@

$A = [System.Windows.Automation.AutomationElement]
$Scope = [System.Windows.Automation.TreeScope]
$WM_SETTEXT = 0x000C
$BM_CLICK = 0x00F5
$log = Join-Path $Folder 'answers.log'
$deadline = (Get-Date).AddSeconds($Limit)

function New-Condition([System.Windows.Automation.AutomationProperty]$property, $value) {
    New-Object System.Windows.Automation.PropertyCondition($property, $value)
}

function New-And($a, $b) { New-Object System.Windows.Automation.AndCondition($a, $b) }

function Stop-Answering([string]$line, [string]$why) {
    Set-Content -Path (Join-Path $Folder 'answers.fail') -Value "${line}: $why" -Encoding ascii
    exit 1
}

# The program's dialogs titled $title: its top-level windows and their children (a dialog shows under the window
# that owns it).
function Find-Dialog([string]$title, [int]$other) {
    $isDialog = New-And (New-Condition $A::ClassNameProperty '#32770') (New-Condition $A::NameProperty $title)
    $mine = New-Condition $A::ProcessIdProperty $ProcessId
    foreach ($top in $A::RootElement.FindAll($Scope::Children, $mine)) {
        foreach ($d in @($top) + @($top.FindAll($Scope::Children, $isDialog))) {
            $c = $d.Current
            if ($c.ClassName -eq '#32770' -and $c.Name -eq $title -and $c.NativeWindowHandle -ne $other -and
                $c.IsEnabled) {
                return $d
            }
        }
    }
    $null
}

function Find-Control($dialog, $condition) {
    $found = $dialog.FindFirst($Scope::Descendants, $condition)
    if ($found -and $found.Current.IsEnabled) { return $found }
    $null
}

# Runs $find every 100 ms until it gives something, the limit passes or the program ends.
function Wait-For([string]$line, [scriptblock]$find) {
    while ($true) {
        try { $found = & $find } catch { $found = $null }
        if ($found) { return $found }
        if ((Get-Date) -gt $deadline) { Stop-Answering $line "not done within $Limit s" }
        if (-not (Get-Process -Id $ProcessId -ErrorAction SilentlyContinue)) {
            Stop-Answering $line 'the program ended before this step'
        }
        Start-Sleep -Milliseconds 100
    }
}

$dialog = $null
$last = 0
foreach ($line in Get-Content -LiteralPath $Steps) {
    $line = $line.Trim()
    if (-not $line -or $line.StartsWith('#')) { continue }
    $verb, $rest = $line -split ' ', 2
    switch ($verb) {
        'window' {
            $dialog = Wait-For $line { Find-Dialog $rest $last }
            $last = $dialog.Current.NativeWindowHandle
        }
        'set' {
            if (-not $dialog) { Stop-Answering $line 'no window step before it' }
            $id, $text = $rest -split ' ', 2
            $condition = New-And (New-Condition $A::AutomationIdProperty $id) (New-Condition $A::ClassNameProperty 'Edit')
            $edit = Wait-For $line { Find-Control $dialog $condition }
            $null = [AnswerWin32]::SendMessage([IntPtr]$edit.Current.NativeWindowHandle, $WM_SETTEXT, [IntPtr]::Zero, "$text")
        }
        'press' {
            if (-not $dialog) { Stop-Answering $line 'no window step before it' }
            $condition = New-And (New-Condition $A::NameProperty $rest) (New-Condition $A::ClassNameProperty 'Button')
            $button = Wait-For $line { Find-Control $dialog $condition }
            $null = [AnswerWin32]::PostMessage([IntPtr]$button.Current.NativeWindowHandle, $BM_CLICK, [IntPtr]::Zero, [IntPtr]::Zero)
        }
        default { Stop-Answering $line "no step '$verb' (window, set or press)" }
    }
    Add-Content -Path $log -Value $line -Encoding ascii
}
exit 0

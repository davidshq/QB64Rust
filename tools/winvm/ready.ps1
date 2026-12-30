# What run.ps1 and suites.ps1 share (each loads it with `. ready.ps1`): the refusals that leave a VM untouched, and
# its start from the checkpoint "ready". Each script has its own Refuse, which prints its prefix and exits, and its own
# $session, which Start-ReadyVM sets, so that the script can close it also when the start fails.

# The guest's Windows license (SoftwareLicensingProduct's ApplicationID for Windows).
$windowsApplication = '55c92734-d682-4d71-983e-d6ec3f16059f'
$startLimit = 120

function Seconds([datetime]$since) { ((Get-Date) - $since).TotalSeconds }

# Refuses a VM that is not there, has no checkpoint, is in use, or whose account's credential is missing. $make says
# how to make the VM, $free how to turn it off when it is in use.
function Confirm-VMFree([string]$name, $vm, [string]$credentialFile, [string]$make, [string]$free) {
    if (-not $vm) { Refuse "there is no VM named ${name}: $make." }
    if (-not (Get-VMSnapshot -VMName $name -Name ready -ErrorAction SilentlyContinue)) {
        Refuse "the VM $name has no checkpoint 'ready': remove it and $make."
    }
    if ($vm.State -ne 'Off') {
        Refuse "the VM $name is $($vm.State): a run never takes over a VM in use. It is left as it is. $free"
    }
    $consoles = @(Get-CimInstance Win32_Process -Filter "Name = 'vmconnect.exe'" | Where-Object {
        $_.CommandLine -and ($_.CommandLine -match [regex]::Escape($name) -or $_.CommandLine -match $vm.Id.ToString())
    })
    if ($consoles) {
        Refuse ("a console window of the VM $name is open (vmconnect.exe): in enhanced session mode it shares the " +
            "host's clipboard. Close it first.")
    }
    if (-not (Test-Path -LiteralPath $credentialFile)) {
        Refuse "the test account's credential ($credentialFile) is missing: remove the VM and $make."
    }
}

# Restores the checkpoint, starts the VM, opens the script's $session and waits until the guest's clock is right. Each
# wait ends with an error $startLimit seconds after $started.
function Start-ReadyVM([string]$name, $credential, [datetime]$started) {
    Restore-VMSnapshot -VMName $name -Name ready -Confirm:$false
    Start-VM -Name $name
    while ((Get-VM -Name $name).Heartbeat -notmatch '^Ok') {
        if ((Seconds $started) -gt $startLimit) { throw "the VM sent no heartbeat within $startLimit s" }
        Start-Sleep -Milliseconds 500
    }
    while (-not $script:session) {
        try {
            $script:session = New-PSSession -VMName $name -Credential $credential -ErrorAction Stop
        } catch {
            if ((Seconds $started) -gt $startLimit) {
                throw "no PowerShell Direct session within $startLimit s: $($_.Exception.Message)"
            }
            Start-Sleep -Seconds 1
        }
    }

    # A restored VM resumes at the checkpoint's time until Hyper-V's time synchronization corrects it (OpenSpec change
    # windows-vm, design D3).
    while ($true) {
        $skew = [math]::Abs(((Get-Date).ToUniversalTime() -
            (Invoke-Command -Session $script:session { (Get-Date).ToUniversalTime() })).TotalSeconds)
        if ($skew -lt 60) { break }
        if ((Seconds $started) -gt $startLimit) { throw "the guest's clock is still $([int]$skew) s off the host's" }
        Start-Sleep -Seconds 1
    }
}

# The guest's Windows license: LicenseStatus and GracePeriodRemaining, in minutes.
function Get-GuestLicense($session) {
    Invoke-Command -Session $session -ArgumentList $windowsApplication {
        param($application)
        Get-CimInstance SoftwareLicensingProduct -Filter "PartialProductKey IS NOT NULL AND ApplicationID='$application'" |
            Select-Object -First 1 LicenseStatus, GracePeriodRemaining
    }
}

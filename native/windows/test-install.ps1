# The workflow uses a new GitHub-hosted VM, never an existing user installation.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'This integration test requires a disposable GitHub-hosted runner.'
}
$folder = Join-Path $env:ProgramFiles 'Uchitsugi'
if (Test-Path $folder) { throw 'Uchitsugi already exists' }
function Confirm-ProfileState([int]$Expected, [string]$Tool = "$folder\Settings.exe") {
    for ($retry = 0; $retry -lt 10; $retry++) {
        $state = Start-Process $Tool -ArgumentList '--status-quiet' -Wait -PassThru
        if ($state.ExitCode -eq $Expected) {
            Write-Host "Profile status confirmed ($Expected)"
            return
        }
        Start-Sleep -Milliseconds 200
    }
    throw "Profile status $($state.ExitCode), expected $Expected"
}
function Invoke-SetupFixture([string]$File, [string]$Log) {
    $result = Start-Process -FilePath $File -Wait -PassThru -ArgumentList @(
        '/VERYSILENT', '/SUPPRESSMSGBOXES', '/SP-', '/NORESTART', "/LOG=$Log"
    )
    if ($result.ExitCode -ne 0) {
        Get-Content -Tail 50 $Log
        throw "Installer exit code $($result.ExitCode)"
    }
}
try {
    foreach ($attempt in 1, 2) {
        Invoke-SetupFixture '.\dist\Uchitsugi-Setup-x64.exe' "setup-$attempt.log"
        if ((Get-FileHash "$folder\try.html").Hash -ne (Get-FileHash '.\tools\try.html').Hash) {
            throw 'Missing or incorrect IME verification page'
        }
        foreach ($name in 'uchitsugi.cdx.json', 'dependencies.json', 'Mozc-LICENSE.txt', 'THIRD-PARTY.txt') {
            if ((Get-FileHash "$folder\NOTICES\$name").Hash -ne (Get-FileHash "target\notices\$name").Hash) {
                throw "Unexpected notice or SBOM $name"
            }
        }
        $tip = 'HKLM:\SOFTWARE\Microsoft\CTF\TIP\{2820F649-3156-420A-809D-0367E522BAFF}'
        if (!(Test-Path $tip)) { throw 'Missing TSF profile' }
        $key = 'HKLM:\SOFTWARE\Classes\CLSID\{2820F649-3156-420A-809D-0367E522BAFF}\InprocServer32'
        $dll = (Get-Item $key).GetValue('')
        if ((Get-FileHash $dll).Hash -ne (Get-FileHash '.\target\windows\Uchitsugi.dll').Hash) {
            throw 'Wrong DLL registered'
        }
        Get-Content "setup-$attempt.log" | Select-String -Pattern 'regserver|registering|failed'
        $activated = Start-Process "$folder\Settings.exe" -ArgumentList '--enable-quiet' -Wait -PassThru
        if ($activated.ExitCode) { throw "Profile enable failed $($activated.ExitCode)" }
        Confirm-ProfileState 0
        & .\target\windows\smoke.exe
        if ($LASTEXITCODE) { throw "Installed profile check $LASTEXITCODE" }
        & "$folder\uchitsugi.exe" 'lambdades3nifairuwohozonsuru'
        if ($LASTEXITCODE) { throw "CLI check $LASTEXITCODE" }
        if ($attempt -eq 1) {
            & .\target\windows\Editor.exe
            if ($LASTEXITCODE) { throw "WPF editor check $LASTEXITCODE" }
        }
        $disabled = Start-Process "$folder\Settings.exe" -ArgumentList '--disable-quiet' -Wait -PassThru
        if ($disabled.ExitCode) { throw "Profile disable failed $($disabled.ExitCode)" }
        Confirm-ProfileState 3
    }
} finally {
    if (Test-Path "$folder\unins000.exe") {
        Invoke-SetupFixture "$folder\unins000.exe" 'uninstall.log'
    }
}
& .\target\windows\smoke.exe --removed
if ($LASTEXITCODE -or (Test-Path $tip) -or (Test-Path $key)) { throw 'Uninstall check failed' }
Confirm-ProfileState 4 '.\target\windows\Settings.exe'
if (Test-Path $dll) {
    # A DLL mapped into another application may only be deleted at restart.
    $mgr = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager'
    $pending = (Get-ItemProperty $mgr -Name PendingFileRenameOperations).PendingFileRenameOperations
    if (!($pending | Where-Object { $_.EndsWith($dll, [StringComparison]::OrdinalIgnoreCase) })) {
        throw 'Installed DLL left behind and no pending removal'
    }
    Write-Host 'The keyboard is unregistered. Windows scheduled DLL removal on restart.'
}

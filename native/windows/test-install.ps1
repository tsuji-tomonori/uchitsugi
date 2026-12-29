# The workflow uses a new GitHub-hosted VM, never an existing user installation.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'This integration test requires a disposable GitHub-hosted runner.'
}
$folder = Join-Path $env:ProgramFiles 'Uchitsugi'
if (Test-Path $folder) { throw 'Uchitsugi already exists' }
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
        $tip = 'HKLM:\SOFTWARE\Microsoft\CTF\TIP\{2820F649-3156-420A-809D-0367E522BAFF}'
        if (Test-Path $tip) { Get-ChildItem $tip -Recurse | Select-Object -ExpandProperty Name }
        Get-Content "setup-$attempt.log" | Select-String -Pattern 'regserver|registering|failed'
        & .\target\windows\smoke.exe
        if ($LASTEXITCODE) { throw "Installed profile check $LASTEXITCODE" }
        & "$folder\uchitsugi.exe" 'lambdades3nifairuwohozonsuru'
        if ($LASTEXITCODE) { throw "CLI check $LASTEXITCODE" }
    }
} finally {
    if (Test-Path "$folder\unins000.exe") {
        Invoke-SetupFixture "$folder\unins000.exe" 'uninstall.log'
    }
}
& .\target\windows\smoke.exe --removed
if ($LASTEXITCODE -or (Test-Path $tip) -or (Test-Path "$folder\Uchitsugi.dll")) { throw 'Uninstall check failed' }

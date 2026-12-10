# Shows the setup code of the server on this machine and opens its page (V0.11.261). The code is in the settings file,
# which only administrators read, so this asks for that.
param([string]$DataDir = (Join-Path $env:ProgramData "RepoMemo"))
$ErrorActionPreference = "Stop"

$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
if (-not (New-Object Security.Principal.WindowsPrincipal($identity)).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process powershell -Verb RunAs -ArgumentList "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "`"$PSCommandPath`""
    exit
}

$envFile = Join-Path $DataDir "repomemo.env"
function Read-Setting([string]$Name) {
    $line = Select-String -Path $envFile -Pattern "^$Name=(.*)$" | Select-Object -First 1
    if ($line) { $line.Matches[0].Groups[1].Value.Trim() } else { "" }
}
$port = (Read-Setting "REPOMEMO_SERVER_ADDR") -replace '^.*:', ''
if (-not $port) { $port = "3020" }
$address = "http://localhost:$port/"

Write-Host ""
Write-Host "  Set up RepoMemo at   $address"
$code = Read-Setting "REPOMEMO_SETUP_CODE"
if ($code) { Write-Host "  Setup code           $code" }
else { Write-Host "  No setup code is set in $envFile." }
Write-Host ""
Write-Host "  The code does nothing once the server is set up."
Write-Host ""
# Through Explorer, so the browser does not run as administrator.
Start-Process explorer.exe $address
Read-Host "Press Enter to close"

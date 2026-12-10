# What the installer does before it takes the files away (V0.11.261): the service and the firewall rule. The data and the
# settings in ProgramData\RepoMemo are left where they are.
param([Parameter(Mandatory = $true)][string]$InstallDir)
$ErrorActionPreference = "Continue"
$exe = Join-Path $InstallDir "bin\repomemo-server.exe"
if (Get-Service -Name RepoMemo -ErrorAction SilentlyContinue) {
    if (Test-Path $exe) { & $exe service uninstall }
    else { & sc.exe stop RepoMemo | Out-Null; & sc.exe delete RepoMemo | Out-Null }
}
Remove-NetFirewallRule -DisplayName "RepoMemo server" -ErrorAction SilentlyContinue
exit 0

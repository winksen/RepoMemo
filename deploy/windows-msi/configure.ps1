# What the installer does once the files are in place (V0.11.261): the data folder and its access list, the settings
# (made once and never overwritten), the service and the firewall rule. The MSI runs it as SYSTEM; running it again by hand
# in an administrator PowerShell changes nothing that is already right.
param(
    [Parameter(Mandatory = $true)][string]$InstallDir,
    [string]$Port = "3020",
    [string]$DataDir = (Join-Path $env:ProgramData "RepoMemo")
)
$ErrorActionPreference = "Stop"

function Say([string]$Message) { Write-Host "configure: $Message" }

if ($Port -notmatch '^\d{1,5}$' -or [int]$Port -lt 1 -or [int]$Port -gt 65535) { throw "PORT must be a port number, not '$Port'" }
$InstallDir = (Resolve-Path $InstallDir).Path.TrimEnd('\')
$exe = Join-Path $InstallDir "bin\repomemo-server.exe"

# Anyone may make a folder in ProgramData, and whoever owns one can change who reads it. A folder or a settings file that
# is already there is used only if an administrator made it: the server would obey whatever the file says (V0.11.272).
function Assert-MadeByAdministrator([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return }
    $owner = (Get-Acl -LiteralPath $Path).GetOwner([Security.Principal.SecurityIdentifier]).Value
    $trusted = "S-1-5-18", "S-1-5-32-544", [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
    if ($trusted -notcontains $owner) {
        throw "$Path was not made by an administrator. Look at it and move it away. If it is yours: icacls `"$Path`" /setowner *S-1-5-32-544"
    }
}

# The data folder: SYSTEM and Administrators in full, the service account may change.
New-Item -ItemType Directory -Force -Path $DataDir | Out-Null
Assert-MadeByAdministrator $DataDir
& icacls $DataDir /inheritance:r /grant:r "*S-1-5-18:(OI)(CI)F" "*S-1-5-32-544:(OI)(CI)F" "*S-1-5-19:(OI)(CI)M" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "could not set the access list of $DataDir" }

function New-Secret([int]$Length = 32) {
    $bytes = New-Object byte[] $Length
    [System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
    -join ($bytes | ForEach-Object { $_.ToString("x2") })
}

$envFile = Join-Path $DataDir "repomemo.env"
# Looked at after the access list is set, so none can be slipped in between.
Assert-MadeByAdministrator $envFile
if (Test-Path $envFile) {
    Say "$envFile exists; leaving it as it is"
} else {
    # A new server answers this machine only. Serving the network takes a front door with HTTPS (docs/FRONT_DOORS.md).
    $set = @{
        REPOMEMO_SERVER_ADDR    = "127.0.0.1:$Port"
        REPOMEMO_WEB_DIR        = (Join-Path $InstallDir "web")
        REPOMEMO_ALLOWED_ORIGIN = "http://localhost:$Port,http://127.0.0.1:$Port"
        REPOMEMO_TRUST_PROXY    = "false"
        REPOMEMO_JWT_SECRET     = (New-Secret)
        REPOMEMO_SECRET_KEY     = (New-Secret)
        # A service has no console to print a code on, so the code is written here for show-setup.ps1.
        REPOMEMO_SETUP_CODE     = (New-Secret 10)
    }
    $lines = Get-Content (Join-Path $InstallDir "config\repomemo.env.example") | ForEach-Object {
        if ($_ -match '^(REPOMEMO_[A-Z_]+)=') {
            $name = $Matches[1]
            if ($set.ContainsKey($name)) { "$name=$($set[$name])" }
            elseif ($name -eq "REPOMEMO_PUBLIC_URL") { "# $_" }
            else { $_ }
        } else { $_ }
    }
    # The address of a PostgreSQL database that is there already (V0.12.113), left by an administrator beside the settings
    # before the install: a property of the installer would put its password on a command line and in the installer's log.
    $databaseFile = Join-Path $DataDir "database-url.txt"
    Assert-MadeByAdministrator $databaseFile
    if (Test-Path $databaseFile) {
        $lines = @($lines) + "" + "REPOMEMO_DATABASE_URL_FILE=$databaseFile"
        Say "the database is the PostgreSQL named in $databaseFile"
    }
    [System.IO.File]::WriteAllLines($envFile, [string[]]$lines, (New-Object System.Text.UTF8Encoding($false)))
    & icacls $envFile /inheritance:r /grant:r "*S-1-5-18:F" "*S-1-5-32-544:F" "*S-1-5-19:R" | Out-Null
    Say "made $envFile with new secrets: keep a copy of REPOMEMO_SECRET_KEY somewhere safe"
}

# The service, registered afresh so that it runs the program this installer put here.
if (Get-Service -Name RepoMemo -ErrorAction SilentlyContinue) { & $exe service uninstall }
& $exe service install --workdir $DataDir --env-file $envFile
if ($LASTEXITCODE -ne 0) { throw "could not register the service" }

# The firewall rule, for private and domain networks, on the port the settings name.
$listen = $Port
$address = Select-String -Path $envFile -Pattern '^REPOMEMO_SERVER_ADDR=.*:(\d+)\s*$' | Select-Object -First 1
if ($address) { $listen = $address.Matches[0].Groups[1].Value }
Remove-NetFirewallRule -DisplayName "RepoMemo server" -ErrorAction SilentlyContinue
New-NetFirewallRule -DisplayName "RepoMemo server" -Direction Inbound -Action Allow -Protocol TCP -LocalPort $listen -Profile Domain, Private -Program $exe | Out-Null

# A server that does not start is reported, not a reason to undo the install: its log says why.
try {
    Start-Service RepoMemo
    (Get-Service RepoMemo).WaitForStatus("Running", [TimeSpan]::FromSeconds(60))
    Say "started on port $listen"
} catch {
    Say "the service is installed but did not start: $($_.Exception.Message)"
}

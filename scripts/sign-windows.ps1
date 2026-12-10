# Signs files with the repository's code-signing certificate (V0.11.266), when it has one.
# Reads WINDOWS_CERTIFICATE (a .pfx in base64) and WINDOWS_CERTIFICATE_PASSWORD, or takes -Thumbprint of a certificate an
# earlier step imported. Without either it says so and signs nothing, so a certificate added later needs no change.
param([Parameter(Mandatory)][string[]]$Path, [string]$Thumbprint)
$ErrorActionPreference = "Stop"

function Set-Signature($certificate) {
  foreach ($file in $Path) {
    $result = Set-AuthenticodeSignature -FilePath (Resolve-Path $file).Path -Certificate $certificate -HashAlgorithm SHA256 -TimestampServer "http://timestamp.digicert.com"
    if ($result.Status -ne "Valid") { throw "$file could not be signed: $($result.StatusMessage)" }
    Write-Host "$file signed by $($certificate.Subject)"
  }
}

if ($Thumbprint) {
  Set-Signature (Get-Item "Cert:\CurrentUser\My\$Thumbprint")
  exit 0
}

if (-not $env:WINDOWS_CERTIFICATE) {
  Write-Host "::notice::not signed (the repository has no WINDOWS_CERTIFICATE secret): $($Path -join ', ')"
  exit 0
}

$pfx = Join-Path ([IO.Path]::GetTempPath()) "repomemo-signing.pfx"
[IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:WINDOWS_CERTIFICATE))
try {
  $password = ConvertTo-SecureString $env:WINDOWS_CERTIFICATE_PASSWORD -AsPlainText -Force
  $certificate = Import-PfxCertificate -FilePath $pfx -CertStoreLocation Cert:\CurrentUser\My -Password $password
} finally {
  Remove-Item $pfx -Force
}

try {
  Set-Signature $certificate
} finally {
  Remove-Item "Cert:\CurrentUser\My\$($certificate.Thumbprint)"
}

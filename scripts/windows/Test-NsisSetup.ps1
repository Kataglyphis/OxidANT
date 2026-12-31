#requires -Version 7.0
<#
.SYNOPSIS
  Installs the x64 setup on the bare runner, again as the upgrade, checks what it registers and runs the CLI, then uninstalls it.
.DESCRIPTION
  The hub's WindowsPackageInstall.Common does the installing, and refuses a machine that is not thrown away afterwards.
#>
[CmdletBinding()]
param(
  [Parameter(Mandatory)][string]$PackagesDir,
  [string]$ProductName = 'OxidANT',
  [string]$MainExe = 'kataglyphis_cli.exe',
  [string]$UninstallKey = 'Kataglyphis.OxidANT'
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Import-Module (Join-Path $PSScriptRoot '..\..\third_party\ANTfrastructure\windows\scripts\modules\WindowsPackageInstall.Common.psm1') -DisableNameChecking

$setup = Join-Path $PackagesDir '*-setup.exe'
$shortcut = Join-Path $env:ProgramData "Microsoft\Windows\Start Menu\Programs\$ProductName.lnk"
$registry = "HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$UninstallKey"
# The install folder goes under TMP, whose default can be an 8.3 name that the shortcut's long target would not equal.
if ($env:RUNNER_TEMP) { $env:TMP = $env:RUNNER_TEMP }

# A test certificate's root is untrusted, so the status is not Valid; the signer is what must be there.
$signature = Get-AuthenticodeSignature -FilePath $setup
if (-not $signature.SignerCertificate) { throw "$setup carries no Authenticode signature" }
Write-Host "Signed by $($signature.SignerCertificate.Subject) ($($signature.Status))"

# The second run is the upgrade: it finds the first install under the uninstall key and replaces it in place.
Assert-NsisInstall -Setup $setup -Upgrade -Check {
  param($root)
  $exe = Join-Path $root $MainExe
  $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
  if (-not (Test-Path -LiteralPath $shortcut) -or $link.TargetPath -ne $exe -or $link.Arguments -ne 'gui') {
    throw "no all-users shortcut starts '$exe gui' ($shortcut -> '$($link.TargetPath)' '$($link.Arguments)')"
  }
  $entry = Get-ItemProperty -LiteralPath $registry
  if ($entry.QuietUninstallString -notlike "*$root\Uninstall.exe*") { throw "the setup registered '$($entry.QuietUninstallString)' under $registry" }
  Assert-InstalledProgram $root $MainExe 'onnx-runtime'
}
foreach ($left in $shortcut, $registry) { if (Test-Path -LiteralPath $left) { throw "the uninstaller left $left" } }
Write-Host 'Uninstalled: no shortcut and no uninstall key remained'

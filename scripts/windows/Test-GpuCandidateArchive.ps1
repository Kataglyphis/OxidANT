#requires -Version 7.0
# Verify the finished portable GPU archive against its wheel-proven source bundle.
[CmdletBinding()]
param(
  [Parameter(Mandatory)][string]$Bundle,
  [Parameter(Mandatory)][string]$Archive,
  [Parameter(Mandatory)][ValidateSet('cuda', 'directml')][string]$Provider
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'Resolve-BuildModule.ps1')
Import-BuildModule @('WindowsOrtGpu.Common', 'WindowsMsiLicense.Common', 'WindowsPackageBinary.Common')
if (-not (Get-Command Assert-PackageOrtFamily -ErrorAction SilentlyContinue)) {
  throw 'The pinned ANTfrastructure lacks complete ORT-family package verification.'
}
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$bundleRoot = (Resolve-Path -LiteralPath $Bundle).Path
& python -I (Join-Path $repoRoot 'third_party\ANTfrastructure\shared\python\verify_locked_files.py') --root $bundleRoot `
  --directory (Join-Path $bundleRoot 'resources\models') --lock (Join-Path $repoRoot 'resources\models\models.lock')
if ($LASTEXITCODE -ne 0) { throw 'The finished candidate model files do not match models.lock.' }
$licenses = Join-Path $bundleRoot 'licenses\onnxruntime'
$runtime = @(Assert-ChainOrtGpuRuntime -Provider $Provider -OnnxRoot $env:ONNX_ROOT -Bundle $bundleRoot -LicenseDirectory $licenses |
    Split-Path -Leaf)
Assert-PackageOrtProviderSet -Path $Archive -Expected $runtime -Label 'GPU archive'
Assert-PackageOrtFamily -Path $bundleRoot -Name $runtime
Assert-PackageOrtFamily -Path $Archive -Name $runtime
$members = @('kataglyphis_cli.exe', 'LICENSE', "oxidant-$Provider.cmd", "$($Provider.ToUpperInvariant())-README.txt") +
  @(& (Join-Path $PSScriptRoot 'Get-ModelLockFile.ps1') | ForEach-Object { "resources/models/$_" }) + $runtime
if ('onnxruntime_providers_dnnl.dll' -in $runtime) { $members += 'dnnl.dll', 'licenses/onednn/LICENSE', 'licenses/onednn/THIRD-PARTY-PROGRAMS' }
Assert-PackageBinary -Path $Archive -Member $members -SourcePath @($members | ForEach-Object { Join-Path $bundleRoot $_ })
Assert-PackageLicenses -Path $Archive -Text @{ licenses = Join-Path $bundleRoot 'licenses' }
Write-Host "GPU archive matches its proven $Provider bundle and provider set."

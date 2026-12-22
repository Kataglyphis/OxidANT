#requires -Version 7.0
<#
.SYNOPSIS
  Checks pinned packaging APIs and, in an image, the x64 GPU wheel inputs.
#>
[CmdletBinding()]
param([switch]$Image, [ValidateSet('cuda', 'directml')][string]$Provider = 'directml')

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$hub = Join-Path $repo 'third_party/ANTfrastructure'
$binaryVerifier = Join-Path $hub 'linux/scripts/verify_package_binary.py'
if (-not (Test-Path -LiteralPath $binaryVerifier -PathType Leaf)) {
  throw 'The pinned ANTfrastructure lacks the finished-package binary verifier.'
}
. (Join-Path $PSScriptRoot 'Resolve-BuildModule.ps1')
Import-BuildModule @('WindowsOrtPayload.Common', 'WindowsPackageBinary.Common', 'WindowsOrtGpu.Common')
$requirements = @(
  @{ Name = 'Assert-ChainOrtGpuRuntime'; Parameter = 'Bundle'; Message = 'The pinned ANTfrastructure lacks the GPU runtime proof of a bundle.' }
  @{ Name = 'Copy-ChainOrtBeside'; Parameter = 'RequiredProvider'; Message = 'The pinned ANTfrastructure lacks selected-provider staging.' }
  @{ Name = 'Assert-PackageOrtProviderSet'; Parameter = 'Label'; Message = 'The pinned ANTfrastructure lacks finished-package provider-set verification.' }
  @{ Name = 'Assert-PackageOrtFamily'; Parameter = ''; Message = 'The pinned ANTfrastructure lacks complete ORT-family package verification.' }
)
foreach ($requirement in $requirements) {
  $command = Get-Command -Name $requirement.Name -ErrorAction SilentlyContinue
  if (-not $command -or ($requirement.Parameter -and -not $command.Parameters.ContainsKey($requirement.Parameter))) {
    throw $requirement.Message
  }
}
if (-not $Image) { return }
$null = Assert-ChainOrtGpuRuntime -Provider $Provider -OnnxRoot $env:ONNX_ROOT

#requires -Version 7.0
<#
.SYNOPSIS
  Creates a separate GPU portable candidate from an already built Windows bundle.
#>
[CmdletBinding()]
param(
  [Parameter(Mandatory)][string]$SourceBundle,
  [Parameter(Mandatory)][string]$Destination,
  [ValidateSet('cuda', 'directml')][string]$Provider = 'directml'
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
. (Join-Path $PSScriptRoot 'Resolve-BuildModule.ps1')
Import-BuildModule @('WindowsTargetArch.Common', 'WindowsOrtPayload.Common', 'WindowsOrtGpu.Common')

function Assert-CandidateLocation {
  param([Parameter(Mandatory)][string]$Source, [Parameter(Mandatory)][string]$DestinationPath)
  if (-not (Test-Path -LiteralPath $Source -PathType Container)) { throw "Not a bundle directory: $Source" }
  if (Test-Path -LiteralPath $DestinationPath) { throw "Destination already exists: $DestinationPath" }
  $comparison = [StringComparison]::OrdinalIgnoreCase
  if ($DestinationPath.StartsWith("$Source\", $comparison) -or $Source.StartsWith("$DestinationPath\", $comparison)) {
    throw 'Source and destination must not contain one another.'
  }
}

function Assert-CandidateFile {
  param([Parameter(Mandatory)][string]$Source, [Parameter(Mandatory)][string]$Provider)
  $required = @('kataglyphis_cli.exe', 'onnxruntime.dll', 'onnxruntime_providers_shared.dll',
      'LICENSE', 'licenses\onnxruntime\LICENSE', 'licenses\onnxruntime\ThirdPartyNotices.txt')
  $required += @(& (Join-Path $PSScriptRoot 'Get-ModelLockFile.ps1') | ForEach-Object { "resources\models\$_" })
  if ($Provider -eq 'directml') { $required += 'DirectML.dll' }
  foreach ($relative in $required) {
    $file = Get-Item -LiteralPath (Join-Path $Source $relative) -ErrorAction Stop
    if ($file.PSIsContainer -or $file.Length -eq 0) { throw "Missing or empty candidate file: $relative" }
  }
}

$source = (Resolve-Path -LiteralPath $SourceBundle).Path.TrimEnd('\', '/')
$destinationInput = if ([IO.Path]::IsPathRooted($Destination)) { $Destination } else { Join-Path (Get-Location).Path $Destination }
$destinationPath = [IO.Path]::GetFullPath($destinationInput).TrimEnd('\', '/')
Assert-CandidateLocation -Source $source -DestinationPath $destinationPath
Assert-CandidateFile -Source $source -Provider $Provider
$peNames = @('kataglyphis_cli.exe', 'onnxruntime.dll', 'onnxruntime_providers_shared.dll')
if ($Provider -eq 'directml') { $peNames += 'DirectML.dll' }
$peFiles = $peNames |
  ForEach-Object { Join-Path $source $_ }
$null = Assert-PeTargetMachine -Path $peFiles -Arch 'amd64' -Context 'GPU candidates require Windows x64'
if (-not (Test-PayloadLoadsOrt -ExePath (Join-Path $source 'kataglyphis_cli.exe') -IncludeDirectory 'lib')) {
  throw 'The source executable and its payload do not load ONNX Runtime.'
}
$null = Assert-ChainOrtTree -Root $source
$hub = Join-Path $repoRoot 'third_party\ANTfrastructure'
& python -I (Join-Path $hub 'shared\python\verify_locked_files.py') --root $source `
  --directory (Join-Path $source 'resources\models') --lock (Join-Path $repoRoot 'resources\models\models.lock')
if ($LASTEXITCODE -ne 0) { throw 'The candidate model files do not match models.lock.' }
& (Join-Path $PSScriptRoot 'Test-GpuCandidateInputs.ps1') -Image -Provider $Provider
$parent = Split-Path -Parent $destinationPath
$null = New-Item -ItemType Directory -Path $parent -Force
Copy-Item -LiteralPath $source -Destination $destinationPath -Recurse
if ($Provider -eq 'cuda') {
  $null = Copy-ChainOrtBeside -OnnxRoot $env:ONNX_ROOT -Destination $destinationPath -RequiredProvider 'onnxruntime_providers_cuda.dll'
}
$null = Assert-ChainOrtGpuRuntime -Provider $Provider -OnnxRoot $env:ONNX_ROOT -Bundle $destinationPath `
  -LicenseDirectory (Join-Path $destinationPath 'licenses\onnxruntime')
$null = Assert-ChainOrtTree -Root $destinationPath
Copy-Item -LiteralPath (Join-Path $repoRoot "packaging\windows\oxidant-$Provider.cmd") -Destination $destinationPath
Copy-Item -LiteralPath (Join-Path $repoRoot "packaging\windows\$($Provider.ToUpperInvariant())-README.txt") -Destination $destinationPath
Write-Host "$Provider portable candidate: $destinationPath"
Write-Host "Run oxidant-$Provider.cmd; GPU execution requires compatible host drivers and has not been verified by packaging."

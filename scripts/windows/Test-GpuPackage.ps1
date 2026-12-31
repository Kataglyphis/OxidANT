#requires -Version 7.0
<#
.SYNOPSIS
  Checks the ZIP in GPU_PACKAGE_DIR for a receipt: with the CPU on a clean host, with the GPU on the owner's machine.
.DESCRIPTION
  ANTfrastructure starts it for both, see third_party/ANTfrastructure/docs/gpu-hand-receipts.md#run-the-check-on-your-machine.
  Only the machine with the GPU has a GPU_EVIDENCE_DIR; the profiles and detections of the GPU runs go there.
#>
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'Resolve-BuildModule.ps1')
Import-BuildModule @('WindowsScripts.Shared', 'WindowsGpuPackageCheck.Common')

$stage = Expand-GpuPackage
$launcher = Get-GpuPackageFile $stage 'oxidant-*.cmd'
$model = & (Join-Path $PSScriptRoot 'Get-ModelLockFile.ps1') -Suffix '.onnx'
foreach ($part in "resources/models/$model", 'onnxruntime.dll', 'lib/gstreamer-1.0') {
  if (-not (Test-Path -LiteralPath (Join-Path $stage $part))) { throw "The package has no $part." }
}

# The launcher chooses its GPU, model and ONNX Runtime itself, so no setting of the host reaches it.
function Invoke-PackagedLauncher {
  param([Parameter(Mandatory)][string]$Refusal, [Parameter(Mandatory)][string[]]$Arguments, [hashtable]$Setting = @{})
  $environment = @{ KATAGLYPHIS_ORT_DEVICE = $null; KATAGLYPHIS_ONNX_MODEL = $null; KATAGLYPHIS_ONNX_BACKEND = $null; ORT_DYLIB_PATH = $null }
  foreach ($name in $Setting.Keys) { $environment[$name] = $Setting[$name] }
  Invoke-WithProcessEnvironment -Environment $environment -ScriptBlock {
    & $launcher @Arguments
    if ($LASTEXITCODE -ne 0) { throw $Refusal }
  }
}

if (-not $env:GPU_EVIDENCE_DIR) {
  $cpu = @{ KATAGLYPHIS_ORT_DEVICE = 'cpu' }
  Invoke-PackagedLauncher 'The package cannot run its model on the CPU.' 'onnx-check' $cpu
  Invoke-PackagedLauncher 'The package cannot run its media pipeline.' 'media-check' $cpu
  return
}

Assert-GpuAdapter
$adapter = if ($env:GPU_PROVIDER -eq 'directml') { @{ KATAGLYPHIS_DIRECTML_DEVICE_ID = $env:GPU_DEVICE_INDEX } } else { @{} }
Invoke-PackagedLauncher 'The package cannot run its model on the GPU.' @('onnx-check', '--profile', (Join-Path $env:GPU_EVIDENCE_DIR 'onnx-profile')) $adapter
Assert-GpuProfile 'onnx-profile'
Invoke-GpuCheckPython 'The package does not detect the same on the GPU as on the CPU.' @(
  (Join-Path $PSScriptRoot 'check_gpu_detector_parity.py'), $stage, '--device', $env:GPU_PROVIDER, '--directml-index', $env:GPU_DEVICE_INDEX)

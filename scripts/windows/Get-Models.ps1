#requires -Version 7.0
# Puts every file resources\models\models.lock (-Meaning: resources\models\meaning.lock, -Scenes: resources\scenes\scenes.lock, -Frames: crates\inference\tests\frames\frames.lock, -DetectorM: crates\inference\models\detector-m.lock) names into -Destination, checked by SHA-256, through a cache: the hub's fetcher.
[CmdletBinding()]
param(
  # Default: the lock's own directory, where the app and the packaging steps look.
  [string]$Destination,
  [string]$Lock = (Join-Path $PSScriptRoot '..\..\resources\models\models.lock'),
  # Each file is an archive unpacking to <name>\, as llm.lock's GenAI model directories are.
  [switch]$Extract,
  # The model for the search by meaning, unpacked into target\llm-models, outside resources\, which Build-Windows.ps1 bundles.
  [switch]$Meaning,
  # The WebGPU viewer's scenes, unpacked beside scenes.lock; never part of a package.
  [switch]$Scenes,
  # The labelled photos the detector is measured on, unpacked beside frames.lock, outside resources\, which Build-Windows.ps1 bundles.
  [switch]$Frames,
  # The larger detector, put beside detector-m.lock, outside resources\ too: packages keep the default model alone.
  [switch]$DetectorM,
  # Also the -dml rows: Qwen3's ~526 MB DirectML archive is for the per-accelerator run and GPU receipts only.
  [switch]$IncludeDirectML
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

. (Join-Path $PSScriptRoot 'Resolve-BuildModule.ps1')
Import-Module (Resolve-BuildModule -Name 'WindowsDataLock.Common')

# The fetcher's --only arguments that leave out the lock's -dml rows; none when it has none, '' when it has nothing else.
function Get-OnlyNonDirectML {
  param([string]$LockPath, [switch]$Archives)
  $names = @(Get-DataLockFile -Lock $LockPath)
  $kept = @($names -notmatch '-dml\.')
  if ($kept.Count -eq $names.Count) { return }
  if (-not $kept.Count) { return '' }
  foreach ($name in $kept) { '--only'; $(if ($Archives) { $name -replace '\.(tar\.xz|tar\.gz|tgz)$', '' } else { $name }) }
}

$fetcher = Join-Path $PSScriptRoot '..\..\third_party\ANTfrastructure\linux\scripts\lib\fetch-data-lock.py'
if (-not (Test-Path -LiteralPath $fetcher -PathType Leaf)) {
  throw "No hub fetcher at ${fetcher}: git submodule update --init third_party/ANTfrastructure"
}
if ($Meaning) {
  $Lock = Join-Path $PSScriptRoot '..\..\resources\models\meaning.lock'
  $Extract = $true
  if (-not $Destination) { $Destination = Join-Path $PSScriptRoot '..\..\target\llm-models' }
}
if ($Scenes) {
  $Lock = Join-Path $PSScriptRoot '..\..\resources\scenes\scenes.lock'
  $Extract = $true
}
if ($Frames) {
  $Lock = Join-Path $PSScriptRoot '..\..\crates\inference\tests\frames\frames.lock'
  $Extract = $true
}
if ($DetectorM) { $Lock = Join-Path $PSScriptRoot '..\..\crates\inference\models\detector-m.lock' }
$fetchArgs = @('-I', $fetcher, '--lock', $Lock)
if ($Destination) { $fetchArgs += @('--dest', $Destination) }
if ($Extract) { $fetchArgs += '--extract' }
if (-not $IncludeDirectML) {
  $only = @(Get-OnlyNonDirectML -LockPath $Lock -Archives:$Extract)
  if ($only.Count -eq 1 -and $only[0] -eq '') {
    Write-Host "Nothing to fetch from ${Lock}: its rows are all -dml (-IncludeDirectML fetches them)"
    return
  }
  $fetchArgs += $only
}
# Out-Host, so a caller that discards the pipeline still shows what was fetched.
& python @fetchArgs | Out-Host
if ($LASTEXITCODE -ne 0) { throw "fetch-data-lock.py exited $LASTEXITCODE for $Lock" }

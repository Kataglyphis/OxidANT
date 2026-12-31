#requires -Version 7.0
# Runs on the host the test binaries target\host-tests\tests.json lists, which servercore cannot load.
[CmdletBinding()]
param(
  # The container's workspace path, which test binaries embed via CARGO_MANIFEST_DIR for fixtures.
  [string]$ContainerRoot = 'C:\ws',
  # Every -Parts-th program of each driver, from the -Part-th on, counted from 0 as a job matrix counts; by default all.
  [ValidateRange(0, 99)][int]$Part = 0,
  [ValidateRange(1, 100)][int]$Parts = 1
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($Part -ge $Parts) { throw "Part $Part of $Parts does not exist: the parts count from 0." }

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$manifest = Join-Path $repoRoot 'target\host-tests\tests.json'
if (-not (Test-Path -LiteralPath $manifest -PathType Leaf)) {
  throw 'No target\host-tests\tests.json: Invoke-DebugTests.ps1 must run first, in the container.'
}

# A junction needs no admin; an existing path leading elsewhere is refused, never replaced.
if ($ContainerRoot -and ($ContainerRoot.TrimEnd('\') -ne $repoRoot.TrimEnd('\'))) {
  $existing = Get-Item -LiteralPath $ContainerRoot -Force -ErrorAction SilentlyContinue
  if (-not $existing) {
    $null = New-Item -ItemType Junction -Path $ContainerRoot -Target $repoRoot
    Write-Host "Linked $ContainerRoot -> $repoRoot (the test binaries' compile-time paths)"
  } elseif ($existing.LinkType -ne 'Junction' -or (@($existing.Target)[0].TrimEnd('\') -ne $repoRoot.TrimEnd('\'))) {
    throw "$ContainerRoot exists and is not a junction to $repoRoot; the test binaries' compile-time paths would read another tree."
  }
}

# DirectX through WARP: the programs that draw, trace no rays and end there within minutes (docs/ci.md). Every other one runs on lavapipe.
$onWarp = @(
  'clouds', 'depth_ties', 'forward_ambient', 'fxaa', 'gpu_timing', 'ibl', 'indirect_draws', 'lod_pipeline', 'mirrored', 'obj_glb', 'occlusion'
  'punctual_shadows', 'render_scale', 'samplers', 'scene_controls', 'shadow_controls', 'skinned_bounds', 'specular_aa'
  'texture_limits', 'texture_streaming', 'tonemappers'
)
$entries = @(Get-Content -Raw -LiteralPath $manifest | ConvertFrom-Json)
# Cargo names a test program <target>-<16 hex digits>.exe; both separators, as the Pester suite runs on Linux too.
$programOf = { param($entry) (($entry.exe -split '[\\/]')[-1]) -replace '-[0-9a-f]{16}\.exe$' }
$warp = @($entries | Where-Object { (& $programOf $_) -in $onWarp })
$lavapipe = @($entries | Where-Object { (& $programOf $_) -notin $onWarp })
$missing = @($onWarp | Where-Object { $_ -notin @($warp | ForEach-Object { & $programOf $_ }) })
if ($missing) { throw "Listed for WARP, but not built: $($missing -join ', '). Take them off the list in Invoke-HostTests.ps1." }
# A shader reload compiles every pipeline again, minutes at a time through FXC, so lavapipe takes each test named after one.
foreach ($entry in $warp) {
  $reload = $entry.PSObject.Copy()
  $reload.args = @($entry.args) + 'reload'
  $lavapipe += $reload
  # One at a time: WARP and its shader converter fault when several devices work at once.
  $entry.args = @($entry.args) + '--test-threads=1', '--skip', 'reload'
}

function Select-Part([object[]]$All) { for ($at = $Part; $at -lt $All.Count; $at += $Parts) { $All[$at] } }
$warp = @(Select-Part $warp)
$lavapipe = @(Select-Part $lavapipe)

# The arm64 lane's runner too, so both Windows lanes count passes, failures and self-skips the same way.
$hubScripts = Join-Path $repoRoot 'third_party\ANTfrastructure\windows\scripts'
$runner = Join-Path $hubScripts 'build\Invoke-StagedTests.ps1'
function Invoke-RendererTest([string]$Driver, [string]$Backend, [object[]]$Entries) {
  $list = Join-Path (Split-Path -Parent $manifest) "tests-$Driver.json"
  ConvertTo-Json -InputObject $Entries -Depth 4 | Set-Content -LiteralPath $list -Encoding utf8NoBOM
  Write-Host "==> $($Entries.Count) renderer test programs on $Driver"
  $env:WGPU_BACKEND = $Backend
  try {
    # -AssertVerdict throws after the counts line when a test failed or none passed.
    & $runner -Manifest $list -AssertVerdict | Out-Host
  } catch {
    Write-Host "::error::renderer tests on ${Driver}: $($_.Exception.Message)"
    return "${Driver}: $($_.Exception.Message)"
  }
}

$before = @{ PATH = $env:PATH; WGPU_BACKEND = $env:WGPU_BACKEND }
try {
  $failures = @(Invoke-RendererTest -Driver 'warp' -Backend 'dx12' -Entries $warp)
  $tools = & (Join-Path $hubScripts 'host\Install-LavapipeHost.ps1')
  $env:PATH = "$($tools.LoaderDir)$([IO.Path]::PathSeparator)$env:PATH"
  $failures += @(Invoke-RendererTest -Driver 'lavapipe' -Backend 'vulkan' -Entries $lavapipe)
} finally {
  foreach ($name in $before.Keys) { Set-Item -LiteralPath "env:$name" -Value $before[$name] }
}
# Both drivers run before the verdict, so one night shows every failure.
if ($failures) { throw ($failures -join [Environment]::NewLine) }

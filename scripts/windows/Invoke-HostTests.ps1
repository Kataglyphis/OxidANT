#requires -Version 7.0
# Runs on the host the test binaries target\host-tests\tests.json lists, which servercore cannot load.
[CmdletBinding()]
param(
  # The container's workspace path, which test binaries embed via CARGO_MANIFEST_DIR for fixtures.
  [string]$ContainerRoot = 'C:\ws',
  # One of -Parts parts that take about equally long, counted from 0 as a job matrix counts; by default every program.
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

# Seconds the long programs took on a runner (2027-01-01); any other counts as 20. An old number costs balance, never a test.
$longOnWarp = @{ gpu_timing = 283; clouds = 217; occlusion = 196; texture_streaming = 151; skinned_bounds = 121; lod_pipeline = 108 }
$longOnLavapipe = @{
  temporal = 1360; glass_shadows = 969; transmission = 543; feature_matrix = 513; traced_blend = 327; scene_edits = 283; traced_emitters = 269
  sky_visibility = 253; traced_modes = 253; layered_materials = 233; traced_occlusion = 233; headless = 219; debug_view = 188; deferred = 171
  kataglyphis_webgpu_renderer = 165; traced_lights = 155; ambient_occlusion = 153; ray_cones = 144; particles = 138; post_reload = 136; animation = 106
}
$load = [int[]]::new($Parts)
# The longest program first, each to the part with the least to do; what comes back keeps the manifest's order.
function Select-Part([object[]]$All, [hashtable]$Long) {
  $seconds = @($All | ForEach-Object { $Long[(& $programOf $_)] ?? 20 })
  $mine = foreach ($at in 0..($All.Count - 1) | Sort-Object -Stable -Descending { $seconds[$_] }) {
    $to = [array]::IndexOf($load, [int]($load | Measure-Object -Minimum).Minimum)
    $load[$to] += $seconds[$at]
    if ($to -eq $Part) { $at }
  }
  $All[@($mine | Sort-Object)]
}
$warp = @(Select-Part $warp $longOnWarp)
$lavapipe = @(Select-Part $lavapipe $longOnLavapipe)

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

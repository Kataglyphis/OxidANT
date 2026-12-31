#requires -Version 7.0
# The x64 lane's tests in the container; the renderer's are only built here, for Invoke-HostTests.ps1 to run.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
Set-Location $repoRoot

# Without the model the real-model tests pass by skipping; 0 opts out.
if (-not $env:KATAGLYPHIS_REQUIRE_MODEL) { $env:KATAGLYPHIS_REQUIRE_MODEL = '1' }
# The image carries the chain GenAI, so the text suites, the schema refusal included, must load it rather than skip.
if (-not $env:KATAGLYPHIS_REQUIRE_GENAI) { $env:KATAGLYPHIS_REQUIRE_GENAI = '1' }
& (Join-Path $PSScriptRoot 'Get-Models.ps1')
& (Join-Path $PSScriptRoot 'Get-Models.ps1') -Frames
# Outside resources\, which Build-Windows.ps1 bundles; with -dml, since the text contract replays that export too.
$llmModels = Join-Path $repoRoot 'target\llm-models'
& (Join-Path $PSScriptRoot 'Get-Models.ps1') -Lock (Join-Path $repoRoot 'resources\models\llm.lock') -Destination $llmModels -Extract -IncludeDirectML
$env:KATAGLYPHIS_LLM_MODELS = $llmModels

Write-Host '==> Workspace tests, the WebGPU renderer excluded'
& cargo test --workspace --locked --exclude kataglyphis_webgpu_renderer
if ($LASTEXITCODE -ne 0) {
  throw "Workspace tests failed with exit code $LASTEXITCODE."
}

# Built here, run by Invoke-HostTests.ps1: servercore lacks the opengl32.dll wgpu imports at load.
Write-Host '==> WebGPU renderer tests: build here, run on the host'
$messages = & cargo test --locked --package kataglyphis_webgpu_renderer --lib --tests --no-run --message-format=json
if ($LASTEXITCODE -ne 0) {
  throw "Building the WebGPU renderer tests failed with exit code $LASTEXITCODE."
}
# Filter on `reason` first: only compiler-artifact messages carry the fields strict mode reads.
$executables = @($messages | Where-Object { $_ -match '^\s*\{' } | ForEach-Object { $_ | ConvertFrom-Json } |
    Where-Object { $_.reason -eq 'compiler-artifact' } |
    Where-Object { $_.profile.test -and $_.executable } | ForEach-Object executable | Select-Object -Unique)
# The lib, one binary per tests\*.rs and one per `test = true` example, so a target cargo stopped building cannot drop out unseen.
$expected = 1 + @(Get-ChildItem -LiteralPath (Join-Path $repoRoot 'crates\webgpu_renderer\tests') -Filter '*.rs' -File).Count + @(Select-String -LiteralPath (Join-Path $repoRoot 'crates\webgpu_renderer\Cargo.toml') -Pattern '^\s*test\s*=\s*true\s*$').Count
if ($executables.Count -ne $expected) {
  throw "Expected $expected WebGPU renderer test executables (the lib, one per tests\*.rs, one per test example); cargo reported $($executables.Count)."
}

# Invoke-HostTests.ps1 splits this manifest by driver on the host, and the hub's Invoke-StagedTests.ps1 runs both halves.
$hostTestsDir = Join-Path $repoRoot 'target\host-tests'
if (Test-Path -LiteralPath $hostTestsDir) { Remove-Item -LiteralPath $hostTestsDir -Recurse -Force }
$null = New-Item -ItemType Directory -Force -Path $hostTestsDir
$entries = foreach ($exe in $executables) {
  # Beside the manifest, so this folder alone takes the tests to other runners (windows-x64.yml).
  Copy-Item -LiteralPath $exe -Destination $hostTestsDir
  [pscustomobject][ordered]@{
    exe = Split-Path -Leaf $exe
    kind = 'cargo'
    args = @('--nocapture')
    skip_pattern = '^SKIP: no GPU adapter'
    # WARP and its shader converter fault now and then; a second crash is this repository's to explain (docs/ci.md).
    rerun_on_fault = @('d3d10warp.dll', 'dxilconv.dll')
  }
}
ConvertTo-Json -InputObject @($entries) -Depth 4 | Set-Content -LiteralPath (Join-Path $hostTestsDir 'tests.json') -Encoding utf8NoBOM
Write-Host "    recorded $($executables.Count) test executables for the host in target\host-tests\tests.json"

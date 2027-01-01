#requires -Version 7.0
# Fetches every model the workspace tests load and names their directory to them; a missing one then fails a test instead of skipping it.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
# Without the model the real-model tests pass by skipping; 0 opts out.
if (-not $env:KATAGLYPHIS_REQUIRE_MODEL) { $env:KATAGLYPHIS_REQUIRE_MODEL = '1' }
$getModels = Join-Path $PSScriptRoot 'Get-Models.ps1'
& $getModels
& $getModels -Frames
# Outside resources\, which Build-Windows.ps1 bundles; with -dml, since the text contract replays that export too.
$llmModels = Join-Path $repoRoot 'target\llm-models'
& $getModels -Lock (Join-Path $repoRoot 'resources\models\llm.lock') -Destination $llmModels -Extract -IncludeDirectML
& $getModels -Meaning -Destination $llmModels
$env:KATAGLYPHIS_LLM_MODELS = $llmModels

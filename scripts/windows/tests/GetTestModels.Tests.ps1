#requires -Version 7.0

# Get-TestModels.ps1 beside a stand-in for Get-Models.ps1 that writes down how it was called.
Describe 'Get-TestModels.ps1' {
  BeforeAll {
    $scripts = New-Item -ItemType Directory -Force -Path (Join-Path $TestDrive 'scripts/windows')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../Get-TestModels.ps1') -Destination $scripts
    Set-Content -LiteralPath (Join-Path $scripts 'Get-Models.ps1') -Encoding utf8NoBOM -Value @'
param([string]$Lock, [string]$Destination, [switch]$Extract, [switch]$Meaning, [switch]$Frames, [switch]$IncludeDirectML)
$call = "frames=$Frames meaning=$Meaning dml=$IncludeDirectML extract=$Extract lock=$(($Lock -split '[\\/]')[-1]) to=$(($Destination -split '[\\/]')[-1])"
Add-Content -LiteralPath (Join-Path $PSScriptRoot 'calls.txt') -Value $call
'@
    $script:before = $env:KATAGLYPHIS_LLM_MODELS, $env:KATAGLYPHIS_REQUIRE_MODEL
    $env:KATAGLYPHIS_LLM_MODELS, $env:KATAGLYPHIS_REQUIRE_MODEL = $null, $null
    & (Join-Path $scripts 'Get-TestModels.ps1')
    $script:calls = Get-Content -LiteralPath (Join-Path $scripts 'calls.txt')
  }
  AfterAll { $env:KATAGLYPHIS_LLM_MODELS, $env:KATAGLYPHIS_REQUIRE_MODEL = $before }

  It 'fetches the detector, the photos, the language models with -dml and the model for meaning' {
    $calls | Should -Be @(
      'frames=False meaning=False dml=False extract=False lock= to='
      'frames=True meaning=False dml=False extract=False lock= to='
      'frames=False meaning=False dml=True extract=True lock=llm.lock to=llm-models'
      'frames=False meaning=True dml=False extract=False lock= to=llm-models'
    )
  }
  It 'names the models to the tests, and a missing one fails them' {
    $env:KATAGLYPHIS_LLM_MODELS | Should -Match 'target[\\/]llm-models$'
    $env:KATAGLYPHIS_REQUIRE_MODEL | Should -Be '1'
  }
}

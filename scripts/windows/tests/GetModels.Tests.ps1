#requires -Version 7.0

# Get-Models.ps1 in a copied tree with a stub fetcher, python mocked: which rows reach the fetcher.
Describe 'Get-Models.ps1 leaves -dml rows to -IncludeDirectML' {
  BeforeAll {
    $script:root = Join-Path $TestDrive 'repo'
    $scripts = New-Item -ItemType Directory -Force -Path (Join-Path $root 'scripts/windows')
    Copy-Item -Path (Join-Path $PSScriptRoot '../*') -Include 'Get-Models.ps1', 'Get-TestModels.ps1', 'Resolve-BuildModule.ps1' -Destination $scripts
    $modules = New-Item -ItemType Directory -Force -Path (Join-Path $root 'third_party/ANTfrastructure/windows/scripts/modules')
    $hub = if ($env:ANTFRASTRUCTURE_DIR) { $env:ANTFRASTRUCTURE_DIR } else { Join-Path $PSScriptRoot '../../../third_party/ANTfrastructure' }
    Copy-Item -LiteralPath (Join-Path $hub 'windows/scripts/modules/WindowsDataLock.Common.psm1') -Destination $modules
    $hubLib = New-Item -ItemType Directory -Force -Path (Join-Path $root 'third_party/ANTfrastructure/linux/scripts/lib')
    Set-Content -LiteralPath (Join-Path $hubLib 'fetch-data-lock.py') -Value '' -Encoding utf8NoBOM
    $script:getModels = Join-Path $scripts 'Get-Models.ps1'
    $script:realLock = Join-Path $PSScriptRoot '../../../resources/models/llm.lock'
    $sha = 'a' * 64
    $script:dmlOnly = Join-Path $TestDrive 'dml-only.lock'
    Set-Content -LiteralPath $dmlOnly -Value "# header`n$sha  big-dml.tar.xz  https://example.invalid/big-dml.tar.xz" -Encoding utf8NoBOM
    $script:plain = Join-Path $TestDrive 'plain.lock'
    Set-Content -LiteralPath $plain -Value "$sha  model.onnx  https://example.invalid/model.onnx" -Encoding utf8NoBOM
  }
  BeforeEach { Mock python { $global:LASTEXITCODE = 0 } }

  It 'names every llm.lock archive but the -dml one by default' {
    & $getModels -Lock $realLock -Destination (Join-Path $TestDrive 'out') -Extract
    Should -Invoke python -Times 1 -Exactly -ParameterFilter {
      $joined = $args -join ' '
      $args -contains '--extract' -and $joined -match '--only smollm2_135m_instruct-cpu' -and
        $joined -match '--only qwen3_0_6b-cpu' -and $joined -notmatch '-dml'
    }
  }
  It 'passes no --only with -IncludeDirectML, so the fetcher takes every row' {
    & $getModels -Lock $realLock -Destination (Join-Path $TestDrive 'out') -Extract -IncludeDirectML
    Should -Invoke python -Times 1 -Exactly -ParameterFilter { $args -contains '--extract' -and $args -notcontains '--only' }
  }
  It 'passes no --only for a lock without -dml rows' {
    & $getModels -Lock $plain -Destination (Join-Path $TestDrive 'out')
    Should -Invoke python -Times 1 -Exactly -ParameterFilter { $args -contains '--lock' -and $args -notcontains '--only' }
  }
  It 'unpacks the model for meaning from meaning.lock outside resources with -Meaning' {
    $meaningLock = Join-Path $root 'resources/models/meaning.lock'
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $meaningLock) | Out-Null
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../../../resources/models/meaning.lock') -Destination $meaningLock
    & $getModels -Meaning
    Should -Invoke python -Times 1 -Exactly -ParameterFilter {
      $joined = $args -join ' '
      $args -contains '--extract' -and $args -notcontains '--only' -and $joined -match 'models[\\/]meaning\.lock' -and
        $joined -match '--dest \S*target[\\/]llm-models'
    }
  }
  It 'fetches all four locks for the tests and names the language models and the one for meaning to them' {
    foreach ($lock in 'resources/models/models.lock', 'resources/models/llm.lock', 'resources/models/meaning.lock', 'crates/inference/tests/frames/frames.lock') {
      $copy = Join-Path $root $lock
      New-Item -ItemType Directory -Force -Path (Split-Path -Parent $copy) | Out-Null
      Copy-Item -LiteralPath (Join-Path $PSScriptRoot "../../../$lock") -Destination $copy
    }
    $before = $env:KATAGLYPHIS_LLM_MODELS, $env:KATAGLYPHIS_REQUIRE_MODEL
    try {
      $env:KATAGLYPHIS_LLM_MODELS, $env:KATAGLYPHIS_REQUIRE_MODEL = $null, $null
      & (Join-Path $root 'scripts/windows/Get-TestModels.ps1')
      $env:KATAGLYPHIS_LLM_MODELS | Should -Match 'target[\\/]llm-models$'
      $env:KATAGLYPHIS_REQUIRE_MODEL | Should -Be '1'
    } finally {
      $env:KATAGLYPHIS_LLM_MODELS, $env:KATAGLYPHIS_REQUIRE_MODEL = $before
    }
    Should -Invoke python -Times 4 -Exactly
    foreach ($lock in 'llm', 'meaning') {
      Should -Invoke python -Times 1 -Exactly -ParameterFilter {
        ($args -join ' ') -match "models[\\/]$lock\.lock --dest \S*target[\\/]llm-models" -and $args -notcontains '--only'
      }
    }
  }
  It 'takes the photos from frames.lock and unpacks them with -Frames' {
    $framesLock = Join-Path $root 'crates/inference/tests/frames/frames.lock'
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $framesLock) | Out-Null
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../../../crates/inference/tests/frames/frames.lock') -Destination $framesLock
    & $getModels -Frames
    Should -Invoke python -Times 1 -Exactly -ParameterFilter {
      $args -contains '--extract' -and $args -notcontains '--only' -and ($args -join ' ') -match 'frames[\\/]frames\.lock'
    }
  }
  It 'takes the larger detector from detector-m.lock as plain files with -DetectorM' {
    $detectorLock = Join-Path $root 'crates/inference/models/detector-m.lock'
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $detectorLock) | Out-Null
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../../../crates/inference/models/detector-m.lock') -Destination $detectorLock
    & $getModels -DetectorM
    Should -Invoke python -Times 1 -Exactly -ParameterFilter {
      $args -notcontains '--extract' -and $args -notcontains '--only' -and ($args -join ' ') -match 'models[\\/]detector-m\.lock'
    }
  }
  It 'fetches nothing from a lock of only -dml rows' {
    & $getModels -Lock $dmlOnly -Destination (Join-Path $TestDrive 'out') -Extract
    Should -Invoke python -Times 0 -Exactly
  }
}

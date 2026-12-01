#requires -Version 7.0

# Get-Models.ps1 in a copied tree with a stub fetcher, python mocked: which rows reach the fetcher.
Describe 'Get-Models.ps1 leaves -dml rows to -IncludeDirectML' {
  BeforeAll {
    $root = Join-Path $TestDrive 'repo'
    $scripts = New-Item -ItemType Directory -Force -Path (Join-Path $root 'scripts/windows')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot '../Get-Models.ps1') -Destination $scripts
    $hubLib = New-Item -ItemType Directory -Force -Path (Join-Path $root 'third_party/ANTfrastructure/linux/scripts/lib')
    Set-Content -LiteralPath (Join-Path $hubLib 'fetch-data-lock.py') -Value '' -Encoding utf8NoBOM
    $getModels = Join-Path $scripts 'Get-Models.ps1'
    $realLock = Join-Path $PSScriptRoot '../../../resources/models/llm.lock'
    $sha = 'a' * 64
    $dmlOnly = Join-Path $TestDrive 'dml-only.lock'
    Set-Content -LiteralPath $dmlOnly -Value "# header`n$sha  big-dml.tar.xz  https://example.invalid/big-dml.tar.xz" -Encoding utf8NoBOM
    $plain = Join-Path $TestDrive 'plain.lock'
    Set-Content -LiteralPath $plain -Value "$sha  model.onnx  https://example.invalid/model.onnx" -Encoding utf8NoBOM
  }
  AfterAll { Remove-Variable -Name GetModelsTestFetched -Scope Global -ErrorAction SilentlyContinue }
  BeforeEach {
    $global:GetModelsTestFetched = $null
    # Global: a mock's body does not run in this file's script scope.
    Mock python { $global:GetModelsTestFetched = @($args); $global:LASTEXITCODE = 0 }
  }

  It 'names every llm.lock archive but the -dml one by default' {
    & $getModels -Lock $realLock -Destination (Join-Path $TestDrive 'out') -Extract
    $joined = $global:GetModelsTestFetched -join ' '
    $global:GetModelsTestFetched | Should -Contain '--extract'
    $joined | Should -Match '--only smollm2_135m_instruct-cpu'
    $joined | Should -Match '--only qwen3_0_6b-cpu'
    $joined | Should -Not -Match '-dml'
  }
  It 'passes no --only with -IncludeDirectML, so the fetcher takes every row' {
    & $getModels -Lock $realLock -Destination (Join-Path $TestDrive 'out') -Extract -IncludeDirectML
    $global:GetModelsTestFetched | Should -Contain '--extract'
    $global:GetModelsTestFetched | Should -Not -Contain '--only'
  }
  It 'passes no --only for a lock without -dml rows' {
    & $getModels -Lock $plain -Destination (Join-Path $TestDrive 'out')
    $global:GetModelsTestFetched | Should -Contain '--lock'
    $global:GetModelsTestFetched | Should -Not -Contain '--only'
  }
  It 'fetches nothing from a lock of only -dml rows' {
    & $getModels -Lock $dmlOnly -Destination (Join-Path $TestDrive 'out') -Extract
    Should -Invoke python -Times 0 -Exactly
  }
}

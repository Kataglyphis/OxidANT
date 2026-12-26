#requires -Version 7.0
# Runs the two functions that take plugins from the image, on a fake image; no DLL is real and nothing is built.

BeforeAll {
  $hub = Join-Path $PSScriptRoot '..\..\..\third_party\ANTfrastructure\windows\scripts'
  Import-Module (Join-Path $hub 'modules\WindowsMediaRuntime.Common.psm1') -ErrorAction Stop
  Import-Module (Join-Path $hub 'tests\TestHarness.psm1') -Function Get-ScriptFunctionDefinition, Get-TestScriptAst, Get-TestAstFunction, Invoke-WithEnv -ErrorAction Stop
  $script:config = (Import-PowerShellDataFile -Path (Join-Path $PSScriptRoot '..\Build-Windows.config.psd1')).Build
}

Describe 'GStreamer plugins from the image' {
  BeforeAll {
    $image = Join-Path $TestDrive 'image'
    $folder = New-Item -ItemType Directory -Force -Path (Join-Path $image 'lib\gstreamer-1.0')
    foreach ($name in $config.GStreamerPlugins + $config.TestGStreamerPlugins) { Set-Content -LiteralPath (Join-Path $folder "$name.dll") -Value $name }
    $script:fakeImage = @{ GSTREAMER_BIN = (Join-Path $image 'bin'); GSTREAMER_PLUGIN_DIR = $null }
    Mock -ModuleName WindowsMediaRuntime.Common -CommandName Assert-PeTargetMachine {}
  }

  It 'puts the config''s plugins beside the program and refuses another machine''s' {
    . (Get-ScriptFunctionDefinition -ScriptPath (Join-Path $PSScriptRoot '..\Build-Windows.ps1') -FunctionName Invoke-RuntimeStagingStep)
    function Invoke-BuildStep { param($Context, $StepName, [switch]$Critical, $Script) if ($StepName -eq 'Stage GStreamer Plugins') { & $Script } }
    function Get-PeImportNames { 'gstreamer-1.0-0.dll' }
    function Write-BuildLog {}
    $context = $null
    $binary = 'kataglyphis_cli'
    $layout = [pscustomobject]@{ ReleaseDir = (Join-Path $TestDrive 'release'); Arch = 'arm64' }
    $gstPlugins = $config.GStreamerPlugins
    # The function above reads them.
    $null = $binary, $gstPlugins
    Invoke-WithEnv $fakeImage { Invoke-RuntimeStagingStep }

    $staged = @(Get-ChildItem -LiteralPath (Join-Path $layout.ReleaseDir 'lib\gstreamer-1.0') -File | ForEach-Object BaseName | Sort-Object)
    $staged -join ',' | Should -BeExactly (@($config.GStreamerPlugins | Sort-Object) -join ',')
    Should -Invoke Assert-PeTargetMachine -ModuleName WindowsMediaRuntime.Common -ParameterFilter { $Arch -eq 'arm64' } -Times 1 -Exactly
  }

  It 'gives the cross tests the product''s plugins and their own, and refuses another machine''s' {
    # The body from the file, because the function finds the config through $PSScriptRoot.
    $ast = Get-TestScriptAst -ScriptPath (Join-Path $PSScriptRoot '..\Stage-CrossTests.ps1')
    $getPlugin = (Get-TestAstFunction -Ast $ast -Name 'Get-CrossTestPlugin').Body.GetScriptBlock()
    $files = @(Invoke-WithEnv $fakeImage { & $getPlugin -Arch arm64 })

    ($files | ForEach-Object { Split-Path $_ -LeafBase }) -join ',' | Should -BeExactly (($config.GStreamerPlugins + $config.TestGStreamerPlugins) -join ',')
    Should -Invoke Assert-PeTargetMachine -ModuleName WindowsMediaRuntime.Common -ParameterFilter { $Arch -eq 'arm64' } -Times 1 -Exactly
  }
}

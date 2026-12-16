#requires -Version 7.0
# This checks the setup's wiring and the MSI identity it shares; it runs neither makensis nor a setup.

BeforeAll {
    Import-Module (Join-Path $PSScriptRoot '..\..\..\third_party\ANTfrastructure\windows\scripts\tests\TestHarness.psm1') `
      -Function ConvertTo-TestScriptAst, Get-TestAstCommands, Get-TestAstFunction, Import-FunctionModule, Assert-Throws -ErrorAction Stop
    Import-Module (Join-Path $PSScriptRoot '..\..\..\third_party\ANTfrastructure\windows\scripts\modules\WindowsConfig.Common.psm1') -ErrorAction Stop
    Import-Module (Join-Path $PSScriptRoot 'PackageWiring.Fixture.psm1') -ErrorAction Stop
    # The setup table as key -> value source text.
    function Get-NsisSetupTable($Ast) {
      $assignment = Get-OneAssignment $Ast '$setup' 'Expected one $setup assignment'
      $table = $assignment.Right.Find({ param($node) $node -is [System.Management.Automation.Language.HashtableAst] }, $true)
      $map = @{}
      foreach ($pair in $table.KeyValuePairs) { $map[$pair.Item1.Extent.Text] = $pair.Item2.Extent.Text }
      return $map
    }
    function Get-SetupGateCall($Ast, [string]$Name) {
      return @(Get-TestAstCommands -Ast $Ast -Name $Name | Where-Object { $_.Extent.Text.Contains('$setupFile') })
    }
    # The commands named $Name inside the function $Function, in source order.
    function Get-FunctionCommands($Ast, [string]$Function, [string]$Name) {
      $commands = @(Get-TestAstFunction -Ast $Ast -Name $Function | ForEach-Object { Get-TestAstCommands -Ast $_ -Name $Name })
      return @($commands | Sort-Object { $_.Extent.StartOffset })
    }
}

Describe 'NSIS setup wiring' {
  BeforeAll {
      $script:repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
      $script:scriptPath = (Resolve-Path (Join-Path $PSScriptRoot '..\Build-Windows.ps1')).Path
      $script:ast = ConvertTo-TestScriptAst -Text (Get-Content -LiteralPath $script:scriptPath -Raw)
      $script:setup = Get-NsisSetupTable $script:ast
  }

  It 'starts gui from the setup, the MSI and the MSIX shortcut alike' {
    $script:setup['ShortcutArguments'] | Should -Be "'gui'"
    (Get-RepoXmlElement $script:repoRoot 'wix\main.wxs' 'Shortcut' 'ApplicationStartMenuShortcut').GetAttribute('Arguments') | Should -Be 'gui'
    $application = Get-RepoXmlElement $script:repoRoot 'packaging\msix\AppxManifest.template.xml' 'Application' 'App'
    $application.GetAttribute('Parameters', 'http://schemas.microsoft.com/appx/manifest/uap/windows10/10') | Should -Be 'gui'
  }

  It 'stops on an installed MSI through wix/main.wxs''s own UpgradeCode' {
    $script:setup['MsiUpgradeCode'] | Should -Be '$identity.UpgradeCode'
    # No Manufacturer: the MSIX publisher's display name stands in, for the MSI and the setup alike.
    $prelude = "param(`$wxs)`n`$config = @{ Msi = @{ WxsFile = `$wxs; ProductName = 'OxidANT'; OutputName = 'kataglyphis_cli' } }`n" +
      "`$workspacePath = '$script:repoRoot'; `$binary = 'kataglyphis_cli'; `$msixDisplayName = 'unused'; `$msixPublisherDisplayName = 'Kataglyphis'"
    $text = Get-Content -LiteralPath $script:scriptPath -Raw
    $null = Import-FunctionModule -Text $text -Dir $TestDrive -FunctionName 'Get-MsiIdentity' -Prelude $prelude -ArgumentList @('wix/main.wxs')
    $wixCode = (Get-RepoXmlElement $script:repoRoot 'wix\main.wxs' 'Package').GetAttribute('UpgradeCode')
    $identity = Get-MutMsiIdentity
    $identity.UpgradeCode | Should -Be "{$($wixCode.Trim('{}').ToUpperInvariant())}"
    $identity.Manufacturer | Should -Be 'Kataglyphis'
    $identity.ProductName | Should -Be 'OxidANT'

    $wxs = Join-Path $TestDrive 'no-code.wxs'
    Set-Content -LiteralPath $wxs -Value "<Wix xmlns='http://wixtoolset.org/schemas/v4/wxs'><Package Name='x' /></Wix>"
    $null = Import-FunctionModule -Text $text -Dir $TestDrive -FunctionName 'Get-MsiIdentity' -Prelude $prelude -ArgumentList @($wxs)
    Assert-Throws -Body { Get-MutMsiIdentity } -MessagePattern 'names no Package UpgradeCode'
  }

  It 'signs with the per-build certificate, its password only in the environment' {
    $script:setup['SignPfx'] | Should -Be '$signing.Pfx'
    (Get-PackageBinding -Ast $script:ast -Name 'Invoke-NsisPackage').Setup | Should -Be '$setup'
    $step = @(Get-TestAstFunction -Ast $script:ast -Name 'Invoke-NsisPackagingStep')[0]
    $try = @($step.FindAll({ param($node) $node -is [System.Management.Automation.Language.TryStatementAst] }, $true))
    $try.Count | Should -Be 1
    $try[0].Finally.Extent.Text.Contains('$env:MSIX_PFX_PASSWORD = $savedPassword') | Should -Be $true
    $try[0].Finally.Extent.Text.Contains('Remove-Item -LiteralPath $signing.Pfx') | Should -Be $true
  }

  It 'grades the written setup with the licence, ONNX Runtime and MSVC runtime gates' {
    (Get-SetupGateCall $script:ast 'Invoke-BuildExternal').Count | Should -Be 1
    (Get-SetupGateCall $script:ast 'Assert-PayloadOrtLicenses').Count | Should -Be 1
    (Get-SetupGateCall $script:ast 'Assert-PackageMsvcRuntimeNotice').Count | Should -Be 1
    $script:setup['PayloadDir'] | Should -Be '$payloadDir'
    $script:setup['OutFile'].Contains('packages\') | Should -Be $true
  }

  It 'ships the MSVC runtime notice in the MSI and the MSIX, after their licence tree, and grades both' {
    foreach ($functionName in 'Invoke-MsiPackagingStep', 'Invoke-MsixPackagingStep') {
      $tree = @(Get-FunctionCommands $script:ast $functionName 'Add-ThirdPartyLicenses')
      $copy = @(Get-FunctionCommands $script:ast $functionName 'Copy-MsvcRuntimeNotice')
      $tree.Count | Should -Be 1
      $copy.Count | Should -Be 1
      $copy[0].Extent.StartOffset | Should -BeGreaterThan $tree[0].Extent.StartOffset
      (Get-FunctionCommands $script:ast $functionName 'Assert-PackageMsvcRuntimeNotice').Count | Should -Be 1
    }
  }

  It 'ships no setup from a GPU candidate' {
    $candidate = Get-Content -LiteralPath (Join-Path $PSScriptRoot '..\Build-GpuCandidate.ps1') -Raw
    $candidate.Contains('-SkipMsix -SkipMsi -SkipNsis') | Should -Be $true
  }
}

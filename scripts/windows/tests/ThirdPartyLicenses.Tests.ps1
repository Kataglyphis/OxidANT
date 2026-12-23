#requires -Version 7.0
# Runs the payload license helpers on synthetic trees with the real verifier; it does not build a package or inventory native DLLs.

BeforeAll {
    $script:repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
    $hub = Join-Path $script:repoRoot 'third_party\ANTfrastructure\windows\scripts'
    Import-Module (Join-Path $hub 'tests\TestHarness.psm1') -Function ConvertTo-TestScriptAst, Get-TestAstFunction -ErrorAction Stop
    Import-Module (Join-Path $hub 'tests\WindowsPackageArchive.Fixture.psm1') -ErrorAction Stop
    Import-Module (Join-Path $PSScriptRoot 'PackageWiring.Fixture.psm1') -ErrorAction Stop
    foreach ($name in 'WindowsScripts.Shared', 'WindowsMsiLicense.Common') { Import-Module (Join-Path $hub "modules\$name.psm1") -ErrorAction Stop }
    $buildScript = ConvertTo-TestScriptAst -Text (Get-Content -LiteralPath (Join-Path $PSScriptRoot '..\Build-Windows.ps1') -Raw)
    foreach ($name in 'Add-ThirdPartyLicenses', 'Assert-PayloadTexts') {
      $definition = @(Get-TestAstFunction -Ast $buildScript -Name $name)
      if ($definition.Count -ne 1) { throw "Build-Windows.ps1 must define $name once" }
      . ([scriptblock]::Create($definition[0].Extent.Text))
    }
    function Get-OrtChainWheelStore { 'C:\no-wheels' }
    function Copy-OrtWheelLicenses { param($OrtDll, $WheelDir, $Destination)
      $script:ortCall = "$OrtDll|$WheelDir"
      $folder = New-Item -ItemType Directory -Force -Path (Join-Path $Destination 'licenses\onnxruntime')
      [IO.File]::WriteAllText((Join-Path $folder 'LICENSE'), "ONNX Runtime terms`n")
      return $folder.FullName
    }
}

Describe 'Third-party licenses in Windows payloads' {
  BeforeAll {
      # The two settings of Build-Windows.ps1 that the check reads.
      $projectLicense = Join-Path $script:repoRoot 'LICENSE'
      $modelLicense = Join-Path $TestDrive 'model.LICENSE'
      [IO.File]::WriteAllText($modelLicense, "model terms`n")
      $script:cargo = Join-Path $TestDrive 'cargo-licenses'
      $cli = Join-Path $script:cargo 'kataglyphis_cli@3.0.0\workspace'
      $crate = Join-Path $script:cargo 'dpi@0.1.2\package'
      New-Item -ItemType Directory -Force -Path $cli, $crate | Out-Null
      Copy-Item -LiteralPath $projectLicense -Destination (Join-Path $cli 'LICENSE')
      [IO.File]::WriteAllText((Join-Path $crate 'LICENSE'), "Apache License`n")
      [IO.File]::WriteAllText((Join-Path $script:cargo 'manifest.json'), "{`"packages`": []}`n")
      function New-Payload([string]$Name) {
        $payload = Join-Path $TestDrive $Name
        New-Item -ItemType Directory -Force -Path (Join-Path $payload 'licenses\cargo\stale'), (Join-Path $payload 'resources\models') | Out-Null
        Copy-Item -LiteralPath $projectLicense -Destination $payload
        Copy-Item -LiteralPath $modelLicense -Destination (Join-Path $payload 'resources\models')
        return $payload
      }
  }
  # An expected verifier failure must not become the runner step's exit code.
  AfterEach { $global:LASTEXITCODE = 0 }

  It 'replaces the payload crate tree, and the staged payload passes' {
    $script:ortCall = ''
    $payload = New-Payload 'plain'
    $licenses = Add-ThirdPartyLicenses -Directory $payload -CargoLicenses $script:cargo
    $licenses | Should -Be (Join-Path $payload 'licenses')
    Test-Path -LiteralPath (Join-Path $licenses 'cargo\stale') | Should -Be $false
    $script:ortCall | Should -Be ''
    Assert-PayloadTexts -Path $payload -Licenses $licenses | Should -Match '^PASS'
  }

  It 'stages the matching wheel texts only when the payload ships the ORT DLL' {
    $payload = New-Payload 'with-ort'
    [IO.File]::WriteAllText((Join-Path $payload 'onnxruntime.dll'), 'MZ')
    $licenses = Add-ThirdPartyLicenses -Directory $payload -CargoLicenses $script:cargo
    $licenses | Should -Be (Join-Path $payload 'licenses')
    $script:ortCall | Should -Be "$(Join-Path $payload 'onnxruntime.dll')|C:\no-wheels"
  }

  It 'accepts a complete <Name> and refuses one without any of the texts' -ForEach @(@{ Name = 'app.zip' }, @{ Name = 'app.msix' }) {
    $payload = New-Payload "packed-$Name"
    [IO.File]::WriteAllText((Join-Path $payload 'onnxruntime.dll'), 'MZ')
    $licenses = Add-ThirdPartyLicenses -Directory $payload -CargoLicenses $script:cargo
    $package = Join-Path $TestDrive $Name
    # The archive stands in for the MSIX, whose part names percent-encode the '@' of a crate directory.
    $null = New-TestPackageArchive -Root $payload -Path $package
    Assert-PayloadTexts -Path $package -Licenses $licenses | Should -Match '^PASS'
    $texts = 'LICENSE', 'resources/models/model.LICENSE', 'licenses/onnxruntime/LICENSE', 'licenses/cargo/manifest.json',
      'licenses/cargo/kataglyphis_cli@3.0.0/workspace/LICENSE', 'licenses/cargo/dpi@0.1.2/package/LICENSE'
    foreach ($text in $texts) {
      $null = New-TestPackageArchive -Root $payload -Path $package -Drop $text
      { Assert-PayloadTexts -Path $package -Licenses $licenses 2>$null } | Should -Throw '*license verification failed*' -Because "$Name lacks $text"
    }
  }

  It 'looks an MSI up below the program folder of wix/main.wxs' {
    Mock Assert-PackageLicenses { }
    Assert-PayloadTexts -Path 'app.msi' -Licenses $script:cargo
    Should -Invoke Assert-PackageLicenses -Exactly 1 -ParameterFilter { $Path -eq 'app.msi' -and $MsiRoot -ceq 'APPLICATIONFOLDER' }
    (Get-RepoXmlElement $script:repoRoot 'wix\main.wxs' 'Directory' 'APPLICATIONFOLDER').ParentNode.GetAttribute('Id') | Should -Be 'ProgramFiles64Folder'
  }
}

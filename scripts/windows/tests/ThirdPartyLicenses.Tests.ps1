#requires -Version 7.0
# Runs the payload license helpers on synthetic trees with the real verifier and the real native inventory; it does not build a package.

BeforeAll {
    $script:repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
    $hub = Join-Path $script:repoRoot 'third_party\ANTfrastructure\windows\scripts'
    Import-Module (Join-Path $hub 'tests\TestHarness.psm1') -Function ConvertTo-TestScriptAst, Get-TestAstFunction -ErrorAction Stop
    Import-Module (Join-Path $hub 'tests\WindowsPackageArchive.Fixture.psm1') -ErrorAction Stop
    foreach ($name in 'WindowsScripts.Shared', 'WindowsMsiLicense.Common') { Import-Module (Join-Path $hub "modules\$name.psm1") -ErrorAction Stop }
    $buildScript = ConvertTo-TestScriptAst -Text (Get-Content -LiteralPath (Join-Path $PSScriptRoot '..\Build-Windows.ps1') -Raw)
    foreach ($name in 'Get-OrtDllVersion', 'Add-ThirdPartyLicenses', 'Assert-PayloadTexts') {
      $definition = @(Get-TestAstFunction -Ast $buildScript -Name $name)
      if ($definition.Count -ne 1) { throw "Build-Windows.ps1 must define $name once" }
      . ([scriptblock]::Create($definition[0].Extent.Text))
    }
    function Get-OrtChainWheelStore { 'C:\no-wheels' }
    function Copy-OrtWheelLicenses { param($OrtDll, $WheelDir, $Destination)
      $script:ortCall = "$OrtDll|$WheelDir"
      $folder = New-Item -ItemType Directory -Force -Path (Join-Path $Destination 'licenses\onnxruntime')
      foreach ($name in 'LICENSE', 'ThirdPartyNotices.txt') { [IO.File]::WriteAllText((Join-Path $folder $name), "ONNX Runtime terms`n") }
      return $folder.FullName
    }
    # The build's own runner writes to its log; here a failure has to carry the tool's words.
    function Invoke-BuildExternal { param($Context, $File, $Parameters)
      $words = & $File @Parameters 2>&1 | Out-String
      if ($LASTEXITCODE -ne 0) { throw "$File failed: $words" }
    }
}

Describe 'The version of the ORT DLL' {
  It 'is the one that the DLL states' -Skip:(-not $IsWindows) {
    Get-OrtDllVersion -Path (Join-Path $env:SystemRoot 'System32\kernel32.dll') | Should -Match '^v\d+(\.\d+)+$'
  }

  It 'is asked for, not guessed, where the DLL states none' {
    $silent = Join-Path $TestDrive 'silent.dll'
    [IO.File]::WriteAllText($silent, 'MZ')
    { Get-OrtDllVersion -Path $silent } | Should -Throw '*names no version*'
  }
}

Describe 'Third-party licenses in Windows payloads' {
  BeforeAll {
      # The fake DLLs state no version; 1.31.1 is older than the pinned recipe.
      Mock Get-OrtDllVersion { 'v1.31.1' }
      # The settings of Build-Windows.ps1 that the two functions read.
      $workspacePath = $script:repoRoot
      $context = $null
      $null = $workspacePath, $context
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
        Add-FakeBinary $payload 'kataglyphis_cli.exe'
        return $payload
      }
      function Add-FakeBinary([string]$Directory, [string[]]$Name) {
        foreach ($file in $Name) { [IO.File]::WriteAllText((Join-Path $Directory $file), 'MZ') }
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
    Add-FakeBinary $payload 'onnxruntime.dll'
    $licenses = Add-ThirdPartyLicenses -Directory $payload -CargoLicenses $script:cargo
    $licenses | Should -Be (Join-Path $payload 'licenses')
    $script:ortCall | Should -Be "$(Join-Path $payload 'onnxruntime.dll')|C:\no-wheels"
    $listed = (Get-Content -LiteralPath (Join-Path $licenses 'third-party-inventory.json') -Raw | ConvertFrom-Json).components
    ($listed | Where-Object id -EQ 'onnxruntime').version | Should -Be 'v1.31.1'
    # The wheel's own notices leave out what the hub's catalogue adds.
    Join-Path $licenses 'third-party\onnxruntime\pthreadpool\LICENSE' | Should -Exist
  }

  It 'lists each bundled library with its license, and refuses one that components.json does not name' {
    $payload = New-Payload 'native'
    $libraries = [ordered]@{
      'DirectML.dll' = 'LicenseRef-Microsoft-DirectML'; 'ffi-7.dll' = 'MIT'; 'glib-2.0-0.dll' = 'LGPL-2.1-or-later'
      'gstreamer-1.0-0.dll' = 'LGPL-2.0-or-later'; 'intl-8.dll' = 'LGPL-2.0-or-later'; 'vcruntime140.dll' = 'LicenseRef-Microsoft-VC-Redistributable'
      'z-1.dll' = 'Zlib'
    }
    Add-FakeBinary $payload @($libraries.Keys)
    $licenses = Add-ThirdPartyLicenses -Directory $payload -CargoLicenses $script:cargo
    $listed = (Get-Content -LiteralPath (Join-Path $licenses 'third-party-inventory.json') -Raw | ConvertFrom-Json).components
    foreach ($library in $libraries.Keys) {
      $component = @($listed | Where-Object { $_.files -contains $library })
      $component.Count | Should -Be 1 -Because $library
      $component[0].license | Should -Match "^$([regex]::Escape($libraries[$library]))"
      foreach ($text in $component[0].texts) { Join-Path $payload $text | Should -Exist }
      if ($component[0].license -match 'GPL-|MPL-') { $component[0].source | Should -Match "^https://.*$([regex]::Escape($component[0].version))" -Because $library }
    }
    Add-FakeBinary $payload 'unlisted-1.dll'
    { Add-ThirdPartyLicenses -Directory $payload -CargoLicenses $script:cargo } | Should -Throw '*unlisted-1.dll*'
  }

  It "keeps no answer of the hub's license catalogue in components.json" {
    $check = Join-Path $script:repoRoot 'third_party\ANTfrastructure\linux\scripts\verify_native_licenses.py'
    & python $check (Join-Path $script:repoRoot 'packaging\third-party\components.json') | Should -Match '^OK: '
  }

  It 'accepts a complete <Name> and refuses one without any of the texts' -ForEach @(@{ Name = 'app.zip' }, @{ Name = 'app.msix' }) {
    $payload = New-Payload "packed-$Name"
    Add-FakeBinary $payload 'onnxruntime.dll', 'glib-2.0-0.dll'
    $licenses = Add-ThirdPartyLicenses -Directory $payload -CargoLicenses $script:cargo
    $package = Join-Path $TestDrive $Name
    # The archive stands in for the MSIX, whose part names percent-encode the '@' of a crate directory.
    $null = New-TestPackageArchive -Root $payload -Path $package
    Assert-PayloadTexts -Path $package -Licenses $licenses | Should -Match '^PASS'
    $texts = 'LICENSE', 'resources/models/model.LICENSE', 'licenses/onnxruntime/LICENSE', 'licenses/cargo/manifest.json', 'licenses/THIRD-PARTY-NOTICES.txt', 'licenses/third-party/glib/LGPL-2.1.txt',
      'licenses/cargo/kataglyphis_cli@3.0.0/workspace/LICENSE', 'licenses/cargo/dpi@0.1.2/package/LICENSE'
    foreach ($text in $texts) {
      $null = New-TestPackageArchive -Root $payload -Path $package -Drop $text
      { Assert-PayloadTexts -Path $package -Licenses $licenses 2>$null } | Should -Throw '*license verification failed*' -Because "$Name lacks $text"
    }
  }

  It 'looks an MSI up below the folder the hub''s frame installs into' {
    Mock Assert-PackageLicenses { }
    Assert-PayloadTexts -Path 'app.msi' -Licenses $script:cargo
    Should -Invoke Assert-PackageLicenses -Exactly 1 -ParameterFilter { $Path -eq 'app.msi' -and $MsiRoot -ceq 'APPLICATIONFOLDER' }
  }
}

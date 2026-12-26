#requires -Version 7.0
# Checks which licence Build-Windows.ps1 gives the hub's MSI frame; it does not install a built MSI.

BeforeAll {
    Import-Module (Join-Path $PSScriptRoot '..\..\..\third_party\ANTfrastructure\windows\scripts\tests\TestHarness.psm1') `
      -Function Assert-Throws -ErrorAction Stop
    Import-Module (Join-Path $PSScriptRoot 'PackageWiring.Fixture.psm1') -ErrorAction Stop
}

Describe 'MSI project license source' {
  It 'installs the project license' {
    $source = Get-Content -LiteralPath (Join-Path $PSScriptRoot '..\Build-Windows.ps1') -Raw
    Assert-PackageGuard -Source $source -Kind msi
    $mutant = $source.Replace('-LicenseFile $projectLicense', '-LicenseFile $otherLicense')
    if ($mutant -eq $source) { throw 'license mutation did not apply' }
    Assert-Throws -Body { Assert-PackageGuard -Source $mutant -Kind msi } -MessagePattern 'project license'
  }
}

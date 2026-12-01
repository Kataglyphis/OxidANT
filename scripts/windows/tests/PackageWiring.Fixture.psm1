#requires -Version 7.0

# Shared AST selection keeps package wiring tests on the same parsed source.
Import-Module (Join-Path $PSScriptRoot '..\..\..\third_party\ANTfrastructure\windows\scripts\tests\TestHarness.psm1') `
  -Function ConvertTo-TestScriptAst, Get-TestAstCommands, Get-TestCommandArguments, Get-TestAstAssignment -ErrorAction Stop

function Get-PackageBinding {
  param($Ast, [string]$Name, [string]$Contains = '')
  $calls = @(Get-TestAstCommands -Ast $Ast -Name $Name | Where-Object { $_.Extent.Text.Contains($Contains) })
  if ($calls.Count -ne 1) { throw "Expected one $Name call containing '$Contains'" }
  return Get-TestCommandArguments -Command $calls[0]
}

# The source's one assignment to $Left; $Why is the error when there is none or several.
function Get-OneAssignment {
  param($Ast, [string]$Left, [string]$Why)
  $assignments = @(Get-TestAstAssignment -Ast $Ast -Left $Left)
  if ($assignments.Count -ne 1) { throw $Why }
  return $assignments[0]
}

function Assert-PackageGuard {
  param([string]$Source, [ValidateSet('msi', 'msix')][string]$Kind)
  $ast = ConvertTo-TestScriptAst -Text $Source
  if ($Kind -eq 'msix') {
    $why = 'MSIX must use the project logo without a fallback'
    if ((Get-OneAssignment $ast '$logoPath' $why).Extent.Text -ne '$logoPath = Join-Path $workspacePath ''images\logo.png''') { throw $why }
    $bindings = Get-PackageBinding -Ast $ast -Name 'Invoke-MsixPackage'
    if ($bindings.LogoPath -ne '$logoPath' -or $bindings.ContainsKey('GenerateTransparentLogos')) {
      throw 'MSIX must pass the project logo without transparent placeholders'
    }
    return
  }
  $generator = Get-PackageBinding -Ast $ast -Name 'Invoke-BuildExternal' -Contains '$licenseGenerator'
  if ($generator.File -ne "'cmake'" -or -not $generator.Parameters.Contains('-DLICENSE_INPUT=$projectLicense') -or
      -not $generator.Parameters.Contains('-DLICENSE_OUTPUT=$licenseRtf')) { throw 'MSI must generate RTF from the project license' }
  $package = Get-PackageBinding -Ast $ast -Name 'Invoke-MsiPackage'
  if ($package.LicenseFile -ne '$licenseRtf') { throw 'MSI must install the generated RTF' }
}

# The repository XML file's first element of that local name, with that Id when one is given, whatever its namespace.
function Get-RepoXmlElement {
  param([Parameter(Mandatory)][string]$RepoRoot, [Parameter(Mandatory)][string]$File, [Parameter(Mandatory)][string]$Element, [string]$Id = '')
  $document = [xml](Get-Content -LiteralPath (Join-Path $RepoRoot $File) -Raw)
  $match = if ($Id) { " and @Id='$Id'" } else { '' }
  return $document.SelectSingleNode("//*[local-name()='$Element'$match]")
}

Export-ModuleMember -Function Assert-PackageGuard, Get-RepoXmlElement, Get-OneAssignment, Get-PackageBinding

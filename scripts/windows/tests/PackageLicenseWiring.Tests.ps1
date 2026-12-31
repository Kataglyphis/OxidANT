#requires -Version 7.0
# This checks license wiring, not the contents of a built package.

BeforeAll {
    Import-Module (Join-Path $PSScriptRoot '..\..\..\third_party\ANTfrastructure\windows\scripts\tests\TestHarness.psm1') `
        -Function ConvertTo-TestScriptAst, Get-TestAstCommands, Get-TestCommandArguments -ErrorAction Stop
    function Get-PackageLicenseDestinations([string]$Source) {
        $ast = ConvertTo-TestScriptAst -Text $Source
        foreach ($call in @(Get-TestAstCommands -Ast $ast -Name 'Copy-PackageLicense')) {
            $bindings = Get-TestCommandArguments -Command $call
            if ($bindings.Path -ne '$projectLicense') { throw 'Unexpected project license source' }
            $bindings.Destination
        }
    }
    function Get-ThirdPartyLicenseCalls([string]$Source, [string]$Name) {
        @(Get-TestAstCommands -Ast (ConvertTo-TestScriptAst -Text $Source) -Name $Name)
    }
}

Describe 'Project license in Windows package payloads' {
    BeforeAll {
        $script:source = (Get-Content -LiteralPath (Join-Path $PSScriptRoot '..\Build-Windows.ps1') -Raw) -replace "`r`n", "`n"
        $script:destinations = @('$bundleDir', '$payload.Directory', '$msiPayload.Directory')
        function Assert-OnePerDestination([object[]]$Actual, [string[]]$Expected = $script:destinations) {
            $Actual.Count | Should -Be $Expected.Count
            foreach ($destination in $Expected) { @($Actual | Where-Object { $_ -eq $destination }).Count | Should -Be 1 }
        }
        function Assert-SourceHas([string]$Text) { $source.Contains($Text) | Should -Be $true }
    }

    It 'stages a project license for the bundle, MSIX, MSI and the program knowledge' {
        Assert-OnePerDestination @(Get-PackageLicenseDestinations $script:source) ($script:destinations + '$programDir')
    }

    It 'detects removing any package license call' {
        foreach ($destination in $script:destinations + '$programDir') {
            $call = 'Copy-PackageLicense -Path $projectLicense -Destination ' + $destination
            $mutant = $script:source.Replace($call, "Write-Output 'removed'")
            $mutant | Should -Not -Be $script:source
            @(Get-PackageLicenseDestinations $mutant).Count | Should -Be 3
        }
    }

    It 'compares the staged bundle and the finished MSIX, MSI and setup with the texts of their own payload' {
        $checks = @(Get-ThirdPartyLicenseCalls $script:source 'Assert-PayloadTexts' | Sort-Object { $_.Extent.StartOffset } | ForEach-Object {
                $bindings = Get-TestCommandArguments -Command $_
                "$($bindings.Path) $($bindings.Licenses)"
            })
        $checks -join ',' | Should -Be '$bundleDir $script:bundleLicenses,$packageFile $msixLicenses,$msiFile $msiLicenses,$setupFile $script:bundleLicenses'
    }

    It 'adds the third-party texts to every payload and packs their folder' {
        Assert-OnePerDestination @(Get-ThirdPartyLicenseCalls $script:source 'Add-ThirdPartyLicenses' | ForEach-Object { (Get-TestCommandArguments -Command $_).Directory })
        Assert-SourceHas "`$extraFiles += `$msixLicenses`n"
        Assert-SourceHas '@(@($msiPayload.Included) + $msiLicenses |'
        Assert-SourceHas "'--policy', `$cargoLicensePolicy, '--output-dir', `$Destination"
        Assert-SourceHas "Copy-CargoLicenseText -RootPackage 'kataglyphis_cli' -Destination `$cargoLicenses`n"
        Assert-SourceHas "Copy-CargoLicenseText -RootPackage 'kataglyphis_knowledge_cli' -Destination (Join-Path `$programDir 'licenses\cargo')"
    }
}

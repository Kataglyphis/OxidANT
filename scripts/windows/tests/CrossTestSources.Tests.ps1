#requires -Version 7.0

# This runs only the source-copy loop; it does not build Cargo tests or load staged DLLs.
BeforeAll {
    Import-Module (Join-Path $PSScriptRoot '..\..\..\third_party\ANTfrastructure\windows\scripts\tests\TestHarness.psm1') -Function Get-TestSourceCopyLoopText, Invoke-TestSourceCopyLoop -ErrorAction Stop
    function Test-StageCopy {
        param([Parameter(Mandatory)][string]$Loop, [Parameter(Mandatory)][string]$Root, [Parameter(Mandatory)][string]$Staged)
        $Destination = Invoke-TestSourceCopyLoop -Loop $Loop -Root $Root -SourceVariableName repoRoot -DestinationVariableName Destination -Files @{
            'crates\webgpu_renderer\src\fixture.txt' = 'source'
            'crates\assets\tests\assets\fixture.txt' = 'asset'
            'shaders\fixture.txt' = 'shader'
        }
        return (Test-Path -LiteralPath (Join-Path $Destination $Staged) -PathType Leaf)
    }
    # The repository paths that the renderer's tests join to CARGO_MANIFEST_DIR and that no tree of the loop holds.
    function Get-UnstagedTestPath {
        param([Parameter(Mandatory)][string]$Loop)
        $repo = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../../..'))
        $crate = Join-Path $repo 'crates/webgpu_renderer'
        $trees = @([regex]::Matches($Loop.Substring(0, $Loop.IndexOf('{')), "'([^']+)'") | ForEach-Object { $_.Groups[1].Value.Replace('\', '/') })
        $read = foreach ($file in Get-ChildItem -LiteralPath $crate -Recurse -Filter '*.rs' -File) {
            $source = Get-Content -Raw -LiteralPath $file.FullName
            foreach ($match in [regex]::Matches($source, 'env!\("CARGO_MANIFEST_DIR"\)\)\s*\.join\(\s*"([^"]+)"')) {
                [IO.Path]::GetRelativePath($repo, [IO.Path]::GetFullPath((Join-Path $crate $match.Groups[1].Value))).Replace('\', '/')
            }
        }
        $read | Sort-Object -Unique | Where-Object { $path = $_; -not ($trees | Where-Object { $path -eq $_ -or $path.StartsWith("$_/") }) }
    }
}

Describe 'Arm64 Cargo test source closure' {
    BeforeAll {
        $scriptPath = Join-Path $PSScriptRoot '..\Stage-CrossTests.ps1'
        $script:copyLoop = Get-TestSourceCopyLoopText -ScriptPath $scriptPath -LoopVariable rel
    }

    # Discovery reads it for -TestCases. The shaders sit beside the embedded CARGO_MANIFEST_DIR tree; the renderer and the bridge read kataglyphis_assets' glTF fixtures.
    $owned = @(
        @{ Tree = 'shaders'; Owned = 'common\debug_view.slang'; Root = 'shader' }
        @{ Tree = 'crates\assets\tests\assets'; Owned = 'cube.gltf'; Root = 'fixtures' }
    )

    It 'stages <Tree>, which holds <Owned>, and a copy-loop mutant that omits it does not' -TestCases $owned {
        param($Tree, $Owned, $Root)
        (Test-Path -LiteralPath (Join-Path $PSScriptRoot "..\..\..\$Tree\$Owned") -PathType Leaf) | Should -Be $true
        Test-StageCopy -Loop $script:copyLoop -Root (Join-Path $TestDrive "$Root-control") -Staged "$Tree\fixture.txt" | Should -Be $true
        $mutant = $script:copyLoop.Replace(", '$Tree'", '')
        ($mutant -ne $script:copyLoop) | Should -Be $true
        Test-StageCopy -Loop $mutant -Root (Join-Path $TestDrive "$Root-mutant") -Staged "$Tree\fixture.txt" | Should -Be $false
    }

    It 'stages every path that a renderer test reads while it runs' {
        # The ignored Colosseum test alone reads the scene; the Pod scan reads whichever crates' sources are there.
        $known = 'crates', 'resources/scenes/Colosseum-gltf/Colosseum-gltf.gltf'
        Get-UnstagedTestPath -Loop $script:copyLoop | Where-Object { $_ -notin $known } | Should -BeNullOrEmpty
        $forwardOnly = $script:copyLoop.Replace("'shaders'", "'shaders\forward'")
        ($forwardOnly -ne $script:copyLoop) | Should -Be $true
        Get-UnstagedTestPath -Loop $forwardOnly | Should -Contain 'shaders'
    }
}

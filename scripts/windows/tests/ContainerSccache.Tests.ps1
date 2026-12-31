#requires -Version 7.0
# The container scripts must put sccache in front of the compilers; no container runs here.

BeforeAll {
    $script:containerDir = Join-Path $PSScriptRoot '..\container'
    # Stand-ins for the hub's helpers, which the container scripts import.
    function Write-ContainerLog { param([string]$Message) $script:log += "$Message`n" }
    function Clear-UnreachableSccacheEndpoint { $script:cleared = $true }
    function Wait-SccacheUploadDrain { param([string]$SccachePath) $script:drained = $SccachePath; 0 }
    . (Join-Path $script:containerDir 'RustCompilerCache.ps1')
}

Describe 'sccache in the Windows container' {
    BeforeEach {
        $script:log = ''; $script:cleared = $false; $script:drained = ''
        $script:savedWrapper = $env:RUSTC_WRAPPER
        Remove-Item Env:RUSTC_WRAPPER -ErrorAction SilentlyContinue
    }
    AfterEach { $env:RUSTC_WRAPPER = $script:savedWrapper }

    It 'wraps rustc, after dropping an endpoint it cannot reach' {
        Mock Get-Command { [pscustomobject]@{ Source = 'C:\bin\sccache.exe' } } -ParameterFilter { $Name -eq 'sccache' }
        Enable-RustCompilerCache
        $env:RUSTC_WRAPPER | Should -Be 'C:\bin\sccache.exe'
        $script:cleared | Should -BeTrue
    }

    It 'says so and builds uncached without sccache' {
        Mock Get-Command { } -ParameterFilter { $Name -eq 'sccache' }
        Enable-RustCompilerCache
        $env:RUSTC_WRAPPER | Should -BeNullOrEmpty
        $script:log | Should -Match 'uncached'
        Complete-RustCompilerCache
        $script:drained | Should -BeNullOrEmpty
    }

    It 'waits for the uploads before the exec ends' {
        function script:Invoke-Nothing { }
        $env:RUSTC_WRAPPER = 'Invoke-Nothing'
        Complete-RustCompilerCache
        $script:drained | Should -Be 'Invoke-Nothing'
    }

    It '<_> enables the cache before cargo runs and completes it after' -ForEach 'Build-RustAll.ps1', 'Test-RustAll.ps1' {
        $text = Get-Content -Raw (Join-Path $script:containerDir $_)
        $enable = $text.IndexOf("`nEnable-RustCompilerCache")
        $cargo = $text.IndexOf($(if ($_ -like 'Build*') { '& cargo $p.Args' } else { "'cargo test" }))
        $enable | Should -BeGreaterThan 0
        $cargo | Should -BeGreaterThan $enable
        $text.LastIndexOf("`nComplete-RustCompilerCache") | Should -BeGreaterThan $cargo
    }
}

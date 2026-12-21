#requires -Version 7.0
# Dot-sourced by Build-RustAll.ps1 and Test-RustAll.ps1, which import WindowsBuild.Common and WindowsSourceBuild.Common first.

function Enable-RustCompilerCache {
    $sccache = Get-Command sccache -ErrorAction SilentlyContinue
    if (-not $sccache) { Write-ContainerLog 'WARNING: no sccache on PATH; every compile runs uncached'; return }
    # An endpoint this host cannot reach stops sccache's server, and with it every compile.
    $null = Clear-UnreachableSccacheEndpoint
    # cargo and cc-rs both take it; the driver forwards the cache levels, but only a wrapped compile uses them.
    $env:RUSTC_WRAPPER = $sccache.Source
    Write-ContainerLog "rustc, C and C++ cached by $($sccache.Source) (levels: $("$env:SCCACHE_MULTILEVEL_CHAIN"))"
}

function Complete-RustCompilerCache {
    if (-not $env:RUSTC_WRAPPER) { return }
    # The slower level is written in the background, and the server dies with this exec.
    $null = Wait-SccacheUploadDrain -SccachePath $env:RUSTC_WRAPPER
    & $env:RUSTC_WRAPPER --show-stats | ForEach-Object { Write-ContainerLog "sccache| $_" }
}

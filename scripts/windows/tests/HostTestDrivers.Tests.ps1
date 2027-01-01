#requires -Version 7.0

# Invoke-HostTests.ps1 with a stand-in for the hub's runner and lavapipe installer: which program runs on which driver, and how.
BeforeAll {
  $script:source = Join-Path $PSScriptRoot '..\Invoke-HostTests.ps1'
  $ast = [System.Management.Automation.Language.Parser]::ParseFile((Resolve-Path $script:source).Path, [ref]$null, [ref]$null)
  $assignment = $ast.Find({ param($node) $node -is [System.Management.Automation.Language.AssignmentStatementAst] -and "$($node.Left)" -eq '$onWarp' }, $true)
  $script:onWarp = @($assignment.Right.FindAll({ param($node) $node -is [System.Management.Automation.Language.StringConstantExpressionAst] }, $true).Value)
  $tables = $ast.FindAll({ param($node) $node -is [System.Management.Automation.Language.AssignmentStatementAst] -and "$($node.Left)" -in '$longOnWarp', '$longOnLavapipe' }, $true)
  $script:long = @{}
  foreach ($table in $tables) { $script:long["$($table.Left)"] = $table.Right.Expression.SafeGetValue() }

  function New-HostTestFixture([string[]]$Program) {
    $root = Join-Path $TestDrive ([guid]::NewGuid().ToString('N'))
    $hub = Join-Path $root 'third_party\ANTfrastructure\windows\scripts'
    $null = New-Item -ItemType Directory -Force -Path (Join-Path $root 'scripts\windows'), (Join-Path $root 'target\host-tests'), (Join-Path $hub 'build'), (Join-Path $hub 'host')
    Copy-Item -LiteralPath $script:source -Destination (Join-Path $root 'scripts\windows')
    $entries = @($Program | ForEach-Object { [ordered]@{ exe = "..\debug\$_-0123456789abcdef.exe"; kind = 'cargo'; args = @('--nocapture') } })
    ConvertTo-Json -InputObject $entries -Depth 4 | Set-Content -LiteralPath (Join-Path $root 'target\host-tests\tests.json')
    # Records what it was given; FAIL_ON names the backend whose tests fail.
    Set-Content -LiteralPath (Join-Path $hub 'build\Invoke-StagedTests.ps1') -Value @'
param([string]$Manifest, [switch]$AssertVerdict)
$call = [ordered]@{ backend = $env:WGPU_BACKEND; path = $env:PATH; verdict = [bool]$AssertVerdict; entries = @(Get-Content -Raw -LiteralPath $Manifest | ConvertFrom-Json) }
ConvertTo-Json -InputObject $call -Depth 6 | Set-Content -LiteralPath (Join-Path (Split-Path -Parent $Manifest) "call-$($env:WGPU_BACKEND).json")
Write-Output 'TESTS: passed=1 failed=0 skipped=0'
if ($env:FAIL_ON -eq $env:WGPU_BACKEND) { throw '1 staged test(s) failed' }
'@
    Set-Content -LiteralPath (Join-Path $hub 'host\Install-LavapipeHost.ps1') -Value "return @{ Icd = 'icd'; LoaderDir = 'lavapipe-loader'; VulkanInfo = '' }"
    return $root
  }
  function Invoke-Fixture([string]$Root, [hashtable]$With = @{}) { & (Join-Path $Root 'scripts\windows\Invoke-HostTests.ps1') -ContainerRoot '' @With 6> $null }
  function Get-Call([string]$Root, [string]$Backend) {
    $file = Join-Path $Root "target\host-tests\call-$Backend.json"
    if (Test-Path -LiteralPath $file) { Get-Content -Raw -LiteralPath $file | ConvertFrom-Json }
  }
}

Describe 'The renderer tests of the Windows x64 host' {
  BeforeEach { $env:FAIL_ON = ''; $env:WGPU_BACKEND = 'untouched'; $script:pathBefore = $env:PATH }
  AfterEach { Remove-Item -LiteralPath env:FAIL_ON, env:WGPU_BACKEND -ErrorAction SilentlyContinue }

  It 'runs the listed programs on WARP one test at a time, without the reload tests, and every other one on lavapipe' {
    $root = New-HostTestFixture -Program ($script:onWarp + 'glass_shadows', 'a_program_nobody_listed')
    Invoke-Fixture $root
    $warp = Get-Call $root 'dx12'
    @($warp.entries).Count | Should -Be $script:onWarp.Count
    foreach ($entry in $warp.entries) { $entry.args -join ' ' | Should -Be '--nocapture --test-threads=1 --skip reload' }
    $lavapipe = Get-Call $root 'vulkan'
    $whole, $reload = $lavapipe.entries.Where({ $_.args -notcontains 'reload' }, 'Split')
    @($whole.exe) -join ' ' | Should -Be '..\debug\glass_shadows-0123456789abcdef.exe ..\debug\a_program_nobody_listed-0123456789abcdef.exe'
    foreach ($entry in $whole) { $entry.args -join ' ' | Should -Be '--nocapture' }
    # What WARP skips runs here, so no reload test is lost between the two.
    @($reload.exe) -join ' ' | Should -Be (@($warp.entries.exe) -join ' ')
    foreach ($entry in $reload) { $entry.args -join ' ' | Should -Be '--nocapture reload' }
    $lavapipe.path | Should -BeLike 'lavapipe-loader*'
    ($warp.verdict -and $lavapipe.verdict) | Should -Be $true
  }

  It 'leaves PATH and the backend as they were' {
    Invoke-Fixture (New-HostTestFixture -Program ($script:onWarp + 'glass_shadows'))
    $env:PATH | Should -Be $script:pathBefore
    $env:WGPU_BACKEND | Should -Be 'untouched'
  }

  It 'fails for a failure on <Backend>, after both drivers ran' -TestCases @(@{ Backend = 'dx12'; Driver = 'warp' }, @{ Backend = 'vulkan'; Driver = 'lavapipe' }) {
    param($Backend, $Driver)
    $root = New-HostTestFixture -Program ($script:onWarp + 'glass_shadows')
    $env:FAIL_ON = $Backend
    { Invoke-Fixture $root } | Should -Throw "${Driver}: 1 staged test(s) failed"
    foreach ($ran in 'dx12', 'vulkan') { Get-Call $root $ran | Should -Not -BeNullOrEmpty }
  }

  It 'stops for a listed program that was not built, before any test runs' {
    $root = New-HostTestFixture -Program (@($script:onWarp | Select-Object -Skip 1) + 'glass_shadows')
    { Invoke-Fixture $root } | Should -Throw "*not built: $($script:onWarp[0]).*"
    Get-Call $root 'dx12' | Should -BeNullOrEmpty
  }

  It 'gives every program to exactly one of <Parts> parts, on the same driver and with the same arguments' -TestCases @(@{ Parts = 2 }, @{ Parts = 3 }, @{ Parts = 5 }) {
    param($Parts)
    $root = New-HostTestFixture -Program ($script:onWarp + 'glass_shadows', 'traced_modes', 'temporal', 'deferred')
    $run = { param($Backend) @((Get-Call $root $Backend).entries | ForEach-Object { "$($_.exe) $($_.args -join ' ')" }) }
    Invoke-Fixture $root
    $whole = @{ dx12 = & $run 'dx12'; vulkan = & $run 'vulkan' }
    $split = @{ dx12 = @(); vulkan = @() }
    foreach ($part in 0..($Parts - 1)) {
      Invoke-Fixture $root @{ Part = $part; Parts = $Parts }
      foreach ($backend in 'dx12', 'vulkan') { $split[$backend] += & $run $backend }
    }
    foreach ($backend in 'dx12', 'vulkan') { ($split[$backend] | Sort-Object) -join "`n" | Should -Be (($whole[$backend] | Sort-Object) -join "`n") }
  }

  It 'gives the four longest programs to four different parts, wherever they stand in the list' {
    $longest = @($script:long['$longOnLavapipe'].GetEnumerator() | Sort-Object -Descending Value | Select-Object -First 4 -ExpandProperty Key)
    # Three short ones after each long one: counted off by position, one part would get all four.
    $program = foreach ($name in $longest) { $name; 1..3 | ForEach-Object { "short_${name}_$_" } }
    $root = New-HostTestFixture -Program ($program + $script:onWarp)
    foreach ($part in 0..3) {
      Invoke-Fixture $root @{ Part = $part; Parts = 4 }
      @((Get-Call $root 'vulkan').entries | Where-Object { $_.exe -match "\\($($longest -join '|'))-" }).Count | Should -Be 1
    }
  }

  It 'refuses a part that does not exist, before any test runs' {
    $root = New-HostTestFixture -Program ($script:onWarp + 'glass_shadows')
    { Invoke-Fixture $root @{ Part = 3; Parts = 3 } } | Should -Throw 'Part 3 of 3 does not exist*'
    Get-Call $root 'dx12' | Should -BeNullOrEmpty
  }

  It 'lists only programs that this repository has' {
    # The renderer's own unit tests are the one program without a file of its name.
    $timed = @($script:long.Values | ForEach-Object { $_.Keys } | Where-Object { $_ -ne 'kataglyphis_webgpu_renderer' })
    $timed.Count | Should -BeGreaterThan 20
    foreach ($name in $script:onWarp + $timed) {
      Test-Path -LiteralPath (Join-Path $PSScriptRoot "..\..\..\crates\webgpu_renderer\tests\$name.rs") -PathType Leaf | Should -Be $true -Because $name
    }
    @($script:long['$longOnWarp'].Keys | Where-Object { $_ -notin $script:onWarp }) | Should -BeNullOrEmpty
    @($script:long['$longOnLavapipe'].Keys | Where-Object { $_ -in $script:onWarp }) | Should -BeNullOrEmpty
  }
}

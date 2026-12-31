#requires -Version 7.0
# The check of a candidate's ZIP for its two receipts; a cmd file and a function stand in for the packaged CLI and for Python.

Describe 'Windows GPU package check' -Skip:(-not $IsWindows) {
  BeforeAll {
    . (Join-Path $PSScriptRoot '../Resolve-BuildModule.ps1')
    Import-BuildModule @('WindowsScripts.Shared')
    $script:check = Join-Path $PSScriptRoot '../Test-GpuPackage.ps1'
    $script:calls = Join-Path $TestDrive 'calls.txt'
    $script:model = "resources/models/$(& (Join-Path $PSScriptRoot '../Get-ModelLockFile.ps1') -Suffix '.onnx')"
    # Records what the program would see of the host; a run with --profile leaves its profile.
    $script:launcher = @'
@echo off
>>"%CHECK_CALLS%" echo %~n0 %* device=%KATAGLYPHIS_ORT_DEVICE% adapter=%KATAGLYPHIS_DIRECTML_DEVICE_ID% host=%KATAGLYPHIS_ONNX_MODEL%%KATAGLYPHIS_ONNX_BACKEND%%ORT_DYLIB_PATH%
if "%~1"=="%CHECK_FAILS%" exit /b 71
if "%~2"=="--profile" echo [] > "%~3_1.json"
exit /b 0
'@
    function global:python {
      (@(Split-Path -Leaf $args[1]) + $args[2..($args.Count - 1)]) -join ' ' | Add-Content -LiteralPath $env:CHECK_CALLS
      $global:LASTEXITCODE = [int]((Split-Path -Leaf $args[1]) -eq $env:CHECK_FAILS)
    }

    function New-Candidate([string]$Name, [string]$Provider, [string]$Without = 'nothing') {
      $packages = Join-Path $TestDrive "$Name/packages"
      $null = New-Item -ItemType Directory -Path $packages
      foreach ($file in "oxidant-$Provider.cmd", 'onnxruntime.dll', $script:model, 'lib/gstreamer-1.0/plugin.dll') {
        if (-not $file.StartsWith($Without)) { $null = New-Item -ItemType File -Path (Join-Path $TestDrive "$Name-tree/$file") -Value $script:launcher -Force }
      }
      [IO.Compression.ZipFile]::CreateFromDirectory((Join-Path $TestDrive "$Name-tree"), (Join-Path $packages 'candidate.zip'))
      return $packages
    }

    # Runs the check as the hub does and returns what it refused with, or nothing; an index stands for the machine with the GPU.
    function Invoke-Check([string]$Packages, [string]$Provider, [string]$Index, [string]$Fails = 'nothing') {
      Set-Content -LiteralPath $script:calls -Value @()
      $evidence = $null
      if ($Index) { $evidence = (New-Item -ItemType Directory -Path (Join-Path (Split-Path -Parent $Packages) 'evidence')).FullName }
      $variables = @{
        GPU_PACKAGE_DIR = $Packages; GPU_EVIDENCE_DIR = $evidence; GPU_VENDOR = 'amd'; GPU_PROVIDER = $Provider; GPU_DEVICE_INDEX = $Index
        KATAGLYPHIS_ORT_DEVICE = 'host'; KATAGLYPHIS_ONNX_MODEL = 'host'; KATAGLYPHIS_ONNX_BACKEND = 'host'; ORT_DYLIB_PATH = 'host'
        KATAGLYPHIS_DIRECTML_DEVICE_ID = $null; CHECK_CALLS = $script:calls; CHECK_FAILS = $Fails
      }
      Invoke-WithProcessEnvironment -Environment $variables -ScriptBlock { try { & $script:check; '' } catch { $_.Exception.Message } }
    }

    function Get-Called { @(Get-Content -LiteralPath $script:calls).ForEach({ $_.Replace($TestDrive.ToString(), '').Replace('\', '/') }) }
  }
  AfterAll { Remove-Item -LiteralPath Function:python -ErrorAction SilentlyContinue }

  It 'runs the model and the media pipeline on the CPU on a clean host' {
    Invoke-Check (New-Candidate 'clean' 'cuda') | Should -BeExactly ''
    Get-Called | Should -Be @('oxidant-cuda onnx-check device=cpu adapter= host=', 'oxidant-cuda media-check device=cpu adapter= host=')
  }

  It 'lets the package choose its GPU for <provider>, and leaves the evidence' -ForEach @(
    @{ provider = 'cuda'; index = '0'; adapter = '' }, @{ provider = 'directml'; index = '2'; adapter = '2' }
  ) {
    Invoke-Check (New-Candidate $provider $provider) $provider $index | Should -BeExactly ''
    $evidence = "/$provider/evidence"
    Get-Called | Should -Be @(
      if ($adapter) { "verify-dxgi-adapter.py --vendor amd --index $index" }
      "oxidant-$provider onnx-check --profile $evidence/onnx-profile device= adapter=$adapter host="
      "verify_ort_profile.py $evidence/onnx-profile_1.json --device $provider"
      "check_gpu_detector_parity.py /$provider/unpacked --device $provider --directml-index $index"
    )
  }

  It 'stops when <fails> fails' -ForEach @(
    @{ fails = 'onnx-check'; index = ''; refusal = 'The package cannot run its model on the CPU.' }
    @{ fails = 'media-check'; index = ''; refusal = 'The package cannot run its media pipeline.' }
    @{ fails = 'verify-dxgi-adapter.py'; index = '1'; refusal = 'DXGI adapter 1 is not a physical amd GPU.' }
    @{ fails = 'verify_ort_profile.py'; index = '1'; refusal = 'No model operator of onnx-profile ran on directml.' }
    @{ fails = 'check_gpu_detector_parity.py'; index = '1'; refusal = 'The package does not detect the same on the GPU as on the CPU.' }
  ) {
    Invoke-Check (New-Candidate "broken-$fails" 'directml') 'directml' $index $fails | Should -BeExactly $refusal
    @(Get-Called)[-1] | Should -BeLike "*$fails*"
  }

  It 'stops when the package cannot use the GPU' {
    Invoke-Check (New-Candidate 'no-gpu' 'cuda') 'cuda' '0' 'onnx-check' | Should -BeExactly 'The package cannot run its model on the GPU.'
  }

  It 'refuses a package without <part>' -ForEach @(@{ part = 'onnxruntime.dll' }, @{ part = 'lib/gstreamer-1.0' }, @{ part = 'resources/models/' }) {
    Invoke-Check (New-Candidate "without-$($part.Replace('/', '-'))" 'cuda' $part) | Should -BeLike "The package has no $part*."
    Get-Called | Should -BeNullOrEmpty
  }
}

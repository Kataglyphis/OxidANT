#requires -Version 7.0
<#
.SYNOPSIS
  Names the files models.lock pins, through the hub's reader; -Suffix demands exactly one match.
#>
[CmdletBinding()]
param(
  [string]$Suffix = '',
  [string]$Lock = (Join-Path $PSScriptRoot '..\..\resources\models\models.lock')
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'Resolve-BuildModule.ps1')
Import-Module (Resolve-BuildModule -Name 'WindowsDataLock.Common')
Get-DataLockFile -Lock $Lock -Suffix $Suffix

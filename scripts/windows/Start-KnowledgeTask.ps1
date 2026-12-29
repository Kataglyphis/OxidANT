#requires -Version 5.1
# Runs one `knowledge` command in the session of the person who is signed in, which alone sees their network drives; an SSH session may start it and leave.
# It lies beside knowledge.exe on a PC without this repository, so it imports nothing. Rules and examples: docs/knowledge.md.
# Without PositionalBinding off, the first word would become -Program.
[CmdletBinding(PositionalBinding = $false)]
param(
  # What stands after `knowledge`, as in: Start-KnowledgeTask.ps1 add '\\SERVER\Share'. An option comes in quotes: '--name'.
  [Parameter(Mandatory, ValueFromRemainingArguments)][string[]]$Command,
  [string]$Program = (Join-Path $PSScriptRoot 'knowledge.exe'),
  # Rewritten by every start. It may name files, as the command's own output does.
  [string]$Log = (Join-Path $PSScriptRoot 'knowledge-task.log')
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$taskName = 'KataglyphisKnowledge'

function ConvertTo-TaskScript {
  # The task's script: every word in single quotes, so a space, % or & in a folder's name stays part of it.
  param([string]$Program, [string[]]$Command, [string]$Log)
  $quoted = foreach ($word in @($Program) + $Command + $Log) { "'" + $word.Replace("'", "''") + "'" }
  $words = $quoted[0..($quoted.Count - 2)] -join ' '
  @(
    '[Console]::OutputEncoding = [Text.Encoding]::UTF8'
    "& $words 2>&1 | ForEach-Object { ""`$_"" } | Out-File -LiteralPath $($quoted[-1]) -Encoding utf8"
    'exit $LASTEXITCODE'
  ) -join "`n"
}

if (-not (Test-Path -LiteralPath $Program -PathType Leaf)) { throw "No program at ${Program}: name it with -Program" }
if (Get-ScheduledTask -TaskName $taskName -ErrorAction SilentlyContinue | Where-Object State -EQ 'Running') {
  throw "A command still runs. See $Log, or end it: Stop-ScheduledTask $taskName"
}
$script = ConvertTo-TaskScript -Program (Resolve-Path -LiteralPath $Program).ProviderPath -Command $Command -Log $Log
$encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($script))
# conhost --headless: no window on the desk of the person who is signed in.
$action = New-ScheduledTaskAction -Execute 'conhost.exe' -Argument "--headless powershell.exe -NoProfile -NonInteractive -EncodedCommand $encoded"
$principal = New-ScheduledTaskPrincipal -UserId "$env:USERDOMAIN\$env:USERNAME" -LogonType Interactive -RunLevel Limited
# The defaults end a task after three days and on battery; reading a large folder takes longer.
$settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([TimeSpan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew
$null = Register-ScheduledTask -TaskName $taskName -Action $action -Principal $principal -Settings $settings -Force
Start-ScheduledTask -TaskName $taskName
"started; the output goes to $Log"

#requires -Version 7.0

Describe 'Start-KnowledgeTask.ps1' -Skip:(-not $IsWindows) {
    BeforeAll {
        $script:starter = Join-Path $PSScriptRoot '..\Start-KnowledgeTask.ps1'
        $script:program = Join-Path $TestDrive "Pro gramm\it's.cmd"
        $null = New-Item -ItemType Directory -Path (Split-Path $script:program)
        Set-Content -LiteralPath $script:program -Value "@echo off`r`nchcp 65001 >nul`r`n:next`r`nif ""%~1""=="""" goto end`r`necho ""%~1""`r`nshift`r`ngoto next`r`n:end`r`necho to the error stream 1>&2`r`nexit /b 7"
        $script:log = Join-Path $TestDrive 'the log.txt'

        # Nothing here may reach the machine's own task list.
        function Invoke-Starter([string]$State, [string[]]$Words) {
            Mock Get-ScheduledTask { if ($State) { [pscustomobject]@{ State = $State } } }
            Mock Register-ScheduledTask { Set-Content -LiteralPath (Join-Path $TestDrive 'argument') -Value $Action.Arguments }
            Mock Start-ScheduledTask { }
            & $script:starter -Program $script:program -Log $script:log @Words
        }
    }

    It 'hands every word to the program as it was typed, and keeps its output' {
        $null = Invoke-Starter -Words 'add', '\\SERVER\Eigene Dateien', '--name', "Müller's 100% & mehr"
        $words = -split (Get-Content -LiteralPath (Join-Path $TestDrive 'argument'))
        $words[0..1] | Should -Be '--headless', 'powershell.exe'
        # The very command line of the task, in the shell the task uses.
        & powershell.exe @($words[2..($words.Count - 1)])
        $LASTEXITCODE | Should -Be 7
        $lines = Get-Content -LiteralPath $script:log -Encoding utf8
        $lines | Should -Be '"add"', '"\\SERVER\Eigene Dateien"', '"--name"', "`"Müller's 100% & mehr`"", 'to the error stream '
    }

    It 'runs as the person who is signed in, without elevation and without an end' {
        Invoke-Starter -State 'Ready' -Words 'read' | Should -Match 'started'
        Should -Invoke Register-ScheduledTask -Times 1 -Exactly -ParameterFilter {
            "$($Principal.LogonType)" -eq 'Interactive' -and "$($Principal.RunLevel)" -eq 'Limited' -and
            $Settings.ExecutionTimeLimit -eq 'PT0S' -and -not $Settings.StopIfGoingOnBatteries
        }
        Should -Invoke Start-ScheduledTask -Times 1 -Exactly -ParameterFilter { $TaskName -eq 'KataglyphisKnowledge' }
    }

    It 'knows the person in an SSH session too, whose variables name another domain' {
        $domain = $env:USERDOMAIN
        try {
            $env:USERDOMAIN = 'WORKGROUP'
            $null = Invoke-Starter -Words 'read'
        }
        finally { $env:USERDOMAIN = $domain }
        Should -Invoke Register-ScheduledTask -Times 1 -Exactly -ParameterFilter {
            $Principal.UserId -eq [Security.Principal.WindowsIdentity]::GetCurrent().Name
        }
    }

    It 'works in the folder it was started in, so a relative path means what was typed' {
        Push-Location $TestDrive
        try { $null = Invoke-Starter -Words 'add', '.' } finally { Pop-Location }
        Should -Invoke Register-ScheduledTask -Times 1 -Exactly -ParameterFilter {
            $Action.WorkingDirectory -eq (Get-Item $TestDrive).FullName
        }
    }

    It 'leaves a running command alone' {
        { Invoke-Starter -State 'Running' -Words 'look' } | Should -Throw '*still runs*'
        Should -Invoke Register-ScheduledTask -Times 0 -Exactly
        Should -Invoke Start-ScheduledTask -Times 0 -Exactly
    }

    It 'takes the program and the log beside itself when only the command is typed' {
        $beside = Join-Path $TestDrive 'beside'
        $null = New-Item -ItemType Directory -Path $beside
        Copy-Item -LiteralPath $script:starter -Destination $beside
        Set-Content -LiteralPath (Join-Path $beside 'knowledge.exe') -Value ''
        Mock Get-ScheduledTask { }
        Mock Register-ScheduledTask { Set-Content -LiteralPath (Join-Path $TestDrive 'argument') -Value $Action.Arguments }
        Mock Start-ScheduledTask { }
        $null = & (Join-Path $beside 'Start-KnowledgeTask.ps1') approve 1 '--apart-proposed'
        $encoded = (-split (Get-Content -LiteralPath (Join-Path $TestDrive 'argument')))[-1]
        $ran = [Text.Encoding]::Unicode.GetString([Convert]::FromBase64String($encoded))
        $ran | Should -BeLike "*& '$beside\knowledge.exe' 'approve' '1' '--apart-proposed' 2>&1*'$beside\knowledge-task.log'*"
    }

    It 'says when the program is missing' {
        { & $script:starter -Program (Join-Path $TestDrive 'none.exe') read } | Should -Throw '*No program*'
    }
}

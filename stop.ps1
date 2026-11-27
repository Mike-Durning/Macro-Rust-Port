$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'tools\processes.ps1')
Stop-MacroProcesses $PSScriptRoot
Write-Output 'Macro / Rust and its development watcher stopped.'


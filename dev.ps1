param([switch]$NoBrowser)
$ErrorActionPreference = 'Stop'
# Start/reuse the default watcher and stream diagnostics in the current terminal.
& (Join-Path $PSScriptRoot 'start.ps1') -NoBrowser:$NoBrowser
Get-Content -LiteralPath (Join-Path $PSScriptRoot 'target\development-error.log') -Tail 30 -Wait


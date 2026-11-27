param([switch]$NoBrowser, [switch]$Release)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'tools\processes.ps1')
. (Join-Path $PSScriptRoot 'tools\launch.ps1')
$server = Get-MacroServer $PSScriptRoot
$watcher = Get-MacroWatcher $PSScriptRoot
if ($Release) {
    $portable = Join-Path $PSScriptRoot 'app\macro-rust-port.exe'
    if (!(Test-Path -LiteralPath $portable)) { throw 'Run build.ps1 to create the portable release first.' }
    if ($watcher -or ($server -and $server.ExecutablePath -ne $portable)) {
        Stop-MacroProcesses $PSScriptRoot
        $server = $null
    }
    if (!$server) { Start-MacroRelease $PSScriptRoot }
} else {
    if (!$watcher) {
        Stop-MacroProcesses $PSScriptRoot
        Start-MacroDevelopment $PSScriptRoot
    }
}
Wait-MacroReady $PSScriptRoot -Development:(!$Release)
if (!$NoBrowser) { Start-Process 'http://127.0.0.1:3401' }
$mode = if ($Release) { 'portable release' } else { 'development with live reload' }
Write-Output "Macro / Rust: http://127.0.0.1:3401 ($mode)"


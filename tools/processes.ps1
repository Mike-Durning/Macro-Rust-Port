function Get-MacroServer([string]$Root) {
    $listener = Get-NetTCPConnection -LocalPort 3401 -State Listen -ErrorAction SilentlyContinue
    if (!$listener) { return $null }
    $owner = Get-CimInstance Win32_Process -Filter "ProcessId=$($listener[0].OwningProcess)"
    $allowed = @((Join-Path $Root 'app\macro-rust-port.exe'), (Join-Path $Root 'target\dev-server\macro-rust-port_leptos.exe'))
    if ($owner.ExecutablePath -notin $allowed) { throw 'Port 3401 belongs to another application. It was left running.' }
    return $owner
}

function Get-MacroWatcher([string]$Root) {
    $record = Join-Path $Root 'target\development-watch.json'
    if (!(Test-Path -LiteralPath $record)) { return $null }
    $saved = Get-Content -LiteralPath $record -Raw | ConvertFrom-Json
    $process = Get-Process -Id ([int]$saved.Id) -ErrorAction SilentlyContinue
    $expected = Join-Path $env:USERPROFILE '.cargo\bin\cargo-leptos.exe'
    if ($process -and $process.Path -eq $expected -and
        $process.StartTime.ToUniversalTime().Ticks.ToString() -eq $saved.StartTicks) { return $process }
    return $null
}

function Stop-MacroProcesses([string]$Root) {
    $null = Get-MacroServer $Root
    $watcher = Get-MacroWatcher $Root
    if ($watcher) {
        # Stop only the recorded watcher and its child build/server processes.
        & taskkill.exe /PID $watcher.Id /T /F 2>$null | Out-Null
    }
    $allowed = @((Join-Path $Root 'app\macro-rust-port.exe'), (Join-Path $Root 'target\dev-server\macro-rust-port_leptos.exe'))
    Get-CimInstance Win32_Process -Filter "Name='macro-rust-port.exe' OR Name='macro-rust-port_leptos.exe'" |
        Where-Object { $_.ExecutablePath -in $allowed } |
        ForEach-Object { Stop-Process -Id $_.ProcessId -ErrorAction SilentlyContinue }
    $record = Join-Path $Root 'target\development-watch.json'
    if (Test-Path -LiteralPath $record) { Remove-Item -LiteralPath $record }
}


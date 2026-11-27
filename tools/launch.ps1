function Start-MacroDevelopment([string]$Root) {
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    $leptos = Join-Path $cargoBin 'cargo-leptos.exe'
    if (!(Test-Path -LiteralPath $leptos)) { throw 'Install cargo-leptos 0.3.7 or newer: cargo install cargo-leptos --locked' }
    $site = [IO.Path]::GetFullPath((Join-Path $Root 'target\development-site'))
    $expected = [IO.Path]::GetFullPath($Root).TrimEnd('\') + '\target\development-site'
    if ($site -ne $expected) { throw 'Development output must stay inside this project target directory.' }
    New-Item -ItemType Directory -Path (Join-Path $Root 'target') -Force | Out-Null
    $previousPath = $env:PATH
    $previousRoot = $env:MACROPAD_ROOT
    $previousTarget = $env:CARGO_TARGET_DIR
    try {
        $env:PATH = "$cargoBin;$previousPath"
        $env:MACROPAD_ROOT = Join-Path $Root 'app'
        $env:CARGO_TARGET_DIR = Join-Path $Root 'target'
        $process = Start-Process -FilePath $leptos -ArgumentList @('watch','--project','macropad-dev') -WorkingDirectory $Root -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $Root 'target\development.log') -RedirectStandardError (Join-Path $Root 'target\development-error.log')
        @{Id=$process.Id; StartTicks=$process.StartTime.ToUniversalTime().Ticks.ToString()} |
            ConvertTo-Json | Set-Content -LiteralPath (Join-Path $Root 'target\development-watch.json')
    } finally {
        $env:PATH = $previousPath
        $env:MACROPAD_ROOT = $previousRoot
        $env:CARGO_TARGET_DIR = $previousTarget
    }
}

function Start-MacroRelease([string]$Root) {
    $app = Join-Path $Root 'app'
    $null = Start-Process -FilePath (Join-Path $app 'macro-rust-port.exe') -WorkingDirectory $app -WindowStyle Hidden -RedirectStandardOutput (Join-Path $app 'service.log') -RedirectStandardError (Join-Path $app 'service-error.log') -PassThru
}

function Wait-MacroReady([string]$Root, [switch]$Development) {
    $deadline = [DateTime]::UtcNow.AddMinutes(10)
    while ([DateTime]::UtcNow -lt $deadline) {
        try {
            $null = Invoke-RestMethod 'http://127.0.0.1:3401/api/state' -TimeoutSec 1
            if ($Development) {
                $status = Invoke-RestMethod 'http://127.0.0.1:3401/__dev/status' -TimeoutSec 1
                if ($status.mode -ne 'development') { throw 'Waiting for development service' }
                $socket = New-Object Net.Sockets.TcpClient
                try { $socket.Connect('127.0.0.1',3402) } finally { $socket.Dispose() }
            }
            return
        } catch { Start-Sleep -Milliseconds 150 }
        if ($Development -and !(Get-MacroWatcher $Root)) {
            throw 'Development watcher stopped. Check target/development-error.log.'
        }
    }
    throw 'App did not become ready. Check target/development.log and development-error.log.'
}


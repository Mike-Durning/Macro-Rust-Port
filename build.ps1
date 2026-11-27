param([switch]$DebugBuild)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
$bindgen = Join-Path $env:USERPROFILE '.cargo\bin\wasm-bindgen.exe'
if (!(Test-Path -LiteralPath $cargo) -or !(Test-Path -LiteralPath $bindgen)) { throw 'Install Rust, the wasm32-unknown-unknown target, and wasm-bindgen-cli 0.2.122 first. See README.md.' }
if ($DebugBuild) { $nativeArgs = @('build','-p','macro-rust-port','--locked'); $profile = 'debug' }
else { $nativeArgs = @('build','-p','macro-rust-port','--release','--locked'); $profile = 'release' }
& $cargo @nativeArgs
if ($LASTEXITCODE -ne 0) { throw 'Rust service build failed' }
& $cargo build -p macro_ui --target wasm32-unknown-unknown --profile wasm-release --locked
if ($LASTEXITCODE -ne 0) { throw 'Leptos UI build failed' }
$app = Join-Path $PSScriptRoot 'app'
$site = Join-Path $app 'site'
New-Item -ItemType Directory -Path $site -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $PSScriptRoot "target\$profile\macro-rust-port.exe") -Destination $app
Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'public') | Where-Object { $_.Name -notin @('development.js','shell.html') } | Copy-Item -Destination $site -Recurse -Force
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'public\shell.html') -Destination (Join-Path $site 'index.html') -Force
& $bindgen (Join-Path $PSScriptRoot 'target\wasm32-unknown-unknown\wasm-release\macro_ui.wasm') --target web --out-dir (Join-Path $site 'pkg') --out-name macro_ui
if ($LASTEXITCODE -ne 0) { throw 'WASM bindings generation failed' }
& (Join-Path $env:USERPROFILE '.cargo\bin\rustc.exe') (Join-Path $PSScriptRoot 'tools\launcher.rs') --edition 2024 -C opt-level=s -C strip=debuginfo -o (Join-Path $PSScriptRoot 'Macro-Rust.exe')
if ($LASTEXITCODE -ne 0) { throw 'Desktop launcher build failed' }
Write-Output "Built $app. Double-click Macro-Rust.exe in the project folder to start and open the website."


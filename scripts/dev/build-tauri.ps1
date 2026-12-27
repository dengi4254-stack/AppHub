# Сборка приложения Tauri 2.
#
#   scripts\dev\build-tauri.ps1                — debug-сборка без установщика (app-hub.exe)
#   scripts\dev\build-tauri.ps1 -Release       — release-сборка без установщика
#   scripts\dev\build-tauri.ps1 -Bundle        — добавить упаковку (NSIS; для неё нужен
#                                                полноценный MSVC/NSIS-тулчейн)
#
# Требуется выполненный scripts\dev\prepare-toolchain.ps1 (ASCII-копия Rust в
# C:\apphub-tools) и установленные npm-зависимости (npm install).
# Перед сборкой Tauri сам запускает `npm run build` (beforeBuildCommand).

[CmdletBinding()]
param(
    [switch]$Release,
    [switch]$Bundle
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
Enable-AppHubNode | Out-Null
Enable-AppHubRust
Set-Location $AppHubRoot

$tauriArgs = @('run', 'tauri', '--', 'build')
if (-not $Release) { $tauriArgs += '--debug' }
if (-not $Bundle) { $tauriArgs += '--no-bundle' }

$ErrorActionPreference = 'Continue'
& npm.cmd @tauriArgs
if ($LASTEXITCODE -ne 0) {
    throw "Сборка Tauri завершилась с кодом $LASTEXITCODE"
}

$profile = if ($Release) { 'release' } else { 'debug' }
$exe = Join-Path $AppHubToolsDir "target\$profile\app-hub.exe"
if (Test-Path $exe) {
    Write-Host "Готово: $exe" -ForegroundColor Green
} else {
    Write-Host "Сборка завершилась, но $exe не найден — проверьте CARGO_TARGET_DIR." -ForegroundColor Yellow
}

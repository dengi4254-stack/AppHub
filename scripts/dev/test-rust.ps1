# Юнит-тесты Rust-ядра App Hub (каталог, SQLite-миграции, настройки, журнал, система).
#
# Запуск из корня проекта (PowerShell 5.1):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\test-rust.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\test-rust.ps1 -Filter repository
#
# Требуется выполненный scripts\dev\prepare-toolchain.ps1 (ASCII-копия Rust в C:\apphub-tools).

[CmdletBinding()]
param(
    [string]$Filter = ''
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
Enable-AppHubRust | Out-Null

$src = Get-AppHubSrcTauri
if (-not (Test-Path (Join-Path $src 'Cargo.toml'))) {
    throw "Не найден $src\Cargo.toml. Проверьте subst-диск или задайте APP_HUB_DRIVE."
}
Set-Location $src

$ErrorActionPreference = 'Continue'
if ($Filter) {
    & cargo.exe test --lib $Filter
} else {
    & cargo.exe test --lib
}
exit $LASTEXITCODE

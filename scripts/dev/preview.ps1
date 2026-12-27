# Браузерный предпросмотр интерфейса App Hub на реальном каталоге.
#
#   scripts\dev\preview.ps1            — собранный dist на http://localhost:4173
#   scripts\dev\preview.ps1 -Dev       — dev-сервер Vite на http://localhost:1420
#
# Это предпросмотр UI в обычном браузере: данные каталога отдаёт Vite-плагин
# (/catalog/apps.json), настройки хранятся в localStorage. Tauri-команды Rust
# (get_catalog, get_settings, get_system_info) работают только в приложении.

[CmdletBinding()]
param(
    [switch]$Dev
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
Enable-AppHubNode | Out-Null
Set-Location $AppHubRoot

$ErrorActionPreference = 'Continue'
if ($Dev) {
    & npm.cmd run dev
} else {
    if (-not (Test-Path (Join-Path $AppHubRoot 'dist\index.html'))) {
        Write-Host 'dist не собран — сначала выполняем npm run build...' -ForegroundColor Yellow
        & npm.cmd run build
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
    & npm.cmd run preview
}
exit $LASTEXITCODE

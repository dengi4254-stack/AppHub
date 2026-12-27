# Запуск собранного приложения App Hub (app-hub.exe).
#
#   scripts\dev\run-app.ps1                      — debug-сборка из C:\apphub-tools\target\debug
#   scripts\dev\run-app.ps1 -Release             — release-сборка
#   scripts\dev\run-app.ps1 -CatalogPath <path>  — подменить файл каталога (APP_HUB_CATALOG_PATH)
#
# Приложение — прототип Этапа 1: оно не скачивает и не запускает установщики.

[CmdletBinding()]
param(
    [switch]$Release,
    [string]$CatalogPath = ''
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"

$profile = if ($Release) { 'release' } else { 'debug' }
$exe = Join-Path $AppHubToolsDir "target\$profile\app-hub.exe"
if (-not (Test-Path $exe)) {
    throw "Не найден $exe. Сначала выполните scripts\dev\build-tauri.ps1."
}

if ($CatalogPath) {
    $env:APP_HUB_CATALOG_PATH = (Resolve-Path $CatalogPath).Path
}

Write-Host "Запуск $exe" -ForegroundColor Green
Start-Process -FilePath $exe -WorkingDirectory (Split-Path $exe -Parent)

# Проверка фронтенда: типы/Svelte (svelte-check), тесты (Vitest), сборка (Vite).
#
# Запуск из корня проекта (PowerShell 5.1):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\check.ps1
# Ключи: -SkipBuild — не собирать dist; -SkipTests — не запускать Vitest.

[CmdletBinding()]
param(
    [switch]$SkipBuild,
    [switch]$SkipTests
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
Enable-AppHubNode | Out-Null
Set-Location $AppHubRoot

function Invoke-Npm {
    param([string[]]$NpmArgs)
    & npm.cmd @NpmArgs
    if ($LASTEXITCODE -ne 0) {
        throw "npm.cmd $($NpmArgs -join ' ') завершился с кодом $LASTEXITCODE"
    }
}

$ErrorActionPreference = 'Continue'
Invoke-Npm @('run', 'check')
if (-not $SkipTests) { Invoke-Npm @('test') }
if (-not $SkipBuild) { Invoke-Npm @('run', 'build') }
Write-Host 'Проверка фронтенда пройдена.' -ForegroundColor Green

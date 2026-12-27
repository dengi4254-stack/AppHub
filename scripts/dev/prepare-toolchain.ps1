# Копирует портативный Rust-тулчейн (.tools\cargo, .tools\rustup, .tools\mingw64)
# в каталог с ASCII-путём, чтобы GNU-линкер (ld.exe) и windres не спотыкались
# о кириллицу в пути профиля Windows.
#
# Запуск (PowerShell 5.1):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\prepare-toolchain.ps1
# Повторный запуск не копирует уже перенесённые каталоги; для перезаписи — -Force.

[CmdletBinding()]
param(
    [string]$Source = '',
    [string]$Destination = '',
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
if (-not $Source) { $Source = Join-Path $root '.tools' }
if (-not $Destination) {
    if ($env:APP_HUB_TOOLS_DIR) { $Destination = $env:APP_HUB_TOOLS_DIR } else { $Destination = 'C:\apphub-tools' }
}

if ($Destination -match '[^\x20-\x7E]') {
    throw "Каталог назначения должен содержать только ASCII-символы: $Destination"
}

New-Item -ItemType Directory -Force -Path $Destination | Out-Null

foreach ($name in @('cargo', 'rustup', 'mingw64')) {
    $src = Join-Path $Source $name
    if (-not (Test-Path $src)) {
        throw "Не найден исходный каталог $src."
    }
    $dst = Join-Path $Destination $name
    $marker = Join-Path $dst '.apphub-copied'
    if ((Test-Path $marker) -and -not $Force) {
        Write-Host "$name уже скопирован в $dst"
        continue
    }
    Write-Host "Копирование $name -> $dst ..."
    & robocopy.exe $src $dst /E /NFL /NDL /NJH /NJS /NP /MT:16 /R:1 /W:1 | Out-Null
    if ($LASTEXITCODE -ge 8) {
        throw "robocopy завершился с кодом $LASTEXITCODE при копировании $name."
    }
    Set-Content -Path $marker -Value 'ok' -Encoding ASCII
    Write-Host "$name готов"
}

foreach ($required in @('cargo\bin\cargo.exe', 'cargo\bin\rustc.exe', 'mingw64\mingw64\bin\gcc.exe', 'mingw64\mingw64\bin\windres.exe')) {
    if (-not (Test-Path (Join-Path $Destination $required))) {
        throw "После копирования не найден $Destination\$required."
    }
}

Write-Host "Тулчейн готов: $Destination" -ForegroundColor Green

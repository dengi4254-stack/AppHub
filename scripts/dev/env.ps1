# Общие настройки локального окружения App Hub (PowerShell 5.1).
#
# Подключается точкой из других скриптов:
#   . "$PSScriptRoot\env.ps1"
# или вручную из корня проекта:
#   . .\scripts\dev\env.ps1
#
# После подключения доступны:
#   $AppHubRoot      — абсолютный путь к корню проекта;
#   $AppHubToolsDir  — ASCII-каталог с копиями Rust/MinGW (по умолчанию C:\apphub-tools);
#   $AppHubDrive     — буква subst-диска для обхода кириллицы в пути (по умолчанию Q:);
#   Enable-AppHubNode — добавляет портативный Node из .tools\node в PATH;
#   Enable-AppHubRust — настраивает RUSTUP_HOME/CARGO_HOME/CARGO_TARGET_DIR/PATH
#                       и монтирует subst-диск; вызывать из корня проекта.

$AppHubRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
if ($env:APP_HUB_TOOLS_DIR) { $AppHubToolsDir = $env:APP_HUB_TOOLS_DIR } else { $AppHubToolsDir = 'C:\apphub-tools' }
if ($env:APP_HUB_DRIVE) { $AppHubDrive = $env:APP_HUB_DRIVE } else { $AppHubDrive = 'Q:' }

function Enable-AppHubNode {
    $nodeRoot = Join-Path $AppHubRoot '.tools\node'
    if (-not (Test-Path $nodeRoot)) {
        Write-Host "Портативный Node не найден в $nodeRoot — используется Node из PATH." -ForegroundColor Yellow
        return $false
    }
    $nodeDir = Get-ChildItem $nodeRoot -Directory -ErrorAction SilentlyContinue |
        Where-Object { Test-Path (Join-Path $_.FullName 'node.exe') } |
        Select-Object -First 1
    if (-not $nodeDir) {
        throw "В $nodeRoot нет каталога с node.exe."
    }
    $env:PATH = "$($nodeDir.FullName);$env:PATH"
    Write-Host "Node: $($nodeDir.FullName)" -ForegroundColor DarkGray
    return $true
}

function Enable-AppHubRust {
    param(
        [string]$ToolsDir = $AppHubToolsDir,
        [string]$Drive = $AppHubDrive
    )

    foreach ($name in @('cargo', 'rustup', 'mingw64')) {
        if (-not (Test-Path (Join-Path $ToolsDir $name))) {
            throw "Нет $ToolsDir\$name. Сначала выполните scripts\dev\prepare-toolchain.ps1 (копирует .tools в ASCII-путь)."
        }
    }

    $env:RUSTUP_HOME = Join-Path $ToolsDir 'rustup'
    $env:CARGO_HOME = Join-Path $ToolsDir 'cargo'
    $env:CARGO_TARGET_DIR = Join-Path $ToolsDir 'target'
    $env:PATH = "$ToolsDir\mingw64\mingw64\bin;$ToolsDir\cargo\bin;$env:PATH"

    if ($Drive) {
        $driveRoot = $Drive.TrimEnd('\')
        if ($driveRoot -notmatch '^[A-Za-z]:$') {
            throw "APP_HUB_DRIVE должен быть вида Q: — получено «$Drive»."
        }
        if (-not (Test-Path "$driveRoot\src-tauri\Cargo.toml")) {
            $busy = & subst.exe $driveRoot 2>$null
            if ($LASTEXITCODE -eq 0 -and $busy) {
                throw "Диск $driveRoot уже занят: $busy. Освободите его (subst $driveRoot /D) или задайте APP_HUB_DRIVE."
            }
            & subst.exe $driveRoot $AppHubRoot | Out-Null
            if ($LASTEXITCODE -ne 0 -or -not (Test-Path "$driveRoot\src-tauri\Cargo.toml")) {
                throw "Не удалось смонтировать subst $driveRoot -> $AppHubRoot."
            }
        }
        Write-Host "Проект для Rust: ${driveRoot}\src-tauri (subst $driveRoot -> $AppHubRoot)" -ForegroundColor DarkGray
    } else {
        Write-Host "subst отключён (APP_HUB_DRIVE пуст): сборка из $AppHubRoot\src-tauri" -ForegroundColor Yellow
    }

    Write-Host "Rust tools: $ToolsDir" -ForegroundColor DarkGray
}

# Возвращает каталог src-tauri на subst-диске (ASCII-путь), который видит windres.
function Get-AppHubSrcTauri {
    param([string]$Drive = $AppHubDrive)
    if ($Drive) {
        return "$($Drive.TrimEnd('\'))\src-tauri"
    }
    return (Join-Path $AppHubRoot 'src-tauri')
}

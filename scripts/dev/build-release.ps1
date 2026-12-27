# Воспроизводимая сборка релиза App Hub: NSIS-установщик, portable ZIP,
# контрольные суммы SHA-256 и release-notes.md в каталоге release\.
#
# Запуск из корня проекта (PowerShell 5.1):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-release.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-release.ps1 -SkipNsis   # только portable ZIP
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-release.ps1 -SkipBuild  # упаковать уже собранный release
#
# Требуется выполненный scripts\dev\prepare-toolchain.ps1 (ASCII-копия Rust в
# C:\apphub-tools) и установленные npm-зависимости. Tauri сам загружает
# официальный NSIS и плагин nsis_tauri_utils при первой упаковке (нужна сеть).
# Подпись Authenticode настраивается отдельно (переменные окружения
# TAURI_SIGNING_PRIVATE_KEY/сертификат); без сертификата артефакты не подписаны.

[CmdletBinding()]
param(
    [switch]$SkipNsis,
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
Enable-AppHubNode | Out-Null
Enable-AppHubRust
$buildRoot = $AppHubRoot
if ($AppHubDrive -and (Test-Path (Join-Path $AppHubDrive 'package.json'))) {
    $buildRoot = "$($AppHubDrive)\"
}
Set-Location $buildRoot

if (-not $SkipBuild) {
    $tauriArgs = @('run', 'tauri', '--', 'build')
    if ($SkipNsis) { $tauriArgs += '--no-bundle' }
    $ErrorActionPreference = 'Continue'
    & npm.cmd @tauriArgs
    if ($LASTEXITCODE -ne 0) {
        throw "Сборка Tauri завершилась с кодом $LASTEXITCODE"
    }
    $ErrorActionPreference = 'Stop'
}

$releaseDir = Join-Path $AppHubRoot 'release'
New-Item -ItemType Directory -Force -Path $releaseDir | Out-Null

$targetDir = Join-Path $AppHubToolsDir 'target\release'
$exe = Join-Path $targetDir 'app-hub.exe'
if (-not (Test-Path $exe)) {
    throw "Не найден release-бинарник: $exe. Сначала выполните сборку без -SkipBuild."
}

# --- Portable ZIP -----------------------------------------------------------
$stageRoot = Join-Path $AppHubToolsDir 'portable-stage'
$portableRoot = Join-Path $stageRoot 'AppHub-Portable-x64'
if (Test-Path $portableRoot) { Remove-Item -Recurse -Force $portableRoot }
New-Item -ItemType Directory -Force -Path (Join-Path $portableRoot 'catalog') | Out-Null
Copy-Item -LiteralPath $exe -Destination (Join-Path $portableRoot 'AppHub.exe') -Force
# Tauri на Windows использует WebView2Loader.dll рядом с exe — без него portable-сборка не стартует.
$webviewLoader = Join-Path $targetDir 'WebView2Loader.dll'
if (-not (Test-Path $webviewLoader)) {
    throw "Не найден $webviewLoader (нужен для portable-сборки)."
}
Copy-Item -LiteralPath $webviewLoader -Destination (Join-Path $portableRoot 'WebView2Loader.dll') -Force
Copy-Item -LiteralPath (Join-Path $AppHubRoot 'catalog\apps.json') -Destination (Join-Path $portableRoot 'catalog\apps.json') -Force
Copy-Item -LiteralPath (Join-Path $AppHubRoot 'catalog\packages.json') -Destination (Join-Path $portableRoot 'catalog\packages.json') -Force

$portableReadmePath = Join-Path $AppHubRoot 'packaging\PORTABLE_README.txt'
if (-not (Test-Path $portableReadmePath)) {
    throw "Не найден $portableReadmePath (текст README.txt для portable-сборки)."
}
$portableReadme = (Get-Content -LiteralPath $portableReadmePath -Raw -Encoding UTF8).TrimEnd()
[System.IO.File]::WriteAllText(
    (Join-Path $portableRoot 'README.txt'),
    $portableReadme + "`r`n",
    (New-Object System.Text.UTF8Encoding($true))
)

$portableZip = Join-Path $releaseDir 'AppHub-Portable-x64.zip'
if (Test-Path $portableZip) { Remove-Item -Force $portableZip }
Compress-Archive -Path $portableRoot -DestinationPath $portableZip -CompressionLevel Optimal

# --- NSIS-установщик --------------------------------------------------------
$nsisDir = Join-Path $targetDir 'bundle\nsis'
$setupOut = Join-Path $releaseDir 'AppHub-Setup-x64.exe'
if ($SkipNsis) {
    Write-Host 'NSIS-установщик пропущен (-SkipNsis).' -ForegroundColor Yellow
} else {
    $setup = $null
    if (Test-Path $nsisDir) {
        $setup = Get-ChildItem -LiteralPath $nsisDir -Filter '*setup.exe' -ErrorAction SilentlyContinue |
            Sort-Object LastWriteTime -Descending | Select-Object -First 1
    }
    if (-not $setup) {
        throw "NSIS-установщик не найден в $nsisDir. Сборка Tauri с bundle target nsis не создала его."
    }
    Copy-Item -LiteralPath $setup.FullName -Destination $setupOut -Force
}

# --- release-notes.md и checksums.txt ---------------------------------------
$notes = Join-Path $AppHubRoot 'release-notes.md'
if (Test-Path $notes) {
    Copy-Item -LiteralPath $notes -Destination (Join-Path $releaseDir 'release-notes.md') -Force
}

$files = @()
if (Test-Path $setupOut) { $files += 'AppHub-Setup-x64.exe' }
$files += 'AppHub-Portable-x64.zip'
$lines = foreach ($name in $files) {
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $releaseDir $name)).Hash.ToLowerInvariant()
    "$hash  $name"
}
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText((Join-Path $releaseDir 'checksums.txt'), (($lines -join "`n") + "`n"), $utf8NoBom)

Write-Host 'Готово:' -ForegroundColor Green
Get-ChildItem -LiteralPath $releaseDir | Select-Object Name, Length, LastWriteTime | Format-Table -AutoSize

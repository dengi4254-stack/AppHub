# Отчёт Этапа 6 — безопасность и релиз

**Дата:** 2026-12-27  
**Статус:** прототип 0.1.0 (черновик 0.7.0-draft / релиз Этапа 6). Модель угроз и security-документация созданы; добавлены security-тесты; выполнен аудит зависимостей; собраны и проверены **неподписанные** релизные артефакты `AppHub-Setup-x64.exe` и `AppHub-Portable-x64.zip` с `checksums.txt` и `release-notes.md`. Проверка выполнена только на Windows 10 22H2 x64 (19045); Windows 11 x64, чистая Windows и реальные сторонние установщики не проверялись.  
**Артефакты:** `release/` (Setup EXE, Portable ZIP, `checksums.txt`, `release-notes.md`)  
**Документы:** `SECURITY.md`, `docs/THREAT_MODEL.md`, `docs/INSTALLER_BEHAVIOR.md`, `docs/TEST_PLAN.md`, `docs/ARCHITECTURE.md`, `README.md`, `CHANGELOG.md` (`0.8.0-draft`).

## 1. Итог кратко

| Направление | Результат |
|---|---|
| Модель угроз | `docs/THREAT_MODEL.md`: 25 угроз (T1–T25) с мерами, проверками и остаточными рисками; границы доверия, активы, акторы, что вне области |
| Security-документы | `SECURITY.md` (поддерживаемые версии, раскрытие уязвимостей, принципы, проверка артефактов, аудит), `docs/INSTALLER_BEHAVIOR.md`, `docs/TEST_PLAN.md`, `docs/RELEASE`-сведения в `release-notes.md` и README |
| Новые security-тесты | Rust: `downloads::policy::error_messages_do_not_leak_credentials_tokens_or_full_url` (ошибки URL не содержат логин/пароль/токен); `installs::manager::exe_installer_is_not_launched_without_explicit_confirmation` (prepare/отказ подтверждения/отмена не вызывают `ShellLauncher`) |
| Автотесты | Rust: **127 passed, 0 failed** (`downloads` 34: policy 7, github 1, integrity 4, manager 22; `installs` 27: archive 5, launcher 4, inventory 2, manager 16; `catalog` 29, `packages` 10, `updates` 3, `queue` 3, `storage` 5, `journal` 4, `settings` 6, `system` 4, `clock` 2). Vitest: 7 файлов, 48 тестов; `svelte-check` 0/0; `npm run build` успешно |
| Аудит зависимостей | `npm audit --json`: 0 уязвимостей (0/0/0/0/0). `cargo audit` (официальный RustSec `cargo-audit 0.23.0`): 0 уязвимостей; 3 информационных предупреждения `unmaintained` (RUSTSEC-2026-0370/0371/0372: `zvariant`, `zbus_names`, `zvariant_derive` — транзитивная Linux/Unix-ветка `zbus` через `tauri-plugin-opener`, в Windows-сборку не входит) |
| Релизная сборка | `scripts\dev\build-release.ps1` → `tauri build` (release, NSIS): exit 0; release-компиляция GNU-тулчейном заняла 36 мин 57 с; Tauri скачал официальные NSIS 3.13 и `nsis_tauri_utils 0.6.1` с GitHub `tauri-apps` (хэши проверены Tauri) |
| Артефакты | `release/AppHub-Setup-x64.exe` — **6 133 882 байт**; `release/AppHub-Portable-x64.zip` — **8 730 004 байт** (внутри `AppHub.exe` 29 096 579 байт, `WebView2Loader.dll` 160 880, `catalog/apps.json`, `catalog/packages.json`, `README.txt`); `release/checksums.txt`, `release/release-notes.md` |
| Подпись | Сертификат не предоставлен: `Get-AuthenticodeSignature` для `AppHub-Setup-x64.exe` и `app-hub.exe` — **NotSigned**; ожидается предупреждение SmartScreen, задокументировано |
| Portable-сборка | После исправления (см. §4) распакована во временный каталог, `AppHub.exe` запущен с изолированными `APP_HUB_*`: каталог 513 записей, миграции v1–v4, «Обновления» и «Очередь» — честные пустые состояния, ошибок консоли нет |
| NSIS-установщик | Проверен по сгенерированному `installer.nsi` и молчаливой установкой `/S` на Windows 10 19045: режим `currentUser`/`user`, каталог `%LOCALAPPDATA%\App Hub`, файлы/ярлыки/запись `HKCU\...\Uninstall\App Hub`; запуск установленного `app-hub.exe` (CDP: страница App Hub открывается); удаление `/S` очистило папку, ярлыки и запись реестра |
| Матрица ОС | Windows 10 22H2 x64 (19045) — проверено; Windows 11 x64 и чистая Windows 10 22H2 — **не проверялось**; ARM64 не заявляется; MSVC-тулчейн и подписанная сборка не проверялись |

## 2. Сделано

### 2.1. Безопасность и документация

- `docs/THREAT_MODEL.md` — активы, зоны доверия, акторы, таблица угроз T1–T25 (ZIP path traversal/symlink/дубликаты/лимиты, подмена файла и checksum, подпись, редиректы/URL/утечка токенов, запуск установщика без подтверждения, UAC/окна, оболочка/защита Windows, подделка версий обновлений, выход за папку, потеря данных при обновлении, резервная копия конфигурации, `UninstallString`, инвентаризация реестра, локальная БД, цепочка поставки, подмена релиза, поведение NSIS, самообновление), остаточные риски и порядок пересмотра.
- `SECURITY.md` — поддерживаемые версии, правила ответственного раскрытия (без секретов/персональных данных), принципы безопасности, проверка артефактов, аудит зависимостей, что не является гарантией, безопасная эксплуатация.
- `docs/INSTALLER_BEHAVIOR.md` — фактическое поведение NSIS-установщика App Hub (проверенное по `installer.nsi` и запуску), portable-сборки, сторонних установщиков EXE/MSI и деинсталляторов, явный список «что App Hub не делает никогда».
- `docs/TEST_PLAN.md` — автоматизированное покрытие, ручные сценарии (предпросмотр, Tauri E2E, безопасность), матрица ОС, критерии приёмки Этапа 6.
- `scripts/dev/build-release.ps1` — воспроизводимая сборка релиза: `npm run tauri build` (NSIS), portable ZIP (`AppHub.exe`, `WebView2Loader.dll`, `catalog/*`, `README.txt`), копирование NSIS-установщика как `AppHub-Setup-x64.exe`, `checksums.txt` SHA-256, копирование `release-notes.md`. Флаги `-SkipBuild`, `-SkipNsis`; работает из локального GNU-окружения через `env.ps1`/`subst Q:`. Файл в UTF-8 с BOM.
- `release-notes.md` — состав, установка/удаление/восстановление, ограничения, неподписанность, контрольные суммы.

### 2.2. Security-тесты и проверки кода

- `downloads/policy.rs`: новый тест проверяет, что сообщения об ошибках для URL с `user:super-secret-token@…`, `?token=abc123`, нестандартным портом, некорректным URL и `Location` не содержат логин/пароль/токен/фрагменты.
- `installs/manager.rs`: новый тест `exe_installer_is_not_launched_without_explicit_confirmation` — `prepare` EXE не вызывает `ShellLauncher`; отказ подтверждения без `accept_risks` не вызывает его; `cancel` плана не вызывает его и оставляет запись в журнале. Вместе с прежними тестами (`portable_install...`, `installer_results...`, `special_review_flags...`, `queue_plan...`) подтверждает, что установщик запускается только после явного подтверждения.
- Аудит кода: `runas` встречается только в `installs/launcher.rs` как повторный `ShellExecuteExW` после `ERROR_ELEVATION_REQUIRED`; `ShellExecuteExW` вызывается только из `ShellLauncher` (установщики, деинсталлятор, запуск Portable); нет кода изменения Defender/SmartScreen/UAC/Firewall/оболочки/автозапуска; `tauri.conf.json`/capabilities не запрашивают прав администратора; `build.rs` не задаёт `requireAdministrator`.
- Проверено по сгенерированному NSIS: `INSTALLMODE currentUser`, `RequestExecutionLevel user`, установка в `%LOCALAPPDATA%\App Hub`, WebView2 `downloadBootstrapper` (`/silent` — официальный bootstrapper Microsoft).

### 2.3. Аудит зависимостей

- **npm:** `npm.cmd audit --json` — `info 0, low 0, moderate 0, high 0, critical 0, total 0`.
- **Rust:** официальный бинарник RustSec `cargo-audit 0.23.0` (скачан из `github.com/rustsec/rustsec` releases) запущен по `src-tauri/Cargo.lock`: `vulnerabilities.found=false, count=0`; информационные `unmaintained`: RUSTSEC-2026-0371 `zbus_names 4.3.5`, RUSTSEC-2026-0370 `zvariant 5.15.1`, RUSTSEC-2026-0372 `zvariant_derive 5.15.1` (по `Cargo.lock` зависят от `tauri-plugin-opener` → `zbus`, Unix-ветка; в Windows-сборку не компилируются). Уязвимостей нет; исправлений не требовалось.

### 2.4. Релизная сборка

- Команда: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-release.ps1`.
- `tauri build` (release, `targets: ["nsis"]`): `Finished release profile [optimized] target(s) in 36m 57s`; предупреждение компилятора только известное `.rsrc merge failure` GNU-линкера; Tauri скачал `nsis-3.13.zip` и `nsis_tauri_utils-v0.6.1.zip` с официальных релизов `tauri-apps` (с проверкой хэша) и собрал `App Hub_0.1.0_x64-setup.exe` (5,85 MiB), скопирован как `release/AppHub-Setup-x64.exe`.
- Portable-сборка пересобрана после исправления (`-SkipBuild -SkipNsis`): `release/AppHub-Portable-x64.zip` (8 730 004 байт) с `AppHub.exe`, `WebView2Loader.dll`, `catalog/apps.json`, `catalog/packages.json`, `README.txt`; внутренний `AppHub.exe` идентичен release-бинарнику (29 096 579 байт).
- `release/checksums.txt` (SHA-256, формат `sha256sum`):
  - `d30dbc2c1934a451857ba56cb06ab066a60e4952c8bd22cd0119b87ed55beff8  AppHub-Setup-x64.exe`
  - `94641eee0531ce96c66971ab5a9dafd218786c7e0ead56778e06308f538d5728  AppHub-Portable-x64.zip`
  Повторное вычисление `Get-FileHash` совпало с `checksums.txt`.
- Подпись: `Get-AuthenticodeSignature` для EXE — `NotSigned`; для ZIP подпись не применима; ожидаемое предупреждение SmartScreen задокументировано в `release-notes.md`/`SECURITY.md`.

### 2.5. Проверка артефактов на Windows 10 22H2 x64 (19045)

- **Portable ZIP:** распакован в `%TEMP%\opencode\stage6-portable`; `AppHub-Portable-x64\AppHub.exe` запущен с `APP_HUB_DB_PATH`/`APP_HUB_DOWNLOAD_DIR`/`APP_HUB_APPS_DIR`/`WEBVIEW2_USER_DATA_FOLDER` во временном каталоге и `--remote-debugging-port=9333`, без переопределения путей каталога/индекса (проверено чтение `catalog/*` рядом с exe):
  - окно App Hub открылось, каталог 513 записей; в SQLite миграции `v1 catalog_core`, `v2 downloads`, `v3 installs`, `v4 queue_and_updates`, таблица `apps` — 513;
  - «Настройки» показывают теги миграций `v1…v4`; «Обновления» — «Проверять обновления не для чего»; «Очередь и загрузки» — «Очередь пуста»; ошибок консоли нет.
- **NSIS-установщик:** `%LOCALAPPDATA%\App Hub` и запись реестра до проверки отсутствовали. Запуск `AppHub-Setup-x64.exe /S` → exit 0; созданы `%LOCALAPPDATA%\App Hub\app-hub.exe` (29 096 579), `WebView2Loader.dll` (160 880), `catalog\apps.json` (3 012 277), `catalog\packages.json` (604), `uninstall.exe` (81 035); ярлыки `Desktop\App Hub.lnk` и `Start Menu\Programs\App Hub.lnk`; запись `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\App Hub` (`DisplayName App Hub`, `DisplayVersion 0.1.0`, `Publisher apphub`, `InstallLocation`, `UninstallString`).
- **Запуск установленного приложения:** `%LOCALAPPDATA%\App Hub\app-hub.exe` с изолированными `APP_HUB_*` → процесс работает, CDP-страница `App Hub` (`http://tauri.localhost/#queue`) открывается; остановлен после проверки.
- **Удаление:** `uninstall.exe /S` → exit 0; папка `%LOCALAPPDATA%\App Hub`, ярлыки рабочего стола и меню «Пуск», запись `HKCU\...\Uninstall\App Hub` удалены.
- Артефакты проверки (`%LOCALAPPDATA%\local.apphub.desktop` с кэшем WebView2, временные каталоги, `subst Q:`) удалены; `%APPDATA%\local.apphub.desktop` и `%LOCALAPPDATA%\App Hub` отсутствуют.

## 3. Проблемы и решения

- **Portable ZIP не запускался после первой упаковки.** Tauri-сборка для Windows требует `WebView2Loader.dll` рядом с `app-hub.exe` (NSIS-шаблон включает его сам, а первая версия `build-release.ps1` копировала только exe и `catalog/`). Процесс завершался без окна/CDP. Исправлено: скрипт копирует `WebView2Loader.dll` из `target\release` в portable-папку (с ошибкой, если файла нет), `README.txt`/`release-notes.md` обновлены; ZIP пересобран, `checksums.txt` пересчитан, portable-сборка проверена запуском.
- **Долгая release-компиляция GNU-тулчейном.** Первая release-сборка с нуля заняла 36 мин 57 с (оптимизация ~300 crates, один поток на некоторых крейтах). Для повторных упаковок без пересборки предусмотрены `-SkipBuild`/`-SkipNsis`.
- **Информационные `unmaintained` в `cargo audit`.** Не уязвимости; относятся к `zbus`-ветке `tauri-plugin-opener` для Linux. Удалить без смены/патча зависимости нельзя; зафиксировано в `SECURITY.md`/отчёте; на Windows не компилируется.
- **Подпись.** Сертификат отсутствует; подпись не имитировалась. `NotSigned` и предупреждение SmartScreen явно указаны в release notes/SECURITY.
- **Лишние каталоги в portable ZIP.** `Compress-Archive` сохраняет структуру с корневой папкой `AppHub-Portable-x64`, как и задокументировано в release notes; лишних файлов нет.

## 4. Не проверялось

- **Windows 11 x64** и **чистая Windows 10 22H2 x64** без инструментов разработчика/кэшей — нет доступа к машинам; проверка только на рабочей Windows 10 19045.
- **MSVC-тулчейн, подписанные сборки Authenticode, SmartScreen на реальном чистом профиле** — сертификата и MSVC нет; сборка GNU-тулчейном в `C:\apphub-tools`.
- **Загрузка WebView2 bootstrapper** — Runtime уже установлен; сценарий отсутствующего WebView2 не проверялся.
- **Реальные сторонние установщики EXE/MSI и реальные пакеты из индекса** — не запускались (индекс пуст; проверки на фиктивных исполнителях/тестовых ZIP).
- **ARM64, автообновление App Hub, сетевая проверка обновлений, независимый пентест/фаззинг, воспроизводимая побитовая сборка** — не выполнялись/не реализованы.

## 5. Следующие шаги

1. Получить код-сертификат Authenticode (и, при необходимости, настроить подпись установщика и exe), проверить SmartScreen на чистом профиле.
2. Проверить установщик и portable-сборку на чистых Windows 10 22H2 x64 и Windows 11 x64 (с отсутствующим/устаревшим WebView2), зафиксировать build/WebView2/результаты по шаблону `docs/STAGE6_REPORT.md`.
3. Настроить MSVC-сборку/CI, публикацию релизов с контрольными суммами и безопасное обновление самого App Hub (подписанный манифест).
4. Наполнить `catalog/packages.json` официальными проверенными пакетами и провести ручную проверку реальной загрузки/установки/обновления на тестовом стенде с согласия пользователя.
5. Пересмотреть модель угроз при добавлении сетевой проверки обновлений, автообновления и новых адаптеров пакетов.

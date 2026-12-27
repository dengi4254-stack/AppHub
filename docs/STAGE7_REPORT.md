# Отчёт Этапа 7 — проверенные пакеты, CI и уведомление об обновлении App Hub

**Дата:** 2026-12-27  
**Статус:** прототип 0.1.0 (черновик 0.9.0-draft). Индекс `catalog/packages.json` наполнен двумя проверенными официальными пакетами (zoxide, FilesMate); `zoxide` вручную проверен через App Hub на Windows 10 22H2 x64 (19045); сгенерирован ключ подписи манифеста обновлений App Hub (вне репозитория); реализована проверка обновления App Hub в режиме «только уведомление»; CI-workflow для MSVC обновлён (не запускался); удалён `tauri-plugin-opener` (устранена зависимость от уязвимого `zbus` в Linux-ветке, открытие ссылок заменено собственной командой); релизные артефакты пересобраны; обновлены модель угроз и документация.  
**Документы:** `docs/RELEASE.md`, `docs/UPDATE_DESIGN.md`, `docs/THREAT_MODEL.md`, `SECURITY.md`, `docs/TEST_PLAN.md`, `docs/ARCHITECTURE.md`, `README.md`, `CHANGELOG.md`, `release-notes.md`, `packaging/PORTABLE_README.txt`.  
**Артефакты:** `release/` (Setup EXE, Portable ZIP, `checksums.txt`, `release-notes.md`); ключ подписи — вне репозитория: `C:\Users\Жека\Documents\AppHub-release-signing\` (приватный ключ и пароль; **не коммитить и не публиковать**).

## 1. Входные решения владельца

1. Authenticode: **остаёмся без подписи** (сертификат не предоставляется).
2. Проверки: **Windows 10 22H2** (Windows 11 и чистая Windows — не проверяются).
3. Канал обновлений App Hub: публичный GitHub-репозиторий `https://github.com/dengi4254-stack/AppHub`; режим **«только уведомление»** (без автозагрузки/автоустановки); ключ подписи манифеста сгенерировать самостоятельно.
4. Разрешены сетевая проверка официальных релизов `zoxide`/`keel`/`filesmate` и ручная установка `zoxide`.

## 2. Итог кратко

| Направление | Результат |
|---|---|
| Индекс пакетов | `catalog/packages.json`: 2 проверенные записи — `zoxide 0.11.0` (5,78×10⁵ байт, SHA-256 `cfc6e70f…25c6e8`) и `FilesMate Polish454` (44 101 177 байт, SHA-256 `69d06514…caa5f8`); обе — Portable ZIP из официальных GitHub Releases. `keel` не включён: `github.com/Runitupshawty/keel` → HTTP 404 |
| Исправление схемы | `PackageSource::GitHubRelease` теперь явно имеет `#[serde(rename = "github_release")]` (раньше принимался только `git_hub_release`); добавлен тест разбора литерального JSON |
| Ручная установка `zoxide` | Через приложение Tauri (CDP E2E, изолированные `APP_HUB_*`): карточка → пакет → «Скачать» (SHA-256 совпал) → «Распаковать (Portable ZIP)» → подтверждение плана → установка → запуск → подтверждение удаления → список установленных пуст; ошибок консоли нет |
| `FilesMate` | Только проверка ассета: SHA-256 совпал с `digest` GitHub и `SHA256SUMS.txt` релиза; установка/запуск не выполнялись; тег содержит `test-beta` (помечено в индексе) |
| Ключ подписи манифеста | Сгенерирован `tauri signer generate` (Tauri CLI): `apphub-updater.key` (348 символов, base64, пароль), `apphub-updater.key.pub`; публичный ключ встроен в `src-tauri/src/app_update.rs` (`PUBLIC_KEY_B64`), приватный ключ и пароль лежат вне репозитория. Проверено, что `tauri signer sign` работает с секретами через `TAURI_SIGNING_PRIVATE_KEY`/`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` |
| Проверка обновления App Hub | `src-tauri/src/app_update.rs` + команда `check_app_update` + секция в «Настройках» + баннер: `latest.json`/`latest.json.sig` с `github.com/dengi4254-stack/AppHub/releases/latest/download/`, домены только GitHub, редиректы ≤5, лимиты 64 КиБ/8 КиБ, таймаут 20 с, minisign-проверка **до** разбора JSON, строгое сравнение версий, без загрузки/установки. 9 юнит-тестов; E2E UI: реальный запрос даёт честный HTTP 404 (репозиторий не опубликован), ветка `update_available` проверена инъекцией состояния |
| CI (MSVC) | `.github/workflows/build-windows.yml`: job `windows-x64` (`npm ci`, `check`, `test`, `cargo test --lib`, `tauri build --bundles nsis`, portable ZIP/checksums, подпись `latest.json` по тегу `v*`, artifact) и `publish-draft-release` (черновик GitHub Release по тегу `v*`). YAML разобран `js-yaml`; **workflow не запускался** |
| Удаление `tauri-plugin-opener` | В ходе повторного аудита база RustSec содержала `RUSTSEC-2026-0724` в `zbus 5.19.0` (Linux/BSD-ветка `tauri-plugin-opener 2.7.3`, DoS; исправлено в `zbus >= 6.9.0`, стабильного плагина с ним нет). Плагин удалён; внешние ссылки открывает `open_external_url` (только HTTPS-URL с полным доменом, `ShellExecuteW("open", …)`); `zbus`/`zvariant`/`zbus_names` и `unmaintained`-предупреждения исчезли из `Cargo.lock` |
| Аудит зависимостей | `npm audit`: 0 уязвимостей; `cargo audit 0.23.0` (база 2026-12-27): **0 уязвимостей, 0 предупреждений** (`Cargo.lock`, 414 зависимостей) — после удаления `tauri-plugin-opener` |
| Автотесты | Rust: **138 passed, 0 failed** (`app_update` 9, `packages` 11, `installs::launcher` 5 и др.); Vitest: 7 файлов / 48 тестов; `svelte-check` 0/0; `npm run build` успешно |
| Релизная пересборка | См. §3.8 (артефакты `release/` пересобраны из текущего кода; не подписаны Authenticode) |
| Матрица ОС | Windows 10 22H2 x64 (19045) — проверено; Windows 11 x64, чистая Windows 10, MSVC/CI — **не проверялись** (Windows 11 — по решению владельца) |

## 3. Сделано

### 3.1. Проверка пакетов и индекс `catalog/packages.json`

- `zoxide`: официальный релиз `ajeetdsouza/zoxide` `v0.11.0`; ассет `zoxide-0.11.0-x86_64-pc-windows-msvc.zip` — 578 744 байт, `digest` GitHub `sha256:cfc6e70f4daa794502023f90eb810756e678e90c7c98d8b95e55c26daa25c6e8` совпал со скачанным файлом; внутри `zoxide.exe` (1 395 712 байт, Authenticode `NotSigned`) и документация. Запись: `id = zoxide-win-x64-0-11-0`, `kind = portable_zip`, `version = 0.11.0`, `executable = zoxide.exe`, `license = MIT`, `release_notes` и `notes` с источником/датой проверки.
- `FilesMate`: официальный релиз `DieDust/FilesMate` с тегом `v0.1.0-test-beta.20261227.polish454` (GitHub `prerelease = false`, но тег содержит `test-beta`); ассет `FilesMate-Polish454-Portable-x64.zip` — 44 101 177 байт, `digest` GitHub `sha256:69d06514286e963228815c13c69a297aa0aca75b01faece79dd3b97b40caa5f8` совпал со скачанным файлом и `SHA256SUMS.txt` релиза; внутри 42 записи, включая `filesmate-rust.exe`, вспомогательные exe и лицензии. Запись: `id = filesmate-polish454-portable-x64`, `kind = portable_zip`, `version = 0.1.0-test-beta.20261227.polish454`, `executable = filesmate-rust.exe`, `license = Apache-2.0`; в `notes` явно указано, что установка/запуск не выполнялись.
- `keel`: официальный репозиторий из карточки каталога `Runitupshawty/keel` отвечает HTTP 404 (у пользователя `Runitupshawty` только `clipfile`, `matchmark`, `WinRust`). Пакет **не добавлен**, причина зафиксирована в `notes` индекса и документации. Никакие сторонние зеркала не использовались.
- Попутно исправлена ошибка: `PackageSource::GitHubRelease` сериализовался как `github_release`, но без `#[serde(rename = "github_release")]` serde ожидал `git_hub_release`; реальный индекс не загружался (ошибка «unknown variant `github_release`»). Добавлен `#[serde(rename = "github_release")]` и тест `parses_literal_github_release_manifest_json`; после пересборки debug-бинарника индекс в UI загрузился (2 записи).
- `catalog/apps.json` и `Rust_Windows_10_11_Catalog_Edition_2/` не изменялись. `generated_at`/`notes` индекса обновлены.

### 3.2. Ручная проверка `zoxide` в приложении Tauri

Изолированный запуск debug-бинарника (собран GNU-тулчейном после исправления `github_release`) с `APP_HUB_CATALOG_PATH`, `APP_HUB_PACKAGES_PATH`, временными `APP_HUB_DB_PATH`, `APP_HUB_DOWNLOAD_DIR`, `APP_HUB_APPS_DIR`, `WEBVIEW2_USER_DATA_FOLDER` и CDP-портом 9333; для отображения UI использовался Vite dev-сервер (Tauri debug `devUrl`).

Сценарий (CDP-скрипт, вывод `steps`: `package-visible`, `downloaded`, `installed`, `launched`, `uninstalled`; `errors: []`):

1. Карточка `#card/zoxide` → «Требования и совместимость»: виден пакет «zoxide 0.11.0 (Windows x64, Portable ZIP)», 565 КБ, SHA-256 опубликован, источник `GitHub Releases · ajeetdsouza/zoxide @ v0.11.0`.
2. «Скачать»: загрузка через движок App Hub, статус «Скачано · SHA-256 совпал» (сверка с `digest` GitHub), появилась кнопка «Распаковать (Portable ZIP)».
3. «Распаковать (Portable ZIP)» → план установки `zoxide 0.11.0`: чекбокс принятия риска (файл не подписан Authenticode), после отметки — «Подтвердить и распаковать».
4. Установка: статус «Установлено», `Файл запуска: …\apps\zoxide\zoxide-win-x64-0-11-0\zoxide.exe`.
5. Страница «Установлено»: строка `zoxide`; «Запустить» → «Команда запуска передана системе.» (запуск без ожидания, консольная утилита без аргументов).
6. «Удалить» → подтверждение «Удалить папку установки?» → «Подтвердить удаление» → «Через App Hub пока ничего не установлено».

После сценария временный каталог с БД/загрузками/установкой/WebView2 и загруженный официальный архив удалены; `%LOCALAPPDATA%\local.apphub.desktop` и `%APPDATA%\local.apphub.desktop` отсутствуют. Системные каталоги, реестр и сторонние установщики не затрагивались. `FilesMate` не устанавливался и не запускался (только проверка ассета); `keel` недоступен.

### 3.3. Ключ подписи манифеста обновлений

- Команда: `npm.cmd run tauri -- signer generate -w C:\Users\Жека\Documents\AppHub-release-signing\apphub-updater.key -p <пароль> --ci -f` (пароль сгенерирован локально случайно и сохранён в `apphub-updater.password.txt` рядом; в отчёт и репозиторий не попадает).
- Файлы: `apphub-updater.key` (348 символов, одна строка base64, зашифрован паролем), `apphub-updater.key.pub` (публичный ключ; base64 от двух строк minisign, key id `D66644E731462F73`), `apphub-updater.password.txt`.
- Публичный ключ встроен в `src-tauri/src/app_update.rs` в виде `PUBLIC_KEY_B64 = "dW50cnVzdGVk…"` (значение совпадает с `.key.pub`).
- Проверено: `tauri signer sign --app-version 0.2.0` с `TAURI_SIGNING_PRIVATE_KEY` (содержимое ключа) и `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` создаёт `.sig` (base64 от 4-строчной minisign-подписи, алгоритм `ED`); встроенный публичный ключ успешно проверяет такую подпись в тесте.
- Для CI владельцу нужно добавить в GitHub Secrets: `TAURI_SIGNING_PRIVATE_KEY` (содержимое `apphub-updater.key`) и `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (содержимое `apphub-updater.password.txt`), а также сделать офлайн-резервную копию обоих файлов. В репозитории ключа и пароля нет (проверено поиском по файлам проекта).

### 3.4. Проверка обновления App Hub (режим «только уведомление»)

- Новый модуль `src-tauri/src/app_update.rs`: `RELEASES_URL`, `MANIFEST_URL`, `SIGNATURE_URL` (фиксированный репозиторий `dengi4254-stack/AppHub`), `PUBLIC_KEY_B64`, `ALLOWED_HOSTS` (`github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`), `MAX_MANIFEST_BYTES = 64 КиБ`, `MAX_SIGNATURE_BYTES = 8 КиБ`, `REQUEST_TIMEOUT = 20 с`, `MAX_REDIRECTS = 5`.
- `check_for_update` → `check_with_key`: загрузка `latest.json` и `latest.json.sig` через общий `ReqwestTransport` (HTTPS-only, без автоматических редиректов; пул редиректов вручную с проверкой политикой), проверка minisign (`minisign-verify 0.3.2`, `allow_legacy = false`) до разбора JSON, `deny_unknown_fields`, проверка `schema == 1`, `VersionKey::parse` для версии, лимит заметок 4000 символов, сравнение через `compare_versions` (`update_available` / `up_to_date` / `installed_newer`), при любой ошибке — `unavailable` с сообщением и без `latest_version`/`notes`.
- Команда Tauri `check_app_update` (`AppState.app_update_transport`), `open_external_url` (замена плагина opener), поле `AppUpdateReport` в `src/lib/types.ts`, `checkAppUpdate()` в `src/lib/api.ts`, состояние и метод в `appState.svelte.ts`, секция «Обновление App Hub» в `SettingsPage.svelte`, баннер о доступной версии в `App.svelte`.
- В браузерном предпросмотре проверка возвращает `unavailable` с пояснением, что нужен Tauri-клиент; сеть не используется.
- Тесты (`app_update::tests`, 9): реальная подпись Tauri встроенным ключом; статусы версий; подмена манифеста/не-JSON отклоняются до разбора; чужой ключ; подписанные неверная версия и неподдерживаемая схема; редирект на `evil.example` блокируется; допустимый редирект на `objects.githubusercontent.com`; HTTP 404, превышение размера, сетевая ошибка, ошибка загрузки подписи; запросы только к двум URL (никаких установщиков); корректность констант и ключа.
- Живая проверка: `GET https://api.github.com/repos/dengi4254-stack/AppHub` → **404** (и `/releases` → 404); кнопка в «Настройках» в Tauri показывает «Не удалось проверить обновление: Не удалось получить манифест обновления: сервер вернул HTTP 404. Ничего не скачано и не установлено; работу можно продолжать.». Ветка `update_available` проверена CDP-инъекцией состояния (`version 0.2.0`, заметки, кнопка «Открыть страницу релиза», баннер) — UI отрисовался, ошибок консоли нет. Кнопка открытия релиза не нажималась (чтобы не открывать браузер на 404-страницу).
- Формат манифеста, порядок релиза и ограничения — в `docs/UPDATE_DESIGN.md`.

### 3.5. CI-workflow

`.github/workflows/build-windows.yml`:
- `windows-x64` (`windows-latest`, `contents: read`): checkout, setup-node 22 с кэшем npm, `npm ci`, `npm.cmd run check`, `npm.cmd test`, `cargo test --lib` (MSVC), `npm.cmd run tauri -- build --bundles nsis`, упаковка `release/` (Setup EXE, portable ZIP с `WebView2Loader.dll` + `catalog/*` + `packaging/PORTABLE_README.txt` как `README.txt`, `checksums.txt`, `release-notes.md`), при теге `v*` — формирование и подпись `latest.json` (`tauri signer sign --app-version`), информационная проверка Authenticode, `upload-artifact@v4` (`app-hub-windows-x64`, 14 дней).
- `publish-draft-release` (`needs: windows-x64`, только тег `v*`, `ubuntu-latest`, `contents: write`): скачивает artifact, проверяет наличие файлов и через `gh release create --draft` создаёт **черновик** релиза с 6 файлами; публикация — вручную.
- YAML проверен `js-yaml` (jobs `windows-x64`, `publish-draft-release`; триггеры `push`/`pull_request`/`workflow_dispatch`; шаги читаются). **Workflow не запускался** — нет GitHub-доступа и MSVC; синтаксис выражений GitHub Actions и поведение на runner не проверялись.
- Порядок первого релиза и секреты описаны в `docs/RELEASE.md` и `docs/UPDATE_DESIGN.md`.

### 3.6. Удаление `tauri-plugin-opener` и устранение `RUSTSEC-2026-0724`

- При повторном `cargo audit` (база RustSec обновлена 2026-12-27) найдена уязвимость `RUSTSEC-2026-0724` (CVSS 3.1: DoS через неизвестные поля D-Bus) в `zbus 5.19.0`; исправлено в `zbus >= 6.9.0`. Цепочка: `tauri-plugin-opener 2.7.3` → `zbus ^5.9` только для `cfg(any(target_os = "linux", dragonfly, freebsd, netbsd, openbsd))`; в Windows-сборку `zbus` не входит. Стабильной версии `tauri-plugin-opener` с `zbus >= 6.9` нет (только `3.0.0-alpha.3`).
- Решение: удалить `tauri-plugin-opener` из `Cargo.toml`/`package.json` и `opener:default` из `capabilities/default.json`; открытие ссылок реализовано своей командой `open_external_url` → `installs::launcher::open_external_url`: `policy::validate_https_url` (только https, полный домен, без логина/пароля, IP/localhost, нестандартного порта), затем `ShellExecuteW("open", url, …)`; ошибки при коде ≤ 32. Добавлен тест на отклонение http/file/javascript/IP/localhost/логина/порта.
- После удаления: `cargo audit` — `vulnerabilities.found = false`, `count = 0`, `warnings` пусты (414 зависимостей); `npm audit` — 0; `zbus`/`zvariant`/`zbus_names`/`zvariant_derive` в `Cargo.lock` отсутствуют. Итог отражён в `docs/THREAT_MODEL.md` (T21/T22/T25/T26), `SECURITY.md`, `docs/TEST_PLAN.md`.

### 3.7. Документация и упаковка

- Обновлены: `README.md`, `SECURITY.md`, `docs/THREAT_MODEL.md` (T1–T26, риски, границы), `docs/TEST_PLAN.md`, `docs/ARCHITECTURE.md`, `docs/RELEASE.md`, `docs/UPDATE_DESIGN.md` (из проекта в описание реализации), `release-notes.md` (0.9.0-draft), `packaging/PORTABLE_README.txt`, `CHANGELOG.md` (`0.9.0-draft`).
- `scripts/dev/build-release.ps1` теперь берёт текст `README.txt` для portable ZIP из `packaging/PORTABLE_README.txt` (единый источник для локальной сборки и CI), а не из встроенной строки; файл скрипта остаётся UTF-8 с BOM.
- `docs/STAGE6_REPORT.md` оставлен историческим отчётом предыдущего этапа; актуальные артефакты и проверки — в этом отчёте.

### 3.8. Релизная пересборка

- Команда: `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-release.ps1` (локальный GNU-тулчейн). Release-сборка после удаления зависимостей (`tauri-plugin-opener`/`zbus`) заняла 11 мин 27 с, финальная пересборка после правки текстов UI и описаний — **5 мин 07 с** (GNU-тулчейн); предупреждение только известное `.rsrc merge failure` GNU-линкера. Tauri собрал NSIS `App Hub_0.1.0_x64-setup.exe` (5,84 MiB) и portable ZIP; `README.txt` внутри ZIP взят из `packaging/PORTABLE_README.txt` (0.9.0-draft).
- Артефакты `release/` (повторное вычисление `Get-FileHash` совпало с `release/checksums.txt`):
  - `AppHub-Setup-x64.exe` — **6 125 233 байт**, SHA-256 `08b09b2e47fe9b2099c87ba17c9906070789e5de66b2bdd3cfc0be6ddeed0e7a`; `Get-AuthenticodeSignature` → `NotSigned`.
  - `AppHub-Portable-x64.zip` — **8 683 960 байт**, SHA-256 `dbb0e1bdb1a66911a68cfee62cb8e83647a8077cfb66b5a705beafb427b03bc5`. Внутри: `AppHub-Portable-x64/AppHub.exe` 28 846 017 байт (SHA-256 `86a12800759bddb8e5079df119cfd8487800584629949d9f71bb0a0e91ce2b9c`), `WebView2Loader.dll` 160 880, `catalog/apps.json` 3 012 277, `catalog/packages.json` 3 432 (две проверенные записи), `README.txt` 1 574.
  - `release/release-notes.md` — 11 972 байт, идентичен корневому `release-notes.md`.
- **Проверка portable-артефакта (Windows 10 22H2 x64, 19045):** ZIP распакован во временный каталог; `AppHub.exe` запущен с временными `APP_HUB_DB_PATH`/`APP_HUB_DOWNLOAD_DIR`/`APP_HUB_APPS_DIR`/`WEBVIEW2_USER_DATA_FOLDER` и **без** переопределения путей каталога/индекса (читаются ресурсы рядом с exe). Каталог 513 записей, миграции `v1 catalog_core`…`v4 queue_and_updates`; «Настройки»: «2 записей · …\catalog\packages.json», схема БД v4; карточка `zoxide` показывает пакет `zoxide 0.11.0 (Windows x64, Portable ZIP)` с SHA-256 и официальным источником; кнопка «Проверить обновление App Hub» вернула «Не удалось проверить обновление: Не удалось получить манифест обновления: сервер вернул HTTP 404. Ничего не скачано и не установлено; работу можно продолжать.»; ошибок консоли нет.
- **Проверка NSIS-артефакта:** `AppHub-Setup-x64.exe /S` → exit 0; установлено в `%LOCALAPPDATA%\App Hub`: `app-hub.exe` 28 846 017, `WebView2Loader.dll` 160 880, `catalog\apps.json` 3 012 277, `catalog\packages.json` 3 432, `uninstall.exe` 81 035; созданы ярлык на рабочем столе и запись `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\App Hub`. Запуск установленного `app-hub.exe` с изолированным `APP_HUB_DB_PATH` → процесс работает, CDP-страница `App Hub` (`http://tauri.localhost/`) открывается; остановлен. `uninstall.exe /S` → exit 0; папка установки, ярлыки (рабочий стол и «Пуск») и запись реестра удалены.
- Артефакты проверки (временные каталоги, staging `C:\apphub-tools\portable-stage`, `%LOCALAPPDATA%\local.apphub.desktop`, `%APPDATA%\local.apphub.desktop`, `subst Q:`, Vite dev-сервер, порты 1420/9333) очищены; `release/` содержит только 4 итоговых файла.

## 4. Проверено

- Rust: `scripts\dev\test-rust.ps1` → `cargo test --lib`: **138 passed, 0 failed** (включая `app_update` 9, `packages` 11, `installs::launcher` 5). Предупреждение компилятора только известное `.rsrc merge failure` GNU-линкера.
- Frontend: `npm.cmd run check` → 0 ошибок / 0 предупреждений; `npm.cmd test` → 7 файлов, 48 тестов; `npm.cmd run build` → успешно.
- `cargo audit 0.23.0` → 0 уязвимостей, 0 предупреждений (414 зависимостей); `npm audit` → 0 уязвимостей.
- `js-yaml` разобрал `.github/workflows/build-windows.yml` без ошибок.
- Пакеты: скачаны официальные ассеты `zoxide` и `FilesMate`, SHA-256 совпали с `digest` GitHub (и `SHA256SUMS.txt` для FilesMate); `keel` репозиторий 404.
- Tauri E2E `zoxide` (debug, CDP): шаги `package-visible → downloaded → installed → launched → uninstalled`, ошибок консоли нет; индекс после исправления `github_release` загрузился (2 записи).
- Tauri E2E обновления App Hub: реальный запрос к GitHub вернул 404 и UI показал честное сообщение; ветка `update_available` (инъекция состояния) отрисовала баннер, заметки и кнопку релиза; ошибок консоли нет.
- Подпись: `tauri signer sign` с приватным ключом и паролем (через файл и через `TAURI_SIGNING_PRIVATE_KEY`/`_PASSWORD`) создаёт `.sig`; встроенный публичный ключ проверяет подпись в юнит-тесте; подмена отклоняется.
- Релизная пересборка (`scripts\dev\build-release.ps1`, GNU; финальная сборка 5 мин 07 с, после удаления зависимостей — 11 мин 27 с): `release/AppHub-Setup-x64.exe` — 6 125 233 байт, SHA-256 `08b09b2e47fe9b2099c87ba17c9906070789e5de66b2bdd3cfc0be6ddeed0e7a` (`NotSigned`); `release/AppHub-Portable-x64.zip` — 8 683 960 байт, SHA-256 `dbb0e1bdb1a66911a68cfee62cb8e83647a8077cfb66b5a705beafb427b03bc5` (внутри `AppHub.exe` 28 846 017, `WebView2Loader.dll`, `catalog/apps.json`, `catalog/packages.json` 3 432 с двумя записями, `README.txt` 0.9.0-draft); `checksums.txt` совпал с `Get-FileHash`; portable ZIP и NSIS `/S` установка → запуск → `/S` удаление проверены на Windows 10 22H2 x64 (19045); подробности — `docs/STAGE7_REPORT.md` §3.8.
- Артефакты проверки (временные каталоги, загруженные ассеты, `Q:`-subst, `%LOCALAPPDATA%\local.apphub.desktop`, `%APPDATA%\local.apphub.desktop`, Vite dev-сервер) очищены; в репозитории нет приватного ключа/пароля.

## 5. Не проверялось

- **Живой GitHub-канал обновлений:** репозиторий `https://github.com/dengi4254-stack/AppHub` отвечает HTTP 404 (не создан/не опубликован или приватный). Реальные `latest.json`/`latest.json.sig` из GitHub Releases и переход по кнопке «Открыть страницу релиза» не проверялись; проверены подписанные тестовые манифесты и UI.
- **GitHub Actions workflow и MSVC-сборка:** не запускались (нет GitHub-доступа/MSVC). Сборка и подпись манифеста проверены локально только в GNU-окружении; синтаксис выражений Actions не проверялся.
- **Windows 11 x64 и чистая Windows 10 22H2** — не проверялись (решение владельца: проверки на Windows 10 22H2). ARM64 не поддерживается.
- **FilesMate:** установка, запуск и удаление не выполнялись (только проверка ассета); тег релиза содержит `test-beta`. **Реальные EXE/MSI-установщики** не запускались.
- **Authenticode/SmartScreen:** подпись отсутствует по решению владельца; SmartScreen на чистом профиле не проверялся; `zoxide.exe` не подписан.
- **Ротация ключа подписи**, фоновые проверки обновлений, автоскачивание/автоустановка обновлений App Hub — не реализованы/не проверялись.
- Независимый аудит/фаззинг, воспроизводимая побитовая сборка — не проводились.

## 6. Проблемы и решения

- **`github_release` не разбирался в реальном JSON.** Enum без `rename` ожидал `git_hub_release`, из-за чего UI показывал ошибку индекса. Исправлено `#[serde(rename = "github_release")]` + тест; индекс загружается.
- **`keel` недоступен.** Официальный репозиторий из карточки каталога отдаёт 404; пакет не добавлен, причина зафиксирована (вместо поиска сторонних зеркал).
- **`FilesMate` — тестовый/полировочный релиз.** Тег `v0.1.0-test-beta.20261227.polish454` содержит `test-beta`; запись помечена в `notes`, установка не выполнялась.
- **Репозиторий GitHub отвечает 404.** Канал обновлений и workflow настроены на URL владельца, но живой релиз невозможен до публикации репозитория; приложение показывает честный статус «не удалось проверить».
- **Новая уязвимость `RUSTSEC-2026-0724` в `zbus 5.19.0`.** Возникла в базе RustSec между проверками; затрагивала Linux/BSD-ветку `tauri-plugin-opener`. Устранена удалением плагина и собственной командой открытия HTTPS-ссылок; аудит снова чистый (0 уязвимостей, 0 предупреждений).
- **Долгая release-сборка.** Первая попытка пересборки была остановлена после изменения зависимостей; release-сборка после удаления `tauri-plugin-opener`/`zbus` перекомпилировала стек Tauri за 11 мин 27 с (GNU-тулчейн), финальная пересборка после правки текстов UI/описаний — 5 мин 07 с; NSIS и portable ZIP собрались успешно.

## 7. Следующие шаги

1. Опубликовать репозиторий `dengi4254-stack/AppHub` (public), добавить секреты `TAURI_SIGNING_PRIVATE_KEY`/`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, сделать офлайн-резервную копию ключа/пароля; запустить workflow на теге `v*`, проверить черновик релиза и снять draft. **Выполнено (см. §9); офлайн-резервная копия ключа остаётся на ответственности владельца.**
2. После появления релиза проверить живую кнопку «Проверить обновление App Hub» и открытие страницы релиза. **Проверено (см. §9): живая проверка `0.1.0 → 0.1.1` и `0.1.1 → актуально`; открытие страницы релиза браузером по умолчанию инструментально не проверялось.**
3. Добавлять в индекс только проверенные официальные пакеты (следующие кандидаты — с официальными Windows-релизами и SHA-256/подписями), при необходимости — `keel`, если появится официальный репозиторий/релиз; не использовать зеркала.
4. При отдельном решении — проверить установку `FilesMate` и реальные EXE/MSI на тестовом стенде с явным согласием; Windows 11/чистую Windows проверить при появлении доступа.
5. При росте проекта — закрепить GitHub Actions по SHA, добавить SBOM/аттестации, рассмотреть несколько ключей подписи для ротации и (при отдельном решении) автозагрузку обновлений App Hub после подтверждения.

## 8. Очистка

Временные каталоги E2E и скачанные официальные ассеты (`%TEMP%\opencode\zoxide-apphub`, `zoxide-official`, `filesmate-official`, `app-update-e2e`, `fixtures`, `sign-test`, `sign-env-test`, `yamlcheck` — по мере необходимости), `subst Q:`, Vite dev-сервер, `%LOCALAPPDATA%\local.apphub.desktop`, `%APPDATA%\local.apphub.desktop`, `%LOCALAPPDATA%\App Hub`, ярлыки — удалены/остановлены (см. финальную проверку в ответе). Ключ подписи оставлен вне репозитория в `C:\Users\Жека\Documents\AppHub-release-signing\` по решению владельца. Логи аудита/сборки — в `C:\apphub-tools\` (вне репозитория); временный лог с паролем при генерации ключа удалён.

## 9. Публикация на GitHub, CI и живая проверка (дополнение от 2026-12-27)

- Репозиторий `https://github.com/dengi4254-stack/AppHub` опубликован (public, SHA-256 объекты Git). Код загружен в `main` (исходный коммит `5f65399`, 194 файла); `release/` и `*.key`/`*.password.txt` добавлены в `.gitignore` и в репозиторий не попали. Владелец добавил Repository secrets `TAURI_SIGNING_PRIVATE_KEY` и `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
- **Workflow проверен и исправлен по ходу CI:**
  1. `actions/checkout@v4` не умеет SHA-256 репозитории (`couldn't find remote ref`); обновлены `actions/checkout@v7`, `actions/setup-node@v7`, `actions/upload-artifact@v7`, `actions/download-artifact@v8`.
  2. В MSVC-сборке Tauri нет `WebView2Loader.dll` (WebView2 loader статически встроен в exe); шаг упаковки теперь копирует DLL только если она есть (GNU-сборка). MSVC portable ZIP проверен запуском на Windows 10 22H2: `AppHub.exe`, `README.txt`, `catalog/apps.json`, `catalog/packages.json` — окно открылось, каталог 513 записей, 2 пакета, ошибок консоли нет.
  3. Workflow-файл создавался/правился через веб-интерфейс GitHub (OAuth-токен `gh` без scope `workflow` не может пушить изменения `.github/workflows`); остальные коммиты и теги — через `git` с `gh auth git-credential`.
  4. Первый манифест `v0.1.0` содержал CRLF в `notes` (PowerShell читал `release-notes.md` с `\r\n`), и приложение 0.1.0 отклонило его («Примечания к релизу в манифесте обновления некорректны»). Исправлено: workflow нормализует `\r\n`/`\r` → `\n`; `app_update.rs` с 0.1.1 допускает `\r` в заметках (тест `validate_manifest_accepts_crlf_notes_and_rejects_other_controls`); версия поднята до `0.1.1` в 5 файлах; `release-notes.md` обновлён; тег `v0.1.1` пересобран и опубликован.
- **Успешные запуски CI:** `main` `52130626908` (9 мин 43 с; 138 Rust-тестов на тот момент, Vitest 48, MSVC release, portable ZIP, artifact); тег `v0.1.0` `52133188754` (8 мин 56 с: сборка, подпись манифеста секретами, черновик релиза); тег `v0.1.1` `52134842271` (7 мин 8 с: то же). Опубликованы релизы `v0.1.0` (16:01:30Z) и `v0.1.1` (`Latest`, 16:13:21Z) с 6 ассетами.
- **Артефакты релиза `v0.1.1` (MSVC, `NotSigned`):** `AppHub-Setup-x64.exe` — 3 728 006 байт, SHA-256 `0e44e2549a2f3060e22bad5204557dcd85e467f8f35342f8ee67a1a779f500ec`; `AppHub-Portable-x64.zip` — 5 179 872 байт, SHA-256 `331227793b220f9d6933566635baaa31a0a2f9519a86419c69e695dbca9c874a`; `latest.json` — 2298 байт (LF-only, `version: 0.1.1`, `pub_date: 2026-12-27T16:12:36Z`); `latest.json.sig` — 416 байт (`ED`, trusted comment `file:latest.json`, `version:0.1.1`). Для `v0.1.0`: Setup 3 727 536 байт SHA-256 `c0b7287939781c71ed93655a907a28ff4390f1941c5e37ae736d9e54462cef4c`; Portable 5 179 832 байт SHA-256 `80b38ecffdbe96815ec884aa480f4f2944282ebe74fdd2e6085f9c9fffadd645`.
- **Живые проверки в Tauri (Windows 10 22H2, артефакты из GitHub Releases):**
  - `0.1.0` (portable MSVC `v0.1.0`) → «Проверить обновление App Hub»: загружены `latest.json` и `latest.json.sig` из `releases/latest/download`, подпись подтверждена, UI: «Доступна новая версия 0.1.1. Подпись манифеста проверена; установлена версия 0.1.0», заметки релиза, баннер и кнопка «Открыть страницу релиза»; нажатие кнопки не вызвало ошибки в приложении (визуальное открытие страницы в браузере по умолчанию не проверялось инструментально).
  - `0.1.1` (portable MSVC `v0.1.1`) → «Установлена последняя опубликованная версия: 0.1.1. Подпись манифеста проверена.»; ошибок консоли нет.
  - `latest.json` и `latest.json.sig` по URL `releases/latest/download/...` → HTTP 200; `releases/latest` → 200.
- **Тесты/аудит:** Rust — **139 passed, 0 failed** (`app_update` 10); Vitest — 48; `svelte-check` 0/0; `npm run build` успешно; `cargo audit` — 0 уязвимостей/0 предупреждений; `npm audit` — 0.
- Локальные артефакты `release/` остаются GNU-сборкой 0.1.0 (с `WebView2Loader.dll`, SHA-256 из §3.8); официальные релизы — MSVC-сборка CI без DLL. Для следующего релиза версия в репозитории уже `0.1.1`.
- Временные файлы проверки CI/релизов (`ci-artifact-*`, `draft-v0.1.0*`, `draft-v0.1.1`, `live-*`, скрипты CDP) удалены после проверок; `C:\apphub-tools\git`, `gh`, `downloads` — портативные инструменты вне репозитория (можно удалить вручную).

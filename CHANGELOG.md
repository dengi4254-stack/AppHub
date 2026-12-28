# Changelog

Все заметные изменения проекта App Hub. Формат — по мотивам Keep a Changelog; версии соответствуют этапам/черновикам схемы.

## [0.9.5-draft] — 2026-12-28 — Скрытие неустанавливаемых записей из каталога и поиска

- `packages.rs`: `PackageIndex::installable_app_ids()` — `app_id` пакетов типов `portable_zip`/`portable_exe`/`exe`/`msi` (116 приложений, 117 пакетов).
- `catalog/repository.rs`: `search_visible`, `compute_facets_visible`, `list_categories_visible`, `get_overview_visible` с фильтром по разрешённому набору `id` (SQL `IN (...)` / `1 = 0`); старые функции без фильтра сохранены для тестов. `commands.rs`: `search_catalog` и `get_overview` передают набор из индекса пакетов; `get_app` (прямая карточка) не изменён.
- Скрыты из каталога, поиска, категорий, обзора и фасетов 397 записей без пакетов (105 `application`, 6 `ecosystem_tool`, 286 `candidate_name`); остаются видимыми 116 устанавливаемых приложений.
- Frontend: `browserBackend.ts` (обзор и поиск в браузерном предпросмотре фильтруются по пакетам), счётчики в `CatalogPage.svelte`, `OverviewPage.svelte`, `CategoriesPage.svelte`, `App.svelte`, пояснение в `SettingsPage.svelte` («116 из 513 записей»).
- Тесты: Rust **144 passed** (новые `real_manifest_installable_app_ids_cover_only_packaged_apps`, `visibility_filter_hides_apps_without_packages`); Vitest 51; `svelte-check` 0/0; `npm run build` успешно.
- Версия поднята до `0.1.5`; обновлены `README.md`, `release-notes.md`, `docs/ARCHITECTURE.md`, `docs/TEST_PLAN.md`, добавлен `docs/STAGE10_REPORT.md`. `catalog/apps.json` не изменялся.
- Релиз `v0.1.5` (`Latest`, 2026-12-28): CI run `52261392871` — успех; `AppHub-Setup-x64.exe` 3 801 271 байт SHA-256 `2d17f5b5630fad9c42c0c08d56b3f12a43b6075528e189024a75b8a2101c8956`; `AppHub-Portable-x64.zip` 5 252 355 байт SHA-256 `6109ab13d79eafd4b01c233166ec24f39d00138cc1fc8ad5a88b7edd2819dcc0`; `latest.json` (2298 байт, LF, `version: 0.1.5`); установщик скачан в `Downloads`, SHA-256 совпал.

## [0.9.4-draft] — 2026-12-28 — Описания из официальных источников и исправленное превью в карточке

- `catalog/descriptions.json` (390 записей): для 143 приложений с GitHub-репозиторием — `description` репозитория из GitHub API и очищенный фрагмент README (без перевода и смысловой правки), с `source_kind`/`source_label`/`source_url`; для 247 кандидатов — описание найденного официального репозитория GitHub (по итогам `docs/CANDIDATE_VERIFICATION.md`). Записи без источника остаются без блока описания (используется краткое описание каталога или честная пометка).
- `src/lib/descriptions.ts` + `src/lib/descriptions.test.ts`: загрузка описаний из JSON без сетевых запросов; тесты (Vitest 8 файлов, 51 тест).
- `src/pages/CardPage.svelte`: новый блок «Описание из источника» (краткое описание GitHub, фрагмент README, ссылка на источник) вверху карточки; превью репозитория GitHub теперь отображается целиком и по центру (`object-fit: contain`, `max-height: 240px`, `width: auto`) вместо растягивания на всю ширину с обрезкой.
- Версия поднята до `0.1.4`; обновлены `README.md`, `release-notes.md`, `docs/ARCHITECTURE.md`, `docs/TEST_PLAN.md`, добавлен `docs/STAGE9_REPORT.md`. `catalog/apps.json` не изменялся.
- Релиз `v0.1.4` (`Latest`, 2026-12-28): CI run `52216225451` — успех; `AppHub-Setup-x64.exe` 3 801 266 байт SHA-256 `48932088d7a02cc5b3fc8051a502057dbe3aa78d3e1ec3cb712d9d4e58576fb4`; `AppHub-Portable-x64.zip` 5 247 682 байт SHA-256 `94db9dbc12fe4972e11d0594ccb49351e4bb120c29c97fa71861bbddc5290653`; `latest.json` (2298 байт, LF, `version: 0.1.4`); установщик скачан в `Downloads`, SHA-256 совпал.

## [0.9.3-draft] — 2026-12-28 — Индекс 117 пакетов, Portable EXE и подтверждение 286 кандидатов

- `catalog/packages.json`: **117 записей** — 2 проверенных вручную Portable ZIP (`zoxide`, `FilesMate`) + 115 пакетов из официальных GitHub Releases каталога (SHA-256 из `digest` GitHub; ручная установка не проверялась): 52 Portable ZIP (включая 50 новых: `procs`, `yazi`, `dust`, `czkawka-krokiet`, `fd`, `dua`, `ripgrep`, `kanata`, `ludusavi`, `typst`, `gyroflow`, `ruffle`, `atac`, `duckdb`, `qsv`, `rustpaper`, `magpie`, `bat`, `eza`, `ouch`, `winproc-tui`, `gping`, `rustscan`, `bore`, `termlet`, `rage`, `feroxbuster`, `zizmor`, `helix`, `typos`, `ast-grep`, `jujutsu`, `difftastic`, `just`, `gitoxide`, `worktrunk`, `mise`, `uv`, `deno`, `ruff`, `hyperfine`, `watchexec`, `mprocs`/`dekit`, `oxipng`, `goose`, `aichat`, `llmfit`, `llmserve`, `opencode`, `cliproxy-rs`), 7 Portable EXE (`tabiew`, `nomino`, `miniserve`, `sfsu`, `ox`, клиент `pueue` и демон `pueued`), 32 EXE-установщика (включая новые `rapidraw`, `bongocat`, `zed`) и 26 MSI (включая `sniffnet`). Для всех Portable ZIP путь запуска взят из центрального каталога официального архива (HTTPS Range); для 10 одиночных EXE скачанный файл сверен с `digest` GitHub и PE-заголовком; 3 архива дополнительно сверены полным SHA-256. Не включены: `rustic` (`.tar.gz`), `ripgrep-all` (нет Windows-ассета), `pake` (MSI сторонних приложений), 8 репозиториев с 404.
- **Новый тип `portable_exe`**: `packages.rs` (вариант, `is_portable()`, `PackageSource::file_name_hint()`, валидация одного `.exe`-файла), `installs/manager.rs` (копирование официального `.exe` в папку App Hub под исходным именем, запуск, обновление через staging с откатом, удаление папки), `queue.rs`/`updates.rs` (план, очередь, обновления), фронтенд (`types.ts`, `downloads.ts`, `installs.ts`, `browserBackend.ts`, `InstallPlanPanel.svelte`, `PackageCard.svelte`, `QueueItemRow.svelte`, `QueuePage.svelte`, `InstallTaskRow.svelte`, `CardPage.svelte`, `InstalledPage.svelte`, `SettingsPage.svelte`).
- `docs/CANDIDATE_VERIFICATION.md` и `catalog/candidate-verification.json`: поиск официальных GitHub-репозиториев для всех 286 записей `candidate_name` (основной проход `in:name` + второй проход `language:Rust` для 82 неоднозначных/ненайденных); итог: **подтверждено 231, вероятно 18, неоднозначно 29, не найдено 8** (`con`, `buffTerm`, `proc`, `LinkUnbound`, `Dashledge`, `Another`, `Even`, `JoeBro Desktop`), ссылки, описания, языки, звёзды, shortlist альтернатив; `catalog/apps.json` не изменялся, кандидаты в индекс пакетов не добавлены.
- Версия поднята до `0.1.3` (`package.json`, `package-lock.json`, `tauri.conf.json`, `Cargo.toml`, `Cargo.lock`); обновлены `README.md`, `release-notes.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`, `docs/TEST_PLAN.md`, `packaging/PORTABLE_README.txt`, добавлен `docs/STAGE8_REPORT.md`.
- Тесты: Rust **142 passed** (новый `portable_exe_installs_launches_updates_and_uninstalls`, `validates_portable_exe_packages`, обновлённый `real_packages_manifest_is_valid` на 117 записей); Vitest 48; `svelte-check` 0/0; `npm run build` успешно.
- Релиз `v0.1.3` (`Latest`, 2026-12-28): CI run `52212355114` — успех; `AppHub-Setup-x64.exe` 3 763 395 байт SHA-256 `4e5e09d1bf58060e6de69abeed5ff0ba97a6f5873e14a62c9f58daa09df9cf6d`; `AppHub-Portable-x64.zip` 5 208 959 байт SHA-256 `3923155d76259b530634b7bc33144a9d2ff221aa4ba3262f46a04412cd0cd2a6`; `latest.json` (2298 байт, LF, `version: 0.1.3`, подпись проверена); установщик скачан в `Downloads`, SHA-256 совпал с `checksums.txt`.

## [0.9.2-draft] — 2026-12-27 — Тестовый расширенный индекс (56 пакетов) и превью в карточках

- `catalog/packages.json`: добавлено 54 установщика EXE/MSI из официальных GitHub Releases (SHA-256 из `digest` GitHub, ветка `github_release`, `x64`): Seelen UI 2.9.0, GlazeWM 3.10.1, RustWTM 0.46.7, RustDesk 1.5.5, Sniffnet 1.6.0 (MSI), Alacritty 0.17.0 (MSI), Nushell 0.118.0 (MSI), Starship 1.28.1 (MSI), Atuin, Zellij, Lapce, Neovide, Zed-связанные и др. Всего 56 записей (2 Portable ZIP + 54 EXE/MSI). Ручная установка 54 новых пакетов не проверялась; примечания в индексе это фиксируют. Portable-only CLI-приложения (46 кандидатов) и записи без GitHub-релизов не включены.
- `CardPage.svelte`: для приложений с GitHub-репозиторием показывается превью репозитория `https://opengraph.githubassets.com/1/<owner>/<repo>` с подписью «не скриншот интерфейса»; CSP `img-src` дополнен `https://opengraph.githubassets.com`.
- `packages.rs`: тест `real_packages_manifest_is_valid` валидирует реальный `catalog/packages.json` (56 записей); Rust-тестов 140.
- Версия поднята до `0.1.2` (`package.json`, `package-lock.json`, `tauri.conf.json`, `Cargo.toml`, `Cargo.lock`); `release-notes.md` обновлён.

## [0.9.1-draft] — 2026-12-27 — Публикация релизов v0.1.0/v0.1.1, проверка CI и живого обновления

### Добавлено/исправлено

- **GitHub-репозиторий опубликован:** `https://github.com/dengi4254-stack/AppHub` (public, SHA-256 объекты Git); код загружен (194 файла, коммит `5f65399`), `release/` и секреты в `.gitignore`; секреты подписи `TAURI_SIGNING_PRIVATE_KEY`/`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` добавлены владельцем в Repository secrets.
- **CI-workflow проверен и исправлен:** `actions/checkout@v7`, `actions/setup-node@v7`, `actions/upload-artifact@v7`, `actions/download-artifact@v8` (v4 не поддерживает SHA-256 репозитории); MSVC portable ZIP собирается без `WebView2Loader.dll` (загрузчик WebView2 статически встроен в exe; GNU-сборка DLL содержит), workflow копирует DLL только при наличии; `packaging/PORTABLE_README.txt` и `release-notes.md` уточнены для GNU/MSVC. Workflow-файл добавлялся/правился через веб-интерфейс GitHub из-за ограничения OAuth-токена `gh` на изменение workflows.
- **Релизы:** `v0.1.0` (2026-12-27T16:01:30Z) и `v0.1.1` (`Latest`, 2026-12-27T16:13:21Z) опубликованы с 6 ассетами: `AppHub-Setup-x64.exe`, `AppHub-Portable-x64.zip`, `checksums.txt`, `latest.json`, `latest.json.sig`, `release-notes.md`; подпись манифеста в CI прошла. Для `v0.1.1`: Setup 3 728 006 байт SHA-256 `0e44e2549a2f3060e22bad5204557dcd85e467f8f35342f8ee67a1a779f500ec`; Portable 5 179 872 байт SHA-256 `331227793b220f9d6933566635baaa31a0a2f9519a86419c69e695dbca9c874a`; `latest.json` 2298 байт (LF-only), `latest.json.sig` 416 байт. Все артефакты `NotSigned` (Authenticode нет по решению владельца).
- **Исправление манифеста:** первый манифест `v0.1.0` содержал CRLF в `notes`, и приложение 0.1.0 отклоняло его («Примечания к релизу ... некорректны»). Workflow нормализует переводы строк в LF; `app_update.rs` с версии 0.1.1 допускает `\r` в заметках (тест `validate_manifest_accepts_crlf_notes_and_rejects_other_controls`); версия поднята до `0.1.1` в `package.json`, `package-lock.json`, `tauri.conf.json`, `Cargo.toml`, `Cargo.lock`; `release-notes.md` обновлён. Перевыпущен релиз `v0.1.1`.
- **Живая проверка обновления App Hub (Windows 10 22H2 x64, MSVC portable из релизов):**
  - `0.1.0` → манифест `0.1.1` подтверждён встроенным ключом, UI показал «Доступна новая версия 0.1.1. Подпись манифеста проверена; установлена версия 0.1.0», заметки и кнопку «Открыть страницу релиза»; нажатие кнопки прошло без ошибки;
  - `0.1.1` → «Установлена последняя опубликованная версия: 0.1.1. Подпись манифеста проверена.»; ошибок консоли нет.
- **MSVC portable из CI** проверен запуском на Windows 10 22H2 без `WebView2Loader.dll`: каталог 513 записей, индекс 2 записи, проверка обновления работает.
- **Документация:** обновлены `docs/RELEASE.md` (фактические запуски CI, релизы, хэши, SHA-256 особенности, MSVC DLL), `docs/UPDATE_DESIGN.md` (живая проверка, формат заметок), `docs/THREAT_MODEL.md`, `SECURITY.md`, `docs/TEST_PLAN.md`, `docs/ARCHITECTURE.md`, `README.md`, `release-notes.md`, `scripts/dev/build-release.ps1` (README из `packaging/`).

### Проверено

- CI: `main` run `52130626908` (9 мин 43 с) — все шаги успешны; теги `v0.1.0` run `52133188754` (8 мин 56 с), `v0.1.1` run `52134842271` (7 мин 8 с) — сборка, подпись манифеста, черновик и публикация релиза.
- Rust: **139 passed, 0 failed** (`app_update` 10); Frontend: `svelte-check` 0/0, Vitest 48 тестов, `npm run build` успешно; `cargo audit` — 0 уязвимостей, 0 предупреждений; `npm audit` — 0.
- Живые `https://github.com/dengi4254-stack/AppHub/releases/latest/download/latest.json` и `.sig` → HTTP 200; содержимое манифеста `version = 0.1.1`, `notes` без `\r`, подпись `ED` с trusted comment `version:0.1.1`.

### Не проверялось

- Windows 11 x64 и чистая Windows 10 22H2 (решение владельца — проверки только на Windows 10 22H2); ARM64.
- Автоматическая загрузка/установка обновлений App Hub (не реализована), ротация ключа, установка `FilesMate` и реальные EXE/MSI-установщики.
- SmartScreen на чистом профиле; Authenticode отсутствует по решению владельца.

## [0.9.0-draft] — 2026-12-27 — Этап 7: проверенные пакеты, CI и уведомление об обновлении App Hub

### Добавлено

- **Проверенный индекс пакетов** (`catalog/packages.json`): 2 записи из официальных GitHub Releases с SHA-256, сверенным со скачанным ассетом и `digest` GitHub — `zoxide-win-x64-0-11-0` (`zoxide 0.11.0`, `ajeetdsouza/zoxide v0.11.0`, `zoxide-0.11.0-x86_64-pc-windows-msvc.zip`, 578 744 байт, SHA-256 `cfc6e70f…25c6e8`, `executable: zoxide.exe`) и `filesmate-polish454-portable-x64` (`FilesMate Polish454`, `DieDust/FilesMate`, тег `v0.1.0-test-beta.20261227.polish454`, `FilesMate-Polish454-Portable-x64.zip`, 44 101 177 байт, SHA-256 `69d06514…caa5f8`, `executable: filesmate-rust.exe`). `keel` не включён: официальный репозиторий из карточки каталога (`github.com/Runitupshawty/keel`) отвечает HTTP 404. `FilesMate` проверен только как ассет (тег содержит `test-beta`).
- **Исправление схемы индекса:** `PackageSource::GitHubRelease` получил `#[serde(rename = "github_release")]` (раньше реальный JSON с `"type":"github_release"` не разбирался — ожидался `git_hub_release`); тест `parses_literal_github_release_manifest_json`.
- **Проверка обновления App Hub — режим «только уведомление»** (`src-tauri/src/app_update.rs`, команда `check_app_update`, UI в «Настройках» и баннер в `App.svelte`): запрос `latest.json` и `latest.json.sig` в `github.com/dengi4254-stack/AppHub/releases/latest/download/`, только домены GitHub (`github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`), каждый редирект (≤5) проверяется, лимиты 64 КиБ/8 КиБ, таймаут 20 с; подпись minisign (`minisign-verify 0.3.2`, prehashed Ed25519, без legacy) проверяется встроенным публичным ключом **до** разбора JSON; `deny_unknown_fields`, `schema = 1`, строгая проверка версии через `VersionKey`, понижение не предлагается; статусы `update_available`/`up_to_date`/`installed_newer`/`unavailable`. Ничего не скачивается и не устанавливается; при наличии версии показывается уведомление и кнопка «Открыть страницу релиза» (фиксированный URL, команда `open_external_url`). 9 юнит-тестов, включая реальную подпись `tauri signer sign`.
- **Ключ подписи манифеста:** сгенерирован `tauri signer generate`; приватный ключ и пароль — вне репозитория (`C:\Users\Жека\Documents\AppHub-release-signing\apphub-updater.key`, `apphub-updater.password.txt`); публичный ключ встроен в `app_update.rs` (`PUBLIC_KEY_B64`, key id `D66644E731462F73`). Проверено, что `tauri signer sign` работает с секретами `TAURI_SIGNING_PRIVATE_KEY`/`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
- **CI-workflow `.github/workflows/build-windows.yml`:** job `windows-x64` (`windows-latest`, MSVC) — `npm ci`, `check`, `test`, `cargo test --lib`, `tauri build --bundles nsis`, portable ZIP с `WebView2Loader.dll`/`catalog/*`/`README.txt`, `checksums.txt`, по тегу `v*` — формирование и подпись `latest.json` (`tauri signer sign --app-version`), artifact `app-hub-windows-x64`; job `publish-draft-release` (только тег `v*`, `contents: write`) — черновик GitHub Release с 6 файлами. YAML разобран `js-yaml`; **workflow не запускался**.
- **Безопасность зависимостей:** при повторном аудите найдена `RUSTSEC-2026-0724` в `zbus 5.19.0` (Linux/BSD-ветка `tauri-plugin-opener 2.7.3`, DoS; исправлено в `zbus >= 6.9.0`, стабильного плагина с ним нет). `tauri-plugin-opener` удалён из Cargo/npm и capabilities; внешние ссылки открывает собственная команда `open_external_url` (`policy::validate_https_url` + `ShellExecuteW("open", …)`), тест отклоняет http/file/javascript/IP/localhost/логин/нестандартный порт. После удаления `cargo audit` — **0 уязвимостей, 0 предупреждений** (414 зависимостей), `npm audit` — 0; `zbus`/`zvariant`/`zbus_names` исчезли из `Cargo.lock`.
- **Документация:** `docs/RELEASE.md`, `docs/UPDATE_DESIGN.md` (из проекта в описание реализации), `docs/STAGE7_REPORT.md`; обновлены `README.md`, `SECURITY.md`, `docs/THREAT_MODEL.md` (T1–T26: проверка обновления App Hub, ключ/компрометация, удаление `zbus`), `docs/TEST_PLAN.md` (138 Rust-тестов, 48 Vitest), `docs/ARCHITECTURE.md`, `release-notes.md` (0.9.0-draft), `packaging/PORTABLE_README.txt`, `scripts/dev/build-release.ps1` (README.txt берётся из `packaging/PORTABLE_README.txt`).

### Проверено

- Rust: `scripts\dev\test-rust.ps1` — **138 passed, 0 failed** (`app_update` 9, `packages` 11, `installs::launcher` 5 и др.); Frontend: `svelte-check` 0/0, Vitest 7 файлов / 48 тестов, `npm run build` успешно.
- `cargo audit 0.23.0` — 0 уязвимостей, 0 предупреждений (414 зависимостей); `npm audit` — 0 уязвимостей.
- `zoxide` (официальный GitHub Release): через Tauri debug-приложение (CDP, изолированные `APP_HUB_*`) — карточка → пакет → «Скачать» (SHA-256 совпал) → «Распаковать (Portable ZIP)» → план/подтверждение → «Установлено» → «Запустить» → «Удалить» с подтверждением → список установленных пуст; ошибок консоли нет. Временные данные и загруженный архив удалены.
- Check обновления App Hub: реальный запрос к `github.com/dengi4254-stack/AppHub/.../latest.json` вернул HTTP 404 → UI показал «Не удалось проверить обновление: ... HTTP 404», ничего не скачано; ветка `update_available` проверена CDP-инъекцией состояния (баннер, заметки, кнопка релиза), ошибок консоли нет.
- Подпись: `tauri signer sign` (через файл ключа и через env-секреты) создаёт `.sig`; встроенный ключ проверяет подпись в тесте; подмена манифеста/не-JSON/чужой ключ/редирект на чужой домен отклоняются.
- `.github/workflows/build-windows.yml` разобран `js-yaml` (2 job, триггеры, шаги).
- Релизные артефакты пересобраны (`scripts\dev\build-release.ps1`, GNU; финальная сборка 5 мин 07 с): `AppHub-Setup-x64.exe` — 6 125 233 байт, SHA-256 `08b09b2e47fe9b2099c87ba17c9906070789e5de66b2bdd3cfc0be6ddeed0e7a` (`NotSigned`); `AppHub-Portable-x64.zip` — 8 683 960 байт, SHA-256 `dbb0e1bdb1a66911a68cfee62cb8e83647a8077cfb66b5a705beafb427b03bc5` (`AppHub.exe` 28 846 017 байт, `WebView2Loader.dll`, `catalog/apps.json`, `catalog/packages.json` 3 432 байт с двумя записями, `README.txt` 0.9.0-draft); `checksums.txt` совпал с `Get-FileHash`; portable ZIP (чтение ресурсов рядом с exe, 513 записей, 2 пакета, проверка обновления App Hub → честный HTTP 404) и NSIS `/S`-установка → запуск → `/S`-удаление проверены на Windows 10 22H2 x64 (19045). Подробности — `docs/STAGE7_REPORT.md` §3.8.

### Не проверялось

- Живой GitHub-канал обновлений: репозиторий `https://github.com/dengi4254-stack/AppHub` отвечал HTTP 404 (не опубликован/приватный); реальные `latest.json`/`.sig` из GitHub Releases и кнопка открытия страницы релиза не проверялись.
- GitHub Actions workflow, MSVC-сборка и синтаксис выражений Actions (workflow не запускался); сборка и подпись манифеста проверены только локально в GNU-окружении.
- Windows 11 x64 и чистая Windows 10 22H2 (решение владельца — проверки только на Windows 10 22H2); ARM64.
- Установка/запуск `FilesMate` (только проверка ассета), реальные EXE/MSI-установщики; Authenticode/SmartScreen на чистом профиле (по решению владельца — без подписи); ротация ключа; автоскачивание/автоустановка обновлений App Hub.

## [0.8.0-draft] — 2026-12-27 — Этап 6: безопасность и релиз

### Добавлено

- **Модель угроз и security-документация:** `docs/THREAT_MODEL.md` (активы, границы доверия, 25 угроз T1–T25 с мерами/проверками/остаточными рисками), `SECURITY.md` (поддерживаемые версии, раскрытие уязвимостей, принципы, проверка артефактов, аудит, ограничения), `docs/INSTALLER_BEHAVIOR.md` (фактическое поведение NSIS/portable и сторонних установщиков), `docs/TEST_PLAN.md` (матрица тестов, ОС, критерии приёмки), `docs/STAGE6_REPORT.md`.
- **Security-тесты:** `downloads::policy::error_messages_do_not_leak_credentials_tokens_or_full_url` (ошибки не содержат логин/пароль/токен); `installs::manager::exe_installer_is_not_launched_without_explicit_confirmation` (prepare/отказ/отмена не вызывают `ShellLauncher`). Rust-тестов стало **127** (`downloads` 34, `installs` 27 и др.).
- **Аудит зависимостей:** `npm audit` — 0 уязвимостей; `cargo audit` 0.23.0 (RustSec) — 0 уязвимостей, 3 информационных `unmaintained` (`zvariant`, `zbus_names`, `zvariant_derive` — Linux-ветка `zbus` через `tauri-plugin-opener`).
- **Воспроизводимая релизная сборка:** `scripts/dev/build-release.ps1` (NSIS-установщик через `npm run tauri build`, portable ZIP с `AppHub.exe` + `WebView2Loader.dll` + `catalog/*` + `README.txt`, `checksums.txt`, `release-notes.md` в `release/`), `release-notes.md`.
- **Релизные артефакты (не подписаны Authenticode):** `release/AppHub-Setup-x64.exe` (6 133 882 байт), `release/AppHub-Portable-x64.zip` (8 730 004 байт), `release/checksums.txt` (`d30dbc2c…` Setup, `94641eee…` Portable), `release/release-notes.md`.

### Решения

- Проверка выполнена на Windows 10 22H2 x64 (19045); Windows 11, чистая Windows, MSVC и подпись не проверялись — явно указано в документации и release notes.
- Подпись Authenticode не имитировалась: `NotSigned`, ожидаемое предупреждение SmartScreen задокументировано.
- Portable-сборка обязана содержать `WebView2Loader.dll` рядом с `AppHub.exe` (без него Tauri-бинарник не стартует); скрипт копирует DLL и завершается ошибкой при её отсутствии.
- NSIS-установщик: проверены сгенерированный `installer.nsi` (`currentUser`, `RequestExecutionLevel user`, `%LOCALAPPDATA%\App Hub`, WebView2 `downloadBootstrapper`) и молчаливые `/S` установка → запуск → удаление.

### Проверено

- Rust: `scripts\dev\test-rust.ps1` — **127 passed, 0 failed**; Frontend: `svelte-check` 0/0, Vitest 7 файлов / 48 тестов, `npm run build` успешно.
- `npm audit --json` — 0 уязвимостей; `cargo audit` (RustSec, бинарник 0.23.0) — 0 уязвимостей, только информационные `unmaintained` Linux-ветки.
- `scripts\dev\build-release.ps1` → exit 0; release-сборка GNU-тулчейном 36 мин 57 с; Tauri скачал официальные NSIS 3.13 и `nsis_tauri_utils 0.6.1` с GitHub `tauri-apps` (хэши проверены); `Get-FileHash` совпал с `checksums.txt`; `Get-AuthenticodeSignature` — `NotSigned`.
- Portable ZIP (исправленный, с `WebView2Loader.dll`): запуск `AppHub.exe` из временного каталога с изолированными `APP_HUB_*` и без переопределения путей каталога — окно открылось, каталог 513 записей, миграции v1–v4, «Обновления» и «Очередь» — пустые состояния, ошибок консоли нет.
- NSIS: `/S`-установка на Windows 10 19045 — `%LOCALAPPDATA%\App Hub` (exe, DLL, catalog, uninstall.exe), ярлыки на рабочем столе и в «Пуск», `HKCU\...\Uninstall\App Hub`; запуск установленного `app-hub.exe` — CDP-страница App Hub открылась; `/S`-удаление — папка, ярлыки и запись реестра удалены. Артефакты проверки (временные каталоги, `%LOCALAPPDATA%\local.apphub.desktop`, `subst Q:`) очищены.

### Подготовлено для следующих шагов (не проверялось)

- `.github/workflows/build-windows.yml` — CI для `windows-latest` (MSVC): `npm ci`, тесты, `cargo test --lib`, `tauri build --bundles nsis`, portable ZIP/checksums, artifact; **не запускался** (нет GitHub-remote/MSVC). `docs/RELEASE.md` — сборка, CI, подпись Authenticode при наличии сертификата, чек-лист чистых машин. `docs/UPDATE_DESIGN.md` — проект безопасного обновления App Hub по подписанному манифесту (не реализовано без утверждённых URL канала и ключей). `packaging/PORTABLE_README.txt`; portable ZIP пересобран с README 0.8.0-draft (`-SkipBuild -SkipNsis`), SHA-256 `94641eee0531ce96c66971ab5a9dafd218786c7e0ead56778e06308f538d5728`; setup без изменений (`d30dbc2c…`).

### Не проверялось

- Windows 11 x64 и чистая Windows 10 22H2 без инструментов разработчика; ARM64; отсутствие WebView2 (загрузка bootstrapper); MSVC-тулчейн и подпись Authenticode; SmartScreen на чистом профиле; независимый аудит/фаззинг; реальные сторонние установщики и пакеты из индекса; сетевая проверка обновлений и автообновление App Hub.

## [0.7.0-draft] — 2026-12-27 — Этап 5: обновления и очередь пакетных операций

### Добавлено

- **Проверка обновлений** (`src-tauri/src/updates.rs`): детерминированное сравнение версий (`VersionKey`: до четырёх числовых сегментов, необязательный префикс `v`, pre-release `-beta.1`, build-метаданные `+build`; неоднозначные строки вроде `latest`/`nightly` дают `None`); `UpdateStatus` (`update_available`, `up_to_date`, `installed_newer`, `unknown`, `no_package`, `blocked`), `UpdateCandidate`, `UpdatesReport`; проверка идёт только по локальному индексу `catalog/packages.json` без сети. Пакет подбирается по `app_id` и типу пакета (приоритет совпадения `package_id`); несколько равноправных кандидатов → `unknown`. Несовместимость по каталогу, отсутствие приложения в каталоге или папки Portable → `blocked`. Предупреждение о лицензии — только при отличии лицензии пакета от лицензии каталога; заметки к версии — из `release_notes`; запись «Проверка обновлений» в журнал (`kind = update`).
- **Расширение описания пакета** (`packages.rs`): необязательные `release_notes` (≤ 4000 символов), `license` (≤ 200), `config_paths` (только `portable_zip`, до 32 относительных путей внутри папки установки без `..`, абсолютных путей, диска, ADS и управляющих символов) с валидацией и тестами.
- **Очередь операций** (`src-tauri/src/queue.rs`): `QueueAction` (`install`/`update`), `QueueStatus` (`pending`, `downloading`, `installing`, `completed`, `unverified`, `failed`, `skipped`, `cancelled`), `QueueItem`, `QueueItemView` с вычисляемыми требованиями и предупреждениями, `QueueSummary` (счётчики, объём загрузки, `risk_item_ids`, `special_items`, `backup_items`, `blockers`, `notes`), `QueueState`; `QueueService` (`state`, `add`, `remove`, `clear_finished`, `confirm`, `cancel`) и событие `queue://changed` (`QueueNotifier`/`TauriQueueNotifier`).
- **План очереди**: сводка состава и версий, оценка объёма загрузки по `size_bytes`, типы пакетов, места установки (папка App Hub/существующая папка для обновления Portable; для EXE/MSI — выбирает установщик), права/UAC, зависимости (в индексе не описаны), возможные перезагрузки, предупреждения и блокеры. Подтверждения: принятие рисков (если есть пункты без проверенного файла или с недоверенной подписью; для ещё не скачанных файлов риск консервативно запрашивается заранее), **отдельное подтверждение для каждого пункта** с эвристиками `review_possible_admin_or_service`/`review_possible_shell_or_desktop_change`, отдельная галочка резервной копии конфигурации (по умолчанию выключена). Без подтверждений и при наличии блокеров запуск отклоняется на бэкенде.
- **Последовательное выполнение очереди**: для каждого пункта повторная проверка плана (пакет, совместимость, версия, папка) → повторное использование уже проверенного файла нужной версии и SHA-256 или новая загрузка через `DownloadService` → `prepare`/`prepare_update` → `confirm` → ожидание итога. Ошибка загрузки/подготовки/установки фиксируется в пункте; `completed_unverified` установки переводит пункт в `unverified`; несовместимый/устаревший пункт — `skipped`. Отмена (`cancel`) помечает ожидающие пункты отменёнными, останавливает активную загрузку; уже запущенный EXE/MSI-установщик не прерывается. `recover_interrupted_queue` при старте помечает `downloading`/`installing` как `failed` («прервано»), `pending` остаются для повторного подтверждения. Журнал `queue` (добавление, удаление, подтверждение, запуск, завершение, отмена, пропуск) и `update` (обновления).
- **Обновление установленных программ** (`installs/manager.rs`): поля `installs.update_installed_id`, `installs.backup_dir`; `prepare_update` сверяет установленную запись, тип, `app_id`, `package_id` и версии; повторная проверка версии и папки при `confirm`.
  - **Portable ZIP**: распаковка в staging-папку `<target>.update-<install_id>` рядом со старой, обязательный `executable` в новом архиве (иначе обновление отменяется, старая версия и данные не меняются), необязательная резервная копия только объявленных `config_paths` в `<apps_root>/<app_id>/backups/<package_id>/<install_id>` (обычные файлы/папки, без symlink, лимиты 5 000 файлов / 256 МиБ), замена папки через переименование с откатом при сбое второго шага, удаление старой папки, обновление существующей записи `installed_apps` (id сохраняется) через upsert; при ошибке временные папки удаляются.
  - **EXE/MSI**: подтверждение обновления по записи обновляемой программы в реестре (тот же ключ или новая запись с тем же отображаемым именем); если запись не найдена или версия в реестре не изменилась — `completed_unverified` с сохранением старой записи; при подтверждении запись `installed_apps` обновляется на месте.
  - Журнал для обновлений: «Обновление начато/Обновлено/Обновление завершено с замечаниями/Ошибка обновления/Обновление отменено».
- **SQLite, миграция v4 (`0004_queue_and_updates`)**: таблица `queue_items` (позиция, пакет, приложение, действие, тип, версия, установленная запись/версия, статус, заметка, id загрузки/операции, итог/ошибка, время) с индексами; колонки `installs.update_installed_id`, `installs.backup_dir`; `SCHEMA_VERSION = 4`.
- **Команды Tauri** (всего 32; добавлено 7): `check_updates`, `get_queue`, `add_queue_item`, `remove_queue_item`, `clear_queue_finished`, `confirm_queue`, `cancel_queue`; `confirm_install` принимает необязательный `backup_config`; `AppState.queue: Arc<QueueService>`; в `setup` — `recover_interrupted_queue`.
- **UI**: `updates.ts` (подписи статусов и `compareVersions`), `queue.ts` (подписи действий/статусов), `QueueItemRow.svelte`; полноценная страница «Обновления» (сводка, карточки доступных обновлений с версиями, заметками, предупреждениями, лицензией, путями конфигурации и кнопкой «В очередь»; остальные статусы; пояснение локальной проверки); страница «Очередь и загрузки» с реальной очередью, планом, блокерами, чекбоксами подтверждений, запуском/отменой/удалением/очисткой; кнопки «В очередь» в карточке пакета и карточке приложения (для единственного пакета), ссылки из «Обзора», «Настроек», боковой панели (счётчик ожидающих/активных) и журнала (тип «Обновление»).
- **Браузерный предпросмотр**: имитация проверки обновлений по тестовым пакетам, очереди (добавление, план, подтверждения, последовательная имитация загрузки/установки, отмена, очистка, ошибки загрузки), обновление списка установленных и журнала.
- **Тесты**: Rust — 125 (`updates` 3, `queue` 3, `installs::manager` 15, `packages` 10; всего 125); Vitest — 48 в 7 файлах (`updates.test.ts`, `queue.test.ts`).
- **Документация**: обновлены `README.md`, `docs/ARCHITECTURE.md`; добавлен `docs/STAGE5_REPORT.md`; скриншоты в `docs/screenshots/stage5/`.

### Решения

- Проверка обновлений — только локальная (индекс `catalog/packages.json`), без сетевых запросов к GitHub/сайтам и без автоматического обновления; сетевая проверка релизов остаётся на следующий этап.
- Версии сравниваются только при надёжном разборе; при неоднозначности — «Не удалось сравнить», без догадок. Обновление предлагается только для той же установленной записи (`app_id` + тип пакета, приоритет `package_id`); при нескольких равноправных пакетах — `unknown`.
- Совместимость по каталогу проверяется в плане и повторно перед каждым пунктом; `incompatible`, отсутствие приложения в каталоге, отсутствие папки Portable — блокеры.
- Очередь последовательная; сторонние установщики EXE/MSI — строго по одному. Подтверждение рисков и отдельные подтверждения для эвристик проверяются на бэкенде; для ещё не скачанных файлов принятие возможного риска запрашивается заранее (консервативно).
- Резервная копия конфигурации создаётся только для Portable-обновления, только по объявленным в пакете `config_paths` и только при явной отметке в плане; без отметки копия не создаётся. Секреты не копируются без согласия пользователя; для EXE/MSI копирование конфигурации не выполняется.
- Обновление Portable идёт через staging и замену папки с откатом при ошибке переименования; файл запуска обязателен; старая версия удаляется после успешной замены. Откат изменений системы EXE/MSI-установщика и точек восстановления нет.
- Уже запущенный установщик не отменяется принудительно; отмена очереди останавливает ожидающие пункты и активную загрузку.

### Проверено

- `scripts\dev\test-rust.ps1` → `cargo test --lib`: **125 passed, 0 failed** (`updates` 3 — сравнение версий и отчёты по статусам/блокировкам/лицензиям; `queue` 3 — план/блокеры/подтверждения, отмена/очистка/восстановление прерванных, полный прогон обновления Portable с резервной копией конфигурации и новой установки; `installs::manager` 15 — включая отмену обновления без `executable` с сохранением старой версии; `packages` 10 — новые поля; остальные без регрессий).
- Frontend: `npm.cmd run check` — 0 ошибок, 0 предупреждений; `npm.cmd test` — 7 файлов, 48 тестов; `npm.cmd run build` — успешно (163 модуля; CSS 59,04 kB, JS 308,89 kB / gzip 86,96 kB).
- Браузерный предпросмотр (Chromium, 767×849, `apphub.previewDownload=1`): «Обновления» без установленных — честное пустое состояние; очередь из двух тестовых Portable-пакетов: план (состав, объём 5,7 МБ, места, права/UAC, зависимости/перезагрузки), два отдельных подтверждения и подтверждение рисков, кнопка запуска заблокирована до отметок; последовательное выполнение (статусы «Загрузка…» → «Выполняется…» → «Готово»), «Очередь завершена», статусы «Установлено» и «Актуальная версия» на странице «Обновления», журнал; добавление EXE-пакета с имитацией сетевой ошибки → пункт «Ошибка» с пояснением, журнал загрузки/очереди; ошибок консоли нет.
- Tauri: `npm.cmd run tauri -- build --debug --no-bundle` — exit 0, `app-hub.exe` 274 280 285 байт (1 мин 22 с). Изолированный E2E через WebView2 CDP: миграции `v1`–`v4`; засеянная старая Portable-установка Keel `1.0.0-test` и три проверенных локальных ZIP (обновление Keel `2.0.0-test` с `release_notes`, `license = GPL-3.0-only`, `config_paths = [data]`; Zoxide `1.0.0-test`; RustWTM `1.0.0-test` с эвристикой администратора). В UI: «Обновления» показали Keel `1.0.0-test → 2.0.0-test`, заметки, предупреждение о лицензии и пути конфигурации → «В очередь»; из карточек добавлены Zoxide и RustWTM; план очереди из 3 пунктов (объём 826 Б, места установки, права/UAC, зависимости, перезагрузки), кнопка запуска заблокирована, 2 чекбокса (отдельное подтверждение RustWTM и резервная копия Keel), после отметок запуск → три пункта последовательно «Готово» (Keel обновлён с резервной копией: файлов 2, байт 22; Zoxide и RustWTM установлены), «Установлено» показывает 3 программы, повторная проверка — 3 актуальные версии, 0 обновлений. По БД/ФС: `queue_items` 3 `completed`, `installs` 3 `completed` (`update_installed_id = inst-old`, `backup_dir` заполнен), `installed_apps` 3 (id `inst-old` сохранён, версия `2.0.0-test`), файлы обновления новые, `config.txt` удалён из установки, копия `backups/e2e-update/<install>/data/config.txt` содержит `user=custom`, временных папок нет. Исключений и ошибок консоли нет. Скриншоты `docs/screenshots/stage5/tauri-s5-01`–`tauri-s5-06`. Артефакты (временный каталог, `%LOCALAPPDATA%\local.apphub.desktop`, `subst Q:`) удалены.

### Не проверялось

- Сетевая проверка обновлений (GitHub Releases/сайты) — не реализована; release notes/лицензия берутся только из локального индекса пакетов.
- Реальные сторонние установщики EXE/MSI и реальные подписанные файлы; обновление EXE/MSI проверено юнит-тестами с фиктивным исполнителем/инвентарём (совпадение по ключу/имени, неизменная версия → `completed_unverified`), но не вживую.
- Реальная отмена активной загрузки очереди в Tauri и перезапуск приложения посреди работы очереди (логика `cancel`/`recover_interrupted_queue` покрыта юнит-тестами и предпросмотром).
- Резервная копия конфигурации при ошибках доступа/символических ссылках в путях `config_paths` (в тестах — успешный путь и обычные файлы), а также для не-Portable пакетов (не поддерживается по решению).
- Реальные пакеты в индексе (пусто), MSVC/release/NSIS/portable-сборка и подпись, чистые Windows 10 22H2 / Windows 11 x64, скринридеры.

## [0.6.0-draft] — 2026-12-27 — Этап 4: установка и инвентаризация

### Добавлено

- **Безопасная распаковка Portable ZIP** (`src-tauri/src/installs/archive.rs`): `zip 9` (`deflate-flate2`) + `flate2 1` (`rust_backend`), `extract_zip_safely` / `ExtractLimits` (5 000 файлов, 4 ГиБ всего, 2 ГиБ на файл); отклонение архива целиком при `..`, абсолютных/дисковых путях, двоеточиях (ADS), symlink, дубликатах имён (включая различие регистром — `has_duplicate_names()` и `HashSet`), выходе за папку и превышении лимитов; частично распакованная папка удаляется вызывающим кодом.
- **Запуск процессов** (`installs/launcher.rs`): `ShellLauncher` — отдельный поток с COM STA (`CoInitializeEx`/`CoUninitialize`), `ShellExecuteExW` с `SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI`, `open` → `runas` при `ERROR_ELEVATION_REQUIRED` (обычный UAC), ожидание завершения и код выхода; `resolve_program` (`msiexec.exe` → `%SystemRoot%\System32\msiexec.exe`), `split_command_line` для `UninstallString`, `is_user_cancelled` (1223/1602).
- **Инвентаризация реестра** (`installs/inventory.rs`): `RegistryInventory` читает `Uninstall` в HKLM/HKCU × 64/32-бит (`RegOpenKeyExW`/`RegEnumKeyExW`/`RegQueryValueExW`), `hidden_entry` скрывает записи без имени, с `SystemComponent=1` или `ParentKeyName`; ключи уникальны, только чтение.
- **Менеджер установки** (`installs/manager.rs`): `InstallStatus` (7 статусов), `InstallTask`, `InstalledApp`, `ConfirmOptions`, `InstallNotifier`/`TauriInstallNotifier` (`installs://changed`), `InstallService`:
  - `prepare` — только по завершённой загрузке `verified`/`unverified_checksum`; перепроверка SHA-256 файла, блокировка при `signature_status = invalid`, сбор предупреждений, флаги `requires_risk_acceptance` и `requires_special_confirmation` (эвристики каталога `review_possible_admin_or_service` / `review_possible_shell_or_desktop_change`);
  - `confirm` — проверка подтверждений на бэкенде, повторная проверка файла, выбор папки Portable (`validate_portable_target`, `ensure_safe_destination` с каноническими ключами путей: только внутри `apps_root` или профиля пользователя, не системные каталоги, не корень диска, без `..`, существующая папка только пустая); фоновая операция;
  - Portable ZIP: распаковка, проверка `executable` внутри папки; при отсутствии/ненахождении файла запуска — `completed_unverified`; запись `installed_apps` (`portable_dir`);
  - EXE/MSI: EXE — запуск файла без параметров; MSI — `msiexec.exe /i "<файл>"`; снимок реестра до/после; коды `0`/`3010`/`1641` — успех (с пометкой перезагрузки), `1223`/`1602` — отмена, остальные — ошибка с расшифровкой; успех подтверждается только новыми записями реестра, иначе `completed_unverified`; записи `installed_apps` (`external`);
  - `cancel` — только для `planned`; `uninstall_app` — Portable: удаление только записанной папки с повторной проверкой пути; external: запуск `UninstallString` с параметрами и ожиданием, запись удаляется при `0`/`3010`/`1641`; `launch_installed` — Portable-файл внутри папки установки без ожидания; `list_installed` помечает отсутствующую папку Portable как `missing`;
  - `recover_interrupted_installs` (активные `extracting`/`launching` → `failed`), `installed_summary`, журнал `install` (план, начало, успех/замечания, ошибка, отмена, удаление, запуск, прерванные операции).
- **SQLite, миграция v3 (`0003_installs`)**: таблицы `installs` (снимок пакета, ссылка на загрузку, файл и SHA-256, статус, папка/файл запуска, код установщика, итог, ошибка, обнаруженные записи реестра, подпись, требования подтверждений, предупреждения, время) и `installed_apps` (тип `portable_dir`/`external`, папка, файл запуска, ключ реестра, `UninstallString`, издатель, размер, статус); `SCHEMA_VERSION = 3`.
- **Индекс пакетов**: необязательное поле `executable` для `portable_zip` (относительный путь внутри архива) с валидацией и тестом.
- **Команды Tauri** (всего 25; добавлено 8): `prepare_install`, `confirm_install`, `cancel_install`, `list_installs`, `list_installed_apps`, `scan_system_programs`, `launch_installed`, `uninstall_app` (`async` + `spawn_blocking`); `AppState.installs`, `apps_root` (`APP_HUB_APPS_DIR` или `app_local_data_dir()/apps`).
- **UI**: `installs.ts`; `api.ts` (`onInstallChanged` → `installs://changed`); `appState` (`installs`, `installedApps`, `systemPrograms`, методы); `InstallPlanPanel.svelte` (предупреждения, чекбоксы рисков и отдельного подтверждения, поле папки Portable, кнопка подтверждения); `InstallTaskRow.svelte`; `PackageCard.svelte` (кнопка установки после готовности загрузки, план, «Открыть „Установлено“», «Установить заново (новый план)…»); `InstalledPage.svelte` (установленные через App Hub, операции, «Обнаружено в Windows», подтверждение удаления); журнал «Установка»; счётчики и ограничения в «Настройках» и «Обзоре».
- **Браузерный предпросмотр**: имитация плана, подтверждений, распаковки/«запуска установщика», фиктивных записей установленного/реестра, удаления и запуска; тестовые пакеты получили `executable: "RustWTM.exe"`.
- **Тесты**: Rust — 117 (`installs::archive` 5, `installs::inventory` 2, `installs::launcher` 4, `installs::manager` 14; остальные 92 — прежние и обновлённые); Vitest — 42 в 5 файлах (`installs.test.ts`).
- **Документация**: обновлены `README.md`, `docs/ARCHITECTURE.md`; добавлен `docs/STAGE4_REPORT.md`; скриншоты в `docs/screenshots/stage4/` (браузерный предпросмотр и Tauri E2E).

### Решения

- Установка — только после явного подтверждения плана; подтверждения рисков и особых случаев проверяются на бэкенде, а не только в UI. App Hub не подавляет окна установщика и UAC, не вводит ответы и не повышает собственные права; `runas` используется только как обычный системный запрос, если установщик сам требует повышения.
- Успех установки подтверждается фактами: Portable — распакованные файлы и найденный `executable` внутри папки; EXE/MSI — новые записи в реестре Windows. Код 0 без подтверждения → `completed_unverified`.
- Portable-папка по умолчанию — `<локальные данные приложения>/apps/<app_id>/<package_id>`; своя папка — только абсолютный путь внутри папки приложений или профиля пользователя, не системный каталог и не непустая папка; выбор папки в UI — текстовое поле (без системного диалога).
- Portable-удаление удаляет только записанную папку после повторной проверки пути; внешнее удаление запускает только `UninstallString` из реестра; отмена UAC/неуспех деинсталлятора сохраняет запись.
- Тестовые фикстуры: сырой ZIP-сборщик для опасных/дублирующихся имён; фиктивные `ProcessLauncher`/`SystemInventory` в тестах менеджера; реальные установщики EXE/MSI не запускались.

### Проверено

- `scripts\dev\test-rust.ps1` → `cargo test --lib`: **117 passed, 0 failed** (сборка тестового бинарника ~27 с, прогон ~11 с; единственное предупреждение — известное `.rsrc merge failure` GNU-линкера). `installs::manager` 14 тестов покрывают план и подтверждения, полный цикл Portable (распаковка, запись, запуск, удаление, повторная установка, `missing`), валидацию папок, ошибку архива, отсутствие/неверный `executable`, EXE с новой записью реестра и штатным удалением, MSI (`msiexec /i`, код 3010), `completed_unverified`/1603/1223/ошибку запуска/UAC-отмену, сохранение записи при неуспешном деинсталляторе, отмену плана, изменившийся файл, подтверждение рисков, восстановление прерванных операций и инвентаризацию. `installs::launcher` включает реальный запуск `cmd.exe` (`exit 0` → 0, `exit 7` → 7, без ожидания → `None`, несуществующий файл → ошибка без зависания). `installs::inventory` — реальный скан реестра (32 записи, уникальные ключи).
- Frontend: `npm.cmd run check` — 0 ошибок, 0 предупреждений; `npm.cmd test` — 5 файлов, 42 теста; `npm.cmd run build` — успешно (160 модулей; CSS 52,21 kB, JS 248,71 kB / gzip 72,83 kB).
- Браузерный предпросмотр (Chromium, 767×849, `apphub.previewDownload=1`): план Portable с предупреждениями и двумя чекбоксами (кнопка подтверждения заблокирована до отметки), установка, «Установлено», запуск, удаление с подтверждением, «Установить заново (новый план)…», журнал «Установка»; EXE-поток: ошибка сети → «Повторить» → план EXE → «Установщик запущен…» → «Установлено» с фиктивной записью реестра; ошибок консоли нет. Скриншоты `docs/screenshots/stage4/01`–`08`.
- Tauri: `npm.cmd run tauri -- build --debug --no-bundle` — exit 0, `app-hub.exe` 272 687 484 байт (2 мин 12 с). Изолированный E2E через WebView2 CDP (временные `APP_HUB_DB_PATH`, `APP_HUB_DOWNLOAD_DIR`, `APP_HUB_APPS_DIR`, `APP_HUB_PACKAGES_PATH`, реальный `catalog/apps.json`): создана БД 1 466 368 байт с миграциями `v1 catalog_core`, `v2 downloads`, `v3 installs`; засеянная завершённая загрузка тестового Portable ZIP (286 байт, `Hello.cmd` + `data\readme.txt`, локальный `packages.json`) → в UI карточка Keel → план (папка `…\apps\keel\e2e-portable`, 0 чекбоксов) → подтверждение → «Распакован… файлов 2, каталогов 0, распаковано 64 байт», `Файл запуска: …\Hello.cmd` → «Установлено» (1 программа, операция установки, реальный список реестра из 32 программ) → «Удалить» с подтверждением → папка удалена, запись исчезла, журнал «Удалено: Keel» → «Установить заново (новый план)…» → установка → «Запустить» → «Команда запуска передана системе.», журнал «Запущено: Keel». Исключений и ошибок консоли нет. Скриншоты `docs/screenshots/stage4/tauri-01`–`tauri-07`. Артефакты (временный каталог, `%LOCALAPPDATA%\local.apphub.desktop`, `subst Q:`) удалены.

### Не проверялось

- Реальные сторонние EXE/MSI-установщики, окна UAC, перезагрузка, штатные деинсталляторы сторонних программ; реальный сетевой цикл «загрузка → установка» в Tauri (индекс пакетов пуст; E2E-загрузка засеяна локальным файлом).
- WinVerifyTrust на подписанном доверенном файле и файле с недействительной подписью (в E2E использована засеянная строка `trusted`).
- Восстановление после аварийного завершения процесса посреди установки (логика покрыта тестом с ручным обновлением статуса).
- MSVC-тулчейн, release, NSIS, portable-сборка, подпись App Hub, `tauri dev`, чистые Windows 10 22H2 / Windows 11 x64, масштабирование 125–200 %, скринридеры, другие браузеры; одновременные установки и гонки; точки восстановления и откат системы (не реализованы).

## [0.5.0-draft] — 2026-12-27 — Этап 3: безопасная загрузка пакетов

### Добавлено

- **Индекс пакетов** (`catalog/packages.json`, схема `0.1.0-draft`; в поставке `packages: []`) и модуль `src-tauri/src/packages.rs`: `PackageSpec` (`id`, `app_id`, `title`, `kind`, `architecture`, `version`, `source`, `size_bytes`, `sha256`, `notes`), источники `direct` (официальная HTTPS-ссылка + белый список доменов `hosts`) и `github_release` (`repo`, `tag?`, точное `asset_name`), валидация схемы, URL, доменов, SHA-256, размеров и имён; поиск файла (`APP_HUB_PACKAGES_PATH` → рядом с каталогом → debug → ресурсы сборки); ошибки индекса не роняют приложение и показываются в UI.
- **Политика загрузки** (`downloads/policy.rs`): только HTTPS, порт 443, без логина/пароля, без IP и локальных имён; белый список доменов на пакет; проверка каждого перенаправления (до 5) и относительных `Location`.
- **Транспорт** (`downloads/transport.rs`): `Transport` (trait) и `ReqwestTransport` (`reqwest 0.13`, `native-tls`, `redirect::Policy::none()`, `https_only`, connect-timeout 15 с; ошибки без URL).
- **GitHub Releases** (`downloads/github.rs`): `api.github.com/repos/{repo}/releases/latest` или `/tags/{tag}`, лимит метаданных 2 МиБ и 30 с, проверка `draft`/`prerelease`, выбор файла по точному имени, проверка `browser_download_url` политикой, `digest: sha256:…` как контрольная сумма.
- **Целостность и подпись** (`downloads/integrity.rs`): `sha256_hex`, `is_sha256_hex`, `SignatureStatus {trusted, unsigned, invalid, unknown}`, `SystemVerifier` → WinVerifyTrust (`WTD_UI_NONE`, `WTD_REVOKE_NONE`, `WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL`, verify + close), классификация HRESULT с расшифровкой, тест на реальном неподписанном файле.
- **Менеджер загрузок** (`downloads/manager.rs`): `DownloadService` (`start`, `cancel`, `retry`, `list`, `get`), `DownloadStatus` (9 статусов), `DownloadTask`, `DownloadLimits` (2 ГиБ, запас 50 МиБ, таймаут 30 с, интервал прогресса 150 мс), `DownloadNotifier`/`TauriNotifier` (событие `downloads://changed`), `recover_interrupted`; потоковая запись в `.tmp/<task>.part`, лимиты размера и `Content-Length`, отмена через `watch`-канал (временный файл удаляется), повтор для `failed/cancelled/interrupted/checksum_mismatch`, карантин `quarantine/` при несовпадении SHA-256, честный статус `unverified_checksum` без опубликованной суммы, запись журнала до финального события.
- **SQLite, миграция v2 (`0002_downloads`)**: таблица `downloads` (снимок пакета, URL, файл, хеши, размеры, статус, ошибка, подпись, попытки, время), индексы; `SCHEMA_VERSION = 2`; тест обновления базы v1 → v2 с сохранением `settings` и `journal`.
- **Журнал**: тип `download` — начало загрузки, завершение (с подписью), отсутствие контрольной суммы, несовпадение SHA-256 (карантин), отмена, ошибка, прерванные при старте загрузки.
- **Команды Tauri** (всего 17): `list_packages`, `get_package_index_info`, `list_downloads`, `start_download`, `cancel_download`, `retry_download`; `reload_catalog` дополнительно перечитывает индекс пакетов; `AppState` хранит `Arc<Mutex<Database>>`, `Arc<RwLock<PackageIndex>>`, `Arc<DownloadService>`.
- **UI**: `downloads.ts` (подписи и хелперы), `api.ts` (`onDownloadChanged` через `listen('downloads://changed')`), `appState` (`packages`, `packageInfo`, `downloads`, методы загрузок, обновление журнала по завершении), `components/PackageCard.svelte`, `components/DownloadTaskRow.svelte`; в карточке — блок «Пакеты и загрузка»; страница «Очередь и загрузки» с разделом «Загрузки»; «История» с типом «Загрузка»; «Настройки» (индекс пакетов, загрузки, миграции v1/v2, ограничения Этапа 3); «Обзор» (строка «Пакеты и загрузки»).
- **Браузерный предпросмотр**: загрузка `/catalog/packages.json`, имитация загрузок (прогресс, отмена, повтор, ошибка сети, несовпадение SHA-256) с явной пометкой; тестовые пакеты только при `localStorage['apphub.previewDownload'] = '1'` (4 пакета для `rustwtm` с пометкой «только предпросмотр»). Vite-плагин отдаёт и копирует `packages.json`.
- **Тесты**: Rust — 91 (`storage` 5, `clock` 2, `catalog` 8, `compat` 10, `repository` 11, `journal` 4, `settings` 6, `system` 4, `packages` 8, `downloads::policy` 6, `downloads::github` 1, `downloads::integrity` 4, `downloads::manager` 22); Vitest — 36 в 4 файлах (`downloads.test.ts` добавлен).
- **Документация**: обновлены `README.md`, `docs/ARCHITECTURE.md`; добавлен `docs/STAGE3_REPORT.md`; скриншоты в `docs/screenshots/stage3/`.

### Решения

- Загрузка возможна только для пакетов из явного индекса `catalog/packages.json`; поскольку черновик каталога не содержит проверенных ссылок на установщики, индекс пуст, а движок проверяется на фикстурах (mock-транспорт) и в браузерном предпросмотре (имитация, явно помеченная).
- Перенаправления обрабатываются движком вручную, чтобы каждый шаг проверялся по HTTPS и белому списку доменов; `hosts` для `direct` перечисляет все используемые домены/CDN.
- SHA-256 без опубликованной суммы не считается подтверждённой целостностью (`unverified_checksum`); несовпадение — карантин и запрет использования файла.
- Подпись проверяется WinVerifyTrust без сети и без извлечения издателя; неподписанный файл не блокирует загрузку, но фиксируется в задаче и журнале (решение о запуске — Этап 4).
- Установщики не запускаются; скачанный файл — только данные в папке загрузок.

### Проверено

- Rust: `cargo test --lib` — 91 тест пройдено, 0 failed: политика URL (6 — HTTPS/порты/логин/IP/localhost/чужие домены/редиректы/хосты), индекс пакетов (8 — direct/github, отказ http/чужого домена/IP/неверных полей/дублей/чужой схемы), менеджер загрузок (22 — успешная загрузка с SHA-256 и подписью, доверенная подпись, карантин при несовпадении хеша, `unverified_checksum` без суммы, отмена с удалением `.part`, ошибка сети → `retry` → успех, блокировка редиректа на чужой домен/`http`, разрешённая цепочка редиректов, лимит редиректов, превышение лимита размера, несовпадение `Content-Length` и итогового размера, нехватка места, таймаут ожидания, GitHub Releases с `digest` и редиректом на `objects.githubusercontent.com`, отсутствие файла в релизе, неизвестный пакет, `recover_interrupted`, сортировка списка, сериализация), SHA-256 и WinVerifyTrust (4 — включая реальный неподписанный файл → `unsigned`), миграция v1 → v2 с сохранением данных (5 тестов storage), журнал с типом `download`, отсутствие регрессий ядра каталога.
- Frontend: `npm.cmd run check` — 0 ошибок, 0 предупреждений; `npm.cmd test` — 4 файла, 36 тестов; `npm.cmd run build` — успешно (155 модулей; `dist/catalog/packages.json` 0,60 kB, `dist/catalog/apps.json` 3 012 kB, CSS 47,4 kB, JS 208,6 kB / gzip 63 kB).
- Браузерный предпросмотр (Chromium, 767×849): без флага — пустой индекс, честные сообщения в карточке, «Очереди и загрузках», «Настройках», «Обзоре»; с флагом `apphub.previewDownload=1` — 4 тестовых пакета, успешная имитация загрузки (50% → «Скачано · SHA-256 совпал»), отмена на 27% → «Отменено», ошибка сети на 45% → «Повторить» → попытка 2 → «Скачано», несовпадение SHA-256 → «SHA-256 не совпадает» с карантином; страница «Очередь и загрузки» показывает 4 задачи; «История» получает события «Загрузка начата/завершена» без перезагрузки; ошибок консоли и горизонтальной прокрутки нет.
- Tauri (debug `app-hub.exe`, 260 278 439 байт): сборка exit 0 (~2 мин 07 с); первый запуск создал БД 1 421 312 байт и применил миграцию v2; «Обзор» и «Настройки» показывают индекс пакетов 0, «Загрузки: 0 в истории · активных: 0», миграции `v1 · catalog_core` и `v2 · downloads`, «Хранилище: SQLite · схема БД v2»; «Очередь и загрузки» и карточка RustWTM показывают честные пустые состояния для пакетов; реальная загрузка в Tauri-окне не запускалась (в индексе нет пакетов). Скриншоты: `docs/screenshots/stage3/`. Артефакты проверки удалены (AppData, `subst Q:`, preview-сервер).

### Не проверялось

- Реальная сетевая загрузка в Tauri (`reqwest`/TLS/прокси/редиректы GitHub вживую) — пакетов в индексе нет; движок проверен на mock-транспорте.
- WinVerifyTrust на подписанном доверенном файле (`trusted`) и на файле с недействительной подписью — проверены классификация HRESULT и реальный вызов на неподписанном файле.
- GitHub API вживую (лимиты, переименованные репозитории, реальные `digest`).
- Установка, распаковка, запуск установщиков, инвентаризация, удаление (Этап 4); проверка обновлений (Этап 5).
- MSVC-тулчейн, release-сборка, NSIS, portable-сборка, подпись App Hub, ресурс `packages.json` в `resource_dir` упакованного приложения.
- Одновременные загрузки и гонки (кроме отмены и повтора в тестах); чистая Windows 10 22H2 / Windows 11; `tauri dev`; opener; скринридеры.

## [0.4.0-draft] — 2026-12-27 — Этап 2: ядро каталога (SQLite, поиск и фильтры в Rust, совместимость, журнал)

### Добавлено

- **SQLite и миграции** (`src-tauri/src/storage/mod.rs`): `rusqlite 0.44` (bundled), база `%LOCALAPPDATA%\local.apphub.desktop\apphub.db` (переопределение `APP_HUB_DB_PATH`), таблица `schema_migrations`, миграция `0001_catalog_core` (таблицы `catalog_meta`, `apps`, `app_categories`, `app_review_flags`, `journal`, `settings`), идемпотентное применение миграций и отказ открывать базу от более новой версии приложения.
- **Импорт манифеста в SQLite** (`src-tauri/src/catalog/repository.rs`): валидация `catalog/apps.json` (добавлены проверки `risk`, `free_status`, `architectures`, `maturity`, шаблона `id`), SHA-256 манифеста, импорт одной транзакцией при первом запуске или изменении хеша, пропуск импорта при неизменённом файле, запись события в журнал, полный `record_json` и поисковый индекс `search_text`.
- **Поиск и фильтры в Rust/SQL**: текст (AND по словам, `ё→е`, экранирование `%`/`_`/`\`), статус проверки, категория, тип записи, статус ссылки, флаг `review_flags`, лицензия, зрелость (корзины `A`…`C`, `other`, `unknown`), риск, бесплатность, совместимость; сортировки (порядок каталога, название, статус, тип); пагинация (`limit` по умолчанию 48, максимум 200); фасеты по всему каталогу.
- **Совместимость** (`src-tauri/src/catalog/compat.rs`): `CompatTarget`, статусы `compatible`, `likely_compatible`, `needs_verification`, `incompatible`, `unknown`, причины на русском, разбор минимальной версии Windows (`1809`, `22H2`, `10.0.19045`, `>= 22H2` и т. п.); `WindowsTargetInfo` в `SystemInfo` (семейство Windows 10/11 по сборке, сборка, архитектура, `display`).
- **Система** (`src-tauri/src/system.rs`): номер сборки из версии ОС, нормализованная архитектура, свободное место на системном диске (`GetDiskFreeSpaceExW`).
- **Журнал в SQLite** (`src-tauri/src/journal.rs`): типы `catalog`, `queue`, `settings`, `system`; сохранение между запусками; обрезка длинных полей; очистка.
- **Настройки в SQLite** (`src-tauri/src/settings.rs`): тема в таблице `settings`, перенос значения из `settings.json` Этапа 1 при первом запуске, ошибка при повреждённом значении.
- **Команды Tauri**: `get_catalog_meta`, `reload_catalog`, `get_overview`, `search_catalog`, `get_app`, `get_settings`, `save_settings`, `get_system_info`, `get_journal`, `add_journal_entry`, `clear_journal`. `AppState { db: Mutex<Database>, system }` создаётся в `setup`.
- **Модули**: `clock.rs` (UTC RFC 3339), `catalog/labels.rs` (подписи для поискового индекса).
- **UI**: `CatalogPage` переведён на запросы к ядру каталога (дебаунс 120 мс, догрузка страниц, состояния загрузки/ошибки/пусто, баннер совместимости, подсказка о незаполненных полях), добавлены фильтры «Совместимость», «Лицензия», «Зрелость», «Риск», «Бесплатность», «Источник», «Флаг проверки» и сортировка; `CardPage` грузит запись через `get_app` и показывает блок «Совместимость с текущей системой»; `OverviewPage`, `CategoriesPage`, `SettingsPage`, `HistoryPage`, `QueuePage` переведены на `meta`/`overview`/журнал SQLite; в `SettingsPage` — SHA-256, импорт, миграции, «Перечитать», свободное место; в hash добавлены параметры `link`, `compat`, `license`, `maturity`, `risk`, `free`, `flag`, `sort`.
- **Браузерный предпросмотр**: `src/lib/browserBackend.ts` — зеркало контракта команд в памяти вкладки (SHA-256 через WebCrypto, журнал в памяти, тема в `localStorage`, совместимость не оценивается без ОС).
- **Тесты**: Rust — 48 юнит-тестов (`storage` 4, `clock` 2, `catalog` модель 8, `compat` 10, `repository` 11, `journal` 3, `settings` 6, `system` 4); Vitest — 29 тестов (`catalog.test.ts` — локальное зеркало поиска/фасетов/совместимости на реальном каталоге, `router.test.ts`, `theme.test.ts`).
- **Скрипты и документация**: `scripts/dev/test-rust.ps1`; обновлены `README.md`, `docs/ARCHITECTURE.md`; добавлен `docs/STAGE2_REPORT.md`.

### Изменено

- `get_catalog` (возвращавший весь манифест) заменён набором команд ядра каталога; `src/lib/api.ts`, `appState.svelte.ts` и все страницы переведены на метаданные, обзор, поиск, карточку и журнал.
- Тема больше не пишется в `settings.json`: хранится в SQLite; старый файл читается только для переноса значения.
- Демо-очередь осталась в памяти, но её события теперь пишутся в журнал SQLite; журнал больше не очищается при перезапуске.
- `catalog/apps.json` и исходный каталог `Rust_Windows_10_11_Catalog_Edition_2/` не изменялись.

### Решения

- Ядро поиска и фильтрации — Rust + SQLite (UI не хранит полный каталог и не фильтрует его сам); браузерный предпросмотр использует синхронизированное TypeScript-зеркало с теми же ожиданиями в тестах.
- Фасеты считаются по всему каталогу; результат фильтров показывается строкой «Найдено: N из 513».
- Совместимость на черновике честно не даёт положительных статусов: `windows.*` пусты; записи с упомянутой архитектурой получают «Требует проверки» (10) или «Не совместимо» (1).
- `risk`, `free_status`, `windows.*` не классифицируются без данных; фильтры по пустым значениям возвращают пустой список с пояснением.

### Проверено

- `cargo test --lib` (GNU-тулчейн, `C:\apphub-tools` + `subst Q:`): 48 тестов пройдено, 0 failed — `storage` 4 (миграция, идемпотентность, отказ базе от новой версии, файловая база), `clock` 2, `catalog` модель 8 (включая новые проверки `risk`/`free_status`/`architectures`), `compat` 10 (все пять статусов, `parse_min_build`, цели Windows 10/11, неизвестная цель), `repository` 11 (импорт реального манифеста 513 записей и пропуск неизменённого, фильтры, экранирование LIKE, пагинация, сортировки, фасеты, совместимость на реальных данных 502/10/0/1/0, обзор и категории), `journal` 3, `settings` 6, `system` 4.
- `scripts\dev\test-rust.ps1` — exit 0 (48 тестов, `subst Q:` поднимается скриптом).
- Frontend: `npm.cmd run check` — 0 ошибок, 0 предупреждений; `npm.cmd test` — 29 тестов в 3 файлах; `npm.cmd run build` — успешно (`dist/catalog/apps.json` 3 012 kB, CSS 44,6 kB, JS 178,5 kB, 149 модулей); те же ожидаемые числа поиска/фасетов/совместимости проверяются в TS-зеркале и в Rust.
- Браузерный предпросмотр (Chromium, 767×849): обзор, каталог с 9 селектами и фасетами, поиск «файловый менеджер» → 7 (с фильтром checked → 5), сброс → `#catalog`, `files` → 52, сортировка по названию → `abtop`, «Показать ещё» → 96 из 513, «Риск: Высокий» → пустое состояние с подсказкой, hash с фильтрами; карточки RustWTM/Wisp/несуществующая, блок «Совместимость с текущей системой»; очередь (загрузка карточек через `get_app`, удаление, очистка), история, категории (18, 578), настройки (SHA-256, хранилище «браузерный предпросмотр», «Перечитать» → «не изменился»); ошибок консоли и горизонтальной прокрутки нет.
- Tauri (debug `app-hub.exe`, 230 679 878 байт): первый запуск с `settings.json` Этапа 1 → тёмная тема перенесена в SQLite, создана `apphub.db` (1 400 832 байт), каталог 513/219/17/0 из SQLite; в каталоге баннер совместимости «Совместимо 0 · Вероятно совместимо 0 · Требует проверки 10 · Не совместимо 1 · Неизвестно 502» и теги «Требует проверки» у WinRust/RustWTM; «Настройки» показывают SQLite v1, миграцию `v1 · catalog_core`, SHA-256, «Цель совместимости: Windows 10 · сборка 19045 · x64», свободное место 26,9 ГБ; «Перечитать» → «Каталог не изменился (SHA-256 совпадает)…»; «История» → 1 запись (импорт). После перезапуска без `settings.json` тема осталась тёмной, история сохранила запись прошлого запуска; переключение темы добавило запись «Тема оформления изменена „Тёмная“ → „Светлая“» (2 записи). Скриншоты: `docs/screenshots/stage2/`. Артефакты проверки удалены (БД, кэш WebView2, `subst Q:`, preview-сервер).

### Не проверялось

- Штатный MSVC-тулчейн, release-сборка, установщик NSIS, portable-сборка, подпись Authenticode, ресурс `catalog/apps.json` в `resource_dir` упакованного приложения.
- `npm run tauri dev`; открытие внешних ссылок через opener в Tauri-окне.
- Чистая Windows 10 22H2 x64 / Windows 11 x64; отдельная проверка версии WebView2 Runtime.
- Миграция БД с промежуточной версии схемы (есть только v1: проверены пустая база → v1, идемпотентность и отказ базе от будущей версии).
- Очистка журнала и ошибки записи в SQLite в Tauri-окне (покрыто юнит-тестами и предпросмотром).
- Сетевое обновление каталога, реальные загрузка/установка/обновления; скринридеры, масштабирование 125–200 %, другие браузеры.

## [0.3.0-draft] — 2026-12-27 — Этап 1: каркас Tauri 2 + Svelte/TS, темы A, UI-прототип на реальном каталоге

### Добавлено

- Каркас приложения: `package.json`, `vite.config.ts`, `tsconfig.json`, `svelte.config.js`, `index.html`, `public/theme-init.js`, `public/favicon.png`; Rust-часть в `src-tauri/` (`Cargo.toml`, `build.rs`, `tauri.conf.json`, `capabilities/default.json`, `icons/`).
- Rust-бэкенд (`src-tauri/src/`):
  - `catalog/mod.rs` — типизированная модель `CatalogManifest`/`AppRecord`/`Edition2Verification`, разбор и валидация `catalog/apps.json` (схема `0.1.0-draft`, шаблон `id`, уникальность `id`, известные `record_type`/`verification_status`/`link_status`, категории из перечня схемы (пустой список допустим — `rustpaper`), наличие `edition2_verification` у checked-записей, совпадение `stats` с фактическими данными); `occurrences` в UI не передаётся;
  - `settings.rs` — `Theme { light, dark, system }`, `UiSettings`, чтение и атомарная запись `settings.json` в каталог конфигурации приложения (`%APPDATA%\local.apphub.desktop`);
  - `system.rs` — сведения об ОС через `os_info` (номер сборки Windows не предоставляется крейтом и остаётся `null`);
  - `commands.rs` — команды `get_catalog`, `get_settings`, `save_settings`, `get_system_info`; поиск каталога: `APP_HUB_CATALOG_PATH` → `../catalog/apps.json` (debug) → `resource_dir/catalog/apps.json`, `_up_/catalog/apps.json`, `apps.json`.
- UI (Svelte 5 runes + TypeScript): дизайн-система концепта A для светлой и тёмной тем (`src/app.css`); оболочка с боковой навигацией, верхней панелью и переключателем темы; 9 экранов — Обзор, Каталог, Карточка, Категории, Установлено, Обновления, Очередь, История, Настройки.
- Каталог в UI: 513 записей из `catalog/apps.json` (списки приложений не зашиты в код); поиск, фильтры по статусу проверки, категории и типу, сортировка, «Показано N из M», «Показать ещё», «Ничего не найдено»; фильтры синхронизируются с hash-адресом.
- Карточка приложения: вкладки «Обзор / Требования и совместимость / Источники и метаданные»; findings и рекомендации редакции 2 с пометкой «Заявлено редакцией 2»; `review_flags` — «эвристики для ручной проверки», не оценка риска; `windows.*`, `risk`, `free_status` — «не проверено»/«неизвестно»; заглушка скриншота «Скриншот не загружен»; предупреждения для `catalog_aggregator_url` (Wisp) и записей без прямой ссылки; запись без категорий (`rustpaper`) помечена «Категория не назначена».
- Демо-состояния в памяти с явными пометками: очередь установки (добавление, удаление, очистка; кнопка «Запустить установку» отключена) и журнал событий сеанса. «Установлено» и «Обновления» — честные пустые состояния с планом следующих этапов.
- Браузерный предпросмотр: Vite-плагин `apphub-catalog-asset` (`/catalog/apps.json` в dev и `dist/catalog/apps.json` при сборке), резервное хранение настроек в `localStorage`, ранняя установка темы `theme-init.js`.
- Тесты: Rust — 11 юнит-тестов (`catalog` 7, `settings` 3, `system` 1); фронтенд — Vitest (`catalog.test.ts`, `router.test.ts`, `theme.test.ts`).
- Скрипты: `scripts/check.mjs` (запуск `svelte-check` с повтором только при инфраструктурном сбое content mapper TypeScript 7), `scripts/dev/{env,prepare-toolchain,check,preview,build-tauri,run-app}.ps1` (UTF-8 BOM, PowerShell 5.1).
- Документация: `README.md`, `docs/ARCHITECTURE.md`, `docs/STAGE1_REPORT.md`, раздел 7 «Выбор и реализация в каркасе Этапа 1» в `docs/UI_CONCEPTS.md`.

### Изменено

- `docs/UI_CONCEPTS.md`: зафиксирован выбор концепта A и отличия реализации от HTML-макета (без фиктивных процентов загрузки и демо-таблицы установленных приложений).
- `tsconfig.json`: добавлены типы `node` и `contentMappers` для TypeScript 7; `index.html`: favicon `/favicon.png`.
- `catalog/` и исходный каталог `Rust_Windows_10_11_Catalog_Edition_2/` не изменялись.

### Решения

- Концепт A «Светлый Fluent»; темы «Светлая / Тёмная / Как в системе», по умолчанию — как в системе; выбор сохраняется (в Tauri — в `settings.json` через Rust, в предпросмотре — в `localStorage`).
- В приложении Tauri каталог, настройки и сведения о системе UI получает только через команды Rust; браузерный режим — только предпросмотр.
- Схема каталога `0.1.0-draft`: при несовпадении версии `get_catalog` возвращает ошибку «Нужна миграция схемы», UI показывает экран ошибки с кнопкой «Повторить».
- GNU-сборка в окружении с кириллицей в пути: ASCII-копия тулчейна в `C:\apphub-tools` (`RUSTUP_HOME`, `CARGO_HOME`, `CARGO_TARGET_DIR`), `subst Q:` для исходников, копирование `icons/icon.ico` в `OUT_DIR` в `build.rs` для `windres`.

### Проверено

- `svelte-check` (`npm.cmd run check` и `scripts\dev\check.ps1`): 0 ошибок, 0 предупреждений. `npm.cmd test` (Vitest): 3 файла, 20 тестов пройдено. `npm.cmd run build`: `dist/index.html`, `dist/catalog/apps.json` (3 012 kB), CSS 42 kB, JS 143 kB (gzip 45 kB).
- Rust: `cargo test --lib` — 11 тестов пройдено, 0 failed (реальный каталог 513 записей и счётчики, отклонение чужой схемы/дубликатов/несовпадения stats/битого JSON/неизвестной категории и недопустимого id, настройки, система).
- Браузерный предпросмотр (встроенный Chromium, 767×849, `vite preview` на `http://localhost:4173`): все 9 экранов и переходы; поиск, фильтры статуса/категории/типа, «Показать ещё» (48 → 96), «Ничего не найдено» и сброс; карточки RustWTM (findings редакции 2, эвристики, «не проверено»), Wisp (предупреждение об агрегаторе), RustPaper (пустые категории — «Категория не назначена»), несуществующая запись; очередь (добавление, удаление, отключённый запуск), журнал, категории; темы «Светлая / Тёмная / Как в системе» и сохранение в `localStorage`; горизонтальной прокрутки нет; новых ошибок загрузки ресурсов нет.
- Tauri: `npm.cmd run tauri -- build --debug --no-bundle` — exit 0, собран `C:\apphub-tools\target\debug\app-hub.exe` (218 324 918 байт). Запуск: окно «App Hub» открывается, WebView2 работает; каталог загружен через Rust `get_catalog` (513 записей, 219 приложений, 17 проверено редакцией 2, 6 рекомендаций); `get_system_info` показывает в верхней панели «Windows · 10.0.19045 · x86_64»; `save_settings` записал `%APPDATA%\local.apphub.desktop\settings.json` (`{"theme":"dark"}`, затем `{"theme":"system"}`); после перезапуска `get_settings` восстановил тёмную тему; выбор «Как в системе» вернул светлую. Скриншоты: `docs/screenshots/stage1/`. Артефакты проверки (settings.json, кэш WebView2, `subst Q:`, preview-сервер) после проверки удалены/остановлены.

### Не проверялось

- Штатный MSVC-тулчейн и `tauri build` с установщиком NSIS, release-профиль, portable-сборка, подпись Authenticode, ресурс `catalog/apps.json` в `resource_dir` упакованного приложения.
- `npm run tauri dev`, открытие внешних ссылок через opener в Tauri-окне, чистая Windows 10 22H2 / Windows 11, масштабирование 125–200 %, скринридеры, другие браузеры.
- Реальная загрузка, установка и обновления (не реализованы).

## [0.2.0-draft] — 2026-12-27 — Этап 1: варианты интерфейса (макеты до каркаса)

### Добавлено

- `design/index.html` — галерея трёх концептов интерфейса с масштабируемыми iframe-превью, описанием, плюсами/минусами и ссылками на экраны.
- `design/concept-a.html` — концепт **A «Светлый Fluent»**: приветствие и поиск на обзоре, рекомендации карточками, каталог списком, карточка с вкладками и findings редакции 2, демо-очередь, пустое состояние «Установлено» + демо-таблица.
- `design/concept-b.html` — концепт **B «Тёмный командный центр»**: иконочный рельс, метрики и покрытие `link_status`, топ категорий, сетка каталога, тёмная карточка с вкладками, очередь-конвейер, демо-таблица.
- `design/concept-c.html` — концепт **C «Компактный навигатор»**: тёплая палитра, режим «список + инспектор» в каталоге, сводка с состоянием каталога, компактные очередь и установленные.
- `docs/UI_CONCEPTS.md` — описание концептов, что взято из реальных данных Этапа 0, что является демо-состоянием, сценарии проверки и вопросы для выбора.

### Детали

- Все макеты автономны (один HTML-файл, встроенные CSS/JS/SVG, без сети и внешних библиотек), кликабельны и используют реальные записи из `catalog/apps.json` (RustWTM, Teka, Seelen UI, CC Switch, Smooth, WinRust, FilesMate, Windhawk, Wisp, LM Studio, Biome и др.).
- Скриншоты приложений не подменяются изображениями: показана нейтральная заглушка «Скриншот не загружен».
- Кнопки установки/запуска отключены; экраны очереди и заполненного «Установлено» явно помечены как демо-состояния.
- Реальные данные: 513 записей, 219 `application`, 8 `ecosystem_tool`, 286 `candidate_name`; 17 проверено редакцией 2; `link_status` 148/291/66/6/1/1; топ категорий; findings редакции 2 для 14 характерных записей.
- Навигационные разделы «Категории», «Обновления», «История», «Настройки» в макетах открывают экран-заглушку.

### Проверено

- Открытие всех трёх концептов и галереи во встроенном Chromium-браузере OpenCode: 0 ошибок консоли, нет горизонтальной прокрутки.
- Сценарии: поиск в A и B, открытие карточки из результатов, фильтр «Имена» и выбор `Biome` в инспекторе C, переключение на очередь/установленные/заглушку во всех концептах.
- Визуально просмотрены скриншоты обзоров A/B/C, каталогов A/B, карточек A/B/C, очереди B и галереи.
- Галерея масштабирует превью 1460×900 под ширину контейнера без горизонтального скролла.

### Не проверялось

- Каркас Tauri + Svelte/TS и WebView2 не создавались: сначала требуется выбор направления пользователем.
- Реальная адаптивность/доступность на всех размерах и в других браузерах; реальные скриншоты; сеть и установка.

## [0.1.0-draft] — 2026-12-27 — Этап 0: аудит каталога и черновик схемы

### Добавлено

- `docs/CATALOG_AUDIT.md` — отчёт о полноте импорта каталога редакции 2 (301 строка таблиц, 9 исключений, 17 строк редакции 2, списки 1.2/2.2/4.2/5), 513 уникальных записей, ссылки, дубли, алиасы, ограничения и результаты сверки копий.
- `docs/CATALOG_SCHEMA.md` — описание JSON-схемы, правил маппинга полей, категорий, эвристик и версионирования.
- `catalog/schema.json` — JSON Schema draft 2020-12 для `catalog/apps.json`.
- `catalog/apps.json` — черновик нормализованного датасета: 513 записей (`application` 219, `ecosystem_tool` 8, `candidate_name` 286) и 1168 сырых вхождений MD/XLSX.
- `catalog/sources.json` — манифест 7 входных файлов с размерами и SHA-256; сетевые источники не используются.
- `catalog/audit-data.json` — машинный аудит: таблицы, дубли, битые ссылки, исключения раздела 6, алиасы, сводные счётчики.
- `catalog/copies-check.json` — отчёт сверки MD/XLSX/DOCX/HTML и опциональной PDF-проверки.
- `scripts/stage0/build-stage0.ps1` — воспроизводимая генерация `apps.json`, `audit-data.json`, `sources.json`.
- `scripts/stage0/validate-stage0.ps1` — проверка по подмножеству JSON Schema, семантическим инвариантам и SHA-256.
- `scripts/stage0/verify-copies.ps1` — сверка копий каталога; PDF-проверка вынесена в ключ `-Pdf`.
- `CHANGELOG.md` — этот файл.

### Учтено при импорте

- 2.2: имя `Biome` (группа «Разработка») не найдено в таблицах/разделе 5 и создано как `candidate_name` (`name_only_from_2_2`); остальные 97 упоминаний 2.2 сопоставлены с существующими записями.
- Алиасы: `Teka File Manager → Teka`, `Mullvad VPN app/client → Mullvad VPN`, `Litho → deepwiki-rs / Litho`.
- Ссылка Wisp из пункта 1.2 распознана как агрегатор (`catalog_aggregator_url`), а не upstream.
- 70 битых markdown-ссылок GitHub search сохранены как `malformed_link`; 6 generic GitHub URL не считаются репозиториями.
- Конфликт URL `llmfit` помечен `multiple_distinct_urls`; выбран вариант из 4.1.
- Дубли внутри разделов и повторные вхождения сохранены полностью; 63 записи имеют повторные вхождения в таблицах/пунктах, 7 — повторы внутри одного раздела.
- `risk`, `free_status`, `windows.*` оставлены `unknown`/`null`; `screenshots`, `packages`, `dependencies`, `install_notes`, `uninstall_notes` пусты.

### Проверено

- `build-stage0.ps1`: 301 строка таблиц приложений + 9 исключений = 310 строк XLSX; 0 несопоставленных, 0 пропусков, 0 расхождений MD↔XLSX по имени/URL.
- `validate-stage0.ps1`: `VALIDATION OK: 513 records` — схема (подмножество draft 2020-12), семантические инварианты, SHA-256 входных файлов.
- `verify-copies.ps1`: HTML↔XLSX — 310 строк данных, 2177 ячеек, 0 различий; MD↔XLSX — 0 различий в непроектных ячейках и по имени/URL; DOCX↔MD — 0 различий в непроектных ячейках и по имени/URL; DOCX↔XLSX — 0 различий.
- Разовая ручная PDF-проверка (Word COM): 25 страниц, 68 539 символов, все 221 отображаемое имя табличных записей найдены в тексте; автоматическая PDF-сверка не выполнялась.

### Не проверялось

- Сеть, официальные страницы/релизы, лицензии, хеши и подписи пакетов, скриншоты, зависимости.
- Реальный запуск приложений и установщиков на Windows 10/11; установщики не запускались.
- Полноценным внешним JSON Schema-валидатором схема не проверялась (использован валидатор на PowerShell).
- UI, установка, обновление, удаление — не начинались до согласования Этапа 0.

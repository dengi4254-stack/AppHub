# Архитектура App Hub — прототип Этапа 7 (проверенные пакеты, CI и уведомление об обновлении App Hub)

**Дата:** 2026-12-28  
**Статус:** прототип 0.1.5 / черновик 0.9.0-draft: ядро каталога (SQLite, поиск, совместимость, журнал), безопасная загрузка пакетов, установка после явного подтверждения (Portable ZIP, Portable EXE, EXE/MSI, учёт, запуск, удаление, инвентаризация реестра), проверка обновлений по локальному индексу, очередь пакетных операций, проверка обновления самого App Hub по подписанному манифесту (режим «только уведомление»). В индексе `catalog/packages.json` — 117 записей: две проверенные вручную (`zoxide 0.11.0`, `FilesMate Polish454`) и 115 пакетов из официальных GitHub Releases (SHA-256 из `digest` GitHub; ручная установка не проверялась): 50 Portable ZIP, 7 Portable EXE, 3 EXE-установщика, MSI `Sniffnet` (плюс ранее добавленные 54 EXE/MSI). Добавлены CI-workflow `.github/workflows/build-windows.yml` (MSVC; проверен в CI, релизы `v0.1.0`–`v0.1.3`), `docs/RELEASE.md`, `docs/UPDATE_DESIGN.md`, `docs/STAGE7_REPORT.md`, `docs/STAGE8_REPORT.md`, `docs/CANDIDATE_VERIFICATION.md`; `tauri-plugin-opener` заменён ограниченной командой `open_external_url`. Проверено на Windows 10 22H2 x64 (19045), включая живую проверку обновления App Hub; Windows 11 не проверялась (решение владельца).  
**Связанные документы:** `TECHNICAL_SPEC_RUST_WINDOWS_APP_HUB.md`, `SECURITY.md`, `docs/THREAT_MODEL.md`, `docs/INSTALLER_BEHAVIOR.md`, `docs/UPDATE_DESIGN.md`, `docs/RELEASE.md`, `docs/TEST_PLAN.md`, `docs/STAGE1_REPORT.md` … `docs/STAGE7_REPORT.md`, `CHANGELOG.md`.

## 1. Цели и границы Этапа 5

Что входит в Этап 5 (поверх Этапов 2–4):

- **проверка обновлений** (`updates.rs`): детерминированное сравнение версий (`VersionKey`: 1–4 числовых сегмента, необязательный `v`, pre-release, build-метаданные; неоднозначные строки → `None`); `check_updates` по локальному индексу `catalog/packages.json` без сети и без автообновления; статусы `update_available`, `up_to_date`, `installed_newer`, `unknown`, `no_package`, `blocked`; подбор пакета по `app_id` + типу (приоритет `package_id`, несколько равноправных кандидатов → `unknown`); блокировки при несовместимости, отсутствии приложения в каталоге или папки Portable; `release_notes`, `license` (предупреждение при отличии от каталога), `config_paths`, эвристики каталога;
- **расширение `PackageSpec`**: необязательные `release_notes`, `license`, `config_paths` (только `portable_zip`, относительные пути внутри папки установки, ≤ 32);
- **очередь пакетных операций** (`queue.rs`): таблица `queue_items` в SQLite, `QueueService` (`state`, `add`, `remove`, `clear_finished`, `confirm`, `cancel`), событие `queue://changed`; план с составом/версиями, оценкой объёма загрузки, типами пакетов, местами установки, правами/UAC, зависимостями (не описаны в индексе), перезагрузками, предупреждениями и блокерами; подтверждения — принятие рисков, отдельное для каждого пункта с эвристиками администратора/оболочки, отдельная галочка резервной копии конфигурации (по умолчанию выключена); последовательное выполнение: повторная проверка плана → повторное использование проверенного файла нужной версии/SHA-256 или новая загрузка → `prepare`/`prepare_update` → `confirm` → ожидание итога; статусы пунктов `pending/downloading/installing/completed/unverified/failed/skipped/cancelled`; отмена ожидающих и активной загрузки (запущенный установщик не прерывается); `recover_interrupted_queue` при старте;
- **обновление установленных программ** (`installs/manager.rs`): `prepare_update`, `ConfirmOptions.backup_config`, поля `installs.update_installed_id`/`backup_dir`;
  - Portable ZIP: staging `<target>.update-<install_id>` → безопасная распаковка → обязательный `executable` внутри staging → необязательная резервная копия объявленных `config_paths` в `apps/<app_id>/backups/<package_id>/<install_id>` (обычные файлы/папки, symlink отклоняется, лимиты 5 000 файлов / 256 МиБ) → `target → old`, `stage → target` с откатом при сбое → удаление `old` → upsert `installed_apps` с сохранением `id`; при любой ошибке старая версия и данные не меняются;
  - EXE/MSI: подтверждение по записи обновляемой программы в реестре (прежний ключ или новая запись с тем же отображаемым именем); запись не найдена или версия в реестре не изменилась → `completed_unverified`, старая запись сохраняется; при подтверждении запись `installed_apps` обновляется на месте;
- **SQLite v4** (`0004_queue_and_updates`), журнал `kind = update` (7 типов), 7 новых команд (всего 32);
- **UI:** полноценные страницы «Обновления» и «Очередь и загрузки», `QueueItemRow`, кнопки «В очередь» в карточках, счётчики и журнал;
- **браузерный предпросмотр:** имитация проверки обновлений и очереди (в памяти вкладки).

Что уже было ранее:

- **ядро каталога (Этап 2):** SQLite с версионируемыми миграциями, импорт `catalog/apps.json`, поиск/фильтры/фасеты в Rust, оценка совместимости, журнал в SQLite, тема в SQLite;
- **видимость каталога (0.1.5):** поиск, обзор, категории и фасеты показывают только записи, для которых в `catalog/packages.json` есть пакет типа `portable_zip`/`portable_exe`/`exe`/`msi` (`PackageIndex::installable_app_ids`, `repository::search_visible`/`get_overview_visible`/`compute_facets_visible`/`list_categories_visible`, фильтр по `apps.id IN (...)`/`1 = 0`); сейчас это 116 приложений из 513 записей, остальные 397 скрыты из выдачи (прямая карточка `get_app` остаётся доступной); браузерный предпросмотр фильтрует так же по `/catalog/packages.json`;
- **описания из источников** `catalog/descriptions.json` (390 записей: 143 приложения с GitHub-репозиторием — `description` GitHub API + очищенный фрагмент README, 247 кандидатов — описание найденного репозитория GitHub); подключается во фронтенд (`src/lib/descriptions.ts`) и показывается в карточке в блоке «Описание из источника» со ссылкой, без перевода и смысловой правки; `catalog/apps.json` не изменяется;
- **индекс пакетов** `catalog/packages.json` (схема `0.1.0-draft`): описания установочных файлов с источником `direct` (официальная HTTPS-ссылка + белый список доменов) или `github_release` (репозиторий, необязательный тег, точное имя файла релиза); типы `portable_zip` (с необязательным относительным путём запуска `executable`), `portable_exe` (одиночный официальный `.exe` копируется в папку App Hub под исходным именем из ассета/ссылки), `exe`, `msi`; в поставке — 117 записей (2 проверенных вручную + 115 из официальных GitHub Releases);
- **безопасная загрузка (Этап 3):** HTTPS-политика и белый список доменов, проверка каждого перенаправления, API GitHub Releases, потоковая запись с лимитами, SHA-256 и карантин, WinVerifyTrust, отмена/повтор, история в SQLite, события `downloads://changed`;
- **установка после подтверждения (Этап 4, `src-tauri/src/installs/`):**
  - **план установки** (`prepare`) — только для завершённой загрузки `verified`/`unverified_checksum`; файл перепроверяется по SHA-256, `invalid`-подпись блокирует установку, собираются предупреждения и требования подтверждений; ничего не запускается и не изменяется;
  - **подтверждение** (`confirm`) — явные `accept_risks` (сумма не подтверждена или подпись не `trusted`) и `accept_special` (эвристики каталога `review_possible_admin_or_service`, `review_possible_shell_or_desktop_change`); файл ещё раз проверяется по SHA-256; фоновая операция;
  - **Portable ZIP** — безопасная распаковка в папку установки (по умолчанию `<локальные данные приложения>/apps/<app_id>/<package_id>`, корень переопределяется `APP_HUB_APPS_DIR`); архив отклоняется целиком при `..`, абсолютных путях и букве диска, двоеточиях (ADS), символических ссылках, дубликатах путей (включая различие только регистром) и превышении лимитов (5 000 файлов, 4 ГиБ всего, 2 ГиБ на файл); при ошибке распакованная папка удаляется; своя папка — только абсолютный путь внутри папки приложений App Hub или профиля пользователя, без `..`, не системный каталог, не файл, не непустая папка; наличие файла запуска `executable` проверяется после распаковки;
  - **EXE/MSI** — запуск установщика через `ShellExecuteExW` в отдельном потоке с COM STA: `open`, при `ERROR_ELEVATION_REQUIRED` — `runas` (обычный системный запрос UAC); окна установщика и UAC не подавляются, ответы за пользователя не вводятся; ожидание завершения; коды `0`/`3010`/`1641` — успешное завершение (для `3010`/`1641` — пометка о перезагрузке), `1223`/`1602` от ShellExecute/установщика — отмена пользователем, остальные — ошибка с расшифровкой типовых кодов;
  - **подтверждение результата** — успех подтверждается только фактами: для Portable — распакованные файлы и найденный файл запуска; для EXE/MSI — новые записи в списке установленных программ реестра Windows (снимок до/после). Код 0 без новых записей или без файла запуска → `completed_unverified` («Завершено, но не подтверждено»), а не ложное «Установлено»;
  - **учёт** — таблицы `installs` (планы/операции) и `installed_apps` (Portable: `portable_dir`, EXE/MSI: `external` с ключом реестра и `UninstallString`); при старте активные операции (`extracting`/`launching`) помечаются `failed` как прерванные; события `installs://changed`;
  - **удаление** (`uninstall_app`) — только после явного подтверждения: Portable — удаление только записанной папки установки с повторной проверкой безопасного пути; `external` — запуск штатного `UninstallString` (программа + параметры) с ожиданием завершения; запись удаляется при коде `0`/`3010`/`1641`, иначе сохраняется с пояснением;
  - **запуск** (`launch_installed`) — только Portable-исполняемый файл, лежащий внутри записанной папки установки, без ожидания завершения;
  - **инвентаризация** (`scan_system_programs`) — чтение ветвей `Uninstall` реестра Windows (HKLM/HKCU, 64- и 32-битный views), фильтр `SystemComponent=1`, `ParentKeyName`, пустых имён; только чтение; справочный список;
  - **журнал** — тип `install`: план, начало, успех/замечания, ошибка, отмена, удаление, запуск, прерванные операции;
- **UI:** карточка пакета (кнопка установки после загрузки, план с предупреждениями/чекбоксами/папкой Portable, строка операции, повторный план), страница «Установлено» (реестр App Hub, операции установки, «Обнаружено в Windows», подтверждение удаления), журнал с типом «Установка», счётчики в «Настройках» и «Обзоре»;
- **браузерный предпросмотр** — зеркало в памяти вкладки: имитация загрузки, плана, распаковки/запуска установщика, удаления и запуска для тестовых пакетов под флагом `localStorage apphub.previewDownload = '1'`; реальные файлы и реестр не затрагиваются.

Чего нет:

- сетевой проверки обновлений установленных программ (GitHub Releases API/сайты) и автоматического обновления — для них сравнение идёт только с локальным индексом пакетов; автоматической загрузки/установки обновлений самого App Hub тоже нет (только уведомление по подписанному манифесту);
- заполнения черновика каталога (`windows.*`, `risk`, `free_status`, `packages`, `screenshots`) и проверенных пакетов для остальных записей (в индексе только `zoxide` и `FilesMate`; `keel` недоступен — репозиторий 404);
- автоматических точек восстановления и отката изменений системы; отката EXE/MSI-обновления;
- резервной копии конфигурации для EXE/MSI и для Portable без объявленных `config_paths`;
- запуска EXE/MSI-установленных программ из App Hub (только Portable; остальные — через «Пуск»/ярлык);
- сетевого обновления каталога и метаданных релизов вне загрузки конкретного пакета;
- подписанного установщика NSIS и portable-сборки (решение владельца: без Authenticode);

## 2. Общая схема

```
┌──────────────────────────── WebView2 (Tauri) ────────────────────────────┐
│  Svelte 5 UI (src/)                                                       │
│  App.svelte → Обзор, Каталог, Карточка, Категории, Установлено, Обновления,│
│               Очередь и загрузки, История, Настройки                      │
│  appState.svelte.ts: meta, overview, settings, system, packages,          │
│      downloads, installs, installedApps, systemPrograms, queueState,       │
│      updatesReport (SQLite + события), история                            │
│  api.ts: invoke(...) в Tauri / browserBackend.ts в браузере               │
└───────────────────────────────┬───────────────────────────────────────────┘
                                │ Tauri IPC + события downloads://changed,
                                │ installs://changed, queue://changed
┌───────────────────────────────▼───────────────────────────────────────────┐
│  Rust-бэкенд (src-tauri/src/)                                             │
│  commands.rs   34 команды (каталог, настройки, журнал, пакеты, загрузки,  │
│                установка, инвентаризация, удаление, запуск, обновления,   │
│                очередь, проверка обновления App Hub, открытие https-ссылки)│
│  storage/      SQLite: v1 catalog_core, v2 downloads, v3 installs,         │
│                v4 queue_and_updates                                       │
│  catalog/      модель/валидация манифеста, repository, compat, labels     │
│  packages.rs   индекс пакетов: модель, валидация (executable, release_notes,│
│                license, config_paths), загрузка индекса                   │
│  downloads/    manager · policy · transport · github · integrity          │
│  installs/     manager (установка/обновление/удаление/запуск) · archive · │
│                launcher · inventory                                       │
│  updates.rs    сравнение версий и проверка обновлений по локальному индексу│
│  app_update.rs проверка подписанного latest.json (minisign), только уведомление│
│  queue.rs      очередь: план, подтверждения, последовательное выполнение  │
│  journal.rs · settings.rs · system.rs · clock.rs                          │
└───────┬───────────────────────┬─────────────────────────┬─────────────────┘
        │ fs + SHA-256          │ rusqlite                │ ShellExecuteExW,
        ▼                       ▼                         │ реестр (только чтение)
 catalog/apps.json      %LOCALAPPDATA%\local.apphub.desktop\│
 catalog/packages.json   apphub.db (apps, downloads, installs,│
 (2 проверенные записи)  installed_apps, queue_items, journal, settings…)│
                         downloads/ (файлы, .tmp/, quarantine/)│
                         apps/<app_id>/<package_id>/ (Portable ZIP)│
                         apps/<app_id>/backups/<package_id>/… (копии конфигурации)│
```

Браузерный предпросмотр без Tauri: Vite-плагин отдаёт `/catalog/apps.json` и `/catalog/packages.json`; `src/lib/browserBackend.ts` повторяет контракт команд в памяти вкладки, включая имитацию загрузок и установки (файлы не скачиваются/не распаковываются, установщики не запускаются).

## 3. Rust-бэкенд

### 3.1. Модули

| Файл | Назначение |
|---|---|
| `src/main.rs` | Точка входа: вызывает `app_hub_lib::run()`. |
| `src/lib.rs` | `setup`: открывает и мигрирует SQLite, помечает прерванные загрузки/операции установки/очереди, собирает `SystemInfo`, загружает индекс пакетов, создаёт `ReqwestTransport` (общий для загрузок и проверки обновления App Hub), `DownloadService`, `InstallService`, `QueueService` (`CompatTarget`, `TauriQueueNotifier`), определяет корень `apps/`; регистрирует 34 команды. |
| `src/commands.rs` | Tauri-команды; `AppState { db, system, packages, downloads, installs, queue, app_update_transport }`. |
| `src/app_update.rs` | Проверка обновления App Hub: `check_for_update`, `check_with_key`, `verify_manifest_signature` (minisign-verify), `fetch_small` (HTTPS-политика GitHub, редиректы ≤5, лимиты 64 КиБ/8 КиБ, таймаут 20 с), `AppUpdateStatus`/`AppUpdateReport`; встроенный `PUBLIC_KEY_B64`; 9 тестов. |
| `src/storage/mod.rs` | `Database`, `migrate()`, `schema_version()` (= 4), `applied_migrations()`; миграции `0001_catalog_core`, `0002_downloads`, `0003_installs`, `0004_queue_and_updates`. |
| `src/catalog/mod.rs` | Модель манифеста каталога (`CatalogManifest`, `AppRecord`, …), `parse_manifest`, валидация. |
| `src/catalog/repository.rs` | Импорт/синхронизация манифеста, `search`, `compute_facets`, `get_overview`, `list_categories`, `get_app`, `build_search_text`. |
| `src/catalog/compat.rs` | `CompatTarget`, `CompatibilityStatus`, `evaluate()`, `parse_min_build()`. |
| `src/catalog/labels.rs` | Русские подписи для поискового индекса. |
| `src/packages.rs` | `PackageSpec` (включая `executable`, `release_notes`, `license`, `config_paths`), `PackageKind`, `PackageArchitecture`, `PackageSource`, `PackageManifest`, `PackageIndex`, `PackageIndexInfo`; `validate_spec`, `parse_manifest`, `resolve_packages_path`, `load_index`. |
| `src/downloads/mod.rs` | Экспорт подмодулей и типов. |
| `src/downloads/policy.rs` | HTTPS-политика: `validate_https_url`, `validate_hostname`, `check_url_against_hosts`, `check_download_url`, `resolve_redirect`, `MAX_REDIRECTS = 5`. |
| `src/downloads/transport.rs` | `Transport` (trait), `HttpResponse`, `ByteStream`, `ReqwestTransport` (`redirect::Policy::none`, `https_only`, connect-timeout 15 с, ошибки без URL). |
| `src/downloads/github.rs` | `resolve_github_asset`: `api.github.com/repos/{repo}/releases/latest` или `/tags/{tag}`, выбор файла по точному `asset_name`, проверка доменов, `digest` → SHA-256. |
| `src/downloads/integrity.rs` | `sha256_hex`, `sha256_file`, `is_sha256_hex`, `SignatureStatus`, `SignatureVerifier`, `SystemVerifier`, `verify_authenticode` (WinVerifyTrust), `classify_verify_result`. |
| `src/downloads/manager.rs` | `DownloadStatus`, `DownloadTask`, `DownloadLimits`, `DownloadNotifier`, `TauriNotifier`, `DownloadService` (`start`, `cancel`, `retry`, `list`, `get`), `recover_interrupted`, SQLite-функции, цикл загрузки и финализация. |
| `src/installs/mod.rs` | Экспорт подмодулей и типов установки. |
| `src/installs/manager.rs` | `InstallStatus`, `InstallTask` (включая `update_installed_id`, `backup_dir`), `InstalledApp`, `ConfirmOptions` (`backup_config`), `InstallNotifier`/`TauriInstallNotifier` (`installs://changed`), `InstallService` (`prepare`, `prepare_update`, `confirm`, `cancel`, `list`, `get`, `list_installed`, `scan_system_programs`, `uninstall_app`, `launch_installed`), проверка путей Portable, staging-обновление Portable, резервная копия `config_paths`, обновление EXE/MSI по реестру, SQLite `installs`/`installed_apps` (upsert), `recover_interrupted_installs`, `installed_summary`. |
| `src/updates.rs` | `VersionKey`, `compare_versions`, `UpdateStatus`, `UpdateCandidate`, `UpdatesReport`, `check_updates` (локальный индекс, каталог и совместимость, лицензия/заметки/config_paths), `log_update_check`. |
| `src/queue.rs` | `QueueAction`, `QueueStatus`, `QueueItem`, `QueueItemView`, `QueueSummary`, `QueueState`, `QueueService` (`state`, `add`, `remove`, `clear_finished`, `confirm`, `cancel`), `QueueNotifier`/`TauriQueueNotifier` (`queue://changed`), формирование плана и блокеров, последовательный `run_queue`, `recover_interrupted_queue`. |
| `src/installs/archive.rs` | `extract_zip_safely`, `ExtractLimits` (5 000 файлов, 4 ГиБ всего, 2 ГиБ на файл), `ExtractSummary`; защита от path traversal, абсолютных/дисковых путей, ADS, symlink, дубликатов; ZIP открывается через `zip 9` (backend `flate2` с `rust_backend`). |
| `src/installs/launcher.rs` | `LaunchSpec`, `LaunchOutcome`, `ProcessLauncher` (trait), `ShellLauncher` (отдельный поток + COM STA, `ShellExecuteExW` с `SEE_MASK_NOCLOSEPROCESS \| SEE_MASK_NOASYNC \| SEE_MASK_FLAG_NO_UI`, `open` → `runas` при `ERROR_ELEVATION_REQUIRED`, ожидание и код завершения), `split_command_line`, `resolve_program`, `is_user_cancelled`, `open_external_url` (только https-URL с полным доменом, `ShellExecuteW("open", …)`). |
| `src/installs/inventory.rs` | `SystemProgram`, `SystemInventory` (trait), `RegistryInventory` (`RegOpenKeyExW`/`RegEnumKeyExW`/`RegQueryValueExW` по HKLM/HKCU × 64/32), `hidden_entry` (фильтр `SystemComponent`, `ParentKeyName`, пустых имён). |
| `src/journal.rs` | Журнал: типы `catalog`, `queue`, `settings`, `system`, `download`, `install`, `update`. |
| `src/settings.rs` | Тема в SQLite + перенос из `settings.json` Этапа 1. |
| `src/system.rs` | `SystemInfo`, `WindowsTargetInfo`, `free_disk_bytes()`. |
| `src/clock.rs` | UTC-метки времени RFC 3339 и миллисекунды Unix. |

Зависимости (`Cargo.toml`): `tauri 2`, `serde`, `serde_json`, `os_info 3`, `rusqlite 0.44` (bundled), `sha2 0.11`, `reqwest 0.13` (`native-tls`, `stream`, `json`; без gzip/http2/system-proxy), `tokio 1` (`rt-multi-thread`, `sync`, `time`, `fs`, `io-util`, `macros`), `futures-util 0.3`, `url 2`, `bytes 1`, `zip 9` (`default-features = false`, `deflate-flate2`), `flate2 1` (`rust_backend`), `minisign-verify 0.3.2` (MIT), `base64 0.23`; для Windows — `windows-sys 0.61` (файловая система, WinTrust, Cryptography, Foundation, Shell, WindowsAndMessaging, Registry, Threading, Com). `tauri-plugin-opener` удалён (открытие ссылок — `open_external_url`). `rust-version = "1.85"`. Крейт — `rlib` (`app_hub_lib`).

### 3.2. Команды Tauri (34)

Каталог и обзор: `get_catalog_meta`, `reload_catalog` (каталог + перечитывание индекса пакетов), `get_overview`, `search_catalog`, `get_app`.
Настройки, система, журнал: `get_settings`, `save_settings`, `get_system_info`, `get_journal`, `add_journal_entry`, `clear_journal`.
Пакеты и загрузки: `list_packages(app_id?)`, `get_package_index_info`, `list_downloads`, `start_download(package_id)`, `cancel_download(task_id)`, `retry_download(task_id)`.
Установка, инвентаризация, удаление: `prepare_install(package_id, download_task_id?)`, `confirm_install(install_id, accept_risks, accept_special, target_dir?, backup_config?)`, `cancel_install(install_id)`, `list_installs`, `list_installed_apps`, `scan_system_programs`, `launch_installed(installed_id)`, `uninstall_app(installed_id, confirmed)`.
Обновления и очередь: `check_updates()`, `get_queue()`, `add_queue_item(package_id, installed_id?)`, `remove_queue_item(item_id)`, `clear_queue_finished()`, `confirm_queue(accept_risks, special_item_ids, backup_item_ids)`, `cancel_queue()`.
Обновление App Hub и ссылки: `check_app_update()` (подписанный `latest.json`/`.sig` в GitHub Releases, только уведомление), `open_external_url(url)` (только https-URL с полным доменом, открывает браузер по умолчанию).

`check_updates` выполняет импорт каталога при необходимости, считает отчёт по локальному индексу и пишет событие проверки в журнал. `confirm_queue` проверяет план/подтверждения и запускает `run_queue` в `tauri::async_runtime::spawn`, возвращая текущее состояние; дальнейшие изменения приходят событием `queue://changed` (payload — `QueueState`). `confirm_install` создаёт план/переводит его в `extracting`/`launching` и запускает фоновую задачу; изменения приходят событием `installs://changed`; `uninstall_app` — `async` с `spawn_blocking`.

### 3.3. Схема SQLite (версия 4)

Миграция `0001_catalog_core`: `catalog_meta`, `apps` (фильтруемые колонки + `search_text` + `record_json`), `app_categories`, `app_review_flags`, `journal`, `settings`.

Миграция `0002_downloads`: таблица `downloads` (снимок пакета `package_json`, `source_url`, `resolved_url`, `file_path`, `expected_sha256`, `actual_sha256`, `size_bytes`, `downloaded_bytes`, `status`, `error`, `signature_status`, `signature_detail`, `attempts`, `created_at`, `updated_at`, `completed_at`; индексы `status`, `package_id`, `created_at`). Статусы: `queued`, `downloading`, `verifying`, `verified`, `unverified_checksum`, `checksum_mismatch`, `failed`, `cancelled`, `interrupted`. При старте `recover_interrupted` переводит `queued/downloading/verifying` в `interrupted` и пишет в журнал.

Миграция `0003_installs` (Этап 4):

| Колонка `installs` | Смысл |
|---|---|
| `id` | `inst-<миллисекунды>-<счётчик>` |
| `package_id`, `app_id`, `title`, `kind`, `version`, `package_json` | Снимок пакета на момент плана. |
| `download_task_id` | Ссылка на завершённую загрузку, по которой построен план. |
| `source_file`, `file_sha256` | Путь и SHA-256 проверенного файла на момент плана. |
| `status` | `planned`, `extracting`, `launching`, `completed`, `completed_unverified`, `failed`, `cancelled`. |
| `target_dir`, `executable_path` | Папка установки Portable и найденный файл запуска (относительно неё проверен). |
| `installer_exit_code` | Код завершения EXE/MSI-установщика. |
| `result`, `error` | Человекочитаемый итог операции / текст ошибки. |
| `detected_json` | Новые записи реестра Windows, обнаруженные после установки EXE/MSI (`SystemProgram[]`). |
| `signature_status`, `checksum_verified` | Снимок проверки загрузки: подпись и подтверждённость SHA-256. |
| `requires_risk_acceptance`, `requires_special_confirmation` | Какие подтверждения требует план. |
| `warnings_json` | Предупреждения плана. |
| `created_at`, `started_at`, `finished_at` | Время UTC (RFC 3339). |
| `update_installed_id` | Для обновления — `id` записи `installed_apps`, которую заменяет операция. |
| `backup_dir` | Папка резервной копии конфигурации, если пользователь отметил её в плане очереди. |

| Колонка `installed_apps` | Смысл |
|---|---|
| `id` | `<install_id>:portable` для Portable или `<install_id>:registry:<index>` для записей реестра. |
| `app_id`, `package_id`, `install_id`, `title`, `version`, `kind` | Связь с каталогом и операцией установки. |
| `install_dir`, `executable_path` | Папка установки и проверенный путь запуска (Portable). |
| `uninstall_kind` | `portable_dir` — папка App Hub; `external` — запись реестра Windows. |
| `registry_key`, `uninstall_string`, `publisher` | Для `external`: ключ реестра, команда штатного удаления, издатель. |
| `size_bytes`, `installed_at`, `status` | Размер, время UTC, `installed` (для Portable при отсутствии папки вычисляется `missing`). |

Индексы: `installs(status)`, `installs(package_id)`, `installs(created_at)`, `installed_apps(app_id)`, `installed_apps(install_id)`. При старте `recover_interrupted_installs` переводит `extracting`/`launching` в `failed` с пояснением о прерывании и пишет запись в журнал. Миграции применяются по порядку (`schema_migrations`), база от более новой версии приложения отклоняется. Проверено обновление v1 → v4 с сохранением данных.

Миграция `0004_queue_and_updates` (Этап 5):

| Колонка `queue_items` | Смысл |
|---|---|
| `id` | `q-<миллисекунды>-<счётчик>` |
| `position` | Порядок пункта в очереди (перенумерация при удалении/очистке). |
| `package_id`, `app_id`, `title`, `kind`, `version` | Пакет и планируемая версия. |
| `action` | `install` или `update`. |
| `installed_id`, `installed_version` | Для обновления — обновляемая запись `installed_apps` и её версия. |
| `status` | `pending`, `downloading`, `installing`, `completed`, `unverified`, `failed`, `skipped`, `cancelled`. |
| `note` | Текущий этап выполнения для UI («Загрузка пакета…», «Распаковка Portable ZIP…» и т. п.). |
| `download_task_id`, `install_id` | Связанные задачи загрузки и планы/операции установки. |
| `result`, `error` | Итог/причина ошибки пункта. |
| `created_at`, `started_at`, `finished_at` | Время UTC. |

Индексы: `queue_items(position)`, `queue_items(status)`, `queue_items(package_id)`. Дополнительно `ALTER TABLE installs ADD COLUMN update_installed_id TEXT`, `ADD COLUMN backup_dir TEXT`. При старте `recover_interrupted_queue` переводит `downloading`/`installing` в `failed` («прервано»), `pending` остаются для повторного подтверждения.

### 3.4. Индекс пакетов (`catalog/packages.json`)

```json
{
  "schema_version": "0.1.0-draft",
  "generated_at": "2026-12-27T00:00:00Z",
  "source_date": "2026-12-27",
  "notes": "…",
  "packages": [
    {
      "id": "sample-portable",
      "app_id": "sample",
      "title": "Sample Portable ZIP",
      "kind": "portable_zip",
      "architecture": "x64",
      "version": "1.2.3",
      "source": {
        "type": "direct",
        "url": "https://downloads.example.org/sample/app-1.2.3.zip",
        "hosts": ["downloads.example.org", "cdn.example.org"]
      },
      "size_bytes": 12345678,
      "sha256": "<64 hex>",
      "executable": "Sample.exe",
      "release_notes": "Что нового в 1.2.3…",
      "license": "MIT",
      "config_paths": ["data", "config.ini"],
      "notes": "…"
    },
    {
      "id": "sample-setup",
      "app_id": "sample",
      "title": "Sample Setup",
      "kind": "exe",
      "architecture": "x64",
      "version": "1.2.3",
      "source": {
        "type": "github_release",
        "repo": "owner/sample",
        "tag": "v1.2.3",
        "asset_name": "Sample-Setup-x64.exe"
      }
    }
  ]
}
```

- `kind`: `portable_zip` | `portable_exe` | `exe` | `msi` | `msix` | `other`; поддерживаются `portable_zip`, `portable_exe`, `exe`, `msi` (для остальных план не создаётся с пояснением). `portable_exe` требует, чтобы официальный файл источника был одним `.exe`-файлом без каталогов (имя сохраняется в папке установки), и не допускает поля `executable`/`config_paths`. `architecture`: `x64` | `arm64` | `x86`.
- `direct`: `url` обязан быть HTTPS с доменом из `hosts`; `hosts` — полные доменные имена без IP/localhost; редиректы разрешены только на эти домены.
- `github_release`: `repo` в формате `owner/name`, `tag` (необязателен), `asset_name` — точное имя файла (без `/`, `\`, `..`); разрешённые домены встроенные: `github.com`, `api.github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`.
- `sha256` (необязателен) — 64 hex; для GitHub при отсутствии берётся `digest` релиза (`sha256:…`), если он опубликован.
- `executable` (необязателен, только `portable_zip`): относительный путь к файлу запуска внутри архива; запрещены абсолютные пути, буква диска, `..`, пустые сегменты.
- `release_notes` (необязателен, ≤ 4000 символов) — заметки к версии для экрана обновления; `license` (необязателен, непустая строка ≤ 200 символов) — лицензия пакета/версии для предупреждения при отличии от каталога; `config_paths` (необязателен, только `portable_zip`, ≤ 32 относительных путей внутри папки установки без `..`, абсолютных путей, диска, ADS и пустых сегментов) — пути пользовательской конфигурации, предлагаемые для резервной копии при обновлении только с явного согласия.
- Валидация: уникальные `id` (slug), схема `0.1.0-draft`, `size_bytes > 0`, `title`/`version` непустые, `notes` ≤ 2000 символов.
- Поставляемый `catalog/packages.json` содержит 117 записей: две проверенные вручную (`zoxide-win-x64-0-11-0` — GitHub Release `ajeetdsouza/zoxide v0.11.0`, SHA-256 сверен со скачанным файлом; `filesmate-polish454-portable-x64` — GitHub Release `DieDust/FilesMate` с тегом `v0.1.0-test-beta.20261227.polish454`), 115 пакетов из официальных GitHub Releases каталога (SHA-256 из `digest` GitHub; для Portable ZIP путь запуска взят из центрального каталога официального архива, для одиночных EXE файл скачан и сверен с `digest`, PE-заголовок подтверждает x64) и `keel` не включён (репозиторий из карточки каталога отвечает 404).
- Поиск файла: `APP_HUB_PACKAGES_PATH` → рядом с `apps.json` (включая `APP_HUB_CATALOG_PATH`) → `../catalog/packages.json` (debug) → ресурсы сборки. Ошибка загрузки/валидации не роняет приложение: индекс пуст, `info.error` показывается в UI.

### 3.5. Безопасная загрузка: правила и состояния

**Политика URL (`downloads/policy.rs`).** Разрешён только `https`, порт 443, без `username/password`; хост — полное доменное имя (не IP, не `localhost`, не `*.local`); хост должен входить в список разрешённых для пакета. Перенаправления (301/302/303/307/308) следуют вручную (`reqwest` с `Policy::none()`): до 5 шагов, каждый URL заново проверяется. Относительные `Location` разрешаются относительно текущего URL.

**GitHub Releases (`downloads/github.rs`).** Запрос к `api.github.com` (`/releases/latest` или `/releases/tags/{tag}`), таймаут 30 с, тело ≤ 2 МиБ; черновики и предрелизы для `latest` отклоняются; файл ищется по точному `asset_name`; `browser_download_url` проверяется политикой; `digest` вида `sha256:<64hex>` используется как ожидаемая сумма, если в пакете `sha256` не задан.

**Порядок загрузки (`downloads/manager.rs`).** `start` проверяет лимиты (2 ГиБ, свободное место + 50 МиБ), пишет `queued` и запускает фоновую задачу; потоковая запись в `<downloads>/.tmp/<task>.part` с SHA-256, лимитом размера, таймаутом ожидания данных 30 с, прогрессом не чаще 150 мс и отменой (`watch`-канал, временный файл удаляется); `verifying` проверяет размер, SHA-256 (несовпадение → `quarantine/`, статус `checksum_mismatch`; отсутствие суммы → `unverified_checksum`), затем подпись `SystemVerifier` (WinVerifyTrust: `WTD_UI_NONE`, `WTD_REVOKE_NONE`, `WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL`, verify + close) в `spawn_blocking`: `trusted` (S_OK), `unsigned` (TRUST_E_NOSIGNATURE и родственные), `invalid` (остальные с расшифровкой). Журнал пишется до финального обновления задачи и события.

**Повтор и отмена.** `cancel` посылает сигнал; `retry` разрешён для `failed`, `cancelled`, `interrupted`, `checksum_mismatch`, увеличивает `attempts`. Событие `downloads://changed` несёт полную `DownloadTask`.

### 3.6. Установка, инвентаризация и удаление

**Состояния (`InstallStatus`).** `planned` → `extracting` (Portable) или `launching` (EXE/MSI) → `completed` | `completed_unverified` | `failed` | `cancelled`. `cancel` допустим только для `planned` (переводит в `cancelled`, журнал «План установки отменён»); запущенный установщик отменяется только в его собственном окне.

**План (`InstallService::prepare`).**
1. Пакет из индекса; тип только `portable_zip`/`exe`/`msi`.
2. Загрузка по `download_task_id` (или последняя завершённая для пакета) со статусом `verified`/`unverified_checksum`; файл должен существовать; SHA-256 файла на диске сравнивается с `actual_sha256` загрузки (расхождение → ошибка «Файл на диске изменился после загрузки»); `signature_status == invalid` → установка заблокирована.
3. `checksum_verified = status == verified && actual_sha256 задан`; `requires_risk_acceptance = !checksum_verified || signature != trusted`.
4. `requires_special_confirmation` — у записи приложения в `app_review_flags` есть `review_possible_admin_or_service` или `review_possible_shell_or_desktop_change` (прочие флаги, например `review_possible_external_paid`, отдельного подтверждения не требуют, но остаются в карточке).
5. Предупреждения: отсутствие опубликованной суммы, подпись `unsigned`/`unknown`, эвристики shell/admin, описание поведения выбранного типа (Portable — распаковка без установщика и без автозапуска; EXE — запуск как обычной программы; MSI — `msiexec.exe /i`), необходимость отдельного подтверждения. Для Portable сразу предлагается папка по умолчанию.
6. Запись `installs` со статусом `planned`, событие `installs://changed`.

**Подтверждение (`InstallService::confirm`).** Только для `planned`; проверяет `accept_risks`/`accept_special`; пакет ещё есть в индексе; файл на диске существует и его SHA-256 совпадает с записанным в плане (иначе ошибка без запуска). Для Portable проверяется и выбирается папка назначения:
- `validate_portable_target`: путь абсолютный, без `..`/`.`, нормализуется `std::path::absolute`; `ensure_safe_destination`: не корень диска, не внутри `SystemRoot`, `ProgramFiles`, `ProgramFiles(x86)`, `ProgramData`, `SystemRoot\System32`, а только глубже корня приложений App Hub (`apps_root`) или профиля пользователя (`USERPROFILE`); если папка уже существует — она должна быть каталогом и пустой. Для EXE/MSI `target_dir` запрещён.
- Статус переводится в `extracting`/`launching`, `started_at`, запись в журнал «Установка начата», фоновый запуск.

**Portable ZIP (`install_portable`).** `archive::extract_zip_safely` в `spawn_blocking`:
- `zip::ZipArchive`; число записей ≤ 5 000; каждая запись: запрет symlink (`is_symlink()` или unix-тип `0o120000`); `has_unsafe_raw_path` отклоняет пустые имена, ведущие `/` или `\`, букву диска (`C:`), компоненты `..` и любые двоеточия; затем `enclosed_name()` и сборка чистого относительного пути только из `Normal`; ключ пути (нижний регистр, `\`) в `HashSet` — дубликаты (включая различие только регистром) отклоняются; путь назначается внутри канонизированной папки; при существующем файле/папке — ошибка; лимиты: файл ≤ 2 ГиБ, суммарно ≤ 4 ГиБ (проверяются при копировании `take(budget + 1)`); ошибка на любой записи отклоняет весь архив. При ошибке распаковки папка установки удаляется (`remove_dir_all`), операция → `failed`.
- После успеха: если `executable` задан — проверяется `target/executable` внутри папки (иначе предупреждение); если не задан — примечание. Статус `completed`, если файл запуска найден; иначе `completed_unverified` («Завершено, но не подтверждено»). Запись `installed_apps` (`uninstall_kind = portable_dir`, `id = <install_id>:portable`) в той же финализации; `executable_path` — абсолютный путь внутри папки.
- `list_installed` для `portable_dir` проверяет существование папки и выставляет `status = missing`, если её нет.

**EXE/MSI (`install_external`).**
1. Снимок `SystemInventory::snapshot()` до запуска (ошибка чтения — операция `failed`).
2. `build_installer_launch`: EXE — `LaunchSpec { program: файл, args: "", working_dir: папка файла }`; MSI — `program: "msiexec.exe"`, `args: /i "<файл>"` (`resolve_program` в launcher разрешает голое имя в `%SystemRoot%\System32\msiexec.exe`).
3. `ShellLauncher::launch(spec, wait = true)`: отдельный поток `apphub-shell-execute` с `CoInitializeEx(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)`; `ShellExecuteExW` с `SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI` (оболочка не показывает собственных модальных ошибок; окна установщика и UAC не подавляются); `lpVerb = "open"`; при ошибке `ERROR_ELEVATION_REQUIRED` (740) — повтор с `"runas"` (UAC); `ERROR_CANCELLED` (1223) → «Запуск отменён пользователем (код 1223)». После успешного запуска `WaitForSingleObject(INFINITE)`, `GetExitCodeProcess`, `CloseHandle`. Ошибка запуска с текстом 1223/1602 классифицируется как отмена.
4. Коды: `0` — успех; `3010`/`1641` — успех + «Требуется перезагрузка Windows»; `1223`/`1602` — `cancelled`; остальные — `failed` с расшифровкой (`1603` критическая ошибка установки/MSI, `1618` другая установка, `1601` служба установщика Windows, `1605` продукт не установлен, `5` доступ запрещён, `2` файл не найден).
5. Снимок реестра после запуска; новые записи = `after.key` не из `before`. Если реестр после установки прочитать не удалось или новых записей нет → `completed_unverified` с пояснением, установленные записи не создаются. Если новые записи есть → `completed`, по каждой создаётся `installed_apps` (`uninstall_kind = external`, `title = DisplayName`, `version`, `install_dir = InstallLocation`, `registry_key`, `uninstall_string`, `publisher`, `size_bytes = EstimatedSize × 1024`, `id = <install_id>:registry:<index>`), `detected` сохраняется в задаче.
6. Финализация: журнал «Установлено: …» / «Установка завершена с замечаниями: …» / «Ошибка установки: …» / «Установка отменена: …», затем обновление `installs` и событие `installs://changed`. Записи `installed_apps` вставляются `INSERT` (повторная финализация не выполняется).

**Удаление (`uninstall_app`).** Требует `confirmed = true`. Portable: `install_dir` записан; если папка существует — `validate_existing_portable_dir` (повторный `ensure_safe_destination` внутри `apps_root`/профиля) и `remove_dir_all` (ошибка «занято» сохраняет запись); если папки уже нет — удаляется только запись; `DELETE FROM installed_apps`; журнал «Удалено: …». External: `split_command_line(uninstall_string)` → программа + параметры (поддерживаются кавычки и пробелы; `MsiExec.exe /I{…}` и т. п.); `ShellLauncher::launch(spec, wait = true)`; при коде `0`/`3010`/`1641` запись удаляется, журнал «Удалено: …»; иначе ошибка «Деинсталлятор завершился с кодом N — запись сохранена…»; при отсутствии `UninstallString` — понятная ошибка.

**Запуск (`launch_installed`).** Только если `executable_path` существует и (при наличии `install_dir`) лежит внутри записанной папки установки (сравнение нормализованных путей); `ShellLauncher::launch(spec, wait = false)`; журнал «Запущено: …».

**Инвентаризация (`RegistryInventory::scan_registry`).** Чтение `Uninstall` в HKLM и HKCU для 64- и 32-битного представления (`KEY_WOW64_64KEY` / `KEY_WOW64_32KEY`, `KEY_READ`); значения `DisplayName`, `DisplayVersion`, `Publisher`, `InstallLocation`, `UninstallString`, `QuietUninstallString`, `EstimatedSize` (DWORD), `InstallDate`, `SystemComponent` (DWORD), `ParentKeyName`; `hidden_entry` скрывает записи без `DisplayName`, с `SystemComponent = 1` или непустым `ParentKeyName`; ключ `HIVE\VIEW\путь\имя_раздела` уникален (дубликаты отбрасываются); сортировка по имени; только чтение, без записи в реестр.

### 3.7. Обновления и очередь пакетных операций

**Сравнение версий (`updates.rs`).** `VersionKey::parse`: необязательный префикс `v`/`V`; метаданные сборки после `+` проверяются на допустимые символы и не влияют на сравнение; pre-release после первого `-` — идентификаторы через `.`, непустые, `[A-Za-z0-9-]`; ядро — 1–4 числовых сегмента (каждый ≤ 18 цифр), дополняется нулями до 4. Сравнение: ядро; затем pre-release (отсутствие суффикса новее наличия; числовые идентификаторы сравниваются как числа и младше буквенных; при равном префиксе длиннее — новее). Любая неоднозначная строка (`latest`, `nightly`, `1.2.x`, пустая, `1.2.3-`, `1.2.3.4.5`) → `None`; `compare_versions` возвращает `None`, если хотя бы одна версия не распознана.

**Проверка обновлений (`check_updates`).** Для каждой записи `installed_apps`:
1. Portable-запись без существующей папки → `blocked` («папка установки не найдена»).
2. Кандидаты — пакеты с тем же `app_id` и `kind`; приоритет у пакета с `id == installed.package_id`; если совпадения нет и кандидат ровно один — он; если кандидатов несколько — `unknown`; если нет — `no_package`.
3. Запись каталога и совместимость (`repository::get_app`): нет записи → `blocked`; `status == incompatible` → `blocked`; эвристики `review_possible_admin_or_service`/`review_possible_shell_or_desktop_change` → `special_flags` и предупреждения.
4. `compare_versions(installed.version, package.version)`: `None` → `unknown`; `Equal` → `up_to_date`; `Greater` (установленная новее) → `installed_newer`; `Less` → `update_available` (`can_queue = true`). Для доступного обновления заполняются `release_notes`, `license`, `config_paths`, `size_bytes`, `source_page_url`; лицензия сравнивается с `app.license` (значения `unknown`/пустые игнорируются), при отличии — `license_warning`; для Portable без `executable` — предупреждение.
5. Сортировка: доступные → заблокированные → неопределённые → без пакета → установленная новее → актуальные; внутри по названию. `UpdatesReport` содержит `checked_at`, `total_installed`, `available`, `items`, `notes`. `log_update_check` пишет событие «Проверка обновлений» (`kind = update`). Сеть не используется.

**Очередь (`queue.rs`).**
- `QueueItemView` = строка `queue_items` + вычисляемые `package_title`, `size_bytes`, `planned_location`, `requires_risk_acceptance`, `requires_special_confirmation`, `special_flags`, `warnings`, `release_notes`, `license`, `license_warning`, `config_backup_paths`, `blocking_reason`.
- `QueueSummary`: счётчики по статусам, `running`, `can_confirm`, `total_download_bytes` (сумма `size_bytes` ожидающих пунктов — оценка сверху), `unknown_size_items`, `risk_item_ids`/`risk_titles`, `special_items`, `backup_items`, `blockers` (`«title»: причина`), `notes`.
- Вычисление требований для ожидающего пункта: приложение должно быть в каталоге и не `incompatible`; пакет поддерживаемого типа; для `install` — нет уже установленной записи с тем же `app_id` и `package_id`; для `update` — запись существует, совпадают `app_id`/`package_id`/`kind`, версия пакета строго новее установленной (по `compare_versions`), папка Portable существует. Риск: если найден проверенный файл (`DownloadTask` с тем же `package_id`, `version`, существующим файлом и, при опубликованном `sha256`, совпадающим `actual_sha256`), то `requires_risk_acceptance = !(status == verified && actual_sha256 задан) || signature != trusted`; если файла ещё нет — консервативно `true` (подпись станет известна только после загрузки). Особое подтверждение — по эвристикам каталога; резервная копия — для `update` с непустыми `config_paths`.
- `add(package_id, installed_id?)`: находит пакет; если `installed_id` задан или есть установленная запись с тем же `app_id`/`package_id`/`kind`, сравнивает версии: младше пакета → `action = update` (с проверкой папки Portable), иначе ошибка («уже установлено» / «не удалось сравнить»); иначе `action = install`. Отклоняет дубликат активного пункта того же пакета, удаляет прежние терминальные пункты этого пакета, добавляет в конец, пишет журнал `queue`.
- `remove` (нельзя для `downloading`/`installing`), `clear_finished` (удаляет `completed`/`unverified`/`failed`/`skipped`/`cancelled`), перенумерация позиций.
- `confirm(accept_risks, special_item_ids, backup_item_ids)`: отклоняет при `running`, отсутствии ожидающих, непустых `blockers`, неотмеченных рисках (если `risk_item_ids` не пуст), отсутствии отдельного подтверждения любого пункта из `special_items`, неизвестных id подтверждений/резервных копий. Устанавливает `running = true`, сбрасывает флаг отмены, пишет журнал и запускает `run_queue` через `tauri::async_runtime::spawn`.
- `run_queue`: последовательно по снимку id ожидающих пунктов; при установленном флаге отмены оставшиеся помечаются `cancelled`; перед каждым пунктом заново строится план (блокировка → `skipped`). `run_queue_item`: при необходимости запускает `DownloadService::start` и ждёт терминального статуса (при отмене вызывает `cancel`); затем `prepare` или `prepare_update` по проверенному файлу; `confirm` с `accept_risks = true` (проверка была на уровне очереди), `accept_special = special_ids.contains(item.id)`, `backup_config = backup_ids.contains(item.id)`, `target_dir = None`; ждёт терминального статуса операции: `Completed` → `completed`, `CompletedUnverified` → `unverified`, `Failed` → `failed`, `Cancelled` → `cancelled`. Итог пишется в `queue_items`, для обновлений — журнал `update` («Обновлено», «Обновление не подтверждено», «Ошибка обновления», «Отменено»), для пропусков/ошибок загрузки — `queue`; в конце `running = false` и журнал «Очередь завершена» со счётчиками.
- `cancel`: при выполнении ставит флаг отмены и вызывает `DownloadService::cancel` для активной загрузки; ожидающие пункты переводятся в `cancelled`; уже запущенный установщик не прерывается (завершается в своём окне); пишет журнал и событие.
- Событие `queue://changed` с полным `QueueState`; после каждого изменения пункта/плана/итога.

**Обновление установленных программ (`installs/manager.rs`).**
- `prepare_update(package_id, download_task_id, installed_id)` → `prepare_internal(..., Some(installed_id))`: проверяет установленную запись (`app_id`, `package_id`, `kind`), надёжное сравнение версий (`installed < package`, иначе ошибка), для Portable — существование и безопасность папки установки; цель обновления — существующая папка `install_dir`; в предупреждения добавляются строка «Обновление установленной программы …» и заметки к версии.
- `confirm`: для задачи обновления запрещён `target_dir`; Portable — существующая папка (`validate_existing_portable_dir`), EXE/MSI — `None`.
- `install_portable_update`: staging `<target>.update-<install_id>` (рядом с целевой папкой); распаковка `extract_zip_safely` в staging; при ошибке staging удаляется, старая версия не меняется. `executable` обязателен и должен существовать внутри staging (иначе обновление отменяется, старая версия сохраняется). При `backup_config` и непустых `config_paths` выполняется `backup_config_paths`: пути проверяются как относительные, без выхода из папки установки; копируются только обычные файлы и каталоги (symlink отклоняется), лимиты 5 000 файлов / 256 МиБ; пустой результат — копия не создаётся. Замена: `target → old`, `stage → target`; при сбое второго переименования — попытка отката `old → target`; после успеха `old` удаляется (при ошибке остаётся с примечанием в результате). Запись `installed_apps` с `id = update_installed_id` обновляется через `INSERT ... ON CONFLICT(id) DO UPDATE` (версия, `install_id`, `install_dir`, `executable_path`, размер, время, статус). Итог: «Portable ZIP обновлён до версии …», при необходимости — «Резервная копия конфигурации: … (файлов: N, байт: M)».
- `install_external`: для обновления ищет в снимке реестра после установки запись с прежним `registry_key` либо новую запись с тем же отображаемым именем; если записи нет → `completed_unverified` (старая запись сохраняется); если версия в реестре непустая и совпадает с прежней, а в пакете указана другая — `completed_unverified`; иначе `completed`, запись `installed_apps` с прежним `id` обновляется (название/версия/ключ/путь/издатель/размер).
- `finalize`: для обновлений журнальные заголовки «Обновлено: …», «Обновление завершено с замечаниями: …», «Ошибка обновления: …», «Обновление отменено: …»; `backup_dir` сохраняется в задаче. При отмене обновления до запуска/ошибке старая запись `installed_apps` не изменяется.

### 3.8. Ядро каталога (кратко; подробно — `docs/STAGE2_REPORT.md`)

- `sync_manifest`: чтение, валидация, SHA-256, импорт в SQLite одной транзакцией при первом запуске/изменении; `unchanged` — без перезаписи.
- `search`: нормализованный текст (AND по словам, `ё→е`, экранирование LIKE), фильтры (статус, тип, категория, ссылка, лицензия, зрелость, риск, бесплатность, флаг, совместимость), сортировки, пагинация (48, максимум 200), фасеты по всему каталогу.
- Совместимость: `compatible / likely_compatible / needs_verification / incompatible / unknown` по `windows.*` и `architectures`; на черновике — 0 положительных, 10 «требует проверки», 1 «не совместимо» (rexplorer, arm64-only), 502 «неизвестно» (Windows 10 19045 x64).
- Журнал (`journal`): импорт, тема, демо-очередь, загрузки, установка; настройки (`settings`) и тема — в SQLite с переносом старого `settings.json`.

### 3.9. Права и безопасность

- `capabilities/default.json`: окно `main`, только `core:default` (плагин `opener` удалён). Файловые операции, сеть, запуск процессов, открытие внешних https-ссылок и чтение реестра — только в Rust.
- CSP: `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self' ipc: http://ipc.localhost ws://localhost:1420 http://localhost:1420`.
- Сетевые запросы возможны только при явном запуске загрузки пакета из индекса и при проверке обновления App Hub по кнопке (`latest.json`/`.sig` с GitHub, те же HTTPS-ограничения и проверка редиректов, лимиты 64 КиБ/8 КиБ, подпись minisign до разбора JSON): `reqwest` с `https_only`, без автоматических редиректов; ошибки `reqwest` не содержат URL с возможными токенами.
- Временные файлы удаляются при отмене/ошибке; файл с несовпавшим SHA-256 изолируется в `quarantine/` и не используется для установки.
- Установка — только после явного подтверждения плана; `accept_risks` и `accept_special` проверяются на бэкенде, а не только в UI; подтверждённый план ещё раз сверяет SHA-256 файла.
- App Hub не подавляет окна установщика, не вводит ответы, не обходит UAC и не повышает собственные права; `runas` используется только как обычный системный запрос, если установщик сам требует повышения. `ShellExecuteExW` вызывается с `SEE_MASK_FLAG_NO_UI`, чтобы оболочка не показывала собственных модальных ошибок.
- Portable ZIP: любая подозрительная запись отклоняет архив целиком; папка установки при ошибке удаляется; путь установки и удаления проверяется на системные каталоги, корень диска, `..` и выход из разрешённой области (`apps_root` или профиль пользователя).
- Удаление и запуск — только по записям `installed_apps`, только после подтверждения; Portable-удаление не выходит за записанную папку; внешнее удаление запускает только `UninstallString` из реестра.
- Проверка обновлений установленных программ локальная (без сети), автообновлений нет; обновления только добавляются в очередь. Проверка обновления самого App Hub — только по кнопке, только уведомление (подписанный манифест, без загрузки/установки). Очередь проверяет подтверждения и блокеры на бэкенде; отдельные подтверждения для эвристик системного поведения и согласие на резервную копию конфигурации не объединяются с общим согласием.
- Резервная копия конфигурации копирует только объявленные в пакете `config_paths`, только обычные файлы/папки без symlink, с лимитами 5 000 файлов / 256 МиБ, и только при явной отметке; без отметки копия не создаётся.
- Обновление Portable не заменяет старую папку, пока новый архив не распакован в staging и не проверен обязательный `executable`; при сбое переименования выполняется откат. EXE/MSI-обновление без подтверждения по реестру возвращает `completed_unverified` и не меняет старую запись.
- Внешние ссылки карточки и страницы релиза открываются только по нажатию пользователя собственной командой `open_external_url` (HTTPS с полным доменом, без IP/localhost/логина/порта; `ShellExecuteW("open", …)`); плагин `opener` не используется.

## 4. Frontend (`src/`)

| Путь | Роль |
|---|---|
| `main.ts`, `App.svelte`, `app.css` | Точка входа, оболочка, дизайн-система A. |
| `lib/types.ts` | Типы каталога, пакетов (`PackageSpec` с `executable`, `release_notes`, `license`, `config_paths`), загрузок, установки, обновлений (`UpdateStatus`, `UpdateCandidate`, `UpdatesReport`) и очереди (`QueueAction`, `QueueStatus`, `QueueItem`, `QueueItemView`, `QueueSummary`, `QueueState`), `JournalKind` (включая `install`, `update`). |
| `lib/api.ts` | Мост: команды каталога/настроек/журнала/пакетов/загрузок/установки/обновлений/очереди; `onDownloadChanged` (`downloads://changed`), `onInstallChanged` (`installs://changed`), `onQueueChanged` (`queue://changed`) в Tauri или подписки в браузере. |
| `lib/browserBackend.ts` | Браузерное зеркало: каталог, индекс пакетов, имитация загрузок, установки, проверки обновлений и очереди (план, подтверждения, последовательная имитация загрузки/установки, отмена, очистка), журнал в памяти; тестовые пакеты только при `localStorage['apphub.previewDownload'] === '1'`. |
| `lib/catalog.ts` | Подписи, совместимость, локальный поиск/фасеты/обзор, форматирование. |
| `lib/downloads.ts` | Подписи статусов/тонов/подписей, `packageKindLabel`, `packageSourceLabel`, `packageSourceTitle`, `downloadPercent`, `formatHashShort`, `isActiveDownload`, `isRetryableDownload`. |
| `lib/installs.ts` | Подписи статусов/тонов установки, `installKindLabel`, `isSupportedInstallKind`, `isActiveInstall`, `isTerminalInstall`, `installedStatusLabel`, `installedLocationLabel`, `pluralRu`. |
| `lib/updates.ts` | Подписи/тона статусов обновлений, `parseVersion`, `compareVersions` (зеркало правил Rust). |
| `lib/queue.ts` | Подписи/тона действий и статусов очереди, `isActiveQueueStatus`, `isTerminalQueueStatus`. |
| `lib/appState.svelte.ts` | Состояние: `meta`, `overview`, `packages`, `packageInfo`, `downloads`, `installs`, `installedApps`, `systemPrograms`, `queueState`, `updatesReport`, `system`, `settings`, `history`; методы загрузок, установки, `checkUpdates`, `addToQueue/removeQueueItem/clearQueueFinished/confirmQueue/cancelQueue`, `upsertInstall` (по завершении обновляет установленные, журнал и сбрасывает отчёт обновлений), `packagesForApp`, `latestDownloadForPackage`, `latestInstallForPackage`. |
| `components/DownloadTaskRow.svelte` | Строка задачи загрузки: статус-тег, прогресс-бар, байты, попытка, SHA-256, подпись, ошибка, путь/карантин, кнопки «Отменить»/«Повторить». |
| `components/PackageCard.svelte` | Карточка пакета: тип, архитектура, версия, размер, SHA-256, `executable`, источник, примечание; кнопка «Скачать» и «В очередь» или задача; после готовности — «Распаковать (Portable ZIP)…»/«Установить…», план (`InstallPlanPanel`), строка операции, «Открыть „Установлено“», «Установить заново (новый план)…» и «В очередь». |
| `components/InstallPlanPanel.svelte` | План установки: тип/версия, поле папки для Portable, файл, SHA-256, подпись, контрольная сумма, предупреждения, чекбоксы принятия рисков и отдельного подтверждения (кнопка подтверждения недоступна без них), кнопки «Подтвердить и распаковать»/«Подтвердить и запустить установщик», «Отменить план», пояснение о запуске установщика. |
| `components/InstallTaskRow.svelte` | Строка операции установки: тег статуса, активность («Распаковка…»/«Установщик запущен…»), итог/предупреждение/ошибка, обнаруженные в реестре программы, файл запуска, метаданные (создано, SHA-256, код установщика, завершено). |
| `pages/InstalledPage.svelte` | «Установлено»: установленные через App Hub (Portable/внешние, расположение, издатель, размер, «Запустить» для Portable, «Удалить» с подтверждением и разными текстами для папки и штатного деинсталлятора), последние операции установки, «Обнаружено в Windows» (кнопка «Обновить список», таблица записей реестра, пояснения). |
| `pages/CardPage.svelte` | Вкладка «Требования и совместимость»: блоки «Пакеты и загрузка» (пакеты, план, операции), «Зависимости и заметки». |
| `components/QueueItemRow.svelte` | Строка очереди: действие, тип, версии, статус, заметка/итог/ошибка, прогресс связанной загрузки, заметки к версии, предупреждения, место/объём/конфигурация, «Убрать». |
| `pages/UpdatesPage.svelte` | «Обновления»: сводка, доступные обновления (версии, заметки, лицензия, предупреждения, пути конфигурации, «В очередь»), остальные статусы, пояснение локальной проверки. |
| `pages/QueuePage.svelte` | «Очередь и загрузки»: реальная очередь (список, удаление, очистка завершённых, отмена с подтверждением), план очереди (состав/объём/типы/места/права/UAC/зависимости/перезагрузки), блокеры, чекбоксы подтверждений, запуск, итоги; раздел «Загрузки». |
| `pages/HistoryPage.svelte` | Журнал: типы «Загрузка», «Установка», «Обновление», «Очередь»; заметка о SQLite. |
| `pages/SettingsPage.svelte` | Счётчики загрузок, установленных, очереди и обновлений, сведения об индексе пакетов, ограничения Этапа 5. |
| `pages/OverviewPage.svelte` | Строки о пакетах/загрузках/установленных, очереди и обновлениях, плитка «установлено через App Hub». |
| Остальные | `CatalogPage`, `CategoriesPage`, `InstalledPage`, `CardPage`, `Sidebar`, `Topbar` — логика предыдущих этапов с обновлёнными подписями. |

Маршруты и фильтры каталога не менялись. Настройки темы — как на Этапе 2.

## 5. Хранение

- **База:** `%LOCALAPPDATA%\local.apphub.desktop\apphub.db` (`APP_HUB_DB_PATH` — переопределение), схема v4 (`schema_migrations`).
- **Загрузки:** `%LOCALAPPDATA%\local.apphub.desktop\downloads\` (`APP_HUB_DOWNLOAD_DIR`): итоговые файлы `<package_id>-<task_id>.<ext>`, временные `.tmp/<task_id>.part`, карантин `quarantine/`.
- **Portable-приложения:** `%LOCALAPPDATA%\local.apphub.desktop\apps\<app_id>\<package_id>\` (`APP_HUB_APPS_DIR` — переопределение корня; при первом запуске подставляется `app_local_data_dir()/apps`); своя папка — только внутри корня приложений или профиля пользователя. Резервные копии конфигурации при обновлении — `apps\<app_id>\backups\<package_id>\<install_id>\` (только по явной отметке и объявленные `config_paths`); временные staging-папки `<target>.update-<install_id>` и `<target>.old-<install_id>` удаляются после операции.
- **Манифесты:** `catalog/apps.json` (`APP_HUB_CATALOG_PATH`) и `catalog/packages.json` (`APP_HUB_PACKAGES_PATH`); в ресурсах сборки — `catalog/apps.json`, `catalog/packages.json`.
- **Журнал:** SQLite `journal` (включая `download`, `install`, `update`, `queue`); очередь (`queue_items`) хранится в SQLite, демо-очереди в памяти больше нет.
- **Устаревший `settings.json`** читается один раз для переноса темы.

## 6. Сборка, запуск и проверки

- Frontend: `npm install`, `npm run dev` (1420), `npm run preview` (4173), `npm run check`, `npm test`, `npm run build`.
- Rust: `cargo test --lib` — 144 теста (см. `docs/STAGE10_REPORT.md` и `CHANGELOG.md`; включая `app_update`, `updates`, `queue`, `installs::*` с тестом `portable_exe_installs_launches_updates_and_uninstalls`, `packages`, `repository::visibility_filter_hides_apps_without_packages`, security-тесты policy/менеджера установки).
- Релиз: `scripts\dev\build-release.ps1` (NSIS + portable ZIP + checksums в `release/`); требуется сеть для первой загрузки Tauri официальных NSIS 3.13 и `nsis_tauri_utils`; сертификат подписи не требуется (артефакты будут неподписанными).
- Скрипты `scripts/dev/`: `env.ps1`, `prepare-toolchain.ps1`, `check.ps1`, `test-rust.ps1`, `preview.ps1`, `build-tauri.ps1`, `run-app.ps1`.
- Tauri debug-сборка в этом окружении — GNU-тулчейн в `C:\apphub-tools` + `subst Q:` (см. `docs/STAGE1_REPORT.md`); штатный путь — MSVC и `npm run tauri build`.

## 7. Известные ограничения и следующие шаги

- В индексе 117 записей: вручную проверены только `zoxide` (установка/запуск/удаление) и `FilesMate` (установлен и проверен пользователем); 115 новых пакетов (Portable ZIP, Portable EXE, EXE/MSI) — тестовый индекс из официальных GitHub Releases, их ручная установка/запуск/удаление не выполнялись (для одиночных EXE сверен SHA-256 и PE-заголовок; для Portable ZIP проверен список файлов архива). Реальные EXE/MSI-установщики не запускались. 286 записей `candidate_name` не включены в индекс; отчёт о поиске их официальных репозиториев — `docs/CANDIDATE_VERIFICATION.md`.
- Проверка обновлений установленных программ — только по локальному индексу пакетов; сетевой проверки последних релизов (GitHub Releases API/сайты), автоматического получения changelog и автообновления нет; release notes и лицензия берутся из описания пакета. Обновление самого App Hub — только уведомление по подписанному манифесту (без загрузки/установки); живая проверка через GitHub Releases выполнена (`v0.1.0` → `v0.1.1`, `v0.1.1` → актуально).
- Authenticode проверяется WinVerifyTrust без проверки отзыва по сети и без извлечения имени издателя; неподписанный файл не блокируется, но требует подтверждения рисков; `invalid` блокирует установку.
- Нет автоматических точек восстановления и отката изменений системы; штатный установщик EXE/MSI может изменить систему, его поведение и UAC контролируются самим установщиком; откат EXE/MSI-обновления не выполняется.
- Portable-удаление удаляет только записанную папку установки; данные пользователя вне неё не затрагиваются. Внешнее удаление зависит от `UninstallString` в реестре; при отсутствии или неуспехе записи сохраняются.
- Резервная копия конфигурации при обновлении доступна только для Portable и только по объявленным `config_paths` при явной отметке; для EXE/MSI не поддерживается.
- `Direct`-источники требуют ручного перечисления всех доменов CDN в `hosts`; автоматического обнаружения CDN нет.
- Очередь выполняет пункты последовательно (сторонние установщики — строго по одному); отмена ожидающих и активной загрузки не прерывает уже запущенный установщик; несколько отдельных загрузок вне очереди по-прежнему не ограничиваются по числу.

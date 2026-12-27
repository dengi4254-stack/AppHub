# Отчёт Этапа 4 — установка и инвентаризация

**Дата:** 2026-12-27  
**Статус:** установка после явного подтверждения (Portable ZIP, EXE, MSI), учёт установленного, запуск Portable, удаление и справочная инвентаризация реестра Windows реализованы и проверены. Проверка обновлений и реальная пакетная очередь — Этап 5.  
**Скриншоты:** `docs/screenshots/stage4/` (браузерный предпросмотр: `01`–`08`; Tauri E2E: `tauri-01`–`tauri-07`)  
**Связанные документы:** `docs/ARCHITECTURE.md`, `README.md`, `CHANGELOG.md` (запись `0.6.0-draft`), `docs/STAGE3_REPORT.md`.

## 1. Итог кратко

| Направление | Результат |
|---|---|
| План установки | Только по завершённой загрузке `verified` / `unverified_checksum`; файл перепроверяется по SHA-256; `invalid`-подпись блокирует установку; собираются предупреждения и требования подтверждений; до подтверждения ничего не запускается и не изменяется |
| Подтверждение | На бэкенде проверяются `accept_risks` (сумма не подтверждена или подпись не `trusted`) и `accept_special` (эвристики `review_possible_admin_or_service`, `review_possible_shell_or_desktop_change`); подтверждённый план ещё раз сверяет SHA-256 файла; `cancel` — только для неподтверждённого плана |
| Portable ZIP | Безопасная распаковка в папку App Hub (`apps/<app_id>/<package_id>`, переопределение `APP_HUB_APPS_DIR`) или разрешённую папку в профиле; отклоняются `..`, абсолютные/дисковые пути, двоеточия (ADS), symlink, дубликаты (включая различие регистром), превышение лимитов 5 000 файлов / 4 ГиБ / 2 ГиБ на файл; при ошибке папка удаляется |
| Подтверждение результата Portable | Успех — только если распакованы файлы и найден указанный `executable` внутри папки; если `executable` не указан или не найден — `completed_unverified` («Завершено, но не подтверждено»), запуск из App Hub недоступен |
| EXE / MSI | `ShellExecuteExW` в отдельном потоке с COM STA: `open`, при `ERROR_ELEVATION_REQUIRED` — `runas` (обычный UAC); окна установщика и UAC не подавляются; ожидание завершения; коды `0`/`3010`/`1641` — успех (с пометкой перезагрузки), `1223`/`1602` — отмена, остальные — ошибка с расшифровкой; результат подтверждается только новыми записями реестра «до/после», иначе `completed_unverified` |
| Хранилище | Миграция SQLite v3 (`0003_installs`): `installs`, `installed_apps`; при старте активные операции (`extracting`/`launching`) помечаются `failed` как прерванные; журнал `kind = install` (6 типов); события `installs://changed` |
| Удаление и запуск | Portable: удаление только записанной папки с повторной проверкой пути (без подтверждения — отказ); EXE/MSI: запуск штатного `UninstallString` с параметрами и ожиданием, запись удаляется при `0`/`3010`/`1641`; запуск Portable — только исполняемый файл внутри папки установки |
| Инвентаризация | Чтение `Uninstall` в HKLM/HKCU × 64/32-бит; фильтр `SystemComponent=1`, `ParentKeyName`, пустых имён; только чтение; в Tauri на этой машине найдено 32 программы |
| Интерфейс | Кнопка установки в карточке пакета, план с предупреждениями/чекбоксами/папкой Portable, строка операции, повторный план; страница «Установлено» (реестр App Hub, операции, «Обнаружено в Windows», подтверждение удаления); журнал «Установка»; счётчики в «Настройках» и «Обзоре» |
| Тесты | Rust: **117** тестов — 117 пройдено, 0 failed (`installs` 25: archive 5, inventory 2, launcher 4, manager 14); Vitest: 5 файлов, **42** теста |
| Tauri | debug-сборка `app-hub.exe` (272 687 484 байт) собрана; реальный E2E через WebView2 CDP: миграции v1/v2/v3, установка тестового Portable ZIP из локального индекса, запись в SQLite, «Установлено», запуск, удаление, повторная установка и запуск — без ошибок консоли |
| Браузерный предпросмотр | Проверены план установки, чекбоксы подтверждений, имитация Portable и EXE, «Установлено», запуск, подтверждение удаления, журнал, кнопка «Установить заново» |

## 2. Сделано

### 2.1. Rust-модули (`src-tauri/src/installs/`)

- **`mod.rs`** — экспорт подмодулей и типов (`InstallService`, `InstallTask`, `InstallStatus`, `InstalledApp`, `ConfirmOptions`, `SystemProgram`, `ExtractLimits`, `ShellLauncher`, `RegistryInventory`, `TauriInstallNotifier`, `EVENT_NAME`).
- **`archive.rs`** — `extract_zip_safely` / `ExtractLimits` / `ExtractSummary`:
  - `zip 9` (`default-features = false`, `deflate-flate2`) + `flate2 1` с `rust_backend` (системный zlib не требуется);
  - проверка `archive.has_duplicate_names()` (в `zip 9` читатель хранит записи в `IndexMap` по имени и при обычном обходе молча схлопывает дубликаты);
  - `has_unsafe_raw_path`: пустые имена, ведущие `/` или `\`, буква диска (`C:`), компоненты `..`, любые двоеточия (ADS) и обратные слэши-разделители — до `enclosed_name()`, потому что `enclosed_name()` по документации `zip` отбрасывает ведущий `/` и префикс диска;
  - symlink-записи (`is_symlink()` или unix-тип `0o120000`) отклоняются;
  - `HashSet` ключей путей в нижнем регистре с `\` — повторяющиеся пути (включая различие только регистром) отклоняются;
  - лимиты: записей ≤ 5 000, один файл ≤ 2 ГиБ, суммарно ≤ 4 ГиБ (копирование через `take(budget + 1)`);
  - любая ошибка отклоняет архив целиком; вызывающий код удаляет частично распакованную папку.
- **`launcher.rs`** — `LaunchSpec`, `LaunchOutcome`, `ProcessLauncher`, `ShellLauncher`, `split_command_line`, `resolve_program`, `is_user_cancelled`:
  - запуск в отдельном потоке `apphub-shell-execute` с `CoInitializeEx(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)` и `CoUninitialize` (не зависит от COM-апартамента вызывающего потока);
  - `ShellExecuteExW` c `SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI`: оболочка не показывает собственных модальных окон ошибок (окна установщика и UAC не подавляются); `open`, при `ERROR_ELEVATION_REQUIRED` — повтор с `runas`; `ERROR_CANCELLED` → «Запуск отменён пользователем (код 1223)»; ожидание `WaitForSingleObject(INFINITE)`, `GetExitCodeProcess`, `CloseHandle`;
  - `resolve_program` разрешает голое имя `msiexec.exe` в `%SystemRoot%\System32\msiexec.exe`;
  - `split_command_line` разбирает кавычки/пробелы/`.exe` для `UninstallString`;
  - `is_user_cancelled` распознаёт тексты с кодами 1223/1602.
- **`inventory.rs`** — `SystemProgram`, `SystemInventory`, `RegistryInventory`, `hidden_entry`, `scan_registry`:
  - чтение `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall` и `HKCU\...\Uninstall` в представлениях 64 и 32 бита (`RegOpenKeyExW`, `RegEnumKeyExW`, `RegQueryValueExW`);
  - значения `DisplayName`, `DisplayVersion`, `Publisher`, `InstallLocation`, `UninstallString`, `QuietUninstallString`, `EstimatedSize` (DWORD), `InstallDate`, `SystemComponent` (DWORD), `ParentKeyName`;
  - `hidden_entry`: нет/пустое `DisplayName`, `SystemComponent == 1`, непустой `ParentKeyName`;
  - ключ `HIVE\VIEW\путь\раздел`, уникальность ключей, сортировка по имени (в тесте на реальном реестре — 32 записи).
- **`manager.rs`** — `InstallService`:
  - `prepare(package_id, download_task_id?)`: пакет из индекса (только `portable_zip`/`exe`/`msi`), завершённая загрузка (`verified`/`unverified_checksum`; при `None` — последняя подходящая для пакета), SHA-256 файла против `actual_sha256` загрузки, блокировка при `signature_status == invalid`, флаги `requires_risk_acceptance` / `requires_special_confirmation` по `app_review_flags`, предупреждения, запись `planned`, событие;
  - `confirm(install_id, ConfirmOptions)`: только `planned`; проверка подтверждений, наличия пакета, файла и SHA-256; для Portable — `validate_portable_target` (абсолютный путь, без `..`/`.`, `ensure_safe_destination`, существующая папка только пустая и каталог), для EXE/MSI `target_dir` запрещён; перевод в `extracting`/`launching`, `started_at`, журнал, фоновая задача;
  - `ensure_safe_destination`: канонические ключи путей (`canonical_path_key`: `fs::canonicalize` самой глубокой существующей части + дописывание несуществующего хвоста) — не зависят от 8.3-имён (`FE80~1`), регистра, `/` vs `\`, junction/symlink; запрещены корень диска, `SystemRoot`, `ProgramFiles`, `ProgramFiles(x86)`, `ProgramData`, `SystemRoot\System32`; разрешено только глубже `apps_root` или профиля пользователя;
  - `install_portable`: `extract_zip_safely` в `spawn_blocking`, при ошибке `remove_dir_all(target)`, проверка файла запуска `executable` внутри папки (`launch_available`), статус `completed` только при найденном файле запуска, иначе `completed_unverified` + пояснение; запись `installed_apps` (`portable_dir`); итог с числом файлов/каталогов/байт;
  - `install_external`: снимок реестра до, `build_installer_launch` (EXE — файл без параметров, `working_dir` — папка файла; MSI — `msiexec.exe /i "<файл>"`), запуск с ожиданием, коды `0`/`3010`/`1641` (перезагрузка) / `1223`/`1602` (отмена) / ошибки с расшифровкой (`1603`, `1618`, `1601`, `1605`, `5`, `2`), снимок после, новые записи по ключу; нет новых записей или снимок не удался → `completed_unverified`; есть новые записи → `completed`, `installed_apps` (`external`), `detected`;
  - `finalize`: журнал до обновления задачи и события; финализация идемпотентна по повторному запуску (одна операция — одна финализация);
  - `cancel`: только `planned` → `cancelled`;
  - `uninstall_app(installed_id, confirmed)`: Portable — `validate_existing_portable_dir` + `remove_dir_all` (или только запись, если папки уже нет); external — `split_command_line(uninstall_string)` + запуск с ожиданием, успех `0`/`3010`/`1641` удаляет запись, иначе ошибка с сохранением записи;
  - `launch_installed(installed_id)`: Portable-исполняемый файл внутри записанной папки, запуск без ожидания;
  - `scan_system_programs`, `list_installed` (вычисляет `missing` для отсутствующей папки Portable), `list`, `get`;
  - SQLite-функции `installs`/`installed_apps`, `recover_interrupted_installs`, `installed_summary`;
  - `ConfirmOptions`, `InstallNotifier`/`TauriInstallNotifier` (`installs://changed`).

### 2.2. Хранилище, журнал, команды, конфигурация

- `storage/mod.rs`: миграция `0003_installs` (`installs`, `installed_apps`, индексы), `SCHEMA_VERSION = 3`; тесты обновлены на 3 миграции (свежая база v3, идемпотентность, обновление v1 → v3 с сохранением данных, отказ базе от более новой версии).
- `journal.rs`: `JOURNAL_KINDS` дополнен `install`.
- `lib.rs`: `AppState.installs: Arc<InstallService>`; `setup` создаёт `ShellLauncher`, `RegistryInventory`, `TauriInstallNotifier`, корень `apps/` (`apps_root_for_app`: `APP_HUB_APPS_DIR` или `app_local_data_dir()/apps`), вызывает `recover_interrupted_installs`; зарегистрированы 8 новых команд (всего 25).
- `commands.rs`: `prepare_install`, `confirm_install`, `cancel_install`, `list_installs`, `list_installed_apps`, `scan_system_programs`, `launch_installed`, `uninstall_app` (`async` + `spawn_blocking`).
- `packages.rs`: поле `executable: Option<String>` (только `portable_zip`; относительный путь, без абсолютных путей/диска/`..`/пустых сегментов/управляющих символов), валидация и тест.
- `downloads/integrity.rs`: `sha256_file` для перепроверки скачанного файла.
- `downloads/manager.rs`: `get_task`/`list_tasks` доступны внутри крейта для плана установки.
- `Cargo.toml`: добавлены `zip 9` (`deflate-flate2`), `flate2 1` (`rust_backend`), функции `windows-sys` `Win32_UI_Shell`, `Win32_UI_WindowsAndMessaging`, `Win32_System_Registry`, `Win32_System_Threading`, `Win32_System_Com`; обновлено описание пакета.
- `tauri.conf.json`: обновлено `longDescription`; `package.json` — описание.

### 2.3. Frontend (`src/`)

- `types.ts`: `InstallStatus`, `InstallTask`, `InstalledApp`, `SystemProgram`, `PackageSpec.executable`, `JournalKind` + `install`.
- `installs.ts` (новый): подписи статусов/тонов, типов установки, `isSupportedInstallKind`, `isActiveInstall`, `isTerminalInstall`, `installedStatusLabel`, `installedLocationLabel`, `pluralRu`.
- `api.ts`: `prepareInstall`, `confirmInstall`, `cancelInstall`, `listInstalls`, `listInstalledApps`, `scanSystemPrograms`, `launchInstalled`, `uninstallApp`, `onInstallChanged`; в Tauri — `invoke` и `listen('installs://changed')`.
- `appState.svelte.ts`: `installs`, `installedApps`, `systemPrograms`, `systemScanError`, `installsError`; загрузка при `reload`, подписка на `installs://changed`, `latestInstallForPackage`, `prepareInstall/confirmInstall/cancelInstall/uninstallApp/launchInstalled/scanSystemPrograms`, обновление установленных и журнала по завершении операции.
- `components/InstallPlanPanel.svelte` (новый): тип/версия, поле папки Portable, файл, SHA-256, подпись, контрольная сумма, предупреждения, чекбоксы принятия рисков и отдельного подтверждения (кнопка блокируется без них), кнопка подтверждения («Подтвердить и распаковать» / «Подтвердить и запустить установщик»), «Отменить план», локальная ошибка.
- `components/InstallTaskRow.svelte` (новый): статус-тег, активность с пояснением об окнах установщика/UAC, итог/замечание/ошибка, обнаруженные в реестре программы, файл запуска, метаданные.
- `components/PackageCard.svelte`: показывает `executable`, после готовности загрузки — кнопка «Распаковать (Portable ZIP)…»/«Установить…», план или строка операции, после завершённой операции — «Открыть „Установлено“» и «Установить заново (новый план)…», честное сообщение для неподдерживаемых типов.
- `pages/InstalledPage.svelte`: полноценная страница — установленные через App Hub (Portable/внешние, расположение, издатель, размер, состояние `missing`, «Запустить», «Удалить» с разными подтверждениями), последние операции установки, «Обнаружено в Windows» (сканирование, таблица, счётчик, пояснения, браузерная заглушка).
- `pages/CardPage.svelte`, `QueuePage.svelte`, `HistoryPage.svelte` (тип «Установка», фиолетовый тон), `SettingsPage.svelte` (счётчики установки, ограничения Этапа 4), `OverviewPage.svelte` (плитка «установлено через App Hub»), `Sidebar.svelte`, `Topbar.svelte` — обновлённые тексты и статусы этапа.
- `browserBackend.ts`: имитация установки (план, подтверждения, `extracting`/`launching`, Portable → запись с файлом запуска, EXE/MSI → фиктивная запись реестра, удаление, запуск, журнал), тестовые пакеты получили `executable: 'RustWTM.exe'`.
- `installs.test.ts` (новый): 6 тестов (подписи/тона, активные/терминальные статусы, поддерживаемые типы, склонения, расположение Portable/внешних).

### 2.4. Тесты

- Rust — **117** тестов (все пройдены):
  - `installs::archive` 5: обычный вложенный архив; path traversal/абсолютные/дисковые/обратные слэши; symlink; лимиты количества и размеров; дубликаты (включая различие регистром) и не-ZIP;
  - `installs::inventory` 2: фильтр `hidden_entry`; реальный скан реестра без паник и с уникальными ключами (32 записи);
  - `installs::launcher` 4: разбор командных строк; разрешение `msiexec.exe`; тексты отмены; реальный запуск `cmd.exe` (`/c exit 0` → 0, `/c exit 7` → 7, без ожидания → `None`, несуществующий файл → ошибка без зависания);
  - `installs::manager` 14: подготовка плана и предупреждения; спец-подтверждение по флагам; полный цикл Portable (распаковка, запись, запуск, удаление, повторная установка, `missing`); валидация папок установки (относительный путь, `..`, системный каталог, вне профиля, непустая папка, файл, пустая существующая папка); ошибка архива с удалением папки; отсутствие/неверный `executable` → `completed_unverified`; EXE-установщик с новой записью реестра и штатным удалением; MSI через `msiexec` и код 3010; `completed_unverified`/1603/1223/ошибка запуска/UAC-отмена/успех после ошибок; сохранение записи при неуспешном деинсталляторе; защита подтверждения, отмена плана, изменившийся файл; подтверждение рисков; восстановление прерванных операций; инвентаризация через fake-инвентарь;
  - остальные: `catalog` 29, `downloads` 33, `packages` 9, `storage` 5, `journal` 4, `settings` 6, `system` 4, `clock` 2 (всего 117).
- Vitest — 5 файлов, 42 теста (`installs.test.ts` +5, `pluralRu` +1 к прежним 36).

### 2.5. Документация

- Обновлены `README.md`, `docs/ARCHITECTURE.md`; добавлен этот отчёт; запись `0.6.0-draft` в `CHANGELOG.md`; скриншоты в `docs/screenshots/stage4/`.

## 3. Проверено

### 3.1. Frontend

| Проверка | Результат |
|---|---|
| `npm.cmd run check` (`svelte-check`) | 0 ошибок, 0 предупреждений |
| `npm.cmd test` (Vitest) | 5 файлов, 42 теста пройдено |
| `npm.cmd run build` | успешно: 160 модулей; `dist/catalog/apps.json` 3 012 kB, `dist/catalog/packages.json` 0,60 kB; CSS 52,21 kB; JS 248,71 kB (gzip 72,83 kB) |

### 3.2. Rust: `scripts\dev\test-rust.ps1` → `cargo test --lib` — 117 тестов, 117 пройдено, 0 failed

- Полный прогон занял ~11 с; сборка тестового бинарника — ~27 с (после добавления `Win32_System_Com` пересобрались зависимые крейты).
- Предупреждений компилятора нет, кроме известного предупреждения GNU-линкера `.rsrc merge failure: multiple non-default manifests`.
- Покрытие по модулям: `installs::archive` 5, `installs::inventory` 2, `installs::launcher` 4, `installs::manager` 14; `packages` 9; `storage` 5; `downloads::manager` 22; всего 117.

### 3.3. Браузерный предпросмотр (Chromium, 767×849, `vite preview`, флаг `apphub.previewDownload=1`)

- Карточка `rustwtm`, вкладка «Требования и совместимость»: 4 тестовых пакета; после загрузки Portable ZIP появляется кнопка «Распаковать (Portable ZIP)…».
- План установки: предупреждения (не подписан, эвристика администратора, описание Portable, запись отмечена каталогом), поле папки установки, два чекбокса; кнопка «Подтвердить и распаковать» заблокирована до отметки обоих.
- После подтверждения — строка операции с переходом в «Установлено» и «Файл запуска»; через ~1 с статус «Установлено»; после завершения доступны «Открыть „Установлено“» и «Установить заново (новый план)…».
- EXE-пакет: первая попытка загрузки → ошибка сети на 45%, «Повторить» → успех, кнопка «Установить…»; план с текстом про запуск EXE и UAC, кнопка «Подтвердить и запустить установщик»; промежуточное состояние «Установщик запущен…» с пояснением, что App Hub не подавляет окна и UAC; завершение — «Установлено», запись «RustWTM (имитация установки)» в обнаруженных.
- «Установлено»: Portable-запись (расположение, файл запуска, кнопки «Запустить»/«Удалить»), внешняя запись (тип «запись реестра Windows», издатель, размер, только «Удалить»), операции установки; запуск → уведомление «Команда запуска передана системе.»; удаление → подтверждение «Удалить папку установки?»/«Запустить штатный деинсталлятор?» → после подтверждения запись исчезает; пустое состояние объясняет, откуда берётся установка.
- «История»: записи «Установка» (начало, установлено) с фиолетовым тегом; ошибок консоли нет.
- Скриншоты: `docs/screenshots/stage4/01-install-plan.png` … `08-history-install.png`.

### 3.4. Tauri (debug `app-hub.exe`, 272 687 484 байт; `npm.cmd run tauri -- build --debug --no-bundle`, exit 0)

Сборка заняла 2 мин 12 с после изменения `tauri.conf.json`; фронтенд `npm run build` внутри — 2,59 с.

**Изолированный E2E** (переменные `APP_HUB_DB_PATH`, `APP_HUB_DOWNLOAD_DIR`, `APP_HUB_APPS_DIR`, `APP_HUB_PACKAGES_PATH`, `APP_HUB_CATALOG_PATH` указывают во временный каталог; `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333`; управление окном через WebView2 CDP):

1. Первый запуск создал БД (`apphub.db`, 1 466 368 байт) и применил миграции `v1 catalog_core`, `v2 downloads`, `v3 installs`; каталог импортирован — 513 записей.
2. В БД добавлена одна завершённая загрузка `verified` / `trusted` с локальным тестовым ZIP (286 байт, `Hello.cmd` + `data\readme.txt`, SHA-256 `db3b126d…`); локальный `packages.json` — один тестовый пакет `e2e-portable` для приложения `keel` с `executable: "Hello.cmd"`. Сеть не использовалась.
3. В реальном UI: карточка `keel` → «Требования и совместимость» → «Распаковать (Portable ZIP)…» → план (папка по умолчанию `<apps>\keel\e2e-portable`, 0 чекбоксов, т.к. сумма подтверждена и подпись `trusted`; кнопка активна) → «Подтвердить и распаковать».
4. Результат: `Portable ZIP распакован … файлов 2, каталогов 0, распаковано 64 байт`, `Файл запуска: …\apps\keel\e2e-portable\Hello.cmd`; в БД `installs.status = completed`, `installed_apps` содержит запись Keel (`portable_dir`), в журнале «Установка начата» и «Установлено».
5. Страница «Установлено»: «1 программа», строка Keel с расположением и кнопками «Запустить»/«Удалить», операция установки, «Обнаружено в Windows» — реальный список реестра (32 программы: HKLM/HKCU, 64/32-бит).
6. «Удалить» → подтверждение с точной папкой → «Подтвердить удаление» → папка удалена с диска, `installed_apps` пуст, в журнале «Удалено: Keel», пустое состояние «Через App Hub пока ничего не установлено».
7. Повторно: «Установить заново (новый план)…» → подтверждение → установка; «Установлено» → «Запустить» → уведомление «Команда запуска передана системе.», в журнале «Запущено: Keel» (реальный запуск `Hello.cmd` через `ShellExecuteExW`). Ошибок консоли и исключений WebView2 за весь сценарий нет.
8. Артефакты E2E (временный каталог, `%LOCALAPPDATA%\local.apphub.desktop` с кэшем WebView2, `subst Q:`) после проверки удалены.

Скриншоты Tauri: `docs/screenshots/stage4/tauri-01-package-ready.png` … `tauri-07-launched.png`.

## 4. Проблемы и решения по ходу этапа

- **`zip 9` и небезопасные имена.** `ZipWriter` больше не даёт записать дубликаты/`..` (ошибка «Duplicate filename»), а читатель `ZipArchive` хранит записи в `IndexMap` по имени и молча схлопывает дубликаты, а `enclosed_name()` отбрасывает ведущий `/` и префикс диска. Решение: тестовые «плохие» архивы собираются вручную (raw ZIP builder), в коде добавлены явная проверка `has_duplicate_names()` и `has_unsafe_raw_path()` до `enclosed_name()`, плюс `HashSet` путей в нижнем регистре.
- **Зависание `ShellExecuteExW` на несуществующем файле.** Без `SEE_MASK_FLAG_NO_UI` оболочка показывает модальное окно ошибки; тест реального запуска зависал. Решение: `SEE_MASK_FLAG_NO_UI`, запуск в отдельном потоке с COM STA (`CoInitializeEx` + `CoUninitialize`), добавлена функция `windows-sys` `Win32_System_Com`. Тест на реальном `cmd.exe` проходит быстро.
- **Сравнение путей с 8.3-именами.** В окружении `TEMP` = `C:\Users\FE80~1\AppData\Local\Temp`, а `USERPROFILE` — длинный путь с кириллицей; лексическое сравнение отклоняло корректную папку в профиле. Решение: `canonical_path_key()` канонизирует самую глубокую существующую часть пути и дописывает несуществующий хвост; сравнение стало устойчивым к 8.3-именам, регистру, `/`/`\` и junction/symlink.
- **Portable без `executable`.** Изначально статус оставался `completed`; исправлено — без найденного файла запуска операция получает `completed_unverified`, так как запуск из App Hub не подтверждён.
- **Выбор папки Portable.** Системный диалог выбора папки не добавлялся (лишние разрешения/плагин): в плане установки используется текстовое поле с папкой по умолчанию; путь проверяется на бэкенде. Это отражено в UI-подсказке и ограничениях.

## 5. Не проверялось

- **Реальные сторонние EXE/MSI-установщики** (включая окна, UAC, перезагрузку, штатные деинсталляторы) — не запускались: индекс пакетов пуст, реальные установщики в тестах не использовались. Сценарий EXE/MSI проверен юнит-тестами с фиктивным исполнителем/инвентарём и имитацией в браузерном предпросмотре; `ShellExecuteExW` отдельно проверен на реальном `cmd.exe` и запуске `Hello.cmd` из Tauri.
- **Реальный сетевой цикл «загрузка → установка»** в Tauri: E2E-загрузка была засеяна в SQLite локальным файлом; реальная загрузка по HTTPS в Tauri по-прежнему не выполнялась (нет пакетов в индексе).
- **WinVerifyTrust на подписанном доверенном файле и на файле с недействительной подписью** — как и на Этапе 3; в E2E использовалась засеянная строка `trusted`, а не реальная проверка подписи.
- **Восстановление после принудительного закрытия приложения во время реальной установки** — логика `recover_interrupted_installs` покрыта тестом с ручным обновлением статуса, но не аварийным завершением процесса посреди распаковки/установщика.
- **Удаление внешней программы через реальный `UninstallString`** и отмена UAC вживую — не проверялись (только fake-launcher).
- **MSVC-тулчейн, release-профиль, NSIS-установщик, portable-сборка, подпись App Hub**, `npm run tauri dev`, чистые Windows 10 22H2 / Windows 11 x64, масштабирование 125–200 %, скринридеры, другие браузеры.
- **Одновременные установки и гонки** (кроме защиты повторного подтверждения/отмены в тестах); автоматические точки восстановления и откат изменений системы (не реализованы).

## 6. Следующие шаги

1. **Этап 5 по ТЗ:** проверка обновлений (сравнение установленных версий с индексом/каталогом), реальная очередь установки/обновления с последовательным выполнением и лимитами, пакетные операции; при необходимости — запуск EXE/MSI-установленных приложений из App Hub.
2. **Наполнение индекса пакетов** только по официальным источникам с проверкой SHA-256/подписи и ручным подтверждением; затем — реальная проверка загрузки и установки на тестовом стенде (с согласия пользователя и без реальных установщиков в автоматических тестах).
3. **Улучшения Этапа 4:** системный выбор папки для Portable (через безопасный диалог), отображение размеров в МБ/ГБ для внешних записей, журнал операций установки с фильтром, возможная проверка отзыва подписи.
4. **Сборка и поставка:** MSVC-тулчейн, release-сборка, подписанный NSIS-установщик и portable-сборка; проверка на чистых Windows 10 22H2 и Windows 11 x64.

# Отчёт Этапа 3 — безопасная загрузка

**Дата:** 2026-12-27  
**Статус:** движок безопасной загрузки пакетов реализован и проверен: модель и валидация индекса пакетов, HTTPS-политика и белый список доменов, проверка редиректов, GitHub Releases API, потоковая загрузка с отменой и повтором, SHA-256, подпись Authenticode (WinVerifyTrust), история в SQLite (миграция v2), журнал и UI. Установка и запуск установщиков не реализованы (Этап 4).  
**Скриншоты проверки Tauri:** `docs/screenshots/stage3/`  
**Связанные документы:** `docs/ARCHITECTURE.md`, `README.md`, `CHANGELOG.md` (запись `0.5.0-draft`), `docs/STAGE2_REPORT.md`.

## 1. Итог кратко

| Направление | Результат |
|---|---|
| Индекс пакетов | `catalog/packages.json` (`schema 0.1.0-draft`): источники `direct` (HTTPS + `hosts`) и `github_release` (`repo`, `tag?`, `asset_name`); валидация URL, доменов, SHA-256, размеров, имён файлов. В поставке `packages: []` — проверенных пакетов в черновике каталога нет |
| Политика загрузки | Только HTTPS, порт 443, без логина/пароля, без IP и локальных имён; домен из белого списка пакета; каждое перенаправление (до 5) проверяется заново |
| GitHub Releases | `api.github.com/.../releases/latest` или `/tags/{tag}`; файл по точному имени; `digest` (`sha256:…`) используется как контрольная сумма; черновики и `latest`-предрелизы отклоняются |
| Загрузка | Потоково в `.tmp/<task>.part`; лимит 2 ГиБ, контроль `Content-Length` и заявленного размера, запас места 50 МиБ, таймаут ожидания 30 с; отмена удаляет временный файл; повтор для `failed/cancelled/interrupted/checksum_mismatch` |
| Целостность | SHA-256 потоково; совпадение → `verified`, отсутствие суммы → `unverified_checksum`, несовпадение → файл в `quarantine/`, статус `checksum_mismatch` |
| Подпись | WinVerifyTrust (`trusted` / `unsigned` / `invalid` / `unknown`), без проверки отзыва по сети и без извлечения издателя; подробность с HRESULT сохраняется в задаче |
| Хранилище | Миграция SQLite v2 (`downloads`): история, прогресс, итог, подпись, попытки; при старте незавершённые задачи → `interrupted`; журнал `kind = download` |
| Интерфейс | «Пакеты и загрузка» в карточке, «Очередь и загрузки» (список задач, прогресс, отмена, повтор), события `downloads://changed`, журнал, сведения в настройках и обзоре |
| Тесты | Rust: 91 тест — 91 пройдено, 0 failed; Vitest: 4 файла, 36 тестов |
| Tauri | debug-сборка `app-hub.exe` (260 278 439 байт) собрана и запущена: миграция v2 применена, интерфейс показывает пустой индекс пакетов и честные состояния; реальная загрузка в Tauri-окне не выполнялась (индекс пуст) |

## 2. Сделано

### 2.1. Индекс пакетов (`src-tauri/src/packages.rs`, `catalog/packages.json`)

- Модели: `PackageSpec { id, app_id, title, kind, architecture, version, source, size_bytes, sha256, notes }`, `PackageSource::{Direct { url, hosts }, GitHubRelease { repo, tag, asset_name }}`, `PackageKind::{PortableZip, Exe, Msi, Msix, Other}`, `PackageArchitecture::{X64, Arm64, X86}`.
- Валидация `validate_spec`: slug для `id`/`app_id`; непустые `title`/`version`; `notes` ≤ 2000; `sha256` — ровно 64 hex; `size_bytes > 0`; для `direct` — непустой `hosts` (полные доменные имена без IP/localhost), HTTPS-ссылка без логина/пароля/нестандартного порта, домен ссылки входит в `hosts`; для `github_release` — `repo` формата `owner/name`, безопасные `tag` и `asset_name` (без `/`, `\`, `..`, управляющих символов).
- `parse_manifest`: проверка `schema_version == "0.1.0-draft"`, уникальности `id`, всех описаний.
- `PackageIndex` в памяти приложения (`Arc<RwLock<…>>`): `packages()`, `find()`, `for_app()`, `info: PackageIndexInfo { schema_version, generated_at, source_date, notes, count, source_path, sha256, error }`.
- Поиск файла: `APP_HUB_PACKAGES_PATH` → рядом с каталогом (`APP_HUB_CATALOG_PATH`) → `../catalog/packages.json` (debug) → ресурсы сборки (`catalog/packages.json`, `_up_/catalog/packages.json`, `packages.json`). Ошибки чтения/валидации не роняют приложение: индекс пуст, причина в `info.error`.
- `catalog/packages.json` добавлен в ресурсы `tauri.conf.json` и в Vite-плагин (dev/preview/build).
- Поставляемый `catalog/packages.json`: `packages: []`, примечание объясняет, что поле `packages` черновика каталога не заполнено.

### 2.2. Политика URL (`src-tauri/src/downloads/policy.rs`)

- `validate_https_url`: только `https`, порт 443, без `username/password`, хост — полное доменное имя (не IP, не `localhost`/`*.local`, метки 1–63 символа, допустимые символы).
- `check_url_against_hosts` / `check_download_url`: точное совпадение хоста с белым списком пакета (без учёта регистра).
- `resolve_redirect`: относительный `Location` разрешается относительно текущего URL; пустой `Location` — ошибка.
- `MAX_REDIRECTS = 5`.

### 2.3. Транспорт и GitHub (`downloads/transport.rs`, `downloads/github.rs`)

- `Transport` (trait) + `ReqwestTransport`: `reqwest 0.13` с `native-tls` (системный TLS Windows), `redirect::Policy::none()` (редиректы обрабатывает движок), `https_only(true)`, connect-timeout 15 с, User-Agent `AppHub/0.1.0`; ошибки формируются без URL (чтобы не светить возможные токены).
- `resolve_github_asset(transport, allowed_hosts, repo, tag, asset_name)`: запрос к `api.github.com` (тег кодируется как сегмент пути), до 3 редиректов с проверкой политики, тело ≤ 2 МиБ, таймаут 30 с; проверка `draft`/`prerelease`; поиск файла по точному имени (в ошибке — список доступных имён); проверка `browser_download_url` политикой; разбор `digest: "sha256:<hex>"`.

### 2.4. Целостность и подпись (`downloads/integrity.rs`)

- `sha256_hex`, `is_sha256_hex`, `to_hex`.
- `SignatureStatus::{Trusted, Unsigned, Invalid, Unknown}` + русские подписи.
- `SystemVerifier::verify` → на Windows `verify_authenticode` через WinVerifyTrust (`WTD_UI_NONE`, `WTD_REVOKE_NONE`, `WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL`, `WTD_STATEACTION_VERIFY` + `CLOSE`), на других ОС — `Unknown`.
- `classify_verify_result`: `S_OK` → `Trusted`; `TRUST_E_NOSIGNATURE`, `TRUST_E_SUBJECT_FORM_UNKNOWN`, `TRUST_E_PROVIDER_UNKNOWN` → `Unsigned`; остальные HRESULT → `Invalid` с расшифровкой (изменённое содержимое, истёкший сертификат, недоверенный корень, отзыв, ограничения политики и т. п.) и кодом `0x…`.

### 2.5. Менеджер загрузок (`downloads/manager.rs`)

- `DownloadStatus`: `queued`, `downloading`, `verifying`, `verified`, `unverified_checksum`, `checksum_mismatch`, `failed`, `cancelled`, `interrupted`; `is_terminal()`.
- `DownloadTask` (поля: id, package_id, app_id, title, kind, version, source_url, resolved_url, file_path, expected/actual_sha256, size_bytes, downloaded_bytes, status, error, signature_status/detail, attempts, created/updated/completed_at).
- `DownloadService`: `start(package_id)`, `cancel(task_id)`, `retry(task_id)`, `list()`, `get(id)`; `Arc<Mutex<Database>>`, `Arc<RwLock<PackageIndex>>`, транспорт, папка загрузок, лимиты, нотификатор, верификатор подписи.
- `DownloadLimits`: `max_bytes` (2 ГиБ), `free_space_margin` (50 МиБ), `idle_timeout` (30 с), `progress_interval` (150 мс), `free_space_override` (для тестов).
- Порядок `start`: поиск пакета → проверка лимита и свободного места → запись `queued` (`attempts = 1`) → регистрация канала отмены → фоновая задача (`tauri::async_runtime::spawn`).
- Фоновая задача: `downloading` → журнал «Загрузка начата» → разрешение источника → повторная проверка размера/места → URL-политика → запрос и редиректы (каждый шаг проверяется) → проверка HTTP 200 и `Content-Length` → `.tmp/<task>.part` → потоковая запись + SHA-256 + прогресс + `tokio::select!` с отменой и таймаутом ожидания → проверка итогового размера → `verifying` → сравнение SHA-256 (несовпадение → `quarantine/<package>-<task>.<ext>`, `checksum_mismatch`) → переименование в итоговый файл → проверка подписи в `spawn_blocking` → `verified` / `unverified_checksum`.
- Финализация: журнал пишется **до** обновления задачи и события `downloads://changed`; Notifier отправляет полную `DownloadTask`.
- `cancel`: сигнал в `watch`-канал; временный файл удаляется; статус `cancelled`; журнал «Загрузка отменена».
- `retry`: только для `failed`, `cancelled`, `interrupted`, `checksum_mismatch`; сбрасывает прогресс/ошибку/подпись/пути, `attempts + 1`, повторно проверяет пакет и место, запускает новую попытку той же задачи (`id` сохраняется).
- `recover_interrupted(conn)` при старте: `queued/downloading/verifying` → `interrupted` с пояснением и записью журнала «Прерваны незавершённые загрузки».
- SQLite-функции: `insert_task`, `get_task`, `list_tasks` (от новых к старым), `update_task`.

### 2.6. Хранилище, журнал, команды

- `storage/mod.rs`: миграция `0002_downloads` (`downloads` + индексы), `SCHEMA_VERSION = 2`; тест обновления базы v1 → v2 с сохранением `settings` и `journal`.
- `journal.rs`: тип `download` добавлен в `JOURNAL_KINDS`.
- `AppState`: `db: Arc<Mutex<Database>>`, `system`, `packages: Arc<RwLock<PackageIndex>>`, `downloads: Arc<DownloadService>`; в `setup` — миграции, `recover_interrupted`, `load_index`, `ReqwestTransport`, `TauriNotifier`, `SystemVerifier`, `DownloadLimits::default()`.
- Новые команды: `list_packages(app_id?)`, `get_package_index_info`, `list_downloads`, `start_download(package_id)`, `cancel_download(task_id)`, `retry_download(task_id)`; `reload_catalog` дополнительно перечитывает индекс пакетов.
- `downloads/mod.rs` экспортирует `SignatureStatus`, `SignatureVerifier`, `SystemVerifier`, `DownloadLimits`, `DownloadNotifier`, `DownloadService`, `DownloadStatus`, `DownloadTask`, `EVENT_NAME`.

### 2.7. UI (`src/`)

- `types.ts`: `PackageSpec`, `PackageIndexInfo`, `DownloadTask`, `DownloadStatus`, `SignatureStatus`; `JournalKind` дополнен `download`.
- `downloads.ts`: подписи типов пакетов, статусов загрузок и их тонов, статусов подписи; `packageSourceLabel`, `packageSourceTitle`, `downloadPercent`, `formatHashShort`, `isActiveDownload`, `isRetryableDownload`.
- `api.ts`: `listPackages`, `getPackageIndexInfo`, `listDownloads`, `startDownload`, `cancelDownload`, `retryDownload`, `onDownloadChanged` (в Tauri — `listen('downloads://changed')`, в браузере — подписка на имитацию).
- `appState.svelte.ts`: `packages`, `packageInfo`, `downloads`, `downloadsError`; `packagesForApp`, `latestDownloadForPackage`, `startDownload/cancelDownload/retryDownload`; `upsertDownload` по завершении задачи обновляет журнал (`refreshHistory`); подписка на события в `init`.
- `components/PackageCard.svelte`: карточка пакета (тип, архитектура, версия, размер, наличие SHA-256, источник, примечание, кнопка «Скачать» или строка задачи); тестовые пакеты предпросмотра помечены пунктирной рамкой и тегом «тестовый пакет · только предпросмотр».
- `components/DownloadTaskRow.svelte`: статус-тег, прогресс-бар, байты/процент, попытка, ожидаемый и фактический SHA-256, подпись, ошибка, путь файла/карантина, кнопки «Отменить»/«Повторить», локальная ошибка действия.
- `pages/CardPage.svelte`: блок «Пакеты и загрузка» (список пакетов или честное сообщение об отсутствии записей в индексе), блок «Зависимости и заметки об установке» с обновлёнными подписями.
- `pages/QueuePage.svelte`: «Очередь и загрузки» — раздел «Загрузки» (список задач, предупреждение об имитации в браузере, пустое состояние с объяснением), ниже — демо-очередь установки.
- `pages/HistoryPage.svelte`: тип «Загрузка» (информационный тон), заголовок и описание обновлены.
- `pages/SettingsPage.svelte`: строки «Индекс пакетов» и «Загрузки», ошибка индекса, обновлённые ограничения Этапа 3.
- `pages/OverviewPage.svelte`: строка «Пакеты и загрузки» в «Что известно о данных», обновлённые подписи этапов.
- `Sidebar`, `Topbar`, `InstalledPage`: подписи «Этап 3 · безопасная загрузка», «установка — Этап 4».

### 2.8. Браузерный предпросмотр

- `browserBackend.ts`: загрузка `/catalog/packages.json`, `listPackages`, `getPackageIndexInfo`, имитация загрузок (`start`, `cancel`, `retry`, `list`, подписка), запись событий журнала; файлы не скачиваются.
- Тестовые пакеты для проверки UI включаются только флагом `localStorage['apphub.previewDownload'] = '1'`: 4 фиктивных пакета для `rustwtm` (успешная загрузка, долгая загрузка для отмены, ошибка сети с успешным повтором, несовпадение SHA-256) с явной пометкой «только предпросмотр» и примечанием, что файл не скачивается. В обычном режиме предпросмотра индекс пуст, как и в поставке.
- `vite.config.ts`: Vite-плагин отдаёт и копирует оба файла (`catalog/apps.json`, `catalog/packages.json`).

### 2.9. Тесты и документация

- Rust: 91 тест — `storage` 5, `clock` 2, `catalog` модель 8, `compat` 10, `repository` 11, `journal` 4, `settings` 6, `system` 4, `packages` 8, `downloads::policy` 6, `downloads::github` 1, `downloads::integrity` 4, `downloads::manager` 22.
- Vitest: 36 тестов в 4 файлах (добавлен `downloads.test.ts` — подписи, тона, проценты, хеши, описание источников).
- Документация: обновлены `README.md`, `docs/ARCHITECTURE.md`; добавлен этот отчёт; запись `0.5.0-draft` в `CHANGELOG.md`.

## 3. Проверено

### 3.1. Frontend

| Проверка | Результат |
|---|---|
| `npm.cmd run check` (`scripts/check.mjs` → `svelte-check`) | 0 ошибок, 0 предупреждений |
| `npm.cmd test` (Vitest) | 4 файла, 36 тестов пройдено |
| `npm.cmd run build` (Vite) | успешно: 155 модулей; `dist/catalog/apps.json` 3 012 kB, `dist/catalog/packages.json` 0,60 kB; CSS 47,4 kB; JS 208,6 kB (gzip 63 kB) |

### 3.2. Rust: `cargo test --lib` — 91 тест пройдено, 0 failed

- **`downloads::policy` (6):** HTTPS и разрешённый домен принимаются (включая `:443` и регистр); `http`, `ftp`, `file`, `data` отклоняются; чужой домен и похожие (`github.com.evil.example`, `notgithub.com`, `raw.githubusercontent.com` при белом списке `github.com`) отклоняются; логин/пароль, нестандартный порт, IP-адреса и `localhost`/`*.local` отклоняются даже при явном перечислении; относительные и абсолютные редиректы; валидация имён хостов.
- **`packages` (8):** разбор валидных `direct` и `github_release`, пустой манифест; отказ при чужой схеме и битом JSON; дубликаты `id`; политика `direct` (http, домен не из `hosts`, пустой `hosts`, IP/localhost, логин/пароль, порт); поля `github_release` (`owner/name`, тег, `asset_name`); общие поля (`sha256`, `size_bytes`, `title`, `version`, `id`); вспомогательные функции источника.
- **`downloads::integrity` (4):** SHA-256 и формат hex; классификация HRESULT WinVerifyTrust (S_OK, нет подписи, изменённый файл с расшифровкой, недоверенный корень, истёкший сертификат); сериализация статусов; на Windows — реальный вызов WinVerifyTrust на неподписанном файле → `unsigned` (текст «файл не подписан»). Подписанный доверенный файл в тестах не проверялся (см. «Не проверялось»).
- **`downloads::manager` (22, mock-транспорт, без сети):**
  - успешная загрузка: `verified`, файл на диске совпадает с телом, `.part` удалён, подпись вызвана один раз, события прогресса/статусов дошли до получателя, в журнале «Загрузка начата» и «Загрузка завершена» с «SHA-256 совпадает» и подписью;
  - доверенная подпись сохраняется в задаче и журнале;
  - несовпадение SHA-256: файл в `quarantine/`, статус `checksum_mismatch`, ошибка с обоими хешами, подпись не проверяется, запись журнала «SHA-256 не совпадает»;
  - отсутствие контрольной суммы: `unverified_checksum`, файл в папке загрузок, в журнале «контрольная сумма SHA-256 разработчиком не опубликована», без ложной записи «Загрузка завершена»;
  - отмена во время медленной загрузки: статус `cancelled`, `.part` и итоговый файл отсутствуют, запись «Загрузка отменена», повторная отмена завершённой задачи — ошибка;
  - сетевая ошибка → `failed`, запись «Ошибка загрузки»; `retry` → `queued`, `attempts = 2`, затем `verified`, тот же `id`; повтор успешной задачи — ошибка;
  - редирект на чужой домен (`evil.example`) блокируется, на чужой домен запросов нет; редирект на `http` блокируется; разрешённая цепочка относительных и абсолютных редиректов (3 запроса) приводит к `verified` с сохранением `resolved_url`; зацикленные редиректы — ошибка «Слишком много перенаправлений»;
  - превышение лимита размера в потоке → ошибка, `.part` удалён; несовпадение `Content-Length` с заявленным размером → ошибка до записи файла (запрошены только заголовки); несовпадение итогового размера без `Content-Length` → ошибка в конце;
  - недостаток места на диске → ошибка до создания задачи и без сетевых запросов;
  - таймаут ожидания данных (зависший поток) → `failed` с понятным сообщением;
  - GitHub Releases: запрос `releases/latest`, выбор файла по имени, `digest: sha256:…` как ожидаемая сумма, редирект `github.com` → `objects.githubusercontent.com` → `verified` с сохранением `resolved_url`; отсутствие файла в релизе → ошибка со списком доступных файлов, без запросов к файлу;
  - неизвестный пакет → ошибка; `recover_interrupted` переводит только незавершённые задачи в `interrupted` и пишет журнал; список задач от новых к старым; JSON-сериализация задачи (`status`, `signature_status`, поля); вспомогательные функции статусов.
- **`storage` (5):** новая база сразу v2 (обе миграции), идемпотентность, отказ базе от будущей версии, файловая база, обновление v1 → v2 с сохранением `settings` и `journal`.
- Остальные (58): ядро каталога, совместимость, журнал (включая `download`), настройки, система — без регрессий.

### 3.3. Браузерный предпросмотр (Chromium OpenCode, 767×849, `vite preview`)

- **Без флага предпросмотра:** «Обзор» — строка «Пакеты и загрузки: индекс пакетов пуст (0)…»; в карточке на вкладке «Требования и совместимость» — «Пакеты и загрузка» с честным сообщением об отсутствии записей в индексе; «Настройки» — «Индекс пакетов: 0 · /catalog/packages.json…», «Загрузки: 0 в истории»; подписи «Этап 3 · безопасная загрузка».
- **С флагом `apphub.previewDownload = '1'`:** в карточке RustWTM появляются 4 тестовых пакета с пометкой «только предпросмотр» (Portable ZIP, долгая загрузка, ошибка сети, несовпадение SHA-256), с тегами типа, архитектуры, версии, размера, «SHA-256 опубликован · …», описанием источника и примечанием.
  - «Скачать» (Portable ZIP): прогресс 50% → «Скачано · SHA-256 совпал», 2,3 МБ из 2,3 МБ, ожидаемый и фактический SHA-256, подпись «Файл не подписан (Authenticode) · Браузерный предпросмотр: подпись имитируется…», путь `(предпросмотр) downloads/…zip`; прогресс-бар 100%.
  - «Скачать» (долгая загрузка): на 27% нажата «Отменить» → статус «Отменено», кнопка «Повторить», прогресс остановлен.
  - «Скачать» (ошибка сети): на 45% → «Ошибка загрузки» с текстом ошибки и кнопкой «Повторить»; после «Повторить» — попытка 2 → «Скачано · SHA-256 совпал».
  - «Скачать» (несовпадение SHA-256): 80% → «SHA-256 не совпадает», ожидаемый `4444…`, фактический `ffff…`, текст про карантин и путь `(предпросмотр) quarantine/…msi`.
  - Страница «Очередь и загрузки»: заголовок «Очередь и загрузки», секции «Загрузки» и «План установки (демо)», 4 задачи от новых к старым, предупреждение «Браузерный предпросмотр: загрузки имитируются…», демо-очередь пуста.
  - «История»: после завершения загрузки в списке появляются события «Загрузка начата…» и «Загрузка завершена…» с типом «Загрузка» (информационный тон) — обновление списка по событию о завершении.
  - «Настройки»: «Индекс пакетов: 4 записей…», «Загрузки: 4 в истории · активных: 0», ограничения Этапа 3.
  - Ошибок консоли нет; горизонтальной прокрутки нет на всех проверенных экранах (включая 767 px).

### 3.4. Tauri (debug-сборка)

Скриншоты — в `docs/screenshots/stage3/`:

| Файл | Что видно |
|---|---|
| `tauri-overview.png` | «Обзор» после запуска: 513/219/17/0, подпись «загрузка пакетов — Этап 3, установка ещё не подключена — Этап 4», боковая заметка «Этап 3 · безопасная загрузка» |
| `tauri-queue-empty.png` | «Очередь и загрузки»: раздел «Загрузки» — «Загрузок ещё не было», пояснение про пустой индекс пакетов (`packages`), «План установки (демо)» ниже |
| `tauri-card-packages-empty.png` | Карточка RustWTM, вкладка «Требования и совместимость»: блок «Пакеты и загрузка» — «индекс пакетов: 0 · Этап 3…» и честное сообщение об отсутствии описаний пакетов; ниже — «Зависимости и заметки об установке» |
| `tauri-settings-sqlite-v2.png` | «Настройки»: «Хранилище: SQLite · схема БД v2», «Индекс пакетов: 0 записей · C:\…\Rust\catalog\packages.json», «Загрузки: 0 в истории · активных: 0», «Миграции схемы БД: v1 · catalog_core, v2 · downloads», ограничения «Что не реализовано на Этапе 3» |
| `preview-card-packages.png` | Браузерный предпросмотр (тестовые пакеты): карточка пакета Portable ZIP с завершённой задачей «Скачано · SHA-256 совпал» и подписями «только предпросмотр» |
| `preview-queue-downloads.png` | Предпросмотр, «Очередь и загрузки»: 4 задачи со статусами «SHA-256 не совпадает» (карантин), «Скачано · SHA-256 совпал» (попытка 2), «Отменено»… |
| `preview-history-downloads.png` | Предпросмотр, «История»: события «Загрузка завершена…», «Загрузка начата…» с типом «Загрузка» |

Что проверено вручную:

- **Сборка:** `npm.cmd run tauri -- build --debug --no-bundle` (GNU-тулчейн, `C:\apphub-tools`, запуск из `Q:`-исходников) — exit 0; `beforeBuildCommand` выполнил `npm run build` (check 0/0 + Vite: `catalog/apps.json`, `catalog/packages.json`, 155 модулей); компиляция и линковка ~2 мин 07 с; итог — `C:\apphub-tools\target\debug\app-hub.exe`, 260 278 439 байт. Предупреждение линкера GNU прежнее (`.rsrc merge failure: multiple non-default manifests`), на работу не влияет.
- **Первый запуск:** создана база `%LOCALAPPDATA%\local.apphub.desktop\apphub.db` (1 421 312 байт — больше, чем на Этапе 2, за счёт миграции v2/индексов); окно «App Hub» открылось; каталог и обзор загружены (513/219/17/0); верхняя панель «Windows · 10.0.19045 · x86_64».
- **«Очередь и загрузки»:** раздел «Загрузки» показывает «Загрузок ещё не было» и поясняет, что в индексе 0 записей (поле `packages` черновика не заполнено, движок проверен на тестовых пакетах); демо-очередь пуста; подписи «установка — Этап 4».
- **Карточка RustWTM:** вкладка «Требования и совместимость» → «Пакеты и загрузка»: «индекс пакетов: 0», сообщение, что для записи в индексе нет описаний и скачивание недоступно; кнопок «Скачать» нет (индекс пуст); ниже — «Зависимости и заметки об установке» с обновлёнными подписями.
- **«Настройки»:** «SQLite · схема БД v2»; «Индекс пакетов: 0 записей · C:\Users\Жека\Documents\OpenCode\Rust\catalog\packages.json»; «Загрузки: 0 в истории · активных: 0»; в миграциях — `v1 · catalog_core` и `v2 · downloads`; раздел ограничений — «Что не реализовано на Этапе 3» (6 пунктов, включая «Установка и запуск установщиков», «Данные каталога и пакетов»).
- **Реальная загрузка в Tauri-окне не запускалась:** в поставляемом индексе нет пакетов, поэтому кнопки «Скачать» в окне отсутствуют; сетевых запросов приложение не делало. Движок загрузки проверен Rust-тестами на mock-транспорте (см. 3.2), интерфейс загрузок — в браузерном предпросмотре (см. 3.3).
- **Очистка после проверки:** приложение остановлено, `%LOCALAPPDATA%\local.apphub.desktop` удалён, preview-сервер остановлен, `subst Q:` снят, временные вспомогательные скрипты удалены.

## 4. Не проверялось

- Реальная загрузка из сети в Tauri-окне (ни один реальный пакет не скачивался): в поставке индекс пуст, а тестовые пакеты существуют только в браузерном предпросмотре. HTTPS-транспорт `reqwest` (TLS, прокси, реальные редиректы GitHub) в работе не проверялся — только компиляция и создание клиента. Движок проверен на mock-транспорте.
- Проверка подписанного файла с доверенным сертификатом (WinVerifyTrust → `trusted`) и файла с недействительной подписью в реальном вызове: проверена только классификация HRESULT и реальный вызов на неподписанном файле (`unsigned`).
- GitHub API вживую (лимиты, редиректы переименованных репозиториев, реальные `digest`).
- Установка, распаковка, запуск установщиков, инвентаризация, удаление (Этап 4); проверка обновлений (Этап 5).
- Штатный MSVC-тулчейн, release-сборка, установщик NSIS, portable-сборка, подпись Authenticode самого App Hub, ресурс `packages.json` в `resource_dir` упакованного приложения (проверялся debug-exe, где индекс читается из `../catalog/packages.json`).
- Чистая Windows 10 22H2 x64 / Windows 11 x64; `npm run tauri dev`; открытие внешних ссылок через opener; сценарии с одновременными загрузками и гонками (кроме отмены и повтора в тестах).
- Ограничение параллельных загрузок и очередь реальных загрузок (не реализованы); поведение при заполненном диске во время записи.

## 5. Проблемы и решения в ходе этапа

1. **Приватная `free_disk_bytes`** — открыта для `downloads::manager` (`pub fn`).
2. **Ошибки компиляции тестов**: конкатенация `&str` со `String`, перемещение `asset_sha` и `release_json` в `move`-замыкание `Fn` — исправлено клонированием/выносом JSON до замыкания.
3. **Тест несовпадения `Content-Length`** ожидал отсутствие сетевых запросов, но для получения заголовков запрос необходим — проверка уточнена: ровно один запрос, `.part` не создаётся.
4. **Тест цепочки редиректов** содержал обработчик, зацикливающий первый URL, — исправлен обработчик; движок отработал корректно.
5. **Гонка отмены сразу после старта**: канал отмены регистрировался внутри фоновой задачи, и немедленный `cancel` мог не найти активную загрузку. Теперь канал регистрируется синхронно в `spawn_task` до запуска задачи; задача снимается с активных до финальной записи, поэтому повтор сразу после завершения корректен.
6. **Журнал загрузок не появлялся в «Истории» без перезагрузки**: Rust уведомлял UI до записи в журнал, а `appState` не обновлял историю по событиям загрузок. Исправлено: журнал пишется до финального события, а UI по завершении задачи вызывает `refreshHistory()` (в браузерном предпросмотре порядок событий также исправлен).
7. **Предупреждения Svelte о `class:`** в новых компонентах заменены на шаблонные строки классов.

## 6. Следующие шаги

1. **Этап 4 (установка и инвентаризация):** запуск EXE/MSI/Portable ZIP только после явного подтверждения с показом пути, издателя, прав; план установки; обнаружение установленного; штатное удаление; журнал операций.
2. **Заполнение индекса пакетов:** проверить официальные источники и добавить проверенные пакеты (с `sha256` и разрешёнными доменами) хотя бы для проверенных редакцией 2 приложений; после этого провести реальную проверку загрузки в Tauri-окне.
3. **Этап 5:** проверка доступных обновлений, реальная очередь с лимитом параллельных загрузок, пакетный план.
4. **Упаковка:** MSVC-сборка, NSIS, portable ZIP, подпись, проверка ресурсов `apps.json` и `packages.json` в установленном приложении.
5. **Углубление проверки подписи:** извлечение издателя сертификата, проверка отзыва по согласию пользователя, отображение издателя в плане установки.

## 7. Как повторить проверки

```powershell
# Frontend
$env:PATH = "C:\Users\Жека\Documents\OpenCode\Rust\.tools\node\node-v26.15.1-win-x64;$env:PATH"
npm.cmd run check
npm.cmd test
npm.cmd run build
npm.cmd run preview   # http://localhost:4173
# Для проверки UI загрузок в предпросмотре (консоль браузера):
#   localStorage.setItem('apphub.previewDownload', '1'); location.reload();

# Rust-тесты (портативный GNU-тулчейн; нужен prepare-toolchain.ps1)
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\test-rust.ps1

# Всё вместе и Tauri debug-сборка
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\check.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-tauri.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\run-app.ps1
```

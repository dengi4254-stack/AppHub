# Отчёт Этапа 8 — расширение индекса до 117 пакетов, Portable EXE и подтверждение кандидатов

**Дата:** 2026-12-28  
**Версия приложения:** прототип `0.1.3` (черновик `0.9.3-draft`); сборка всё ещё **не подписана Authenticode** (решение владельца).  
**Связанные документы:** `docs/CANDIDATE_VERIFICATION.md`, `catalog/candidate-verification.json`, `release-notes.md`, `CHANGELOG.md`, `docs/ARCHITECTURE.md`, `docs/TEST_PLAN.md`.

## 1. Сделано

### 1.1. Индекс пакетов `catalog/packages.json` — 117 записей

- Состав: **52 Portable ZIP** (2 проверенных вручную — `zoxide`, `FilesMate`; 50 новых), **7 Portable EXE**, **32 EXE-установщика**, **26 MSI**.
- В `v0.1.2` было 56 записей (2 Portable ZIP + 54 EXE/MSI). В `v0.1.3` добавлены **61 пакет**:
  - **50 Portable ZIP** (официальные ассеты GitHub Releases с SHA-256 из `digest` GitHub): `procs`, `yazi`, `dust`, `czkawka-krokiet` (Krokiet GUI), `fd`, `dua`, `ripgrep`, `kanata`, `ludusavi`, `typst`, `gyroflow`, `ruffle`, `atac`, `duckdb`, `qsv`, `rustpaper`, `magpie`, `bat`, `eza`, `ouch`, `winproc-tui`, `gping`, `rustscan`, `bore`, `termlet`, `rage`, `feroxbuster`, `zizmor`, `helix`, `typos`, `ast-grep`, `jujutsu`, `difftastic`, `just`, `gitoxide`, `worktrunk`, `mise`, `uv`, `deno`, `ruff`, `hyperfine`, `watchexec`, `mprocs` (релиз переименован в `dekit`), `oxipng`, `goose`, `aichat`, `llmfit`, `llmserve`, `opencode`, `cliproxy-rs`.
  - **7 Portable EXE**: `tabiew`, `nomino`, `miniserve`, `sfsu`, `ox`, а также два пакета `pueue` — клиент `pueue.exe` и демон `pueued.exe` (в официальном релизе они поставляются отдельными файлами).
  - **3 EXE-установщика**: `rapidraw` (`01_RapidRAW_v1.7.5_windows_x64.exe`, NSIS), `bongocat` (`BongoCat_2.4.1_x64.exe`, NSIS), `zed` (`Zed-x86_64.exe`, Inno Setup).
  - **1 MSI**: `sniffnet` (`Sniffnet_Windows_x64.msi`; варианты x86/arm64 не включены).
- Как проверялись данные:
  - для каждого пакета — официальный GitHub Release из репозитория карточки каталога (`gh api repos/<repo>/releases/latest`), точное имя ассета, размер и SHA-256 из `digest` GitHub;
  - для всех 50 Portable ZIP — чтение центрального каталога официального архива по HTTPS Range-запросу и выбор реального пути запуска внутри архива (`executable`); все 50 путей и совпадение `asset_name`/`sha256`/`digest` проверены скриптом (0 расхождений); контрольные архивы `procs`, `dust`, `llmfit` дополнительно скачаны целиком и SHA-256 совпал с `digest`;
  - для 10 одиночных EXE (7 пакетов Portable EXE + 3 EXE-установщика) файлы скачаны целиком, SHA-256 совпал с `digest` GitHub; PE-заголовок подтвердил x64; строки установщика показали NSIS у RapidRAW/BongoCat и Inno Setup у Zed;
  - в `notes` каждого нового пакета зафиксировано: официальный релиз, имя файла, путь запуска (для Portable ZIP), источник SHA-256 и что ручная установка не проверялась.
- Не включены (честно):
  - `rustic` — в релизе только `.tar.gz`, тип архива не поддерживается;
  - `ripgrep-all` — в релизе нет Windows-ассета;
  - `pake` — в релизе лежат MSI сторонних приложений, собранных через Pake (ChatGPT, DeepSeek, Notion и др.), а не сам Pake;
  - 8 репозиториев отвечают 404: `keel` (`Runitupshawty/keel`), `flashtester`, `asyar`, `look`, `ki-editor`, `ollama-gui`, `openyoke`, `jarvis`;
  - 286 записей `candidate_name` (для них выполнен отдельный поиск подтверждений, см. п. 1.3).

### 1.2. Новый тип пакета `portable_exe`

Одиночные официальные `.exe` (CLI/TUI-инструменты) нельзя запускать как установщик, поэтому добавлен тип `portable_exe`:

- **Rust** (`packages.rs`): вариант `PackageKind::PortableExe` (`portable_exe`, расширение `exe`, подпись «Portable EXE»), метод `is_portable()`, `PackageSource::file_name_hint()`; валидация требует, чтобы источник был одним `.exe`-файлом без каталогов, и запрещает `executable`/`config_paths` для этого типа.
- **Установка** (`installs/manager.rs`): `install_portable_exe_new` копирует официальный `.exe` в папку установки App Hub под исходным именем (например, `tw-x86_64-pc-windows-msvc.exe`), создаёт запись `installed_apps` с `uninstall_kind: portable_dir`, запускает файл из App Hub, удаляется как Portable-папка; `install_portable_exe_update` обновляет файл через staging-папку с откатом; предупреждение плана: «Официальный .exe-файл будет скопирован в папку установки под своим исходным именем; права администратора не требуются, установщик не запускается…».
- **Очередь и обновления** (`queue.rs`, `updates.rs`): `portable_exe` поддержан в очереди, плане, проверке обновлений и блокировках как Portable-тип (папка установки, отсутствие `executable` не требуется).
- **Frontend**: типы (`types.ts`), подписи (`downloads.ts`, `installs.ts`, `isPortableKind`), план установки (`InstallPlanPanel.svelte`), карточка (`PackageCard.svelte`), очередь (`QueueItemRow.svelte`, `QueuePage.svelte`), браузерный предпросмотр (`browserBackend.ts`), тексты (`CardPage.svelte`, `InstalledPage.svelte`, `InstallTaskRow.svelte`, `SettingsPage.svelte`).

### 1.3. Подтверждение 286 записей `candidate_name`

- Для всех 286 записей выполнен поиск GitHub-репозиториев (GitHub Search API): основной проход `q=<имя> in:name`, сортировка по звёздам, до 10 результатов; для кандидатов без однозначного результата — второй проход `q=<имя> in:name language:Rust`, до 30 результатов.
- Результаты и метод: `docs/CANDIDATE_VERIFICATION.md` (таблицы по статусам), машиночитаемо — `catalog/candidate-verification.json`; `catalog/apps.json` не изменялся.
- Статусы: `confirmed` (точное имя, Rust/Rust+Tauri, описание соответствует разделу, либо явный лидер по популярности), `probable` (точное имя/близкое имя, но язык не Rust, описание не подтверждает или мало данных), `ambiguous` (несколько равноправных кандидатов), `not_found` (в топе поиска нет точного совпадения имени).
- Итог: **подтверждено 231**, **вероятно 18**, **неоднозначно 29**, **не найдено 8** (всего 286). Подробные таблицы со ссылками, языками, звёздами и описаниями — в `docs/CANDIDATE_VERIFICATION.md`; там же альтернативы для неоднозначных и ближайшие результаты поиска для не найденных. Отдельно через GitHub API подтверждён `uutils/coreutils` (имя репозитория короче названия кандидата); `Flectar Mail` подтверждён как `flectar/mail`.
- Ни один из 286 кандидатов не добавлен в `catalog/packages.json`: даже для подтверждённых репозиториев нужно отдельно проверить наличие официального Windows x64-релиза с `digest` и выбрать ассет.

### 1.4. Версия, документация, релиз

- Версия поднята до `0.1.3`: `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json` (включая `longDescription`), `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`.
- Обновлены: `README.md`, `release-notes.md`, `CHANGELOG.md` (`0.9.3-draft`), `SECURITY.md`, `docs/ARCHITECTURE.md`, `docs/TEST_PLAN.md`, `packaging/PORTABLE_README.txt`, добавлены `docs/STAGE8_REPORT.md`, `docs/CANDIDATE_VERIFICATION.md`, `catalog/candidate-verification.json`.

## 2. Проверено

| Проверка | Результат |
|---|---|
| `cargo test --lib` (GNU-тулчейн, Windows 10 22H2) | **142 passed, 0 failed**; в т.ч. новый тест `portable_exe_installs_launches_updates_and_uninstalls` (установка копированием, запуск, обновление 2.0.0, отказ удаления без подтверждения, удаление папки), `validates_portable_exe_packages`, обновлённый `real_packages_manifest_is_valid` (реальный `catalog/packages.json`: ≥117 записей, есть `portable_exe`, у всех `portable_zip` есть `executable`) |
| `npm.cmd run check` (`svelte-check`) | 0 ошибок, 0 предупреждений |
| `npm.cmd test` (Vitest) | 7 файлов, 48 тестов — все прошли |
| `npm.cmd run build` | успешно, `dist/` собирается с новым `catalog/packages.json` |
| Валидация реального индекса | `parse_manifest` принимает все 117 записей; уникальные `id`, `portable_zip` — с `executable`, `portable_exe` — без `executable` |
| Сверка 50 Portable ZIP | центральный каталог официального архива получен по HTTPS Range; путь запуска существует в архиве; `asset_name`/`size`/`sha256` совпадают с `digest` GitHub (скрипт: 0 расхождений) |
| Полная сверка SHA-256 | 3 архива (`procs`, `dust`, `llmfit`) и 10 одиночных EXE скачаны целиком — SHA-256 совпал с `digest` GitHub |
| Классификация PE одиночных EXE | все 10 — x86_64; RapidRAW/BongoCat — NSIS, Zed — Inno Setup, остальные — консольные/портативные без установщика |
| CI GitHub Actions | тег `v0.1.3`, run `52212355114`: **успех** (windows-x64 8m40s, publish-draft-release); MSVC-тесты, NSIS, portable ZIP, подпись `latest.json`/`.sig` и черновик релиза прошли |
| Релиз `v0.1.3` | опубликован `Latest` 2026-12-28T02:59:12Z, 6 ассетов: `AppHub-Setup-x64.exe` 3 763 395 байт SHA-256 `4e5e09d1bf58060e6de69abeed5ff0ba97a6f5873e14a62c9f58daa09df9cf6d`; `AppHub-Portable-x64.zip` 5 208 959 байт SHA-256 `3923155d76259b530634b7bc33144a9d2ff221aa4ba3262f46a04412cd0cd2a6`; `checksums.txt`, `latest.json` (2298 байт, LF, `version: 0.1.3`), `latest.json.sig` (416 байт, `trusted comment: … version:0.1.3`), `release-notes.md`; установщик скачан в `Downloads`, SHA-256 совпал с `checksums.txt` |
| Проверка установки новых пакетов вручную | **не выполнялась** (см. раздел 3); реальные EXE/MSI-установщики не запускались |

## 3. Не проверено

- Реальная установка/запуск/удаление через App Hub новых 61 пакета (Portable ZIP, Portable EXE, EXE-установщики, MSI) — проверены только метаданные, SHA-256, содержимое архивов и юнит-тесты на фиктивных файлах. `FilesMate` и `zoxide` проверялись ранее (`FilesMate` — пользователем).
- Реальный запуск EXE/MSI-установщиков (`rapidraw`, `bongocat`, `zed`, `sniffnet` и 54 ранее добавленных) — требует отдельного согласия владельца; UAC и поведение установщиков не проверялись.
- Windows 11 x64, чистая Windows 10 22H2, ARM64 — вне рамок по решениям владельца.
- Фактическая работа каждого из 50 Portable ZIP после распаковки (GUI/CLI-зависимости, драйверы, WebView2 и т.п.) — не проверялась; для CLI-инструментов запуск из App Hub передаёт команду системе, терминал пользователь открывает сам.
- Подпись Authenticode — отсутствует по решению владельца (`NotSigned`), SmartScreen будет предупреждать.
- Полнота подтверждения кандидатов: GitHub Search ограничен выдачей и звёздами; статус «подтверждено» — основание для ручной проверки, а не гарантия.

## 4. Проблемы и ограничения

- **Portable EXE и антивирусы/терминал:** App Hub копирует и запускает официальный `.exe` без установщика; CLI-программы (например, `tabiew`, `miniserve`, `nomino`, `sfsu`, `pueue`, `ox`) при запуске из App Hub открываются без консольного окна с аргументами — пользователь запускает их из терминала; это ограничение существующей модели запуска, не ошибка установки.
- **`pueue`:** в релизе нет единого архива — добавлены два отдельных пакета (клиент и демон); для полноценной работы нужно установить оба.
- **`mprocs`:** официальный релиз `pvolok/mprocs v0.12.1` называется `dekit`; исполняемый файл — `dekit.exe`.
- **`kanata`:** в архиве 8 вариантов сборок; выбран `kanata_windows_gui_winIOv2_x64.exe` (без `cmd_allowed`), альтернативы не включены.
- **`qsv`:** выбран GNU-архив (133,6 МБ вместо MSVC 408,4 МБ); в архиве также `qsvlite.exe` и `qsvmcp.exe`.
- **`goose`:** выбран CLI-архив `goose-x86_64-pc-windows-msvc.zip`; EXE-установщик `Goose-win32-x64-setup.exe` в пакет не включён.
- **`opencode`:** выбран CLI-архив `opencode-windows-x64.zip`; отдельный `opencode-desktop-win-x64.exe` не включён.
- **`zed`:** добавлен только EXE-установщик `Zed-x86_64.exe`; архив `zed-remote-server-windows-x86_64.zip` — сервер удалённой разработки, не редактор, поэтому не включён.
- **`rustic`, `ripgrep-all`, `pake`:** не включены по причинам из п. 1.1.
- **Кандидаты:** 286 записей не добавлены в индекс; неоднозначные и ненайденные требуют ручного решения. Массовый поиск по GitHub API ограничен лимитами (30 поисковых запросов/мин).
- **CI и релиз `v0.1.3`:** пройдены (run `52212355114`, релиз `Latest`, 6 ассетов, SHA-256 сверены). Живая проверка уведомления об обновлении `0.1.2 → 0.1.3` и установка новых пакетов из UI не выполнялись.
- Локальная GNU-сборка, как и ранее, содержит `WebView2Loader.dll`; MSVC-сборка CI — нет. Локальный `release/` не обновлялся.

## 5. Следующие шаги

1. ~~Дождаться CI по тегу `v0.1.3`, опубликовать черновик релиза, скачать установщик пользователю, сверить SHA-256.~~ Выполнено 2026-12-28: CI успешен, релиз `v0.1.3` опубликован (`Latest`), `AppHub-Setup-x64.exe` скачан в `Downloads` (SHA-256 совпал).
2. Пользователю — установить `AppHub-Setup-x64.exe` из `Downloads` поверх 0.1.2 и проверить 2–3 новых пакета (например, `tabiew` как Portable EXE, `procs` как Portable ZIP, `RapidRAW`/`BongoCat` как EXE-установщик) с отдельным подтверждением.
3. Для 231 подтверждённого кандидата из `docs/CANDIDATE_VERIFICATION.md` — проверить официальные Windows-релизы и добавить пакеты тем же способом (сканирование релизов, SHA-256, `executable`).
4. Для 18 `probable` и 29 `ambiguous` — ручное подтверждение репозитория по shortlist; для 8 `not_found` (`con`, `buffTerm`, `proc`, `LinkUnbound`, `Dashledge`, `Another`, `Even`, `JoeBro Desktop`) — поиск официального сайта или исключение из каталога.
5. При необходимости — добавить поддержку `.tar.gz` (для `rustic`) и `portable_exe` с несколькими файлами (для сложных наборов вроде `pueue` в одном пакете).

## 6. Изменённые файлы (основное)

- `catalog/packages.json` — 117 пакетов;
- `catalog/candidate-verification.json` — результаты поиска по 286 кандидатам;
- `docs/CANDIDATE_VERIFICATION.md`, `docs/STAGE8_REPORT.md`;
- `src-tauri/src/packages.rs`, `src-tauri/src/queue.rs`, `src-tauri/src/updates.rs`, `src-tauri/src/installs/manager.rs`;
- `src/lib/types.ts`, `src/lib/downloads.ts`, `src/lib/installs.ts`, `src/lib/browserBackend.ts`, `src/lib/downloads.test.ts`, `src/lib/installs.test.ts`, `src/components/InstallPlanPanel.svelte`, `src/components/InstallTaskRow.svelte`, `src/components/PackageCard.svelte`, `src/components/QueueItemRow.svelte`, `src/pages/CardPage.svelte`, `src/pages/InstalledPage.svelte`, `src/pages/QueuePage.svelte`, `src/pages/SettingsPage.svelte`;
- `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `README.md`, `release-notes.md`, `CHANGELOG.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`, `docs/TEST_PLAN.md`, `packaging/PORTABLE_README.txt`.

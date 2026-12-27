# Сборка, CI, подпись и публикация релиза App Hub

**Дата:** 2026-12-27  
Связанные документы: `docs/STAGE6_REPORT.md`, `docs/STAGE7_REPORT.md`, `docs/UPDATE_DESIGN.md`, `SECURITY.md`, `docs/THREAT_MODEL.md`, `docs/INSTALLER_BEHAVIOR.md`, `release-notes.md`.

## 1. Локальная сборка (это окружение, GNU-тулчейн)

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-release.ps1
# только упаковка уже собранного release-бинарника:
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-release.ps1 -SkipBuild -SkipNsis
# debug-сборка без установщика:
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\dev\build-tauri.ps1
```

- Требуется `scripts\dev\prepare-toolchain.ps1` и `npm install`; Tauri при первой упаковке NSIS скачивает официальные `nsis-3.13.zip` и `nsis_tauri_utils-v0.6.1.zip` из релизов `github.com/tauri-apps` (с проверкой хэша).
- Артефакты складываются в `release/`: `AppHub-Setup-x64.exe`, `AppHub-Portable-x64.zip`, `checksums.txt`, `release-notes.md`. В portable ZIP обязательны `AppHub.exe`, `WebView2Loader.dll`, `catalog/apps.json`, `catalog/packages.json`, `README.txt`; текст `README.txt` берётся из `packaging/PORTABLE_README.txt`.
- Локальная сборка **не подписывает** `latest.json` и не создаёт GitHub Release — это делает CI по тегу (см. ниже).

## 2. CI (MSVC, GitHub Actions)

Файл `.github/workflows/build-windows.yml`, workflow `build-windows`, официальный репозиторий `https://github.com/dengi4254-stack/AppHub` (на момент проверки — HTTP 404: не опубликован или приватный).

### Job `windows-x64` (`windows-latest`, `permissions: contents: read`)

1. `actions/checkout@v4`, `actions/setup-node@v4` (Node.js 22, кэш npm).
2. `npm ci`; `npm.cmd run check`; `npm.cmd test`; `cargo test --lib` в `src-tauri` (MSVC).
3. `npm.cmd run tauri -- build --bundles nsis`.
4. Упаковка `release/AppHub-Setup-x64.exe` (последний `*setup.exe` из `bundle/nsis`), portable ZIP (`AppHub.exe`, `WebView2Loader.dll`, `catalog/*`, `packaging/PORTABLE_README.txt` как `README.txt`), `checksums.txt`, `release-notes.md`.
5. **Только при push тега `v*`:** формирует `release/latest.json` по схеме из `docs/UPDATE_DESIGN.md` (версия из тега, UTC `pub_date`, `notes` из `release-notes.md` до 1500 символов) и подписывает его `npm.cmd run tauri -- signer sign --app-version <version> release\latest.json` с секретами `TAURI_SIGNING_PRIVATE_KEY` и `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` → `release/latest.json.sig`. Без секрета `TAURI_SIGNING_PRIVATE_KEY` шаг падает с понятной ошибкой.
6. `Get-AuthenticodeSignature` — информационно (`NotSigned` без сертификата).
7. `actions/upload-artifact@v4` — artifact `app-hub-windows-x64` (`release/`, 14 дней).

### Job `publish-draft-release` (`ubuntu-latest`, только теги `v*`, `needs: windows-x64`, `permissions: contents: write`)

Скачивает artifact и через `gh release create --draft` создаёт **черновик** GitHub Release с файлами `AppHub-Setup-x64.exe`, `AppHub-Portable-x64.zip`, `checksums.txt`, `latest.json`, `latest.json.sig`, `release-notes.md`. Публикация (снятие draft) — вручную владельцем после проверки. На pull request и push в `main` секреты не используются и релиз не создаётся.

**Статус проверки:** workflow подготовлен, но **не запускался** — в этом окружении нет GitHub-remote/MSVC; синтаксис YAML парсером и сборка на `windows-latest` не проверены. Локально проверена только GNU-сборка (`docs/STAGE7_REPORT.md`).

### Секреты GitHub для подписи манифеста

- `TAURI_SIGNING_PRIVATE_KEY` — содержимое файла `C:\Users\Жека\Documents\AppHub-release-signing\apphub-updater.key` (одна строка, 348 символов).
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` — содержимое файла `C:\Users\Жека\Documents\AppHub-release-signing\apphub-updater.password.txt`.

Приватный ключ и пароль не коммитить; публичный ключ уже встроен в `src-tauri/src/app_update.rs` (`PUBLIC_KEY_B64`). Подробности и порядок первого релиза — в `docs/UPDATE_DESIGN.md`.

### Порядок релиза по тегу

1. Поднять версию в `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` (и `CHANGELOG.md`/`release-notes.md`), проверить тесты.
2. Закоммитить, создать тег `vX.Y.Z`, отправить в `origin` (`git push origin vX.Y.Z`).
3. Дождаться `windows-x64` и черновика релиза; проверить `checksums.txt`, `latest.json`/`latest.json.sig` и артефакты.
4. Снять draft (Publish release) — `releases/latest/download/latest.json` начнёт отдавать новый манифест.
5. Проверить в приложении «Настройки → Проверить обновление App Hub»: должна появиться версия `X.Y.Z` и ссылка на релиз.

## 3. Подпись Authenticode

Сертификат не предоставлен; по решению владельца артефакты остаются **без подписи** (`NotSigned`), предупреждение SmartScreen документируется. Если сертификат появится:

1. Импортировать PFX в `Cert:\CurrentUser\My` (или `LocalMachine\My`) на машине сборки; приватный ключ и пароль — только в секретах CI, не в репозитории.
2. В `src-tauri/tauri.conf.json` → `bundle.windows` задать `certificateThumbprint`, `digestAlgorithm: "sha256"`, `timestampUrl` (RFC 3161 сервер доверенной метки времени) — Tauri подписывает exe, установщик и деинсталлятор; либо `signCommand` для `signtool`. Параметры не выдумывать: взять из сертификата и политики PKI.
3. Пересобрать релиз и проверить `Get-AuthenticodeSignature` → `Valid`, `signtool verify /pa /v`, установку/удаление на чистом профиле без SmartScreen.
4. Обновить `release-notes.md`/`SECURITY.md`: убрать отметку «не подписано», указать издателя и отпечаток.

## 4. Чек-лист проверки на машинах

Для каждой машины фиксировать: ОС и сборку, архитектуру, версию WebView2, результат, дефекты.

- Windows 10 22H2 x64 (19045), рабочая машина, WebView2 установлен — **выполнено** (portable, NSIS `/S` установка → запуск → `/S` удаление, ручная установка/запуск/удаление `zoxide`; см. `docs/STAGE6_REPORT.md`, `docs/STAGE7_REPORT.md`).
- Windows 10 22H2 x64 без WebView2 — не проверено: установщик должен предложить/загрузить официальный Microsoft Evergreen bootstrapper (`INSTALLWEBVIEW2MODE downloadBootstrapper`), portable — сообщить о необходимости Runtime; сторонние источники не использовать.
- Windows 11 x64 (актуальная сборка) — не проверено (решение владельца: проверки только на Windows 10 22H2).
- Чистая Windows 10/11 без Visual C++/инструментов разработчика и без кэшей — не проверено.
- Неподписанный сценарий SmartScreen (предупреждение «Неизвестный издатель») — не проверялся на чистом профиле; подписанный сценарий — не применим (сертификата нет).

## 5. Правила релиза

- Не публиковать артефакты без `checksums.txt`; не заявлять о подписи, пока `Get-AuthenticodeSignature` не `Valid`.
- Не подменять `catalog/apps.json` и не добавлять пакеты в индекс без официального источника, SHA-256/подписи и ручной проверки.
- Не запускать реальные сторонние установщики в автотестах; для них — отдельный тестовый стенд и согласие пользователя.
- Не коммитить приватный ключ подписи манифеста, пароль и любые секреты GitHub Actions.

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
- Артефакты складываются в `release/` (в `.gitignore`, в репозиторий не коммитятся): `AppHub-Setup-x64.exe`, `AppHub-Portable-x64.zip`, `checksums.txt`, `release-notes.md`. В локальной GNU-сборке portable ZIP содержит `AppHub.exe`, `WebView2Loader.dll`, `catalog/apps.json`, `catalog/packages.json`, `README.txt`; текст `README.txt` берётся из `packaging/PORTABLE_README.txt`.
- Локальная сборка **не подписывает** `latest.json` и не создаёт GitHub Release — это делает CI по тегу (см. ниже).

## 2. CI (MSVC, GitHub Actions) — проверено

Файл `.github/workflows/build-windows.yml`, workflow `build-windows`, официальный публичный репозиторий `https://github.com/dengi4254-stack/AppHub` (объекты Git в формате SHA-256).

### Job `windows-x64` (`windows-latest`, `permissions: contents: read`)

1. `actions/checkout@v7`, `actions/setup-node@v7` (Node.js 22, кэш npm). Версия `checkout` ≥ v6.0.3 обязательна: v4 не умеет клонировать SHA-256 репозитории (`couldn't find remote ref`).
2. `npm ci`; `npm.cmd run check`; `npm.cmd test`; `cargo test --lib` в `src-tauri` (MSVC).
3. `npm.cmd run tauri -- build --bundles nsis`.
4. Упаковка `release/AppHub-Setup-x64.exe` (последний `*setup.exe` из `bundle/nsis`), portable ZIP (`AppHub.exe`, `catalog/*`, `packaging/PORTABLE_README.txt` как `README.txt`; `WebView2Loader.dll` копируется только если существует — в MSVC-сборке Tauri загрузчик WebView2 статически встроен в exe, в GNU-сборке DLL лежит рядом), `checksums.txt`, `release-notes.md`.
5. **Только при push тега `v*`:** формирует `release/latest.json` по схеме из `docs/UPDATE_DESIGN.md` (версия из тега, UTC `pub_date`, `notes` из `release-notes.md` с нормализацией переводов строк в LF и обрезкой до 1500 символов) и подписывает его `npm.cmd run tauri -- signer sign --app-version <version> release\latest.json` с секретами `TAURI_SIGNING_PRIVATE_KEY` и `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` → `release/latest.json.sig`. Без секрета `TAURI_SIGNING_PRIVATE_KEY` шаг падает с понятной ошибкой.
6. `Get-AuthenticodeSignature` — информационно (`NotSigned` без сертификата).
7. `actions/upload-artifact@v7` — artifact `app-hub-windows-x64` (`release/`, 14 дней).

### Job `publish-draft-release` (`ubuntu-latest`, только теги `v*`, `needs: windows-x64`, `permissions: contents: write`)

Скачивает artifact (`actions/download-artifact@v8`) и через `gh release create --draft` создаёт **черновик** GitHub Release с файлами `AppHub-Setup-x64.exe`, `AppHub-Portable-x64.zip`, `checksums.txt`, `latest.json`, `latest.json.sig`, `release-notes.md`. Публикация (снятие draft) — вручную после проверки. На pull request и push в `main` секреты не используются и релиз не создаётся.

### Фактические запуски (2026-12-27)

| Событие | Run | Результат |
|---|---|---|
| push `main` (`ed2c130`) | `52130626908` | успех, 9 мин 43 с: все тесты (Rust MSVC 138 на тот момент, Vitest 48), NSIS, portable ZIP, artifact |
| push `main` после бампа 0.1.1 (`f56bc17`) | `52134821894` | успех (сборка без релиза) |
| тег `v0.1.0` (`fd91460`) | `52133188754` | успех, 8 мин 56 с: сборка, подпись `latest.json`/`.sig`, черновик релиза; опубликован |
| тег `v0.1.1` (`f56bc17`) | `52134842271` | успех, 7 мин 8 с: сборка, подпись, черновик; опубликован как `Latest` |

Примечания:
- В первом запуске `checkout@v4` не смог получить SHA-256 репозиторий; обновлены версии actions. Второй запуск упал на копировании `WebView2Loader.dll` (в MSVC-сборке DLL нет); упаковка исправлена, portable ZIP MSVC проверен запуском на Windows 10 22H2.
- Первый манифест `v0.1.0` содержал в `notes` CRLF (`\r\n`), и приложение 0.1.0 отклонило его как «Примечания к релизу ... некорректны». Workflow теперь нормализует переводы строк в LF, а валидатор 0.1.1 допускает `\r`; перевыпущен релиз `v0.1.1`.
- Из-за формата SHA-256 и ограничения OAuth-токена `gh` на изменение workflow-файлов первый workflow и его правки были добавлены через веб-интерфейс GitHub; остальные коммиты и теги — через `git` с credential helper `gh`.

### Секреты GitHub для подписи манифеста

- `TAURI_SIGNING_PRIVATE_KEY` — содержимое файла `C:\Users\Жека\Documents\AppHub-release-signing\apphub-updater.key` (одна строка, 348 символов).
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` — содержимое файла `C:\Users\Жека\Documents\AppHub-release-signing\apphub-updater.password.txt`.

Оба секрета добавлены владельцем в Repository secrets; подпись в CI прошла. Приватный ключ и пароль не коммитить; публичный ключ встроен в `src-tauri/src/app_update.rs` (`PUBLIC_KEY_B64`). Подробности — в `docs/UPDATE_DESIGN.md`.

### Опубликованные релизы

| Релиз | Дата (UTC) | Setup EXE | Portable ZIP | Манифест |
|---|---|---|---|---|
| `v0.1.0` | 2026-12-27T16:01:30Z | 3 727 536 байт, SHA-256 `c0b7287939781c71ed93655a907a28ff4390f1941c5e37ae736d9e54462cef4c` | 5 179 832 байт, SHA-256 `80b38ecffdbe96815ec884aa480f4f2944282ebe74fdd2e6085f9c9fffadd645` | 2300 байт (CRLF в notes — дефект, исправлен в 0.1.1) |
| `v0.1.1` (Latest) | 2026-12-27T16:13:21Z | 3 728 006 байт, SHA-256 `0e44e2549a2f3060e22bad5204557dcd85e467f8f35342f8ee67a1a779f500ec` | 5 179 872 байт, SHA-256 `331227793b220f9d6933566635baaa31a0a2f9519a86419c69e695dbca9c874a` | 2298 байт, LF-only, подпись `latest.json.sig` 416 байт |

Артефакты CI — **MSVC-сборка** (компактнее GNU; portable ZIP без `WebView2Loader.dll`, загрузчик встроен в exe), `NotSigned` (Authenticode отсутствует по решению владельца). Локальные артефакты `release/` — GNU-сборка 0.1.0 с `WebView2Loader.dll`.

### Порядок следующего релиза по тегу

1. Поднять версию в `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`; обновить `release-notes.md` и `CHANGELOG.md`; прогнать тесты.
2. Закоммитить, создать тег `vX.Y.Z`, отправить в `origin` (`git push origin vX.Y.Z`).
3. Дождаться `windows-x64` и черновика релиза; проверить `checksums.txt`, `latest.json` (нет `\r`, версия совпадает), `latest.json.sig` и артефакты.
4. Снять draft (`gh release edit vX.Y.Z --draft=false --latest` или кнопка Publish release).
5. Проверить в приложении «Настройки → Проверить обновление App Hub» на предыдущей версии: должна появиться новая версия и кнопка страницы релиза.

## 3. Подпись Authenticode

Сертификат не предоставлен; по решению владельца артефакты остаются **без подписи** (`NotSigned`), предупреждение SmartScreen документируется. Если сертификат появится:

1. Импортировать PFX в `Cert:\CurrentUser\My` (или `LocalMachine\My`) на машине сборки; приватный ключ и пароль — только в секретах CI, не в репозитории.
2. В `src-tauri/tauri.conf.json` → `bundle.windows` задать `certificateThumbprint`, `digestAlgorithm: "sha256"`, `timestampUrl` (RFC 3161 сервер доверенной метки времени) — Tauri подписывает exe, установщик и деинсталлятор; либо `signCommand` для `signtool`. Параметры не выдумывать: взять из сертификата и политики PKI.
3. Пересобрать релиз и проверить `Get-AuthenticodeSignature` → `Valid`, `signtool verify /pa /v`, установку/удаление на чистом профиле без SmartScreen.
4. Обновить `release-notes.md`/`SECURITY.md`: убрать отметку «не подписано», указать издателя и отпечаток.

## 4. Чек-лист проверки на машинах

Для каждой машины фиксировать: ОС и сборку, архитектуру, версию WebView2, результат, дефекты.

- Windows 10 22H2 x64 (19045), рабочая машина, WebView2 установлен — **выполнено**: GNU portable/NSIS `/S`, MSVC artifact из CI (portable без DLL), ручная установка/запуск/удаление `zoxide`, живая проверка обновления App Hub 0.1.0 → 0.1.1 и 0.1.1 → актуально; см. `docs/STAGE6_REPORT.md`, `docs/STAGE7_REPORT.md`.
- Windows 10 22H2 x64 без WebView2 — не проверено: установщик должен предложить/загрузить официальный Microsoft Evergreen bootstrapper (`INSTALLWEBVIEW2MODE downloadBootstrapper`), portable — сообщить о необходимости Runtime; сторонние источники не использовать.
- Windows 11 x64 (актуальная сборка) — не проверено (решение владельца: проверки только на Windows 10 22H2).
- Чистая Windows 10/11 без Visual C++/инструментов разработчика и без кэшей — не проверено.
- Неподписанный сценарий SmartScreen (предупреждение «Неизвестный издатель») — не проверялся на чистом профиле; подписанный сценарий — не применим (сертификата нет).

## 5. Правила релиза

- Не публиковать артефакты без `checksums.txt`; не заявлять о подписи, пока `Get-AuthenticodeSignature` не `Valid`.
- Не подменять `catalog/apps.json` и не добавлять пакеты в индекс без официального источника, SHA-256/подписи и ручной проверки.
- Не запускать реальные сторонние установщики в автотестах; для них — отдельный тестовый стенд и согласие пользователя.
- Не коммитить приватный ключ подписи манифеста, пароль и любые секреты GitHub Actions.
- Для репозитория с SHA-256 объектами использовать `actions/checkout@v7`+ и проверять, что workflow-файл попал в тегируемый коммит.

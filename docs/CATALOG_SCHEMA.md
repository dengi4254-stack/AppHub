# Схема данных каталога App Hub — черновик Этапа 0

**Версия схемы:** `0.1.0-draft`  
**Дата:** 2026-12-27  
**Статус:** предложение для согласования перед Этапом 1. Схема описывает черновик импорта, а не проверенные факты об установке.

## 1. Файлы данных

| Файл | Назначение |
|---|---|
| `catalog/schema.json` | JSON Schema (draft 2020-12) для `apps.json` |
| `catalog/apps.json` | Нормализованный датасет: 513 уникальных записей и сырые вхождения |
| `catalog/sources.json` | Манифест входных файлов: роль, формат, размер, SHA-256; список сетевых источников пуст |
| `catalog/audit-data.json` | Машинный аудит: таблицы, дубли, битые ссылки, исключения, алиасы, сводные счётчики (вспомогательный файл, не входит в `apps.json`) |
| `catalog/copies-check.json` | Результат сверки копий каталога MD/XLSX/DOCX/HTML/PDF (вспомогательный файл) |

Проверка датасета:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stage0\validate-stage0.ps1
```

Валидатор проверяет подмножество JSON Schema draft 2020-12 (`type`, `enum`, `pattern`, `minLength`, `minItems`, `required`, `additionalProperties`, `format: date/date-time/uri`, `$ref`), семантические инварианты и SHA-256 входных файлов. Полноценный внешний JSON Schema-валидатор в Этапе 0 не использовался: в окружении нет Python/Node.

## 2. Верхний уровень `apps.json`

| Поле | Тип | Значение в черновике | Описание |
|---|---|---|---|
| `schema_version` | string | `0.1.0-draft` | Версия схемы (semver, допускается суффикс `-draft`) |
| `catalog_version` | string | `edition-2-stage0-draft` | Версия/редакция набора данных |
| `generated_at` | date-time | UTC ISO 8601 | Время генерации файла |
| `source_date` | date | `2026-12-27` | Дата редакции исходного каталога |
| `target` | object | см. ниже | Целевые платформы MVP |
| `notes` | string | — | Пояснение о черновом статусе |
| `stats` | object | — | Сводка: `records`, `record_types`, `verification_status`, `link_status` |
| `apps` | array | 513 элементов | Уникальные записи каталога |

`target`:

- `win10_minimum_planned`: `"22H2"` — минимальная целевая сборка Windows 10 для MVP (решение пользователя);
- `win11`: `"supported"` — целевая поддержка Windows 11;
- `architecture_priority`: `["x64"]` — ARM64 не заявляется до отдельной сборки и тестирования.

## 3. Запись `app`

Обязательные поля перечислены в `schema.json`; порядок ключей в `apps.json` фиксирован генератором.

| Поле | Тип | Источник / правило |
|---|---|---|
| `id` | string `^[a-z0-9]+(?:-[a-z0-9]+)*$` | Slug имени (латиница/цифры/дефис), уникален в файле; при коллизии добавляется суффикс |
| `name` | string | Первое встреченное написание имени из каталога |
| `record_type` | enum | `application` — есть строка таблицы или пункт 1.2; `ecosystem_tool` — инструмент 4.2; `candidate_name` — только имя без таблицы/пункта (раздел 5 или упоминание 2.2) |
| `summary` | string | Первое непустое описание из таблиц/пунктов (порядок каталога); пустая строка, если нет |
| `summary_source` | string | `none` или `catalog_section_<раздел>` (например `catalog_section_3.7`) |
| `stack_raw` | string | Стек/язык как в каталоге, без нормализации; пустая строка, если нет |
| `license` | string | Токены лицензий, извлечённые из текста, через ` OR `, либо `unknown` |
| `license_tokens` | string[] | Нормализованные токены (`MIT`, `Apache-2.0`, `GPL-3.0`, `AGPL-3.0`, `ISC`, `Unlicense` и т.п.) |
| `license_status` | enum | `unknown` или `mentioned_in_catalog_unverified` |
| `free_status` | enum | В Этапе 0 всегда `unknown`; допустимые будущие значения: `unknown`, `free_open_source`, `free_with_limitations`, `conditional_free`, `paid_service_required` |
| `windows` | object | `{ win10: {supported, minimum, confidence}, win11: {...} }`; в Этапе 0 `supported = null`, `minimum = null`, `confidence = "unknown"` у всех |
| `architectures` | enum[] | Упоминания `x64`, `arm64`, `x86` в тексте; не проверено |
| `architecture_source` | enum | `none`, `mentioned_in_catalog_unverified`, `verified`; в Этапе 0 только первые два |
| `risk` | enum | В Этапе 0 всегда `unknown`; будущие значения: `low`, `medium`, `high` |
| `maturity` | string | Редакционная оценка из каталога (`A`, `B`, `C`, `A/B`, `B/C`, составные) или `unknown` |
| `maturity_status` | enum | `unknown` или `editorial_grade_from_catalog` |
| `official_homepage` | string\|null | Официальный сайт (URI), если выбран `link_status = homepage` |
| `repository` | string\|null | Конкретный GitHub-репозиторий (URI), иначе `null` |
| `releases` | string\|null | `repository + "/releases"` для репозитория, иначе `null` |
| `link_status` | enum | `repository`, `homepage`, `generic_github_url`, `search_url`, `catalog_aggregator_url`, `missing_url` |
| `screenshots` | object[] | В Этапе 0 пусто; элемент: `url`, `source_page`, опционально `caption`, `attribution` |
| `packages` | object[] | В Этапе 0 пусто; структура под будущие проверенные пакеты (см. раздел 5) |
| `dependencies` | object[] | В Этапе 0 пусто; элемент: `name` (обязателен), `required` (bool\|null), `notes` |
| `install_notes` | string[] | В Этапе 0 пусто |
| `uninstall_notes` | string[] | В Этапе 0 пусто |
| `last_verified` | date\|null | В Этапе 0 равно дате редакции каталога (`2026-12-27`); это **не** дата проверки App Hub |
| `verification_status` | enum | `catalog_checked_edition_2`, `catalog_only`, `ecosystem_reference`, `name_only` |
| `catalog_sections` | string[] | Разделы каталога, где встречается запись: `1.1`, `1.2`, `2.1`, `2.2`, `3.1`…`3.12`, `4.1`, `4.2`, `5`, `edition2` |
| `catalog_groups` | string[] | Названия таблиц/разделов/групп, где встречается запись (например `2.2 / Файлы/диски`, `5 / AI / ML / coding agents`) |
| `categories` | enum[] | Категории, механически выведенные из разделов/групп (см. раздел 6) |
| `edition2_verification` | object\|null | Данные строки редакции 2: `checked_on`, `windows`, `stack_license`, `findings`, `recommendation`; `null`, если строки нет |
| `review_flags` | enum[] | Эвристические пометки для ручной проверки (см. раздел 7) |
| `audit_flags` | string[] | Технические флаги качества данных (`malformed_md_link`, `missing_url`, `name_only` и т.д.) |
| `occurrences` | object[] | Сырые вхождения из MD и XLSX; минимум одно |

### 3.1. Статусы проверки

| Статус | Когда выставляется | В Этапе 0 |
|---|---|---:|
| `catalog_checked_edition_2` | Есть строка в таблице «Редакция 2 — дополнительная проверка ключевых проектов» | 17 |
| `catalog_only` | Приложение из таблицы/пункта без строки редакции 2 | 205 |
| `ecosystem_reference` | Инструмент экосистемы из 4.2 без строки редакции 2 | 5 |
| `name_only` | `record_type = candidate_name` | 286 |

`catalog_checked_edition_2` — это проверка авторов каталога по README/релизам, а не тест App Hub.

## 4. Сырое вхождение `occurrences[]`

Каждое вхождение сохраняется без нормализации, чтобы любую запись можно было проследить до строки исходника.

| Поле | Тип | Где используется |
|---|---|---|
| `source` | enum: `md`, `xlsx` | Всегда |
| `kind` | enum: `table_row`, `bullet`, `group_mention`, `ecosystem_bullet`, `name_list` | Всегда |
| `table_type` | enum: `general4`, `general6`, `edition2` | Только `table_row` |
| `section`, `section_title` | string | Вхождения MD |
| `group` | string | `group_mention` (2.2), `name_list` (5) |
| `line` | integer ≥ 1 | Номер строки в MD |
| `sheet`, `excel_row` | string / integer ≥ 2 | Вхождения XLSX |
| `name_raw` | string | Имя как в исходной строке/пункте (может отличаться от `name`, например `Teka File Manager`) |
| `url` | string | URL из MD-вхождения, если есть |
| `malformed_link` | boolean | Только MD `table_row`/`bullet` с битой markdown-ссылкой |
| `description` | string | Текст пункта 1.2 / 4.2 |
| `cells` | string[] | Сырые ячейки строки MD или XLSX |

Примеры:

- `Teka` имеет вхождения `table_row` в 2.1, 3.2, edition2 (MD + XLSX), `bullet` в 1.2 и `group_mention` в 2.2; имя в пункте 1.2 — `Teka File Manager` (алиас).
- `Wisp` имеет `bullet` в 1.2 (со ссылкой на агрегатор) и `name_list` в разделе 5.
- `Biome` имеет только `group_mention` в 2.2 (`Разработка`), поэтому создан как `candidate_name`.

## 5. Зарезервированные структуры будущих этапов

В Этапе 0 массивы `screenshots`, `packages`, `dependencies`, `install_notes`, `uninstall_notes` пусты. Схема уже описывает элементы, чтобы следующие этапы не ломали формат:

- **`screenshot`**: обязательные `url`, `source_page`; опционально `caption`, `attribution`. Только официальные источники, с атрибуцией.
- **`package`**: обязательные `type` (`exe`, `msi`, `msix`, `zip`, `portable`, `winget`, `scoop`, `other`) и `architecture` (`x64`, `arm64`, `x86`, `neutral`, `unknown`); опционально `url`, `release_asset_rule`, `version`, `size_bytes`, `sha256`, `signature_status` (`signed_valid`, `signed_invalid`, `unsigned`, `not_checked`, `unknown`), `install_args`, `detection`, `uninstall`, `source_url`.
- **`dependency`**: обязательный `name`; опционально `required`, `notes`.
- Правила безопасности: тихая установка и произвольные аргументы запрещены; `install_args` только документированные разработчиком; неизвестные поля — `unknown`/`null`, а не догадки.

## 6. Категории (механический маппинг)

Категории выводятся из разделов/групп каталога и не являются смысловой классификацией App Hub.

| Источник | Категория |
|---|---|
| 3.1 | `desktop_shell` |
| 3.2 | `files` |
| 3.3 | `monitoring` |
| 3.4 | `network` |
| 3.5 | `security` |
| 3.6 | `backup` |
| 3.7 | `development` |
| 3.8 | `data` |
| 3.9 | `documents` |
| 3.10 | `graphics_media` |
| 3.11 | `communications` |
| 3.12 | `productivity_finance` |
| 4.1, 4.2, «AI / ML / coding agents» (5) | `ai_tools` |
| 5: «Терминалы / SSH / shell» | `terminals` |
| 5: «Сеть / прокси / диагностика» | `network` |
| 5: «Мониторинг / диски / процессы» | `monitoring` |
| 5: «Загрузки» | `downloads` |
| 5: «Git / DevOps / поиск кода», «Редакторы / IDE» | `development` |
| 5: «Браузеры / ссылки» | `browsers` |
| 5: «Launchers / clipboard / desktop» | `desktop_shell` |
| 5: «Устройства / remote / input» | `devices_remote` |
| 5: «Файлы / документы / CLI» | `files` |
| 5: «Заметки / офис / продуктивность» | `documents` |
| 5: «Графика / мультимедиа» | `graphics_media` |
| 5: «Коммуникации / cloud / database / finance / games» | `communications_data_finance_games` |
| 2.2: «Системная среда» | `desktop_shell` |
| 2.2: «Файлы/диски» | `files` |
| 2.2: «Терминалы и shell» | `terminals` |
| 2.2: «Сеть» | `network` |
| 2.2: «Разработка» | `development` |
| 2.2: «Документы/заметки» | `documents` |
| 2.2: «Графика/видео/аудио» | `graphics_media` |
| 2.2: «Удалённый доступ и устройства» | `devices_remote` |

Разделы 1.1, 1.2, 2.1, edition2 и списки 5 сами по себе категорий не добавляют (кроме групп 2.2 и 5, указанных выше). Поэтому у части записей `categories` может быть пустым (например, приложение только из таблицы 5.x без других вхождений).

## 7. Правила, эвристики и трактовка полей

1. **Единственная запись на проект.** Имена объединяются по ключу `Trim().ToLowerInvariant()` с нормализацией пробелов вокруг `/` и повторных пробелов. Для заведомо одного проекта с разными написаниями применены 4 ручных алиаса (`teka file manager → teka`, `mullvad vpn app → mullvad vpn`, `mullvad vpn client → mullvad vpn`, `litho → deepwiki-rs/litho`). 8 пар-кандидатов на алиасы не объединены и перечислены в `CATALOG_AUDIT.md`.
2. **Приоритет ссылки.** `repository` > `homepage` > `generic_github_url` > `catalog_aggregator_url` > `search_url` > `missing_url`. Ссылка на агрегатор `shrink-glitch/Awesome-Rust-Apps-for-Windows` и поисковые ссылки GitHub не считаются upstream. `releases` строится только для `repository`.
3. **Битые ссылки.** Markdown-ссылки без закрывающей `)` сохраняются как `malformed_link = true` и не превращаются в догадки; для них выставляется `audit_flags += malformed_md_link`.
4. **Лицензии.** Находятся регулярным выражением в тексте таблиц/примечаний (без раздела 5) и нормализуются: `MIT/Unlicense → MIT + Unlicense`; `MIT/Apache-2.0`, `MIT OR Apache-2.0` → `MIT + Apache-2.0`. Отсутствие упоминания — `unknown`. Это не проверка файла LICENSE.
5. **Архитектуры.** Упоминания `x64/x86_64/amd64`, `arm64/aarch64`, `x86` в тексте; `architecture_source = mentioned_in_catalog_unverified`.
6. **Совместимость/риск/бесплатность.** В Этапе 0 не классифицируются: `windows.*.supported = null`, `risk = unknown`, `free_status = unknown`. Заполнять их можно только после проверки источников/тестов на следующих этапах.
7. **Эвристические `review_flags`.** Ставятся по регулярным выражениям в тексте каталога и **не являются** классификацией риска:
   - `review_possible_shell_or_desktop_change` — упоминания shell replacement, Explorer/панели задач, tiling window manager, рабочего стола и т.п.;
   - `review_possible_admin_or_service` — UAC, администратор, служба, daemon, драйвер, привилегии;
   - `review_possible_external_paid` — платные сервисы, подписки, тарифы, API-ключи, облачные предложения.
   При ручной проверке эти флаги уточняются, а итоговый `risk` выставляется отдельно.
8. **`audit_flags`** — технические пометки генератора: неполные данные (`stack_missing`, `summary_missing`), статус ссылки (`missing_url`, `generic_github_url`, `catalog_aggregator_url_not_upstream`, `search_url_not_upstream`), дубли (`duplicate_occurrences`, `also_in_section_5_names`, `appears_in_multiple_section5_groups`), списки 1.1/2.1 (`mentioned_win10_list`, `mentioned_win11_list`), `name_only*`, `malformed_md_link`, `multiple_distinct_urls`.
9. **`catalog_sections`** упорядочены по разделам каталога: 1.1 → 1.2 → 2.1 → 2.2 → 3.1 … 3.12 → 4.1 → 4.2 → 5 → edition2.
10. **`id`** — стабильный slug; при совпадении slug добавляется суффикс из ключа имени/номер. Идентификатор не меняется при следующих пересборках, пока не меняется имя.

## 8. `sources.json` и `copies-check.json`

### `sources.json`

| Поле | Описание |
|---|---|
| `schema_version` | `0.1.0-draft` |
| `generated_at`, `catalog_date` | Время генерации / дата каталога |
| `catalog_edition` | `Rust Windows 10/11 Catalog — Edition 2` |
| `stage` | `stage0-audit` |
| `imports_from` | Два файла-источника импорта: MD и XLSX |
| `network_sources` | `[]` — в Этапе 0 сеть не используется |
| `network_note` | Пояснение, что список сетевых источников будет согласован отдельно к Этапу 3 |
| `inputs[]` | `path`, `role`, `format`, `description`, `bytes`, `sha256` для 7 входных файлов |

### `copies-check.json`

Вспомогательный отчёт `verify-copies.ps1`: `html_vs_xlsx`, `docx_vs_md`, `md_vs_xlsx`, `docx_vs_xlsx`, `pdf`. Проверяет состав копий каталога, не заменяет проверку upstream-источников. PDF-проверка через Word COM опциональна (`-Pdf`) и по умолчанию отключена.

## 9. Версионирование и совместимость

- `schema_version` следует semver; суффикс `-draft` означает, что схема не заморожена.
- Добавление необязательных полей и новых значений `audit_flags` — минорная версия.
- Изменение семантики обязательных полей, переименование/удаление полей или значений enum — мажорная версия с миграцией данных.
- `catalog_version` отделяет версию данных от версии схемы.
- До заморозки схемы (Этап 1) поля и enum могут уточняться по согласованию; после этапа 1 изменения только через версионирование и миграцию.
- `id` считается стабильным идентификатором для БД SQLite; при смене имени проекта старый id сохраняется как алиас (правило следующего этапа).

## 10. Ограничения черновика

- Все 513 записей — непроверенные данные Stage 0; `unknown`/`null`/пустые массивы не означают факт.
- `name_only` (286) нельзя показывать как проверенные приложения без пометки «только имя».
- `last_verified` в Этапе 0 — дата редакции каталога, не дата проверки App Hub.
- Схема не гарантирует полноту: отсутствующие в каталоге сведения не добавлялись.
- Поля `packages`, `screenshots`, `dependencies`, `install_notes`, `uninstall_notes` в Этапе 0 всегда пусты.

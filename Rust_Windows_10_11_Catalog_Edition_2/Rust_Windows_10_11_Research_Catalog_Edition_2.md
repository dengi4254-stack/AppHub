# Каталог бесплатных open-source проектов на Rust для Windows 10 и Windows 11

**Дата проверки:** 27 декабря 2026 года  
**Параметры:** все категории; Rust и смешанные стеки; максимально широкий охват; отдельный раздел локального ИИ, OpenCode и AI-автоматизации.  
**Назначение:** каталог для выбора программ, которые можно использовать бесплатно, а также инструментов, которые могут заменить или дополнить стандартные компоненты Windows.

> **Важно о полноте исследования.** Это исследовательский каталог, а не гарантия безошибочной работы каждого проекта на любом ПК. В качестве большого источника кандидатов использован каталог Awesome Open-Source Rust Apps for Windows (на дату просмотра он перечислял 558 приложений). Его авторы заявляют, что отбирают открытые проекты с реальными Windows-сборками, но это не означает, что каждая функция каждого приложения проверена на конкретной редакции Windows или что все внешние API/облачные сервисы бесплатны. Поэтому ниже отдельно отмечены подтверждённая версия Windows, неизвестные минимальные требования, экспериментальный статус и внешние платные зависимости.

## Как читать каталог

### Маркировка языка

- **Rust** — основной код приложения/движка написан на Rust; интерфейс также может использовать нативные API или GUI-библиотеку.
- **Rust + mixed** — Rust backend/core вместе с TypeScript, JavaScript, Svelte, React, Vue, C/C++ или другим стеком.
- **Rust ecosystem** — утилита написана на Rust, но предназначена для работы с другими инструментами/языками.

### Маркировка Windows

- **Win10 + Win11** — проект прямо заявляет обе системы либо это подтверждено описанием релиза.
- **Win11** — Windows 11 указана как целевая система; поддержку Windows 10 не следует предполагать.
- **Win10? / Win11** — проект заявляет Windows 10/11, но для Windows 10 есть ограничения, неполное тестирование или неясный минимум сборки.
- **Windows, версия не уточнена** — Windows-сборка существует, однако минимальная версия ОС не была подтверждена в изученных материалах. Не считать автоматической гарантией Windows 10.

### Бесплатность

Основной критерий — открытая лицензия и возможность пользоваться основным приложением без покупки лицензии. Отдельно нужно проверять:

1. не вынесены ли нужные функции в платный cloud/API;
2. требуется ли аккаунт стороннего сервиса;
3. не является ли бесплатной только Community/Personal редакция;
4. нет ли ограничений на коммерческое использование лицензией;
5. не требуется ли отдельная платная программа (например, сервер, драйвер или внешний движок).

В каталог не включены закрытые программы только потому, что у них есть бесплатная версия. Проекты с платными провайдерами или внешними сервисами оставлены как **условно бесплатные** и помечены.

### Уровень зрелости

- **A — практический кандидат:** есть понятный релиз/инструкция и полезная функциональность.
- **B — использовать после проверки:** активный проект, но есть важные ограничения или недостаточная проверка Windows.
- **C — эксперимент:** ранняя стадия, preview/nightly, нестабильность или неполный набор функций.
- **D — не рекомендован для установки без дополнительной проверки:** недостаточно подтверждений зрелости/совместимости либо слишком рискованное вмешательство в Windows.

Оценка зрелости — редакционная оценка риска по доступным материалам, не официальный рейтинг разработчика.

---

# 1. Windows 10

Windows 10 22H2 Home/Pro завершила обычную поддержку 14 октября 2025 года. В 2026 году нужно учитывать ESU/корпоративные варианты поддержки и повышенный риск использования системы без актуальных обновлений безопасности. Это не мешает запуску многих программ, но важно для выбора системных модификаторов, драйверов и сетевых клиентов.

## 1.1 Подтверждённые или заявленные проекты для Windows 10

| Проект | Назначение | Язык/стек | Совместимость | Бесплатность / ограничения | Оценка |
|---|---|---|---|---|---|
| [WinRust](https://github.com/HuhDept/WinRust) | Альтернативная оболочка: панель задач, меню, файловый менеджер, поиск, диспетчер задач, очистка/анализ диска | Rust | Win10 + Win11, x64; CI также упоминает ARM64 | Apache-2.0/MIT; бесплатно. **Высокий риск вмешательства:** может отключать Windows Search, скрывать штатную панель и заменять Explorer; установщик без подписи в исследованной версии | B/D для shell replacement; A/B для отдельных инструментов |
| [Seelen UI](https://github.com/eythaann/Seelen-UI) | Рабочая среда: taskbar, dock, launcher, tiling WM, виртуальные рабочие столы, виджеты, темы | Rust + Tauri/Web frontend | Win10 + Win11 заявлены | AGPL-3.0; бесплатный open-source. Требует WebView2 и Edge; на Win10 WebView2 поставляется с установщиком | A/B |
| [RustWTM](https://github.com/RustWTM/RustWTM) | Диспетчер задач, история нагрузки, процессы, порты, блокировки файлов, лимиты CPU/RAM, SMART, CLI/MCP | Rust | Win10 1809+ и Win11, x64 | MIT; бесплатно. MSI ставит системную службу; ZIP можно запускать портативно. Служба работает с повышенными правами; SmartScreen может предупреждать | A/B |
| [Core](https://github.com/pleiades-org/Core) | Клавиатурный launcher: приложения, поиск, калькулятор, команды, clipboard, media controls, volume mixer | Rust / Qt components (смешанный UI стек) | Win10 1809+ и Win11 x64 | Открытый проект; базовая программа бесплатна. Проверить состав поставки и лицензию зависимостей конкретного релиза | B |
| [PixelPerch](https://github.com/Rover1218/PixelPerch) | Dock/Dynamic Island, календарь, музыка, clipboard, file shelf; альтернатива части taskbar | Rust | Win10 + Win11, x64 и ARM64 заявлены | MIT; бесплатно | B |
| [GlazeWM](https://github.com/glzr-io/glazewm) | Tiling window manager в стиле i3, раскладка окон и горячие клавиши | Rust core / mixed components | Windows; Win10/11 в каталоге Windows-приложений, минимальный билд перепроверять | Open-source; бесплатно. Настройка через YAML | A/B |
| [Argus](https://github.com/Ray-lea/Argus) | Современный диспетчер задач: процессы и системные ресурсы | Rust + GPUI | Windows; минимальная версия не подтверждена в исследованных материалах | Open-source; бесплатно. Не является полноценной заменой Проводника | B |
| [Rexplorer](https://github.com/CodingDiego/rexplorer) | Файловый менеджер, который встраивает Windows Shell namespace и заменяет окна папок Explorer | Rust + Win32 | Win10 22H2 и Win11 заявлены; Win10 22H2 отдельно не запускалась в hosted smoke tests | Open-source; бесплатно. Важно тестировать ассоциации, контекстные меню и нестандартные папки | B |
| [Keel](https://github.com/Runitupshawty/keel) | Двухпанельный файловый менеджер, вкладки, предпросмотр, архивы как папки, поиск, SSH/cloud storage | Rust + egui/wgpu | Win10 + Win11 заявлены как основные Windows-системы | Open-source; без телеметрии по README. Облачные подключения могут зависеть от стороннего сервиса | A/B |
| [Moly](https://github.com/moly-ai/moly-ai) | GUI для LLM, локальные и облачные модели | Rust | Windows 10+ заявлена | Open-source; локальный режим не требует платного API. Облачные провайдеры могут тарифицироваться. Ранняя стадия | C |
| [Mullvad VPN](https://github.com/mullvad/mullvadvpn-app) | Клиент VPN с daemon и CLI | Rust + native/platform components | Windows поддерживается; точный минимум сверять по релизу | Клиент open-source и бесплатен; **сам VPN-сервис платный**. Не считать бесплатным VPN | A для клиента / условно платный сервис |
| [RustDesk](https://github.com/rustdesk/rustdesk) | Удалённый рабочий стол, передача файлов, self-hosted relay/server | Rust + Flutter/платформенные компоненты | Windows 10/11 поддерживаются | AGPL-3.0; клиент бесплатен. Публичная инфраструктура/платные серверные предложения не равны полностью автономному бесплатному решению | A/B |
| [Sniffnet](https://github.com/GyulyVGC/sniffnet) | Графический анализ сетевого трафика и соединений | Rust | Windows; минимум ОС уточнять | MIT; бесплатно. Для некоторых функций/драйверов могут требоваться права администратора | A/B |
| [EasyTier](https://github.com/EasyTier/EasyTier) | Mesh VPN, объединение устройств в виртуальную сеть | Rust | Windows поддерживается; минимум ОС уточнять | Open-source; self-hosted/peer-to-peer сценарий без подписки. Релей/инфраструктура могут иметь стоимость | A/B |
| [Clash Verge Rev](https://github.com/clash-verge-rev/clash-verge-rev) | GUI-клиент прокси на базе Clash/Mihomo | Rust + frontend | Windows 10/11 в зависимости от релиза | Open-source; приложение бесплатно. Нужны собственные конфигурации/узлы; услуги провайдеров могут быть платными | B |
| [Yazi](https://github.com/sxyazi/yazi) | Быстрый TUI-файловый менеджер с предпросмотром и плагинами | Rust | Windows поддерживается | MIT; бесплатно. Терминальный интерфейс, не полноценный GUI Explorer | A |
| [Czkawka / Krokiet](https://github.com/qarmin/czkawka) | Поиск дубликатов, похожих изображений, пустых папок и крупных файлов | Rust + GUI | Windows поддерживается | MIT; бесплатно. Удаление результатов требует внимательной проверки | A |
| [bottom](https://github.com/ClementTsang/bottom) | TUI-монитор CPU/RAM/GPU/дисков/сети/процессов | Rust | Windows поддерживается | MIT; бесплатно | A |
| [procs](https://github.com/dalance/procs) | Улучшенная CLI-замена `ps`, поиск и расширенный список процессов | Rust | Windows поддерживается | MIT; бесплатно | A |
| [dust](https://github.com/bootandy/dust) | Анализ занимаемого места на диске в терминале | Rust | Windows поддерживается | Apache-2.0/MIT; бесплатно | A |
| [dua](https://github.com/Byron/dua-cli) | Интерактивный анализ и очистка места на диске | Rust | Windows поддерживается | MIT; бесплатно. Удаление файлов требует осторожности | A/B |
| [fclones](https://github.com/pkolaczk/fclones) | Поиск и удаление дубликатов файлов | Rust | Windows поддерживается | MIT; бесплатно. Режим удаления сначала проверять на копиях | A |
| [ripgrep](https://github.com/BurntSushi/ripgrep) | Очень быстрый поиск текста по файлам и проектам | Rust | Windows поддерживается | MIT/Unlicense; бесплатно | A |
| [fd](https://github.com/sharkdp/fd) | Быстрый поиск файлов и папок, альтернатива find | Rust | Windows поддерживается | MIT/Apache-2.0; бесплатно | A |
| [zoxide](https://github.com/ajeetdsouza/zoxide) | Умная навигация по каталогам из терминала | Rust | Windows поддерживается | MIT; бесплатно | A |
| [Nushell](https://github.com/nushell/nushell) | Альтернативная командная оболочка с структурированными данными | Rust | Windows поддерживается | MIT; бесплатно | A/B |
| [WezTerm](https://github.com/wez/wezterm) | GPU-терминал, вкладки, split panes, SSH, Lua-конфигурация | Rust + Lua/native deps | Windows поддерживается | MIT; бесплатно | A |
| [Alacritty](https://github.com/alacritty/alacritty) | GPU-ускоренный терминал | Rust | Windows поддерживается | Apache-2.0; бесплатно | A |
| [Rio](https://github.com/raphamorim/rio) | GPU-терминал на WebGPU | Rust | Windows поддерживается | MIT; бесплатно | B |
| [Zellij](https://github.com/zellij-org/zellij) | Терминальный мультиплексор: панели, вкладки, сессии | Rust | Windows поддержка зависит от окружения/релиза; проверить отдельно | MIT; бесплатно | B |
| [Atuin](https://github.com/atuinsh/atuin) | Поиск истории команд; локальное хранение и опциональная синхронизация | Rust | Windows поддерживается | MIT; локальная функциональность бесплатна; sync server/облачные предложения проверять | A/B |
| [Starship](https://github.com/starship/starship) | Кросс-shell prompt | Rust | Windows поддерживается | ISC; бесплатно | A |
| [Espanso](https://github.com/espanso/espanso) | Системный text expander, шаблоны и горячие триггеры | Rust | Windows поддерживается | GPL-3.0; бесплатно | A/B |
| [kanata](https://github.com/jtroo/kanata) | Переназначение клавиш, слои, tap-hold и макросы | Rust | Windows поддерживается | GPL-3.0; бесплатно. Может требовать драйвер/права | B |
| [RustDesk](https://github.com/rustdesk/rustdesk) | Удалённый доступ | Rust + mixed | Win10/11 | См. выше; один проект приведён один раз | A/B |
| [Ludusavi](https://github.com/mtkennerly/ludusavi) | Резервное копирование сохранений игр | Rust | Windows поддерживается | GPL-3.0; бесплатно | A |
| [rustic](https://github.com/rustic-rs/rustic) | Зашифрованные, дедуплицированные резервные копии | Rust | Windows поддерживается | GPL-3.0; бесплатно; совместим с restic repositories | A/B |
| [FlashTester](https://github.com/AltraMayor/FlashTester) | Проверка USB/SD/дисков на фальшивую ёмкость, ошибки и скорость | Rust | Windows заявлена | Open-source; бесплатно. Проверять актуальный Windows build | B |
| [Typst](https://github.com/typst/typst) | Современная система вёрстки документов, альтернатива LaTeX | Rust | Windows поддерживается | Apache-2.0; локальный компилятор бесплатен; облачный редактор/услуги отдельно | A |
| [Rnote](https://github.com/flxzt/rnote) | Рукописные и векторные заметки, рисунки | Rust | Windows поддерживается | GPL-3.0; бесплатно | A/B |
| [Lockbook](https://github.com/lockbook/lockbook) | Зашифрованные заметки, документы и рисунки | Rust + platform UI | Windows поддерживается | Open-source; проверить лимиты синхронизации/хостинга, локальная часть бесплатна | B |
| [RapidRAW](https://github.com/CyberTimon/RapidRAW) | Неразрушающая обработка RAW-фотографий с GPU | Rust + GPU/GUI | Windows поддерживается | Open-source; бесплатно | B |
| [Gyroflow](https://github.com/gyroflow/gyroflow) | Стабилизация видео по данным гироскопа | Rust + Qt/FFmpeg | Windows поддерживается | GPL-3.0; бесплатно | A |
| [OpenCut](https://github.com/OpenCut-app/OpenCut) | Видеоредактор — альтернатива CapCut | Rust backend + web frontend | Windows поддерживается в каталоге, статус конкретной сборки уточнять | Open-source; проверить зрелость и зависимости | C |
| [Ruffle](https://github.com/ruffle-rs/ruffle) | Эмулятор Adobe Flash Player | Rust | Windows поддерживается | MIT/Apache-2.0; бесплатно | A |
| [Halloy](https://github.com/squidowl/halloy) | IRC-клиент с графическим интерфейсом | Rust | Windows поддерживается | GPL-3.0; бесплатно | A/B |
| [Yaak](https://github.com/mountain-loop/yaak) | API-клиент для REST/GraphQL/WebSocket/SSE/gRPC | Rust/Tauri + frontend | Windows поддерживается | Open-source; бесплатный локальный клиент. Платные cloud/team функции проверять | B |
| [ATAC](https://github.com/Julien-cpsn/ATAC) | Терминальный API-клиент, альтернатива Postman | Rust | Windows поддерживается | MIT; бесплатно | A |
| [qsv](https://github.com/dathere/qsv) | CLI-инструменты для анализа, очистки и преобразования CSV | Rust | Windows поддерживается | MIT; бесплатно | A |
| [Tabiew](https://github.com/shshemi/tabiew) | Просмотр и SQL-запросы к CSV/TSV/Parquet | Rust | Windows поддерживается | MIT; бесплатно | B |
| [DuckDB](https://github.com/duckdb/duckdb) | Встраиваемая аналитическая БД, SQL для CSV/Parquet и других данных | C++ core; Rust integrations | Windows поддерживается | MIT; бесплатно | A |
| [DBX](https://github.com/outerbase/studio) | Универсальный клиент баз данных, AI/MCP возможности | Mixed; проверить актуальный upstream | Windows заявлена в каталоге | Открытая часть бесплатна; AI/API и cloud функции могут быть платными | B/C |

## 1.2 Кандидаты, где Windows 10 требует отдельного теста

Следующие программы имеют Windows-сборки, но изученные материалы не дали надёжного минимального билда либо не подтвердили полноценную работу на Windows 10 22H2. Они не должны считаться гарантированно совместимыми только по факту наличия Windows build:

- [FilesMate](https://github.com/DieDust/FilesMate) — файловый менеджер, вкладки, несколько панелей, предпросмотр, SFTP, MCP и Git-инструменты; в README обозначен Windows 11 x64.
- [EdenExplorer](https://github.com/mtucciarone/EdenExplorer) — файловый менеджер на Rust/egui; Windows 10 отмечена как частичная/ограниченная поддержка, основной фокус Windows 11.
- [Teka File Manager](https://github.com/BaeronGreg/teka) — двухпанельный менеджер, FTP/SFTP/WebDAV, облака и скрипты; ориентирован на Windows 11.
- [Smooth](https://github.com/fursonek/smooth) — панель, Start, home panel и переключатель окон; целевая ОС — Windows 11.
- [Wisp](https://github.com/shrink-glitch/Awesome-Rust-Apps-for-Windows) — dock/taskbar launcher; перед использованием найти upstream через каталог и проверить release.
- [Arke](https://github.com/Koimsurai/Arke) — файловый менеджер на Rust/GPUI для Windows; минимум ОС уточнять.
- [RustyFiles](https://github.com/gelenmedya/rustyfiles) — вкладки, две панели, архивы как папки и быстрый предпросмотр; проверять конкретный релиз на Win10.

---

# 2. Windows 11

## 2.1 Проекты с явной ориентацией на Windows 11

| Проект | Назначение | Язык/стек | Совместимость | Бесплатность / ограничения | Оценка |
|---|---|---|---|---|---|
| [Smooth](https://github.com/fursonek/smooth) | Альтернативная панель, Start, home panel, переключатель окон и элементы рабочего стола | Rust | Windows 11 | GPL-3.0; бесплатно. Ранняя версия/активная разработка; не является заменой Проводника | B/C |
| [FilesMate](https://github.com/DieDust/FilesMate) | Файловый менеджер с вкладками и панелями, предпросмотром, LAN-передачей, SFTP, MCP и Git | Rust | Windows 11 x64 | Open-source; бесплатно. MCP/удалённые функции требуют соответствующих серверов/клиентов | B |
| [EdenExplorer](https://github.com/mtucciarone/EdenExplorer) | Современная альтернатива File Explorer | Rust + egui | Основная цель Windows 11; Win10 частично | Автор заявляет 100% free/open-source; MIT/open-source в репозитории проверить по текущей версии | B/C |
| [Teka](https://github.com/BaeronGreg/teka) | Двухпанельный файловый менеджер: вкладки, дерево, FTP/SFTP/WebDAV, облака, скрипты | Rust + egui | Windows 11 | Бесплатный open-source, без аккаунта по README; внешние облачные услуги могут быть платными | B |
| [RustPaper](https://github.com/kagian2/rustpaper) | Живые обои и desktop shell, GPU rendering, эффекты | Rust | Новый Windows проект; конкретный билд и minimum version перепроверить | MIT по объявлению автора; очень свежий проект, экспериментальный | C |
| [Smooth](https://github.com/fursonek/smooth) | Shell-компоненты Windows 11 | Rust | Win11 | Повторно не дублировать; использовать отдельную карточку выше | C |

## 2.2 Приложения, полезные на Windows 11 и потенциально также на Windows 10

Для кроссплатформенных приложений ниже Windows 11 обычно входит в заявленный набор ОС, но минимальная сборка может меняться от релиза к релизу. Перед массовой установкой проверять страницу Releases и changelog.

- **Системная среда:** WinRust, Seelen UI, RustWTM, Argus, PixelPerch, GlazeWM, Core, Rexplorer.
- **Файлы/диски:** Keel, Czkawka/Krokiet, Spacedrive, Yazi, RustyFiles, Arke, FilesMate, Teka, EdenExplorer, SquirrelDisk, SpaceKnife, MangoDisk, fclones, rustic.
- **Терминалы и shell:** WezTerm, Alacritty, Rio, Nushell, Zellij, Starship, Atuin, zoxide, psmux, Termlet.
- **Сеть:** Sniffnet, EasyTier, Clash Verge Rev, Trippy, gping, RustNet, RustScan, Zond, miniserve, Mullvad VPN client.
- **Разработка:** Zed, Lapce, Helix, Fresh, Ox, Ki Editor, Wu, BigText, ripgrep, fd, just, mise, uv, Ruff, Biome, Deno, Tokei, hyperfine, Jujutsu, gitui, difftastic, ast-grep.
- **Документы/заметки:** Typst, Rnote, Lockbook, Folyn, PinkDown, Markview, VisiGrid, Ferrite, Noteriv, Koru, LightRead, Comic Commander.
- **Графика/видео/аудио:** RapidRAW, Gyroflow, OpenCut, Ruffle, VTracer, oxipng, Snow Shot, Kiri, LocalSR, VoiceStudio, OpenScreen, Frame, OpenSubs, Mimi, Glimpse.
- **Удалённый доступ и устройства:** RustDesk, Lan Mouse, kanata, OpenLogi, Espanso, Flying Carpet, OpenTypeless.

---

# 3. Общий каталог Windows 10 + Windows 11 и cross-platform

Ниже — широкий список проектов-кандидатов. Для всех пунктов действует правило: наличие Windows-пакета подтверждено каталогом-кандидатом, но точный минимум Windows и бесплатность внешних интеграций необходимо смотреть в upstream release. Программы, которым нужен сервер или отдельный сервис, не являются автоматически бесплатным «всё включено» решением.

## 3.1 Рабочий стол, оболочка, запуск приложений и управление окнами

| Проект | Что делает | Стек | Комментарий |
|---|---|---|---|
| [Seelen UI](https://github.com/eythaann/Seelen-UI) | Полноценная альтернативная desktop environment | Rust + Tauri + TS/Svelte | Один из самых функциональных вариантов; подписанной сборкой и восстановлением штатной панели управлять проще |
| [GlazeWM](https://github.com/glzr-io/glazewm) | Tiling window manager | Rust/mixed | Для продуктивности, горячих клавиш и раскладки окон |
| [Smooth](https://github.com/fursonek/smooth) | Taskbar/Start/window switcher | Rust | Windows 11 only |
| [WinRust](https://github.com/HuhDept/WinRust) | Shell replacement и набор системных программ | Rust | Самое глубокое вмешательство; сначала только VM/точка восстановления |
| [PixelPerch](https://github.com/Rover1218/PixelPerch) | Dock и Dynamic Island | Rust | MIT; Win10/11 x64/ARM64 по описанию проекта |
| [Core](https://github.com/pleiades-org/Core) | Launcher и command palette | Rust | Alt+Space, команды, калькулятор и clipboard |
| [Seelen UI](https://github.com/eythaann/Seelen-UI) | Launcher/dock/widgets | Rust + mixed | См. выше |
| [Windhawk](https://windhawk.net/) | Моды для панели, Start и Explorer | Rust core + моды на других языках | Сам Windhawk — бесплатная платформа; отдельные моды имеют собственные риски/лицензии; это не «всё написано на Rust» |
| [BongoCat](https://github.com/ayangweb/BongoCat) | Desktop pet, реагирующий на клавиатуру/мышь | Rust + frontend | Декоративная программа, не системная оболочка |
| [EcoPaste](https://github.com/ayangweb/EcoPaste) | Clipboard manager | Rust + frontend | Локальное хранение; синхронизацию проверять отдельно |
| [Asyar](https://github.com/asyar/asyar) | Расширяемый launcher | Rust + UI | Плагины/экосистема требуют оценки зрелости |
| [Look](https://github.com/LookApp/Look) | Keyboard-first launcher с офлайн-поиском | Rust + mixed | Проверить актуальный upstream и пакет Windows |
| [Magpie](https://github.com/Blinue/Magpie) | Масштабирование окон/игр, не Rust-only | C# / native | Включён как смежный полезный Windows-проект, но не считать Rust-приложением |

## 3.2 Файловые менеджеры и работа с файлами

| Проект | Возможности | Стек | Windows |
|---|---|---|---|
| [Keel](https://github.com/Runitupshawty/keel) | Две панели, вкладки, предпросмотр документов/медиа, архивы, поиск, SSH/cloud | Rust + egui/wgpu | Win10/11 заявлены |
| [Rexplorer](https://github.com/CodingDiego/rexplorer) | Замена окон папок Explorer, Win32 shell namespace | Rust + Win32 | Win10 22H2/11 заявлены; Win10 22H2 не входит в hosted release tests |
| [Teka](https://github.com/BaeronGreg/teka) | Двухпанельный менеджер, FTP/SFTP/WebDAV, скрипты | Rust + egui | Win11 focus |
| [FilesMate](https://github.com/DieDust/FilesMate) | Панели, вкладки, LAN share, SFTP, Git, MCP | Rust + mixed | Win11 x64 |
| [EdenExplorer](https://github.com/mtucciarone/EdenExplorer) | Минималистичный быстрый Explorer replacement | Rust + egui | Win11; Win10 partial |
| [Arke](https://github.com/Koimsurai/Arke) | Windows file explorer на GPUI | Rust + GPUI | Windows; minimum build уточнять |
| [RustyFiles](https://github.com/gelenmedya/rustyfiles) | Tabs, dual panes, archives, previews | Rust + GUI | Windows/macOS; build проверить |
| [Spacedrive](https://github.com/spacedriveapp/spacedrive) | Виртуальная распределённая файловая система, индексация локальных/сетевых источников | Rust core + React/Tauri | Windows поддерживается; проект большой, проверять текущую зрелость |
| [Yazi](https://github.com/sxyazi/yazi) | TUI file manager, async, preview, plugins | Rust | Windows |
| [Elio](https://github.com/search?q=Elio+Rust+file+manager&type=repositories | Терминальный файловый менеджер | Rust | Кандидат из каталога, upstream URL нужно сверить |
| [broot](https://github.com/Canop/broot) | Навигация по дереву файлов с fuzzy search | Rust | Windows |
| [fd](https://github.com/sharkdp/fd) | Поиск файлов | Rust | Windows |
| [bat](https://github.com/sharkdp/bat) | Просмотр файлов с подсветкой синтаксиса | Rust | Windows |
| [eza](https://github.com/eza-community/eza) | Современная замена ls | Rust | Windows |
| [ouch](https://github.com/ouch-org/ouch) | Архиватор/распаковщик CLI | Rust | Windows |
| [nomino](https://github.com/yaa110/nomino) | Массовое переименование файлов | Rust | Windows |
| [MetaClean](https://github.com/search?q=Rust+Windows+project&type=repositories | Удаление приватных метаданных из файлов | Rust/mixed | Кандидат; upstream требуется проверить |
| [ripgrep-all](https://github.com/phiresky/ripgrep-all) | Поиск текста внутри PDF, Office, e-books и архивов | Rust + внешние парсеры | Windows |

## 3.3 Мониторинг, диагностика, процессы, диски

| Проект | Назначение | Стек | Особенности/риски |
|---|---|---|---|
| [RustWTM](https://github.com/RustWTM/RustWTM) | Полноценный Task Manager + resource governor | Rust | Есть история до 7 дней, MCP, служба; системные привилегии требуют внимания |
| [Argus](https://github.com/Ray-lea/Argus) | Современный Task Manager | Rust + GPUI | Не является Проводником |
| [bottom](https://github.com/ClementTsang/bottom) | TUI system monitor | Rust | Безопасный read-only мониторинг по умолчанию |
| [procs](https://github.com/dalance/procs) | Process viewer | Rust | CLI |
| [TMOP](https://github.com/search?q=Rust+Windows+project&type=repositories | Task manager + hardware monitor | Rust/mixed | Проверить upstream и текущие Windows builds |
| [winproc-tui](https://github.com/TX230/winproc-tui) | Windows 11 process monitor, .NET runtime metrics, session recording, MCP | Rust + Ratatui | Windows 11 ориентирован; инструмент диагностики, не GUI Task Manager |
| [dust](https://github.com/bootandy/dust) | Disk usage | Rust | CLI |
| [dua](https://github.com/Byron/dua-cli) | Disk usage + cleanup | Rust | Удаление опасных данных — вручную подтверждать |
| [SquirrelDisk](https://github.com/search?q=Rust+Windows+project&type=repositories | Disk space analyzer | Rust + GUI | Проверить релиз и установщик |
| [SpaceKnife](https://github.com/search?q=Rust+Windows+project&type=repositories | Treemap и flame graph диска | Rust/mixed | Проверить upstream |
| [MangoDisk](https://github.com/search?q=Rust+Windows+project&type=repositories | Disk cleanup и storage analysis | Rust/mixed | Не давать автоудаление без review |
| [fclones](https://github.com/pkolaczk/fclones) | Duplicate finder | Rust | CLI; аккуратно с hardlinks/delete |
| [FlashTester](https://github.com/AltraMayor/FlashTester) | Проверка flash storage | Rust | Данные тестового накопителя могут быть уничтожены — читать инструкцию |
| [portview](https://github.com/search?q=Rust+Windows+project&type=repositories | Список портов и процессов | Rust | Проверить репозиторий |
| [bandwhich](https://github.com/imsnif/bandwhich) | Сетевой трафик по процессам | Rust | Windows требует Npcap |
| [netwatch](https://github.com/search?q=Rust+Windows+project&type=repositories | Сетевые соединения и диагностика | Rust | Кандидат из каталога |
| [Scaphandre](https://github.com/hubblo-org/scaphandre) | Энергопотребление систем и приложений | Rust | Windows support может быть ограничен; не включать в daily-use без проверки |

## 3.4 Сеть, SSH, прокси, API, удалённый доступ

| Проект | Назначение | Стек | Бесплатность/условия |
|---|---|---|---|
| [Sniffnet](https://github.com/GyulyVGC/sniffnet) | Анализ сетевого трафика | Rust | Бесплатный open-source |
| [EasyTier](https://github.com/EasyTier/EasyTier) | Mesh VPN | Rust | Self-hosted бесплатно; инфраструктура может стоить денег |
| [Clash Verge Rev](https://github.com/clash-verge-rev/clash-verge-rev) | Proxy client | Rust + frontend | Приложение бесплатно; конфиги/узлы отдельно |
| [Trippy](https://github.com/fujiapple852/trippy) | Ping/traceroute в TUI | Rust | Бесплатно |
| [gping](https://github.com/orf/gping) | Графический ping в терминале | Rust | Бесплатно |
| [RustScan](https://github.com/RustScan/RustScan) | Быстрый port scanner | Rust | Бесплатно; использовать только на своих/разрешённых сетях |
| [Zond](https://github.com/search?q=Rust+Windows+project&type=repositories | Сетевой сканер | Rust | Проверить upstream, назначение и лицензии |
| [miniserve](https://github.com/svenstaro/miniserve) | Раздача папки по HTTP | Rust | Бесплатно; внимательно ограничивать интерфейс прослушивания и доступ |
| [rathole](https://github.com/rapiz1/rathole) | Reverse proxy/tunnel | Rust | Бесплатно, self-hosted |
| [bore](https://github.com/ekzhang/bore) | Туннелирование локальных портов | Rust | Self-hosted/server deployment; публичные узлы не гарантируют бесплатность |
| [Mullvad VPN app](https://github.com/mullvad/mullvadvpn-app) | VPN-клиент | Rust | Клиент бесплатный, VPN подписка платная |
| [Termlet](https://github.com/termlet/termlet) | SSH/Telnet/serial, SFTP, AI-команды для сохранённых серверов | Rust + GPUI | AGPL; бесплатно, без аккаунта. Проверять Windows release; секреты остаются в клиенте по описанию автора |
| [OxideTerm](https://github.com/): искать по каталогу | Терминал + SSH/SFTP/RDP/VNC/serial, AI/MCP | Rust + GPUI | Кандидат; уточнить release и лицензию |
| [Yaak](https://github.com/mountain-loop/yaak) | API client | Rust + Tauri | Бесплатная локальная часть; облачные/team features проверить |
| [ATAC](https://github.com/Julien-cpsn/ATAC) | API client в терминале | Rust | Бесплатно |
| [RustDesk](https://github.com/rustdesk/rustdesk) | Remote desktop | Rust + Flutter | Клиент бесплатно; self-hosted сервер — самостоятельное администрирование |
| [Lan Mouse](https://github.com/feschber/lan-mouse) | Делит мышь/клавиатуру по LAN | Rust | Open-source; проверить Windows status для конкретного релиза |
| [Flying Carpet](https://github.com/spieglt/FlyingCarpet) | Передача файлов между устройствами по Wi-Fi без инфраструктуры | Rust | Бесплатно |
| [OpenLogi](https://github.com/): искать в каталоге | Конфигуратор Logitech устройств | Rust | Проверить поддержку конкретной модели |

## 3.5 Безопасность, шифрование, приватность

| Проект | Назначение | Стек | Примечание |
|---|---|---|---|
| [rage](https://github.com/str4d/rage) | Шифрование файлов формата age | Rust | Бесплатно; хранить recovery key отдельно |
| [ssh-vault](https://github.com/search?q=Rust+Windows+project&type=repositories | Шифрование секретов SSH-ключами | Rust | Проверить upstream |
| [rpgp](https://github.com/rpgp/rpgp) | OpenPGP implementation/tooling | Rust | Библиотека/CLI; проверить наличие нужного GUI |
| [Raspirus](https://github.com/search?q=Rust+Windows+project&type=repositories | Лёгкий malware scanner | Rust | Не заменять Windows Defender без независимой проверки эффективности |
| [feroxbuster](https://github.com/epi052/feroxbuster) | Web content discovery/security testing | Rust | Для собственных систем и разрешённого тестирования |
| [RustScan](https://github.com/RustScan/RustScan) | Сканер портов | Rust | Только разрешённое использование |
| [zizmor](https://github.com/zizmorcore/zizmor) | Анализ безопасности GitHub Actions | Rust | Developer tool |
| [typos](https://github.com/crate-ci/typos) | Поиск опечаток в коде | Rust | Developer tool |
| [Windhawk](https://windhawk.net/) | Платформа модификаций Windows | Rust core + моды | Не всякая модификация безопасна; точка восстановления обязательна |
| [kanata](https://github.com/jtroo/kanata) | Remap keyboard | Rust | Низкоуровневый доступ к клавиатуре; проверять драйвер/права |

## 3.6 Резервное копирование, синхронизация, облачные хранилища

| Проект | Назначение | Стек | Важные условия |
|---|---|---|---|
| [rustic](https://github.com/rustic-rs/rustic) | Зашифрованный backup с дедупликацией | Rust | Бесплатно; хранилище (диск/NAS/cloud) оплачивается отдельно |
| [Ludusavi](https://github.com/mtkennerly/ludusavi) | Backup game saves | Rust | Бесплатно |
| [Hoard](https://github.com/): найти через каталог | Версионные backup/sync сохранений игр | Rust | Проверить upstream |
| [Spacedrive](https://github.com/spacedriveapp/spacedrive) | Виртуальная файловая система и индексирование устройств | Rust + mixed | Проект активен; проверить состояние текущей версии и sync server |
| [DriveCraft](https://github.com/): найти через каталог | Sync между облаками и локальными папками | Rust + mixed | Условия сторонних облаков отдельно |
| [BucketBridge](https://github.com/): найти через каталог | S3-compatible storage manager | Rust + mixed | Облачное хранилище оплачивается поставщику |
| [Flying Carpet](https://github.com/spieglt/FlyingCarpet) | Offline file transfer | Rust | Бесплатно |

## 3.7 Разработка, код, Git, терминалы, автоматизация

| Проект | Назначение | Стек | Условия |
|---|---|---|---|
| [Zed](https://github.com/zed-industries/zed) | Современный code editor, collaboration, AI features | Rust + GPUI | Бесплатный open-source; AI/cloud функции могут требовать ключи/платные API |
| [Lapce](https://github.com/lapce/lapce) | Быстрый редактор кода с GPU | Rust | Бесплатно; проверить статус проекта/плагины |
| [Helix](https://github.com/helix-editor/helix) | Modal editor, LSP, tree-sitter | Rust | Бесплатно |
| [Fresh](https://github.com/sinelaw/fresh) | Terminal IDE/editor | Rust | Бесплатно |
| [Ox](https://github.com/curlpipe/ox) | Terminal text editor | Rust | Бесплатно |
| [Ki Editor](https://github.com/ki-editor/ki) | Мультикурсорный modal editor | Rust | Бесплатно; проверить Windows build |
| [Wu](https://github.com/search?q=Rust+Windows+app&type=repositories | Native code editor, AI agents | Rust + GPUI | AI provider может быть платным |
| [BigText](https://github.com/search?q=Rust+Windows+app&type=repositories | Большие текстовые/log/CSV/SQL файлы | Rust | Кандидат; upstream проверить |
| [ripgrep](https://github.com/BurntSushi/ripgrep) | Поиск по коду | Rust | Бесплатно |
| [fd](https://github.com/sharkdp/fd) | Поиск файлов | Rust | Бесплатно |
| [ast-grep](https://github.com/ast-grep/ast-grep) | Структурный поиск и rewriting AST | Rust | Бесплатно |
| [gitui](https://github.com/extrawurst/gitui) | Git TUI | Rust | Бесплатно |
| [Jujutsu](https://github.com/jj-vcs/jj) | Современная VCS, совместимая с Git | Rust | Бесплатно |
| [difftastic](https://github.com/Wilfred/difftastic) | Структурное сравнение кода | Rust | Бесплатно |
| [gitoxide](https://github.com/GitoxideLabs/gitoxide) | Реализация Git на Rust | Rust | Бесплатно |
| [Worktrunk](https://github.com/max-sixty/worktrunk) | Git worktrees для параллельной работы AI-агентов | Rust | Бесплатно; особенно полезен для нескольких coding agents |
| [just](https://github.com/casey/just) | Task runner по justfile | Rust | Бесплатно |
| [mise](https://github.com/jdx/mise) | Управление версиями dev-инструментов и окружениями | Rust | Бесплатная open-source часть |
| [uv](https://github.com/astral-sh/uv) | Python package/project manager | Rust | Бесплатно |
| [Ruff](https://github.com/astral-sh/ruff) | Python linter/formatter | Rust | Бесплатно |
| [Deno](https://github.com/denoland/deno) | Runtime JavaScript/TypeScript | Rust + V8 | Бесплатно; runtime включает сторонние компоненты |
| [Tokei](https://github.com/XAMPPRocky/tokei) | Подсчёт строк кода | Rust | Бесплатно |
| [hyperfine](https://github.com/sharkdp/hyperfine) | Benchmark CLI-команд | Rust | Бесплатно |
| [watchexec](https://github.com/watchexec/watchexec) | Автоматический запуск команд при изменении файлов | Rust | Бесплатно |
| [Pueue](https://github.com/Nukesor/pueue) | Очередь фоновых команд | Rust | Бесплатно |
| [mprocs](https://github.com/pvolok/mprocs) | Запуск нескольких команд в отдельных панелях | Rust | Бесплатно |
| [sfsu](https://github.com/winpax/sfsu) | Быстрый CLI для Scoop | Rust | Бесплатно; использует Scoop |
| [Rscoop](https://github.com/AmarBego/Rscoop) | GUI для Scoop | Rust + GUI | Бесплатно; Scoop packages могут иметь свои лицензии |
| [Pake](https://github.com/tw93/Pake) | Упаковка web-страниц в лёгкие desktop apps | Rust/Tauri + web | Бесплатно |
| [Neovide](https://github.com/neovide/neovide) | GUI frontend для Neovim | Rust | Бесплатно; требуется Neovim |
| [WezTerm](https://github.com/wez/wezterm) | Terminal + multiplexer | Rust | Бесплатно |
| [Termlet](https://github.com/termlet/termlet) | SSH/SFTP client и CLI для AI-агентов | Rust + GPUI | AGPL-3.0; бесплатно |

## 3.8 Базы данных, таблицы и данные

| Проект | Назначение | Стек | Примечание |
|---|---|---|---|
| [DuckDB](https://github.com/duckdb/duckdb) | Аналитическая SQL-БД для локальных файлов | C++ core; Rust ecosystem | MIT; полностью бесплатная основная БД |
| [Turso/libSQL](https://github.com/tursodatabase/libsql) | SQLite-compatible database | Rust/C | Open-source ядро; managed cloud отдельно |
| [qsv](https://github.com/dathere/qsv) | Очистка/анализ CSV | Rust | Бесплатно |
| [Tabiew](https://github.com/shshemi/tabiew) | Просмотр CSV/Parquet и SQL | Rust | Бесплатно |
| [Tabularis](https://github.com/search?q=Rust+Windows+app&type=repositories | SQL workspace | Rust + GUI | Проверить доступные драйверы и релиз |
| [Tusk](https://github.com/search?q=Rust+Windows+app&type=repositories | Database client | Rust + UI | Проверить upstream и лицензии |
| [Zedis](https://github.com/search?q=Rust+Windows+app&type=repositories | Redis GUI | Rust + UI | Проверить upstream |
| [sabiql](https://github.com/search?q=Rust+Windows+app&type=repositories | Vim-first SQL TUI | Rust | Проверить upstream |
| [SQLKit](https://github.com/search?q=Rust+Windows+app&type=repositories | SQL GUI для большого числа движков | Rust + mixed | AI assistant/MCP могут зависеть от API |
| [Thoth](https://github.com/search?q=Rust+Windows+app&type=repositories | JSON/NDJSON, CSV, REST, PostgreSQL/MySQL explorer | Rust + WASM plugins | Проверить релиз и drivers |
| [DuckLocal](https://github.com/search?q=Rust+Windows+app&type=repositories | DuckDB workspace для CSV/Parquet/JSON/Excel | Rust + mixed | Проверить upstream |
| [qsv](https://github.com/dathere/qsv) | Табличные CLI-инструменты | Rust | См. выше |

## 3.9 Документы, заметки, офис, чтение и знания

| Проект | Назначение | Стек | Примечание |
|---|---|---|---|
| [Typst](https://github.com/typst/typst) | Верстка PDF/документов | Rust | Бесплатный локальный compiler |
| [Rnote](https://github.com/flxzt/rnote) | Рисование и рукописные заметки | Rust | Бесплатно |
| [Folyn](https://github.com/search?q=Rust+Windows+app&type=repositories | Markdown/whiteboard/ER diagrams/knowledge workspace | Rust + mixed | Проверить upstream |
| [PinkDown](https://github.com/search?q=Rust+Windows+app&type=repositories | Markdown editor/reader | Rust + UI | Проверить upstream |
| [Markview](https://github.com/search?q=Rust+Windows+app&type=repositories | Нативный Markdown reader | Rust | Проверить upstream |
| [VisiGrid](https://github.com/search?q=Rust+Windows+app&type=repositories | Локальная spreadsheet программа | Rust | Проверить формулы и совместимость Excel |
| [Lockbook](https://github.com/lockbook/lockbook) | Зашифрованные заметки и документы | Rust | Sync может иметь серверные ограничения |
| [Noteriv](https://github.com/search?q=Rust+Windows+app&type=repositories | Markdown wiki-links, graph, plugins, Git sync | Rust + mixed | Проверить upstream |
| [Koru](https://github.com/search?q=Rust+Windows+app&type=repositories | Local-first notes/docs/files workspace | Rust + mixed | Проверить upstream |
| [LightRead](https://github.com/search?q=Rust+Windows+app&type=repositories | E-book/paper reader | Rust + UI | Проверить upstream |
| [Comic Commander](https://github.com/search?q=Rust+Windows+app&type=repositories | CBZ/CBR/CB7/CBT/PDF reader | Rust + UI | Проверить upstream |
| [Papr](https://github.com/search?q=Rust+Windows+app&type=repositories | RSS reader + CLI для AI-агентов | Rust + mixed | Сетевые источники и AI API отдельно |
| [Espanso](https://github.com/espanso/espanso) | Text expansion | Rust | См. выше |
| [Typst](https://github.com/typst/typst) | Документы и typesetting | Rust | См. выше |

## 3.10 Графика, фото, скриншоты, видео и аудио

| Проект | Назначение | Стек | Ограничения |
|---|---|---|---|
| [RapidRAW](https://github.com/CyberTimon/RapidRAW) | RAW photo editor | Rust + GPU | Проверить поддержку конкретной GPU |
| [Gyroflow](https://github.com/gyroflow/gyroflow) | Video stabilization | Rust + Qt/FFmpeg | Бесплатно |
| [OpenCut](https://github.com/OpenCut-app/OpenCut) | Video editor | Rust + web frontend | Ранний проект; тестировать экспорт/кодеки |
| [VTracer](https://github.com/visioncortex/vtracer) | Raster-to-vector SVG | Rust | Бесплатно |
| [oxipng](https://github.com/oxipng/oxipng) | Lossless PNG optimizer | Rust | Бесплатно |
| [Snow Shot](https://github.com/search?q=Rust+Windows+app&type=repositories | Screenshot + recording + annotation | Rust + mixed | Проверить upstream |
| [Kiri](https://github.com/search?q=Rust+Windows+app&type=repositories | Screenshot, OCR, region recording | Rust + mixed | Проверить upstream |
| [LocalSR](https://github.com/search?q=Rust+Windows+app&type=repositories | Offline upscaling/enhancement image/video | Rust + ML runtime | Проверить модели/загрузки и лицензии весов |
| [VoiceStudio](https://github.com/search?q=Rust+Windows+app&type=repositories | Voice cloning/dubbing/transcription | Rust + ML | Проверить модельные лицензии и GPU requirements |
| [OpenScreen](https://github.com/search?q=Rust+Windows+app&type=repositories | Screen recording/demo capture | Rust + mixed | Проверить upstream |
| [Frame](https://github.com/search?q=Rust+Windows+app&type=repositories | Конвертер аудио/видео/изображений/subtitles на FFmpeg | Rust + FFmpeg | FFmpeg license/build details зависят от сборки |
| [OpenSubs](https://github.com/search?q=Rust+Windows+app&type=repositories | Локальная генерация/перевод субтитров Whisper | Rust + ML | Проверить модель и hardware |
| [Mimi](https://github.com/search?q=Rust+Windows+app&type=repositories | System audio subtitles/translation | Rust + ML | Локальные модели/облако могут различаться |
| [Glimpse](https://github.com/search?q=Rust+Windows+app&type=repositories | Локальная диктовка | Rust + ML | Проверить модели и требования |
| [Sayglyph](https://github.com/search?q=Rust+Windows+app&type=repositories | Локальная диктовка Whisper + LLM + MCP | Rust + mixed | Локальный режим бесплатный; облачные модели отдельно |
| [Patina](https://github.com/search?q=Rust+Windows+app&type=repositories | mpv media player + Jellyfin/YouTube clients | Rust + mpv | Требует внешние сервисы для streaming |
| [Festival](https://github.com/search?q=Rust+Windows+app&type=repositories | Local music player | Rust | Проверить поддерживаемые кодеки |
| [Synkopa](https://github.com/search?q=Rust+Windows+app&type=repositories | DAW, piano roll, pattern workflow | Rust + audio libraries | Ранняя стадия; проверить audio drivers |
| [openDJ](https://github.com/search?q=Rust+Windows+app&type=repositories | DJ/mixing software | Rust | Проверить upstream и audio hardware |
| [Ruffle](https://github.com/ruffle-rs/ruffle) | Flash emulator | Rust | Бесплатно |

## 3.11 Коммуникации, облака, удалённая работа

| Проект | Назначение | Стек | Внешние зависимости |
|---|---|---|---|
| [RustDesk](https://github.com/rustdesk/rustdesk) | Remote desktop | Rust + Flutter | Relay/server можно self-host; публичная инфраструктура может иметь условия |
| [Halloy](https://github.com/squidowl/halloy) | IRC client | Rust | Бесплатно |
| [Quill](https://github.com/search?q=Rust+Windows+app&type=repositories | Unofficial Telegram client | Rust + GPUI | Telegram account/service required |
| [OpenWren](https://github.com/search?q=Rust+Windows+app&type=repositories | Email client | Rust + mixed | Gmail/IMAP account required |
| [Aster Mail](https://github.com/search?q=Rust+Windows+app&type=repositories | Encrypted email client | Rust + Tauri | Провайдер email отдельно |
| [DriveCraft](https://github.com/search?q=Rust+Windows+app&type=repositories | Cloud sync client | Rust + mixed | Поставщик облака отдельно |
| [BucketBridge](https://github.com/search?q=Rust+Windows+app&type=repositories | S3 client | Rust + mixed | S3 storage billing отдельно |
| [Skykeep](https://github.com/search?q=Rust+Windows+app&type=repositories | iCloud services desktop client | Rust + mixed | Требуется Apple account/services |
| [Lan Mouse](https://github.com/feschber/lan-mouse) | Mouse/keyboard sharing | Rust | Бесплатно |

## 3.12 Финансы, продуктивность, задачи и прочее

| Проект | Назначение | Стек | Условия |
|---|---|---|---|
| [Wealthfolio](https://github.com/wealthfolio/wealthfolio) | Локальный учёт активов/расходов | Rust + frontend | Бесплатная open-source часть; внешние рыночные данные могут иметь ограничения |
| [Finoinc](https://github.com/search?q=Rust+Windows+app&type=repositories | Локальная personal finance SQLite app | Rust + mixed | Проверить upstream |
| [Pomotroid](https://github.com/Splode/pomotroid) | Pomodoro timer | Rust + Electron? | Бесплатно; точный стек конкретной версии проверить |
| [kalker](https://github.com/PaddiM8/kalker) | Научный калькулятор | Rust | Бесплатно |
| [fend](https://github.com/printfn/fend) | Точный калькулятор и unit conversion | Rust | Бесплатно |
| [bartib](https://github.com/nikolassv/bartib) | CLI time tracking | Rust | Бесплатно |
| [Furtherance](https://github.com/search?q=Rust+Windows+app&type=repositories | Private time tracking | Rust + mixed | Проверить upstream |
| [todofy](https://github.com/search?q=Rust+Windows+app&type=repositories | Task manager | Rust + UI | Проверить upstream |
| [kanzo](https://github.com/search?q=Rust+Windows+app&type=repositories | Self-hosted kanban для людей и AI | Rust + mixed | Самостоятельный сервер |
| [Papr](https://github.com/search?q=Rust+Windows+app&type=repositories | RSS + AI CLI | Rust + mixed | AI integrations могут требовать API |
| [Espanso](https://github.com/espanso/espanso) | Text expander | Rust | Бесплатно |
| [OpenTypeless](https://github.com/search?q=Rust+Windows+app&type=repositories | AI voice typing | Rust + mixed | On-device/cloud режимы различаются |

---

# 4. Локальный ИИ, OpenCode, Ollama и AI-агенты

Этот раздел расширен отдельно, поскольку он наиболее близок к задаче локального AI-окружения и автоматизации разработки. В нём важно не путать «приложение бесплатное» с «все подключённые модели бесплатны»: локальная модель может работать без оплаты за токены, а API OpenAI/Anthropic/OpenRouter и другие hosted endpoints обычно тарифицируются.

## 4.1 Наиболее интересные для OpenCode и coding-agent workflows

| Проект | Назначение | Стек | Windows | Бесплатность и оговорки | Оценка |
|---|---|---|---|---|---|
| [CC Switch](https://github.com/farion1231/cc-switch) | Единый менеджер конфигураций Claude Code, Codex, OpenCode и других coding assistants | Rust + Tauri/React | Win10/11 в общем Windows каталоге; проверить installer | Open-source; приложение бесплатно. Не делает платные API бесплатными | A/B |
| [Trek](https://github.com/dokyit/Trek) | Workbench для Claude Code, Codex, OpenCode, Cursor, Copilot и ACP agents; локальные/API модели | Rust + GPUI | Windows заявлена | Автор заявляет free/open-source; лицензия/релиз проверить. API провайдеры платные | B |
| [Waku](https://github.com/egoist/waku) | Нативный менеджер нескольких coding-agent CLI | Rust/GPUI + UI | Windows заявлена в каталоге | Бесплатный open-source кандидат; проверить зрелость и поддержку каждого CLI | B/C |
| [TernaryCode](https://github.com/): искать в каталоге | Workspace для нескольких coding agents, включая OpenCode, Codex и Claude Code | Rust + mixed | Windows заявлена | Условия API/аккаунтов зависят от подключённых агентов | B/C |
| [Worktrunk](https://github.com/max-sixty/worktrunk) | Изолированные Git worktrees для параллельных AI coding agents | Rust | Windows заявлена | Бесплатно; полезен для изоляции веток и параллельных задач | A/B |
| [Skills Manager](https://github.com/xingkongliang/skills-manager) | Управление и синхронизация skills для Claude Code, Codex, Cursor и других инструментов | Rust + Tauri/web UI | Windows заявлена | Бесплатная open-source часть; синхронизация/внешние инструменты проверить | B |
| [Zeron](https://github.com/zeronsh/zeron) | Control plane для coding agents, управление сессиями и проектами | Rust + mixed | Windows заявлена | Бесплатный open-source кандидат; поддержка конкретных CLI меняется | B/C |
| [OpenAgentd](https://github.com/lthoangg/OpenAgentd) | Локальный coding agent с видимыми tool calls, diff и командами | Rust + desktop UI | Windows заявлена | Локальные/собственные endpoints; платные провайдеры отдельно | B/C |
| [goose](https://github.com/block/goose) | Агент, который устанавливает, запускает, редактирует и тестирует код с разными LLM | Rust core + mixed | Windows заявлена | Бесплатное ПО; использование облачных моделей тарифицируется. Проверить Windows release | A/B |
| [PengyR](https://github.com/patw/PengyR) | Local-first AI agent, GUI/CLI/web, 16 инструментов для файлов, изображений, кода и web | Rust + Qt6 | Windows заявлена | Локально через Ollama/llama.cpp/LM Studio; облачные endpoints платные. Проект молодой | B/C |
| [Taurus AI Shell](https://github.com/Lukeus/taurus) | Agent harness для Ollama/OpenAI-compatible/Anthropic/Gemini, файлы, команды, web, MCP, subagents | Rust core + Tauri | Windows заявлена | Бесплатный open-source кандидат; hosted providers платные | B/C |
| [POK-Agent](https://github.com/acekorneya/pok-agent) | Windows computer-use agent, screen/vision, tool approvals, memory, local/cloud models | Rust-first + Tauri/React | Windows-first | Open-source; модельные API могут тарифицироваться; высокий уровень системного доступа требует осторожности | C |
| [Ollama GUI](https://github.com/janipasanen/ollamaGUI) | GUI для Ollama, agentic tool loop, MCP, файлы, команды, web, RAG | Rust/Tauri backend + React/TS | Windows заявлена | Локальные модели бесплатно; проект v0.1.0/ранняя стадия | C |
| [Jan](https://github.com/janhq/jan) | Desktop-приложение для запуска LLM локально и офлайн | Rust components + web/native | Windows поддерживается | Бесплатная open-source локальная часть; hosted providers отдельно | A/B |
| [Moly](https://github.com/moly-ai/moly-ai) | LLM desktop client, local + cloud | Rust | Windows 10+ | Бесплатный open-source кандидат; early development | C |
| [LocalMOD](https://github.com/softodesign/localmod) | Local AI models/agents, bundled llama.cpp runtime | Rust/Tauri + Svelte/TS | Windows заявлена | Локальное выполнение; проверить скачивание моделей, license каждого model weight и hardware | B/C |
| [OpenYoke](https://github.com/saicv8/OpenYoke) | Локальный Ollama chat с branching conversations | Rust/Tauri + web UI | Windows заявлена | Локальный Ollama; бесплатно, проект проверить на зрелость | B/C |
| [Monolith](https://github.com/amine123max/Monolith) | Desktop workspace: chat, code, terminal, file editing, multi-agent; embedded local runtime | Rust/Tauri + React | Windows builds заявлены | Local model runtime; BYOK endpoints. API keys encrypted with DPAPI по README. Уточнить лицензию и стабильность | B/C |
| [JARvis](https://github.com/Amanux7/Jarvis-Multiagent) | Local-first desktop agent, Ollama, memory, native tools, multi-agent foundation | Rust/Tauri + React | Windows installer заявлен | Local Ollama бесплатно; cloud providers платные; проект молодой | C |
| [llmfit](https://github.com/AlexsJones/llmfit) | Подбор LLM под железо, модели и providers | Rust | Windows заявлена | Бесплатно; особенно полезно перед загрузкой модели на ограниченную VRAM/RAM | A/B |
| [llmserve](https://github.com/AlexsJones/llmserve) | TUI для запуска локальных LLM с выбором backend | Rust | Windows заявлена | Бесплатно; совместимость зависит от backend/runtime | B |
| [aichat](https://github.com/sigoden/aichat) | Универсальный LLM CLI: shell assistant, chat, RAG, tools, agents | Rust | Windows поддерживается | Бесплатный клиент; Ollama локально бесплатно, hosted providers платные | A/B |
| [Screenpipe](https://github.com/screenpipe/screenpipe) | Локальная запись экрана/аудио для поиска контекста и автоматизации | Rust + mixed | Windows заявлена | Базовая локальная часть open-source; хранение чувствительных экранных данных — высокий privacy риск | B/C |
| [deepwiki-rs / Litho](https://github.com/sopaco/deepwiki-rs) | Генерация документации и AI-ready context из репозитория | Rust + mixed | Windows заявлена | Локальный/облачный режим зависит от provider; проверить текущую лицензию и модель API | B |
| [Wenlan](https://github.com/wenlan-app/wenlan) | Локальная knowledge base с источниками, правилами и skills для AI agents | Rust + mixed | Windows заявлена | Бесплатный open-source кандидат; sync/AI provider проверить | B/C |
| [cliproxy-rs](https://github.com/vayungodara/cliproxy-rs) | Локальный API proxy для Codex/Claude Code с маршрутизацией к DeepSeek, GLM, Kimi и другим | Rust | Windows заявлена | Программа бесплатная; **модели/аккаунты/провайдеры не становятся бесплатными**. Следовать ToS провайдеров | B |
| [abtop](https://github.com/search?q=Rust+Windows+app&type=repositories | TUI monitor для AI agent sessions, токенов, context и rate limits | Rust | Windows заявлена | Бесплатный open-source кандидат; проверить поддерживаемые агенты | B |
| [CodeBurn](https://github.com/search?q=Rust+Windows+app&type=repositories | Отслеживание расхода токенов/стоимости AI coding tools | Rust | Windows заявлена | Приложение бесплатно; отображаемые цены зависят от актуальных тарифов provider | B |
| [rtk](https://github.com/search?q=Rust+Windows+app&type=repositories | Сжатие вывода команд, уменьшение token usage coding agents | Rust | Windows заявлена | Бесплатно; проверять интеграцию с OpenCode и shell | B |
| [uteke](https://github.com/search?q=Rust+Windows+app&type=repositories | Локальная долговременная память AI-агентов через MCP | Rust | Windows заявлена | Локальная часть бесплатна; проект ранний — тестировать backup и isolation | C |
| [webclaw](https://github.com/search?q=Rust+Windows+app&type=repositories | Local web scraping/crawling, REST и MCP для LLM | Rust | Windows заявлена | Бесплатно; учитывать robots.txt, авторские права и доступность сайтов | B/C |
| [ZeroClaw](https://github.com/zeroclaw-labs/zeroclaw) | Компактный personal AI assistant runtime с моделями и инструментами | Rust | Windows support зависит от текущего release; проверить | Open-source; локальные endpoints бесплатны, cloud providers платные | B/C |
| [Codewhale](https://github.com/search?q=Rust+Windows+app&type=repositories | Coding agent с multi-agent, MCP и plugins | Rust + mixed | Windows заявлена | Платные модели/API отдельно | B/C |
| [Forge](https://github.com/search?q=Rust+Windows+app&type=repositories | Terminal AI pair programmer, много providers | Rust | Windows заявлена | Бесплатное приложение; модели могут быть платными | B/C |
| [OpenHuman](https://github.com/search?q=Rust+Windows+app&type=repositories | Agent harness, memory, orchestration, workflows | Rust + mixed | Windows заявлена | Локально бесплатно; провайдеры отдельно | B/C |
| [Bebok](https://github.com/search?q=Rust+Windows+app&type=repositories | Local-first coding agent, MCP, subagents, browser verification | Rust engine + Tauri | Windows заявлена | Бесплатный кандидат; проверить локальные модели и требования | B/C |
| [IDE TEA](https://github.com/search?q=Rust+Windows+app&type=repositories | IDE для совместной работы с coding agents | Rust + iced | Windows заявлена | Бесплатный кандидат; модели/API отдельно | B/C |
| [Kagan](https://github.com/search?q=Rust+Windows+app&type=repositories | AI IDE и extensible coding agents | Rust + mixed | Windows заявлена | AI usage может быть платным | C |
| [TUICommander](https://github.com/search?q=Rust+Windows+app&type=repositories | Параллельные coding agents в изолированных Git branches | Rust + mixed | Windows заявлена | Внешние CLI/модели оплачиваются отдельно | B/C |
| [Krill](https://github.com/search?q=Rust+Windows+app&type=repositories | Несколько coding agents в Git worktrees с persistent sessions | Rust + mixed | Windows заявлена | API/CLI отдельно; проверить upstream | B/C |
| [Agent Usage](https://github.com/search?q=Rust+Windows+app&type=repositories | Локальная аналитика стоимости/сессий AI coding agents | Rust + mixed | Windows заявлена | Бесплатный кандидат; проверить какие агенты поддерживаются | B/C |
| [TernaryCode](https://github.com/search?q=Rust+Windows+app&type=repositories | Менеджер нескольких coding CLI, включая OpenCode | Rust + mixed | Windows заявлена | Внешние CLI и подписки отдельно | B/C |
| [Skills Manager](https://github.com/xingkongliang/skills-manager) | Skills для Claude Code/Codex/Cursor/Copilot и других | Rust + mixed | Windows заявлена | Бесплатная open-source часть; проверять совместимость skills между агентами | B |

## 4.2 Инструменты и экосистема OpenCode — не обязательно Rust-программы

Эти проекты полезны в том же рабочем процессе, но могут быть написаны на Go, TypeScript, Python или других языках. Они включены как отдельная смежная группа, чтобы не смешивать языковую классификацию:

- **OpenCode** — сам coding agent; это не обязательно Rust-приложение.
- **Ollama** — локальный model runtime; не следует считать его UI-менеджером проектов.
- **LM Studio** — локальный inference desktop UI; лицензия/условия конкретной версии проверяются отдельно.
- **llama.cpp** — локальный inference runtime.
- **Playwright** — браузерная автоматизация и тестирование.
- **MCP servers** — отдельные инструменты для доступа к файлам, браузеру, Git, БД и другим ресурсам.
- **Git** — контроль версий; рекомендуется для отката действий агентов.
- **Scoop / winget** — менеджеры установки Windows-программ; не Rust-only.

## 4.3 Что особенно стоит протестировать в локальном AI окружении

1. **CC Switch** — быстро переключать конфигурации OpenCode/Codex/Claude Code; не забывать о backup конфигов.
2. **Worktrunk** — разносить параллельные задачи по Git worktrees, чтобы агенты не перезаписывали одни и те же файлы.
3. **Skills Manager** — централизовать skills, но перед импортом читать их содержимое и разрешения.
4. **Trek / Waku / Zeron** — оценить как управляющие панели нескольких агентов; не ставить сразу все три.
5. **llmfit** — подбирать локальные модели под реальную RAM/VRAM.
6. **aichat / goose / PengyR / Taurus** — сравнить agent harness и tool calling; проверять права на выполнение команд.
7. **RustWTM MCP** — системная диагностика для агента только в read-only сценарии; не открывать AI агенту без контроля действия, меняющие приоритеты, службы или лимиты.
8. **cliproxy-rs** — использовать только если понятны тарифы и правила provider; proxy не создаёт бесплатные токены.
9. **Screenpipe** — только после оценки приватности: постоянная запись экрана может захватывать пароли, переписку и персональные данные.
10. **deepwiki-rs / Wenlan / uteke** — оценить для контекстной памяти, документации и MCP; обязательно предусмотреть экспорт, резервные копии и изоляцию проектов.

---

# 5. Дополнительные кандидаты из широкого Windows Rust-каталога

В исходном каталоге заявлено 558 проектов в 15 категориях. Ниже приведены дополнительные имена для дальнейшего расширения каталога. Это **не индивидуально проверенные рекомендации**: перед установкой нужно открыть upstream GitHub, проверить license, release, supported Windows, installer, активность и зависимости.

## Терминалы / SSH / shell
Alacritty; Warp; Starship; Nushell; Zellij; Atuin; WezTerm; McFly; Rio; tealdeer; Pebrel; psmux; brush; Sheprd; OxideTerm; tty7; OmnySSH; IntelliShell; ShellRS; con; Oryxis; RSSH; MyXterm; Hatoba; ThinkTerm; Reach; SwitchShuttle; tern; buffTerm; SSHFire; TunnelFlow; Trinidad Head.

## Сеть / прокси / диагностика
Clash Verge; Sniffnet; EasyTier; rathole; gping; bore; Trippy; miniserve; Mullvad VPN client; RustNet; simple-http-server; kftray; Nostr VPN; SiteOne Crawler; Zephyr; http; Crossbow; Tunnet; sping; Whilo Trace; Clash of Rust; MoonProxy Desktop; Zond; unifly.

## Мониторинг / диски / процессы
Czkawka/Krokiet; Argus; bottom; dust; bandwhich; NeoHtop; MangoDisk; dua; Pueue; procs; netwatch; disktree; fclones; SquirrelDisk; Scaphandre; TreeMap; pik; diskwatch; ddh; Rscoop; FlashTester; SpaceKnife; Orbit; proc; TMOP; rigtop; SSD Sentinel; portview; cleaner; WinAppMigrator; Ebb.

## Загрузки
OmniGet; Open Video Downloader; FluxDown; Prism; hydra; Giga Grabber; Risuko; MossDL; Multron Download Manager.

## Git / DevOps / поиск кода
ripgrep; delta; Jujutsu; difftastic; gitui; ast-grep; Worktrunk; git-cliff; gitoxide; onefetch; ripgrep-all; prek; gitlogue; tuicr; GitQL; oxker; scooter; JET.Pilot; gfold; glab-tui; GitDesktop; sfsu; deadbranch; Git Agent; gitwig; Dofigen; Reflex; EasyAlias; StoneSVN; dowse; GitScry.

## Редакторы / IDE
Helix; OpenIDEA; Edit; Fresh; Ox; SideX; kibi; Ki Editor; Wu; BigText; Zed; Lapce; Neovide; Athas; IDE TEA.

## Браузеры / ссылки
Servo; Donut Browser; servo-fetch; Tarn; LinkUnbound; MDowser.

## Launchers / clipboard / desktop
Seelen UI; GlazeWM; EcoPaste; Look; Asyar; RustCast; Wisp; Magpie; Beetroot; smabar; Dashledge; Kopi; PixelPerch; Core.

## Устройства / remote / input
RustDesk; OpenLogi; kanata; Lan Mouse; Another; OpenTypeless; OBDium; kbt; Glass; ComChan; YAKC; Scope; MagicInput; Clickless; HopToDesk.

## Файлы / документы / CLI
bat; fd; Yazi; Spacedrive; uutils coreutils; eza; Arke; Ruffle; RustyFiles; lsd; broot; hexyl; tailspin; Ludusavi; Flying Carpet; Lap; ouch; rustic; mcat; Elio; Chipmunk; nomino; fuc; crabz; EdenExplorer; qrtool; Hoard; flipfile; Panoply; MetaClean; grex; skim; pastel; television; jnv; mq; sig; hck; jsongrep; rust-parallel; rgx; logu.

## Заметки / офис / продуктивность
Flectar Mail; VisiGrid; Markview; todofy; Folyn; PinkDown; Brink; DayApp; Typst; Rnote; Quiet; Ferrite; SoloMD; Oleafly; Textus; Velotype; rucola; Lockbook; Knovum; Noteriv; Koru; Tingo; Tisty; Backtickle; Rewrite; Ashlr MD; OpenECraft; GlideDeck; Pomotroid; kalker; tuxedo; kanzo; CookCLI; fend; Woxi; bartib; kwant; MyAgents; Furtherance; Tambourine; Mirador; rust_kanban; LokalBot; Deskfolk; ClickPulse; RestGuard.

## Графика / мультимедиа
PhotoCraft; ArtCraft; LightCraft; VectorCraft; RapidRAW; EffectCraft; CADCraft; Snow Shot; VTracer; oxipng; RAWmakase; AutoShade; Kiri; LocalSR; Darkly; Papercraft; Photon; Lumerist; Fotollection; VoiceStudio; OpenCut; Nuclear; Spotifast; Gyroflow; OpenScreen; BoxPlayer; spotify-player; ncspot; ytm-rs; Polaris; Limusic; Frame; termusic; spotatui; mimi; PinePods; AudioScript; Patina; SpeakoFlow; Synkopa; openDJ; Azzurro; Festival; NexQ; OpenSubs; Voltip; vidmerger; Frame Player; streamtop; tubetui; Miniter; Glimpse; Zenith; Sayglyph; TypeAloud; VocalCode Community.

## Коммуникации / cloud / database / finance / games
Halloy; OpenWren; Aster Mail; Quill; Skykeep; DriveCraft; BucketBridge; DBX; Turso; Tabularis; qsv; Tabiew; Zedis; Tusk; Locus; sabiql; SQLKit; DuckLocal; Thoth; scythe; DBine; dbdiff; Wealthfolio; tickrs; Longbridge Terminal; RustFinance; alphai; Finoinc; MythManDay; Arnis; GitType; Zemeroth; ferium; doukutsu-rs; chess-tui; Game Save Manager; tetro-tui; Heronite; Rusted Ruins; OpenGMK; DirPlayer; Dust; RustZX; Hyperspeedcube; OpenCombat; Gaia Maker.

## AI / ML / coding agents
CC Switch; rtk; goose; herdr; Jan; OpenHuman; llmfit; Codewhale; Buzz; ZeroClaw; Meetily; Screenpipe; CodeBurn; AIChat; PI-Desktop; Vibe; Skills Manager; Forge; Koharu; Zeron; abtop; Litho; webclaw; Wake; Waku; thClaws; ThinkWatch Lite; ai-usagebar; PaperPilot; hcom; Octomind; Runner; pixtuoid; models; AI Canvas; Wenlan; Metis; llmserve; mixdog; devo; uteke; AntiGravity Switch; Kitter; Rovai; Terrain; Pi GPUI; llmtrim; socai; toolport; antiburn; OpenAgentd; Garden Desk; toktrack; supercov; TUICommander; aisw; swarmy; DSH Studio; Future OS; Cowork Forge; runx; cliproxy-rs; Martty; Codealong; SynapsCLI; hippoxOS; Platypus; Trek; Unterm; Krill; AgentDeck; Evir; DIYPets; Hyperconsciousness; SeshBuddy; PinkCode; Agent Usage; Agent Usage Monitor; Codex Quota Dot; Even; JoeBro Desktop; Margin; Mimir; Vagus; Claudebar; AI Agent Launcher.

**Примечание:** если у строки указана ссылка на GitHub Search, это поисковая ссылка для идентификации upstream, а не проверенная ссылка на конкретный репозиторий. Такие позиции оставлены в дополнительном списке кандидатов и требуют отдельной верификации.

**Источник для полного списка имён и прямых ссылок на upstream:** [Awesome Open-Source Rust Apps for Windows — README](https://github.com/shrink-glitch/Awesome-Rust-Apps-for-Windows/blob/main/README.md). На момент просмотра он заявлял 558 приложений; обновление звёзд и проверка archived/missing repositories автоматизированы автором списка. Используйте его как индекс, а не как гарантию качества.

---

# 6. Исключения и проекты с оговорками

| Проект/класс | Почему нельзя безоговорочно считать бесплатным полнофункциональным |
|---|---|
| Mullvad VPN | Клиент бесплатный/open-source, но сам VPN-сервис платный |
| Любые AI GUI с OpenAI/Anthropic/OpenRouter/Gemini endpoints | Приложение может быть бесплатным, но inference оплачивается отдельно; BYOK не означает бесплатные токены |
| Ollama GUI / Jan / Moly / LocalMOD | Локальный inference бесплатен в смысле отсутствия API-тарификации, но модели могут иметь собственные лицензии, требования к GPU и условия распространения |
| RustDesk | Клиент бесплатен; публичная инфраструктура, relay и коммерческие предложения могут иметь отдельные условия. Self-host требует сервера и администрирования |
| Cloud sync clients | Программа бесплатна, но iCloud/S3/облачный диск и трафик оплачиваются по тарифам поставщика |
| Proxy clients | GUI бесплатен; подписка на proxy/VPN/узлы не входит в программу |
| Open-source IDE с AI | Редактор бесплатный, но AI provider, API key и hosted model могут стоить денег |
| WinRust / shell replacements | Бесплатность не равна низкому риску: изменения панели, Explorer, поиска, реестра и служб могут влиять на вход в систему и восстановление |
| Security scanners | Наличие open-source сканера не делает его полноценной заменой Defender/EDR; не отключать штатную защиту |

---

# 7. Что рекомендую изучить в первую очередь

## Для обычного Windows-ПК

1. **RustWTM** — наиболее интересный вариант диспетчера задач и мониторинга; есть история, MCP, процессы, порты, файлы, ресурсы.
2. **Seelen UI** — если нужна заметная переработка рабочего стола с dock/taskbar/launcher/tiling.
3. **Keel** — сильный кандидат на повседневный файловый менеджер, особенно если нужны вкладки, две панели, предпросмотр, архивы и удалённые источники.
4. **Czkawka/Krokiet** — поиск дубликатов и мусорных файлов.
5. **Sniffnet** — удобный сетевой мониторинг.
6. **WezTerm** или **Alacritty** — терминал.
7. **Typst** — документы и технические материалы.
8. **RustDesk** — удалённый доступ, особенно если есть желание поднять свой сервер.

## Для OpenCode / локального ИИ

1. **CC Switch** — управление конфигурациями OpenCode и других агентов.
2. **Worktrunk** — изоляция параллельных задач в Git worktrees.
3. **llmfit** — предварительная оценка, какие модели помещаются в RAM/VRAM.
4. **aichat** — CLI с поддержкой Ollama и инструментов.
5. **goose** или **PengyR** — сравнить agentic workflows и доступ к локальным моделям.
6. **Trek / Waku / Zeron** — попробовать как оболочки для управления несколькими агентами; выбрать один после теста.
7. **Skills Manager** — централизованная работа с skills.
8. **RustWTM MCP** — системный мониторинг для агента в режиме чтения.
9. **Wenlan / deepwiki-rs / uteke** — кандидаты для долговременной памяти и формирования контекста проекта.

## Для осторожной установки

- Не менять Windows shell, taskbar, explorer.exe, Winlogon, службы и системные ассоциации на основном ПК до тестирования в VM или создания проверенной точки восстановления.
- Для приложений без подписи проверять официальный GitHub Releases, SHA-256/checksum и историю релизов. Не добавлять каталог приложения в исключения Defender только ради запуска.
- Не давать coding agent постоянные права администратора. Для MCP сначала использовать read-only и минимальные разрешения.
- Не позволять нескольким агентам одновременно редактировать одну рабочую копию без Git worktree/изоляции.
- Перед очисткой диска/дубликатов сначала делать dry-run/preview и backup.
- Для AI-инструментов отдельно проверять, куда уходят prompts, файлы, скриншоты, аудио и telemetry.

---

# 8. Что ещё нужно сделать для финального рейтинга «установить на мой ПК»

Этот каталог широкий и служит первым этапом. Для окончательной рекомендации на конкретном компьютере нужно провести второй проход:

1. открыть страницу каждого выбранного GitHub репозитория;
2. зафиксировать лицензию из LICENSE/SPDX, а не только бейдж на README;
3. проверить последний stable release, дату, changelog, archived status и CI;
4. проверить минимальную версию Windows, архитектуру x64/ARM64 и зависимости;
5. проверить наличие подписанного installer, portable ZIP и checksum;
6. отдельно проверить, какие функции бесплатны без аккаунта/API;
7. оценить потребление RAM/CPU/GPU, автозапуск, службы и права администратора;
8. проверить uninstall/rollback и восстановление штатного Windows shell;
9. провести тестирование на Windows 10 22H2 и Windows 11 на реальной машине или VM;
10. составить финальную матрицу «ставить / тестировать / не ставить» с учётом конкретной конфигурации ПК.

## Основные источники

- [Awesome Open-Source Rust Apps for Windows](https://github.com/shrink-glitch/Awesome-Rust-Apps-for-Windows/blob/main/README.md) — широкий список проектов и Windows-сборок.
- [WinRust](https://github.com/HuhDept/WinRust) — shell replacement, набор системных инструментов и предупреждения об изменениях Windows.
- [Seelen UI](https://github.com/eythaann/Seelen-UI) — desktop environment для Windows 10/11, лицензия AGPL-3.0.
- [RustWTM](https://github.com/RustWTM/RustWTM) — Task Manager, Windows 10 1809+ и Windows 11, MIT.
- [Rexplorer](https://github.com/CodingDiego/rexplorer) — Windows 10 22H2/11; отдельно оговорено отсутствие тестирования Windows 10 22H2 в hosted release images.
- [Keel](https://github.com/Runitupshawty/keel) — файловый менеджер, Win10/11.
- [Smooth](https://github.com/fursonek/smooth) — shell components для Windows 11.
- [CC Switch](https://github.com/farion1231/cc-switch) — конфигурации OpenCode/Codex/Claude Code.
- [Trek](https://github.com/dokyit/Trek) — AI agent workbench, включая OpenCode.
- [llmfit](https://github.com/AlexsJones/llmfit) — подбор моделей под hardware.
- [Microsoft Windows 10 lifecycle](https://learn.microsoft.com/lifecycle/announcements/windows-10-end-of-support) — дата завершения обычной поддержки Windows 10 22H2: 14 октября 2025 года.

---

**Вывод:** для повседневной замены системных компонентов самые интересные кандидаты — RustWTM, Seelen UI, Keel и отдельные компоненты WinRust. Для локального ИИ и OpenCode — CC Switch, Worktrunk, llmfit, aichat, goose/PengyR и менеджеры нескольких агентов. Но перед установкой shell replacement и агентов с доступом к файлам/командам нужно отдельное тестирование и ограничение прав.


# Редакция 2 — дополнительная проверка ключевых проектов (27.12.2026)

Этот блок дополняет широкий каталог первой редакции. Проверка основана на README, лицензиях/манифестах, страницах релизов и заявленной поддержке Windows. **Это не лабораторное тестирование на физических ПК с Windows 10 и Windows 11.** Даты и номера релизов могут измениться; перед установкой сверяйте текущий официальный релиз.

## Проверенные кандидаты и важные уточнения

| Проект | Windows | Стек / лицензия | Что подтверждено и ограничения | Рекомендация |
|---|---|---|---|---|
| [RustWTM](https://github.com/RustWTM/RustWTM) | Win10 1809+ / Win11 x64 | Rust / MIT | Диспетчер задач, дерево процессов, история до 7 дней, блокировки файлов, владелец порта, SMART/NVMe, лимиты CPU/RAM, CLI и MCP. ZIP запускает GUI без установки службы; MSI устанавливает фоновую службу и требует UAC. Возможен SmartScreen. В источниках на 27.12.2026 есть рассогласование: сайт показывал v0.46.5, индекс Releases — v0.46.4; сверять официальный Releases. | Начать с portable ZIP; службу ставить только если нужны её функции. |
| [WinRust](https://github.com/HuhDept/WinRust) | Win10/11 x64 заявлены | Rust / MIT OR Apache-2.0 | Набор оболочки Windows: taskbar, Start, Explorer, поиск, Task Manager и утилиты. Изменяет системную оболочку, может отключать Windows Search/Explorer; установщик требует администратора и не подписан. Есть безопаснее выглядящий временный режим `plugin-launcher try [minutes]`; сначала использовать его. Сторонний сайт winrust.com не является официальным источником загрузки по README. | Высокий риск. Только временный режим/VM и точка восстановления; не заменять Explorer сходу. |
| [Seelen UI](https://github.com/eythaann/Seelen-UI) | Win10/11 | Rust + Tauri + Svelte/TS / AGPL-3.0 | Полноценная замена элементов рабочей среды: панель, dock, launcher, оконный менеджер, уведомления, виртуальные рабочие столы, виджеты. На Win10 нужен WebView runtime; установщики заявлены подписанными. | Функционально богато, но менять рабочую среду лучше после точки восстановления. |
| [Teka](https://github.com/BaeronGreg/teka) | Win10 1903+ / Win11 x64 | Rust + egui / MIT | Двухпанельный файловый менеджер, вкладки, дерево папок, поиск, синхронизация, архивы как папки, FTP/SFTP/WebDAV, облака, скрипты и просмотр фото. Portable или installer. Релизные файлы на момент проверки не подписаны. | Хороший бесплатный кандидат для тестирования в portable-режиме. |
| [Keel](https://github.com/Runitupshawty/keel) | Win10/11 заявлены | Rust + egui/wgpu / MIT OR Apache-2.0 | Двухпанельный менеджер, вкладки, предпросмотр множества форматов, архивы, поиск, SSH/cloud storage, поиск дубликатов, MCP/skill. Установка пользовательская, без admin; проверка SHA256SUMS. Для Google Drive/Dropbox нужны собственные OAuth client IDs; некоторые cloud-интеграции не проверены разработчиком на реальных сервисах; удаление в удалённом хранилище может быть необратимым. | Один из сильных кандидатов; облака включать после теста на копиях. |
| [Rexplorer](https://github.com/CodingDiego/rexplorer) | Win10 22H2 / Win11 заявлены | Rust + Win32 / MIT | Интегрируется с Windows Shell и заменяет окна папок, с fallback на Explorer. Разработчик отдельно указывает, что Win10 22H2 не прогонялась в hosted release tests; проверки шли на Windows Server 2022 shell generation и Windows 11 ARM64. README на 27.12 указывал 1.5.0, поисковый индекс мог показывать старый 1.4.1. | Не считать Win10 полностью проверенной; сначала VM/точка восстановления. |
| [Smooth](https://github.com/fursonek/smooth) | Только Win11 x64 | Rust / GPL-3.0 | Ранняя версия 0.6; заменяет taskbar/Start/Alt+Tab/quick settings. Без фоновой службы и админ-прав; unsigned. Есть `smooth --try` и `smooth --restore`. README сообщает тестирование только на build 26300. | Эксперимент; пробовать только `--try`, не считать совместимым с Win10. |
| [FilesMate](https://github.com/DieDust/FilesMate) | Win11 x64 | Rust + GPUI / Apache-2.0 заявлена в Cargo workspace | Четыре панели, вкладки, поиск/launcher, preview, bulk rename, LAN share/QR, SFTP, MCP и Git tools. Beta/test build; на дату проверки не считать стабильным. | Экспериментальный файловый менеджер. |
| [EdenExplorer](https://github.com/mtucciarone/EdenExplorer) | Win11; Win10 частично | Rust + egui / MIT | Portable; требуется Microsoft Visual C++ 2015–2022 Redistributable x64. Win10 support отмечена как partial/various support, поэтому нельзя заявлять полноценную совместимость. | Дополнительный менеджер файлов; проверить на конкретной сборке. |
| [GlazeWM](https://github.com/glzr-io/glazewm) | Windows; Win10/11 сверять по релизу | Rust / GPL-3.0 | Тайлинговый оконный менеджер, YAML-конфигурация, hotkeys и multi-monitor. Не является заменой Explorer или всей оболочки. | Практичный кандидат для тех, кому нужен tiling. |
| [CC Switch](https://github.com/farion1231/cc-switch) | Win10+; x64/ARM64 в релизах | Rust + Tauri 2 / MIT | Управляет провайдерами и конфигурациями OpenCode, Codex, Claude Code/Desktop, Gemini CLI и других; MCP, Skills, Prompts, логи/лимиты. Приложение бесплатное, но API провайдеров и модели могут быть платными. | Полезен для управления AI-инструментами; сначала тестировать на копии конфигов. |
| [Worktrunk](https://github.com/max-sixty/worktrunk) | Windows поддерживается | Rust CLI / MIT OR Apache-2.0 | Git worktree manager для параллельной работы AI-агентов; hooks и build caches. В Windows `wt` конфликтует с Windows Terminal, поэтому используется alias `git-wt` через winget. | Хороший инструмент для изоляции задач и веток агентов. |
| [llmfit](https://github.com/ddarthp/llmfit) | Win10/11 x64 | Rust / MIT (launcher) | Подбирает модели под RAM/VRAM, запускает llama.cpp, умеет выдавать endpoint для OpenCode/Codex/Pi; backend и модели скачиваются отдельно. Поддерживает CUDA, Vulkan (AMD/Intel), CPU. Лицензия весов модели отдельная; часть оценок overhead зависит от платформы. | Полезен для оценки локальных моделей; сверять реальную загрузку и запас памяти. |
| [AIChat](https://github.com/sigoden/aichat) | Windows binaries | Rust CLI / MIT OR Apache-2.0 | CLI-ассистент, REPL, RAG, tools/agents, множество облачных провайдеров и Ollama. Локальный Ollama может работать без API-биллинга; облачные провайдеры тарифицируются отдельно. | Удобный CLI-клиент; проверить лицензию конкретной сборки и провайдера. |
| [Ollama](https://github.com/ollama/ollama) | Windows | Go, не Rust | Локальный менеджер/рантайм моделей. Включён только в смежный AI-раздел, не в Rust-категорию. Модели имеют отдельные лицензии и требования. | Базовый локальный runtime для OpenCode и AIChat. |
| [OpenCode](https://github.com/anomalyco/opencode) | Windows через поддерживаемые способы установки | TypeScript/Bun, не Rust | Агентная среда разработки; относится к AI-экосистеме, не к Rust-программам. Требует корректно настроенного провайдера/модели; локальный endpoint возможен через совместимый backend. | Использовать с ограниченными правами, Git и подтверждением опасных действий. |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | Windows | C/C++, не Rust | Backend локального инференса с разными GPU/CPU backend. Модели и их лицензии не входят в лицензию backend. | Смежная инфраструктура локального ИИ. |

## Дополнительные уточнения по Windows 10 и рискам

- Windows 10 22H2 завершила обычную поддержку 14.10.2025. Для подходящих персональных устройств ESU может продлить получение критических/важных обновлений до 12.10.2027 после регистрации; это не возвращает обычную поддержку функций.
- RustWTM MSI и WinRust требуют повышенных прав/меняют системные компоненты; начинать с portable/try-режимов.
- Не отключать Defender, SmartScreen, UAC или Firewall ради установки. Проверять официальный источник, подпись и SHA-256, если опубликован.
- Для shell replacements и Explorer integrations сначала создать точку восстановления и проверить в виртуальной машине.
- Для AI-агентов и MCP применять принцип минимальных прав. Перед удалением/изменением файлов требовать preview и явное подтверждение.

## Рекомендуемый порядок первого тестирования

1. RustWTM portable ZIP.
2. Teka portable.
3. Keel.
4. CC Switch на копии конфигураций, без реальных секретов.
5. Worktrunk на копии Git-репозитория.
6. llmfit с выбранным backend.
7. AIChat с локальным Ollama endpoint.
8. Krokiet/Czkawka — сначала только сканирование, без автоудаления.
9. Seelen UI после точки восстановления и проверки WebView2.
10. GlazeWM.
11. Smooth только через `smooth --try`.
12. EdenExplorer без немедленной смены ассоциаций файлов.
13. Rexplorer — сначала в VM.
14. WinRust — только временный try-режим; не включать замену Explorer без отдельного решения.

## Источники дополнительной проверки

Официальные репозитории и страницы релизов приведены в таблице выше. Для Windows 10 lifecycle: [Microsoft — Windows 10 end of support](https://www.microsoft.com/en-us/windows/end-of-support) и [Microsoft — Extended Security Updates](https://www.microsoft.com/en-us/windows/extended-security-updates).

---

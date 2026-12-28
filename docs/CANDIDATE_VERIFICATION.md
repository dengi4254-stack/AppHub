# Подтверждение записей `candidate_name` (286 кандидатов)

**Дата:** 2026-12-28  
**Машиночитаемые данные:** `catalog/candidate-verification.json`.  
**Связанные документы:** `docs/STAGE8_REPORT.md`, `catalog/apps.json` (не изменялся), `catalog/packages.json` (индекс пакетов).

## Метод и ограничения

- Для каждой из 286 записей `candidate_name` из `catalog/apps.json` выполнен поиск репозиториев GitHub через API: `q=<имя> in:name`, сортировка по звёздам, до 10 результатов. Для кандидатов без однозначного результата выполнен второй проход с `language:Rust` (до 30 результатов), чтобы найти малозаметные Rust-проекты, не попавшие в общий топ.
- **Подтверждено (`confirmed`)** — точное совпадение имени репозитория (без учёта регистра и разделителей), язык Rust или Tauri/Rust-проект, описание/темы соответствуют разделу каталога; либо явный лидер по популярности среди точных совпадений имени (Rust).
- **Вероятно (`probable`)** — точное имя и описание соответствуют разделу, но язык не Rust/не указан; либо единственное точное совпадение имени без явного подтверждения описанием; либо близкое (неточное) имя репозитория с подходящим описанием и Rust.
- **Неоднозначно (`ambiguous`)** — несколько сопоставимых кандидатов с одинаковым именем; автоматически выбрать нельзя, нужен ручной выбор.
- **Не найдено (`not_found`)** — в результатах GitHub-поиска нет точного совпадения имени репозитория.
- Дополнительные правила: при нескольких точных совпадениях имени предпочтение отдаётся единственному Rust-кандидату с подходящим описанием (★≥30); для кандидатов без точного имени учитывается Rust-репозиторий с близким именем/полным названием (`Flectar Mail` → `flectar/mail`); для `uutils coreutils` официальный репозиторий `uutils/coreutils` проверен отдельно через GitHub API (★24 574, Rust, «Cross-platform Rust rewrite of the GNU coreutils»).
- Поиск не исчерпывающий: GitHub Search ограничивает выдачу и ранжирует по звёздам; проекты без описания/тем и с малой популярностью могут не попасть в топ. Совпадение имени не гарантирует, что это именно то приложение, которое подразумевал автор каталога. Статус «подтверждено» — основание для ручной проверки, а не автоматическое добавление в индекс пакетов; ни один из 286 кандидатов не добавлен в `catalog/packages.json`.

## Сводка

| Статус | Количество |
|---|---:|
| Подтверждено (`confirmed`) | 231 |
| Вероятно (`probable`) | 18 |
| Неоднозначно (`ambiguous`) | 29 |
| Не найдено (`not_found`) | 8 |
| **Всего** | **286** |

### По разделам каталога

| Раздел | Подтверждено | Вероятно | Неоднозначно | Не найдено | Всего |
|---|---:|---:|---:|---:|---:|
| Терминалы / SSH / shell | 19 | 1 | 2 | 2 | 24 |
| Сеть / прокси / диагностика | 15 | 0 | 0 | 0 | 15 |
| Мониторинг / диски / процессы | 10 | 1 | 1 | 1 | 13 |
| Загрузки | 6 | 1 | 2 | 0 | 9 |
| Git / DevOps / поиск кода | 20 | 1 | 1 | 0 | 22 |
| Редакторы / IDE | 5 | 0 | 0 | 0 | 5 |
| Браузеры / ссылки | 4 | 0 | 1 | 1 | 6 |
| Launchers / clipboard / desktop | 2 | 0 | 2 | 1 | 5 |
| Устройства / remote / input | 7 | 1 | 1 | 1 | 10 |
| Файлы / документы / CLI | 24 | 0 | 0 | 0 | 24 |
| Заметки / офис / продуктивность | 21 | 2 | 7 | 0 | 30 |
| Графика / мультимедиа | 30 | 4 | 3 | 0 | 37 |
| Коммуникации / cloud / database / finance / games | 22 | 1 | 3 | 0 | 26 |
| AI / ML / coding agents | 45 | 6 | 6 | 2 | 59 |
| Разработка | 1 | 0 | 0 | 0 | 1 |

## Подтверждённые

| Кандидат | Раздел | Репозиторий | Язык | ★ | Описание |
|---|---|---|---|---:|---|
| Warp | Терминалы / SSH / shell | [warpdotdev/warp](https://github.com/warpdotdev/warp) | Rust | 66453 | Warp is an agentic development environment, born out of the terminal. |
| McFly | Терминалы / SSH / shell | [cantino/mcfly](https://github.com/cantino/mcfly) | Rust | 7849 | Fly through your shell history. Great Scott! |
| tealdeer | Терминалы / SSH / shell | [tealdeer-rs/tealdeer](https://github.com/tealdeer-rs/tealdeer) | Rust | 6755 | A very fast implementation of tldr in Rust. |
| Pebrel | Терминалы / SSH / shell | [Kuddev/pebrel](https://github.com/Kuddev/pebrel) | Rust | 4177 | A fast, GPU-accelerated cross-platform terminal, SSH workspace, and native home for AI CLI workflows, written in Rust. |
| psmux | Терминалы / SSH / shell | [psmux/psmux](https://github.com/psmux/psmux) | PowerShell | 4031 | Tmux on Windows Powershell - tmux for PowerShell, Windows Terminal, cmd.exe. Includes psmux, pmux, and tmux commands. This is native High-Performance… |
| brush | Терминалы / SSH / shell | [reubeno/brush](https://github.com/reubeno/brush) | Rust | 2554 | 🐚bash/POSIX-compatible shell implemented in Rust 🦀 |
| Sheprd | Терминалы / SSH / shell | [sheprd-labs/sheprd](https://github.com/sheprd-labs/sheprd) | Rust | 2502 | Native client for Herdr on macOS, Linux, and Windows, built with Rust and GPUI. View terminal sessions, workspaces, Git worktrees, and agent activity… |
| tty7 | Терминалы / SSH / shell | [l0ng-ai/tty7](https://github.com/l0ng-ai/tty7) | Rust | 1631 | The terminal that outlives its window. Shells survive quitting the app, agents can drive other agents, and remote machines work the same way. Pure Ru… |
| OmnySSH | Терминалы / SSH / shell | [timhartmann7/omnyssh](https://github.com/timhartmann7/omnyssh) | Rust | 1382 | Fast, open-source SSH client and server manager for macOS, Windows and Linux. Desktop GUI and terminal TUI with a live metrics dashboard, tabbed term… |
| ShellRS | Терминалы / SSH / shell | [JeninSutradhar/ShellRS](https://github.com/JeninSutradhar/ShellRS) | Rust | 1 | ShellRS is a powerful shell implemented in Rust. It supports advance command execution, piping, redirection, and this enhanced shell properly handle … |
| Oryxis | Терминалы / SSH / shell | [wilsonglasser/oryxis](https://github.com/wilsonglasser/oryxis) | Rust | 561 | Rust SSH Client & Terminal Emulator with an encrypted vault, SFTP, port forwarding, cloud discovery, and P2P sync. Windows, macOS, Linux. |
| RSSH | Терминалы / SSH / shell | [rssh-org/rssh](https://github.com/rssh-org/rssh) | Rust | 546 | An SSH tool dedicated to addressing all pain points · (macOS/Windows/Linux/Android/iOS/ohos(mobile&pc)) |
| MyXterm | Терминалы / SSH / shell | [adramelech/MyXterm](https://github.com/adramelech/MyXterm) | Rust | 411 | Free, open-source SSH client and connection manager for macOS, Windows and Linux: SSH, SFTP, FTP, S3, RDP (also through a gateway and on several moni… |
| Hatoba | Терминалы / SSH / shell | [scarletkc/Hatoba](https://github.com/scarletkc/Hatoba) | Rust | 301 | Open-source desktop SSH client with an AI assistant and end-to-end encrypted sync through your own Cloudflare account or server |
| ThinkTerm | Терминалы / SSH / shell | [RoversX/ThinkTerm](https://github.com/RoversX/ThinkTerm) | Rust | 289 | A modern terminal with a built-in multiplexer: close it and your sessions keep running. Run shells and tons of AI agents across your machines, then p… |
| Reach | Терминалы / SSH / shell | [alexandrosnt/Reach](https://github.com/alexandrosnt/Reach) | Rust | 162 | A modern, cross-platform SSH client and remote server management tool. Tabbed terminals, SFTP file browser, port forwarding, system monitoring, AI as… |
| SwitchShuttle | Терминалы / SSH / shell | [s00d/switchshuttle](https://github.com/s00d/switchshuttle) | Rust | 125 | SwitchShuttle is a cross-platform system tray application that allows users to run predefined commands in various terminal applications. It supports … |
| tern | Терминалы / SSH / shell | [stencil-hq/tern](https://github.com/stencil-hq/tern) | Rust | 3417 | ⌥ Terminal with the workspace wired in. Built by Stencil Labs. |
| Trinidad Head | Терминалы / SSH / shell | [nicedreamzapp/trinidad-head](https://github.com/nicedreamzapp/trinidad-head) | Rust | 2 | A terminal written from scratch in Rust for Windows and macOS: glass windows with a neon glow, a color per window, and AI-agent friendly. |
| Clash Verge | Сеть / прокси / диагностика | [zzzgydi/clash-verge](https://github.com/zzzgydi/clash-verge) | TypeScript | 21782 | A Clash GUI based on tauri. Supports Windows, macOS and Linux. |
| RustNet | Сеть / прокси / диагностика | [domcyrus/rustnet](https://github.com/domcyrus/rustnet) | Rust | 5991 | See which apps are talking to the internet, where your traffic goes, and when connections break, all from your terminal. |
| simple-http-server | Сеть / прокси / диагностика | [TheWaWaR/simple-http-server](https://github.com/TheWaWaR/simple-http-server) | Rust | 3483 | Simple http server in Rust (Windows/Mac/Linux) |
| kftray | Сеть / прокси / диагностика | [hcavarsan/kftray](https://github.com/hcavarsan/kftray) | Rust | 1583 | kubectl port-forward manager and reverse tunnel (ngrok-like) for exposing local services publicly, with TLS termination, HTTP traffic inspection, UDP… |
| Nostr VPN | Сеть / прокси / диагностика | [mmalmi/nostr-vpn](https://github.com/mmalmi/nostr-vpn) | Rust | 1296 | Open-source Tailscale alternative and private mesh VPN for humans and agents. Local keys, signed enrollment, no provider account or control server. |
| SiteOne Crawler | Сеть / прокси / диагностика | [janreges/siteone-crawler](https://github.com/janreges/siteone-crawler) | Rust | 1071 | SiteOne Crawler is a cross-platform website crawler and analyzer for SEO, security, accessibility, and performance optimization—ideal for developers,… |
| Zephyr | Сеть / прокси / диагностика | [Juwan-Hwang/Zephyr](https://github.com/Juwan-Hwang/Zephyr) | JavaScript | 761 | Zephyr: A modern, lightweight, and secure Mihomo / Clash Meta GUI client built with Tauri and Rust. |
| http | Сеть / прокси / диагностика | [thecoshman/http](https://github.com/thecoshman/http) | Rust | 495 | Host These Things Please - a basic http server for hosting a folder fast and simply |
| Crossbow | Сеть / прокси / диагностика | [Richard-Zhang1019/Crossbow](https://github.com/Richard-Zhang1019/Crossbow) | Rust | 294 | Proxy Client |
| Tunnet | Сеть / прокси / диагностика | [shafreeck/Tunnet](https://github.com/shafreeck/Tunnet) | TypeScript | 43 | A modern, cross-platform proxy client based on Tauri and sing-box. |
| sping | Сеть / прокси / диагностика | [LambdaBytes/sping](https://github.com/LambdaBytes/sping) | Rust | 231 | A modern, cross-platform ping with real-time diagnostics, network context, quality scoring, and multi-target monitoring. |
| Whilo Trace | Сеть / прокси / диагностика | [Whilo-Labs/whilo-trace](https://github.com/Whilo-Labs/whilo-trace) | Rust | 186 | Open-source alternative to PingPlotter and WinMTR: per-hop packet loss and latency for several hosts at once, live timelines, 30 days of history or m… |
| Clash of Rust | Сеть / прокси / диагностика | [Fu021/Clash-of-Rust](https://github.com/Fu021/Clash-of-Rust) | Rust | 180 | 原生界面的 mihomo 代理客户端（Rust + Slint），支持 Windows、macOS、Linux 和 Android。关窗即释放界面内存，支持应用分流与网络检测 \| Native mihomo proxy client for Windows, macOS, Linux and A… |
| MoonProxy Desktop | Сеть / прокси / диагностика | [MoonProxyHQ/moonproxy-desktop](https://github.com/MoonProxyHQ/moonproxy-desktop) | Vue | 72 | MoonProxy Desktop - Cross-platform FRP desktop client (frpc GUI) for macOS and Windows. NAT traversal / intranet penetration made simple. Open-source… |
| unifly | Сеть / прокси / диагностика | [hyperb1iss/unifly](https://github.com/hyperb1iss/unifly) | Rust | 293 | 🌐 UniFi network management CLI and TUI for humans and agents |
| NeoHtop | Мониторинг / диски / процессы | [Abdenasser/neohtop](https://github.com/Abdenasser/neohtop) | Svelte | 9662 | 💪🏻 Blazing-fast system monitoring for your desktop (built with Rust, Tauri & Svelte) |
| disktree | Мониторинг / диски / процессы | [tobi/disktree](https://github.com/tobi/disktree) | Rust | 4670 | A treemap for finding and removing what fills your disk, for Omarchy. Rust + GPUI. |
| pik | Мониторинг / диски / процессы | [jacek-kurlit/pik](https://github.com/jacek-kurlit/pik) | Rust | 595 | Process Interactive Kill |
| diskwatch | Мониторинг / диски / процессы | [matthart1983/diskwatch](https://github.com/matthart1983/diskwatch) | Rust | 586 | Read-only disk diagnostics in your terminal. Inspect activity, capacity, health and busy files. |
| ddh | Мониторинг / диски / процессы | [darakian/ddh](https://github.com/darakian/ddh) | Rust | 495 | A fast duplicate file finder |
| Orbit | Мониторинг / диски / процессы | [chaseruskin/orbit](https://github.com/chaseruskin/orbit) | Rust | 71 | Package manager and build system for VHDL, Verilog, and SystemVerilog |
| rigtop | Мониторинг / диски / процессы | [akivajp/rigtop](https://github.com/akivajp/rigtop) | Rust | 75 | System monitor for workstations, laptops and NAS — terminal UI and native GUI, many hosts over SSH. A btop alternative. |
| SSD Sentinel | Мониторинг / диски / процессы | [yuefdev/ssd-sentinel](https://github.com/yuefdev/ssd-sentinel) | Rust | 76 | Free, open-source SSD & HDD health monitoring, SMART diagnostics, disk benchmarking and NTFS file recovery for Windows. An alternative to CrystalDisk… |
| cleaner | Мониторинг / диски / процессы | [vyrti/cleaner](https://github.com/vyrti/cleaner) | Rust | 60 | Fastest disk space usage analyzer / cleaner like ncdu for Windows, Mac, Linux, Freebsd x64 and ARM |
| Ebb | Мониторинг / диски / процессы | [ege-arhan/ebb](https://github.com/ege-arhan/ebb) | Rust | 12 | Open-source disk cleaner for macOS, Windows & Linux. Free space without deleting (clones, compression), safe cleanups with undo, honest speed-up, and… |
| OmniGet | Загрузки | [tonhowtf/omniget](https://github.com/tonhowtf/omniget) | Rust | 15124 | The original OmniGet. Free downloader for YouTube, music and the courses you bought (Hotmart, Udemy, Kiwify), and a local MCP server so Claude Code, … |
| FluxDown | Загрузки | [zerx-lab/FluxDown](https://github.com/zerx-lab/FluxDown) | Rust | 6889 | Rust 驱动的多协议下载管理器，支持 HTTP/FTP/BitTorrent 磁力链接及 HLS/DASH 流媒体，智能多线程加速与浏览器无缝集成。精美界面，极致性能，永久免费，零广告。 |
| Giga Grabber | Загрузки | [chanderlud/giga-grabber](https://github.com/chanderlud/giga-grabber) | Rust | 186 | A very fast and relatively stable Mega downloader |
| Risuko | Загрузки | [YueMiyuki/Risuko](https://github.com/YueMiyuki/Risuko) | Rust | 141 | A full-featured download manager. |
| MossDL | Загрузки | [alecvs3/MossDL](https://github.com/alecvs3/MossDL) | Python | 200 | Download anything, from anywhere, at full speed. #1 benchmarked open-source Rust download manager (87+ file hosts, 3,000+ yt-dlp/gallery-dl sites, pu… |
| Multron Download Manager | Загрузки | [Multron-Community/Multron-Download-Manager](https://github.com/Multron-Community/Multron-Download-Manager) | Rust | 129 | Free, open-source download manager and IDM alternative for Windows, macOS and Linux. Multi-connection downloads, YouTube and video downloads (yt-dlp)… |
| delta | Git / DevOps / поиск кода | [dandavison/delta](https://github.com/dandavison/delta) | Rust | 33180 | An interface for git, diff, blame, grep/ripgrep, and local code review |
| git-cliff | Git / DevOps / поиск кода | [orhun/git-cliff](https://github.com/orhun/git-cliff) | Rust | 12520 | A highly customizable Changelog Generator that follows Conventional Commit specifications ⛰️ |
| onefetch | Git / DevOps / поиск кода | [o2sh/onefetch](https://github.com/o2sh/onefetch) | Rust | 12128 | Command-line Git information tool |
| prek | Git / DevOps / поиск кода | [j178/prek](https://github.com/j178/prek) | Rust | 8999 | ⚡ A fast Git hook manager written in Rust, designed as a drop-in alternative to pre-commit, reimagined. |
| gitlogue | Git / DevOps / поиск кода | [unhappychoice/gitlogue](https://github.com/unhappychoice/gitlogue) | Rust | 5326 | A cinematic Git commit replay tool for the terminal, turning your Git history into a living, animated story. |
| tuicr | Git / DevOps / поиск кода | [agavra/tuicr](https://github.com/agavra/tuicr) | Rust | 3841 | a code review TUI with vim keybindings |
| oxker | Git / DevOps / поиск кода | [mrjackwills/oxker](https://github.com/mrjackwills/oxker) | Rust | 2112 | A simple tui to view & control docker containers |
| scooter | Git / DevOps / поиск кода | [thomasschafer/scooter](https://github.com/thomasschafer/scooter) | Rust | 1315 | Interactive find-and-replace in the terminal |
| JET.Pilot | Git / DevOps / поиск кода | [unxsist/jet-pilot](https://github.com/unxsist/jet-pilot) | TypeScript | 675 | A beautiful, native Kubernetes desktop client. Every cluster and cloud account in one place. Free and open source, no account, no telemetry. |
| gfold | Git / DevOps / поиск кода | [nickgerace/gfold](https://github.com/nickgerace/gfold) | Rust | 405 | CLI tool to help keep track of your Git repositories, written in Rust |
| glab-tui | Git / DevOps / поиск кода | [rcieri/glab-tui](https://github.com/rcieri/glab-tui) | Rust | 329 | A terminal user interface (TUI) for GitLab/GitHub, built on top of glab/gh. Browse issues, merge requests, pipelines, runners, and releases without l… |
| GitDesktop | Git / DevOps / поиск кода | [theBGuy/GitDesktop](https://github.com/theBGuy/GitDesktop) | TypeScript | 273 | AI-native, keyboard-first Git desktop client combining GitHub Desktop's ease with advanced Git, PR, issue, discussion, Actions, and notification mana… |
| deadbranch | Git / DevOps / поиск кода | [armgabrielyan/deadbranch](https://github.com/armgabrielyan/deadbranch) | Rust | 238 | Clean up stale git branches safely. |
| Git Agent | Git / DevOps / поиск кода | [adoin/git-Agent](https://github.com/adoin/git-Agent) | Rust | 204 |  |
| gitwig | Git / DevOps / поиск кода | [tareqmy/gitwig](https://github.com/tareqmy/gitwig) | Rust | 95 | Fast, keyboard-driven multi-repo Terminal Git UI (TUI) built in Rust — a SourceTree and lazygit alternative |
| Dofigen | Git / DevOps / поиск кода | [lenra-io/dofigen](https://github.com/lenra-io/dofigen) | Rust | 85 | Dofigen is a Dockerfile generator using a simplified description in YAML or JSON format |
| Reflex | Git / DevOps / поиск кода | [reflex-search/reflex](https://github.com/reflex-search/reflex) | Rust | 83 | Reflex - The instant, code-aware local search engine. |
| EasyAlias | Git / DevOps / поиск кода | [hannesgnann-hub/easyalias](https://github.com/hannesgnann-hub/easyalias) | Rust | 36 | Automate repetitive terminal workflows with a GUI, global hotkeys and scheduling and manage aliases |
| StoneSVN | Git / DevOps / поиск кода | [firzen/StoneSVN](https://github.com/firzen/StoneSVN) | Rust | 24 | Our goal is to build the most intuitive SVN client for macOS. Review diffs, stash individual changes, and choose exactly what to commit. Open source … |
| GitScry | Git / DevOps / поиск кода | [WodenJay/GitScry](https://github.com/WodenJay/GitScry) | Rust | 10 | Local Git history intelligence for developers and coding agents — find precedents, explain code, trace regressions, and discover related tests. |
| OpenIDEA | Редакторы / IDE | [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea) | TypeScript | 17361 | Open-source IDE with a workspace for running coding agents in parallel. Code intelligence, debugger, Git, database and HTTP clients for 60+ languages… |
| Edit | Редакторы / IDE | [microsoft/edit](https://github.com/microsoft/edit) | Rust | 14948 | We all edit. |
| SideX | Редакторы / IDE | [Sidenai/sidex](https://github.com/Sidenai/sidex) | TypeScript | 3277 | VS Code rebuilt on Tauri. Same architecture, 96% smaller. Made by Kendall Booker |
| kibi | Редакторы / IDE | [ilai-deutel/kibi](https://github.com/ilai-deutel/kibi) | Rust | 1975 | A text editor in ≤1024 lines of code, written in Rust |
| Athas | Редакторы / IDE | [athasdev/athas](https://github.com/athasdev/athas) | Rust | 3377 | A lightweight, cross-platform code editor, written in Rust and drawn by the GPU with GPUI, with Git support, AI agents, vim keybindings. |
| Servo | Браузеры / ссылки | [servo/servo](https://github.com/servo/servo) | Rust | 39217 | Servo aims to empower developers with a lightweight, high-performance alternative for embedding web technologies in applications. |
| servo-fetch | Браузеры / ссылки | [konippi/servo-fetch](https://github.com/konippi/servo-fetch) | Rust | 172 | A self-contained browser engine that fetches, renders, and extracts web content as Markdown, JSON, or screenshots — no Chromium, no API key, no setup. |
| Tarn | Браузеры / ссылки | [x7/tarn](https://github.com/x7/tarn) | Rust | 0 | A web browser with its own engine in Rust, built to use little memory. Per-tab memory limits, sandboxed sites, WebAssembly, WebGL and video. A Wikipe… |
| MDowser | Браузеры / ссылки | [MDowser/MDowser](https://github.com/MDowser/MDowser) | Rust | 5 | 🌐 MDowser: The Markdown Browser. 🔐 The Markdown web, rendered natively. 🚀 A fast, lightweight, cross-platform browser for https and local Markdown… |
| RustCast | Launchers / clipboard / desktop | [MystikoLab/rustcast](https://github.com/MystikoLab/rustcast) | Rust | 1125 | An open source alternative to raycast, in rust!! (retired) |
| smabar | Launchers / clipboard / desktop | [PleasePrompto/smabar](https://github.com/PleasePrompto/smabar) | Rust | 72 | Your app dock. Extendable with your own plugins. Linux, Windows, macOS (beta). |
| OBDium | Устройства / remote / input | [provrb/obdium](https://github.com/provrb/obdium) | Rust | 593 | OBDium. The free, open-source on-board diagnostics software. Where silence falls, truth rises. |
| kbt | Устройства / remote / input | [bloznelis/kbt](https://github.com/bloznelis/kbt) | Rust | 389 | Keyboard tester in terminal |
| Glass | Устройства / remote / input | [Ntarasiuk/glass](https://github.com/Ntarasiuk/glass) | Rust | 347 | Low-latency remote desktop for macOS, Windows and Linux. Control your computer from an iPad or any browser with ~20 ms delay. Free, open source, no a… |
| ComChan | Устройства / remote / input | [Vaishnav-Sabari-Girish/ComChan](https://github.com/Vaishnav-Sabari-Girish/ComChan) | Rust | 181 | A Blazingly Fast Minimal Serial Monitor with serial plottter TUI and more |
| YAKC | Устройства / remote / input | [iammodev/YAKC](https://github.com/iammodev/YAKC) | Rust | 132 | Yet Another Key Caster — a fast, native, cross-platform key & mouse click visualizer for streamers, presenters and developers. Built with Rust + Taur… |
| MagicInput | Устройства / remote / input | [betoxf/Magicinput](https://github.com/betoxf/Magicinput) | Rust | 39 | Share a keyboard, mouse and clipboard between two Macs or a Mac and a Windows PC over your local network. No account or internet connection required.… |
| Clickless | Устройства / remote / input | [smresponsibilities/clickless](https://github.com/smresponsibilities/clickless) | Rust | 4 | Keyboard-driven pointer navigation tool in Rust using on-screen target grids and system hooks for mouseless cursor control |
| uutils coreutils | Файлы / документы / CLI | [uutils/coreutils](https://github.com/uutils/coreutils) | Rust | 24574 | Cross-platform Rust rewrite of the GNU coreutils |
| lsd | Файлы / документы / CLI | [lsd-rs/lsd](https://github.com/lsd-rs/lsd) | Rust | 16422 | The next gen ls command |
| hexyl | Файлы / документы / CLI | [sharkdp/hexyl](https://github.com/sharkdp/hexyl) | Rust | 10425 | A command-line hex viewer |
| tailspin | Файлы / документы / CLI | [bensadeh/tailspin](https://github.com/bensadeh/tailspin) | Rust | 8134 | 🌀 A log file highlighter |
| Lap | Файлы / документы / CLI | [julyx10/lap](https://github.com/julyx10/lap) | Rust | 4936 | An offline-first photo manager for large local libraries |
| mcat | Файлы / документы / CLI | [Skardyy/mcat](https://github.com/Skardyy/mcat) | Rust | 1523 | Terminal image, video, PDF, and Markdown viewer |
| Chipmunk | Файлы / документы / CLI | [esrlabs/chipmunk](https://github.com/esrlabs/chipmunk) | Rust | 880 | log analysis tool |
| fuc | Файлы / документы / CLI | [SUPERCILEX/fuc](https://github.com/SUPERCILEX/fuc) | Rust | 541 | Modern, performance focused unix commands |
| crabz | Файлы / документы / CLI | [sstadick/crabz](https://github.com/sstadick/crabz) | Rust | 375 | Like pigz, but rust |
| qrtool | Файлы / документы / CLI | [sorairolake/qrtool](https://github.com/sorairolake/qrtool) | Rust | 302 | A command-line utility for encoding and decoding QR code |
| flipfile | Файлы / документы / CLI | [wcksnrdn/flipfile](https://github.com/wcksnrdn/flipfile) | Rust | 155 | flipfile lives on your desktop as a single glass circle. Drag files onto it, a ring of formats opens around it, and you drop on the one you want. The… |
| Panoply | Файлы / документы / CLI | [anzal1/panoply](https://github.com/anzal1/panoply) | Rust | 36 | Every file tool in one open-source app. PDF, image, video, audio, OCR and ID photos, on your device, offline, with nothing uploaded. |
| grex | Файлы / документы / CLI | [pemistahl/grex](https://github.com/pemistahl/grex) | Rust | 8330 | A command-line tool and Rust library with Python bindings for generating regular expressions from user-provided test cases |
| skim | Файлы / документы / CLI | [skim-rs/skim](https://github.com/skim-rs/skim) | Rust | 7054 | Fuzzy Finder in rust! |
| pastel | Файлы / документы / CLI | [sharkdp/pastel](https://github.com/sharkdp/pastel) | Rust | 6685 | A command-line tool to generate, analyze, convert and manipulate colors |
| television | Файлы / документы / CLI | [alexpasmantier/television](https://github.com/alexpasmantier/television) | Rust | 6491 | A very fast, portable and hackable fuzzy finder. |
| jnv | Файлы / документы / CLI | [ynqa/jnv](https://github.com/ynqa/jnv) | Rust | 6149 | Interactive JSON filter using jq |
| mq | Файлы / документы / CLI | [harehare/mq](https://github.com/harehare/mq) | Rust | 1104 | A jq-like Markdown query language for command-line processing |
| sig | Файлы / документы / CLI | [ynqa/sig](https://github.com/ynqa/sig) | Rust | 774 | Interactive grep (for streaming) |
| hck | Файлы / документы / CLI | [sstadick/hck](https://github.com/sstadick/hck) | Rust | 749 | A sharp cut(1) clone. |
| jsongrep | Файлы / документы / CLI | [micahkepe/jsongrep](https://github.com/micahkepe/jsongrep) | Rust | 678 | A path query language for JSON, YAML, TOML, and other serialization formats. |
| rust-parallel | Файлы / документы / CLI | [aaronriekenberg/rust-parallel](https://github.com/aaronriekenberg/rust-parallel) | Rust | 327 | Fast command line app in rust/tokio to run commands in parallel. Similar interface to GNU parallel or xargs plus useful features. Listed in Awesome R… |
| rgx | Файлы / документы / CLI | [brevity1swos/rgx](https://github.com/brevity1swos/rgx) | Rust | 263 | regex101 for the terminal — real-time matching, 3 engines, capture groups, replace mode, syntax highlighting, plain-English explanations, undo/redo, … |
| logu | Файлы / документы / CLI | [ynqa/logu](https://github.com/ynqa/logu) | Rust | 125 | Extract patterns from unstructured log messages |
| Flectar Mail | Заметки / офис / продуктивность | [flectar/mail](https://github.com/flectar/mail) | Rust | 5706 | Built from the ground up for speed. Flectar Mail delivers native performance, instant startup, and about 20 MB of private memory at idle. |
| DayApp | Заметки / офис / продуктивность | [faraz-35/dayapp](https://github.com/faraz-35/dayapp) | TypeScript | 8 | A hyper-minimal tasks, notes and goals superapp for macOS, Windows and Linux |
| Ferrite | Заметки / офис / продуктивность | [OlaProeis/Ferrite](https://github.com/OlaProeis/Ferrite) | Rust | 1995 | A fast, lightweight text editor for Markdown, JSON, YAML, and TOML files. Built with Rust and egui for a native, responsive experience. |
| SoloMD | Заметки / офис / продуктивность | [zhitongblog/solomd](https://github.com/zhitongblog/solomd) | TypeScript | 2037 | Free open-source Typora & Obsidian alternative (~15 MB, Tauri/Rust). Pure WYSIWYG, whole-note mindmap, tldraw/Excalidraw whiteboards, 5-platform E2EE… |
| Velotype | Заметки / офис / продуктивность | [manyougz/velotype](https://github.com/manyougz/velotype) | Rust | 694 | Write at the speed of thought – Velotype is a high-performance native Markdown editor built with Rust and GPUI.⚡ |
| rucola | Заметки / офис / продуктивность | [Linus-Mussmaecher/rucola](https://github.com/Linus-Mussmaecher/rucola) | Rust | 554 | Terminal-based markdown note manager. |
| Knovum | Заметки / офис / продуктивность | [madebyzan/knovum](https://github.com/madebyzan/knovum) | Rust | 243 | A local-first AI knowledge workspace that turns scattered notes, PDFs and recordings into connected knowledge, cited answers and finished work. |
| Tingo | Заметки / офис / продуктивность | [tancheng33/tingo](https://github.com/tancheng33/tingo) | Rust | 65 | Tingo 听过 · 开源 AI 会议纪要（Mac / Windows）。本地录音转文字，区分说话人，录音不上传。用 Ollama 离线生成会议纪要和待办，点时间戳回听会议记录。附语音转文字实测、说话人识别教程、免费会议纪要软件选型和飞书妙记开源替代指南。Open-source AI meetin… |
| Tisty | Заметки / офис / продуктивность | [rgment-dev/Tisty](https://github.com/rgment-dev/Tisty) | Rust | 34 | 🦫 Shared working memory for you and your AI agent: Markdown notes, documents and tasks on your disk, for Windows and macOS. It works without an agen… |
| Backtickle | Заметки / офис / продуктивность | [masud90/backtickle](https://github.com/masud90/backtickle) | TypeScript | 18 | Free, open-source Markdown editor and viewer for macOS, Windows and Linux. GitHub, Obsidian, Pandoc and Quarto flavors, math, Mermaid, PDF and Word e… |
| Rewrite | Заметки / офис / продуктивность | [SamratDuttaOfficial/Rewrite](https://github.com/SamratDuttaOfficial/Rewrite) | Rust | 15 | Rewrite any text. Edit any document. Make AI drafts read as human, fix grammar, and edit Word, LaTeX and PDF files. Free, with no account and no word… |
| OpenECraft | Заметки / офис / продуктивность | [nilres/OpenECraft](https://github.com/nilres/OpenECraft) | Rust | 275 | Open source electrical CAE editor in Rust: schematics, reports and panel layout in 3D, for desktop and web |
| tuxedo | Заметки / офис / продуктивность | [webstonehq/tuxedo](https://github.com/webstonehq/tuxedo) | Rust | 1931 | A fast, keyboard-driven terminal UI for todo.txt. |
| CookCLI | Заметки / офис / продуктивность | [cooklang/cookcli](https://github.com/cooklang/cookcli) | Rust | 1480 | Recipe Management CLI + embedded web-server in one binary |
| Woxi | Заметки / офис / продуктивность | [ad-si/Woxi](https://github.com/ad-si/Woxi) | Rust | 1021 | Wolfram Language / Mathematica reimplementation in Rust (Wolfram oxidized) |
| MyAgents | Заметки / офис / продуктивность | [hAcKlyc/MyAgents](https://github.com/hAcKlyc/MyAgents) | TypeScript | 611 | Local-first personal AI assistant workbench & autonomous task system (Apache-2.0, Tauri 2). Zero-token conditional tasks, Claude/Codex/Antigravity/De… |
| Mirador | Заметки / офис / продуктивность | [jchultarsky/mirador](https://github.com/jchultarsky/mirador) | Rust | 336 | An opinionated personal dashboard for your terminal — world clocks, calendar and agenda, weather, tasks, notes, markets and live system metrics in a … |
| rust_kanban | Заметки / офис / продуктивность | [yashs662/rust_kanban](https://github.com/yashs662/rust_kanban) | Rust | 272 | A kanban board for the terminal built with ❤️ in Rust |
| LokalBot | Заметки / офис / продуктивность | [stevyhacker/LokalBot](https://github.com/stevyhacker/LokalBot) | Swift | 157 | Local-first AI meeting notes, screen recall, dictation, autocomplete, and read-only MCP for macOS, Windows, Linux, iOS, and Android. Free and open so… |
| ClickPulse | Заметки / офис / продуктивность | [endNone/ClickPulse](https://github.com/endNone/ClickPulse) | Rust | 46 | Track your keyboard and mouse activity, visualize your daily productivity. |
| RestGuard | Заметки / офис / продуктивность | [HansTanzi/RestGuard](https://github.com/HansTanzi/RestGuard) | Rust | 8 | Open-source break reminder for Windows, macOS & Linux that actually makes you rest. Enforced breaks, skip during meeting, 4 MB. A Stretchly / Workrav… |
| PhotoCraft | Графика / мультимедиа | [storytold/photocraft](https://github.com/storytold/photocraft) | Rust | 86347 | PhotoCraft: An open-source photo editor written from scratch in pure Rust |
| ArtCraft | Графика / мультимедиа | [storytold/artcraft](https://github.com/storytold/artcraft) | Rust | 44404 | ArtCraft is an intentional crafting engine for artists, designers, and filmmakers |
| LightCraft | Графика / мультимедиа | [storytold/lightcraft](https://github.com/storytold/lightcraft) | Rust | 17348 | LightCraft: An open-source non-destructive photo editor written from scratch in pure Rust |
| VectorCraft | Графика / мультимедиа | [storytold/vectorcraft](https://github.com/storytold/vectorcraft) | Rust | 12802 | VectorCraft: An open-source vector art tool written from scratch in pure Rust |
| EffectCraft | Графика / мультимедиа | [storytold/effectcraft](https://github.com/storytold/effectcraft) | Rust | 10236 | EffectCraft: An open-source motion graphics and compositing tool written from scratch in pure Rust |
| CADCraft | Графика / мультимедиа | [storytold/cadcraft](https://github.com/storytold/cadcraft) | Rust | 9356 | CADCraft: computer-aided design and drafting — an open-source, clean-room CAD application in pure Rust |
| RAWmakase | Графика / мультимедиа | [pch/rawmakase](https://github.com/pch/rawmakase) | Rust | 1877 | 📸 Free and fast RAW photo editor for Linux, macOS, and Windows. |
| AutoShade | Графика / мультимедиа | [skymanbp/autoshade](https://github.com/skymanbp/autoshade) | Rust | 995 | AI-assisted RAW photo developer. |
| Darkly | Графика / мультимедиа | [darkly-art/darkly](https://github.com/darkly-art/darkly) | Rust | 432 | Forbidden Editor for Artists 😈 |
| Papercraft | Графика / мультимедиа | [Alyx-Labs/papercraft](https://github.com/Alyx-Labs/papercraft) | Rust | 94 | A native notebook and handwriting studio built in pure Rust — pressure-aware ink, PDF annotation, WebAssembly support, and optional self-hosted sync. |
| Fotollection | Графика / мультимедиа | [hoangphi01/fotollection](https://github.com/hoangphi01/fotollection) | Rust | 10 | Free, offline app to cull a trip's photos and print them: best shots, retro date stamp, Lightroom presets and LUTs, print-size crops. Rust core. macO… |
| Nuclear | Графика / мультимедиа | [nukeop/nuclear](https://github.com/nukeop/nuclear) | TypeScript | 19232 | Streaming music player that finds free music for you |
| Spotifast | Графика / мультимедиа | [crmne/spotifast](https://github.com/crmne/spotifast) | Rust | 12759 | Spotify, native and fast. One lightweight Rust app for your whole library, local playback, and Spotify Connect on Linux, macOS, and Windows. |
| spotify-player | Графика / мультимедиа | [aome510/spotify-player](https://github.com/aome510/spotify-player) | Rust | 7377 | A Spotify player in the terminal with full feature parity |
| ncspot | Графика / мультимедиа | [hrkfdn/ncspot](https://github.com/hrkfdn/ncspot) | Rust | 6834 | Cross-platform ncurses Spotify client written in Rust, inspired by ncmpc and the likes. |
| ytm-rs | Графика / мультимедиа | [TamBTDev/ytm-rs](https://github.com/TamBTDev/ytm-rs) | Rust | 1 | Native YouTube Music & SoundCloud desktop client in Rust |
| Polaris | Графика / мультимедиа | [agersant/polaris](https://github.com/agersant/polaris) | Rust | 2759 | Polaris is a music streaming application, designed to let you enjoy your music collection from any computer or mobile device. |
| Limusic | Графика / мультимедиа | [SimoHypers/limusic](https://github.com/SimoHypers/limusic) | Rust | 2634 | Feature rich, native desktop, YouTube Music client. |
| termusic | Графика / мультимедиа | [tramhao/termusic](https://github.com/tramhao/termusic) | Rust | 2282 | Music Player TUI written in Rust |
| spotatui | Графика / мультимедиа | [LargeModGames/spotatui](https://github.com/LargeModGames/spotatui) | Rust | 1951 | Open-source music player for the desktop and the terminal. Spotify with one sign-in and no developer app, plus YouTube, local files, Subsonic/Navidro… |
| PinePods | Графика / мультимедиа | [madeofpendletonwool/PinePods](https://github.com/madeofpendletonwool/PinePods) | Rust | 1159 | Pinepods is a complete podcast management system that allows you to play, download, and keep track of podcasts you enjoy. All self hosted and enjoyed… |
| AudioScript | Графика / мультимедиа | [niyongsheng/AudioScript](https://github.com/niyongsheng/AudioScript) | Rust | 550 | [讯飞同传]免费平替——离线实时翻译转写与双语悬浮字幕：监听麦克风、应用、系统音频，国际会议、外语播客、游戏语音、生肉影视实时字幕；转写支持离线人声分离、声纹与术语字典。Offline real-time transcription, floating subtitles, and a local… |
| SpeakoFlow | Графика / мультимедиа | [AbhishekBarali/SpeakoFlow](https://github.com/AbhishekBarali/SpeakoFlow) | Rust | 433 | Free, open-source offline voice dictation for Windows, macOS, and Linux. A Wispr Flow alternative with an AI assistant that can read your screen on r… |
| Azzurro | Графика / мультимедиа | [jzbz/azzurro](https://github.com/jzbz/azzurro) | Rust | 331 | An open-source controller for BluOS players — Bluesound, NAD and PSB — for Linux, macOS and Windows |
| vidmerger | Графика / мультимедиа | [tgotwig/vidmerger](https://github.com/tgotwig/vidmerger) | Rust | 155 | 📼 Merge video & audio files via CLI |
| Frame Player | Графика / мультимедиа | [frameplayer/frame-player](https://github.com/frameplayer/frame-player) | TypeScript | 162 | A video player for Windows and macOS built on Tauri 2 and libmpv: local files, links, torrent streaming with a built-in catalog, casting to Chromecas… |
| streamtop | Графика / мультимедиа | [Jorji49/streamtop](https://github.com/Jorji49/streamtop) | Rust | 137 | Terminal monitor for live HLS, DASH, and IPTV streams. Wire probes, TR 101 290, SCTE-35, Prometheus and OpenTelemetry metrics. Rust CLI and TUI. |
| tubetui | Графика / мультимедиа | [polblancoo/tubetui](https://github.com/polblancoo/tubetui) | Rust | 121 | YouTube, your local videos & music and P2P (eD2k) downloads in the terminal (Rust + ratatui + mpv): tabs, video embedded in kitty, subscriptions, pla… |
| Miniter | Графика / мультимедиа | [mlm-games/Miniter](https://github.com/mlm-games/Miniter) | Rust | 103 | An easy-to-use non-linear video editor for clip concatination and trimming (web will be slower, but does export) |
| Zenith | Графика / мультимедиа | [bvaisvil/zenith](https://github.com/bvaisvil/zenith) | Rust | 3080 | Zenith - sort of like top or htop but with zoom-able charts, CPU, GPU, network, and disk usage |
| Turso | Коммуникации / cloud / database / finance / games | [tursodatabase/turso](https://github.com/tursodatabase/turso) | Rust | 25722 | A SQL database in Rust: SQLite-compatible, now also speaking Postgres (experimental). The LLVM of databases. |
| Locus | Коммуникации / cloud / database / finance / games | [sao-coding/locus](https://github.com/sao-coding/locus) | Rust | 411 | A fast, smooth database client for Windows. Built with Rust and GPUI. |
| scythe | Коммуникации / cloud / database / finance / games | [Goldziher/scythe](https://github.com/Goldziher/scythe) | Rust | 76 | SQL as a first-class language: formatting, linting, security auditing and pre-commit hooks for your .sql files, plus type-safe code generation for 10… |
| DBine | Коммуникации / cloud / database / finance / games | [addlayer-io/dbine](https://github.com/addlayer-io/dbine) | Rust | 72 | DBine database manager: a free desktop app for 140+ SQL, NoSQL and vector databases and cloud services, with notebooks, schema & data compare, cross-… |
| tickrs | Коммуникации / cloud / database / finance / games | [tarkah/tickrs](https://github.com/tarkah/tickrs) | Rust | 1719 | Realtime ticker data in your terminal 📈 |
| Longbridge Terminal | Коммуникации / cloud / database / finance / games | [longbridge/longbridge-terminal](https://github.com/longbridge/longbridge-terminal) | Rust | 1095 | AI-native CLI for the Longbridge trading platform with real-time market data, portfolio, and trading... |
| alphai | Коммуникации / cloud / database / finance / games | [makeev/alphai-tui](https://github.com/makeev/alphai-tui) | Rust | 118 | Open-source, Bloomberg-style stock dashboard for the terminal: live quotes and candlestick charts next to AI-scored news, SEC Form 4 insider filings … |
| MythManDay | Коммуникации / cloud / database / finance / games | [ljl8086/mythmanday](https://github.com/ljl8086/mythmanday) | Rust | 15 | 🧙‍♂️ 独立开发者与顾问的商业对账神器：终结月末手搓 Excel 噩梦，开会扯皮/Git成果自动变凭据，内置削峰填谷等4大合同引擎。Local-first timesheet & smart contract billing platform for devs. Turn parallel w… |
| Arnis | Коммуникации / cloud / database / finance / games | [louis-e/arnis](https://github.com/louis-e/arnis) | Rust | 19226 | Generate any location from the real world in Minecraft with a high level of detail. |
| GitType | Коммуникации / cloud / database / finance / games | [unhappychoice/gittype](https://github.com/unhappychoice/gittype) | Rust | 1696 | A CLI code-typing game that turns your source code into typing challenges |
| Zemeroth | Коммуникации / cloud / database / finance / games | [ozkriff/zemeroth](https://github.com/ozkriff/zemeroth) | Rust | 1464 | 😠⚔️😈 A minimalistic 2D turn-based tactical game in Rust |
| ferium | Коммуникации / cloud / database / finance / games | [gorilla-devs/ferium](https://github.com/gorilla-devs/ferium) | Rust | 1448 | Fast and multi-source CLI program for managing Minecraft mods and modpacks from Modrinth, CurseForge, and GitHub Releases |
| doukutsu-rs | Коммуникации / cloud / database / finance / games | [doukutsu-rs/doukutsu-rs](https://github.com/doukutsu-rs/doukutsu-rs) | Rust | 1342 | A faithful and open-source remake of Cave Story's engine written in Rust |
| chess-tui | Коммуникации / cloud / database / finance / games | [thomas-mauran/chess-tui](https://github.com/thomas-mauran/chess-tui) | Rust | 1247 | Play chess in any terminal. Rust TUI, Stockfish, Lichess. |
| tetro-tui | Коммуникации / cloud / database / finance / games | [Strophox/tetro-tui](https://github.com/Strophox/tetro-tui) | Rust | 773 | Terminal-based but modern tetromino-stacking game that is customizable and cross-platform |
| Heronite | Коммуникации / cloud / database / finance / games | [RafaelGoulartB/Heronite](https://github.com/RafaelGoulartB/Heronite) | Rust | 807 | Fast, Beautiful game launcher for Windows and Linux, built in Rust. Steam, Epic, GOG and emulators in one library |
| Rusted Ruins | Коммуникации / cloud / database / finance / games | [garkimasera/rusted-ruins](https://github.com/garkimasera/rusted-ruins) | Rust | 564 | Extensible open world rogue like game with pixel art. Players can explore the wilderness and ruins. |
| OpenGMK | Коммуникации / cloud / database / finance / games | [OpenGMK/OpenGMK](https://github.com/OpenGMK/OpenGMK) | Rust | 433 | A rewrite of the GameMaker Classic engine runners with additional tooling |
| RustZX | Коммуникации / cloud / database / finance / games | [rustzx/rustzx](https://github.com/rustzx/rustzx) | Rust | 222 | ZX Spectrum emulator written in Rust |
| Hyperspeedcube | Коммуникации / cloud / database / finance / games | [HactarCE/Hyperspeedcube](https://github.com/HactarCE/Hyperspeedcube) | Rust | 144 | Modern, beginner-friendly 3D and 4D Rubik's cube simulator |
| OpenCombat | Коммуникации / cloud / database / finance / games | [buxx/OpenCombat](https://github.com/buxx/OpenCombat) | Rust | 130 | Real-time tactics games themed around World War II. |
| Gaia Maker | Коммуникации / cloud / database / finance / games | [garkimasera/gaia-maker](https://github.com/garkimasera/gaia-maker) | Rust | 106 | Planet and terraforming simulation game written in Rust |
| herdr | AI / ML / coding agents | [herdrdev/herdr](https://github.com/herdrdev/herdr) | Rust | 56660 | the runtime your coding agents live on |
| Meetily | AI / ML / coding agents | [Zackriya-Solutions/meetily](https://github.com/Zackriya-Solutions/meetily) | Rust | 33785 | Privacy-first AI meeting note taker for Windows, macOS and Linux. Free, open source (MIT). On-device Whisper/Parakeet transcription and speaker diari… |
| Vibe | AI / ML / coding agents | [thewh1teagle/vibe](https://github.com/thewh1teagle/vibe) | Rust | 8559 | Transcribe on your own! |
| Koharu | AI / ML / coding agents | [koharu-rs/koharu](https://github.com/koharu-rs/koharu) | Rust | 7214 | ML-powered manga translator, written in Rust. |
| Wake | AI / ML / coding agents | [iAmCorey/Wake](https://github.com/iAmCorey/Wake) | Rust | 1652 | All your AI agent sessions in one place — browse, search, resume. Rust + GPUI. |
| thClaws | AI / ML / coding agents | [thClaws/thClaws](https://github.com/thClaws/thClaws) | Rust | 1291 | Open-source AI agent harness in native Rust — GUI, CLI, headless, and webapp from one binary. Multi-provider, MCP, skills, plugins, agent teams. |
| ai-usagebar | AI / ML / coding agents | [akitaonrails/ai-usagebar](https://github.com/akitaonrails/ai-usagebar) | Rust | 857 | Rust-based waybar widget to monitor status of Claude, GPT, GLM, OpenRouter plans/credits - inspired by claudebar/codexbar |
| PaperPilot | AI / ML / coding agents | [KrushnaVardhanReddy/PaperPilot](https://github.com/KrushnaVardhanReddy/PaperPilot) | Rust | 811 | Zero-cloud PDF & document toolkit with a pure-Rust backend — 100+ local tools for Desktop, Web/WASM, CLI, MCP, and Python. |
| hcom | AI / ML / coding agents | [aannoo/hcom](https://github.com/aannoo/hcom) | Rust | 748 | CLI for coding agents in different terminals to message, inspect and control each other. Claude Code, Codex, OpenCode, Pi, Antigravity, Grok, Copilot… |
| Octomind | AI / ML / coding agents | [Muvon/octomind](https://github.com/Muvon/octomind) | Rust | 682 | Open-source AI coding agent and agent runtime: one binary, any model, MCP-native. Runs in terminal, CI, or as a daemon. |
| Runner | AI / ML / coding agents | [yicheng47/runner](https://github.com/yicheng47/runner) | Rust | 688 | Where terminal agents work together. Claude Code, Codex, Copilot CLI and pi on the same task, in one mission, each keeping its own TUI in a real term… |
| pixtuoid | AI / ML / coding agents | [pixtuoid/pixtuoid](https://github.com/pixtuoid/pixtuoid) | Rust | 636 | A cozy pixel office where your AI coding agents come to life. |
| models | AI / ML / coding agents | [reyamira/models](https://github.com/reyamira/models) | Rust | 527 | TUI and CLI for browsing models.dev, benchmarks, coding agents, and statuses for AI providers. |
| mixdog | AI / ML / coding agents | [tribgames/mixdog](https://github.com/tribgames/mixdog) | Rust | 423 | Open-source desktop coding agent where a lead model plans and cheaper models handle search, edits and review. |
| devo | AI / ML / coding agents | [7df-lab/devo](https://github.com/7df-lab/devo) | Rust | 345 | A self-improving agent. Tested on DeepSeek, Qwen, Kimi, GLM models. Supports MCP, Skills. |
| AntiGravity Switch | AI / ML / coding agents | [AnnaSuSu/antigravity-switch](https://github.com/AnnaSuSu/antigravity-switch) | Rust | 0 | Lightweight cross-platform menubar app for Google Antigravity — multi-account switcher, quota dashboard, live context & tok/s monitor, token usage st… |
| Terrain | AI / ML / coding agents | [sopaco/terrain](https://github.com/sopaco/terrain) | Rust | 294 | AI-native engineering environment management that makes your codebase agent-ready. |
| Pi GPUI | AI / ML / coding agents | [bytesbay/pi-gpui](https://github.com/bytesbay/pi-gpui) | Rust | 312 | A native GUI for the pi coding agent, built with Rust and GPUI. For macOS, Linux and Windows (beta). |
| llmtrim | AI / ML / coding agents | [fkiene/llmtrim](https://github.com/fkiene/llmtrim) | Rust | 283 | Local proxy that compresses your LLM API requests so you pay less, with no change to the answers. Trims wasted tokens from prompts, history, tool out… |
| socai | AI / ML / coding agents | [socai-io/socai](https://github.com/socai-io/socai) | Rust | 278 | Agent that actually understands social platforms. Fast. Precise. Deep. |
| toolport | AI / ML / coding agents | [btsouth/toolport](https://github.com/btsouth/toolport) | Rust | 252 | One setup for every coding agent. Check agent configs, plaintext secrets, drift, skills, and token usage with npx @toolport/cli, plus a local MCP gat… |
| antiburn | AI / ML / coding agents | [antiburn/antiburn](https://github.com/antiburn/antiburn) | Rust | 231 | Fast, free local checks to reduce your token burn. Helps you avoid limits by checking for: sessions too deep, models too powerful, caching broken, un… |
| toktrack | AI / ML / coding agents | [mag123c/toktrack](https://github.com/mag123c/toktrack) | Rust | 198 | Ultra-fast token & cost tracker for LLM Token Usage (e.g. Claude Code) |
| supercov | AI / ML / coding agents | [supercorp-ai/supercov](https://github.com/supercorp-ai/supercov) | Rust | 188 | Code verification for coding agents. A free, open-source CLI to measure coverage, find missing tests, and check whether your tests catch changes. |
| aisw | AI / ML / coding agents | [burakdede/aisw](https://github.com/burakdede/aisw) | Rust | 177 | AI Switcher (aisw) - Switch between multiple Claude Code, Codex CLI and Antigravity CLI accounts in one command. Named profile manager for AI coding … |
| swarmy | AI / ML / coding agents | [koorchik/swarmy](https://github.com/koorchik/swarmy) | Rust | 159 | Real-time analytics dashboard for coding agents in your terminal: Claude Code, OpenAI Codex and Google Antigravity together. Every agent and subagent… |
| DSH Studio | AI / ML / coding agents | [Moresyl/dsh-studio](https://github.com/Moresyl/dsh-studio) | Rust | 124 | DeepSeek Harness 原生桌面端 · Linux / macOS / Windows · Rust + Tauri |
| Future OS | AI / ML / coding agents | [futuregene/future-os](https://github.com/futuregene/future-os) | Rust | 124 | One AI agent, everywhere you work — terminal, desktop, mobile, and your chat apps. Rust core. |
| Cowork Forge | AI / ML / coding agents | [sopaco/cowork-forge](https://github.com/sopaco/cowork-forge) | Rust | 113 | AI-powered software development system that automates the entire lifecycle from requirements analysis to code delivery through specialized agent coll… |
| runx | AI / ML / coding agents | [runxhq/runx](https://github.com/runxhq/runx) | Rust | 105 | the governed runtime for agent skill workflows, off the leash but on the record |
| Martty | AI / ML / coding agents | [openma-ai/Martty](https://github.com/openma-ai/Martty) | Rust | 89 | Unified Harness TUI (ACP client). Self-Improvement TUI plugin of DeepSeek Harness. Everything Here Is Also A Plugin. |
| Codealong | AI / ML / coding agents | [codealong/codealong](https://github.com/codealong/codealong) | Rust | 84 | Every coding agent you run, in one window: a free, open-source app for macOS and Linux for Claude Code, Codex, OpenCode, Antigravity and Cursor, acro… |
| SynapsCLI | AI / ML / coding agents | [HaseebKhalid1507/SynapsCLI](https://github.com/HaseebKhalid1507/SynapsCLI) | Rust | 63 | A terminal-native AI agent runtime built in Rust. Interactive chat, parallel agent orchestration, and autonomous supervision. |
| hippoxOS | AI / ML / coding agents | [HippoxHQ/hippoxOS](https://github.com/HippoxHQ/hippoxOS) | TypeScript | 46 | A native LLM operating system, make LLM the operating system interpretation layer. |
| Unterm | AI / ML / coding agents | [zhitongblog/unterm](https://github.com/zhitongblog/unterm) | Rust | 33 | Pure-Rust GPU terminal & local-first agent runtime for Claude Code, Codex & Agy CLI. Zero-jump scrollback (+38% faster), 165 MCP tools, Git worktree … |
| Evir | AI / ML / coding agents | [z-Zihan/Evir](https://github.com/z-Zihan/Evir) | TypeScript | 12 | A clean, local-first AI agent powered by your own models. |
| DIYPets | AI / ML / coding agents | [smresponsibilities/diypets](https://github.com/smresponsibilities/diypets) | Rust | 14 | Lightweight (~7.8 MB RAM) cross-platform desktop mascot engine in Rust with Multi-Pet Herd Mode, 2D/SVG Studio, and native Claude/Cursor MCP server. |
| Hyperconsciousness | AI / ML / coding agents | [louis030195/hyperconsciousness](https://github.com/louis030195/hyperconsciousness) | Rust | 10 | iCloud for agents. An encrypted, permissioned knowledge layer for humans and agents. |
| SeshBuddy | AI / ML / coding agents | [huangy7/seshbuddy](https://github.com/huangy7/seshbuddy) | Rust | 10 | Your desktop companion and session explorer for AI coding agents (Claude Code, Codex, Gemini, Antigravity, WorkBuddy, DSH, and more). |
| PinkCode | AI / ML / coding agents | [3xian/PinkCode](https://github.com/3xian/PinkCode) | TypeScript | 8 | Desktop GUI for Grok Build: multi-session task board, live timeline, workspace browser, permission management, and usage dashboard. |
| Codex Quota Dot | AI / ML / coding agents | [Silvren/codex-quota-dot](https://github.com/Silvren/codex-quota-dot) | TypeScript | 5 | Codex CLI & Desktop quota at a glance. Floating widget for Windows/macOS with remaining quota, weekly limits & reset times. 轻量配额悬浮球。 |
| Margin | AI / ML / coding agents | [Abulkosim/margin](https://github.com/Abulkosim/margin) | Rust | 4 | Margin tracks Claude Code and OpenAI Codex usage limits across accounts. A quiet menu bar and system tray app for macOS and Windows. |
| Vagus | AI / ML / coding agents | [versot/Vagus](https://github.com/versot/Vagus) | TypeScript | 3 | A local-first desktop workspace for Claude Code, Codex, OpenCode, Pi, Qoder CLI, and ZCode. Follow agent work live and review code changes turn by tu… |
| Claudebar | AI / ML / coding agents | [daybigo/ClaudeBar](https://github.com/daybigo/ClaudeBar) | Rust | 40 | Claude usage monitor for your Windows tray — session & weekly limits, cost, glassmorphism UI. Rust + Tauri. |
| AI Agent Launcher | AI / ML / coding agents | [XRSec/AI-Agent-Launcher](https://github.com/XRSec/AI-Agent-Launcher) | Vue | 1 | Modern cross-platform desktop process manager for AI Agents & local services (macOS · Windows · Linux). Built with Tauri v2, Vue 3 & Rust. |
| Biome | Разработка | [biomejs/biome](https://github.com/biomejs/biome) | Rust | 26585 | A toolchain for web projects, aimed to provide functionalities to maintain them. Biome offers formatter and linter, usable via CLI and LSP. |

## Вероятные (требуют ручной проверки)

| Кандидат | Раздел | Репозиторий | Язык | ★ | Описание | Почему вероятно |
|---|---|---|---|---:|---|---|
| IntelliShell | Терминалы / SSH / shell | [Lifailon/intellishell](https://github.com/Lifailon/intellishell) | Python | 9 | This is a handler running on top of the Bash shell that implements real-time command history completion from a drop-down list. | точное имя и описание соответствуют разделу, но язык не Rust (Python) — проверьте вручную |
| WinAppMigrator | Мониторинг / диски / процессы | [RandyNorthrup/WinAppMigrator](https://github.com/RandyNorthrup/WinAppMigrator) | Rust | 108 | Move installed Windows programs to a new PC, even from a dead drive or an old Windows 7/8/10 PC, when the installer is gone. Packs files, registry, s… | единственное точное совпадение имени и Rust, но описание явно не подтверждает раздел — проверьте вручную |
| Open Video Downloader | Загрузки | [Ascalonic/Open-Video-Downloader](https://github.com/Ascalonic/Open-Video-Downloader) | C# | 35 | Open-Source Video Downloader for multitude of Sources - Youtube, Dailymotion, Vimeo | точное имя и описание соответствуют разделу, но язык не Rust (C#) — проверьте вручную |
| GitQL | Git / DevOps / поиск кода | [filhodanuvem/gitql](https://github.com/filhodanuvem/gitql) | Go | 6280 | 💊 A git query language | точное имя и описание соответствуют разделу, но язык не Rust (Go) — проверьте вручную |
| HopToDesk | Устройства / remote / input | [chunhualiu/hoptodesk](https://github.com/chunhualiu/hoptodesk) | — | 61 | HopToDesk is a multiplatform app that enables remote desktop sharing of screens and remote access to your machine. | точное имя и описание соответствуют разделу, но язык не Rust (не указан) — проверьте вручную |
| Oleafly | Заметки / офис / продуктивность | [Oleafly/Oleafly](https://github.com/Oleafly/Oleafly) | TypeScript | 1494 | LaTeX, Typst, Quarto, Calpin and Markdown editor with live collaboration and AI agents. Open-source Scientific Research Writing IDE and Overleaf alte… | точное имя и описание соответствуют разделу, но язык не Rust (TypeScript) — проверьте вручную |
| Textus | Заметки / офис / продуктивность | [CatVinci-Studio/Textus](https://github.com/CatVinci-Studio/Textus) | TypeScript | 953 | The next-generation Integrated Writing Environment: documents, AI and plugins side by side. AI keeps your ink flowing; you hold the pen. Free and ope… | точное имя и описание соответствуют разделу, но язык не Rust (TypeScript) — проверьте вручную |
| Lumerist | Графика / мультимедиа | [ziago/Lumerist](https://github.com/ziago/Lumerist) | C# | 20 | Edit much faster in Adobe Lightroom Classic: hold a key, then turn the mouse wheel or swipe on the trackpad. macOS and Windows, free and open source. | точное имя и описание соответствуют разделу, но язык не Rust (C#) — проверьте вручную |
| BoxPlayer | Графика / мультимедиа | [gaozhangmin/boxplayer](https://github.com/gaozhangmin/boxplayer) | TypeScript | 8335 | BoxPlayer - 聚合网盘管理+影视聚合 支持 Windows Linux iOS macOS tvOS Android | точное имя и описание соответствуют разделу, но язык не Rust (TypeScript) — проверьте вручную |
| Voltip | Графика / мультимедиа | [sunerpy/voltip](https://github.com/sunerpy/voltip) | Rust | 183 | Push-to-talk voice typing for Windows, macOS, Linux and Android. On-device or cloud speech recognition, AI polish with presets, a dictionary, rules a… | единственное точное совпадение имени и Rust, но описание явно не подтверждает раздел — проверьте вручную |
| VocalCode Community | Графика / мультимедиа | [wudaming00/vocalcode-community](https://github.com/wudaming00/vocalcode-community) | Rust | 4 | Free, local-first dictation and meeting notes for CPU desktops. Windows and Apple-silicon Mac. AGPL-3.0-only. | единственное точное совпадение имени и Rust, но описание явно не подтверждает раздел — проверьте вручную |
| RustFinance | Коммуникации / cloud / database / finance / games | [TheRedSpark/RustFinance](https://github.com/TheRedSpark/RustFinance) | Rust | 0 |  | единственное точное совпадение имени и Rust, но описание явно не подтверждает раздел — проверьте вручную |
| ThinkWatch Lite | AI / ML / coding agents | [ThinkWatchProject/ThinkWatch-Lite](https://github.com/ThinkWatchProject/ThinkWatch-Lite) | TypeScript | 915 | Local gateway for Claude Code, Codex and other AI clients on macOS, Windows and Linux: switch upstreams without touching clients, keep API keys from … | точное имя и описание соответствуют разделу, но язык не Rust (TypeScript) — проверьте вручную |
| AI Canvas | AI / ML / coding agents | [binghe1980/AI-Canvas](https://github.com/binghe1980/AI-Canvas) | TypeScript | 242 | Codex-integrated infinite canvas for AI image generation, annotation, and iterative editing. | точное имя и описание соответствуют разделу, но язык не Rust (TypeScript) — проверьте вручную |
| Metis | AI / ML / coding agents | [Wholiver/metis](https://github.com/Wholiver/metis) | TypeScript | 444 | Metis is a coding agent that boosts AI/LLM coding performance by 50% QQ群: 801193315 | точное имя и описание соответствуют разделу, но язык не Rust (TypeScript) — проверьте вручную |
| Rovai | AI / ML / coding agents | [murray17/rovai-ai](https://github.com/murray17/rovai-ai) | Rust | 297 | Desktop and web workspace for lasting teams of coding agents, with shared conversations, task delegation, and collaborative memory. | точного имени репозитория нет, но есть близкое имя с подходящим описанием и Rust — проверьте соответствие |
| Garden Desk | AI / ML / coding agents | [Private-Garden-Labs/garden-desk](https://github.com/Private-Garden-Labs/garden-desk) | TypeScript | 216 | Private AI on premise | точное имя и описание соответствуют разделу, но язык не Rust (TypeScript) — проверьте вручную |
| Platypus | AI / ML / coding agents | [willdady/platypus](https://github.com/willdady/platypus) | TypeScript | 136 | Self-hosted AI Agents for your whole team — on your infrastructure, your models, around the clock. | точное имя и описание соответствуют разделу, но язык не Rust (TypeScript) — проверьте вручную |

## Неоднозначные (несколько кандидатов)

- **SSHFire** (Терминалы / SSH / shell): несколько точных совпадений имени; автоматически выбрать нельзя
  - [aralozaltin/sshfire](https://github.com/aralozaltin/sshfire) — TypeScript, ★12; без описания
- **TunnelFlow** (Терминалы / SSH / shell): несколько точных совпадений имени; автоматически выбрать нельзя
  - [XRSec/TunnelFlow](https://github.com/XRSec/TunnelFlow) — TypeScript, ★9; Next-Generation Cross-Platform SSH Tunnel & Port Forwarding Manager. Designed for macOS, Windows, and Linux.
  - [woniu101/TunnelFlow](https://github.com/woniu101/TunnelFlow) — Vue, ★0; Windows SSH 隧道与端口映射管理器，支持安全凭据、实时状态和在线壁纸
  - [LosFurina/TunnelFlow](https://github.com/LosFurina/TunnelFlow) — TypeScript, ★0; Next-Generation Cross-Platform SSH Tunnel & Port Forwarding Manager. Designed for macOS, Windows, and Linux.
  - [stwins60/tunnelflow](https://github.com/stwins60/tunnelflow) — TypeScript, ★6; Self-hosted Cloudflare Tunnel management platform
  - [Rajesh-bandi/TunnelFlow](https://github.com/Rajesh-bandi/TunnelFlow) — Python, ★5; без описания
- **TreeMap** (Мониторинг / диски / процессы): несколько точных совпадений имени; автоматически выбрать нельзя
  - [nikolaydubina/treemap](https://github.com/nikolaydubina/treemap) — Go, ★171; 🍬 Pretty Treemaps
  - [slacke101/treemap](https://github.com/slacke101/treemap) — Rust, ★2; TreeMap is a Rust-based TUI for analyzing and visualizing filesystem storage usage.
  - [umonkey/treemap](https://github.com/umonkey/treemap) — Rust, ★4; Cloud based tree inventory.
- **Prism** (Загрузки): несколько точных совпадений имени; автоматически выбрать нельзя
  - [stoplightio/prism](https://github.com/stoplightio/prism) — TypeScript, ★5098; Turn any OpenAPI2/3 and Postman Collection file into an API server with mocking, transformations and validations.
  - [PrismJS/prism](https://github.com/PrismJS/prism) — JavaScript, ★13163; Lightweight, robust, elegant syntax highlighting.
  - [PrismLibrary/Prism](https://github.com/PrismLibrary/Prism) — C#, ★6910; Prism is a framework for building loosely coupled, maintainable, and testable XAML applications in WPF, Xamarin Forms, and Uno / Win UI App…
  - [sdiehl/prism](https://github.com/sdiehl/prism) — Rust, ★180; A functional language with algebraic effects, multishot continuations, and native codegen
  - [deltadevsde/prism](https://github.com/deltadevsde/prism) — Rust, ★134; prism is the first trust-minimized key-transparency solution, allowing for automatic verification of service providers via light clients.
- **hydra** (Загрузки): несколько точных совпадений имени; автоматически выбрать нельзя
  - [hydralauncher/hydra](https://github.com/hydralauncher/hydra) — Rust, ★18166; Hydra Launcher is an open-source gaming platform created to be the single tool that you need
  - [ja7ad/hydra](https://github.com/ja7ad/hydra) — Rust, ★1606; A fast, resilient, multi-source file retriever and download engine
  - [ory/hydra](https://github.com/ory/hydra) — Go, ★17740; Internet-scale OpenID Certified™ OpenID Connect and OAuth2.1 provider that integrates with your user management through headless APIs. Solv…
  - [hydra-ecosystem/hydra](https://github.com/hydra-ecosystem/hydra) — Python, ★10811; Hydra is a framework for elegantly configuring complex applications
  - [hydra-synth/hydra](https://github.com/hydra-synth/hydra) — JavaScript, ★2808; Livecoding networked visuals in the browser
- **dowse** (Git / DevOps / поиск кода): несколько точных совпадений имени; автоматически выбрать нельзя
  - [HenryZhang-ZHY/dowse](https://github.com/HenryZhang-ZHY/dowse) — Rust, ★11; без описания
  - [ltspace/dowse](https://github.com/ltspace/dowse) — Rust, ★54; Instantly search inside PDFs, Office docs, code, and screenshots on Windows (~15 MB, 100% offline, built-in MCP). 秒搜电脑里的文件内容，文档、代码与截图都能搜。
  - [WalidHadri-Iron/dowse](https://github.com/WalidHadri-Iron/dowse) — Python, ★16; Find anything on your PC by what's in it: local, private semantic search for Windows. Photos, screenshots, PDFs, documents, recordings and …
  - [dyne/dowse](https://github.com/dyne/dowse) — C, ★170; The Awareness Hub for the Internet of Things
  - [BrianBland/dowse](https://github.com/BrianBland/dowse) — Rust, ★2; без описания
- **Donut Browser** (Браузеры / ссылки): несколько точных совпадений имени; автоматически выбрать нельзя
  - [donut-browser/donutbrowser](https://github.com/donut-browser/donutbrowser) — Rust, ★0; Install donutbrowser - the Most Private Anti-Detect Browser 🍩
  - [jetixxx1337/Donut-Browser](https://github.com/jetixxx1337/Donut-Browser) — язык не указан, ★0; Donut Browser
  - [suwenhy/DonutBrowser](https://github.com/suwenhy/DonutBrowser) — Rust, ★1; без описания
  - [studiodonut/donut-browser](https://github.com/studiodonut/donut-browser) — язык не указан, ★0; без описания
- **Beetroot** (Launchers / clipboard / desktop): несколько точных совпадений имени; автоматически выбрать нельзя
  - [Open-Bionics/Beetroot](https://github.com/Open-Bionics/Beetroot) — C++, ★47; BETA - Release of the Open Bionics Brunel robotic hand control firmware for the Chestnut board
  - [ItsLimeNade/Beetroot](https://github.com/ItsLimeNade/Beetroot) — Rust, ★8; A discord bot for diabetics usable everywhere, anywhere.
  - [BeetrootPowered/Beetroot](https://github.com/BeetrootPowered/Beetroot) — Kotlin, ★5; Lightweight Minecraft Server
- **Kopi** (Launchers / clipboard / desktop): несколько точных совпадений имени; автоматически выбрать нельзя
  - [code-devanshu/kopi](https://github.com/code-devanshu/kopi) — Rust, ★11; Open-source, privacy-first clipboard manager for macOS and Windows. Pre-alpha.
  - [kopi-vm/kopi](https://github.com/kopi-vm/kopi) — Rust, ★31; без описания
  - [sprice/kopi](https://github.com/sprice/kopi) — Rust, ★2; A native macOS clipboard manager built with Rust and GPUI
  - [hasenbanck/kopi](https://github.com/hasenbanck/kopi) — Rust, ★4; Safe API to embed an ECMAScript engine.
  - [Immortalin/kopi](https://github.com/Immortalin/kopi) — Rust, ★0; Keeps windows awake
- **Scope** (Устройства / remote / input): несколько точных совпадений имени; автоматически выбрать нельзя
  - [weaveworks/scope](https://github.com/weaveworks/scope) — Go, ★5901; Monitoring, visualisation & management for Docker & Kubernetes
  - [scopeclient/scope](https://github.com/scopeclient/scope) — Rust, ★190; discord client for power users
  - [Kamino-Finance/scope](https://github.com/Kamino-Finance/scope) — Rust, ★91; Scope is an oracle aggregator
  - [rynhardt-potgieter/scope](https://github.com/rynhardt-potgieter/scope) — Rust, ★33; Structural code intelligence for LLM coding agents. Agents that understand the architecture finish in fewer turns. Fewer turns = less cache…
  - [khurrambhutto/scope](https://github.com/khurrambhutto/scope) — Rust, ★30; Scope for Linux: Browse, update, and uninstall Linux apps in one place.
- **Brink** (Заметки / офис / продуктивность): несколько точных совпадений имени; автоматически выбрать нельзя
  - [invxp/brink](https://github.com/invxp/brink) — C++, ★88; 基于boost::asio的server，简洁，高效
  - [semihtalii/brink](https://github.com/semihtalii/brink) — Swift, ★53; Know when you're on the brink — Claude Code, Codex & Cursor usage limits on the edge of your Mac or Windows screen, and which project spent…
  - [MahmoudSaber1/brink](https://github.com/MahmoudSaber1/brink) — Rust, ★0; Trackpad edge controls for macOS: volume, brightness, keyboard light and a media scrubber on the edges of your MacBook trackpad. Rust + Tau…
  - [samuolis/brink](https://github.com/samuolis/brink) — Python, ★32; Brink-home ebus emodule home assistant integration
  - [jsiebens/brink](https://github.com/jsiebens/brink) — Go, ★28; brink - a lightweight identity aware proxy
- **Quiet** (Заметки / офис / продуктивность): несколько точных совпадений имени; автоматически выбрать нельзя
  - [TryQuiet/quiet](https://github.com/TryQuiet/quiet) — TypeScript, ★2673; A private, p2p alternative to Slack and Discord built on Tor & IPFS
  - [quiet/quiet](https://github.com/quiet/quiet) — C, ★1699; Transmit data with sound. Includes binaries for soundcards and .wav files.
  - [juzi5201314/quiet](https://github.com/juzi5201314/quiet) — Rust, ★3; A blogging system.
  - [Mivio-Linux/quiet](https://github.com/Mivio-Linux/quiet) — Rust, ★1; this is utility makes commands quiet
- **Ashlr MD** (Заметки / офис / продуктивность): несколько точных совпадений имени; автоматически выбрать нельзя
  - [ashlrai/ashlr-md](https://github.com/ashlrai/ashlr-md) — TypeScript, ★8; An open-source, AI-native Markdown app for macOS, Windows, and Linux. Open any .md and it's instantly beautiful, with free on-device AI and…
  - [Kentuckyblackbasspragmatics618/ashlr-md](https://github.com/Kentuckyblackbasspragmatics618/ashlr-md) — TypeScript, ★0; Edit, view, and process Markdown files with an AI-native, cross-platform editor featuring private on-device analysis for macOS, Windows, an…
- **GlideDeck** (Заметки / офис / продуктивность): несколько точных совпадений имени; автоматически выбрать нельзя
  - [nirlotan/GlideDeck](https://github.com/nirlotan/GlideDeck) — Rust, ★26; Zooming presentations, built natively — local-first, GPU-accelerated, written in Rust.
  - [mmlab-project/GlideDeck](https://github.com/mmlab-project/GlideDeck) — Kotlin, ★2; без описания
  - [kjaman/glidedeck](https://github.com/kjaman/glidedeck) — JavaScript, ★0; JavaScript card slider and carousel with six soft effects and no dependencies. For HTML, React, Vue, Next.js, Laravel and Wix.
- **kwant** (Заметки / офис / продуктивность): несколько точных совпадений имени; автоматически выбрать нельзя
  - [alexsergivan/kwant](https://github.com/alexsergivan/kwant) — Rust, ★749; Your own team of AI bots in one self-hosted binary: spaces, every account you have, handoffs, approvals and routines. Open-source, self-hos…
  - [kwant-project/kwant](https://github.com/kwant-project/kwant) — Python, ★114; Mirror of the Kwant project https://gitlab.kwant-project.org/kwant/kwant
  - [0xNoSystem/Kwant](https://github.com/0xNoSystem/Kwant) — Rust, ★4; Trading indicators lightweight Rust library
  - [Kitware/kwant](https://github.com/Kitware/kwant) — C++, ★12; KWANT is an open source C++ toolkit for computing scores and other metrics for object tracking systems.
- **Tambourine** (Заметки / офис / продуктивность): несколько точных совпадений имени; автоматически выбрать нельзя
  - [pouyakary/tambourine](https://github.com/pouyakary/tambourine) — TypeScript, ★3; A very simple music theory library
  - [melhuang/tambourine](https://github.com/melhuang/tambourine) — JavaScript, ★2; без описания
  - [SomeHats/Tambourine](https://github.com/SomeHats/Tambourine) — JavaScript, ★1; A little library for people who are new to code to make really simple games in the browser
- **Deskfolk** (Заметки / офис / продуктивность): несколько точных совпадений имени; автоматически выбрать нельзя
  - [Blackman99/deskfolk](https://github.com/Blackman99/deskfolk) — TypeScript, ★110; Open source alternative for Grok Bot/Muse/Dots + Codex/Claude/Antigravity GUI. Preserve better UI/UX and higher performance
  - [DeriitoMe/Deskfolk](https://github.com/DeriitoMe/Deskfolk) — TypeScript, ★3; 住在 Windows 桌面上的若叶睦，陪你等 AI 编程助手干活：开始工作、需要你回答、任务完成，她都会告诉你。/ A Windows desktop companion featuring Wakaba Mutsumi. She lets you know when your…
  - [hacksider/Deskfolk](https://github.com/hacksider/Deskfolk) — JavaScript, ★3; A local pixel-art office where AI teammates plan, delegate, report progress, and work on Git projects through Codex.
  - [mendmania/deskfolk](https://github.com/mendmania/deskfolk) — TypeScript, ★0; Local-first digital office of AI assistants for employees (Electron, React, SQLite, OpenClaw)
  - [lokiwizard/Deskfolk](https://github.com/lokiwizard/Deskfolk) — Swift, ★2; A native macOS workspace where local CLI agents chat, share tasks, and deliver work together.
- **Photon** (Графика / мультимедиа): несколько точных совпадений имени; автоматически выбрать нельзя
  - [silvia-odwyer/photon](https://github.com/silvia-odwyer/photon) — Rust, ★3928; ⚡ Rust/WebAssembly image processing library
  - [s0md3v/Photon](https://github.com/s0md3v/Photon) — Python, ★13513; Incredibly fast crawler designed for OSINT.
  - [connors/photon](https://github.com/connors/photon) — CSS, ★10116; The fastest way to build beautiful Electron apps using simple HTML and CSS
  - [kaminocorp/photon](https://github.com/kaminocorp/photon) — Rust, ★16; Photon is a perception engine for image pipelines: ingest, analyze, extract, and semantically index visual data. Built for high-volume proc…
  - [komoot/photon](https://github.com/komoot/photon) — Java, ★3299; an open source geocoder for openstreetmap data
- **NexQ** (Графика / мультимедиа): несколько точных совпадений имени; автоматически выбрать нельзя
  - [naxhq/NexQ](https://github.com/naxhq/NexQ) — Rust, ★245; Open-source AI meeting assistant for Windows, with macOS and Linux betas. Transcribes both sides of a call live and answers from your own n…
  - [joeferner/nexq](https://github.com/joeferner/nexq) — TypeScript, ★3; без описания
  - [ritvikos/nexq](https://github.com/ritvikos/nexq) — Rust, ★0; message-queue - development has been intermittent
  - [DogukanGun/NexQ](https://github.com/DogukanGun/NexQ) — Kotlin, ★1; без описания
- **TypeAloud** (Графика / мультимедиа): несколько точных совпадений имени; автоматически выбрать нельзя
  - [hellotaotao/typealoud](https://github.com/hellotaotao/typealoud) — Rust, ★10; Accurate and fast voice input for Mac/Windows/Linux
  - [nagy135/typealoud](https://github.com/nagy135/typealoud) — Swift, ★0; Launch-to-dictate for macOS with on-device Apple speech recognition and optional Codex or Claude cleanup.
- **dbdiff** (Коммуникации / cloud / database / finance / games): несколько точных совпадений имени; автоматически выбрать нельзя
  - [rekurt/dbdiff](https://github.com/rekurt/dbdiff) — Rust, ★3; Compare database schemas, detect drift, and generate reviewable migration SQL. PostgreSQL, MySQL, SQLite, SQL files, and offline snapshots.
  - [DBDiff/DBDiff](https://github.com/DBDiff/DBDiff) — PHP, ★747; Compare MySQL, Postgres or SQLite databases & automatically create schema & data change scripts/migrations automatically for database versi…
  - [gimenete/dbdiff](https://github.com/gimenete/dbdiff) — JavaScript, ★135; Compares two postgresql or mysql databases and prints SQL commands to modify the first one in order to match the second one
  - [mjebrahimi/DbDiff](https://github.com/mjebrahimi/DbDiff) — C#, ★8; Demo of using https://github.com/OpenDBDiff/OpenDBDiff A database comparison tool for Microsoft SQL Server 2005+ that reports schema differ…
  - [vecnatechnologies/dbDiff](https://github.com/vecnatechnologies/dbDiff) — Java, ★9; Database schema diff tool
- **Game Save Manager** (Коммуникации / cloud / database / finance / games): несколько точных совпадений имени; автоматически выбрать нельзя
  - [mcthesw/game-save-manager](https://github.com/mcthesw/game-save-manager) — Rust, ★1187; 一个简单的游戏存档管理器
  - [dyang886/Game-Save-Manager](https://github.com/dyang886/Game-Save-Manager) — JavaScript, ★1898; Easily backup and restore your game saves anytime
  - [Harrison-DoyleQ/game-save-manager](https://github.com/Harrison-DoyleQ/game-save-manager) — JavaScript, ★8; A desktop utility that automatically backs up, restores, and organizes game save files across multiple titles. Features scheduled backups, …
  - [Concrete18/Game-Save-Manager](https://github.com/Concrete18/Game-Save-Manager) — Python, ★3; Tkinter Interface for running through a SQLite Database that allows backing up game saves easily.
  - [Nan-WenYuan/GameSaveManager](https://github.com/Nan-WenYuan/GameSaveManager) — Rust, ★1; 游戏存档管理器个人修改版：开源源码与发行版本。基于 mcthesw/game-save-manager，遵循 AGPL-3.0-only。
- **DirPlayer** (Коммуникации / cloud / database / finance / games): несколько точных совпадений имени; автоматически выбрать нельзя
  - [maxyou/DirPlayer](https://github.com/maxyou/DirPlayer) — Java, ★10; directory music player
  - [YBonnemay/dirplayer](https://github.com/YBonnemay/dirplayer) — Rust, ★0; без описания
- **Buzz** (AI / ML / coding agents): несколько точных совпадений имени; автоматически выбрать нельзя
  - [chidiwilliams/buzz](https://github.com/chidiwilliams/buzz) — Python, ★23694; Buzz transcribes and translates audio offline on your personal computer. Powered by OpenAI's Whisper.
  - [block/buzz](https://github.com/block/buzz) — Rust, ★38240; A hive mind communication platform
  - [kriswallsmith/Buzz](https://github.com/kriswallsmith/Buzz) — PHP, ★1916; PHP's lightweight HTTP client
  - [buzz-language/buzz](https://github.com/buzz-language/buzz) — Zig, ★1561; 👨‍🚀 buzz, A small/lightweight statically typed scripting language
  - [jaysalvat/buzz](https://github.com/jaysalvat/buzz) — JavaScript, ★1205; Buzz is a small but powerful Javascript library that allows you to easily take advantage of the new HTML5 audio element. It tries to degrad…
- **PI-Desktop** (AI / ML / coding agents): несколько точных совпадений имени; автоматически выбрать нельзя
  - [FaqFirebase/pi-desktop](https://github.com/FaqFirebase/pi-desktop) — TypeScript, ★512; Pi Desktop: a free, open source desktop GUI for the Pi coding agent and oh-my-pi. Chat, edit files, run a terminal, and review diffs in one…
  - [vastsa/PI-Desktop](https://github.com/vastsa/PI-Desktop) — TypeScript, ★8776; Local-first AI coding agent desktop: Electron + Rust host core + pi Agent Harness + user-installable plugins
  - [DLYZZT/pi-desktop](https://github.com/DLYZZT/pi-desktop) — TypeScript, ★388; A local-first, cross-platform Electron desktop workspace for Pi Coding Agent, with sessions, project files, browser tools, skills, plugins,…
  - [HoomerPH/pi-desktop](https://github.com/HoomerPH/pi-desktop) — Rust, ★0; Native Rust (egui) desktop client for the Pi coding agent — no Electron, no webview. Drives pi --mode rpc.
  - [gustavonline/pi-desktop](https://github.com/gustavonline/pi-desktop) — TypeScript, ★155; Native desktop shell for Pi Coding Agent (Tauri + Lit), extension-first and multi-session aware
- **Kitter** (AI / ML / coding agents): несколько точных совпадений имени; автоматически выбрать нельзя
  - [what1f/kitter](https://github.com/what1f/kitter) — Go, ★317; A simple, lightweight Skill manager built in Rust. One library, just the Skills each project needs.
  - [codewithsadee/kitter](https://github.com/codewithsadee/kitter) — HTML, ★187; Kitter is a fully responsive petshop ecommerce website, Responsive for all devices, build using HTML, CSS, and JavaScript.
  - [mellowmarshe/kitter](https://github.com/mellowmarshe/kitter) — Rust, ★9; 🐦 // A Twitter clone written in Rust with Vue3
  - [opcodmk-oss/kitter](https://github.com/opcodmk-oss/kitter) — Rust, ★0; Manage Agent Skills across projects with a single library, install what each project needs, and update everywhere at once.
  - [Ronal9y/Kitter](https://github.com/Ronal9y/Kitter) — HTML, ★19; без описания
- **AgentDeck** (AI / ML / coding agents): несколько точных совпадений имени; автоматически выбрать нельзя
  - [jakeparkcolde/agentdeck](https://github.com/jakeparkcolde/agentdeck) — Python, ★79; Turn an Ulanzi D200 into a desk dashboard for AI coding agents, LLM quotas and Mac health. No vendor app, no firmware changes.
  - [YiChin-17/AgentDeck](https://github.com/YiChin-17/AgentDeck) — Rust, ★0; A lightweight desktop app to manage, sync, and organize AI agent skills across 50+ coding tools — Claude Code, Codex, Cursor, Copilot, Gemi…
  - [Nuzzy32/agentdeck](https://github.com/Nuzzy32/agentdeck) — Rust, ★1; Terminal desktop untuk menjalankan Claude Code, Codex, dan shell berdampingan. Agen saling memberi tugas lewat MCP lokal; kamu tetap memega…
  - [mantou132/AgentDeck](https://github.com/mantou132/AgentDeck) — TypeScript, ★17; Your agents, in your pocket. Control Claude Code, Codex, Cursor or any ACP agent on your computer from your phone. End-to-end encrypted, se…
  - [kalismeras61/agentdeck](https://github.com/kalismeras61/agentdeck) — Rust, ★1; One Mac workspace for every AI coding agent you already use: run Claude Code, Codex and Gemini CLI side by side, review their diffs, answer…
- **Agent Usage Monitor** (AI / ML / coding agents): несколько точных совпадений имени; автоматически выбрать нельзя
  - [chocolatechipscookiecrumbles/AgentUsageMonitor](https://github.com/chocolatechipscookiecrumbles/AgentUsageMonitor) — Swift, ★3; macOS menu-bar monitor for Codex and Claude Code quota windows and local token activity.
  - [youming-ai/agent-usage-monitor](https://github.com/youming-ai/agent-usage-monitor) — Rust, ★2; Real-time Claude Code & Codex & Cursor usage monitor TUI
  - [valenticus/agent-usage-monitor](https://github.com/valenticus/agent-usage-monitor) — Rust, ★5; Monitor Codex and Claude Code usage from the Windows system tray and macOS menu bar, with signed one-click updates for GitHub downloads.
  - [wuyuxiangX/agent-usage-monitor](https://github.com/wuyuxiangX/agent-usage-monitor) — TypeScript, ★32; Raycast extension for real-time Claude Code session monitoring with hooks-based state tracking
  - [tjordan-lang/Agent-Usage-Monitor](https://github.com/tjordan-lang/Agent-Usage-Monitor) — Swift, ★5; Terminal UI and macOS app for monitoring Codex, OpenCode, and Cline usage
- **Mimir** (AI / ML / coding agents): несколько точных совпадений имени; автоматически выбрать нельзя
  - [orneryd/Mimir](https://github.com/orneryd/Mimir) — Go, ★290; Mimir - Fully open and customizable memory bank with semantic vector search capabilities for locally indexed files (Code Intelligence) and …
  - [iamngoni/mimir](https://github.com/iamngoni/mimir) — Rust, ★3; MCP server for sharing session context between AI coding agents (Claude Code, Codex)
  - [MakerViking/mimir](https://github.com/MakerViking/mimir) — Rust, ★10; Unified local-first memory for AI coding agents — one SQLite store for memories, docs and code, hybrid BM25+vector search, MCP server
  - [currentbits/mimir](https://github.com/currentbits/mimir) — Rust, ★5; Personal AI assistants on your own AI subscription: Telegram, Slack, Discord and desktop. They remember you, run routines, and ask before t…
  - [buildepicshit/Mimir](https://github.com/buildepicshit/Mimir) — Rust, ★2; Experimental pre-1.0 multi-agent memory governance/control plane

## Не найдено

- **con** (Терминалы / SSH / shell) — ближайшие результаты поиска: [upstash/context7](https://github.com/upstash/context7), [leonardomso/33-js-concepts](https://github.com/leonardomso/33-js-concepts)
- **buffTerm** (Терминалы / SSH / shell)
- **proc** (Мониторинг / диски / процессы) — ближайшие результаты поиска: [WZMIAOMIAO/deep-learning-for-image-processing](https://github.com/WZMIAOMIAO/deep-learning-for-image-processing), [learnbyexample/Command-line-text-processing](https://github.com/learnbyexample/Command-line-text-processing)
- **LinkUnbound** (Браузеры / ссылки)
- **Dashledge** (Launchers / clipboard / desktop) — ближайшие результаты поиска: [dgruhin-hrizn/dashledge-plugins](https://github.com/dgruhin-hrizn/dashledge-plugins), [dgruhin-hrizn/dashledge-official-plugins](https://github.com/dgruhin-hrizn/dashledge-official-plugins)
- **Another** (Устройства / remote / input) — ближайшие результаты поиска: [qishibo/AnotherRedisDesktopManager](https://github.com/qishibo/AnotherRedisDesktopManager), [masonr/yet-another-bench-script](https://github.com/masonr/yet-another-bench-script)
- **Even** (AI / ML / coding agents) — ближайшие результаты поиска: [greenrobot/EventBus](https://github.com/greenrobot/EventBus), [brave-people/Dev-Event](https://github.com/brave-people/Dev-Event)
- **JoeBro Desktop** (AI / ML / coding agents)

## Что это значит для индекса пакетов

- 286 кандидатов остаются вне `catalog/packages.json`: для подтверждённых репозиториев ещё нужно проверить наличие официального Windows x64-релиза с SHA-256 (`digest` GitHub) и выбрать ассет; для вероятных и неоднозначных — сначала подтвердить, что репозиторий относится к нужному приложению; для не найденных — найти официальный источник иначе (сайт, зеркало релиза) или исключить из каталога.

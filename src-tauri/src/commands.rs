//! Tauri-команды — единственный канал между UI и локальными данными.
//!
//! Ядро каталога живёт в Rust: манифест `catalog/apps.json` валидируется и
//! импортируется в SQLite, поиск/фильтры/фасеты выполняются запросами к базе,
//! совместимость считается по текущей ОС. Этап 3 добавляет индекс пакетов
//! (`catalog/packages.json`) и безопасные загрузки с проверкой SHA-256 и подписи.

use crate::app_update::{self, AppUpdateReport};
use crate::catalog::compat::CompatTarget;
use crate::catalog::repository::{
    self, CatalogItem, CatalogMeta, CatalogOverview, CatalogQuery, CatalogSearchResult, SyncOutcome,
};
use crate::downloads::manager::{DownloadService, DownloadTask};
use crate::installs::inventory::SystemProgram;
use crate::installs::manager::{
    ConfirmOptions, InstallService, InstallTask, InstalledApp,
};
use crate::journal::{self, JournalEntry};
use crate::packages::{self, PackageIndex, PackageIndexInfo, PackageSpec};
use crate::queue::{QueueService, QueueState};
use crate::settings::{self as settings_mod, UiSettings};
use crate::storage::Database;
use crate::system::SystemInfo;
use crate::updates::{self, UpdatesReport};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, RwLock};
use tauri::{AppHandle, Manager, State};

/// Состояние приложения: база под мьютексом, сведения о системе, индекс
/// пакетов, сервисы загрузки, установки и очередь операций.
pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub system: SystemInfo,
    pub packages: Arc<RwLock<PackageIndex>>,
    pub downloads: Arc<DownloadService>,
    pub installs: Arc<InstallService>,
    pub queue: Arc<QueueService>,
    /// HTTP-клиент для проверки обновлений самого App Hub (только уведомление).
    pub app_update_transport: Arc<crate::downloads::transport::ReqwestTransport>,
}

fn lock_db(state: &AppState) -> Result<MutexGuard<'_, Database>, String> {
    state.db.lock().map_err(|_| {
        "База данных занята (блокировка повреждена). Попробуйте перезапустить App Hub.".to_string()
    })
}

/// Ищет файл каталога: переменная окружения → ресурс сборки → путь разработки.
pub fn resolve_catalog_path(app: &AppHandle) -> Result<PathBuf, String> {
    if let Ok(custom) = std::env::var("APP_HUB_CATALOG_PATH") {
        let path = PathBuf::from(custom);
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!(
            "Файл каталога из APP_HUB_CATALOG_PATH не найден: {}",
            path.display()
        ));
    }

    let mut candidates: Vec<PathBuf> = Vec::new();

    // В отладочной сборке сначала берём каталог из дерева проекта.
    if cfg!(debug_assertions) {
        candidates.push(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("catalog")
                .join("apps.json"),
        );
    }

    if let Ok(resource_dir) = app.path().resource_dir() {
        candidates.push(resource_dir.join("catalog").join("apps.json"));
        candidates.push(resource_dir.join("_up_").join("catalog").join("apps.json"));
        candidates.push(resource_dir.join("apps.json"));
    }

    candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            "Файл каталога catalog/apps.json не найден. Проверьте ресурсы сборки или переменную APP_HUB_CATALOG_PATH."
                .to_string()
        })
}

/// Для команд чтения: если база ещё пуста (например, `search_catalog`
/// вызвали до `get_catalog_meta`), импортирует манифест.
fn ensure_imported(app: &AppHandle, db: &mut Database) -> Result<(), String> {
    if !repository::is_imported(db.conn())? {
        let path = resolve_catalog_path(app)?;
        repository::sync_manifest(db.conn_mut(), &path)?;
    }
    Ok(())
}

fn compat_target(state: &AppState) -> CompatTarget {
    CompatTarget::from_system(&state.system)
}

// ---------------------------------------------------------------------------
// Ядро каталога
// ---------------------------------------------------------------------------

/// Импортирует каталог при первом запуске или при изменении `catalog/apps.json`.
#[tauri::command]
pub fn get_catalog_meta(app: AppHandle, state: State<'_, AppState>) -> Result<CatalogMeta, String> {
    let path = resolve_catalog_path(&app)?;
    let mut db = lock_db(&state)?;
    Ok(repository::sync_manifest(db.conn_mut(), &path)?.meta)
}

/// Повторно читает манифест каталога и индекс пакетов с диска: импортирует
/// каталог только при изменении SHA-256, индекс пакетов перечитывает всегда.
#[tauri::command]
pub fn reload_catalog(app: AppHandle, state: State<'_, AppState>) -> Result<SyncOutcome, String> {
    let outcome = {
        let path = resolve_catalog_path(&app)?;
        let mut db = lock_db(&state)?;
        repository::sync_manifest(db.conn_mut(), &path)?
    };
    let fresh = packages::load_index(&app);
    *state
        .packages
        .write()
        .map_err(|_| "Индекс пакетов недоступен.".to_string())? = fresh;
    Ok(outcome)
}

/// Приложения, для которых в индексе пакетов есть хотя бы один пакет
/// поддерживаемого типа установки. Остальные записи скрываются из каталога и
/// поиска (прямая карточка по `id` остаётся доступной).
fn installable_app_ids(state: &AppState) -> Result<std::collections::BTreeSet<String>, String> {
    state
        .packages
        .read()
        .map(|index| index.installable_app_ids())
        .map_err(|_| "Индекс пакетов недоступен.".to_string())
}

/// Подборки обзора, категории и фасеты по всему каталогу (только приложения
/// с пакетами в индексе).
#[tauri::command]
pub fn get_overview(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<CatalogOverview, String> {
    let visible = installable_app_ids(&state)?;
    let mut db = lock_db(&state)?;
    ensure_imported(&app, &mut db)?;
    repository::get_overview_visible(db.conn(), &compat_target(&state), Some(&visible))
}

/// Поиск по каталогу с фильтрами, сортировкой и постраничной выдачей (только
/// приложения с пакетами в индексе).
#[tauri::command]
pub fn search_catalog(
    app: AppHandle,
    state: State<'_, AppState>,
    query: CatalogQuery,
) -> Result<CatalogSearchResult, String> {
    let visible = installable_app_ids(&state)?;
    let mut db = lock_db(&state)?;
    ensure_imported(&app, &mut db)?;
    repository::search_visible(db.conn(), &query, &compat_target(&state), Some(&visible))
}

/// Карточка записи по `id` вместе с оценкой совместимости.
#[tauri::command]
pub fn get_app(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<CatalogItem>, String> {
    let mut db = lock_db(&state)?;
    ensure_imported(&app, &mut db)?;
    repository::get_app(db.conn(), id.trim(), &compat_target(&state))
}

// ---------------------------------------------------------------------------
// Настройки, система, журнал
// ---------------------------------------------------------------------------

/// Настройки интерфейса из SQLite (с переносом темы из `settings.json` Этапа 1).
#[tauri::command]
pub fn get_settings(app: AppHandle, state: State<'_, AppState>) -> Result<UiSettings, String> {
    let db = lock_db(&state)?;
    settings_mod::load(db.conn(), &app)
}

/// Сохранение настроек интерфейса в SQLite.
#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    settings: UiSettings,
) -> Result<UiSettings, String> {
    let db = lock_db(&state)?;
    settings_mod::save(db.conn(), &settings)?;
    Ok(settings)
}

#[tauri::command]
pub fn get_system_info(state: State<'_, AppState>) -> SystemInfo {
    state.system.clone()
}

/// Последние записи журнала (сначала новые).
#[tauri::command]
pub fn get_journal(
    state: State<'_, AppState>,
    limit: Option<u32>,
) -> Result<Vec<JournalEntry>, String> {
    let db = lock_db(&state)?;
    journal::list(db.conn(), limit.unwrap_or(100))
}

#[tauri::command]
pub fn add_journal_entry(
    state: State<'_, AppState>,
    kind: String,
    title: String,
    detail: String,
) -> Result<JournalEntry, String> {
    let db = lock_db(&state)?;
    journal::add(db.conn(), &kind, &title, &detail)
}

#[tauri::command]
pub fn clear_journal(state: State<'_, AppState>) -> Result<(), String> {
    let db = lock_db(&state)?;
    journal::clear(db.conn()).map(|_| ())
}

// ---------------------------------------------------------------------------
// Пакеты и безопасная загрузка (Этап 3)
// ---------------------------------------------------------------------------

/// Описания пакетов из индекса (`catalog/packages.json`); можно фильтровать по `app_id`.
#[tauri::command]
pub fn list_packages(state: State<'_, AppState>, app_id: Option<String>) -> Vec<PackageSpec> {
    let Ok(index) = state.packages.read() else {
        return Vec::new();
    };
    match app_id.map(|id| id.trim().to_string()).filter(|id| !id.is_empty()) {
        Some(app_id) => index.for_app(&app_id),
        None => index.packages().to_vec(),
    }
}

/// Сведения об индексе пакетов: количество, путь, SHA-256, ошибка загрузки.
#[tauri::command]
pub fn get_package_index_info(state: State<'_, AppState>) -> PackageIndexInfo {
    match state.packages.read() {
        Ok(index) => index.info.clone(),
        Err(_) => PackageIndexInfo {
            error: Some("Индекс пакетов недоступен.".to_string()),
            ..Default::default()
        },
    }
}

/// История загрузок из SQLite (сначала новые).
#[tauri::command]
pub fn list_downloads(state: State<'_, AppState>) -> Result<Vec<DownloadTask>, String> {
    state.downloads.list()
}

/// Начинает загрузку пакета из индекса. Ход и итог приходят событием `downloads://changed`.
#[tauri::command]
pub fn start_download(
    state: State<'_, AppState>,
    package_id: String,
) -> Result<DownloadTask, String> {
    state.downloads.start(&package_id)
}

/// Отменяет активную загрузку (временный файл удаляется).
#[tauri::command]
pub fn cancel_download(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<DownloadTask, String> {
    state.downloads.cancel(task_id.trim())
}

/// Повторяет неуспешную загрузку (ошибка, отмена, прерывание, несовпадение SHA-256).
#[tauri::command]
pub fn retry_download(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<DownloadTask, String> {
    state.downloads.retry(task_id.trim())
}

// ---------------------------------------------------------------------------
// Установка, инвентаризация и удаление (Этап 4)
// ---------------------------------------------------------------------------

/// Формирует план установки по завершённой загрузке. Ничего не запускает.
#[tauri::command]
pub fn prepare_install(
    state: State<'_, AppState>,
    package_id: String,
    download_task_id: Option<String>,
) -> Result<InstallTask, String> {
    state
        .installs
        .prepare(package_id.trim(), download_task_id.as_deref())
}

/// Подтверждает план и запускает установку (Portable ZIP / EXE / MSI).
/// Требует явных подтверждений для рисков и особых случаев.
#[tauri::command]
pub fn confirm_install(
    state: State<'_, AppState>,
    install_id: String,
    accept_risks: bool,
    accept_special: bool,
    target_dir: Option<String>,
    backup_config: Option<bool>,
) -> Result<InstallTask, String> {
    state.installs.confirm(
        install_id.trim(),
        ConfirmOptions {
            accept_risks,
            accept_special,
            target_dir,
            backup_config: backup_config.unwrap_or(false),
        },
    )
}

/// Отменяет ещё не подтверждённый план установки.
#[tauri::command]
pub fn cancel_install(state: State<'_, AppState>, install_id: String) -> Result<InstallTask, String> {
    state.installs.cancel(install_id.trim())
}

/// История планов и операций установки (сначала новые).
#[tauri::command]
pub fn list_installs(state: State<'_, AppState>) -> Result<Vec<InstallTask>, String> {
    state.installs.list()
}

/// Реестр установленных через App Hub программ (Portable и обнаруженные в реестре Windows).
#[tauri::command]
pub fn list_installed_apps(state: State<'_, AppState>) -> Result<Vec<InstalledApp>, String> {
    state.installs.list_installed()
}

/// Справочный список программ из реестра Windows (только чтение).
#[tauri::command]
pub fn scan_system_programs(state: State<'_, AppState>) -> Result<Vec<SystemProgram>, String> {
    state.installs.scan_system_programs()
}

/// Запуск установленного Portable-приложения.
#[tauri::command]
pub fn launch_installed(state: State<'_, AppState>, installed_id: String) -> Result<(), String> {
    state.installs.launch_installed(installed_id.trim())
}

/// Удаление установленной через App Hub программы (только после явного подтверждения).
#[tauri::command]
pub async fn uninstall_app(
    state: State<'_, AppState>,
    installed_id: String,
    confirmed: bool,
) -> Result<String, String> {
    let installs = state.installs.clone();
    let installed_id = installed_id.trim().to_string();
    tokio::task::spawn_blocking(move || installs.uninstall_app(&installed_id, confirmed))
        .await
        .map_err(|error| format!("Задача удаления завершилась ошибкой: {error}"))?
}

// ---------------------------------------------------------------------------
// Обновления и очередь операций (Этап 5)
// ---------------------------------------------------------------------------

/// Проверяет обновления установленных через App Hub программ по локальному
/// индексу пакетов (сеть не используется; версии сравниваются только при
/// надёжном разборе обеих строк). Событие проверки пишется в журнал.
#[tauri::command]
pub fn check_updates(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<UpdatesReport, String> {
    let mut db = lock_db(&state)?;
    ensure_imported(&app, &mut db)?;
    let target = compat_target(&state);
    let packages = state
        .packages
        .read()
        .map_err(|_| "Индекс пакетов недоступен.".to_string())?;
    let report = updates::check_updates(db.conn(), &packages, &target)?;
    drop(packages);
    updates::log_update_check(db.conn(), &report)?;
    Ok(report)
}

/// Текущее состояние очереди установки/обновления и её план.
#[tauri::command]
pub fn get_queue(state: State<'_, AppState>) -> Result<QueueState, String> {
    state.queue.state()
}

/// Добавляет пакет в очередь (установка или обновление установленной записи).
#[tauri::command]
pub fn add_queue_item(
    state: State<'_, AppState>,
    package_id: String,
    installed_id: Option<String>,
) -> Result<QueueState, String> {
    state
        .queue
        .add(package_id.trim(), installed_id.as_deref())
}

/// Убирает пункт из очереди (кроме выполняющегося).
#[tauri::command]
pub fn remove_queue_item(state: State<'_, AppState>, item_id: String) -> Result<QueueState, String> {
    state.queue.remove(item_id.trim())
}

/// Убирает завершённые, ошибочные и отменённые пункты очереди.
#[tauri::command]
pub fn clear_queue_finished(state: State<'_, AppState>) -> Result<QueueState, String> {
    state.queue.clear_finished()
}

/// Подтверждает план очереди и запускает пункты последовательно.
#[tauri::command]
pub fn confirm_queue(
    state: State<'_, AppState>,
    accept_risks: bool,
    special_item_ids: Vec<String>,
    backup_item_ids: Vec<String>,
) -> Result<QueueState, String> {
    state
        .queue
        .confirm(accept_risks, &special_item_ids, &backup_item_ids)
}

/// Отменяет ожидающие пункты и активную загрузку очереди.
#[tauri::command]
pub fn cancel_queue(state: State<'_, AppState>) -> Result<QueueState, String> {
    state.queue.cancel()
}

// ---------------------------------------------------------------------------
// Обновление самого App Hub (режим «только уведомление»)
// ---------------------------------------------------------------------------

/// Проверяет подписанный манифест обновления App Hub в официальном GitHub
/// Releases. Ничего не скачивает и не устанавливает: возвращает статус и
/// ссылку на страницу релиза. Сеть используется только по вызову из UI.
/// Открывает внешний HTTPS-адрес в браузере по умолчанию (замена плагина opener).
/// Допустимы только https-URL с полным доменом, без логина/пароля, IP и нестандартного порта.
#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    crate::installs::launcher::open_external_url(url.trim())
}

#[tauri::command]
pub async fn check_app_update(state: State<'_, AppState>) -> Result<AppUpdateReport, String> {
    let transport = state.app_update_transport.clone();
    Ok(app_update::check_for_update(transport.as_ref(), env!("CARGO_PKG_VERSION")).await)
}

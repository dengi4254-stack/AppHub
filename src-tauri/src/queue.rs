//! Очередь установки/обновления и пакетные операции (Этап 5).
//!
//! Очередь хранится в SQLite (`queue_items`), переживает перезапуск, а
//! подтверждённый запуск выполняет пункты последовательно: загрузка (или
//! повторное использование уже проверенного файла) → план установки →
//! подтверждённая операция → ожидание итога. Полный план с объёмом, местами
//! установки, предупреждениями и требованиями подтверждений строится заранее;
//! без явного подтверждения (включая отдельное для эвристик системного
//! поведения и согласие на резервную копию конфигурации) очередь не стартует.
//! Сторонние установщики EXE/MSI выполняются строго по одному.

use crate::catalog::compat::{CompatTarget, CompatibilityStatus};
use crate::catalog::repository;
use crate::clock;
use crate::downloads::manager::{
    self as downloads_manager, DownloadService, DownloadStatus, DownloadTask,
};
use crate::installs::manager::{
    self as installs_manager, ConfirmOptions, InstallService, InstalledApp, InstallStatus,
};
use crate::journal;
use crate::packages::{PackageIndex, PackageKind, PackageSpec};
use crate::storage::Database;
use crate::updates;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub const EVENT_NAME: &str = "queue://changed";
const FLAG_SHELL: &str = updates::FLAG_SHELL;
const FLAG_ADMIN: &str = updates::FLAG_ADMIN;

// ---------------------------------------------------------------------------
// Модели
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueAction {
    Install,
    Update,
}

impl QueueAction {
    pub fn code(self) -> &'static str {
        match self {
            QueueAction::Install => "install",
            QueueAction::Update => "update",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "install" => Some(QueueAction::Install),
            "update" => Some(QueueAction::Update),
            _ => None,
        }
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            QueueAction::Install => "Установка",
            QueueAction::Update => "Обновление",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueStatus {
    /// Ожидает подтверждения/запуска.
    Pending,
    /// Загружается пакет.
    Downloading,
    /// Проверка файла/выполнение установки или обновления.
    Installing,
    Completed,
    /// Операция завершилась, но успех не подтверждён.
    Unverified,
    Failed,
    /// Пункт пропущен (несовместимость, устаревший план и т. п.).
    Skipped,
    Cancelled,
}

impl QueueStatus {
    pub fn code(self) -> &'static str {
        match self {
            QueueStatus::Pending => "pending",
            QueueStatus::Downloading => "downloading",
            QueueStatus::Installing => "installing",
            QueueStatus::Completed => "completed",
            QueueStatus::Unverified => "unverified",
            QueueStatus::Failed => "failed",
            QueueStatus::Skipped => "skipped",
            QueueStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code {
            "pending" => QueueStatus::Pending,
            "downloading" => QueueStatus::Downloading,
            "installing" => QueueStatus::Installing,
            "completed" => QueueStatus::Completed,
            "unverified" => QueueStatus::Unverified,
            "failed" => QueueStatus::Failed,
            "skipped" => QueueStatus::Skipped,
            "cancelled" => QueueStatus::Cancelled,
            _ => return None,
        })
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            QueueStatus::Completed
                | QueueStatus::Unverified
                | QueueStatus::Failed
                | QueueStatus::Skipped
                | QueueStatus::Cancelled
        )
    }

    pub fn is_active(self) -> bool {
        matches!(
            self,
            QueueStatus::Downloading | QueueStatus::Installing
        )
    }
}

/// Строка очереди (таблица `queue_items`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueItem {
    pub id: String,
    pub position: u32,
    pub package_id: String,
    pub app_id: String,
    pub title: String,
    pub action: QueueAction,
    /// Тип пакета (`portable_zip` / `exe` / `msi`).
    pub kind: String,
    /// Версия пакета, которую планируется установить.
    pub version: String,
    pub installed_id: Option<String>,
    pub installed_version: Option<String>,
    pub status: QueueStatus,
    pub note: Option<String>,
    pub download_task_id: Option<String>,
    pub install_id: Option<String>,
    pub error: Option<String>,
    pub result: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
}

/// Пункт очереди с вычисленными для плана требованиями и предупреждениями.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueItemView {
    #[serde(flatten)]
    pub item: QueueItem,
    pub package_title: Option<String>,
    pub size_bytes: Option<u64>,
    pub planned_location: Option<String>,
    pub requires_risk_acceptance: bool,
    pub requires_special_confirmation: bool,
    pub special_flags: Vec<String>,
    pub warnings: Vec<String>,
    pub release_notes: Option<String>,
    pub license: Option<String>,
    pub license_warning: Option<String>,
    pub config_backup_paths: Vec<String>,
    /// Причина, по которой пункт нельзя запустить (для ожидающих пунктов).
    pub blocking_reason: Option<String>,
}

impl std::ops::Deref for QueueItemView {
    type Target = QueueItem;

    fn deref(&self) -> &Self::Target {
        &self.item
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueSpecialItem {
    pub id: String,
    pub title: String,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueBackupItem {
    pub id: String,
    pub title: String,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct QueueSummary {
    pub total: u32,
    pub pending: u32,
    pub active: u32,
    pub completed: u32,
    pub unverified: u32,
    pub failed: u32,
    pub skipped: u32,
    pub cancelled: u32,
    pub running: bool,
    pub can_confirm: bool,
    /// Суммарный объём загрузки по `size_bytes` индекса (оценка сверху).
    pub total_download_bytes: u64,
    pub unknown_size_items: u32,
    pub risk_item_ids: Vec<String>,
    pub risk_titles: Vec<String>,
    pub special_items: Vec<QueueSpecialItem>,
    pub backup_items: Vec<QueueBackupItem>,
    pub blockers: Vec<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueState {
    pub items: Vec<QueueItemView>,
    pub summary: QueueSummary,
    /// Корень папки Portable-приложений App Hub (для пояснений в плане).
    pub apps_root: String,
}

/// Получатель событий очереди (в приложении — Tauri-событие).
pub trait QueueNotifier: Send + Sync {
    fn notify(&self, state: &QueueState);
}

pub struct TauriQueueNotifier {
    app: AppHandle,
}

impl TauriQueueNotifier {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl QueueNotifier for TauriQueueNotifier {
    fn notify(&self, state: &QueueState) {
        let _ = self.app.emit(EVENT_NAME, state);
    }
}

// ---------------------------------------------------------------------------
// SQLite
// ---------------------------------------------------------------------------

const QUEUE_COLUMNS: &str = "id, position, package_id, app_id, title, action, kind, version, \
    installed_id, installed_version, status, note, download_task_id, install_id, error, result, \
    created_at, started_at, finished_at";

fn db_err(error: impl std::fmt::Display) -> String {
    format!("Ошибка базы данных очереди: {error}")
}

fn map_queue_item(row: &rusqlite::Row<'_>) -> rusqlite::Result<QueueItem> {
    let action: String = row.get(5)?;
    let status: String = row.get(10)?;
    Ok(QueueItem {
        id: row.get(0)?,
        position: row.get::<_, i64>(1)?.max(0) as u32,
        package_id: row.get(2)?,
        app_id: row.get(3)?,
        title: row.get(4)?,
        action: QueueAction::from_code(&action).unwrap_or(QueueAction::Install),
        kind: row.get(6)?,
        version: row.get(7)?,
        installed_id: row.get(8)?,
        installed_version: row.get(9)?,
        status: QueueStatus::from_code(&status).unwrap_or(QueueStatus::Failed),
        note: row.get(11)?,
        download_task_id: row.get(12)?,
        install_id: row.get(13)?,
        error: row.get(14)?,
        result: row.get(15)?,
        created_at: row.get(16)?,
        started_at: row.get(17)?,
        finished_at: row.get(18)?,
    })
}

pub(crate) fn list_queue_items(conn: &Connection) -> Result<Vec<QueueItem>, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {QUEUE_COLUMNS} FROM queue_items ORDER BY position ASC, rowid ASC"
        ))
        .map_err(db_err)?;
    let rows = stmt.query_map([], map_queue_item).map_err(db_err)?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(db_err)?);
    }
    Ok(items)
}

pub(crate) fn get_queue_item(conn: &Connection, item_id: &str) -> Result<Option<QueueItem>, String> {
    conn.query_row(
        &format!("SELECT {QUEUE_COLUMNS} FROM queue_items WHERE id = ?1"),
        params![item_id],
        map_queue_item,
    )
    .optional()
    .map_err(db_err)
}

fn insert_queue_item(conn: &Connection, item: &QueueItem) -> Result<(), String> {
    conn.execute(
        "INSERT INTO queue_items (id, position, package_id, app_id, title, action, kind, version, \
         installed_id, installed_version, status, note, download_task_id, install_id, error, result, \
         created_at, started_at, finished_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
        params![
            item.id,
            item.position as i64,
            item.package_id,
            item.app_id,
            item.title,
            item.action.code(),
            item.kind,
            item.version,
            item.installed_id,
            item.installed_version,
            item.status.code(),
            item.note,
            item.download_task_id,
            item.install_id,
            item.error,
            item.result,
            item.created_at,
            item.started_at,
            item.finished_at,
        ],
    )
    .map(|_| ())
    .map_err(db_err)
}

fn update_item_status(
    conn: &Connection,
    item_id: &str,
    status: QueueStatus,
    note: Option<&str>,
    download_task_id: Option<&str>,
    install_id: Option<&str>,
) -> Result<(), String> {
    conn.execute(
        "UPDATE queue_items SET status = ?1, note = ?2, \
         download_task_id = COALESCE(?3, download_task_id), \
         install_id = COALESCE(?4, install_id) WHERE id = ?5",
        params![status.code(), note, download_task_id, install_id, item_id],
    )
    .map(|_| ())
    .map_err(db_err)
}

fn finish_item_row(
    conn: &Connection,
    item_id: &str,
    status: QueueStatus,
    result: Option<&str>,
    error: Option<&str>,
    finished_at: &str,
) -> Result<(), String> {
    conn.execute(
        "UPDATE queue_items SET status = ?1, note = NULL, result = ?2, error = ?3, finished_at = ?4 \
         WHERE id = ?5",
        params![status.code(), result, error, finished_at, item_id],
    )
    .map(|_| ())
    .map_err(db_err)
}

fn renumber_queue(conn: &Connection) -> Result<(), String> {
    let items = list_queue_items(conn)?;
    for (index, item) in items.iter().enumerate() {
        let position = (index + 1) as i64;
        if item.position as i64 != position {
            conn.execute(
                "UPDATE queue_items SET position = ?1 WHERE id = ?2",
                params![position, item.id],
            )
            .map_err(db_err)?;
        }
    }
    Ok(())
}

/// Помечает прерванные активные пункты очереди как ошибочные при старте.
/// Ожидающие (`pending`) пункты остаются в очереди и требуют повторного подтверждения.
pub fn recover_interrupted_queue(conn: &Connection) -> Result<usize, String> {
    let now = clock::now_iso();
    let changed = conn
        .execute(
            "UPDATE queue_items SET status = 'failed', note = NULL, finished_at = ?1, \
             error = 'Операция очереди была прервана закрытием приложения. Проверьте установленные программы и при необходимости добавьте пункт заново.' \
             WHERE status IN ('downloading', 'installing')",
            params![now],
        )
        .map_err(db_err)?;
    if changed > 0 {
        let _ = journal::add(
            conn,
            "queue",
            "Прерваны операции очереди",
            &format!(
                "Пунктов: {changed}. Приложение было закрыто во время работы очереди; проверьте систему."
            ),
        );
    }
    Ok(changed)
}

// ---------------------------------------------------------------------------
// Сервис очереди
// ---------------------------------------------------------------------------

pub struct QueueService {
    db: Arc<Mutex<Database>>,
    packages: Arc<RwLock<PackageIndex>>,
    downloads: Arc<DownloadService>,
    installs: Arc<InstallService>,
    target: CompatTarget,
    notifier: Arc<dyn QueueNotifier>,
    seq: AtomicU64,
    running: AtomicBool,
    cancel: AtomicBool,
}

impl QueueService {
    pub fn new(
        db: Arc<Mutex<Database>>,
        packages: Arc<RwLock<PackageIndex>>,
        downloads: Arc<DownloadService>,
        installs: Arc<InstallService>,
        target: CompatTarget,
        notifier: Arc<dyn QueueNotifier>,
    ) -> Self {
        Self {
            db,
            packages,
            downloads,
            installs,
            target,
            notifier,
            seq: AtomicU64::new(0),
            running: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
        }
    }

    fn lock_db(&self) -> Result<std::sync::MutexGuard<'_, Database>, String> {
        self.db
            .lock()
            .map_err(|_| "База данных занята (блокировка повреждена).".to_string())
    }

    fn next_id(&self) -> String {
        let seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        format!("q-{}-{seq}", clock::now_unix_millis())
    }

    fn journal(&self, kind: &str, title: &str, detail: &str) {
        if let Ok(db) = self.lock_db() {
            let _ = journal::add(db.conn(), kind, title, detail);
        }
    }

    fn emit(&self) {
        if let Ok(state) = self.state() {
            self.notifier.notify(&state);
        }
    }

    pub fn state(&self) -> Result<QueueState, String> {
        let db = self.lock_db()?;
        let conn = db.conn();
        let packages = self
            .packages
            .read()
            .map_err(|_| "Индекс пакетов недоступен.".to_string())?;
        build_state(
            conn,
            &packages,
            &self.target,
            &self.installs.apps_root().display().to_string(),
            self.running.load(Ordering::SeqCst),
        )
    }

    /// Добавляет пакет в очередь. Если пакет уже установлен и в индексе есть
    /// более новая версия того же пакета — создаётся пункт «Обновление».
    pub fn add(&self, package_id: &str, installed_id: Option<&str>) -> Result<QueueState, String> {
        let package = {
            let packages = self
                .packages
                .read()
                .map_err(|_| "Индекс пакетов недоступен.".to_string())?;
            packages
                .find(package_id.trim())
                .cloned()
                .ok_or_else(|| format!("Пакет «{}» не найден в индексе пакетов.", package_id.trim()))?
        };
        if !matches!(
            package.kind,
            PackageKind::PortableZip | PackageKind::PortableExe | PackageKind::Exe | PackageKind::Msi
        ) {
            return Err(format!(
                "Пакеты типа «{}» пока не поддерживаются очередью установки.",
                package.kind.label_ru()
            ));
        }

        let now = clock::now_iso();
        let mut action = QueueAction::Install;
        let mut installed_link: Option<(String, String)> = None;
        {
            let db = self.lock_db()?;
            let installed = installs_manager::list_installed_apps(db.conn())?;
            let target_installed = match installed_id.map(str::trim).filter(|v| !v.is_empty()) {
                Some(id) => {
                    let app = installed
                        .iter()
                        .find(|app| app.id == id)
                        .cloned()
                        .ok_or_else(|| format!("Установленная программа «{id}» не найдена."))?;
                    Some(app)
                }
                None => installed
                    .iter()
                    .find(|app| app.app_id == package.app_id && app.package_id == package.id && app.kind == package.kind.code())
                    .cloned(),
            };
            if let Some(app) = target_installed {
                if app.app_id != package.app_id
                    || app.package_id != package.id
                    || app.kind != package.kind.code()
                {
                    return Err(
                        "Установленная запись не соответствует пакету — обновление невозможно."
                            .to_string(),
                    );
                }
                match updates::compare_versions(&app.version, &package.version) {
                    Some(std::cmp::Ordering::Less) => {
                        if package.kind.is_portable()
                            && app
                                .install_dir
                                .as_deref()
                                .map(|dir| !Path::new(dir).is_dir())
                                .unwrap_or(true)
                        {
                            return Err(
                                "Папка установки Portable-приложения не найдена — удалите запись и установите заново."
                                    .to_string(),
                            );
                        }
                        action = QueueAction::Update;
                        installed_link = Some((app.id.clone(), app.version.clone()));
                    }
                    Some(_) => {
                        return Err(format!(
                            "«{}» уже установлено (версия {}); обновление не требуется.",
                            package.title, app.version
                        ));
                    }
                    None => {
                        return Err(format!(
                            "Не удалось надёжно сравнить установленную версию «{}» и версию пакета «{}» — добавление в очередь невозможно.",
                            app.version, package.version
                        ));
                    }
                }
            }

            let items = list_queue_items(db.conn())?;
            if let Some(active) = items.iter().find(|item| {
                item.package_id == package.id && !item.status.is_terminal()
            }) {
                return Err(format!(
                    "Пакет «{}» уже в очереди ({}).",
                    package.title,
                    if active.status == QueueStatus::Pending {
                        "ожидает запуска"
                    } else {
                        "выполняется"
                    }
                ));
            }
            for item in items
                .iter()
                .filter(|item| item.package_id == package.id && item.status.is_terminal())
            {
                db.conn()
                    .execute("DELETE FROM queue_items WHERE id = ?1", params![item.id])
                    .map_err(db_err)?;
            }
            let next_position = items
                .iter()
                .map(|item| item.position)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            let item = QueueItem {
                id: self.next_id(),
                position: next_position,
                package_id: package.id.clone(),
                app_id: package.app_id.clone(),
                title: package.title.clone(),
                action,
                kind: package.kind.code().to_string(),
                version: package.version.clone(),
                installed_id: installed_link.as_ref().map(|(id, _)| id.clone()),
                installed_version: installed_link.as_ref().map(|(_, version)| version.clone()),
                status: QueueStatus::Pending,
                note: None,
                download_task_id: None,
                install_id: None,
                error: None,
                result: None,
                created_at: now.clone(),
                started_at: None,
                finished_at: None,
            };
            insert_queue_item(db.conn(), &item)?;
            renumber_queue(db.conn())?;
        }
        self.journal(
            "queue",
            &format!("В очередь добавлено: {} ({})", package.title, package.version),
            &format!(
                "Действие: {}. Пакет {} · версия {}{}. Очередь хранится в SQLite; запуск — только после подтверждения плана.",
                action.label_ru(),
                package.id,
                package.version,
                installed_link
                    .as_ref()
                    .map(|(_, version)| format!(" (установлена версия {version})"))
                    .unwrap_or_default()
            ),
        );
        self.emit();
        self.state()
    }

    /// Удаляет пункт из очереди (нельзя удалить выполняющийся).
    pub fn remove(&self, item_id: &str) -> Result<QueueState, String> {
        let title = {
            let db = self.lock_db()?;
            let item = get_queue_item(db.conn(), item_id)?
                .ok_or_else(|| format!("Пункт очереди «{item_id}» не найден."))?;
            if item.status.is_active() {
                return Err(
                    "Пункт уже выполняется — дождитесь завершения загрузки или установки."
                        .to_string(),
                );
            }
            db.conn()
                .execute("DELETE FROM queue_items WHERE id = ?1", params![item_id])
                .map_err(db_err)?;
            renumber_queue(db.conn())?;
            item.title
        };
        self.journal(
            "queue",
            &format!("Удалено из очереди: {title}"),
            "Пункт удалён до запуска или после завершения; файлы и установленные программы не изменялись.",
        );
        self.emit();
        self.state()
    }

    /// Удаляет завершённые/ошибочные/отменённые пункты, оставляя ожидающие и активные.
    pub fn clear_finished(&self) -> Result<QueueState, String> {
        let removed = {
            let db = self.lock_db()?;
            let count = db
                .conn()
                .execute(
                    "DELETE FROM queue_items WHERE status IN ('completed', 'unverified', 'failed', 'skipped', 'cancelled')",
                    [],
                )
                .map_err(db_err)?;
            renumber_queue(db.conn())?;
            count
        };
        if removed > 0 {
            self.journal(
                "queue",
                "Очередь: завершённые пункты убраны",
                &format!("Удалено записей: {removed}. Установленные программы и журнал операций сохранены."),
            );
            self.emit();
        }
        self.state()
    }

    /// Подтверждает план и запускает очередь последовательно.
    pub fn confirm(
        self: &Arc<Self>,
        accept_risks: bool,
        special_item_ids: &[String],
        backup_item_ids: &[String],
    ) -> Result<QueueState, String> {
        if self.running.load(Ordering::SeqCst) {
            return Err("Очередь уже выполняется.".to_string());
        }
        let plan = self.state()?;
        let pending: Vec<&QueueItemView> = plan
            .items
            .iter()
            .filter(|item| item.item.status == QueueStatus::Pending)
            .collect();
        if pending.is_empty() {
            return Err("В очереди нет ожидающих пунктов.".to_string());
        }
        if !plan.summary.blockers.is_empty() {
            return Err(format!(
                "Очередь нельзя запустить: {}",
                plan.summary.blockers.join("; ")
            ));
        }

        let pending_ids: HashSet<&str> = pending.iter().map(|item| item.item.id.as_str()).collect();
        if !plan.summary.risk_item_ids.is_empty() && !accept_risks {
            return Err(format!(
                "Нужно подтвердить предупреждения о рисках для: {}.",
                plan.summary.risk_titles.join(", ")
            ));
        }
        let required_special: Vec<&QueueSpecialItem> = plan.summary.special_items.iter().collect();
        let confirmed_special: HashSet<&str> = special_item_ids.iter().map(String::as_str).collect();
        for id in &confirmed_special {
            if !pending_ids.contains(id) {
                return Err(format!("Неизвестный пункт отдельного подтверждения: «{id}»."));
            }
        }
        let missing_special: Vec<&str> = required_special
            .iter()
            .filter(|entry| !confirmed_special.contains(entry.id.as_str()))
            .map(|entry| entry.title.as_str())
            .collect();
        if !missing_special.is_empty() {
            return Err(format!(
                "Нужно отдельно подтвердить возможное изменение системного поведения для: {}.",
                missing_special.join(", ")
            ));
        }

        let backup_allowed: HashSet<&str> = plan
            .summary
            .backup_items
            .iter()
            .map(|entry| entry.id.as_str())
            .collect();
        let backup_set: HashSet<String> = backup_item_ids
            .iter()
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
            .collect();
        for id in &backup_set {
            if !backup_allowed.contains(id.as_str()) {
                return Err(format!(
                    "Для пункта «{id}» резервная копия конфигурации не предусмотрена."
                ));
            }
        }

        self.cancel.store(false, Ordering::SeqCst);
        self.running.store(true, Ordering::SeqCst);
        let item_ids: Vec<String> = pending.iter().map(|item| item.item.id.clone()).collect();
        let special_set: HashSet<String> = confirmed_special.into_iter().map(str::to_string).collect();
        let summary = plan.summary.clone();
        self.journal(
            "queue",
            &format!("Очередь подтверждена и запущена: пунктов {}", item_ids.len()),
            &format!(
                "Порядок последовательный. Принятие рисков: {} · отдельных подтверждений: {} · резервных копий конфигурации: {}. Объём загрузки по индексу: {} байт. Подтверждённые вложения: {}.",
                if accept_risks { "да" } else { "нет" },
                special_set.len(),
                backup_set.len(),
                summary.total_download_bytes,
                backup_set.iter().cloned().collect::<Vec<_>>().join(", ")
            ),
        );
        self.emit();
        let service = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            run_queue(service, item_ids, special_set, backup_set).await;
        });
        self.state()
    }

    /// Отменяет ожидающие пункты и активную загрузку; уже запущенный
    /// сторонний установщик завершается в своём окне.
    pub fn cancel(&self) -> Result<QueueState, String> {
        let (was_running, download_to_cancel) = {
            let db = self.lock_db()?;
            let items = list_queue_items(db.conn())?;
            let active_download = items
                .iter()
                .find(|item| item.status == QueueStatus::Downloading)
                .and_then(|item| item.download_task_id.clone());
            let has_work = items.iter().any(|item| {
                item.status == QueueStatus::Pending || item.status.is_active()
            });
            if !has_work {
                return Err("В очереди нет ожидающих или выполняющихся пунктов.".to_string());
            }
            (self.running.load(Ordering::SeqCst), active_download)
        };
        if was_running {
            self.cancel.store(true, Ordering::SeqCst);
        }
        if let Some(task_id) = download_to_cancel {
            let _ = self.downloads.cancel(&task_id);
        }
        let now = clock::now_iso();
        let cancelled = {
            let db = self.lock_db()?;
            let count = db
                .conn()
                .execute(
                    "UPDATE queue_items SET status = 'cancelled', note = NULL, result = 'Очередь отменена до запуска.', \
                     finished_at = ?1, error = NULL WHERE status = 'pending'",
                    params![now],
                )
                .map_err(db_err)?;
            count
        };
        self.journal(
            "queue",
            "Очередь отменена",
            &format!(
                "Ожидающих пунктов отменено: {cancelled}.{}",
                if was_running {
                    " Активная загрузка отменяется; уже запущенный установщик завершается в своём окне и не прерывается принудительно."
                } else {
                    ""
                }
            ),
        );
        self.emit();
        self.state()
    }
}

// ---------------------------------------------------------------------------
// План и вычисление требований
// ---------------------------------------------------------------------------

fn package_license_warning(package_license: Option<&str>, catalog_license: &str) -> Option<String> {
    let clean = |value: &str| {
        let text = value.trim();
        if text.is_empty() || text.eq_ignore_ascii_case("unknown") {
            None
        } else {
            Some(text.to_string())
        }
    };
    let package_value = clean(package_license?)?;
    let catalog_value = clean(catalog_license)?;
    if package_value.eq_ignore_ascii_case(&catalog_value) {
        None
    } else {
        Some(format!(
            "Лицензия пакета «{package_value}» отличается от указанной в каталоге «{catalog_value}» — проверьте перед установкой."
        ))
    }
}

fn find_reusable_download<'a>(
    tasks: &'a [DownloadTask],
    package: &PackageSpec,
) -> Option<&'a DownloadTask> {
    let mut candidates: Vec<&DownloadTask> = tasks
        .iter()
        .filter(|task| {
            task.package_id == package.id
                && task.version == package.version
                && matches!(
                    task.status,
                    DownloadStatus::Verified | DownloadStatus::UnverifiedChecksum
                )
        })
        .filter(|task| {
            task.file_path
                .as_deref()
                .map(|path| Path::new(path).is_file())
                .unwrap_or(false)
        })
        .collect();
    candidates.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| b.id.cmp(&a.id))
    });
    candidates.into_iter().find(|task| match &package.sha256 {
        Some(expected) => task
            .actual_sha256
            .as_deref()
            .map(|actual| actual.eq_ignore_ascii_case(expected.trim()))
            .unwrap_or(false),
        None => true,
    })
}

struct PendingEval {
    package_title: Option<String>,
    size_bytes: Option<u64>,
    planned_location: Option<String>,
    requires_risk_acceptance: bool,
    requires_special_confirmation: bool,
    special_flags: Vec<String>,
    warnings: Vec<String>,
    release_notes: Option<String>,
    license: Option<String>,
    license_warning: Option<String>,
    config_backup_paths: Vec<String>,
    blocking_reason: Option<String>,
}

fn evaluate_item(
    conn: &Connection,
    packages: &PackageIndex,
    target: &CompatTarget,
    apps_root: &Path,
    item: &QueueItem,
    downloads: &[DownloadTask],
    installed: &[InstalledApp],
) -> Result<PendingEval, String> {
    let mut eval = PendingEval {
        package_title: None,
        size_bytes: None,
        planned_location: None,
        requires_risk_acceptance: false,
        requires_special_confirmation: false,
        special_flags: Vec::new(),
        warnings: Vec::new(),
        release_notes: None,
        license: None,
        license_warning: None,
        config_backup_paths: Vec::new(),
        blocking_reason: None,
    };
    let Some(package) = packages.find(&item.package_id) else {
        eval.blocking_reason = Some("Пакет больше не описан в индексе пакетов.".to_string());
        return Ok(eval);
    };
    eval.package_title = Some(package.title.clone());
    eval.size_bytes = package.size_bytes;
    eval.release_notes = package
        .release_notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    eval.license = package
        .license
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    eval.config_backup_paths = package.config_paths.clone();
    let installed_entry = item
        .installed_id
        .as_deref()
        .and_then(|id| installed.iter().find(|app| app.id == id));
    eval.planned_location = Some(if package.kind.is_portable() {
        installed_entry
            .and_then(|app| app.install_dir.clone())
            .unwrap_or_else(|| {
                installs_manager::default_target_dir(apps_root, &package.app_id, &package.id)
                    .display()
                    .to_string()
            })
    } else {
        "Выбирает установщик (обычно Program Files)".to_string()
    });

    let catalog = repository::get_app(conn, &item.app_id, target)?;
    if let Some(app_item) = &catalog {
        let app = &app_item.app;
        eval.special_flags = app
            .review_flags
            .iter()
            .filter(|flag| *flag == FLAG_SHELL || *flag == FLAG_ADMIN)
            .cloned()
            .collect();
        eval.requires_special_confirmation = !eval.special_flags.is_empty();
        if eval.special_flags.iter().any(|flag| flag == FLAG_SHELL) {
            eval.warnings.push(
                "Каталог отмечает: возможно изменение оболочки или рабочего стола (эвристика каталога)."
                    .to_string(),
            );
        }
        if eval.special_flags.iter().any(|flag| flag == FLAG_ADMIN) {
            eval.warnings.push(
                "Каталог отмечает: возможны права администратора или служба (эвристика каталога)."
                    .to_string(),
            );
        }
        if let Some(warning) = package_license_warning(package.license.as_deref(), &app.license) {
            eval.license_warning = Some(warning.clone());
            eval.warnings.push(warning);
        }
    }

    if !matches!(
        package.kind,
        PackageKind::PortableZip | PackageKind::PortableExe | PackageKind::Exe | PackageKind::Msi
    ) {
        eval.blocking_reason = Some(format!(
            "Тип пакета «{}» не поддерживается очередью.",
            package.kind.label_ru()
        ));
        return Ok(eval);
    }
    if package.kind == PackageKind::PortableZip
        && package
            .executable
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
    {
        eval.warnings.push(
            "В описании пакета не указан файл запуска (executable) — Portable-установка не сможет подтвердить успех и запуск из App Hub."
                .to_string(),
        );
    }

    match &catalog {
        None => {
            eval.blocking_reason = Some(
                "Приложение не найдено в каталоге — совместимость не проверена.".to_string(),
            );
            return Ok(eval);
        }
        Some(app_item) => {
            if app_item.compatibility.status == CompatibilityStatus::Incompatible {
                eval.blocking_reason = Some(format!(
                    "Приложение несовместимо с текущей системой по данным каталога: {}",
                    app_item.compatibility.reasons.join(" ")
                ));
                return Ok(eval);
            }
            if app_item.compatibility.status == CompatibilityStatus::NeedsVerification {
                eval.warnings.push(
                    "Совместимость с текущей системой требует проверки (по данным каталога)."
                        .to_string(),
                );
            }
        }
    }

    match item.action {
        QueueAction::Install => {
            if let Some(existing) = installed.iter().find(|app| {
                app.app_id == package.app_id && app.package_id == package.id
            }) {
                eval.blocking_reason = Some(format!(
                    "Уже установлено через App Hub (версия {}); удалите запись или выберите обновление.",
                    existing.version
                ));
                return Ok(eval);
            }
        }
        QueueAction::Update => {
            let Some(app) = installed_entry else {
                eval.blocking_reason =
                    Some("Запись обновляемой программы не найдена в реестре App Hub.".to_string());
                return Ok(eval);
            };
            if app.app_id != package.app_id
                || app.package_id != package.id
                || app.kind != package.kind.code()
            {
                eval.blocking_reason =
                    Some("Установленная запись не соответствует пакету.".to_string());
                return Ok(eval);
            }
            match updates::compare_versions(&app.version, &package.version) {
                Some(std::cmp::Ordering::Less) => {}
                Some(_) => {
                    eval.blocking_reason = Some(format!(
                        "Версия в индексе ({}) не новее установленной ({}) — обновление не требуется.",
                        package.version, app.version
                    ));
                    return Ok(eval);
                }
                None => {
                    eval.blocking_reason = Some(format!(
                        "Не удалось надёжно сравнить версии «{}» и «{}».",
                        app.version, package.version
                    ));
                    return Ok(eval);
                }
            }
            if package.kind.is_portable()
                && app
                    .install_dir
                    .as_deref()
                    .map(|dir| !Path::new(dir).is_dir())
                    .unwrap_or(true)
            {
                eval.blocking_reason =
                    Some("Папка установки Portable-приложения не найдена.".to_string());
                return Ok(eval);
            }
        }
    }

    // Риски: если уже есть проверенный файл нужной версии — оцениваем по нему;
    // иначе файл будет скачан заново, и подпись до загрузки неизвестна, поэтому
    // план консервативно требует принятия возможного риска.
    match find_reusable_download(downloads, package) {
        Some(task) => {
            let checksum_verified = task.status == DownloadStatus::Verified
                && task.actual_sha256.as_deref().map(|value| !value.trim().is_empty()).unwrap_or(false);
            eval.requires_risk_acceptance = !checksum_verified
                || !matches!(
                    task.signature_status,
                    crate::downloads::integrity::SignatureStatus::Trusted
                );
            if !checksum_verified {
                eval.warnings.push(
                    "Контрольная сумма SHA-256 не подтверждена — требуется принятие риска."
                        .to_string(),
                );
            }
            match task.signature_status {
                crate::downloads::integrity::SignatureStatus::Unsigned => eval.warnings.push(
                    "Файл не подписан (Authenticode) — издатель не подтверждён; требуется принятие риска."
                        .to_string(),
                ),
                crate::downloads::integrity::SignatureStatus::Unknown => eval.warnings.push(
                    "Подпись Authenticode не проверялась; требуется принятие риска.".to_string(),
                ),
                crate::downloads::integrity::SignatureStatus::Invalid => {
                    eval.warnings.push(
                        "Подпись Authenticode недействительна — установка будет заблокирована."
                            .to_string(),
                    );
                }
                crate::downloads::integrity::SignatureStatus::Trusted => {}
            }
        }
        None => {
            eval.requires_risk_acceptance = true;
            eval.warnings.push(
                "Файл будет скачан заново: подпись Authenticode до загрузки не проверена; подтвердите принятие возможного риска (если сумма не опубликована или подпись не доверенная, установка без этого невозможна)."
                    .to_string(),
            );
        }
    }

    Ok(eval)
}

fn build_state(
    conn: &Connection,
    packages: &PackageIndex,
    target: &CompatTarget,
    apps_root: &str,
    running: bool,
) -> Result<QueueState, String> {
    let items = list_queue_items(conn)?;
    let downloads = downloads_manager::list_tasks(conn)?;
    let installed = installs_manager::list_installed_apps(conn)?;
    let mut views = Vec::with_capacity(items.len());
    let mut summary = QueueSummary {
        running,
        ..QueueSummary::default()
    };
    for item in items {
        let eval = evaluate_item(
            conn,
            packages,
            target,
            Path::new(apps_root),
            &item,
            &downloads,
            &installed,
        )?;
        let is_pending = item.status == QueueStatus::Pending;
        match item.status {
            QueueStatus::Pending => summary.pending += 1,
            QueueStatus::Downloading | QueueStatus::Installing => summary.active += 1,
            QueueStatus::Completed => summary.completed += 1,
            QueueStatus::Unverified => summary.unverified += 1,
            QueueStatus::Failed => summary.failed += 1,
            QueueStatus::Skipped => summary.skipped += 1,
            QueueStatus::Cancelled => summary.cancelled += 1,
        }
        if is_pending {
            if let Some(reason) = &eval.blocking_reason {
                summary
                    .blockers
                    .push(format!("{}: {reason}", item.title));
            }
            if eval.requires_risk_acceptance {
                summary.risk_item_ids.push(item.id.clone());
                summary.risk_titles.push(item.title.clone());
            }
            if eval.requires_special_confirmation {
                summary.special_items.push(QueueSpecialItem {
                    id: item.id.clone(),
                    title: item.title.clone(),
                    flags: eval.special_flags.clone(),
                });
            }
            if !eval.config_backup_paths.is_empty() && item.action == QueueAction::Update {
                summary.backup_items.push(QueueBackupItem {
                    id: item.id.clone(),
                    title: item.title.clone(),
                    paths: eval.config_backup_paths.clone(),
                });
            }
            match eval.size_bytes {
                Some(size) => summary.total_download_bytes = summary.total_download_bytes.saturating_add(size),
                None => summary.unknown_size_items += 1,
            }
        }
        let view = QueueItemView {
            item,
            package_title: eval.package_title,
            size_bytes: eval.size_bytes,
            planned_location: eval.planned_location,
            requires_risk_acceptance: eval.requires_risk_acceptance,
            requires_special_confirmation: eval.requires_special_confirmation,
            special_flags: eval.special_flags,
            warnings: eval.warnings,
            release_notes: eval.release_notes,
            license: eval.license,
            license_warning: eval.license_warning,
            config_backup_paths: eval.config_backup_paths,
            blocking_reason: if is_pending { eval.blocking_reason } else { None },
        };
        views.push(view);
    }
    summary.total = views.len() as u32;
    summary.can_confirm = summary.pending > 0 && summary.blockers.is_empty() && !summary.running;
    summary.notes = vec![
        "Объём загрузки — оценка сверху по size_bytes из индекса; уже скачанный и проверенный файл нужной версии повторно не загружается."
            .to_string(),
        "Зависимости в индексе пакетов не описаны — проверьте карточку приложения."
            .to_string(),
        "Portable ZIP распаковывается в папку App Hub без прав администратора; EXE/MSI-установщики выполняются по одному, могут запросить UAC и перезагрузку Windows."
            .to_string(),
        "Совместимость считается по черновику каталога (windows.* и architectures); «не проверено» не означает совместимость."
            .to_string(),
    ];
    Ok(QueueState {
        items: views,
        summary,
        apps_root: apps_root.to_string(),
    })
}

// ---------------------------------------------------------------------------
// Последовательное выполнение очереди
// ---------------------------------------------------------------------------

struct QueueOutcome {
    status: QueueStatus,
    result: Option<String>,
    error: Option<String>,
}

impl QueueOutcome {
    fn completed(result: Option<String>) -> Self {
        Self {
            status: QueueStatus::Completed,
            result,
            error: None,
        }
    }

    fn unverified(result: Option<String>) -> Self {
        Self {
            status: QueueStatus::Unverified,
            result,
            error: None,
        }
    }

    fn failed(error: String) -> Self {
        Self {
            status: QueueStatus::Failed,
            result: None,
            error: Some(error),
        }
    }

    fn skipped(reason: String) -> Self {
        Self {
            status: QueueStatus::Skipped,
            result: Some(reason),
            error: None,
        }
    }

    fn cancelled(result: String) -> Self {
        Self {
            status: QueueStatus::Cancelled,
            result: Some(result),
            error: None,
        }
    }
}

async fn run_queue(
    service: Arc<QueueService>,
    item_ids: Vec<String>,
    special_ids: HashSet<String>,
    backup_ids: HashSet<String>,
) {
    for item_id in &item_ids {
        if service.cancel.load(Ordering::SeqCst) {
            let now = clock::now_iso();
            let _ = service
                .lock_db()
                .and_then(|db| {
                    finish_item_row(
                        db.conn(),
                        item_id,
                        QueueStatus::Cancelled,
                        Some("Очередь отменена до запуска."),
                        None,
                        &now,
                    )
                });
            service.emit();
            continue;
        }
        let current = {
            let db = match service.lock_db() {
                Ok(db) => db,
                Err(message) => {
                    service.running.store(false, Ordering::SeqCst);
                    service.journal("queue", "Ошибка очереди", &message);
                    service.emit();
                    return;
                }
            };
            match get_queue_item(db.conn(), item_id) {
                Ok(Some(item)) => item,
                _ => continue,
            }
        };
        if current.status != QueueStatus::Pending {
            continue;
        }
        let outcome = run_queue_item(&service, &current, &special_ids, &backup_ids).await;
        finish_queue_item(&service, &current, outcome);
    }
    service.running.store(false, Ordering::SeqCst);
    let summary_text = {
        let db = service.lock_db().ok();
        match db {
            Some(db) => match list_queue_items(db.conn()) {
                Ok(items) => {
                    let count = |status: QueueStatus| {
                        items.iter().filter(|item| item.status == status).count()
                    };
                    format!(
                        "Выполнено: {} · с замечаниями: {} · ошибок: {} · пропущено: {} · отменено: {}.",
                        count(QueueStatus::Completed),
                        count(QueueStatus::Unverified),
                        count(QueueStatus::Failed),
                        count(QueueStatus::Skipped),
                        count(QueueStatus::Cancelled)
                    )
                }
                Err(_) => "Итог очереди недоступен.".to_string(),
            },
            None => "Итог очереди недоступен.".to_string(),
        }
    };
    service.journal("queue", "Очередь завершена", &summary_text);
    service.emit();
}

async fn run_queue_item(
    service: &Arc<QueueService>,
    item: &QueueItem,
    special_ids: &HashSet<String>,
    backup_ids: &HashSet<String>,
) -> QueueOutcome {
    let package = {
        let packages = match service.packages.read() {
            Ok(packages) => packages,
            Err(_) => return QueueOutcome::failed("Индекс пакетов недоступен.".to_string()),
        };
        match packages.find(&item.package_id) {
            Some(package) => package.clone(),
            None => {
                return QueueOutcome::skipped(
                    "Пакет больше не описан в индексе пакетов — пункт пропущен.".to_string(),
                );
            }
        }
    };

    // Повторная проверка плана перед каждым пунктом: каталог/версии/блокировки.
    let plan_check = match service.state() {
        Ok(state) => state.items.into_iter().find(|view| view.item.id == item.id),
        Err(message) => return QueueOutcome::failed(message),
    };
    let Some(view) = plan_check else {
        return QueueOutcome::skipped("Пункт очереди не найден.".to_string());
    };
    if let Some(reason) = view.blocking_reason {
        return QueueOutcome::skipped(format!("Пункт пропущен: {reason}"));
    }

    let now = clock::now_iso();
    let started_at = item.started_at.clone().unwrap_or(now);
    // Отмечаем начало работы пункта (started_at).
    if let Ok(db) = service.lock_db() {
        let _ = db.conn().execute(
            "UPDATE queue_items SET started_at = COALESCE(started_at, ?1) WHERE id = ?2",
            params![started_at, item.id],
        );
    }

    // 1. Ищем уже проверенный файл нужной версии; иначе скачиваем.
    let existing_download = {
        let db = match service.lock_db() {
            Ok(db) => db,
            Err(message) => return QueueOutcome::failed(message),
        };
        match downloads_manager::list_tasks(db.conn()) {
            Ok(tasks) => find_reusable_download(&tasks, &package).map(|task| task.id.clone()),
            Err(message) => return QueueOutcome::failed(message),
        }
    };
    let download_id = match existing_download {
        Some(id) => {
            if let Ok(db) = service.lock_db() {
                let _ = update_item_status(
                    db.conn(),
                    &item.id,
                    QueueStatus::Downloading,
                    Some("Используется уже скачанный и проверенный файл."),
                    Some(&id),
                    None,
                );
            }
            service.emit();
            id
        }
        None => {
            let task = match service.downloads.start(&package.id) {
                Ok(task) => task,
                Err(message) => {
                    return QueueOutcome::failed(format!("Не удалось начать загрузку: {message}"));
                }
            };
            if let Ok(db) = service.lock_db() {
                let _ = update_item_status(
                    db.conn(),
                    &item.id,
                    QueueStatus::Downloading,
                    Some("Загрузка пакета…"),
                    Some(&task.id),
                    None,
                );
            }
            service.emit();
            let mut requested_cancel = false;
            loop {
                if service.cancel.load(Ordering::SeqCst) && !requested_cancel {
                    requested_cancel = true;
                    let _ = service.downloads.cancel(&task.id);
                }
                let current = match service.downloads.get(&task.id) {
                    Ok(Some(task)) => task,
                    Ok(None) => {
                        return QueueOutcome::failed("Задача загрузки не найдена.".to_string());
                    }
                    Err(message) => return QueueOutcome::failed(message),
                };
                match current.status {
                    DownloadStatus::Queued
                    | DownloadStatus::Downloading
                    | DownloadStatus::Verifying => {
                        tokio::time::sleep(Duration::from_millis(120)).await;
                    }
                    DownloadStatus::Verified | DownloadStatus::UnverifiedChecksum => {
                        break current.id;
                    }
                    DownloadStatus::Cancelled => {
                        return QueueOutcome::cancelled("Загрузка отменена.".to_string());
                    }
                    _ => {
                        let detail = current.error.clone().unwrap_or_else(|| {
                            format!("Загрузка завершилась со статусом «{}».", current.status.label_ru())
                        });
                        return QueueOutcome::failed(format!(
                            "Загрузка пакета не удалась: {detail} Чтобы повторить, добавьте пункт в очередь заново."
                        ));
                    }
                }
            }
        }
    };

    if service.cancel.load(Ordering::SeqCst) {
        return QueueOutcome::cancelled("Очередь отменена до установки.".to_string());
    }

    // 2. План установки/обновления по проверенному файлу.
    if let Ok(db) = service.lock_db() {
        let _ = update_item_status(
            db.conn(),
            &item.id,
            QueueStatus::Installing,
            Some("Подготовка установки…"),
            Some(&download_id),
            None,
        );
    }
    service.emit();
    let plan = match item.action {
        QueueAction::Install => service.installs.prepare(&package.id, Some(&download_id)),
        QueueAction::Update => {
            let Some(installed_id) = item.installed_id.as_deref() else {
                return QueueOutcome::failed("Не указана обновляемая запись.".to_string());
            };
            service
                .installs
                .prepare_update(&package.id, Some(&download_id), installed_id)
        }
    };
    let plan = match plan {
        Ok(plan) => plan,
        Err(message) => return QueueOutcome::failed(message),
    };
    if let Ok(db) = service.lock_db() {
        let _ = update_item_status(
            db.conn(),
            &item.id,
            QueueStatus::Installing,
            Some("Выполняется установка…"),
            Some(&download_id),
            Some(&plan.id),
        );
    }
    service.emit();

    let special_confirmed = special_ids.contains(&item.id);
    let backup_config = backup_ids.contains(&item.id);
    let started = service.installs.confirm(
        &plan.id,
        ConfirmOptions {
            accept_risks: true,
            accept_special: special_confirmed,
            target_dir: None,
            backup_config,
        },
    );
    if let Err(message) = started {
        let _ = service.installs.cancel(&plan.id);
        return QueueOutcome::failed(message);
    }

    // 3. Ожидание итога операции установки.
    loop {
        let task = match service.installs.get(&plan.id) {
            Ok(Some(task)) => task,
            Ok(None) => return QueueOutcome::failed("Операция установки не найдена.".to_string()),
            Err(message) => return QueueOutcome::failed(message),
        };
        match task.status {
            InstallStatus::Planned
            | InstallStatus::Extracting
            | InstallStatus::Launching => {
                if let Ok(db) = service.lock_db() {
                    let note = if task.status == InstallStatus::Extracting {
                        "Распаковка Portable ZIP…"
                    } else if task.status == InstallStatus::Launching {
                        "Ожидается завершение установщика в его окне…"
                    } else {
                        "Подготовка установки…"
                    };
                    let _ = update_item_status(db.conn(), &item.id, QueueStatus::Installing, Some(note), None, None);
                }
                service.emit();
                tokio::time::sleep(Duration::from_millis(120)).await;
            }
            InstallStatus::Completed => {
                return QueueOutcome::completed(task.result.or_else(|| Some("Операция завершена.".to_string())));
            }
            InstallStatus::CompletedUnverified => {
                return QueueOutcome::unverified(task.result.or_else(|| {
                    Some("Операция завершена, но успех не подтверждён — проверьте результат вручную.".to_string())
                }));
            }
            InstallStatus::Cancelled => {
                return QueueOutcome::cancelled(
                    task.result
                        .or(task.error)
                        .unwrap_or_else(|| "Операция отменена.".to_string()),
                );
            }
            InstallStatus::Failed => {
                return QueueOutcome::failed(
                    task.error
                        .or(task.result)
                        .unwrap_or_else(|| "Операция завершилась ошибкой.".to_string()),
                );
            }
        }
    }
}

fn finish_queue_item(service: &Arc<QueueService>, item: &QueueItem, outcome: QueueOutcome) {
    let now = clock::now_iso();
    let updated = {
        let Ok(db) = service.lock_db() else {
            return;
        };
        let result = finish_item_row(
            db.conn(),
            &item.id,
            outcome.status,
            outcome.result.as_deref(),
            outcome.error.as_deref(),
            &now,
        );
        if let Err(message) = result {
            service.journal("queue", "Ошибка записи итога очереди", &message);
        }
        get_queue_item(db.conn(), &item.id).ok().flatten()
    };
    let title = updated
        .as_ref()
        .map(|current| current.title.clone())
        .unwrap_or_else(|| item.title.clone());
    let detail = match (&outcome.result, &outcome.error) {
        (_, Some(error)) => error.clone(),
        (Some(result), None) => result.clone(),
        (None, None) => String::new(),
    };
    match (item.action, outcome.status) {
        (QueueAction::Update, QueueStatus::Completed) => {
            service.journal("update", &format!("Обновлено: {title}"), &detail);
        }
        (QueueAction::Update, QueueStatus::Unverified) => {
            service.journal("update", &format!("Обновление не подтверждено: {title}"), &detail);
        }
        (QueueAction::Update, QueueStatus::Failed) => {
            service.journal("update", &format!("Ошибка обновления: {title}"), &detail);
        }
        (QueueAction::Update, QueueStatus::Cancelled) => {
            service.journal("update", &format!("Обновление отменено: {title}"), &detail);
        }
        (_, QueueStatus::Skipped) => {
            service.journal("queue", &format!("Пропущено в очереди: {title}"), &detail);
        }
        (_, QueueStatus::Failed) => {
            // Для установок ошибка установщика уже пишется менеджером установки;
            // здесь фиксируем только ошибки этапа загрузки/подготовки очереди.
            if updated
                .as_ref()
                .map(|current| current.install_id.is_none())
                .unwrap_or(true)
            {
                service.journal("queue", &format!("Ошибка в очереди: {title}"), &detail);
            }
        }
        (_, QueueStatus::Cancelled) => {
            if updated
                .as_ref()
                .map(|current| current.install_id.is_none())
                .unwrap_or(false)
            {
                service.journal("queue", &format!("Отменено в очереди: {title}"), &detail);
            }
        }
        _ => {}
    }
    service.emit();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloads::integrity::{self, SignatureCheck, SignatureStatus, SignatureVerifier};
    use crate::downloads::manager::DownloadNotifier;
    use crate::downloads::transport::{HttpResponse, Transport};
    use crate::installs::archive::ExtractLimits;
    use crate::installs::inventory::{SystemInventory, SystemProgram};
    use crate::installs::launcher::{LaunchOutcome, LaunchSpec, ProcessLauncher};
    use crate::installs::manager::{InstallNotifier, InstallTask};
    use crate::packages::{PackageArchitecture, PackageSource};
    use rusqlite::params;
    use std::fs::{self, File};
    use std::future::Future;
    use std::io::Write;
    use std::path::PathBuf;
    use std::pin::Pin;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root(name: &str) -> PathBuf {
        let seq = TEST_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        let dir = std::env::temp_dir().join(format!(
            "apphub-queue-test-{}-{seq}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_zip(path: &Path, files: &[(&str, &[u8])]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let file = File::create(path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        for (name, data) in files {
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap();
    }

    fn sha_of(path: &Path) -> String {
        integrity::sha256_file(path).unwrap()
    }

    fn pkg(app_id: &str, id: &str, version: &str, kind: PackageKind, sha: Option<String>, ext: &str) -> PackageSpec {
        PackageSpec {
            id: id.to_string(),
            app_id: app_id.to_string(),
            title: format!("Пакет {id}"),
            kind,
            architecture: PackageArchitecture::X64,
            version: version.to_string(),
            source: PackageSource::Direct {
                url: format!("https://downloads.example.org/{id}-{version}.{ext}"),
                hosts: vec!["downloads.example.org".to_string()],
            },
            size_bytes: Some(4096),
            sha256: sha,
            executable: if kind == PackageKind::PortableZip {
                Some("App.exe".to_string())
            } else {
                None
            },
            release_notes: None,
            license: None,
            config_paths: Vec::new(),
            notes: String::new(),
        }
    }

    fn target() -> CompatTarget {
        CompatTarget {
            family: Some("windows10".to_string()),
            build: Some(19045),
            architecture: Some("x64".to_string()),
            display: "Windows 10 · сборка 19045 · x64".to_string(),
        }
    }

    struct NoNetworkTransport;

    impl Transport for NoNetworkTransport {
        fn get<'a>(
            &'a self,
            _url: &'a str,
        ) -> Pin<Box<dyn Future<Output = Result<HttpResponse, String>> + Send + 'a>> {
            Box::pin(async { Err("Сеть в юнит-тесте очереди отключена.".to_string()) })
        }
    }

    struct NullDownloadNotifier;

    impl DownloadNotifier for NullDownloadNotifier {
        fn notify(&self, _task: &DownloadTask) {}
    }

    struct FixedVerifier;

    impl SignatureVerifier for FixedVerifier {
        fn verify(&self, _path: &Path) -> SignatureCheck {
            (SignatureStatus::Trusted, Some("тест".to_string()))
        }
    }

    struct EmptyInventory;

    impl SystemInventory for EmptyInventory {
        fn snapshot(&self) -> Result<Vec<SystemProgram>, String> {
            Ok(Vec::new())
        }
    }

    struct FakeLauncher;

    impl ProcessLauncher for FakeLauncher {
        fn launch(&self, _spec: &LaunchSpec, _wait: bool) -> Result<LaunchOutcome, String> {
            Ok(LaunchOutcome {
                exit_code: Some(0),
            })
        }
    }

    struct NullInstallNotifier;

    impl InstallNotifier for NullInstallNotifier {
        fn notify(&self, _task: &InstallTask) {}
    }

    #[derive(Default)]
    struct QueueRecorder {
        states: Mutex<Vec<QueueState>>,
    }

    impl QueueNotifier for QueueRecorder {
        fn notify(&self, state: &QueueState) {
            self.states.lock().unwrap().push(state.clone());
        }
    }

    struct TestContext {
        db: Arc<Mutex<Database>>,
        root: PathBuf,
        apps_root: PathBuf,
        installs: Arc<InstallService>,
        queue: Arc<QueueService>,
        events: Arc<QueueRecorder>,
    }

    impl TestContext {
        fn new(name: &str, packages: Vec<PackageSpec>) -> Self {
            let root = temp_root(name);
            let apps_root = root.join("apps");
            let downloads_dir = root.join("downloads");
            fs::create_dir_all(&downloads_dir).unwrap();
            let mut database = Database::open_in_memory().unwrap();
            let catalog_path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("catalog")
                .join("apps.json");
            repository::sync_manifest(database.conn_mut(), &catalog_path).unwrap();
            let db = Arc::new(Mutex::new(database));
            let packages = Arc::new(RwLock::new(PackageIndex::from_specs_for_test(packages)));
            let downloads = Arc::new(DownloadService::new(
                Arc::new(NoNetworkTransport),
                packages.clone(),
                db.clone(),
                downloads_dir,
                downloads_manager::DownloadLimits::default(),
                Arc::new(NullDownloadNotifier),
                Arc::new(FixedVerifier),
            ));
            let installs = Arc::new(InstallService::new(
                db.clone(),
                packages.clone(),
                apps_root.clone(),
                ExtractLimits::default(),
                Arc::new(FakeLauncher),
                Arc::new(EmptyInventory),
                Arc::new(NullInstallNotifier),
            ));
            let events = Arc::new(QueueRecorder::default());
            let queue = Arc::new(QueueService::new(
                db.clone(),
                packages.clone(),
                downloads.clone(),
                installs.clone(),
                target(),
                events.clone(),
            ));
            TestContext {
                db,
                root,
                apps_root,
                installs,
                queue,
                events,
            }
        }

        fn add_verified_download(
            &self,
            package_id: &str,
            file: &Path,
            version: &str,
            status: DownloadStatus,
            signature: SignatureStatus,
            declared_sha: Option<&str>,
        ) -> String {
            let id = format!("dl-queue-{}", TEST_SEQ.fetch_add(1, Ordering::SeqCst) + 1);
            let size = fs::metadata(file).map(|m| m.len()).unwrap_or(0);
            let now = "2026-12-27T10:00:00.000Z";
            self.db
                .lock()
                .unwrap()
                .conn()
                .execute(
                    "INSERT INTO downloads (id, package_id, app_id, title, kind, version, package_json, \
                     source_url, file_path, expected_sha256, actual_sha256, size_bytes, downloaded_bytes, \
                     status, signature_status, attempts, created_at, updated_at, completed_at) \
                     VALUES (?1, ?2, 'keel', 'Тестовый пакет', 'portable_zip', ?3, '{}', 'https://downloads.example.org/x', \
                     ?4, ?5, ?5, ?6, ?6, ?7, ?8, 1, ?9, ?9, ?9)",
                    params![
                        id,
                        package_id,
                        version,
                        file.display().to_string(),
                        declared_sha,
                        size as i64,
                        status.code(),
                        signature.as_str(),
                        now,
                    ],
                )
                .unwrap();
            id
        }

        fn add_installed(
            &self,
            id: &str,
            app_id: &str,
            package_id: &str,
            title: &str,
            version: &str,
            kind: &str,
            install_dir: Option<&str>,
        ) {
            self.db
                .lock()
                .unwrap()
                .conn()
                .execute(
                    "INSERT INTO installed_apps (id, app_id, package_id, install_id, title, version, kind, \
                     install_dir, executable_path, uninstall_kind, registry_key, uninstall_string, publisher, \
                     size_bytes, installed_at, status) \
                     VALUES (?1, ?2, ?3, 'inst-seed', ?4, ?5, ?6, ?7, NULL, 'portable_dir', NULL, NULL, NULL, \
                     1024, '2026-12-27T10:00:00Z', 'installed')",
                    params![id, app_id, package_id, title, version, kind, install_dir],
                )
                .unwrap();
        }

        fn journal(&self) -> Vec<journal::JournalEntry> {
            let db = self.db.lock().unwrap();
            journal::list(db.conn(), 100).unwrap()
        }
    }

    impl Drop for TestContext {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    async fn wait_queue_done(service: &Arc<QueueService>) -> QueueState {
        for _ in 0..800 {
            let state = service.state().unwrap();
            if !state.summary.running
                && state
                    .items
                    .iter()
                    .all(|item| item.item.status.is_terminal())
            {
                return state;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("очередь не завершилась вовремя");
    }

    #[test]
    fn queue_plan_collects_requirements_blockers_and_guards_confirm() {
        let ctx = TestContext::new(
            "plan",
            vec![
                pkg("keel", "pkg-a", "1.0.0", PackageKind::PortableZip, None, "zip"),
                pkg("rustwtm", "pkg-b", "1.0.0", PackageKind::Exe, None, "exe"),
                pkg("rexplorer", "pkg-rex", "1.0.0", PackageKind::PortableZip, None, "zip"),
            ],
        );

        // Пакеты без готовых загрузок: для keel нет спец-флагов, для rustwtm — есть.
        let state = ctx.queue.add("pkg-a", None).unwrap();
        assert_eq!(state.items.len(), 1);
        assert_eq!(state.items[0].action, QueueAction::Install);
        assert_eq!(state.summary.pending, 1);
        assert!(state.items[0].requires_risk_acceptance);
        assert!(!state.items[0].requires_special_confirmation);
        assert_eq!(state.summary.risk_item_ids.len(), 1);
        assert!(state.summary.blockers.is_empty(), "{:?}", state.summary.blockers);
        assert_eq!(state.items[0].planned_location.as_deref(), Some(ctx.apps_root.join("keel").join("pkg-a").display().to_string().as_str()));

        let duplicate = ctx.queue.add("pkg-a", None).unwrap_err();
        assert!(duplicate.contains("уже в очереди"), "{duplicate}");

        let state = ctx.queue.add("pkg-b", None).unwrap();
        let item_b = state.items.iter().find(|item| item.package_id == "pkg-b").unwrap().clone();
        assert!(item_b.requires_special_confirmation, "у rustwtm в каталоге есть эвристика администратора");
        assert_eq!(state.summary.special_items.len(), 1);
        assert_eq!(state.items.len(), 2);

        // Подтверждение без принятия рисков и без отдельного подтверждения отклоняется.
        let error = ctx.queue.confirm(false, &[], &[]).unwrap_err();
        assert!(error.contains("подтвердить предупреждения о рисках"), "{error}");
        let error = ctx.queue.confirm(true, &[], &[]).unwrap_err();
        assert!(error.contains("отдельно подтвердить"), "{error}");
        assert!(error.contains("Пакет pkg-b"), "{error}");
        // Резервная копия для пункта без config_paths недопустима.
        let error = ctx
            .queue
            .confirm(true, std::slice::from_ref(&item_b.id), &["bogus".to_string()])
            .unwrap_err();
        assert!(error.contains("резервная копия конфигурации не предусмотрена"), "{error}");
        assert!(!ctx.queue.state().unwrap().summary.running, "после ошибок очередь не запущена");

        // Удаление ожидающего пункта и очистка не трогают установку.
        let state = ctx.queue.remove(&item_b.id).unwrap();
        assert_eq!(state.items.len(), 1);
        let removed = ctx.queue.remove("missing").unwrap_err();
        assert!(removed.contains("не найден"), "{removed}");

        // Несовместимое приложение (rexplorer: только arm64) — блокер плана.
        let state = ctx.queue.add("pkg-rex", None).unwrap();
        let rex = state.items.iter().find(|item| item.package_id == "pkg-rex").unwrap().clone();
        assert!(rex.requires_special_confirmation);
        assert!(state
            .summary
            .blockers
            .iter()
            .any(|blocker| blocker.contains("несовместимо")));
        let error = ctx
            .queue
            .confirm(true, std::slice::from_ref(&rex.id), &[])
            .unwrap_err();
        assert!(error.contains("нельзя запустить"), "{error}");

        let entries = ctx.journal();
        assert!(entries.iter().any(|entry| entry.kind == "queue" && entry.title.contains("В очередь добавлено")));
    }

    #[test]
    fn queue_cancel_clear_and_recover_interrupted() {
        let ctx = TestContext::new(
            "cancel",
            vec![
                pkg("keel", "pkg-a", "1.0.0", PackageKind::PortableZip, None, "zip"),
                pkg("zoxide", "pkg-b", "1.0.0", PackageKind::PortableZip, None, "zip"),
            ],
        );
        // Отмена ожидающего пункта без запуска.
        let state = ctx.queue.add("pkg-a", None).unwrap();
        let item_a = state.items[0].id.clone();
        let state = ctx.queue.cancel().unwrap();
        assert_eq!(state.items[0].status, QueueStatus::Cancelled);
        assert_eq!(
            state.items[0].result.as_deref(),
            Some("Очередь отменена до запуска.")
        );
        assert_eq!(state.items[0].id, item_a);
        let error = ctx.queue.confirm(true, &[], &[]).unwrap_err();
        assert!(error.contains("нет ожидающих пунктов"), "{error}");
        let error = ctx.queue.cancel().unwrap_err();
        assert!(error.contains("нет ожидающих или выполняющихся"), "{error}");

        // Очистка завершённых/отменённых пунктов.
        let state = ctx.queue.clear_finished().unwrap();
        assert!(state.items.is_empty());

        // Прерванный при закрытии приложения активный пункт при старте становится ошибкой,
        // а ожидающий пункт остаётся для повторного подтверждения.
        let state = ctx.queue.add("pkg-a", None).unwrap();
        let active_id = state.items[0].id.clone();
        ctx.queue.add("pkg-b", None).unwrap();
        {
            let db = ctx.db.lock().unwrap();
            db.conn()
                .execute(
                    "UPDATE queue_items SET status = 'downloading', started_at = '2026-12-27T10:00:00Z' WHERE id = ?1",
                    params![active_id],
                )
                .unwrap();
            assert_eq!(recover_interrupted_queue(db.conn()).unwrap(), 1);
            assert_eq!(recover_interrupted_queue(db.conn()).unwrap(), 0);
        }
        let state = ctx.queue.state().unwrap();
        let failed = state.items.iter().find(|item| item.id == active_id).unwrap();
        assert_eq!(failed.status, QueueStatus::Failed);
        assert!(failed.error.as_deref().unwrap().contains("прервана"));
        assert!(failed.finished_at.is_some());
        let pending = state
            .items
            .iter()
            .find(|item| item.package_id == "pkg-b")
            .unwrap();
        assert_eq!(pending.status, QueueStatus::Pending);
        assert_eq!(state.summary.failed, 1);
        assert_eq!(state.summary.pending, 1);
        assert!(ctx
            .journal()
            .iter()
            .any(|entry| entry.kind == "queue" && entry.title.contains("Прерваны операции очереди")));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn queue_runs_install_and_portable_update_with_config_backup() {
        let root_zip = temp_root("zips");
        let v1_zip = root_zip.join("update-1.0.0.zip");
        let v2_zip = root_zip.join("update-2.0.0.zip");
        let fresh_zip = root_zip.join("fresh-1.0.0.zip");
        write_zip(
            &v1_zip,
            &[("App.exe", b"old exe"), ("data/default.txt", b"old default")],
        );
        write_zip(
            &v2_zip,
            &[
                ("App.exe", b"new exe v2"),
                ("data/default.txt", b"new default"),
                ("extra.txt", b"extra"),
            ],
        );
        write_zip(&fresh_zip, &[("App.exe", b"fresh exe"), ("readme.txt", b"fresh")]);
        let v2_sha = sha_of(&v2_zip);
        let fresh_sha = sha_of(&fresh_zip);

        let mut update_pkg = pkg("keel", "queue-update", "2.0.0", PackageKind::PortableZip, Some(v2_sha.clone()), "zip");
        update_pkg.config_paths = vec!["data".to_string()];
        update_pkg.release_notes = Some("Заметки к обновлению 2.0.0".to_string());
        update_pkg.license = Some("GPL-3.0-only".to_string());
        let fresh_pkg = pkg("keel", "queue-portable", "1.0.0", PackageKind::PortableZip, Some(fresh_sha.clone()), "zip");
        let ctx = TestContext::new("runner", vec![update_pkg, fresh_pkg]);

        // Старая установленная версия Portable с пользовательской конфигурацией.
        let old_dir = ctx.apps_root.join("keel").join("queue-update");
        fs::create_dir_all(old_dir.join("data")).unwrap();
        fs::write(old_dir.join("App.exe"), b"old exe").unwrap();
        fs::write(old_dir.join("data").join("config.txt"), b"user=custom").unwrap();
        fs::write(old_dir.join("data").join("default.txt"), b"old default").unwrap();
        ctx.add_installed(
            "inst-old",
            "keel",
            "queue-update",
            "Пакет queue-update",
            "1.0.0",
            "portable_zip",
            Some(&old_dir.display().to_string()),
        );

        // Готовые проверенные загрузки: обновление уже скачано, установка — тоже
        // (чтобы тест не обращался к сети).
        let update_dl = ctx.add_verified_download(
            "queue-update",
            &v2_zip,
            "2.0.0",
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&v2_sha),
        );
        assert!(update_dl.starts_with("dl-queue-"));
        let fresh_dl = ctx.add_verified_download(
            "queue-portable",
            &fresh_zip,
            "1.0.0",
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&fresh_sha),
        );
        assert!(fresh_dl.starts_with("dl-queue-"));

        let state = ctx.queue.add("queue-update", Some("inst-old")).unwrap();
        let update_item = state.items[0].clone();
        assert_eq!(update_item.action, QueueAction::Update);
        assert_eq!(update_item.installed_version.as_deref(), Some("1.0.0"));
        assert!(!update_item.requires_risk_acceptance, "проверенный файл с доверенной подписью не требует риска");
        assert_eq!(update_item.config_backup_paths, vec!["data".to_string()]);
        let license_warning = update_item.license_warning.clone().unwrap();
        assert!(license_warning.contains("GPL-3.0-only"), "{license_warning}");
        assert_eq!(state.summary.backup_items.len(), 1);
        assert_eq!(state.summary.backup_items[0].paths, vec!["data".to_string()]);
        assert!(state.summary.blockers.is_empty(), "{:?}", state.summary.blockers);

        let state = ctx.queue.add("queue-portable", None).unwrap();
        let fresh_item = state
            .items
            .iter()
            .find(|item| item.package_id == "queue-portable")
            .unwrap()
            .clone();
        assert_eq!(fresh_item.action, QueueAction::Install);
        assert!(!fresh_item.requires_risk_acceptance);

        // Запуск без согласия на резервную копию допустим (копия не создаётся),
        // а с согласием — копируется только объявленный путь config_paths.
        let started = ctx
            .queue
            .confirm(false, &[], std::slice::from_ref(&update_item.item.id))
            .unwrap();
        assert!(started.summary.running || started.items.iter().any(|item| item.item.status != QueueStatus::Pending));
        let done = wait_queue_done(&ctx.queue).await;
        assert!(done.items.iter().all(|item| item.item.status == QueueStatus::Completed), "{:?}", done.items.iter().map(|i| (&i.item.title, i.item.status, &i.item.error, &i.item.result)).collect::<Vec<_>>());

        // Обновлённая Portable-папка: новая версия и файлы, старая версия удалена.
        assert_eq!(fs::read(old_dir.join("App.exe")).unwrap(), b"new exe v2");
        assert_eq!(fs::read(old_dir.join("extra.txt")).unwrap(), b"extra");
        assert!(!old_dir.join("data").join("user-custom-should-not-exist").exists());

        // Резервная копия конфигурации создана и содержит пользовательский файл.
        let updated_view = done.items.iter().find(|item| item.package_id == "queue-update").unwrap();
        let backup_dir = PathBuf::from(
            ctx.apps_root
                .join("keel")
                .join("backups")
                .join("queue-update"),
        );
        assert!(backup_dir.is_dir(), "папка резервных копий должна существовать");
        let backup_file = fs::read_dir(&backup_dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path().join("data").join("config.txt"))
            .find(|path| path.is_file())
            .expect("резервная копия data/config.txt");
        assert_eq!(fs::read(&backup_file).unwrap(), b"user=custom");
        assert!(
            updated_view.item.result.as_deref().unwrap_or("").contains("Резервная копия конфигурации"),
            "{:?}",
            updated_view.item.result
        );
        assert!(!fs::read_dir(old_dir.parent().unwrap()).unwrap().any(|entry| {
            entry
                .ok()
                .map(|entry| entry.file_name().to_string_lossy().contains(".update-") || entry.file_name().to_string_lossy().contains(".old-"))
                .unwrap_or(false)
        }), "временные папки обновления должны быть удалены");

        // Установленная запись обновлена на месте (id сохранён), новая установка добавлена.
        let installed = ctx.installs.list_installed().unwrap();
        assert_eq!(installed.len(), 2);
        let updated = installed.iter().find(|app| app.id == "inst-old").unwrap();
        assert_eq!(updated.version, "2.0.0");
        assert_eq!(updated.install_dir.as_deref(), Some(old_dir.display().to_string().as_str()));
        assert_eq!(
            updated.executable_path.as_deref(),
            Some(old_dir.join("App.exe").display().to_string().as_str())
        );
        let fresh = installed.iter().find(|app| app.package_id == "queue-portable").unwrap();
        assert_eq!(fresh.version, "1.0.0");
        let fresh_dir = ctx.apps_root.join("keel").join("queue-portable");
        assert!(fresh_dir.join("App.exe").is_file());
        assert!(fresh_dir.join("readme.txt").is_file());

        // В installs зафиксированы обе операции, у обновления — update_installed_id и backup_dir.
        let installs = ctx.installs.list().unwrap();
        let upd_install = installs.iter().find(|task| task.package_id == "queue-update").unwrap();
        assert_eq!(upd_install.status, InstallStatus::Completed, "{:?}", upd_install.error);
        assert_eq!(upd_install.update_installed_id.as_deref(), Some("inst-old"));
        assert!(upd_install.backup_dir.is_some());
        let fresh_install = installs.iter().find(|task| task.package_id == "queue-portable").unwrap();
        assert_eq!(fresh_install.update_installed_id, None);

        // Журнал и события очереди.
        let entries = ctx.journal();
        assert!(entries.iter().any(|entry| entry.kind == "queue" && entry.title.contains("Очередь подтверждена и запущена")));
        assert!(entries.iter().any(|entry| entry.kind == "queue" && entry.title == "Очередь завершена"));
        assert!(entries.iter().any(|entry| entry.kind == "update" && entry.title.starts_with("Обновлено:")));
        assert!(entries.iter().any(|entry| entry.kind == "install" && entry.title.starts_with("Обновлено:")));
        let events = ctx.events.states.lock().unwrap();
        assert!(events.last().map(|state| !state.summary.running).unwrap_or(false));

        // Повторное добавление уже обновлённого пакета отклоняется как «не требуется».
        let again = ctx
            .queue
            .add("queue-update", Some("inst-old"))
            .unwrap_err();
        assert!(again.contains("обновление не требуется"), "{again}");
        let _ = fs::remove_dir_all(&root_zip);
    }
}

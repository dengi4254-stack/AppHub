//! Менеджер загрузок: конечный автомат задачи, запись в SQLite, журнал,
//! события для интерфейса, отмена и повтор.
//!
//! Порядок безопасной загрузки (ТЗ §9.2):
//! 1. найти пакет в индексе и проверить лимиты/место на диске;
//! 2. для `github_release` — получить официальный URL файла через GitHub API;
//! 3. скачать во временный `.part`-файл, проверяя каждый редирект политикой
//!    доменов, ограничивая размер и время ожидания;
//! 4. вычислить SHA-256; при несовпадении — переместить файл в карантин;
//! 5. проверить подпись Authenticode (WinVerifyTrust);
//! 6. сохранить итог в SQLite и журнал, отправить событие интерфейсу.
//!
//! Установщики не запускаются — это Этап 4.

use super::github;
use super::integrity::{self, SignatureStatus, SignatureVerifier};
use super::policy;
use super::transport::{HttpResponse, Transport};
use crate::clock;
use crate::journal;
use crate::packages::{PackageIndex, PackageKind, PackageSpec, PackageSource};
use crate::storage::Database;
use bytes::Bytes;
use futures_util::StreamExt;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;
use tokio::sync::watch;

pub const EVENT_NAME: &str = "downloads://changed";
pub const DOWNLOAD_DIR_NAME: &str = "downloads";
pub const DEFAULT_MAX_DOWNLOAD_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub const DEFAULT_FREE_SPACE_MARGIN: u64 = 50 * 1024 * 1024;
pub const DEFAULT_IDLE_TIMEOUT_SECS: u64 = 30;
pub const DEFAULT_PROGRESS_INTERVAL_MS: u64 = 150;

// ---------------------------------------------------------------------------
// Модели
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadStatus {
    Queued,
    Downloading,
    Verifying,
    /// Скачано, SHA-256 совпал с опубликованной контрольной суммой.
    Verified,
    /// Скачано, но контрольная сумма разработчиком не опубликована — целостность не подтверждена.
    UnverifiedChecksum,
    /// SHA-256 не совпал: файл в карантине, использовать его нельзя.
    ChecksumMismatch,
    Failed,
    Cancelled,
    /// Загрузка была прервана закрытием приложения.
    Interrupted,
}

impl DownloadStatus {
    pub fn code(self) -> &'static str {
        match self {
            DownloadStatus::Queued => "queued",
            DownloadStatus::Downloading => "downloading",
            DownloadStatus::Verifying => "verifying",
            DownloadStatus::Verified => "verified",
            DownloadStatus::UnverifiedChecksum => "unverified_checksum",
            DownloadStatus::ChecksumMismatch => "checksum_mismatch",
            DownloadStatus::Failed => "failed",
            DownloadStatus::Cancelled => "cancelled",
            DownloadStatus::Interrupted => "interrupted",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code {
            "queued" => DownloadStatus::Queued,
            "downloading" => DownloadStatus::Downloading,
            "verifying" => DownloadStatus::Verifying,
            "verified" => DownloadStatus::Verified,
            "unverified_checksum" => DownloadStatus::UnverifiedChecksum,
            "checksum_mismatch" => DownloadStatus::ChecksumMismatch,
            "failed" => DownloadStatus::Failed,
            "cancelled" => DownloadStatus::Cancelled,
            "interrupted" => DownloadStatus::Interrupted,
            _ => return None,
        })
    }

    /// Задача завершена (успешно или нет) и не выполняется.
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            DownloadStatus::Verified
                | DownloadStatus::UnverifiedChecksum
                | DownloadStatus::ChecksumMismatch
                | DownloadStatus::Failed
                | DownloadStatus::Cancelled
                | DownloadStatus::Interrupted
        )
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            DownloadStatus::Queued => "В очереди",
            DownloadStatus::Downloading => "Загрузка…",
            DownloadStatus::Verifying => "Проверка…",
            DownloadStatus::Verified => "Скачано · SHA-256 совпал",
            DownloadStatus::UnverifiedChecksum => "Скачано · SHA-256 не опубликован",
            DownloadStatus::ChecksumMismatch => "SHA-256 не совпадает",
            DownloadStatus::Failed => "Ошибка загрузки",
            DownloadStatus::Cancelled => "Отменено",
            DownloadStatus::Interrupted => "Прервано закрытием приложения",
        }
    }
}

/// Задача загрузки (строка таблицы `downloads`) для интерфейса.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadTask {
    pub id: String,
    pub package_id: String,
    pub app_id: String,
    pub title: String,
    pub kind: String,
    pub version: String,
    /// Исходная официальная страница/ссылка пакета.
    pub source_url: String,
    /// Фактический URL, с которого шёл файл (после редиректов).
    pub resolved_url: Option<String>,
    pub file_path: Option<String>,
    pub expected_sha256: Option<String>,
    pub actual_sha256: Option<String>,
    /// Ожидаемый/итоговый размер файла в байтах.
    pub size_bytes: Option<u64>,
    pub downloaded_bytes: u64,
    pub status: DownloadStatus,
    pub error: Option<String>,
    pub signature_status: SignatureStatus,
    pub signature_detail: Option<String>,
    pub attempts: u32,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
}

impl DownloadTask {
    pub fn is_active(&self) -> bool {
        !self.status.is_terminal()
    }
}

/// Ограничения и таймауты загрузчика.
#[derive(Debug, Clone)]
pub struct DownloadLimits {
    /// Максимальный размер одного файла (байт).
    pub max_bytes: u64,
    /// Требуемый запас свободного места на диске сверх размера файла.
    pub free_space_margin: u64,
    /// Таймаут ожидания очередной порции данных.
    pub idle_timeout: Duration,
    /// Как часто обновлять прогресс (БД + событие интерфейсу).
    pub progress_interval: Duration,
    /// Подмена свободного места для тестов (иначе — системный диск).
    pub free_space_override: Option<u64>,
}

impl Default for DownloadLimits {
    fn default() -> Self {
        Self {
            max_bytes: DEFAULT_MAX_DOWNLOAD_BYTES,
            free_space_margin: DEFAULT_FREE_SPACE_MARGIN,
            idle_timeout: Duration::from_secs(DEFAULT_IDLE_TIMEOUT_SECS),
            progress_interval: Duration::from_millis(DEFAULT_PROGRESS_INTERVAL_MS),
            free_space_override: None,
        }
    }
}

/// Получатель событий о загрузках (в приложении — Tauri-событие, в тестах — сборщик).
pub trait DownloadNotifier: Send + Sync {
    fn notify(&self, task: &DownloadTask);
}

/// Tauri-уведомление `downloads://changed` с полной задачей.
pub struct TauriNotifier {
    app: AppHandle,
}

impl TauriNotifier {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl DownloadNotifier for TauriNotifier {
    fn notify(&self, task: &DownloadTask) {
        let _ = self.app.emit(EVENT_NAME, task);
    }
}

/// Папка загрузок: `APP_HUB_DOWNLOAD_DIR` или `<локальные данные приложения>/downloads`.
pub fn download_dir_for_app(app: &AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    if let Ok(custom) = std::env::var("APP_HUB_DOWNLOAD_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }
    app.path()
        .app_local_data_dir()
        .map(|dir| dir.join(DOWNLOAD_DIR_NAME))
        .map_err(|error| format!("Не удалось определить каталог загрузок: {error}"))
}

// ---------------------------------------------------------------------------
// Сервис загрузок
// ---------------------------------------------------------------------------

pub struct DownloadService {
    transport: Arc<dyn Transport>,
    packages: Arc<RwLock<PackageIndex>>,
    db: Arc<Mutex<Database>>,
    dir: PathBuf,
    limits: DownloadLimits,
    notifier: Arc<dyn DownloadNotifier>,
    verifier: Arc<dyn SignatureVerifier>,
    active: Mutex<HashMap<String, watch::Sender<bool>>>,
    seq: AtomicU64,
}

impl DownloadService {
    pub fn new(
        transport: Arc<dyn Transport>,
        packages: Arc<RwLock<PackageIndex>>,
        db: Arc<Mutex<Database>>,
        dir: PathBuf,
        limits: DownloadLimits,
        notifier: Arc<dyn DownloadNotifier>,
        verifier: Arc<dyn SignatureVerifier>,
    ) -> Self {
        Self {
            transport,
            packages,
            db,
            dir,
            limits,
            notifier,
            verifier,
            active: Mutex::new(HashMap::new()),
            seq: AtomicU64::new(0),
        }
    }

    pub fn download_dir(&self) -> &Path {
        &self.dir
    }

    pub fn list(&self) -> Result<Vec<DownloadTask>, String> {
        let db = self.lock_db()?;
        list_tasks(db.conn())
    }

    pub fn get(&self, task_id: &str) -> Result<Option<DownloadTask>, String> {
        let db = self.lock_db()?;
        get_task(db.conn(), task_id)
    }

    /// Начинает загрузку пакета из индекса. Возвращает созданную задачу;
    /// прогресс и завершение приходят событиями `downloads://changed`.
    pub fn start(self: &Arc<Self>, package_id: &str) -> Result<DownloadTask, String> {
        let package_id = package_id.trim();
        let package = {
            let packages = self
                .packages
                .read()
                .map_err(|_| "Индекс пакетов недоступен.".to_string())?;
            packages
                .find(package_id)
                .cloned()
                .ok_or_else(|| format!("Пакет «{package_id}» не найден в индексе пакетов."))?
        };
        self.ensure_disk_space(&package)?;

        let id = self.next_task_id();
        let now = clock::now_iso();
        let package_json = serde_json::to_string(&package)
            .map_err(|error| format!("Не удалось сохранить описание пакета: {error}"))?;
        let expected = normalize_sha(package.sha256.as_deref());
        {
            let db = self.lock_db()?;
            insert_task(
                db.conn(),
                &TaskInsert {
                    id: &id,
                    package: &package,
                    package_json: &package_json,
                    source_url: &package.source.source_page_url(),
                    expected_sha256: expected.as_deref(),
                    now: &now,
                },
            )?;
        }
        let task = self
            .get(&id)?
            .ok_or_else(|| "Не удалось создать задачу загрузки.".to_string())?;
        self.spawn_task(id, package);
        Ok(task)
    }

    /// Просит отменить активную загрузку. Задача перейдёт в `cancelled`
    /// после того, как цикл загрузки увидит сигнал (придёт событие).
    pub fn cancel(&self, task_id: &str) -> Result<DownloadTask, String> {
        let task = self
            .get(task_id)?
            .ok_or_else(|| format!("Загрузка «{task_id}» не найдена."))?;
        if task.status.is_terminal() {
            return Err("Загрузка уже завершена — отменять нечего.".to_string());
        }
        let sender = self
            .active
            .lock()
            .map_err(|_| "Состояние загрузок недоступно.".to_string())?
            .get(task_id)
            .cloned();
        match sender {
            Some(tx) => {
                let _ = tx.send(true);
                Ok(task)
            }
            None => Err("Загрузка ещё не запущена или уже завершается. Обновите список.".to_string()),
        }
    }

    /// Повторяет завершившуюся неуспехом загрузку (ошибка, отмена, прерывание,
    /// несовпадение SHA-256): задача перезапускается с новым номером попытки.
    pub fn retry(self: &Arc<Self>, task_id: &str) -> Result<DownloadTask, String> {
        let task = self
            .get(task_id)?
            .ok_or_else(|| format!("Загрузка «{task_id}» не найдена."))?;
        match task.status {
            DownloadStatus::Failed
            | DownloadStatus::Cancelled
            | DownloadStatus::Interrupted
            | DownloadStatus::ChecksumMismatch => {}
            DownloadStatus::Verified | DownloadStatus::UnverifiedChecksum => {
                return Err("Загрузка уже завершена успешно — повтор не требуется.".to_string());
            }
            _ => return Err("Загрузка ещё выполняется.".to_string()),
        }
        if self
            .active
            .lock()
            .map_err(|_| "Состояние загрузок недоступно.".to_string())?
            .contains_key(task_id)
        {
            return Err("Загрузка ещё выполняется.".to_string());
        }
        let package = {
            let packages = self
                .packages
                .read()
                .map_err(|_| "Индекс пакетов недоступен.".to_string())?;
            packages.find(&task.package_id).cloned().ok_or_else(|| {
                format!(
                    "Пакет «{}» больше не описан в индексе пакетов — повторить загрузку нельзя.",
                    task.package_id
                )
            })?
        };
        self.ensure_disk_space(&package)?;

        let now = clock::now_iso();
        let expected = normalize_sha(package.sha256.as_deref());
        {
            let db = self.lock_db()?;
            db.conn()
                .execute(
                    "UPDATE downloads SET status = ?1, error = NULL, downloaded_bytes = 0, \
                     actual_sha256 = NULL, resolved_url = NULL, file_path = NULL, \
                     signature_status = 'unknown', signature_detail = NULL, \
                     expected_sha256 = ?2, size_bytes = ?3, attempts = attempts + 1, \
                     updated_at = ?4, completed_at = NULL WHERE id = ?5",
                    params![
                        DownloadStatus::Queued.code(),
                        expected,
                        package.size_bytes.map(to_i64),
                        now,
                        task_id
                    ],
                )
                .map_err(db_err)?;
        }
        let updated = self
            .get(task_id)?
            .ok_or_else(|| format!("Загрузка «{task_id}» не найдена."))?;
        self.notifier.notify(&updated);
        self.spawn_task(task_id.to_string(), package);
        Ok(updated)
    }

    // --- внутреннее -------------------------------------------------------

    fn lock_db(&self) -> Result<std::sync::MutexGuard<'_, Database>, String> {
        self.db
            .lock()
            .map_err(|_| "База данных занята (блокировка повреждена).".to_string())
    }

    fn next_task_id(&self) -> String {
        let seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        format!("dl-{}-{seq}", clock::now_unix_millis())
    }

    fn ensure_disk_space(&self, package: &PackageSpec) -> Result<(), String> {
        ensure_disk_space(
            package.size_bytes.unwrap_or(0),
            self.limits.free_space_override,
            self.limits.free_space_margin,
            self.limits.max_bytes,
            package.size_bytes,
        )
    }

    fn spawn_task(self: &Arc<Self>, task_id: String, package: PackageSpec) {
        // Канал отмены регистрируется до запуска фоновой задачи, чтобы
        // «Отменить» сразу после «Скачать» всегда находил активную загрузку.
        let (cancel_tx, cancel_rx) = watch::channel(false);
        if let Ok(mut active) = self.active.lock() {
            active.insert(task_id.clone(), cancel_tx);
        }
        let service = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            run_download(service, task_id, package, cancel_rx).await;
        });
    }

    /// Обновляет задачу в БД, уведомляет интерфейс и возвращает новое состояние.
    fn mutate<F: FnOnce(&mut DownloadTask)>(
        &self,
        task_id: &str,
        change: F,
    ) -> Result<DownloadTask, String> {
        let task = {
            let db = self.lock_db()?;
            let conn = db.conn();
            let mut task = get_task(conn, task_id)?
                .ok_or_else(|| format!("Загрузка «{task_id}» не найдена."))?;
            change(&mut task);
            task.updated_at = clock::now_iso();
            update_task(conn, &task)?;
            task
        };
        self.notifier.notify(&task);
        Ok(task)
    }

    fn journal(&self, title: &str, detail: &str) {
        if let Ok(db) = self.lock_db() {
            let _ = journal::add(db.conn(), "download", title, detail);
        }
    }
}

// ---------------------------------------------------------------------------
// SQLite
// ---------------------------------------------------------------------------

const TASK_COLUMNS: &str = "id, package_id, app_id, title, kind, version, source_url, \
    resolved_url, file_path, expected_sha256, actual_sha256, size_bytes, downloaded_bytes, \
    status, error, signature_status, signature_detail, attempts, created_at, updated_at, completed_at";

fn db_err(error: impl std::fmt::Display) -> String {
    format!("Ошибка базы данных загрузок: {error}")
}

fn to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn from_i64(value: Option<i64>) -> Option<u64> {
    value.map(|v| v.max(0) as u64)
}

fn map_task(row: &rusqlite::Row<'_>) -> rusqlite::Result<DownloadTask> {
    let status: String = row.get(13)?;
    let signature: String = row.get(15)?;
    let attempts: i64 = row.get(17)?;
    Ok(DownloadTask {
        id: row.get(0)?,
        package_id: row.get(1)?,
        app_id: row.get(2)?,
        title: row.get(3)?,
        kind: row.get(4)?,
        version: row.get(5)?,
        source_url: row.get(6)?,
        resolved_url: row.get(7)?,
        file_path: row.get(8)?,
        expected_sha256: row.get(9)?,
        actual_sha256: row.get(10)?,
        size_bytes: from_i64(row.get(11)?),
        downloaded_bytes: from_i64(row.get(12)?).unwrap_or(0),
        status: DownloadStatus::from_code(&status).unwrap_or(DownloadStatus::Failed),
        error: row.get(14)?,
        signature_status: SignatureStatus::from_str(&signature),
        signature_detail: row.get(16)?,
        attempts: attempts.max(0) as u32,
        created_at: row.get(18)?,
        updated_at: row.get(19)?,
        completed_at: row.get(20)?,
    })
}

pub(crate) fn get_task(conn: &Connection, task_id: &str) -> Result<Option<DownloadTask>, String> {
    conn.query_row(
        &format!("SELECT {TASK_COLUMNS} FROM downloads WHERE id = ?1"),
        params![task_id],
        map_task,
    )
    .optional()
    .map_err(db_err)
}

pub(crate) fn list_tasks(conn: &Connection) -> Result<Vec<DownloadTask>, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {TASK_COLUMNS} FROM downloads ORDER BY created_at DESC, rowid DESC"
        ))
        .map_err(db_err)?;
    let rows = stmt.query_map([], map_task).map_err(db_err)?;
    let mut tasks = Vec::new();
    for row in rows {
        tasks.push(row.map_err(db_err)?);
    }
    Ok(tasks)
}

struct TaskInsert<'a> {
    id: &'a str,
    package: &'a PackageSpec,
    package_json: &'a str,
    source_url: &'a str,
    expected_sha256: Option<&'a str>,
    now: &'a str,
}

fn insert_task(conn: &Connection, task: &TaskInsert<'_>) -> Result<(), String> {
    conn.execute(
        "INSERT INTO downloads (id, package_id, app_id, title, kind, version, package_json, \
         source_url, expected_sha256, size_bytes, downloaded_bytes, status, signature_status, \
         attempts, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 0, ?11, 'unknown', 1, ?12, ?12)",
        params![
            task.id,
            task.package.id,
            task.package.app_id,
            task.package.title,
            task.package.kind.code(),
            task.package.version,
            task.package_json,
            task.source_url,
            task.expected_sha256,
            task.package.size_bytes.map(to_i64),
            DownloadStatus::Queued.code(),
            task.now,
        ],
    )
    .map(|_| ())
    .map_err(db_err)
}

fn update_task(conn: &Connection, task: &DownloadTask) -> Result<(), String> {
    conn.execute(
        "UPDATE downloads SET status = ?1, error = ?2, downloaded_bytes = ?3, size_bytes = ?4, \
         resolved_url = ?5, file_path = ?6, expected_sha256 = ?7, actual_sha256 = ?8, \
         signature_status = ?9, signature_detail = ?10, updated_at = ?11, completed_at = ?12 \
         WHERE id = ?13",
        params![
            task.status.code(),
            task.error,
            to_i64(task.downloaded_bytes),
            task.size_bytes.map(to_i64),
            task.resolved_url,
            task.file_path,
            task.expected_sha256,
            task.actual_sha256,
            task.signature_status.as_str(),
            task.signature_detail,
            task.updated_at,
            task.completed_at,
            task.id,
        ],
    )
    .map(|_| ())
    .map_err(db_err)
}

/// Помечает незавершённые загрузки прошлого запуска как `interrupted`.
/// Вызывается при старте приложения.
pub fn recover_interrupted(conn: &Connection) -> Result<usize, String> {
    let now = clock::now_iso();
    let changed = conn
        .execute(
            "UPDATE downloads SET status = 'interrupted', \
             error = 'Загрузка прервана закрытием приложения. Нажмите «Повторить», чтобы скачать файл заново.', \
             updated_at = ?1, completed_at = ?1 \
             WHERE status IN ('queued', 'downloading', 'verifying')",
            params![now],
        )
        .map_err(db_err)?;
    if changed > 0 {
        let _ = journal::add(
            conn,
            "download",
            "Прерваны незавершённые загрузки",
            &format!(
                "Задач: {changed}. Приложение было закрыто во время загрузки; файлы не сохранены."
            ),
        );
    }
    Ok(changed)
}

// ---------------------------------------------------------------------------
// Логика загрузки
// ---------------------------------------------------------------------------

fn normalize_sha(value: Option<&str>) -> Option<String> {
    value
        .map(|sha| sha.trim().to_ascii_lowercase())
        .filter(|sha| !sha.is_empty())
}

fn ensure_disk_space(
    declared_size: u64,
    free_override: Option<u64>,
    margin: u64,
    max_bytes: u64,
    declared_option: Option<u64>,
) -> Result<(), String> {
    if let Some(size) = declared_option {
        if size > max_bytes {
            return Err(format!(
                "Заявленный размер пакета ({size} байт) больше допустимого лимита загрузки ({max_bytes} байт)."
            ));
        }
    }
    let free = free_override.or_else(crate::system::free_disk_bytes);
    if let Some(free) = free {
        let needed = declared_size.saturating_add(margin);
        if free < needed {
            return Err(format!(
                "Недостаточно места на диске для загрузки: свободно {free} байт, требуется не менее {needed} байт (размер файла и запас)."
            ));
        }
    }
    Ok(())
}

fn cancel_requested(cancel_rx: &watch::Receiver<bool>) -> bool {
    *cancel_rx.borrow()
}

/// Ждёт сигнал отмены; если отправитель исчез — ждёт вечно (загрузка и так завершится).
async fn wait_cancel(cancel_rx: &mut watch::Receiver<bool>) -> bool {
    if *cancel_rx.borrow() {
        return true;
    }
    loop {
        match cancel_rx.changed().await {
            Ok(()) => {
                if *cancel_rx.borrow() {
                    return true;
                }
            }
            Err(_) => std::future::pending::<()>().await,
        }
    }
}

struct DownloadSuccess {
    status: DownloadStatus,
    expected_sha256: Option<String>,
    actual_sha256: String,
    downloaded: u64,
    resolved_url: String,
    file_path: PathBuf,
    signature: (SignatureStatus, Option<String>),
}

enum FlowError {
    Cancelled,
    Failed {
        message: String,
        resolved_url: Option<String>,
        downloaded: u64,
    },
}

fn failed(message: impl Into<String>) -> FlowError {
    FlowError::Failed {
        message: message.into(),
        resolved_url: None,
        downloaded: 0,
    }
}

async fn run_download(
    service: Arc<DownloadService>,
    task_id: String,
    package: PackageSpec,
    mut cancel_rx: watch::Receiver<bool>,
) {
    let outcome = execute_download(&service, &task_id, &package, &mut cancel_rx).await;
    // Снимаем задачу с активных до финальной записи в БД: когда интерфейс
    // увидит завершённый статус, повтор уже можно запускать.
    if let Ok(mut active) = service.active.lock() {
        active.remove(&task_id);
    }
    finalize(&service, &task_id, &package, outcome);
}

async fn execute_download(
    service: &Arc<DownloadService>,
    task_id: &str,
    package: &PackageSpec,
    cancel_rx: &mut watch::Receiver<bool>,
) -> Result<DownloadSuccess, FlowError> {
    if let Err(error) = service.mutate(task_id, |task| {
        task.status = DownloadStatus::Downloading;
        task.error = None;
    }) {
        return Err(failed(format!("Не удалось обновить задачу загрузки: {error}")));
    }
    service.journal(
        &format!("Загрузка начата: {}", package.title),
        &format!(
            "Пакет {} · версия {} · источник {}",
            package.id,
            package.version,
            package.source.source_page_url()
        ),
    );
    if cancel_requested(cancel_rx) {
        return Err(FlowError::Cancelled);
    }
    download_steps(service, task_id, package, cancel_rx).await
}

async fn download_steps(
    service: &Arc<DownloadService>,
    task_id: &str,
    package: &PackageSpec,
    cancel_rx: &mut watch::Receiver<bool>,
) -> Result<DownloadSuccess, FlowError> {
    let hosts = package.source.allowed_hosts();

    // 1. Источник: прямая ссылка или официальный файл релиза GitHub.
    let (start_url, expected_sha256, size_hint) = match &package.source {
        PackageSource::Direct { url, .. } => (
            url.trim().to_string(),
            normalize_sha(package.sha256.as_deref()),
            package.size_bytes,
        ),
        PackageSource::GitHubRelease { repo, tag, asset_name } => {
            let tag = tag.as_deref().map(str::trim).filter(|value| !value.is_empty());
            let asset = github::resolve_github_asset(
                service.transport.as_ref(),
                &hosts,
                repo.trim(),
                tag,
                asset_name.trim(),
            )
            .await
            .map_err(failed)?;
            (
                asset.url,
                normalize_sha(package.sha256.as_deref()).or(asset.digest_sha256),
                package.size_bytes.or(asset.size_bytes),
            )
        }
    };

    if cancel_requested(cancel_rx) {
        return Err(FlowError::Cancelled);
    }

    // 2. Лимиты и место на диске с учётом известного размера.
    if let Some(size) = size_hint {
        if size > service.limits.max_bytes {
            return Err(failed(format!(
                "Размер файла ({size} байт) больше допустимого лимита загрузки ({} байт).",
                service.limits.max_bytes
            )));
        }
        ensure_disk_space(
            size,
            service.limits.free_space_override,
            service.limits.free_space_margin,
            service.limits.max_bytes,
            Some(size),
        )
        .map_err(failed)?;
    }

    // 3. Начальный URL и перенаправления (каждый шаг проверяется заново).
    let mut current = policy::check_download_url(&start_url, &hosts)
        .map_err(|error| failed(format!("Ссылка загрузки отклонена политикой безопасности: {error}")))?;
    let (final_url, response) = {
        let mut hops = 0usize;
        loop {
            if cancel_requested(cancel_rx) {
                return Err(FlowError::Cancelled);
            }
            let response = service
                .transport
                .get(current.as_str())
                .await
                .map_err(|message| FlowError::Failed {
                    message,
                    resolved_url: Some(current.to_string()),
                    downloaded: 0,
                })?;
            if matches!(response.status, 301 | 302 | 303 | 307 | 308) {
                hops += 1;
                if hops > policy::MAX_REDIRECTS {
                    return Err(FlowError::Failed {
                        message: format!(
                            "Слишком много перенаправлений (больше {}).",
                            policy::MAX_REDIRECTS
                        ),
                        resolved_url: Some(current.to_string()),
                        downloaded: 0,
                    });
                }
                let location = response.location.ok_or_else(|| FlowError::Failed {
                    message: format!(
                        "Перенаправление HTTP {} без заголовка Location.",
                        response.status
                    ),
                    resolved_url: Some(current.to_string()),
                    downloaded: 0,
                })?;
                let next = policy::resolve_redirect(&current, &location).map_err(|message| {
                    FlowError::Failed {
                        message,
                        resolved_url: Some(current.to_string()),
                        downloaded: 0,
                    }
                })?;
                policy::check_url_against_hosts(&next, &hosts).map_err(|message| FlowError::Failed {
                    message: format!("Перенаправление отклонено: {message}."),
                    resolved_url: Some(current.to_string()),
                    downloaded: 0,
                })?;
                current = next;
                continue;
            }
            break (current, response);
        }
    };

    if response.status != 200 {
        return Err(FlowError::Failed {
            message: format!("Сервер вернул HTTP {} при загрузке файла.", response.status),
            resolved_url: Some(final_url.to_string()),
            downloaded: 0,
        });
    }

    let HttpResponse { content_length, body, .. } = response;
    if let Some(length) = content_length {
        if length > service.limits.max_bytes {
            return Err(FlowError::Failed {
                message: format!(
                    "Сервер сообщает размер файла {length} байт — это больше допустимого лимита ({} байт).",
                    service.limits.max_bytes
                ),
                resolved_url: Some(final_url.to_string()),
                downloaded: 0,
            });
        }
        if let Some(expected) = size_hint {
            if length != expected {
                return Err(FlowError::Failed {
                    message: format!(
                        "Размер файла на сервере ({length} байт) не совпадает с заявленным ({expected} байт)."
                    ),
                    resolved_url: Some(final_url.to_string()),
                    downloaded: 0,
                });
            }
        }
    }

    // 4. Временный файл и потоковая запись с контролем отмены/таймаута/лимита.
    let tmp_dir = service.dir.join(".tmp");
    let quarantine_dir = service.dir.join("quarantine");
    tokio::fs::create_dir_all(&tmp_dir)
        .await
        .map_err(|error| failed(format!("Не удалось создать каталог загрузок: {error}")))?;
    tokio::fs::create_dir_all(&quarantine_dir)
        .await
        .map_err(|error| failed(format!("Не удалось создать каталог карантина: {error}")))?;
    let part_path = tmp_dir.join(format!("{task_id}.part"));

    let mut file = tokio::fs::File::create(&part_path)
        .await
        .map_err(|error| failed(format!("Не удалось создать временный файл: {error}")))?;
    let mut stream = body;
    let mut hasher = Sha256::new();
    let mut downloaded: u64 = 0;
    let mut last_progress = Instant::now();

    loop {
        let next = tokio::select! {
            _ = wait_cancel(cancel_rx) => {
                drop(file);
                let _ = tokio::fs::remove_file(&part_path).await;
                return Err(FlowError::Cancelled);
            }
            result = tokio::time::timeout(service.limits.idle_timeout, stream.next()) => result,
        };
        let chunk: Bytes = match next {
            Err(_) => {
                drop(file);
                let _ = tokio::fs::remove_file(&part_path).await;
                return Err(FlowError::Failed {
                    message: "Превышено время ожидания данных от сервера — загрузка остановлена.".to_string(),
                    resolved_url: Some(final_url.to_string()),
                    downloaded,
                });
            }
            Ok(None) => break,
            Ok(Some(Err(message))) => {
                drop(file);
                let _ = tokio::fs::remove_file(&part_path).await;
                return Err(FlowError::Failed {
                    message: format!("Ошибка сети при загрузке: {message}"),
                    resolved_url: Some(final_url.to_string()),
                    downloaded,
                });
            }
            Ok(Some(Ok(chunk))) => chunk,
        };

        if chunk.is_empty() {
            continue;
        }
        downloaded = downloaded.saturating_add(chunk.len() as u64);
        if downloaded > service.limits.max_bytes {
            drop(file);
            let _ = tokio::fs::remove_file(&part_path).await;
            return Err(FlowError::Failed {
                message: format!(
                    "Загрузка остановлена: файл превысил допустимый лимит ({} байт).",
                    service.limits.max_bytes
                ),
                resolved_url: Some(final_url.to_string()),
                downloaded,
            });
        }
        if let Some(expected) = size_hint {
            if downloaded > expected {
                drop(file);
                let _ = tokio::fs::remove_file(&part_path).await;
                return Err(FlowError::Failed {
                    message: format!(
                        "Загрузка остановлена: файл больше заявленного размера ({expected} байт)."
                    ),
                    resolved_url: Some(final_url.to_string()),
                    downloaded,
                });
            }
        }
        hasher.update(&chunk);
        if let Err(error) = file.write_all(&chunk).await {
            drop(file);
            let _ = tokio::fs::remove_file(&part_path).await;
            return Err(FlowError::Failed {
                message: format!("Не удалось записать файл на диск: {error}"),
                resolved_url: Some(final_url.to_string()),
                downloaded,
            });
        }
        if last_progress.elapsed() >= service.limits.progress_interval {
            last_progress = Instant::now();
            let _ = service.mutate(task_id, |task| task.downloaded_bytes = downloaded);
        }
    }

    if let Err(error) = file.flush().await {
        drop(file);
        let _ = tokio::fs::remove_file(&part_path).await;
        return Err(FlowError::Failed {
            message: format!("Не удалось сохранить файл на диск: {error}"),
            resolved_url: Some(final_url.to_string()),
            downloaded,
        });
    }
    drop(file);

    if let Some(expected) = size_hint {
        if downloaded != expected {
            let _ = tokio::fs::remove_file(&part_path).await;
            return Err(FlowError::Failed {
                message: format!(
                    "Размер загруженного файла ({downloaded} байт) не совпадает с заявленным ({expected} байт)."
                ),
                resolved_url: Some(final_url.to_string()),
                downloaded,
            });
        }
    }

    // 5. Проверка SHA-256.
    let _ = service.mutate(task_id, |task| {
        task.status = DownloadStatus::Verifying;
        task.downloaded_bytes = downloaded;
        task.resolved_url = Some(final_url.to_string());
    });
    let actual_sha256 = integrity::to_hex(&hasher.finalize());
    let extension = package.kind.extension();
    let safe_id = package.id.as_str();

    if let Some(expected) = &expected_sha256 {
        if !actual_sha256.eq_ignore_ascii_case(expected) {
            let quarantine_path = quarantine_dir.join(format!("{safe_id}-{task_id}.{extension}"));
            tokio::fs::rename(&part_path, &quarantine_path).await.map_err(|error| {
                FlowError::Failed {
                    message: format!("SHA-256 не совпадает; не удалось переместить файл в карантин: {error}"),
                    resolved_url: Some(final_url.to_string()),
                    downloaded,
                }
            })?;
            return Ok(DownloadSuccess {
                status: DownloadStatus::ChecksumMismatch,
                expected_sha256: Some(expected.clone()),
                actual_sha256,
                downloaded,
                resolved_url: final_url.to_string(),
                file_path: quarantine_path,
                signature: (
                    SignatureStatus::Unknown,
                    Some("Файл не проверялся: контрольная сумма не совпала.".to_string()),
                ),
            });
        }
    }

    let final_path = service.dir.join(format!("{safe_id}-{task_id}.{extension}"));
    tokio::fs::rename(&part_path, &final_path).await.map_err(|error| FlowError::Failed {
        message: format!("Не удалось сохранить файл: {error}"),
        resolved_url: Some(final_url.to_string()),
        downloaded,
    })?;

    // 6. Подпись Authenticode (WinVerifyTrust в отдельном потоке).
    let verifier = Arc::clone(&service.verifier);
    let verify_path = final_path.clone();
    let signature = tokio::task::spawn_blocking(move || verifier.verify(&verify_path))
        .await
        .unwrap_or_else(|error| {
            (
                SignatureStatus::Unknown,
                Some(format!("Проверка подписи не выполнена: {error}")),
            )
        });

    let status = if expected_sha256.is_some() {
        DownloadStatus::Verified
    } else {
        DownloadStatus::UnverifiedChecksum
    };
    Ok(DownloadSuccess {
        status,
        expected_sha256,
        actual_sha256,
        downloaded,
        resolved_url: final_url.to_string(),
        file_path: final_path,
        signature,
    })
}

fn finalize(
    service: &DownloadService,
    task_id: &str,
    package: &PackageSpec,
    outcome: Result<DownloadSuccess, FlowError>,
) {
    match outcome {
        Ok(success) => {
            let mismatch = success.status == DownloadStatus::ChecksumMismatch;
            let error = if mismatch {
                Some(format!(
                    "SHA-256 не совпадает: ожидалось {}, получено {}. Файл перемещён в карантин.",
                    success.expected_sha256.clone().unwrap_or_default(),
                    success.actual_sha256
                ))
            } else {
                None
            };
            let now = clock::now_iso();
            // Сначала журнал, затем обновление задачи и событие интерфейсу:
            // к моменту, когда UI получит финальный статус, запись уже в журнале.
            let signature_label = success.signature.0.label_ru().to_lowercase();
            match success.status {
                DownloadStatus::Verified => service.journal(
                    &format!("Загрузка завершена: {}", package.title),
                    &format!(
                        "SHA-256 совпадает ({}) · размер {} байт · подпись: {signature_label} · файл {}",
                        success.actual_sha256,
                        success.downloaded,
                        success.file_path.display()
                    ),
                ),
                DownloadStatus::UnverifiedChecksum => service.journal(
                    &format!("Файл скачан без контрольной суммы: {}", package.title),
                    &format!(
                        "Контрольная сумма SHA-256 разработчиком не опубликована — целостность не подтверждена. Размер {} байт · подпись: {signature_label} · файл {}",
                        success.downloaded,
                        success.file_path.display()
                    ),
                ),
                DownloadStatus::ChecksumMismatch => service.journal(
                    &format!("SHA-256 не совпадает: {}", package.title),
                    &format!(
                        "Ожидалось {}, получено {}. Файл перемещён в карантин: {}. Использовать его нельзя.",
                        success.expected_sha256.clone().unwrap_or_default(),
                        success.actual_sha256,
                        success.file_path.display()
                    ),
                ),
                _ => {}
            }
            let _ = service.mutate(task_id, |task| {
                task.status = success.status;
                task.downloaded_bytes = success.downloaded;
                task.size_bytes = Some(success.downloaded);
                task.actual_sha256 = Some(success.actual_sha256.clone());
                task.expected_sha256 = success.expected_sha256.clone();
                task.resolved_url = Some(success.resolved_url.clone());
                task.file_path = Some(success.file_path.display().to_string());
                task.signature_status = success.signature.0;
                task.signature_detail = success.signature.1.clone();
                task.error = error.clone();
                task.completed_at = Some(now.clone());
            });
        }
        Err(FlowError::Cancelled) => {
            let now = clock::now_iso();
            service.journal(
                &format!("Загрузка отменена: {}", package.title),
                "Временный файл удалён; данные не сохранены.",
            );
            let _ = service.mutate(task_id, |task| {
                task.status = DownloadStatus::Cancelled;
                task.error = None;
                task.completed_at = Some(now.clone());
            });
        }
        Err(FlowError::Failed {
            message,
            resolved_url,
            downloaded,
        }) => {
            let now = clock::now_iso();
            service.journal(&format!("Ошибка загрузки: {}", package.title), &message);
            let _ = service.mutate(task_id, |task| {
                task.status = DownloadStatus::Failed;
                task.error = Some(message.clone());
                task.downloaded_bytes = downloaded;
                if resolved_url.is_some() {
                    task.resolved_url = resolved_url;
                }
                task.completed_at = Some(now.clone());
            });
        }
    }
}

/// Тип пакета по коду из строки задачи (для интерфейса и тестов).
pub fn package_kind_label(kind: &str) -> String {
    PackageKind::from_code(kind)
        .map(|kind| kind.label_ru().to_string())
        .unwrap_or_else(|| kind.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packages::{PackageArchitecture, PackageManifest, PACKAGES_SCHEMA_VERSION};
    use crate::storage::Database;
    use futures_util::stream;
    use std::pin::Pin;
    use std::sync::atomic::AtomicUsize;

    type Handler = Box<dyn Fn(&str) -> MockResponse + Send + Sync>;

    enum MockResponse {
        Ok {
            status: u16,
            location: Option<String>,
            content_length: Option<u64>,
            chunks: Vec<Result<Bytes, String>>,
            chunk_delay: Duration,
        },
        Error(String),
        Stall,
    }

    impl MockResponse {
        fn ok(body: impl Into<Bytes>) -> Self {
            let body = body.into();
            MockResponse::Ok {
                status: 200,
                location: None,
                content_length: Some(body.len() as u64),
                chunks: vec![Ok(body)],
                chunk_delay: Duration::ZERO,
            }
        }

        fn chunks(chunks: Vec<&[u8]>, delay: Duration) -> Self {
            let total: usize = chunks.iter().map(|c| c.len()).sum();
            MockResponse::Ok {
                status: 200,
                location: None,
                content_length: Some(total as u64),
                chunks: chunks.into_iter().map(|c| Ok(Bytes::copy_from_slice(c))).collect(),
                chunk_delay: delay,
            }
        }

        fn redirect(status: u16, location: &str) -> Self {
            MockResponse::Ok {
                status,
                location: Some(location.to_string()),
                content_length: Some(0),
                chunks: vec![],
                chunk_delay: Duration::ZERO,
            }
        }
    }

    struct MockTransport {
        handler: Handler,
        calls: Mutex<Vec<String>>,
    }

    impl MockTransport {
        fn new<F>(handler: F) -> Arc<Self>
        where
            F: Fn(&str) -> MockResponse + Send + Sync + 'static,
        {
            Arc::new(Self {
                handler: Box::new(handler),
                calls: Mutex::new(Vec::new()),
            })
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl Transport for MockTransport {
        fn get<'a>(
            &'a self,
            url: &'a str,
        ) -> Pin<Box<dyn std::future::Future<Output = Result<HttpResponse, String>> + Send + 'a>> {
            Box::pin(async move {
                self.calls.lock().unwrap().push(url.to_string());
                match (self.handler)(url) {
                    MockResponse::Error(message) => Err(message),
                    MockResponse::Stall => Ok(HttpResponse {
                        status: 200,
                        location: None,
                        content_length: None,
                        body: stream::pending::<Result<Bytes, String>>().boxed(),
                    }),
                    MockResponse::Ok {
                        status,
                        location,
                        content_length,
                        chunks,
                        chunk_delay,
                    } => {
                        let body = stream::iter(chunks)
                            .then(move |chunk| async move {
                                if !chunk_delay.is_zero() {
                                    tokio::time::sleep(chunk_delay).await;
                                }
                                chunk
                            })
                            .boxed();
                        Ok(HttpResponse {
                            status,
                            location,
                            content_length,
                            body,
                        })
                    }
                }
            })
        }
    }

    struct FixedVerifier {
        status: SignatureStatus,
        detail: Option<String>,
        calls: AtomicUsize,
    }

    impl FixedVerifier {
        fn new(status: SignatureStatus) -> Arc<Self> {
            Arc::new(Self {
                status,
                detail: Some(format!("тест: {}", status.as_str())),
                calls: AtomicUsize::new(0),
            })
        }
    }

    impl SignatureVerifier for FixedVerifier {
        fn verify(&self, _path: &Path) -> (SignatureStatus, Option<String>) {
            self.calls.fetch_add(1, Ordering::SeqCst);
            (self.status, self.detail.clone())
        }
    }

    #[derive(Default)]
    struct CollectingNotifier {
        events: Mutex<Vec<DownloadTask>>,
    }

    impl DownloadNotifier for CollectingNotifier {
        fn notify(&self, task: &DownloadTask) {
            self.events.lock().unwrap().push(task.clone());
        }
    }

    struct TestContext {
        service: Arc<DownloadService>,
        db: Arc<Mutex<Database>>,
        transport: Arc<MockTransport>,
        notifier: Arc<CollectingNotifier>,
        dir: PathBuf,
        packages: Arc<RwLock<PackageIndex>>,
        verifier: Arc<FixedVerifier>,
    }

    impl Drop for TestContext {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn test_limits() -> DownloadLimits {
        DownloadLimits {
            max_bytes: 10 * 1024 * 1024,
            free_space_margin: 1024,
            idle_timeout: Duration::from_millis(400),
            progress_interval: Duration::from_millis(5),
            free_space_override: Some(1024 * 1024 * 1024),
        }
    }

    fn setup(
        packages: Vec<PackageSpec>,
        handler: impl Fn(&str) -> MockResponse + Send + Sync + 'static,
        limits: DownloadLimits,
    ) -> TestContext {
        let seq = TEST_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        let dir = std::env::temp_dir().join(format!("apphub-dl-test-{}-{seq}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let db = Arc::new(Mutex::new(Database::open_in_memory().unwrap()));
        let transport = MockTransport::new(handler);
        let notifier = Arc::new(CollectingNotifier::default());
        let verifier = FixedVerifier::new(SignatureStatus::Unsigned);
        let packages = Arc::new(RwLock::new(PackageIndex::from_specs_for_test(packages)));
        let service = Arc::new(DownloadService::new(
            transport.clone(),
            packages.clone(),
            db.clone(),
            dir.clone(),
            limits,
            notifier.clone(),
            verifier.clone(),
        ));
        TestContext {
            service,
            db,
            transport,
            notifier,
            dir,
            packages,
            verifier,
        }
    }

    fn direct_package(id: &str, url: &str, hosts: &[&str], body: &[u8]) -> PackageSpec {
        PackageSpec {
            id: id.to_string(),
            app_id: "rustwtm".to_string(),
            title: format!("Тестовый пакет {id}"),
            kind: PackageKind::PortableZip,
            architecture: PackageArchitecture::X64,
            version: "1.0.0-test".to_string(),
            source: PackageSource::Direct {
                url: url.to_string(),
                hosts: hosts.iter().map(|host| host.to_string()).collect(),
            },
            size_bytes: Some(body.len() as u64),
            sha256: Some(integrity::sha256_hex(body)),
            executable: None,
            release_notes: None,
            license: None,
            config_paths: Vec::new(),
            notes: "Тестовый пакет".to_string(),
        }
    }

    fn simple_package(id: &str, body: &[u8]) -> PackageSpec {
        direct_package(
            id,
            &format!("https://downloads.example.org/{id}.zip"),
            &["downloads.example.org"],
            body,
        )
    }

    async fn wait_terminal(service: &Arc<DownloadService>, task_id: &str) -> DownloadTask {
        for _ in 0..500 {
            let task = service.get(task_id).unwrap().expect("задача существует");
            if task.status.is_terminal() {
                return task;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("задача {task_id} не завершилась вовремя");
    }

    fn journal_entries(ctx: &TestContext) -> Vec<journal::JournalEntry> {
        let db = ctx.db.lock().unwrap();
        journal::list(db.conn(), 50).unwrap()
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn downloads_verifies_checksum_and_signature() {
        let body = b"PK\x03\x04 pretend this is a portable zip payload";
        let pkg = simple_package("sample-portable", body);
        let ctx = setup(vec![pkg.clone()], |_| MockResponse::ok(&body[..]), test_limits());

        let created = ctx.service.start("sample-portable").unwrap();
        assert_eq!(created.status, DownloadStatus::Queued);
        assert_eq!(created.attempts, 1);
        assert_eq!(created.expected_sha256.as_deref(), Some(integrity::sha256_hex(body).as_str()));

        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Verified);
        assert_eq!(done.downloaded_bytes, body.len() as u64);
        assert_eq!(done.actual_sha256.as_deref(), Some(integrity::sha256_hex(body).as_str()));
        assert_eq!(done.signature_status, SignatureStatus::Unsigned);
        assert!(done.error.is_none());
        assert!(done.completed_at.is_some());

        let path = PathBuf::from(done.file_path.clone().unwrap());
        assert!(path.starts_with(&ctx.dir));
        assert!(path.to_string_lossy().ends_with(".zip"));
        assert_eq!(std::fs::read(&path).unwrap(), body);
        assert!(!ctx.dir.join(".tmp").join(format!("{}.part", created.id)).exists());
        assert_eq!(ctx.verifier.calls.load(Ordering::SeqCst), 1, "подпись проверяется один раз");

        // События: прогресс и финальное состояние дошли до получателя.
        let events = ctx.notifier.events.lock().unwrap().clone();
        assert!(events.iter().any(|event| event.status == DownloadStatus::Downloading));
        assert!(events.iter().any(|event| event.status == DownloadStatus::Verifying));
        assert_eq!(events.last().unwrap().status, DownloadStatus::Verified);

        // Журнал: начало и успешное завершение.
        let entries = journal_entries(&ctx);
        assert!(entries.iter().any(|e| e.kind == "download" && e.title.starts_with("Загрузка начата")));
        let finished = entries
            .iter()
            .find(|e| e.title.starts_with("Загрузка завершена"))
            .expect("запись о завершении");
        assert!(finished.detail.contains("SHA-256 совпадает"), "{}", finished.detail);
        assert!(finished.detail.contains("не подписан"), "{}", finished.detail);

        // Список задач от новых к старым.
        assert_eq!(ctx.service.list().unwrap().len(), 1);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn trusted_signature_is_recorded() {
        let body = b"signed payload";
        let ctx = setup(vec![simple_package("signed", body)], |_| MockResponse::ok(&body[..]), test_limits());
        // Подменяем верификатор на «доверенная подпись».
        let service = Arc::new(DownloadService::new(
            ctx.transport.clone(),
            ctx.packages.clone(),
            ctx.db.clone(),
            ctx.dir.clone(),
            test_limits(),
            ctx.notifier.clone(),
            FixedVerifier::new(SignatureStatus::Trusted),
        ));
        let created = service.start("signed").unwrap();
        let done = wait_terminal(&service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Verified);
        assert_eq!(done.signature_status, SignatureStatus::Trusted);
        let entries = journal_entries(&ctx);
        assert!(entries
            .iter()
            .any(|e| e.title.starts_with("Загрузка завершена") && e.detail.contains("подпись: подпись authenticode действительна")));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn checksum_mismatch_quarantines_file() {
        let body = b"expected payload";
        let mut pkg = simple_package("bad-hash", body);
        pkg.sha256 = Some("0".repeat(64));
        let ctx = setup(vec![pkg], |_| MockResponse::ok(&body[..]), test_limits());

        let created = ctx.service.start("bad-hash").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::ChecksumMismatch);
        assert_eq!(done.actual_sha256.as_deref(), Some(integrity::sha256_hex(body).as_str()));
        assert_eq!(done.expected_sha256.as_deref(), Some("0".repeat(64).as_str()));
        let error = done.error.unwrap();
        assert!(error.contains("SHA-256 не совпадает"), "{error}");

        let quarantine = PathBuf::from(done.file_path.clone().unwrap());
        assert!(quarantine.starts_with(ctx.dir.join("quarantine")));
        assert_eq!(std::fs::read(&quarantine).unwrap(), body);
        assert!(!ctx.dir.join("bad-hash").exists());
        assert!(!ctx.dir.join(".tmp").join(format!("{}.part", created.id)).exists());
        assert_eq!(ctx.verifier.calls.load(Ordering::SeqCst), 0, "подпись не проверяется при несовпадении хеша");

        let entries = journal_entries(&ctx);
        let mismatch = entries
            .iter()
            .find(|e| e.title.starts_with("SHA-256 не совпадает"))
            .expect("запись о несовпадении");
        assert!(mismatch.detail.contains("карантин"), "{}", mismatch.detail);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn missing_checksum_marks_unverified() {
        let body = b"payload without published checksum";
        let mut pkg = simple_package("no-checksum", body);
        pkg.sha256 = None;
        let ctx = setup(vec![pkg], |_| MockResponse::ok(&body[..]), test_limits());

        let created = ctx.service.start("no-checksum").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::UnverifiedChecksum);
        assert!(done.expected_sha256.is_none());
        assert_eq!(done.actual_sha256.as_deref(), Some(integrity::sha256_hex(body).as_str()));
        assert!(done.error.is_none());
        let path = PathBuf::from(done.file_path.unwrap());
        assert!(path.starts_with(&ctx.dir));
        assert!(!path.starts_with(ctx.dir.join("quarantine")));

        let entries = journal_entries(&ctx);
        let note = entries
            .iter()
            .find(|e| e.title.starts_with("Файл скачан без контрольной суммы"))
            .expect("честная запись об отсутствии контрольной суммы");
        assert!(note.detail.contains("не опубликована"), "{}", note.detail);
        assert!(!entries.iter().any(|e| e.title.starts_with("Загрузка завершена")));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cancel_removes_partial_file_and_records_event() {
        let body = b"0123456789abcdef";
        let pkg = simple_package("slow-download", body);
        let ctx = setup(
            vec![pkg],
            |_| MockResponse::chunks(vec![&body[..4], &body[4..8], &body[8..12], &body[12..]], Duration::from_millis(60)),
            test_limits(),
        );

        let created = ctx.service.start("slow-download").unwrap();
        tokio::time::sleep(Duration::from_millis(40)).await;
        let current = ctx.service.cancel(&created.id).expect("загрузка активна");
        assert!(!current.status.is_terminal() || current.status == DownloadStatus::Cancelled);

        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Cancelled);
        assert!(done.file_path.is_none());
        assert!(done.completed_at.is_some());
        assert!(!ctx.dir.join(".tmp").join(format!("{}.part", created.id)).exists());
        assert!(!ctx.dir.join("slow-download").exists());
        assert_eq!(ctx.verifier.calls.load(Ordering::SeqCst), 0);

        let entries = journal_entries(&ctx);
        assert!(entries.iter().any(|e| e.title.starts_with("Загрузка отменена")));

        // Отменять завершённую задачу нельзя.
        let error = ctx.service.cancel(&created.id).expect_err("завершённую задачу не отменить");
        assert!(error.contains("уже завершена"), "{error}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn network_error_then_retry_succeeds() {
        let body = b"payload delivered on second attempt";
        let pkg = simple_package("flaky", body);
        let attempts = Arc::new(AtomicUsize::new(0));
        let attempts_handler = attempts.clone();
        let ctx = setup(
            vec![pkg],
            move |_| {
                if attempts_handler.fetch_add(1, Ordering::SeqCst) == 0 {
                    MockResponse::Error("соединение сброшено (тест)".to_string())
                } else {
                    MockResponse::ok(&body[..])
                }
            },
            test_limits(),
        );

        let created = ctx.service.start("flaky").unwrap();
        let failed_task = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(failed_task.status, DownloadStatus::Failed);
        assert_eq!(failed_task.attempts, 1);
        assert!(failed_task.error.as_deref().unwrap().contains("соединение сброшено"));
        assert!(!ctx.dir.join(".tmp").join(format!("{}.part", created.id)).exists());

        let entries = journal_entries(&ctx);
        assert!(entries.iter().any(|e| e.title.starts_with("Ошибка загрузки")));

        let retried = ctx.service.retry(&created.id).expect("повтор после ошибки");
        assert_eq!(retried.status, DownloadStatus::Queued);
        assert_eq!(retried.attempts, 2);
        assert!(retried.error.is_none());
        assert_eq!(retried.downloaded_bytes, 0);

        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Verified);
        assert_eq!(done.attempts, 2);
        assert_eq!(done.id, created.id, "повтор продолжает ту же задачу");
        assert_eq!(std::fs::read(PathBuf::from(done.file_path.unwrap())).unwrap(), body);

        // Успешную загрузку повторять нельзя.
        let error = ctx.service.retry(&created.id).expect_err("успешный повтор не нужен");
        assert!(error.contains("повтор не требуется"), "{error}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn redirect_to_disallowed_host_is_blocked() {
        let body = b"payload";
        let pkg = direct_package(
            "redirect-evil",
            "https://downloads.example.org/app.zip",
            &["downloads.example.org"],
            body,
        );
        let ctx = setup(
            vec![pkg],
            |url| {
                if url.starts_with("https://downloads.example.org/") {
                    MockResponse::redirect(302, "https://evil.example/app.zip")
                } else {
                    MockResponse::ok(&body[..])
                }
            },
            test_limits(),
        );

        let created = ctx.service.start("redirect-evil").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Failed);
        let error = done.error.unwrap();
        assert!(error.contains("Перенаправление отклонено"), "{error}");
        assert!(error.contains("evil.example"), "{error}");
        assert_eq!(ctx.transport.calls(), vec!["https://downloads.example.org/app.zip"], "на чужой домен не ходили");
        assert!(done.file_path.is_none());
        assert!(!ctx.dir.join(".tmp").join(format!("{}.part", created.id)).exists());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn redirect_to_disallowed_scheme_is_blocked() {
        let body = b"payload";
        let pkg = simple_package("redirect-http", body);
        let ctx = setup(
            vec![pkg],
            |_| MockResponse::redirect(301, "http://downloads.example.org/app.zip"),
            test_limits(),
        );
        let created = ctx.service.start("redirect-http").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Failed);
        let error = done.error.unwrap();
        assert!(error.contains("https"), "{error}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn redirect_within_allowed_hosts_is_followed() {
        let body = b"payload after redirect";
        let pkg = direct_package(
            "redirect-ok",
            "https://downloads.example.org/app.zip",
            &["downloads.example.org", "cdn.example.org"],
            body,
        );
        let ctx = setup(
            vec![pkg],
            |url| {
                if url == "https://downloads.example.org/app.zip" {
                    MockResponse::redirect(302, "/files/app.zip")
                } else if url == "https://downloads.example.org/files/app.zip" {
                    MockResponse::redirect(302, "https://cdn.example.org/app.zip")
                } else {
                    MockResponse::ok(&body[..])
                }
            },
            test_limits(),
        );
        let created = ctx.service.start("redirect-ok").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Verified);
        assert_eq!(done.resolved_url.as_deref(), Some("https://cdn.example.org/app.zip"));
        assert_eq!(done.source_url, "https://downloads.example.org/app.zip");
        assert_eq!(ctx.transport.calls().len(), 3);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn too_many_redirects_fails() {
        let body = b"payload";
        let pkg = simple_package("redirect-loop", body);
        let ctx = setup(
            vec![pkg],
            |url| MockResponse::redirect(302, &format!("{url}?again")),
            test_limits(),
        );
        let created = ctx.service.start("redirect-loop").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Failed);
        assert!(done.error.unwrap().contains("Слишком много перенаправлений"));
        assert_eq!(ctx.transport.calls().len(), policy::MAX_REDIRECTS + 1);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn oversized_stream_is_aborted_and_partial_removed() {
        let body = b"0123456789";
        let mut pkg = simple_package("too-big", body);
        pkg.size_bytes = None;
        pkg.sha256 = None;
        let mut limits = test_limits();
        limits.max_bytes = 8;
        let ctx = setup(
            vec![pkg],
            |_| MockResponse::Ok {
                status: 200,
                location: None,
                content_length: None,
                chunks: vec![Ok(Bytes::from_static(b"12345")), Ok(Bytes::from_static(b"67890"))],
                chunk_delay: Duration::ZERO,
            },
            limits,
        );
        let created = ctx.service.start("too-big").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Failed);
        assert!(done.error.unwrap().contains("превысил допустимый лимит"));
        assert!(!ctx.dir.join(".tmp").join(format!("{}.part", created.id)).exists());
        assert!(done.file_path.is_none());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn declared_size_mismatch_is_rejected_before_download() {
        let body = b"0123456789";
        let mut pkg = simple_package("size-mismatch", body);
        pkg.size_bytes = Some(999);
        let ctx = setup(
            vec![pkg],
            |_| MockResponse::Ok {
                status: 200,
                location: None,
                content_length: Some(10),
                chunks: vec![Ok(Bytes::from_static(body))],
                chunk_delay: Duration::ZERO,
            },
            test_limits(),
        );
        let created = ctx.service.start("size-mismatch").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Failed);
        let error = done.error.unwrap();
        assert!(error.contains("не совпадает с заявленным"), "{error}");
        assert_eq!(ctx.transport.calls().len(), 1, "запрошены только заголовки, тело не скачивалось");
        assert!(!ctx.dir.join(".tmp").join(format!("{}.part", created.id)).exists());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn stream_size_mismatch_and_no_content_length_fails_at_end() {
        let body = b"0123456789";
        let mut pkg = simple_package("size-short", body);
        pkg.size_bytes = Some(20);
        let ctx = setup(
            vec![pkg],
            |_| MockResponse::Ok {
                status: 200,
                location: None,
                content_length: None,
                chunks: vec![Ok(Bytes::from_static(body))],
                chunk_delay: Duration::ZERO,
            },
            test_limits(),
        );
        let created = ctx.service.start("size-short").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Failed);
        let error = done.error.unwrap();
        assert!(error.contains("не совпадает с заявленным"), "{error}");
        assert!(!ctx.dir.join(".tmp").join(format!("{}.part", created.id)).exists());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn insufficient_disk_space_fails_before_start() {
        let body = b"payload";
        let pkg = simple_package("no-space", body);
        let mut limits = test_limits();
        limits.free_space_override = Some(100);
        limits.free_space_margin = 1024;
        let ctx = setup(vec![pkg], |_| MockResponse::ok(&body[..]), limits);
        let error = ctx.service.start("no-space").expect_err("места не хватает");
        assert!(error.contains("Недостаточно места"), "{error}");
        assert!(ctx.transport.calls().is_empty());
        assert!(ctx.service.list().unwrap().is_empty(), "задача не создаётся");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn idle_timeout_marks_failed() {
        let body = b"payload";
        let pkg = simple_package("stall", body);
        let mut limits = test_limits();
        limits.idle_timeout = Duration::from_millis(60);
        let ctx = setup(vec![pkg], |_| MockResponse::Stall, limits);
        let created = ctx.service.start("stall").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Failed);
        assert!(done.error.unwrap().contains("Превышено время ожидания данных"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn github_release_resolves_asset_and_downloads() {
        let body = b"github release payload";
        let asset_sha = integrity::sha256_hex(body);
        let asset = PackageSpec {
            id: "rustwtm-github".to_string(),
            app_id: "rustwtm".to_string(),
            title: "RustWTM GitHub Release".to_string(),
            kind: PackageKind::PortableZip,
            architecture: PackageArchitecture::X64,
            version: "2.0.0".to_string(),
            source: PackageSource::GitHubRelease {
                repo: "owner/rustwtm".to_string(),
                tag: None,
                asset_name: "RustWTM-2.0.0-win64.zip".to_string(),
            },
            size_bytes: None,
            sha256: None,
            executable: None,
            release_notes: None,
            license: None,
            config_paths: Vec::new(),
            notes: String::new(),
        };
        let release_json = format!(
            r#"{{"tag_name":"v2.0.0","draft":false,"prerelease":false,"assets":[
                {{"name":"notes.txt","size":10,"browser_download_url":"https://github.com/owner/rustwtm/releases/download/v2.0.0/notes.txt"}},
                {{"name":"RustWTM-2.0.0-win64.zip","size":{},"browser_download_url":"https://github.com/owner/rustwtm/releases/download/v2.0.0/RustWTM-2.0.0-win64.zip","digest":"sha256:{}"}}
            ]}}"#,
            body.len(),
            asset_sha
        );
        let ctx = setup(
            vec![asset],
            move |url| {
                if url == "https://api.github.com/repos/owner/rustwtm/releases/latest" {
                    let json = release_json.clone();
                    MockResponse::Ok {
                        status: 200,
                        location: None,
                        content_length: Some(json.len() as u64),
                        chunks: vec![Ok(Bytes::from(json))],
                        chunk_delay: Duration::ZERO,
                    }
                } else if url == "https://github.com/owner/rustwtm/releases/download/v2.0.0/RustWTM-2.0.0-win64.zip" {
                    MockResponse::redirect(302, "https://objects.githubusercontent.com/github-production-release-asset/123?token=abc")
                } else if url.starts_with("https://objects.githubusercontent.com/") {
                    MockResponse::ok(&body[..])
                } else {
                    MockResponse::Error(format!("неожиданный URL в тесте: {url}"))
                }
            },
            test_limits(),
        );

        let created = ctx.service.start("rustwtm-github").unwrap();
        assert_eq!(created.source_url, "https://github.com/owner/rustwtm/releases/latest");
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Verified, "error={:?}", done.error);
        assert_eq!(done.expected_sha256.as_deref(), Some(asset_sha.as_str()), "digest GitHub использован как SHA-256");
        assert_eq!(
            done.resolved_url.as_deref(),
            Some("https://objects.githubusercontent.com/github-production-release-asset/123?token=abc")
        );
        assert_eq!(std::fs::read(PathBuf::from(done.file_path.unwrap())).unwrap(), body);

        let calls = ctx.transport.calls();
        assert_eq!(calls[0], "https://api.github.com/repos/owner/rustwtm/releases/latest");
        assert_eq!(calls[1], "https://github.com/owner/rustwtm/releases/download/v2.0.0/RustWTM-2.0.0-win64.zip");
        assert!(calls[2].starts_with("https://objects.githubusercontent.com/"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn github_release_missing_asset_or_bad_api_fails_cleanly() {
        let body = b"x";
        let pkg = PackageSpec {
            id: "gh-missing".to_string(),
            app_id: "rustwtm".to_string(),
            title: "GitHub missing asset".to_string(),
            kind: PackageKind::Exe,
            architecture: PackageArchitecture::X64,
            version: "1.0".to_string(),
            source: PackageSource::GitHubRelease {
                repo: "owner/repo".to_string(),
                tag: Some("v1.0.0".to_string()),
                asset_name: "Missing.exe".to_string(),
            },
            size_bytes: None,
            sha256: None,
            executable: None,
            release_notes: None,
            license: None,
            config_paths: Vec::new(),
            notes: String::new(),
        };
        let ctx = setup(
            vec![pkg],
            move |_| {
                let json = r#"{"tag_name":"v1.0.0","assets":[{"name":"Other.exe","size":1,"browser_download_url":"https://github.com/owner/repo/releases/download/v1.0.0/Other.exe"}]}"#;
                MockResponse::Ok {
                    status: 200,
                    location: None,
                    content_length: Some(json.len() as u64),
                    chunks: vec![Ok(Bytes::from_static(json.as_bytes()))],
                    chunk_delay: Duration::ZERO,
                }
            },
            test_limits(),
        );
        let created = ctx.service.start("gh-missing").unwrap();
        let done = wait_terminal(&ctx.service, &created.id).await;
        assert_eq!(done.status, DownloadStatus::Failed);
        let error = done.error.unwrap();
        assert!(error.contains("нет файла «Missing.exe»"), "{error}");
        assert!(error.contains("Other.exe"), "{error}");
        let calls = ctx.transport.calls();
        assert_eq!(calls, vec!["https://api.github.com/repos/owner/repo/releases/tags/v1.0.0"]);
        let _ = body;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn unknown_package_is_rejected() {
        let ctx = setup(vec![], |_| MockResponse::ok("x"), test_limits());
        let error = ctx.service.start("no-such-package").expect_err("пакета нет в индексе");
        assert!(error.contains("не найден в индексе пакетов"), "{error}");
        assert!(ctx.service.list().unwrap().is_empty());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn recover_interrupted_marks_unfinished_tasks() {
        let ctx = setup(vec![], |_| MockResponse::ok("x"), test_limits());
        let now = clock::now_iso();
        {
            let db = ctx.db.lock().unwrap();
            let conn = db.conn();
            for (id, status) in [
                ("dl-old-downloading", "downloading"),
                ("dl-old-verified", "verified"),
                ("dl-old-failed", "failed"),
            ] {
                conn.execute(
                    "INSERT INTO downloads (id, package_id, app_id, title, kind, version, package_json, \
                     source_url, downloaded_bytes, status, attempts, created_at, updated_at) \
                     VALUES (?1, 'pkg', 'app', 'Title', 'portable_zip', '1.0', '{}', 'https://example.org', 5, ?2, 1, ?3, ?3)",
                    params![id, status, now],
                )
                .unwrap();
            }
            assert_eq!(recover_interrupted(conn).unwrap(), 1);

            let interrupted = get_task(conn, "dl-old-downloading").unwrap().unwrap();
            assert_eq!(interrupted.status, DownloadStatus::Interrupted);
            assert!(interrupted.error.unwrap().contains("прервана"));
            assert!(interrupted.completed_at.is_some());

            let verified = get_task(conn, "dl-old-verified").unwrap().unwrap();
            assert_eq!(verified.status, DownloadStatus::Verified, "завершённые задачи не трогаем");
            let failed = get_task(conn, "dl-old-failed").unwrap().unwrap();
            assert_eq!(failed.status, DownloadStatus::Failed);
        }
        let entries = journal_entries(&ctx);
        assert!(entries.iter().any(|e| e.title.contains("Прерваны незавершённые загрузки")));
        // Повторный вызов ничего не меняет.
        let db = ctx.db.lock().unwrap();
        assert_eq!(recover_interrupted(db.conn()).unwrap(), 0);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn tasks_are_listed_newest_first_and_task_serializes() {
        let body = b"payload";
        let ctx = setup(
            vec![simple_package("first", body), simple_package("second", body)],
            |_| MockResponse::ok(&body[..]),
            test_limits(),
        );
        let first = ctx.service.start("first").unwrap();
        let _ = wait_terminal(&ctx.service, &first.id).await;
        tokio::time::sleep(Duration::from_millis(5)).await;
        let second = ctx.service.start("second").unwrap();
        let _ = wait_terminal(&ctx.service, &second.id).await;

        let tasks = ctx.service.list().unwrap();
        assert_eq!(tasks.len(), 2);
        assert_eq!(tasks[0].id, second.id);
        assert_eq!(tasks[1].id, first.id);

        let json = serde_json::to_value(&tasks[0]).unwrap();
        assert_eq!(json["status"], "verified");
        assert_eq!(json["signature_status"], "unsigned");
        assert!(json["resolved_url"].is_string());
    }

    #[test]
    fn status_and_kind_helpers() {
        for status in [
            DownloadStatus::Queued,
            DownloadStatus::Downloading,
            DownloadStatus::Verifying,
            DownloadStatus::Verified,
            DownloadStatus::UnverifiedChecksum,
            DownloadStatus::ChecksumMismatch,
            DownloadStatus::Failed,
            DownloadStatus::Cancelled,
            DownloadStatus::Interrupted,
        ] {
            assert_eq!(DownloadStatus::from_code(status.code()), Some(status));
            assert!(!status.label_ru().is_empty());
        }
        assert_eq!(DownloadStatus::from_code("bogus"), None);
        assert!(DownloadStatus::Verified.is_terminal());
        assert!(!DownloadStatus::Downloading.is_terminal());
        assert_eq!(package_kind_label("portable_zip"), "Portable ZIP");
        assert_eq!(package_kind_label("custom"), "custom");
    }

    #[test]
    fn package_manifest_schema_constant_is_consistent() {
        assert_eq!(PACKAGES_SCHEMA_VERSION, "0.1.0-draft");
        let manifest = PackageManifest {
            schema_version: PACKAGES_SCHEMA_VERSION.into(),
            generated_at: String::new(),
            source_date: String::new(),
            notes: String::new(),
            packages: vec![],
        };
        assert!(manifest.packages.is_empty());
    }
}

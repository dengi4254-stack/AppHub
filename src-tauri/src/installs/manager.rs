//! Установка и инвентаризация (Этап 4).
//!
//! Сценарий:
//! 1. `prepare` — по завершённой загрузке (`verified` / `unverified_checksum`)
//!    формирует план установки: перепроверяет файл на диске (SHA-256), собирает
//!    предупреждения (подпись, контрольная сумма, эвристики каталога) и
//!    требования к подтверждению. Установщик при этом не запускается.
//! 2. `confirm` — только после явного подтверждения (и отдельного подтверждения
//!    для записей с возможным изменением системного поведения) запускает
//!    фоновую операцию:
//!    - Portable ZIP: безопасная распаковка в папку установки (см. `archive`);
//!    - EXE/MSI: обычный запуск установщика с показом окон и UAC (см. `launcher`),
//!      ожидание завершения, сравнение снимков реестра «до/после»;
//!    - результат подтверждается по доступным данным: распакованные файлы или
//!      новые записи в реестре. Если подтвердить успех нельзя — статус
//!      `completed_unverified` с пояснением, а не ложное «успешно».
//! 3. `uninstall` — Portable: удаление только записанной папки установки
//!    (с повторной проверкой безопасного пути); EXE/MSI: запуск штатного
//!    деинсталлятора из реестра. `launch_installed` запускает установленный
//!    Portable-исполняемый файл.

use super::archive::{self, ExtractLimits};
use super::inventory::{SystemInventory, SystemProgram};
use super::launcher::{self, LaunchOutcome, LaunchSpec, ProcessLauncher};
use crate::clock;
use crate::downloads::integrity::{self, SignatureStatus};
use crate::downloads::manager::{get_task, list_tasks, DownloadStatus};
use crate::journal;
use crate::packages::{PackageIndex, PackageKind, PackageSpec};
use crate::storage::Database;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use tauri::{AppHandle, Emitter};

pub const EVENT_NAME: &str = "installs://changed";
pub const APPS_DIR_NAME: &str = "apps";

const FLAG_SHELL: &str = "review_possible_shell_or_desktop_change";
const FLAG_ADMIN: &str = "review_possible_admin_or_service";

// ---------------------------------------------------------------------------
// Модели
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallStatus {
    /// План создан, ждёт явного подтверждения.
    Planned,
    /// Portable ZIP распаковывается.
    Extracting,
    /// Установщик EXE/MSI запущен и ожидает завершения.
    Launching,
    /// Успех подтверждён (файлы распакованы / найдены новые программы в реестре).
    Completed,
    /// Операция завершилась, но успех не подтверждён — нужна ручная проверка.
    CompletedUnverified,
    Failed,
    Cancelled,
}

impl InstallStatus {
    pub fn code(self) -> &'static str {
        match self {
            InstallStatus::Planned => "planned",
            InstallStatus::Extracting => "extracting",
            InstallStatus::Launching => "launching",
            InstallStatus::Completed => "completed",
            InstallStatus::CompletedUnverified => "completed_unverified",
            InstallStatus::Failed => "failed",
            InstallStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Some(match code {
            "planned" => InstallStatus::Planned,
            "extracting" => InstallStatus::Extracting,
            "launching" => InstallStatus::Launching,
            "completed" => InstallStatus::Completed,
            "completed_unverified" => InstallStatus::CompletedUnverified,
            "failed" => InstallStatus::Failed,
            "cancelled" => InstallStatus::Cancelled,
            _ => return None,
        })
    }

    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            InstallStatus::Completed
                | InstallStatus::CompletedUnverified
                | InstallStatus::Failed
                | InstallStatus::Cancelled
        )
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            InstallStatus::Planned => "Ожидает подтверждения",
            InstallStatus::Extracting => "Распаковка…",
            InstallStatus::Launching => "Установщик запущен…",
            InstallStatus::Completed => "Установлено",
            InstallStatus::CompletedUnverified => "Завершено, но не подтверждено",
            InstallStatus::Failed => "Ошибка установки",
            InstallStatus::Cancelled => "Отменено",
        }
    }
}

/// План или операция установки (строка таблицы `installs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallTask {
    pub id: String,
    pub package_id: String,
    pub app_id: String,
    pub title: String,
    pub kind: String,
    pub version: String,
    pub download_task_id: Option<String>,
    pub source_file: String,
    pub file_sha256: Option<String>,
    pub status: InstallStatus,
    /// Папка установки для Portable ZIP (по умолчанию или выбранная пользователем).
    pub target_dir: Option<String>,
    pub executable_path: Option<String>,
    pub installer_exit_code: Option<i64>,
    /// Итог операции для человека (что подтверждено, что обнаружено).
    pub result: Option<String>,
    /// Новые записи реестра, появившиеся после работы установщика.
    pub detected: Vec<SystemProgram>,
    pub error: Option<String>,
    pub signature_status: SignatureStatus,
    pub checksum_verified: bool,
    pub requires_risk_acceptance: bool,
    pub requires_special_confirmation: bool,
    pub warnings: Vec<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    /// Для обновления: id записи `installed_apps`, которую заменяет операция.
    pub update_installed_id: Option<String>,
    /// Папка резервной копии конфигурации, если пользователь её запросил.
    pub backup_dir: Option<String>,
}

impl InstallTask {
    pub fn is_active(&self) -> bool {
        matches!(self.status, InstallStatus::Extracting | InstallStatus::Launching)
    }
}

/// Запись реестра установленных через App Hub программ.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledApp {
    pub id: String,
    pub app_id: String,
    pub package_id: String,
    pub install_id: String,
    pub title: String,
    pub version: String,
    pub kind: String,
    pub install_dir: Option<String>,
    pub executable_path: Option<String>,
    /// `portable_dir` — папка App Hub; `external` — запись реестра Windows.
    pub uninstall_kind: String,
    pub registry_key: Option<String>,
    pub uninstall_string: Option<String>,
    pub publisher: Option<String>,
    pub size_bytes: Option<u64>,
    pub installed_at: String,
    /// `installed` | `missing` (папка Portable не найдена на диске).
    pub status: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfirmOptions {
    pub accept_risks: bool,
    pub accept_special: bool,
    pub target_dir: Option<String>,
    /// Для обновления Portable: с явного согласия сохранить резервную копию
    /// путей конфигурации, перечисленных в `config_paths` пакета.
    pub backup_config: bool,
}

/// Получатель событий об установке (в приложении — Tauri-событие).
pub trait InstallNotifier: Send + Sync {
    fn notify(&self, task: &InstallTask);
}

pub struct TauriInstallNotifier {
    app: AppHandle,
}

impl TauriInstallNotifier {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl InstallNotifier for TauriInstallNotifier {
    fn notify(&self, task: &InstallTask) {
        let _ = self.app.emit(EVENT_NAME, task);
    }
}

/// Корневая папка Portable-приложений App Hub:
/// `APP_HUB_APPS_DIR` или `<локальные данные приложения>/apps`.
pub fn apps_root_for_app(app: &AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    if let Ok(custom) = std::env::var("APP_HUB_APPS_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }
    app.path()
        .app_local_data_dir()
        .map(|dir| dir.join(APPS_DIR_NAME))
        .map_err(|error| format!("Не удалось определить папку приложений App Hub: {error}"))
}

// ---------------------------------------------------------------------------
// Сервис установки
// ---------------------------------------------------------------------------

enum InstallError {
    Failed(String),
    Cancelled(String),
}

struct InstallSuccess {
    status: InstallStatus,
    result: String,
    executable_path: Option<String>,
    exit_code: Option<i64>,
    detected: Vec<SystemProgram>,
    installed: Vec<InstalledApp>,
    backup_dir: Option<String>,
}

pub struct InstallService {
    db: Arc<Mutex<Database>>,
    packages: Arc<RwLock<PackageIndex>>,
    apps_root: PathBuf,
    archive_limits: ExtractLimits,
    launcher: Arc<dyn ProcessLauncher>,
    inventory: Arc<dyn SystemInventory>,
    notifier: Arc<dyn InstallNotifier>,
    seq: AtomicU64,
    active: Mutex<HashSet<String>>,
}

impl InstallService {
    pub fn new(
        db: Arc<Mutex<Database>>,
        packages: Arc<RwLock<PackageIndex>>,
        apps_root: PathBuf,
        archive_limits: ExtractLimits,
        launcher: Arc<dyn ProcessLauncher>,
        inventory: Arc<dyn SystemInventory>,
        notifier: Arc<dyn InstallNotifier>,
    ) -> Self {
        Self {
            db,
            packages,
            apps_root,
            archive_limits,
            launcher,
            inventory,
            notifier,
            seq: AtomicU64::new(0),
            active: Mutex::new(HashSet::new()),
        }
    }

    pub fn apps_root(&self) -> &Path {
        &self.apps_root
    }

    pub fn list(&self) -> Result<Vec<InstallTask>, String> {
        let db = self.lock_db()?;
        list_installs(db.conn())
    }

    pub fn get(&self, install_id: &str) -> Result<Option<InstallTask>, String> {
        let db = self.lock_db()?;
        get_install(db.conn(), install_id)
    }

    pub fn list_installed(&self) -> Result<Vec<InstalledApp>, String> {
        let db = self.lock_db()?;
        let mut apps = list_installed_apps(db.conn())?;
        for app in &mut apps {
            if app.uninstall_kind == "portable_dir" {
                let present = app
                    .install_dir
                    .as_deref()
                    .map(|dir| Path::new(dir).is_dir())
                    .unwrap_or(false);
                if !present {
                    app.status = "missing".to_string();
                }
            }
        }
        Ok(apps)
    }

    pub fn scan_system_programs(&self) -> Result<Vec<SystemProgram>, String> {
        self.inventory.snapshot()
    }

    /// Шаг 1: план установки. Ничего не запускает и не изменяет на диске.
    pub fn prepare(
        &self,
        package_id: &str,
        download_task_id: Option<&str>,
    ) -> Result<InstallTask, String> {
        self.prepare_internal(package_id, download_task_id, None)
    }

    /// План обновления установленной через App Hub программы.
    pub(crate) fn prepare_update(
        &self,
        package_id: &str,
        download_task_id: Option<&str>,
        installed_id: &str,
    ) -> Result<InstallTask, String> {
        self.prepare_internal(package_id, download_task_id, Some(installed_id.trim()))
    }

    fn prepare_internal(
        &self,
        package_id: &str,
        download_task_id: Option<&str>,
        update_installed_id: Option<&str>,
    ) -> Result<InstallTask, String> {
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
                "Установка пакетов типа «{}» пока не поддерживается: поддерживаются Portable ZIP, Portable EXE, EXE и MSI.",
                package.kind.label_ru()
            ));
        }

        let download = {
            let db = self.lock_db()?;
            let conn = db.conn();
            match download_task_id.map(str::trim).filter(|value| !value.is_empty()) {
                Some(id) => get_task(conn, id)?,
                None => list_tasks(conn)?.into_iter().find(|task| {
                    task.package_id == package.id
                        && matches!(
                            task.status,
                            DownloadStatus::Verified | DownloadStatus::UnverifiedChecksum
                        )
                }),
            }
        }
        .ok_or_else(|| {
            "Сначала скачайте пакет: завершённой загрузки для него нет.".to_string()
        })?;

        if !matches!(
            download.status,
            DownloadStatus::Verified | DownloadStatus::UnverifiedChecksum
        ) {
            return Err(format!(
                "Загрузка пакета не завершена успешно (статус «{}») — установка невозможна. Скачайте пакет заново.",
                download.status.label_ru()
            ));
        }
        let source_path = download
            .file_path
            .clone()
            .map(PathBuf::from)
            .filter(|path| path.is_file())
            .ok_or_else(|| "Скачанный файл пакета не найден на диске — скачайте его заново.".to_string())?;
        let declared_hash = download
            .actual_sha256
            .clone()
            .filter(|value| integrity::is_sha256_hex(value));
        let actual_hash = integrity::sha256_file(&source_path)?;
        if let Some(declared) = &declared_hash {
            if !actual_hash.eq_ignore_ascii_case(declared) {
                return Err(
                    "Файл на диске изменился после загрузки (SHA-256 не совпадает) — установка невозможна. Скачайте пакет заново."
                        .to_string(),
                );
            }
        }
        if download.signature_status == SignatureStatus::Invalid {
            return Err(
                "Подпись Authenticode недействительна — установка заблокирована. Скачайте файл заново из официального источника."
                    .to_string(),
            );
        }

        // Обновление: сверяем установленную запись, тип пакета и версии.
        let installed_for_update: Option<InstalledApp> = match update_installed_id {
            None => None,
            Some(installed_id) => {
                let app = {
                    let db = self.lock_db()?;
                    get_installed_app(db.conn(), installed_id)?
                }
                .ok_or_else(|| {
                    format!("Установленная программа «{installed_id}» не найдена в реестре App Hub.")
                })?;
                if app.package_id != package.id
                    || app.app_id != package.app_id
                    || app.kind != package.kind.code()
                {
                    return Err(
                        "Установленная запись не соответствует пакету (другое приложение, тип или id пакета) — обновление невозможно."
                            .to_string(),
                    );
                }
                match crate::updates::compare_versions(&app.version, &package.version) {
                    None => {
                        return Err(format!(
                            "Не удалось надёжно сравнить установленную версию «{}» и версию пакета «{}» — обновление недоступно.",
                            app.version, package.version
                        ));
                    }
                    Some(std::cmp::Ordering::Less) => {}
                    Some(_) => {
                        return Err(format!(
                            "Установленная версия «{}» не старше версии пакета «{}» — обновление не требуется.",
                            app.version, package.version
                        ));
                    }
                }
                if package.kind.is_portable() {
                    let dir = app
                        .install_dir
                        .as_deref()
                        .map(PathBuf::from)
                        .filter(|path| path.is_dir())
                        .ok_or_else(|| {
                            "Папка установки Portable-приложения не найдена — удалите запись и установите приложение заново."
                                .to_string()
                        })?;
                    validate_existing_portable_dir(&self.apps_root, &dir)?;
                }
                Some(app)
            }
        };

        let checksum_verified = download.status == DownloadStatus::Verified && declared_hash.is_some();
        let special_flags: Vec<String> = {
            let db = self.lock_db()?;
            let conn = db.conn();
            let mut stmt = conn
                .prepare("SELECT flag FROM app_review_flags WHERE app_id = ?1 ORDER BY flag ASC")
                .map_err(db_err)?;
            let rows = stmt
                .query_map(params![package.app_id], |row| row.get::<_, String>(0))
                .map_err(db_err)?;
            let mut flags = Vec::new();
            for row in rows {
                let flag = row.map_err(db_err)?;
                if flag == FLAG_SHELL || flag == FLAG_ADMIN {
                    flags.push(flag);
                }
            }
            flags
        };
        let requires_special_confirmation = !special_flags.is_empty();
        let requires_risk_acceptance =
            !checksum_verified || download.signature_status != SignatureStatus::Trusted;

        let mut warnings: Vec<String> = Vec::new();
        if let Some(app) = &installed_for_update {
            warnings.push(format!(
                "Обновление установленной программы «{}»: версия {} → {}.",
                app.title, app.version, package.version
            ));
            if let Some(notes) = package
                .release_notes
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                warnings.push(format!("Заметки к версии: {notes}"));
            }
        }
        if !checksum_verified {
            warnings.push(
                "Контрольная сумма SHA-256 разработчиком не опубликована — целостность файла не подтверждена."
                    .to_string(),
            );
        }
        match download.signature_status {
            SignatureStatus::Unsigned => warnings.push(
                "Файл не подписан (Authenticode) — издатель не подтверждён.".to_string(),
            ),
            SignatureStatus::Unknown => {
                warnings.push("Подпись Authenticode не проверялась.".to_string())
            }
            _ => {}
        }
        for flag in &special_flags {
            warnings.push(match flag.as_str() {
                FLAG_SHELL => "Каталог отмечает: возможно изменение оболочки или рабочего стола (эвристика каталога, не оценка риска).".to_string(),
                FLAG_ADMIN => "Каталог отмечает: возможны права администратора или служба (эвристика каталога, не оценка риска).".to_string(),
                other => format!("Каталог отмечает флаг «{other}» (эвристика, требуется ручная проверка)."),
            });
        }
        match package.kind {
            PackageKind::PortableZip => warnings.push(
                "Архив будет распакован в папку установки; права администратора не требуются, установщик не запускается, приложение автоматически не стартует."
                    .to_string(),
            ),
            PackageKind::PortableExe => warnings.push(
                "Официальный .exe-файл будет скопирован в папку установки под своим исходным именем; права администратора не требуются, установщик не запускается, приложение автоматически не стартует."
                    .to_string(),
            ),
            PackageKind::Msi => warnings.push(
                "Откроется штатный установщик Windows (msiexec.exe /i) в обычном режиме: App Hub не подавляет окна и не вводит ответы. Установщик может запросить права администратора (UAC) и изменить систему."
                    .to_string(),
            ),
            PackageKind::Exe => warnings.push(
                "Файл будет запущен как обычная программа (без параметров). App Hub не подавляет окна установщика и не вводит ответы; установщик может запросить права администратора (UAC) и изменить систему."
                    .to_string(),
            ),
            _ => {}
        }
        if requires_special_confirmation {
            warnings.push(
                "Запись отмечена каталогом как потенциально влияющая на системное поведение: требуется отдельное подтверждение (п. 11 ТЗ)."
                    .to_string(),
            );
        }

        let now = clock::now_iso();
        let id = self.next_id("inst");
        let package_json = serde_json::to_string(&package)
            .map_err(|error| format!("Не удалось сохранить описание пакета: {error}"))?;
        let target_dir = if package.kind.is_portable() {
            match &installed_for_update {
                Some(app) => app.install_dir.clone(),
                None => Some(
                    default_target_dir(&self.apps_root, &package.app_id, &package.id)
                        .display()
                        .to_string(),
                ),
            }
        } else {
            None
        };
        let task = InstallTask {
            id: id.clone(),
            package_id: package.id.clone(),
            app_id: package.app_id.clone(),
            title: package.title.clone(),
            kind: package.kind.code().to_string(),
            version: package.version.clone(),
            download_task_id: Some(download.id.clone()),
            source_file: source_path.display().to_string(),
            file_sha256: Some(actual_hash),
            status: InstallStatus::Planned,
            target_dir,
            executable_path: None,
            installer_exit_code: None,
            result: None,
            detected: Vec::new(),
            error: None,
            signature_status: download.signature_status,
            checksum_verified,
            requires_risk_acceptance,
            requires_special_confirmation,
            warnings,
            created_at: now,
            started_at: None,
            finished_at: None,
            update_installed_id: update_installed_id.map(str::to_string),
            backup_dir: None,
        };
        {
            let db = self.lock_db()?;
            insert_install(db.conn(), &package_json, &task)?;
        }
        self.notifier.notify(&task);
        Ok(task)
    }

    /// Шаг 2: явное подтверждение и запуск операции установки.
    pub fn confirm(
        self: &Arc<Self>,
        install_id: &str,
        options: ConfirmOptions,
    ) -> Result<InstallTask, String> {
        let mut task = self
            .get(install_id)?
            .ok_or_else(|| format!("План установки «{install_id}» не найден."))?;
        match task.status {
            InstallStatus::Planned => {}
            InstallStatus::Extracting | InstallStatus::Launching => {
                return Err("Установка уже выполняется.".to_string())
            }
            _ => return Err("План установки уже завершён или отменён — создайте новый план.".to_string()),
        }
        if task.requires_risk_acceptance && !options.accept_risks {
            return Err(
                "Нужно подтвердить предупреждения о рисках: файл без подтверждённой контрольной суммы или подписи."
                    .to_string(),
            );
        }
        if task.requires_special_confirmation && !options.accept_special {
            return Err(
                "Нужно отдельно подтвердить возможное изменение системного поведения, отмеченное каталогом."
                    .to_string(),
            );
        }

        let package = {
            let packages = self
                .packages
                .read()
                .map_err(|_| "Индекс пакетов недоступен.".to_string())?;
            packages.find(&task.package_id).cloned().ok_or_else(|| {
                format!(
                    "Пакет «{}» больше не описан в индексе пакетов — установка невозможна.",
                    task.package_id
                )
            })?
        };

        // Файл перепроверяется прямо перед запуском: не изменился ли он после плана.
        let source = PathBuf::from(&task.source_file);
        if !source.is_file() {
            return Err("Скачанный файл пакета не найден на диске — скачайте его заново.".to_string());
        }
        let current_hash = integrity::sha256_file(&source)?;
        let expected_hash = task
            .file_sha256
            .clone()
            .ok_or_else(|| "В плане отсутствует SHA-256 файла — создайте план заново.".to_string())?;
        if !current_hash.eq_ignore_ascii_case(&expected_hash) {
            return Err(
                "Файл на диске изменился после подготовки плана (SHA-256 не совпадает) — установка отменена."
                    .to_string(),
            );
        }

        let custom_target = options
            .target_dir
            .as_deref()
            .map(str::trim)
            .map(|value| !value.is_empty())
            .unwrap_or(false);
        let target_dir = if let Some(update_id) = task.update_installed_id.as_deref() {
            if custom_target {
                return Err("При обновлении папка установки не меняется.".to_string());
            }
            if package.kind.is_portable() {
                let app = {
                    let db = self.lock_db()?;
                    get_installed_app(db.conn(), update_id)?
                }
                .ok_or_else(|| "Запись обновляемой программы не найдена в реестре App Hub.".to_string())?;
                let dir = app
                    .install_dir
                    .map(PathBuf::from)
                    .ok_or_else(|| "У записи обновляемой программы не указана папка установки.".to_string())?;
                if !dir.is_dir() {
                    return Err(
                        "Папка установки обновляемой программы не найдена — обновление невозможно; удалите запись и установите заново."
                            .to_string(),
                    );
                }
                validate_existing_portable_dir(&self.apps_root, &dir)?;
                Some(dir.display().to_string())
            } else {
                None
            }
        } else if package.kind.is_portable() {
            let default = default_target_dir(&self.apps_root, &package.app_id, &package.id);
            let target = validate_portable_target(&self.apps_root, options.target_dir.as_deref(), &default)?;
            Some(target.display().to_string())
        } else {
            if custom_target {
                return Err("Папка установки указывается только для Portable-пакетов.".to_string());
            }
            None
        };

        let now = clock::now_iso();
        let status = if package.kind.is_portable() {
            InstallStatus::Extracting
        } else {
            InstallStatus::Launching
        };
        let backup_config = options.backup_config;
        task = self.mutate(install_id, |current| {
            current.status = status;
            current.target_dir = target_dir.clone();
            current.started_at = Some(now.clone());
            current.error = None;
            current.result = None;
            current.backup_dir = None;
        })?;
        if let Ok(mut active) = self.active.lock() {
            active.insert(install_id.to_string());
        }
        let service = Arc::clone(self);
        let id = install_id.to_string();
        tauri::async_runtime::spawn(async move {
            let outcome = run_install(service.clone(), id.clone(), package, backup_config).await;
            if let Ok(mut active) = service.active.lock() {
                active.remove(&id);
            }
            finalize(&service, &id, &outcome);
        });
        Ok(task)
    }

    /// Отменяет ещё не подтверждённый план. Запущенный установщик отменить
    /// безопасно нельзя — его нужно завершить в его собственном окне.
    pub fn cancel(&self, install_id: &str) -> Result<InstallTask, String> {
        let task = self
            .get(install_id)?
            .ok_or_else(|| format!("План установки «{install_id}» не найден."))?;
        match task.status {
            InstallStatus::Planned => {}
            InstallStatus::Extracting | InstallStatus::Launching => {
                return Err(
                    "Установка уже выполняется — завершите установщик в его окне.".to_string()
                )
            }
            _ => return Err("Операция уже завершена.".to_string()),
        }
        let now = clock::now_iso();
        let updated = self.mutate(install_id, |current| {
            current.status = InstallStatus::Cancelled;
            current.result = Some("План установки отменён до запуска.".to_string());
            current.finished_at = Some(now.clone());
        })?;
        self.journal(
            &format!("План установки отменён: {}", updated.title),
            "Установщик не запускался, файлы не изменялись.",
        );
        Ok(updated)
    }

    /// Удаление установленной через App Hub программы.
    ///
    /// Portable: удаляется только записанная папка установки (с повторной
    /// проверкой, что путь безопасен). EXE/MSI: запускается штатный
    /// деинсталлятор из записи реестра (обычный режим, с окнами).
    pub fn uninstall_app(&self, installed_id: &str, confirmed: bool) -> Result<String, String> {
        if !confirmed {
            return Err("Требуется явное подтверждение удаления.".to_string());
        }
        let app = {
            let db = self.lock_db()?;
            get_installed_app(db.conn(), installed_id)?
                .ok_or_else(|| format!("Запись «{installed_id}» не найдена в списке установленных."))?
        };

        if app.uninstall_kind == "portable_dir" {
            let dir_text = app
                .install_dir
                .clone()
                .ok_or_else(|| "У записи не указана папка установки.".to_string())?;
            let dir = PathBuf::from(&dir_text);
            let message = if dir.exists() {
                validate_existing_portable_dir(&self.apps_root, &dir)?;
                std::fs::remove_dir_all(&dir).map_err(|error| {
                    format!(
                        "Не удалось удалить папку {}: {error}. Возможно, файлы используются — закройте программу и повторите.",
                        dir.display()
                    )
                })?;
                format!("Папка {} удалена.", dir.display())
            } else {
                format!("Папка {} уже отсутствовала — удалена только запись.", dir.display())
            };
            {
                let db = self.lock_db()?;
                db.conn()
                    .execute("DELETE FROM installed_apps WHERE id = ?1", params![installed_id])
                    .map_err(db_err)?;
            }
            self.journal(
                &format!("Удалено: {}", app.title),
                &format!("{message} Тип: Portable ZIP (папка App Hub)."),
            );
            return Ok(message);
        }

        // Внешняя программа (EXE/MSI): штатный деинсталлятор из реестра Windows.
        let uninstall_string = app.uninstall_string.clone().ok_or_else(|| {
            "Штатный деинсталлятор не обнаружен. Удалите программу через «Параметры Windows → Приложения».".to_string()
        })?;
        let (program, args) = launcher::split_command_line(&uninstall_string)?;
        let spec = LaunchSpec {
            program,
            args,
            working_dir: None,
        };
        let outcome = self.launch_and_wait(&spec)?;
        let code = outcome.exit_code.unwrap_or(-1);
        if code == 0 || code == 3010 || code == 1641 {
            {
                let db = self.lock_db()?;
                db.conn()
                    .execute("DELETE FROM installed_apps WHERE id = ?1", params![installed_id])
                    .map_err(db_err)?;
            }
            let message = format!("Штатный деинсталлятор завершился с кодом {code}.");
            self.journal(
                &format!("Удалено: {}", app.title),
                &format!("{message} Команда: {uninstall_string}"),
            );
            Ok(message)
        } else {
            Err(format!(
                "Деинсталлятор завершился с кодом {code} — запись сохранена. Удалите программу через «Параметры Windows → Приложения»."
            ))
        }
    }

    /// Запуск установленного Portable-приложения.
    pub fn launch_installed(&self, installed_id: &str) -> Result<(), String> {
        let app = {
            let db = self.lock_db()?;
            get_installed_app(db.conn(), installed_id)?
                .ok_or_else(|| format!("Запись «{installed_id}» не найдена в списке установленных."))?
        };
        let exe = app
            .executable_path
            .clone()
            .map(PathBuf::from)
            .filter(|path| path.is_file())
            .ok_or_else(|| {
                "Исполняемый файл не указан или не найден — запуск из App Hub недоступен. Откройте программу вручную.".to_string()
            })?;
        if let Some(dir) = &app.install_dir {
            let exe_key = path_key(&exe);
            let dir_key = path_key(Path::new(dir));
            if !exe_key.starts_with(&format!("{dir_key}\\")) {
                return Err("Исполняемый файл находится вне папки установки — запуск отклонён.".to_string());
            }
        }
        self.launcher
            .launch(&LaunchSpec::new(&exe), false)
            .map_err(|message| format!("Не удалось запустить «{}»: {message}", exe.display()))?;
        self.journal(
            &format!("Запущено: {}", app.title),
            &format!("Файл: {}", exe.display()),
        );
        Ok(())
    }

    // --- внутреннее -------------------------------------------------------

    fn lock_db(&self) -> Result<std::sync::MutexGuard<'_, Database>, String> {
        self.db
            .lock()
            .map_err(|_| "База данных занята (блокировка повреждена).".to_string())
    }

    fn next_id(&self, prefix: &str) -> String {
        let seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        format!("{prefix}-{}-{seq}", clock::now_unix_millis())
    }

    fn mutate<F: FnOnce(&mut InstallTask)>(&self, install_id: &str, change: F) -> Result<InstallTask, String> {
        let task = {
            let db = self.lock_db()?;
            let conn = db.conn();
            let mut task = get_install(conn, install_id)?
                .ok_or_else(|| format!("Операция установки «{install_id}» не найдена."))?;
            change(&mut task);
            update_install(conn, &task)?;
            task
        };
        self.notifier.notify(&task);
        Ok(task)
    }

    fn journal(&self, title: &str, detail: &str) {
        if let Ok(db) = self.lock_db() {
            let _ = journal::add(db.conn(), "install", title, detail);
        }
    }

    fn app_name(&self, app_id: &str, fallback: &str) -> String {
        let Ok(db) = self.lock_db() else {
            return fallback.to_string();
        };
        db.conn()
            .query_row(
                "SELECT name FROM apps WHERE id = ?1",
                params![app_id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
            .unwrap_or_else(|| fallback.to_string())
    }

    /// Запускает деинсталлятор и ждёт завершения (ошибки с кодом 1223/1602
    /// считаются отменой пользователем).
    fn launch_and_wait(&self, spec: &LaunchSpec) -> Result<LaunchOutcome, String> {
        let outcome = self.launcher.launch(spec, true)?;
        Ok(outcome)
    }
}

// ---------------------------------------------------------------------------
// Фоновая операция установки
// ---------------------------------------------------------------------------

async fn run_install(
    service: Arc<InstallService>,
    install_id: String,
    package: PackageSpec,
    backup_config: bool,
) -> Result<InstallSuccess, InstallError> {
    let result = match package.kind {
        PackageKind::PortableZip | PackageKind::PortableExe => {
            install_portable(&service, &install_id, &package, backup_config).await
        }
        PackageKind::Exe | PackageKind::Msi => {
            install_external(&service, &install_id, &package).await
        }
        _ => Err(InstallError::Failed(
            "Тип пакета не поддерживается для установки.".to_string(),
        )),
    };
    let _ = install_id;
    result
}

async fn install_portable(
    service: &Arc<InstallService>,
    install_id: &str,
    package: &PackageSpec,
    backup_config: bool,
) -> Result<InstallSuccess, InstallError> {
    let task = service
        .get(install_id)
        .map_err(InstallError::Failed)?
        .ok_or_else(|| InstallError::Failed("Операция установки не найдена.".to_string()))?;
    let target = PathBuf::from(
        task.target_dir
            .clone()
            .ok_or_else(|| InstallError::Failed("Не указана папка установки Portable ZIP.".to_string()))?,
    );
    let source = PathBuf::from(&task.source_file);
    if let Some(update_id) = task.update_installed_id.clone() {
        return install_portable_update(
            service,
            install_id,
            package,
            &task,
            update_id,
            backup_config,
        )
        .await;
    }
    if package.kind == PackageKind::PortableExe {
        return install_portable_exe_new(service, install_id, package, &task, &target, &source).await;
    }
    service.journal(
        &format!("Установка начата: {}", package.title),
        &format!(
            "Portable ZIP распаковывается в {} · файл {} · SHA-256 {}",
            target.display(),
            source.display(),
            task.file_sha256.clone().unwrap_or_default()
        ),
    );

    let limits = service.archive_limits.clone();
    let source_for_task = source.clone();
    let target_for_task = target.clone();
    let extraction = tokio::task::spawn_blocking(move || {
        archive::extract_zip_safely(&source_for_task, &target_for_task, &limits)
    })
    .await
    .map_err(|error| InstallError::Failed(format!("Задача распаковки завершилась ошибкой: {error}")))?;

    let summary = match extraction {
        Ok(summary) => summary,
        Err(message) => {
            // Частично распакованная папка удаляется; до подтверждения она была пустой или отсутствовала.
            let _ = tokio::fs::remove_dir_all(&target).await;
            return Err(InstallError::Failed(message));
        }
    };

    let mut executable_path: Option<String> = None;
    let mut launch_available = false;
    let mut warning: Option<String> = None;
    let mut note = String::new();
    if let Some(relative) = package
        .executable
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let candidate = target.join(relative);
        let inside = path_key(&candidate).starts_with(&format!("{}\\", path_key(&target)));
        if inside && candidate.is_file() {
            executable_path = Some(candidate.display().to_string());
            launch_available = true;
        } else {
            warning = Some(format!(
                "Указанный в описании пакета файл запуска «{relative}» не найден в архиве — запуск из App Hub будет недоступен."
            ));
        }
    } else {
        note = " Запуск из App Hub недоступен: в описании пакета не указан файл запуска (executable).".to_string();
    }

    // Успех подтверждается распакованными файлами и найденным файлом запуска.
    // Если файл запуска не указан или не найден, честно помечаем операцию как
    // завершённую, но не подтверждённую.
    let status = if launch_available {
        InstallStatus::Completed
    } else {
        InstallStatus::CompletedUnverified
    };
    let mut result = format!(
        "Portable ZIP распакован в {}: файлов {}, каталогов {}, распаковано {} байт.",
        target.display(),
        summary.files,
        summary.dirs,
        summary.bytes
    );
    if let Some(warning) = &warning {
        result.push(' ');
        result.push_str(warning);
    }
    result.push_str(&note);

    let app_title = service.app_name(&package.app_id, &package.title);
    let installed = InstalledApp {
        id: format!("{install_id}:portable"),
        app_id: package.app_id.clone(),
        package_id: package.id.clone(),
        install_id: install_id.to_string(),
        title: app_title,
        version: package.version.clone(),
        kind: package.kind.code().to_string(),
        install_dir: Some(target.display().to_string()),
        executable_path: executable_path.clone(),
        uninstall_kind: "portable_dir".to_string(),
        registry_key: None,
        uninstall_string: None,
        publisher: None,
        size_bytes: Some(summary.bytes),
        installed_at: clock::now_iso(),
        status: "installed".to_string(),
    };
    let detected = Vec::new();
    Ok(InstallSuccess {
        status,
        result,
        executable_path,
        exit_code: None,
        detected,
        installed: vec![installed],
        backup_dir: None,
    })
}

/// Имя исполняемого файла Portable EXE: берётся из официального имени
/// ассета/ссылки и проверяется как один `.exe`-файл без каталогов.
fn portable_exe_file_name(package: &PackageSpec) -> Result<String, InstallError> {
    let name = package.source.file_name_hint().ok_or_else(|| {
        InstallError::Failed(
            "Не удалось определить имя .exe-файла из официального источника.".to_string(),
        )
    })?;
    let valid = name.chars().count() <= 200
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
        && name.to_ascii_lowercase().ends_with(".exe");
    if !valid {
        return Err(InstallError::Failed(
            "Официальный файл Portable EXE должен быть одним .exe-файлом без каталогов."
                .to_string(),
        ));
    }
    Ok(name)
}

async fn install_portable_exe_new(
    service: &Arc<InstallService>,
    install_id: &str,
    package: &PackageSpec,
    task: &InstallTask,
    target: &Path,
    source: &Path,
) -> Result<InstallSuccess, InstallError> {
    let file_name = portable_exe_file_name(package)?;
    service.journal(
        &format!("Установка начата: {}", package.title),
        &format!(
            "Portable EXE копируется в {} · файл {} · SHA-256 {}",
            target.display(),
            source.display(),
            task.file_sha256.clone().unwrap_or_default()
        ),
    );
    let dest = target.join(&file_name);
    tokio::fs::create_dir_all(target).await.map_err(|error| {
        InstallError::Failed(format!(
            "Не удалось создать папку установки {}: {error}",
            target.display()
        ))
    })?;
    if let Err(error) = tokio::fs::copy(source, &dest).await {
        let _ = tokio::fs::remove_dir_all(target).await;
        return Err(InstallError::Failed(format!(
            "Не удалось скопировать файл {} в папку установки: {error}",
            source.display()
        )));
    }
    if !dest.is_file() {
        let _ = tokio::fs::remove_dir_all(target).await;
        return Err(InstallError::Failed(
            "Скопированный .exe-файл не найден в папке установки — установка отменена."
                .to_string(),
        ));
    }
    let size = tokio::fs::metadata(&dest)
        .await
        .map(|meta| meta.len())
        .unwrap_or(0);
    let app_title = service.app_name(&package.app_id, &package.title);
    let installed = InstalledApp {
        id: format!("{install_id}:portable"),
        app_id: package.app_id.clone(),
        package_id: package.id.clone(),
        install_id: install_id.to_string(),
        title: app_title,
        version: package.version.clone(),
        kind: package.kind.code().to_string(),
        install_dir: Some(target.display().to_string()),
        executable_path: Some(dest.display().to_string()),
        uninstall_kind: "portable_dir".to_string(),
        registry_key: None,
        uninstall_string: None,
        publisher: None,
        size_bytes: Some(size),
        installed_at: clock::now_iso(),
        status: "installed".to_string(),
    };
    let result = format!(
        "Portable EXE скопирован в {}: файл {file_name}, размер {size} байт.",
        target.display(),
    );
    Ok(InstallSuccess {
        status: InstallStatus::Completed,
        result,
        executable_path: Some(dest.display().to_string()),
        exit_code: None,
        detected: Vec::new(),
        installed: vec![installed],
        backup_dir: None,
    })
}

async fn install_portable_exe_update(
    service: &Arc<InstallService>,
    install_id: &str,
    package: &PackageSpec,
    task: &InstallTask,
    update_installed_id: String,
) -> Result<InstallSuccess, InstallError> {
    let target = PathBuf::from(
        task.target_dir
            .clone()
            .ok_or_else(|| InstallError::Failed("Не указана папка установки Portable EXE.".to_string()))?,
    );
    let update_app = {
        let db = service.lock_db().map_err(InstallError::Failed)?;
        get_installed_app(db.conn(), &update_installed_id).map_err(InstallError::Failed)?
    }
    .ok_or_else(|| {
        InstallError::Failed("Запись обновляемой программы не найдена в реестре App Hub.".to_string())
    })?;
    let source = PathBuf::from(&task.source_file);
    let file_name = portable_exe_file_name(package)?;
    service.journal(
        &format!("Обновление начато: {}", package.title),
        &format!(
            "Portable EXE {} → {} · копирование рядом с {} · файл {} · SHA-256 {}",
            update_app.version,
            package.version,
            target.display(),
            source.display(),
            task.file_sha256.clone().unwrap_or_default()
        ),
    );
    if !target.is_dir() {
        return Err(InstallError::Failed(
            "Папка установки обновляемой программы не найдена — обновление отменено, старая версия не изменялась."
                .to_string(),
        ));
    }
    let target_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| InstallError::Failed("Некорректное имя папки установки.".to_string()))?
        .to_string();
    let parent = target
        .parent()
        .ok_or_else(|| InstallError::Failed("У папки установки нет родительского каталога.".to_string()))?
        .to_path_buf();
    let stage = parent.join(format!("{target_name}.update-{install_id}"));
    let old = parent.join(format!("{target_name}.old-{install_id}"));
    if stage.exists() || old.exists() {
        return Err(InstallError::Failed(
            "Временная папка обновления уже существует — обновление отменено.".to_string(),
        ));
    }
    if let Err(error) = std::fs::create_dir_all(&stage) {
        return Err(InstallError::Failed(format!(
            "Не удалось создать временную папку обновления: {error}. Обновление отменено, установленная версия сохранена."
        )));
    }
    let staged_exe = stage.join(&file_name);
    if let Err(error) = std::fs::copy(&source, &staged_exe) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(InstallError::Failed(format!(
            "Не удалось подготовить новый .exe-файл: {error}. Обновление отменено, установленная версия сохранена."
        )));
    }
    if !staged_exe.is_file() {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(InstallError::Failed(
            "Новый .exe-файл не найден в staging-папке — обновление отменено, установленная версия сохранена."
                .to_string(),
        ));
    }
    let size = std::fs::metadata(&staged_exe).map(|meta| meta.len()).unwrap_or(0);

    if let Err(error) = std::fs::rename(&target, &old) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(InstallError::Failed(format!(
            "Не удалось подготовить замену папки установки (возможно, файлы используются запущенной программой): {error}. Обновление отменено."
        )));
    }
    if let Err(error) = std::fs::rename(&stage, &target) {
        let rollback = std::fs::rename(&old, &target);
        let _ = std::fs::remove_dir_all(&stage);
        return Err(InstallError::Failed(format!(
            "Не удалось заменить папку установки: {error}. {}",
            if rollback.is_ok() {
                "Старая версия восстановлена."
            } else {
                "Не удалось автоматически вернуть старую папку — проверьте папку установки вручную."
            }
        )));
    }
    let old_note = match std::fs::remove_dir_all(&old) {
        Ok(()) => String::new(),
        Err(error) => format!(
            " Старую версию не удалось удалить автоматически ({}): {error}; удалите её вручную.",
            old.display()
        ),
    };

    let executable_path = target.join(&file_name).display().to_string();
    let app_title = service.app_name(&package.app_id, &package.title);
    let installed = InstalledApp {
        id: update_installed_id,
        app_id: package.app_id.clone(),
        package_id: package.id.clone(),
        install_id: install_id.to_string(),
        title: app_title,
        version: package.version.clone(),
        kind: package.kind.code().to_string(),
        install_dir: Some(target.display().to_string()),
        executable_path: Some(executable_path.clone()),
        uninstall_kind: "portable_dir".to_string(),
        registry_key: None,
        uninstall_string: None,
        publisher: None,
        size_bytes: Some(size),
        installed_at: clock::now_iso(),
        status: "installed".to_string(),
    };
    let result = format!(
        "Portable EXE обновлён до версии {} в {}: файл {file_name}, размер {size} байт.{old_note}",
        package.version,
        target.display(),
    );
    Ok(InstallSuccess {
        status: InstallStatus::Completed,
        result,
        executable_path: Some(executable_path),
        exit_code: None,
        detected: Vec::new(),
        installed: vec![installed],
        backup_dir: None,
    })
}

/// Обновление Portable-приложения: распаковка в staging-папку рядом со старой,
/// необязательная резервная копия объявленных путей конфигурации (только с
/// согласия пользователя), замена папки с откатом при ошибке переименования.
async fn install_portable_update(
    service: &Arc<InstallService>,
    install_id: &str,
    package: &PackageSpec,
    task: &InstallTask,
    update_installed_id: String,
    backup_config: bool,
) -> Result<InstallSuccess, InstallError> {
    if package.kind == PackageKind::PortableExe {
        return install_portable_exe_update(service, install_id, package, task, update_installed_id)
            .await;
    }
    let target = PathBuf::from(
        task.target_dir
            .clone()
            .ok_or_else(|| InstallError::Failed("Не указана папка установки Portable ZIP.".to_string()))?,
    );
    let update_app = {
        let db = service.lock_db().map_err(InstallError::Failed)?;
        get_installed_app(db.conn(), &update_installed_id).map_err(InstallError::Failed)?
    }
    .ok_or_else(|| {
        InstallError::Failed("Запись обновляемой программы не найдена в реестре App Hub.".to_string())
    })?;
    let source = PathBuf::from(&task.source_file);
    service.journal(
        &format!("Обновление начато: {}", package.title),
        &format!(
            "Portable ZIP {} → {} · распаковка в staging рядом с {} · файл {} · SHA-256 {}",
            update_app.version,
            package.version,
            target.display(),
            source.display(),
            task.file_sha256.clone().unwrap_or_default()
        ),
    );
    if !target.is_dir() {
        return Err(InstallError::Failed(
            "Папка установки обновляемой программы не найдена — обновление отменено, старая версия не изменялась."
                .to_string(),
        ));
    }
    let target_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| InstallError::Failed("Некорректное имя папки установки.".to_string()))?
        .to_string();
    let parent = target
        .parent()
        .ok_or_else(|| InstallError::Failed("У папки установки нет родительского каталога.".to_string()))?
        .to_path_buf();
    let stage = parent.join(format!("{target_name}.update-{install_id}"));
    let old = parent.join(format!("{target_name}.old-{install_id}"));
    if stage.exists() || old.exists() {
        return Err(InstallError::Failed(
            "Временная папка обновления уже существует — обновление отменено.".to_string(),
        ));
    }

    let limits = service.archive_limits.clone();
    let source_for_task = source.clone();
    let stage_for_task = stage.clone();
    let extraction = tokio::task::spawn_blocking(move || {
        archive::extract_zip_safely(&source_for_task, &stage_for_task, &limits)
    })
    .await
    .map_err(|error| InstallError::Failed(format!("Задача распаковки завершилась ошибкой: {error}")))?;
    let summary = match extraction {
        Ok(summary) => summary,
        Err(message) => {
            let _ = tokio::fs::remove_dir_all(&stage).await;
            return Err(InstallError::Failed(format!(
                "{message} Обновление отменено, установленная версия сохранена."
            )));
        }
    };

    // Для обновления файл запуска обязателен: без него нельзя подтвердить
    // работоспособность новой версии, и старую версию не заменяем.
    let Some(relative) = package
        .executable
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        let _ = tokio::fs::remove_dir_all(&stage).await;
        return Err(InstallError::Failed(
            "В описании пакета не указан файл запуска (executable) — обновление отменено, установленная версия сохранена."
                .to_string(),
        ));
    };
    let candidate = stage.join(relative);
    let inside = path_key(&candidate).starts_with(&format!("{}\\", path_key(&stage)));
    if !inside || !candidate.is_file() {
        let _ = tokio::fs::remove_dir_all(&stage).await;
        return Err(InstallError::Failed(format!(
            "В новом архиве не найден файл запуска «{relative}» — обновление отменено, установленная версия сохранена."
        )));
    }
    let executable_path = target.join(relative).display().to_string();

    // Резервная копия конфигурации — только если пользователь явно отметил её
    // в плане очереди и пакет объявляет пути config_paths.
    let mut backup_dir: Option<String> = None;
    let mut backup_note = String::new();
    if backup_config && !package.config_paths.is_empty() {
        let backup_root = service
            .apps_root
            .join(&package.app_id)
            .join("backups")
            .join(&package.id)
            .join(install_id);
        let old_target = target.clone();
        let paths = package.config_paths.clone();
        let backup_root_for_task = backup_root.clone();
        let backup = tokio::task::spawn_blocking(move || {
            backup_config_paths(&old_target, &backup_root_for_task, &paths)
        })
        .await
        .map_err(|error| InstallError::Failed(format!("Задача резервного копирования завершилась ошибкой: {error}")))?;
        match backup {
            Ok(Some(info)) => {
                backup_dir = Some(backup_root.display().to_string());
                backup_note = format!(
                    " Резервная копия конфигурации: {} (файлов: {}, байт: {}).",
                    backup_root.display(),
                    info.files,
                    info.bytes
                );
            }
            Ok(None) => {
                backup_note = " Указанные в описании пакета пути конфигурации не найдены — резервная копия не создавалась.".to_string();
            }
            Err(message) => {
                let _ = tokio::fs::remove_dir_all(&stage).await;
                return Err(InstallError::Failed(format!(
                    "Не удалось сохранить резервную копию конфигурации: {message}. Обновление отменено, установленная версия сохранена."
                )));
            }
        }
    }

    // Замена папки: target → old, stage → target; при сбое второго шага откат.
    if let Err(error) = std::fs::rename(&target, &old) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(InstallError::Failed(format!(
            "Не удалось подготовить замену папки установки (возможно, файлы используются запущенной программой): {error}. Обновление отменено."
        )));
    }
    if let Err(error) = std::fs::rename(&stage, &target) {
        let rollback = std::fs::rename(&old, &target);
        let _ = std::fs::remove_dir_all(&stage);
        return Err(InstallError::Failed(format!(
            "Не удалось заменить папку установки: {error}. {}",
            if rollback.is_ok() {
                "Старая версия восстановлена."
            } else {
                "Не удалось автоматически вернуть старую папку — проверьте папку установки вручную."
            }
        )));
    }
    let old_note = match std::fs::remove_dir_all(&old) {
        Ok(()) => String::new(),
        Err(error) => format!(
            " Старую версию не удалось удалить автоматически ({}): {error}; удалите её вручную.",
            old.display()
        ),
    };

    let app_title = service.app_name(&package.app_id, &package.title);
    let installed = InstalledApp {
        id: update_installed_id,
        app_id: package.app_id.clone(),
        package_id: package.id.clone(),
        install_id: install_id.to_string(),
        title: app_title,
        version: package.version.clone(),
        kind: package.kind.code().to_string(),
        install_dir: Some(target.display().to_string()),
        executable_path: Some(executable_path.clone()),
        uninstall_kind: "portable_dir".to_string(),
        registry_key: None,
        uninstall_string: None,
        publisher: None,
        size_bytes: Some(summary.bytes),
        installed_at: clock::now_iso(),
        status: "installed".to_string(),
    };
    let result = format!(
        "Portable ZIP обновлён до версии {} в {}: файлов {}, каталогов {}, распаковано {} байт.{backup_note}{old_note}",
        package.version,
        target.display(),
        summary.files,
        summary.dirs,
        summary.bytes
    );
    Ok(InstallSuccess {
        status: InstallStatus::Completed,
        result,
        executable_path: Some(executable_path),
        exit_code: None,
        detected: Vec::new(),
        installed: vec![installed],
        backup_dir,
    })
}

async fn install_external(
    service: &Arc<InstallService>,
    install_id: &str,
    package: &PackageSpec,
) -> Result<InstallSuccess, InstallError> {
    let task = service
        .get(install_id)
        .map_err(InstallError::Failed)?
        .ok_or_else(|| InstallError::Failed("Операция установки не найдена.".to_string()))?;
    let source = PathBuf::from(&task.source_file);
    let update_existing: Option<InstalledApp> = match task.update_installed_id.as_deref() {
        None => None,
        Some(id) => {
            let app = {
                let db = service.lock_db().map_err(InstallError::Failed)?;
                get_installed_app(db.conn(), id).map_err(InstallError::Failed)?
            };
            Some(app.ok_or_else(|| {
                InstallError::Failed(
                    "Запись обновляемой программы не найдена в реестре App Hub.".to_string(),
                )
            })?)
        }
    };

    let journal_title = if update_existing.is_some() {
        format!("Обновление начато: {}", package.title)
    } else {
        format!("Установка начата: {}", package.title)
    };
    service.journal(
        &journal_title,
        &format!(
            "Запуск установщика {} · файл {} · SHA-256 {}",
            package.kind.label_ru(),
            source.display(),
            task.file_sha256.clone().unwrap_or_default()
        ),
    );

    let inventory = Arc::clone(&service.inventory);
    let before = tokio::task::spawn_blocking(move || inventory.snapshot())
        .await
        .map_err(|error| InstallError::Failed(format!("Снимок реестра завершился ошибкой: {error}")))?
        .map_err(|message| {
            InstallError::Failed(format!(
                "Не удалось прочитать список установленных программ перед установкой: {message}"
            ))
        })?;

    let spec = build_installer_launch(&source, package)?;
    let launcher = Arc::clone(&service.launcher);
    let launched = tokio::task::spawn_blocking(move || launcher.launch(&spec, true))
        .await
        .map_err(|error| InstallError::Failed(format!("Процесс установщика завершился ошибкой: {error}")))?;
    let outcome = match launched {
        Ok(outcome) => outcome,
        Err(message) => {
            if launcher::is_user_cancelled(&message) {
                return Err(InstallError::Cancelled(message));
            }
            return Err(InstallError::Failed(message));
        }
    };
    let exit_code = outcome
        .exit_code
        .ok_or_else(|| InstallError::Failed("Установщик не вернул код завершения.".to_string()))?;
    if exit_code == 1602 || exit_code == 1223 {
        return Err(InstallError::Cancelled(format!(
            "Установка отменена пользователем (код {exit_code})."
        )));
    }
    if !matches!(exit_code, 0 | 3010 | 1641) {
        return Err(InstallError::Failed(format!(
            "Установщик завершился с кодом {exit_code}{}.",
            describe_exit_code(package.kind, exit_code)
        )));
    }
    let reboot_note = if exit_code == 3010 || exit_code == 1641 {
        " Требуется перезагрузка Windows."
    } else {
        ""
    };

    let inventory = Arc::clone(&service.inventory);
    let after = tokio::task::spawn_blocking(move || inventory.snapshot())
        .await
        .map_err(|error| InstallError::Failed(format!("Снимок реестра завершился ошибкой: {error}")))?;
    let after = match after {
        Ok(list) => list,
        Err(message) => {
            return Ok(InstallSuccess {
                status: InstallStatus::CompletedUnverified,
                result: format!(
                    "Установщик завершился с кодом {exit_code}{reboot_note}, но не удалось сверить список программ в реестре: {message}. Проверьте результат вручную."
                ),
                executable_path: None,
                exit_code: Some(exit_code),
                detected: Vec::new(),
                installed: Vec::new(),
                backup_dir: None,
            });
        }
    };
    let before_keys: HashSet<&str> = before.iter().map(|program| program.key.as_str()).collect();
    let detected: Vec<SystemProgram> = after
        .iter()
        .filter(|program| !before_keys.contains(program.key.as_str()))
        .cloned()
        .collect();

    // Обновление EXE/MSI: подтверждаем по записи обновляемой программы в
    // реестре (по тому же ключу или по тому же отображаемому имени).
    if let Some(existing) = &update_existing {
        let matched = after
            .iter()
            .find(|program| Some(program.key.as_str()) == existing.registry_key.as_deref())
            .or_else(|| {
                detected.iter().find(|program| {
                    program.name.trim().eq_ignore_ascii_case(existing.title.trim())
                })
            });
        let Some(program) = matched else {
            return Ok(InstallSuccess {
                status: InstallStatus::CompletedUnverified,
                result: format!(
                    "Установщик завершился с кодом {exit_code}{reboot_note}, но запись обновляемой программы «{}» в реестре Windows не найдена и новых записей нет. Обновление не подтверждено — проверьте версию вручную.",
                    existing.title
                ),
                executable_path: None,
                exit_code: Some(exit_code),
                detected,
                installed: Vec::new(),
                backup_dir: None,
            });
        };
        let registry_version = program.version.trim();
        let version_unchanged = !registry_version.is_empty()
            && !existing.version.trim().is_empty()
            && registry_version.eq_ignore_ascii_case(existing.version.trim())
            && !package.version.trim().eq_ignore_ascii_case(existing.version.trim());
        if version_unchanged {
            return Ok(InstallSuccess {
                status: InstallStatus::CompletedUnverified,
                result: format!(
                    "Установщик завершился с кодом {exit_code}{reboot_note}, запись «{}» в реестре найдена, но версия в реестре не изменилась (осталась {}). Обновление не подтверждено — проверьте версию вручную.",
                    program.name, program.version
                ),
                executable_path: None,
                exit_code: Some(exit_code),
                detected,
                installed: Vec::new(),
                backup_dir: None,
            });
        }
        let version = if registry_version.is_empty() {
            package.version.clone()
        } else {
            program.version.clone()
        };
        let installed = InstalledApp {
            id: update_existing_id(&task),
            app_id: package.app_id.clone(),
            package_id: package.id.clone(),
            install_id: install_id.to_string(),
            title: program.name.clone(),
            version: version.clone(),
            kind: package.kind.code().to_string(),
            install_dir: program.install_location.clone(),
            executable_path: None,
            uninstall_kind: "external".to_string(),
            registry_key: Some(program.key.clone()),
            uninstall_string: program.uninstall_string.clone(),
            publisher: if program.publisher.trim().is_empty() {
                None
            } else {
                Some(program.publisher.clone())
            },
            size_bytes: program.size_kb.map(|kb| kb.saturating_mul(1024)),
            installed_at: clock::now_iso(),
            status: "installed".to_string(),
        };
        let result = format!(
            "Установщик завершился с кодом {exit_code}{reboot_note}. Запись «{}» в реестре Windows обновлена, версия {} → {}.",
            program.name, existing.version, version
        );
        return Ok(InstallSuccess {
            status: InstallStatus::Completed,
            result,
            executable_path: None,
            exit_code: Some(exit_code),
            detected,
            installed: vec![installed],
            backup_dir: None,
        });
    }
    let detected = detected;

    if detected.is_empty() {
        return Ok(InstallSuccess {
            status: InstallStatus::CompletedUnverified,
            result: format!(
                "Установщик завершился с кодом {exit_code}{reboot_note}, но новых программ в реестре Windows не обнаружено. Успех не подтверждён — проверьте установку вручную (программа может не регистрироваться в реестре или установка не завершена)."
            ),
            executable_path: None,
            exit_code: Some(exit_code),
            detected: Vec::new(),
            installed: Vec::new(),
            backup_dir: None,
        });
    }

    let now = clock::now_iso();
    let installed: Vec<InstalledApp> = detected
        .iter()
        .enumerate()
        .map(|(index, program)| InstalledApp {
            id: format!("{install_id}:registry:{index}"),
            app_id: package.app_id.clone(),
            package_id: package.id.clone(),
            install_id: install_id.to_string(),
            title: program.name.clone(),
            version: if program.version.trim().is_empty() {
                package.version.clone()
            } else {
                program.version.clone()
            },
            kind: package.kind.code().to_string(),
            install_dir: program.install_location.clone(),
            executable_path: None,
            uninstall_kind: "external".to_string(),
            registry_key: Some(program.key.clone()),
            uninstall_string: program.uninstall_string.clone(),
            publisher: if program.publisher.trim().is_empty() {
                None
            } else {
                Some(program.publisher.clone())
            },
            size_bytes: program.size_kb.map(|kb| kb.saturating_mul(1024)),
            installed_at: now.clone(),
            status: "installed".to_string(),
        })
        .collect();
    let names: Vec<&str> = detected.iter().take(5).map(|program| program.name.as_str()).collect();
    let tail = if detected.len() > 5 { ", …" } else { "" };
    let result = format!(
        "Установщик завершился с кодом {exit_code}{reboot_note}. В реестре Windows обнаружено новых программ: {} ({}{tail}).",
        detected.len(),
        names.join(", ")
    );
    Ok(InstallSuccess {
        status: InstallStatus::Completed,
        result,
        executable_path: None,
        exit_code: Some(exit_code),
        detected,
        installed,
        backup_dir: None,
    })
}

fn update_existing_id(task: &InstallTask) -> String {
    task.update_installed_id
        .clone()
        .unwrap_or_else(|| format!("{}:updated", task.id))
}

fn build_installer_launch(source: &Path, package: &PackageSpec) -> Result<LaunchSpec, InstallError> {
    match package.kind {
        PackageKind::Exe => Ok(LaunchSpec {
            program: source.to_path_buf(),
            args: String::new(),
            working_dir: source.parent().map(Path::to_path_buf),
        }),
        PackageKind::Msi => Ok(LaunchSpec::new("msiexec.exe")
            .with_args(format!("/i \"{}\"", source.display()))),
        _ => Err(InstallError::Failed(
            "Этот тип пакета не запускается как установщик.".to_string(),
        )),
    }
}

fn describe_exit_code(kind: PackageKind, code: i64) -> &'static str {
    match (kind, code) {
        (PackageKind::Msi, 1603) => " — критическая ошибка установки MSI",
        (PackageKind::Msi, 1618) => " — другая установка уже выполняется",
        (PackageKind::Msi, 1601) => " — служба установщика Windows недоступна",
        (PackageKind::Msi, 1605) => " — продукт не установлен",
        (_, 1603) => " — критическая ошибка установщика",
        (_, 5) => " — доступ запрещён (возможно, нужны права администратора)",
        (_, 2) => " — файл не найден",
        _ => "",
    }
}

fn finalize(
    service: &InstallService,
    install_id: &str,
    outcome: &Result<InstallSuccess, InstallError>,
) {
    let now = clock::now_iso();
    let task_info = service.get(install_id).ok().flatten();
    let title = task_info
        .as_ref()
        .map(|task| task.title.clone())
        .unwrap_or_else(|| install_id.to_string());
    let is_update = task_info
        .as_ref()
        .map(|task| task.update_installed_id.is_some())
        .unwrap_or(false);
    let file_info = task_info
        .as_ref()
        .map(|task| {
            format!(
                "{} · SHA-256 {}",
                task.source_file,
                task.file_sha256.clone().unwrap_or_default()
            )
        })
        .unwrap_or_default();
    match outcome {
        Ok(success) => {
            if success.status == InstallStatus::Completed {
                service.journal(
                    &format!("{}: {title}", if is_update { "Обновлено" } else { "Установлено" }),
                    &format!("{} · {file_info}", success.result),
                );
            } else {
                service.journal(
                    &if is_update {
                        format!("Обновление завершено с замечаниями: {title}")
                    } else {
                        format!("Установка завершена с замечаниями: {title}")
                    },
                    &format!("{} · {file_info}", success.result),
                );
            }
            if !success.installed.is_empty() {
                if let Ok(db) = service.lock_db() {
                    for app in &success.installed {
                        let _ = insert_installed_app(db.conn(), app);
                    }
                }
            }
            let _ = service.mutate(install_id, |task| {
                task.status = success.status;
                task.result = Some(success.result.clone());
                task.executable_path = success.executable_path.clone();
                task.installer_exit_code = success.exit_code;
                task.detected = success.detected.clone();
                task.error = None;
                task.finished_at = Some(now.clone());
                task.backup_dir = success.backup_dir.clone();
            });
        }
        Err(InstallError::Cancelled(message)) => {
            service.journal(
                &if is_update {
                    format!("Обновление отменено: {title}")
                } else {
                    format!("Установка отменена: {title}")
                },
                message,
            );
            let _ = service.mutate(install_id, |task| {
                task.status = InstallStatus::Cancelled;
                task.result = Some(message.clone());
                task.error = None;
                task.finished_at = Some(now.clone());
            });
        }
        Err(InstallError::Failed(message)) => {
            service.journal(
                &if is_update {
                    format!("Ошибка обновления: {title}")
                } else {
                    format!("Ошибка установки: {title}")
                },
                message,
            );
            let _ = service.mutate(install_id, |task| {
                task.status = InstallStatus::Failed;
                task.error = Some(message.clone());
                task.result = None;
                task.finished_at = Some(now.clone());
            });
        }
    }
}

// ---------------------------------------------------------------------------
// Проверка путей Portable-установки
// ---------------------------------------------------------------------------

pub fn default_target_dir(apps_root: &Path, app_id: &str, package_id: &str) -> PathBuf {
    apps_root.join(app_id).join(package_id)
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

struct BackupInfo {
    files: u64,
    bytes: u64,
}

const MAX_BACKUP_FILES: u64 = 5_000;
const MAX_BACKUP_BYTES: u64 = 256 * 1024 * 1024;

fn config_relative_path(raw: &str) -> Result<PathBuf, String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("пустой путь конфигурации".to_string());
    }
    let mut clean = PathBuf::new();
    for component in Path::new(text).components() {
        match component {
            Component::Normal(part) => clean.push(part),
            _ => {
                return Err(format!(
                    "некорректный путь конфигурации «{raw}» (нужен относительный путь без «..»)"
                ));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(format!("некорректный путь конфигурации «{raw}»"));
    }
    Ok(clean)
}

fn copy_backup_file(
    source: &Path,
    dest: &Path,
    files: &mut u64,
    bytes: &mut u64,
) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(source)
        .map_err(|error| format!("не удалось прочитать {}: {error}", source.display()))?;
    if !meta.is_file() || meta.file_type().is_symlink() {
        return Err(format!(
            "путь {} не является обычным файлом — копирование отклонено",
            source.display()
        ));
    }
    let size = meta.len();
    if *files + 1 > MAX_BACKUP_FILES {
        return Err(format!(
            "превышен предел резервной копии ({} файлов)",
            MAX_BACKUP_FILES
        ));
    }
    if *bytes + size > MAX_BACKUP_BYTES {
        return Err("превышен предел размера резервной копии (256 МиБ)".to_string());
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("не удалось создать папку {}: {error}", parent.display()))?;
    }
    std::fs::copy(source, dest)
        .map_err(|error| format!("не удалось скопировать {}: {error}", source.display()))?;
    *files += 1;
    *bytes += size;
    Ok(())
}

fn copy_backup_dir(
    source: &Path,
    dest: &Path,
    files: &mut u64,
    bytes: &mut u64,
) -> Result<(), String> {
    std::fs::create_dir_all(dest)
        .map_err(|error| format!("не удалось создать папку {}: {error}", dest.display()))?;
    let entries = std::fs::read_dir(source)
        .map_err(|error| format!("не удалось прочитать папку {}: {error}", source.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("ошибка чтения {}: {error}", source.display()))?;
        let path = entry.path();
        let meta = std::fs::symlink_metadata(&path)
            .map_err(|error| format!("не удалось прочитать {}: {error}", path.display()))?;
        if meta.file_type().is_symlink() {
            return Err(format!(
                "в пути конфигурации обнаружена символическая ссылка {} — копирование отклонено",
                path.display()
            ));
        }
        let name = entry.file_name();
        let target = dest.join(&name);
        if meta.is_dir() {
            copy_backup_dir(&path, &target, files, bytes)?;
        } else if meta.is_file() {
            copy_backup_file(&path, &target, files, bytes)?;
        }
    }
    Ok(())
}

/// Копирует только перечисленные в `config_paths` пути из папки установки в
/// `backup_root`. Отсутствующие пути пропускаются; если копировать нечего —
/// `None` (папка резервной копии не создаётся).
fn backup_config_paths(
    target: &Path,
    backup_root: &Path,
    paths: &[String],
) -> Result<Option<BackupInfo>, String> {
    let target_key = canonical_path_key(target)
        .ok_or_else(|| "не удалось определить папку установки".to_string())?;
    let mut files = 0u64;
    let mut bytes = 0u64;
    let mut copied_any = false;
    for raw in paths {
        let rel = config_relative_path(raw)?;
        let source = target.join(&rel);
        let Ok(meta) = std::fs::symlink_metadata(&source) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            return Err(format!(
                "путь «{raw}» является символической ссылкой — копирование отклонено"
            ));
        }
        let Some(source_key) = canonical_path_key(&source) else {
            return Err(format!("не удалось проверить путь «{raw}»"));
        };
        if !is_deeper_inside(&source_key, &target_key) {
            return Err(format!("путь «{raw}» выходит за пределы папки установки"));
        }
        let dest = backup_root.join(&rel);
        if meta.is_dir() {
            copy_backup_dir(&source, &dest, &mut files, &mut bytes)?;
            copied_any = true;
        } else if meta.is_file() {
            copy_backup_file(&source, &dest, &mut files, &mut bytes)?;
            copied_any = true;
        } else {
            return Err(format!("путь «{raw}» имеет неподдерживаемый тип"));
        }
    }
    if copied_any {
        Ok(Some(BackupInfo { files, bytes }))
    } else {
        Ok(None)
    }
}

/// Канонический ключ пути для сравнения: существующая часть приводится к
/// длинному имени (`canonicalize`), несуществующие компоненты дописываются.
/// Так сравнение не зависит от 8.3-имён (`FE80~1`), регистра, прямых и
/// обратных слэшей и junction/symlink в существующих каталогах.
fn canonical_path_key(path: &Path) -> Option<String> {
    let mut existing = path.to_path_buf();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if let Ok(real) = std::fs::canonicalize(&existing) {
            let mut full = real;
            for part in tail.iter().rev() {
                full.push(part);
            }
            return Some(path_key(&full));
        }
        let name = existing.file_name()?.to_os_string();
        tail.push(name);
        if !existing.pop() {
            return None;
        }
    }
}

fn blocked_system_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for name in ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"] {
        if let Ok(value) = std::env::var(name) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                dirs.push(PathBuf::from(trimmed));
            }
        }
    }
    if let Ok(system_root) = std::env::var("SystemRoot") {
        let trimmed = system_root.trim();
        if !trimmed.is_empty() {
            dirs.push(Path::new(trimmed).join("System32"));
        }
    }
    dirs
}

fn user_profile_dir() -> Option<PathBuf> {
    std::env::var("USERPROFILE")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn is_deeper_inside(key: &str, base: &str) -> bool {
    !base.is_empty() && key.len() > base.len() + 1 && key.starts_with(&format!("{base}\\"))
}

fn ensure_safe_destination(apps_root: &Path, target: &Path) -> Result<(), String> {
    if !target.is_absolute()
        || target
            .components()
            .any(|component| matches!(component, Component::ParentDir | Component::CurDir))
    {
        return Err("Папка установки должна быть абсолютным путём без «..».".to_string());
    }
    if target.parent().is_none() {
        return Err("Нельзя использовать корень диска как папку установки.".to_string());
    }
    let key = canonical_path_key(target)
        .ok_or_else(|| "Не удалось проверить путь папки установки.".to_string())?;
    for blocked in blocked_system_dirs() {
        if let Some(blocked_key) = canonical_path_key(&blocked) {
            if key == blocked_key || is_deeper_inside(&key, &blocked_key) {
                return Err(format!(
                    "Нельзя устанавливать в системный каталог ({}). Выберите папку в профиле пользователя.",
                    blocked.display()
                ));
            }
        }
    }
    let root_key = canonical_path_key(apps_root)
        .ok_or_else(|| "Не удалось проверить папку приложений App Hub.".to_string())?;
    let allowed = is_deeper_inside(&key, &root_key)
        || user_profile_dir()
            .and_then(|profile| canonical_path_key(&profile))
            .map(|profile_key| is_deeper_inside(&key, &profile_key))
            .unwrap_or(false);
    if !allowed {
        return Err(
            "Папка установки должна находиться внутри папки приложений App Hub или профиля пользователя."
                .to_string(),
        );
    }
    Ok(())
}

/// Проверяет и возвращает папку установки Portable ZIP.
fn validate_portable_target(
    apps_root: &Path,
    requested: Option<&str>,
    default: &Path,
) -> Result<PathBuf, String> {
    let raw = requested
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| default.to_path_buf());
    if !raw.is_absolute() {
        return Err("Папка установки должна быть указана абсолютным путём.".to_string());
    }
    if raw
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err("Путь папки установки не должен содержать «..».".to_string());
    }
    let target = std::path::absolute(&raw)
        .map_err(|error| format!("Некорректный путь папки установки: {error}"))?;
    ensure_safe_destination(apps_root, &target)?;
    if target.exists() {
        if !target.is_dir() {
            return Err(format!("Путь {} занят файлом — выберите другую папку.", target.display()));
        }
        let mut entries = std::fs::read_dir(&target)
            .map_err(|error| format!("Не удалось проверить папку установки: {error}"))?;
        if entries.next().is_some() {
            return Err(format!(
                "Папка установки уже существует и не пуста: {}. Удалите её или выберите другую папку.",
                target.display()
            ));
        }
    }
    Ok(target)
}

/// Повторная проверка папки перед удалением: только записанная папка внутри
/// разрешённой области, не системный каталог и не корень.
fn validate_existing_portable_dir(apps_root: &Path, dir: &Path) -> Result<(), String> {
    let absolute = std::path::absolute(dir)
        .map_err(|error| format!("Некорректный путь папки установки: {error}"))?;
    ensure_safe_destination(apps_root, &absolute).map_err(|error| {
        format!("Удаление отклонено: {error} Запись сохранена, удалите папку вручную.")
    })
}

// ---------------------------------------------------------------------------
// SQLite
// ---------------------------------------------------------------------------

const INSTALL_COLUMNS: &str = "id, package_id, app_id, title, kind, version, download_task_id, \
    source_file, file_sha256, status, target_dir, executable_path, installer_exit_code, result, \
    detected_json, error, signature_status, checksum_verified, requires_risk_acceptance, \
    requires_special_confirmation, warnings_json, created_at, started_at, finished_at, \
    update_installed_id, backup_dir";

fn db_err(error: impl std::fmt::Display) -> String {
    format!("Ошибка базы данных установки: {error}")
}

fn to_i64(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn from_i64(value: Option<i64>) -> Option<u64> {
    value.map(|v| v.max(0) as u64)
}

fn parse_json_vec<T: serde::de::DeserializeOwned>(raw: &str) -> Vec<T> {
    serde_json::from_str(raw).unwrap_or_default()
}

fn map_install(row: &rusqlite::Row<'_>) -> rusqlite::Result<InstallTask> {
    let status: String = row.get(9)?;
    let signature: String = row.get(16)?;
    let detected_json: String = row.get(14)?;
    let warnings_json: String = row.get(20)?;
    Ok(InstallTask {
        id: row.get(0)?,
        package_id: row.get(1)?,
        app_id: row.get(2)?,
        title: row.get(3)?,
        kind: row.get(4)?,
        version: row.get(5)?,
        download_task_id: row.get(6)?,
        source_file: row.get(7)?,
        file_sha256: row.get(8)?,
        status: InstallStatus::from_code(&status).unwrap_or(InstallStatus::Failed),
        target_dir: row.get(10)?,
        executable_path: row.get(11)?,
        installer_exit_code: row.get(12)?,
        result: row.get(13)?,
        detected: parse_json_vec(&detected_json),
        error: row.get(15)?,
        signature_status: SignatureStatus::from_str(&signature),
        checksum_verified: row.get::<_, i64>(17)? != 0,
        requires_risk_acceptance: row.get::<_, i64>(18)? != 0,
        requires_special_confirmation: row.get::<_, i64>(19)? != 0,
        warnings: parse_json_vec(&warnings_json),
        created_at: row.get(21)?,
        started_at: row.get(22)?,
        finished_at: row.get(23)?,
        update_installed_id: row.get(24)?,
        backup_dir: row.get(25)?,
    })
}

pub(crate) fn get_install(conn: &Connection, install_id: &str) -> Result<Option<InstallTask>, String> {
    conn.query_row(
        &format!("SELECT {INSTALL_COLUMNS} FROM installs WHERE id = ?1"),
        params![install_id],
        map_install,
    )
    .optional()
    .map_err(db_err)
}

pub(crate) fn list_installs(conn: &Connection) -> Result<Vec<InstallTask>, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {INSTALL_COLUMNS} FROM installs ORDER BY created_at DESC, rowid DESC"
        ))
        .map_err(db_err)?;
    let rows = stmt.query_map([], map_install).map_err(db_err)?;
    let mut tasks = Vec::new();
    for row in rows {
        tasks.push(row.map_err(db_err)?);
    }
    Ok(tasks)
}

fn insert_install(conn: &Connection, package_json: &str, task: &InstallTask) -> Result<(), String> {
    let detected_json = serde_json::to_string(&task.detected).unwrap_or_else(|_| "[]".to_string());
    let warnings_json = serde_json::to_string(&task.warnings).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        "INSERT INTO installs (id, package_id, app_id, title, kind, version, package_json, \
         download_task_id, source_file, file_sha256, status, target_dir, executable_path, \
         installer_exit_code, result, detected_json, error, signature_status, checksum_verified, \
         requires_risk_acceptance, requires_special_confirmation, warnings_json, created_at, \
         started_at, finished_at, update_installed_id, backup_dir) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, \
                 ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27)",
        params![
            task.id,
            task.package_id,
            task.app_id,
            task.title,
            task.kind,
            task.version,
            package_json,
            task.download_task_id,
            task.source_file,
            task.file_sha256,
            task.status.code(),
            task.target_dir,
            task.executable_path,
            task.installer_exit_code,
            task.result,
            detected_json,
            task.error,
            task.signature_status.as_str(),
            i64::from(task.checksum_verified),
            i64::from(task.requires_risk_acceptance),
            i64::from(task.requires_special_confirmation),
            warnings_json,
            task.created_at,
            task.started_at,
            task.finished_at,
            task.update_installed_id,
            task.backup_dir,
        ],
    )
    .map(|_| ())
    .map_err(db_err)
}

fn update_install(conn: &Connection, task: &InstallTask) -> Result<(), String> {
    let detected_json = serde_json::to_string(&task.detected).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        "UPDATE installs SET status = ?1, target_dir = ?2, executable_path = ?3, \
         installer_exit_code = ?4, result = ?5, detected_json = ?6, error = ?7, \
         started_at = ?8, finished_at = ?9, update_installed_id = ?10, backup_dir = ?11 \
         WHERE id = ?12",
        params![
            task.status.code(),
            task.target_dir,
            task.executable_path,
            task.installer_exit_code,
            task.result,
            detected_json,
            task.error,
            task.started_at,
            task.finished_at,
            task.update_installed_id,
            task.backup_dir,
            task.id,
        ],
    )
    .map(|_| ())
    .map_err(db_err)
}

const INSTALLED_COLUMNS: &str = "id, app_id, package_id, install_id, title, version, kind, \
    install_dir, executable_path, uninstall_kind, registry_key, uninstall_string, publisher, \
    size_bytes, installed_at, status";

fn map_installed_app(row: &rusqlite::Row<'_>) -> rusqlite::Result<InstalledApp> {
    Ok(InstalledApp {
        id: row.get(0)?,
        app_id: row.get(1)?,
        package_id: row.get(2)?,
        install_id: row.get(3)?,
        title: row.get(4)?,
        version: row.get(5)?,
        kind: row.get(6)?,
        install_dir: row.get(7)?,
        executable_path: row.get(8)?,
        uninstall_kind: row.get(9)?,
        registry_key: row.get(10)?,
        uninstall_string: row.get(11)?,
        publisher: row.get(12)?,
        size_bytes: from_i64(row.get(13)?),
        installed_at: row.get(14)?,
        status: row.get(15)?,
    })
}

fn insert_installed_app(conn: &Connection, app: &InstalledApp) -> Result<(), String> {
    conn.execute(
        "INSERT INTO installed_apps (id, app_id, package_id, install_id, title, version, kind, \
         install_dir, executable_path, uninstall_kind, registry_key, uninstall_string, publisher, \
         size_bytes, installed_at, status) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16) \
         ON CONFLICT(id) DO UPDATE SET \
           app_id = excluded.app_id, package_id = excluded.package_id, install_id = excluded.install_id, \
           title = excluded.title, version = excluded.version, kind = excluded.kind, \
           install_dir = excluded.install_dir, executable_path = excluded.executable_path, \
           uninstall_kind = excluded.uninstall_kind, registry_key = excluded.registry_key, \
           uninstall_string = excluded.uninstall_string, publisher = excluded.publisher, \
           size_bytes = excluded.size_bytes, installed_at = excluded.installed_at, \
           status = excluded.status",
        params![
            app.id,
            app.app_id,
            app.package_id,
            app.install_id,
            app.title,
            app.version,
            app.kind,
            app.install_dir,
            app.executable_path,
            app.uninstall_kind,
            app.registry_key,
            app.uninstall_string,
            app.publisher,
            app.size_bytes.map(to_i64),
            app.installed_at,
            app.status,
        ],
    )
    .map(|_| ())
    .map_err(db_err)
}

pub(crate) fn get_installed_app(conn: &Connection, id: &str) -> Result<Option<InstalledApp>, String> {
    conn.query_row(
        &format!("SELECT {INSTALLED_COLUMNS} FROM installed_apps WHERE id = ?1"),
        params![id],
        map_installed_app,
    )
    .optional()
    .map_err(db_err)
}

pub(crate) fn list_installed_apps(conn: &Connection) -> Result<Vec<InstalledApp>, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {INSTALLED_COLUMNS} FROM installed_apps ORDER BY installed_at DESC, rowid DESC"
        ))
        .map_err(db_err)?;
    let rows = stmt.query_map([], map_installed_app).map_err(db_err)?;
    let mut apps = Vec::new();
    for row in rows {
        apps.push(row.map_err(db_err)?);
    }
    Ok(apps)
}

/// Помечает операции установки, прерванные закрытием приложения.
pub fn recover_interrupted_installs(conn: &Connection) -> Result<usize, String> {
    let now = clock::now_iso();
    let changed = conn
        .execute(
            "UPDATE installs SET status = 'failed', \
             error = 'Операция установки была прервана закрытием приложения. Проверьте систему и при необходимости повторите установку.', \
             finished_at = ?1 \
             WHERE status IN ('extracting', 'launching')",
            params![now],
        )
        .map_err(db_err)?;
    if changed > 0 {
        let _ = journal::add(
            conn,
            "install",
            "Прерваны незавершённые операции установки",
            &format!(
                "Операций: {changed}. Приложение было закрыто во время установки; проверьте систему."
            ),
        );
    }
    Ok(changed)
}

/// Сводка по состоянию установленного для обзора/настроек.
pub fn installed_summary(conn: &Connection) -> Result<HashMap<String, usize>, String> {
    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM installed_apps", [], |row| row.get(0))
        .map_err(db_err)?;
    let installs: i64 = conn
        .query_row("SELECT COUNT(*) FROM installs", [], |row| row.get(0))
        .map_err(db_err)?;
    let mut map = HashMap::new();
    map.insert("installed".to_string(), total.max(0) as usize);
    map.insert("installs".to_string(), installs.max(0) as usize);
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloads::integrity;
    use crate::installs::launcher::LaunchOutcome;
    use crate::packages::{PackageArchitecture, PackageSource};
    use std::collections::VecDeque;
    use std::fs::{self, File};
    use std::io::Write;
    use std::sync::atomic::AtomicU64;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_root(name: &str) -> PathBuf {
        let seq = TEST_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        let dir = std::env::temp_dir().join(format!(
            "apphub-installs-test-{}-{seq}-{name}",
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

    fn write_symlink_zip(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let file = File::create(path).unwrap();
        let mut writer = ZipWriter::new(file);
        writer
            .add_symlink("App.exe", r"C:\Windows\System32\cmd.exe", SimpleFileOptions::default())
            .unwrap();
        writer.finish().unwrap();
    }

    fn sha_of(path: &Path) -> String {
        integrity::sha256_file(path).unwrap()
    }

    fn program(key: &str, name: &str) -> SystemProgram {
        SystemProgram {
            key: key.to_string(),
            name: name.to_string(),
            version: "1.2.3".to_string(),
            publisher: "Test Publisher".to_string(),
            install_location: Some(r"C:\Program Files\TestApp".to_string()),
            uninstall_string: Some(format!(r#""C:\Program Files\TestApp\{name}-unins.exe" /SILENT"#)),
            quiet_uninstall_string: None,
            hive: "HKLM".to_string(),
            view: "64".to_string(),
            size_kb: Some(2048),
            install_date: Some("20261227".to_string()),
        }
    }

    fn package(app_id: &str, id: &str, kind: PackageKind, ext: &str) -> PackageSpec {
        PackageSpec {
            id: id.to_string(),
            app_id: app_id.to_string(),
            title: format!("Тестовый пакет {id}"),
            kind,
            architecture: PackageArchitecture::X64,
            version: "1.0.0-test".to_string(),
            source: PackageSource::Direct {
                url: format!("https://downloads.example.org/{id}.{ext}"),
                hosts: vec!["downloads.example.org".to_string()],
            },
            size_bytes: None,
            sha256: None,
            executable: None,
            release_notes: None,
            license: None,
            config_paths: Vec::new(),
            notes: "Тестовый пакет".to_string(),
        }
    }

    struct FakeInventory {
        programs: Mutex<Vec<SystemProgram>>,
    }

    impl FakeInventory {
        fn new(programs: Vec<SystemProgram>) -> Self {
            Self {
                programs: Mutex::new(programs),
            }
        }
    }

    impl SystemInventory for FakeInventory {
        fn snapshot(&self) -> Result<Vec<SystemProgram>, String> {
            Ok(self.programs.lock().unwrap().clone())
        }
    }

    struct FakeLauncher {
        outcomes: Mutex<VecDeque<Result<LaunchOutcome, String>>>,
        calls: Mutex<Vec<(LaunchSpec, bool)>>,
        inventory: Arc<FakeInventory>,
        on_launch: Mutex<Vec<SystemProgram>>,
    }

    impl FakeLauncher {
        fn new(inventory: Arc<FakeInventory>) -> Self {
            Self {
                outcomes: Mutex::new(VecDeque::new()),
                calls: Mutex::new(Vec::new()),
                inventory,
                on_launch: Mutex::new(Vec::new()),
            }
        }

        fn next_ok(&self, exit_code: i64) {
            self.outcomes
                .lock()
                .unwrap()
                .push_back(Ok(LaunchOutcome {
                    exit_code: Some(exit_code),
                }));
        }

        fn next_err(&self, message: &str) {
            self.outcomes
                .lock()
                .unwrap()
                .push_back(Err(message.to_string()));
        }

        fn add_on_launch(&self, entry: SystemProgram) {
            self.on_launch.lock().unwrap().push(entry);
        }

        fn calls(&self) -> Vec<(LaunchSpec, bool)> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl ProcessLauncher for FakeLauncher {
        fn launch(&self, spec: &LaunchSpec, wait: bool) -> Result<LaunchOutcome, String> {
            self.calls.lock().unwrap().push((spec.clone(), wait));
            let added: Vec<SystemProgram> = self.on_launch.lock().unwrap().drain(..).collect();
            if !added.is_empty() {
                self.inventory.programs.lock().unwrap().extend(added);
            }
            self.outcomes.lock().unwrap().pop_front().unwrap_or(Ok(LaunchOutcome {
                exit_code: Some(0),
            }))
        }
    }

    #[derive(Default)]
    struct FakeNotifier {
        events: Mutex<Vec<InstallTask>>,
    }

    impl InstallNotifier for FakeNotifier {
        fn notify(&self, task: &InstallTask) {
            self.events.lock().unwrap().push(task.clone());
        }
    }

    struct TestContext {
        db: Arc<Mutex<Database>>,
        packages: Arc<RwLock<PackageIndex>>,
        root: PathBuf,
        apps_root: PathBuf,
        launcher: Arc<FakeLauncher>,
        notifier: Arc<FakeNotifier>,
        service: Arc<InstallService>,
    }

    impl TestContext {
        fn new(name: &str, packages: Vec<PackageSpec>) -> Self {
            Self::with_inventory(name, packages, Vec::new())
        }

        fn with_inventory(
            name: &str,
            packages: Vec<PackageSpec>,
            inventory_entries: Vec<SystemProgram>,
        ) -> Self {
            let root = temp_root(name);
            let apps_root = root.join("apps");
            let db = Arc::new(Mutex::new(Database::open_in_memory().unwrap()));
            for pkg in &packages {
                let display_name = format!("Приложение {}", pkg.app_id);
                db.lock()
                    .unwrap()
                    .conn()
                    .execute(
                        "INSERT OR IGNORE INTO apps (id, name, name_sort, record_type, catalog_order, \
                         verification_status, link_status, risk, free_status, maturity, license, \
                         license_status, stack_raw, summary_source, architectures, win10_supported, \
                         win10_minimum, win10_confidence, win11_supported, win11_minimum, \
                         win11_confidence, search_text, record_json) \
                         VALUES (?1, ?2, ?3, 'unknown', 1, 'unknown', 'unknown', 'unknown', 'unknown', \
                         'unknown', 'unknown', 'unknown', '', '', '', NULL, NULL, 'unknown', NULL, NULL, \
                         'unknown', '', '{}')",
                        params![pkg.app_id, display_name, pkg.app_id.to_uppercase()],
                    )
                    .unwrap();
            }
            let packages = Arc::new(RwLock::new(PackageIndex::from_specs_for_test(packages)));
            let inventory = Arc::new(FakeInventory::new(inventory_entries));
            let launcher = Arc::new(FakeLauncher::new(inventory.clone()));
            let notifier = Arc::new(FakeNotifier::default());
            let service = Arc::new(InstallService::new(
                db.clone(),
                packages.clone(),
                apps_root.clone(),
                ExtractLimits::default(),
                launcher.clone(),
                inventory.clone(),
                notifier.clone(),
            ));
            TestContext {
                db,
                packages,
                root,
                apps_root,
                launcher,
                notifier,
                service,
            }
        }

        fn add_download(
            &self,
            package_id: &str,
            file: &Path,
            status: DownloadStatus,
            signature: SignatureStatus,
            declared_sha256: Option<&str>,
        ) -> String {
            let pkg = self
                .packages
                .read()
                .unwrap()
                .find(package_id)
                .cloned()
                .expect("пакет в тестовом индексе");
            let id = format!("dl-test-{}", TEST_SEQ.fetch_add(1, Ordering::SeqCst) + 1);
            let size = fs::metadata(file).map(|meta| meta.len()).unwrap_or(0);
            let now = "2026-12-27T10:00:00.000Z";
            self.db
                .lock()
                .unwrap()
                .conn()
                .execute(
                    "INSERT INTO downloads (id, package_id, app_id, title, kind, version, package_json, \
                     source_url, file_path, expected_sha256, actual_sha256, size_bytes, downloaded_bytes, \
                     status, signature_status, attempts, created_at, updated_at, completed_at) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, '{}', ?7, ?8, ?9, ?10, ?11, ?11, ?12, ?13, 1, ?14, ?14, ?14)",
                    params![
                        id,
                        pkg.id,
                        pkg.app_id,
                        pkg.title,
                        pkg.kind.code(),
                        pkg.version,
                        pkg.source.source_page_url(),
                        file.display().to_string(),
                        declared_sha256,
                        declared_sha256,
                        size as i64,
                        status.code(),
                        signature.as_str(),
                        now,
                    ],
                )
                .unwrap();
            id
        }

        fn add_flag(&self, app_id: &str, flag: &str) {
            self.db
                .lock()
                .unwrap()
                .conn()
                .execute(
                    "INSERT OR IGNORE INTO app_review_flags (app_id, flag) VALUES (?1, ?2)",
                    params![app_id, flag],
                )
                .unwrap();
        }

        fn journal_entries(&self) -> Vec<journal::JournalEntry> {
            let db = self.db.lock().unwrap();
            journal::list(db.conn(), 100).unwrap()
        }

        fn cleanup(&self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    impl Drop for TestContext {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    async fn wait_install(service: &Arc<InstallService>, install_id: &str) -> InstallTask {
        for _ in 0..600 {
            let task = service.get(install_id).unwrap().expect("план существует");
            if task.status.is_terminal() {
                return task;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        panic!("операция {install_id} не завершилась вовремя");
    }

    /// Готовит Portable-пакет, файл ZIP и подтверждённую загрузку.
    fn portable_setup(
        ctx: &TestContext,
        package_id: &str,
        zip_path: &Path,
        files: &[(&str, &[u8])],
    ) -> String {
        write_zip(zip_path, files);
        let sha = sha_of(zip_path);
        ctx.add_download(
            package_id,
            zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        )
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn prepare_requires_verified_download_and_collects_warnings() {
        let mut pkg = package("keel", "keel-portable", PackageKind::PortableZip, "zip");
        pkg.executable = Some("App.exe".to_string());
        let ctx = TestContext::new("prepare", vec![pkg]);

        let missing = ctx.service.prepare("keel-portable", None).unwrap_err();
        assert!(missing.contains("Сначала скачайте"), "{missing}");

        let zip_path = ctx.root.join("keel.zip");
        write_zip(&zip_path, &[("App.exe", b"MZ")]);
        let sha = sha_of(&zip_path);

        // Неуспешная загрузка не годится для плана.
        let failed_id = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Failed,
            SignatureStatus::Unknown,
            None,
        );
        let failed = ctx.service.prepare("keel-portable", Some(&failed_id)).unwrap_err();
        assert!(failed.contains("не завершена успешно"), "{failed}");

        // Подменённый после загрузки файл отклоняется.
        let changed_id = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&"0".repeat(64)),
        );
        let changed = ctx.service.prepare("keel-portable", Some(&changed_id)).unwrap_err();
        assert!(changed.contains("изменился после загрузки"), "{changed}");

        // Недействительная подпись блокирует установку.
        let invalid_id = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Invalid,
            Some(&sha),
        );
        let invalid = ctx.service.prepare("keel-portable", Some(&invalid_id)).unwrap_err();
        assert!(invalid.contains("Authenticode недействительна"), "{invalid}");

        // Непроверенная контрольная сумма: план создаётся, но требует подтверждения рисков.
        let unverified_dl = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::UnverifiedChecksum,
            SignatureStatus::Unsigned,
            None,
        );
        let unverified = ctx.service.prepare("keel-portable", Some(&unverified_dl)).unwrap();
        assert_eq!(unverified.status, InstallStatus::Planned);
        assert!(!unverified.checksum_verified);
        assert!(unverified.requires_risk_acceptance);
        assert!(!unverified.requires_special_confirmation);
        assert!(unverified.warnings.iter().any(|text| text.contains("Контрольная сумма")));
        assert!(unverified.warnings.iter().any(|text| text.contains("не подписан")));
        assert!(unverified.warnings.iter().any(|text| text.contains("распакован")));
        assert_eq!(
            unverified.target_dir.as_deref(),
            Some(default_target_dir(&ctx.apps_root, "keel", "keel-portable").display().to_string().as_str())
        );

        // Подтверждённая загрузка: риски не требуются.
        let verified_dl = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );
        let plan = ctx.service.prepare("keel-portable", Some(&verified_dl)).unwrap();
        assert!(plan.checksum_verified);
        assert!(!plan.requires_risk_acceptance);
        assert_eq!(plan.download_task_id.as_deref(), Some(verified_dl.as_str()));
        assert_eq!(plan.file_sha256.as_deref(), Some(sha.as_str()));
        assert_eq!(ctx.service.list().unwrap().len(), 2);
        let events = ctx.notifier.events.lock().unwrap();
        assert!(events.iter().any(|event| event.id == plan.id && event.status == InstallStatus::Planned));
        drop(events);

        // Тип пакета без поддержки установки отклоняется.
        let unsupported_ctx = TestContext::new(
            "unsupported",
            vec![package("keel", "keel-msix", PackageKind::Msix, "msix")],
        );
        let error = unsupported_ctx
            .service
            .prepare("keel-msix", None)
            .unwrap_err();
        assert!(error.contains("не поддерживается"), "{error}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn special_review_flags_require_separate_confirmation() {
        let mut pkg = package("rustwtm", "rustwtm-portable", PackageKind::PortableZip, "zip");
        pkg.executable = Some("App.exe".to_string());
        let ctx = TestContext::new("flags", vec![pkg]);
        ctx.add_flag("rustwtm", "review_possible_admin_or_service");
        ctx.add_flag("rustwtm", "review_possible_shell_or_desktop_change");
        ctx.add_flag("rustwtm", "review_possible_external_paid");
        let zip_path = ctx.root.join("rustwtm.zip");
        let dl = portable_setup(&ctx, "rustwtm-portable", &zip_path, &[("App.exe", b"MZ")]);

        let plan = ctx.service.prepare("rustwtm-portable", Some(&dl)).unwrap();
        assert!(plan.requires_special_confirmation);
        assert!(!plan.requires_risk_acceptance);
        assert!(plan.warnings.iter().any(|text| text.contains("администратора")));
        assert!(plan.warnings.iter().any(|text| text.contains("оболочки")));

        let refused = ctx.service.confirm(
            &plan.id,
            ConfirmOptions {
                accept_risks: false,
                accept_special: false,
                target_dir: None,
                backup_config: false,
            },
        );
        assert!(refused.unwrap_err().contains("отдельно подтвердить"));
        assert_eq!(ctx.service.get(&plan.id).unwrap().unwrap().status, InstallStatus::Planned);

        let started = ctx
            .service
            .confirm(
                &plan.id,
                ConfirmOptions {
                    accept_risks: false,
                    accept_special: true,
                    target_dir: None,
                    backup_config: false,
                },
            )
            .unwrap();
        assert_eq!(started.status, InstallStatus::Extracting);
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        assert!(ctx.launcher.calls().is_empty(), "Portable ZIP не запускает установщик");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn portable_install_extracts_launches_and_uninstalls() {
        let mut pkg = package("keel", "keel-portable", PackageKind::PortableZip, "zip");
        pkg.executable = Some("App.exe".to_string());
        let ctx = TestContext::new("portable", vec![pkg]);
        let zip_path = ctx.root.join("keel.zip");
        let dl = portable_setup(
            &ctx,
            "keel-portable",
            &zip_path,
            &[("App.exe", b"MZ fake exe"), ("data/config.txt", b"key=value")],
        );

        let plan = ctx.service.prepare("keel-portable", Some(&dl)).unwrap();
        let target = PathBuf::from(plan.target_dir.clone().unwrap());
        assert!(target.starts_with(&ctx.apps_root));
        assert_eq!(target, default_target_dir(&ctx.apps_root, "keel", "keel-portable"));

        let started = ctx
            .service
            .confirm(&plan.id, ConfirmOptions::default())
            .unwrap();
        assert_eq!(started.status, InstallStatus::Extracting);
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        assert_eq!(done.installer_exit_code, None);
        assert!(done.detected.is_empty());
        let result = done.result.clone().unwrap();
        assert!(result.contains("файлов 2"), "{result}");
        assert!(result.contains("распаковано 20 байт"), "{result}");
        assert_eq!(fs::read(target.join("App.exe")).unwrap(), b"MZ fake exe");
        assert_eq!(
            fs::read(target.join("data").join("config.txt")).unwrap(),
            b"key=value"
        );
        let exe_path = target.join("App.exe").display().to_string();
        assert_eq!(done.executable_path.as_deref(), Some(exe_path.as_str()));

        let installed = ctx.service.list_installed().unwrap();
        assert_eq!(installed.len(), 1);
        let app = &installed[0];
        assert_eq!(app.uninstall_kind, "portable_dir");
        assert_eq!(app.status, "installed");
        assert_eq!(app.install_dir.as_deref(), Some(target.display().to_string().as_str()));
        assert_eq!(app.executable_path.as_deref(), Some(exe_path.as_str()));
        assert_eq!(app.size_bytes, Some(20));
        assert_eq!(app.title, "Приложение keel");
        assert_eq!(app.registry_key, None);

        let entries = ctx.journal_entries();
        assert!(entries
            .iter()
            .any(|entry| entry.kind == "install" && entry.title.starts_with("Установлено:")));
        assert!(entries
            .iter()
            .any(|entry| entry.kind == "install" && entry.title.starts_with("Установка начата:")));
        let events = ctx.notifier.events.lock().unwrap().clone();
        assert!(events.iter().any(|event| event.status == InstallStatus::Extracting));
        assert!(events.iter().any(|event| event.id == plan.id && event.status == InstallStatus::Completed));

        // Запуск установленного Portable-приложения.
        assert!(ctx.launcher.calls().is_empty());
        ctx.service.launch_installed(&app.id).unwrap();
        let calls = ctx.launcher.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0.program, target.join("App.exe"));
        assert_eq!(calls[0].0.args, "");
        assert!(!calls[0].1, "запуск без ожидания завершения приложения");
        assert!(ctx
            .journal_entries()
            .iter()
            .any(|entry| entry.kind == "install" && entry.title.starts_with("Запущено:")));

        // Удаление требует явного подтверждения.
        assert!(ctx.service.uninstall_app(&app.id, false).is_err());
        assert!(target.is_dir());
        let message = ctx.service.uninstall_app(&app.id, true).unwrap();
        assert!(message.contains("удалена"), "{message}");
        assert!(!target.exists());
        assert!(ctx.service.list_installed().unwrap().is_empty());
        assert!(ctx
            .journal_entries()
            .iter()
            .any(|entry| entry.kind == "install" && entry.title == "Удалено: Приложение keel"));

        // Повторная установка и ручное удаление папки: запись помечается «missing».
        let dl2 = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha_of(&zip_path)),
        );
        let plan2 = ctx.service.prepare("keel-portable", Some(&dl2)).unwrap();
        ctx.service.confirm(&plan2.id, ConfirmOptions::default()).unwrap();
        let done2 = wait_install(&ctx.service, &plan2.id).await;
        assert_eq!(done2.status, InstallStatus::Completed, "{:?}", done2.error);
        let installed2 = ctx.service.list_installed().unwrap();
        assert_eq!(installed2.len(), 1);
        fs::remove_dir_all(target.clone()).unwrap();
        let listed = ctx.service.list_installed().unwrap();
        assert_eq!(listed[0].status, "missing");
        assert!(ctx.service.launch_installed(&listed[0].id).is_err());
        let message = ctx.service.uninstall_app(&listed[0].id, true).unwrap();
        assert!(message.contains("уже отсутствовала"), "{message}");
        assert!(ctx.service.list_installed().unwrap().is_empty());

        let summary = {
            let db = ctx.db.lock().unwrap();
            installed_summary(db.conn()).unwrap()
        };
        assert_eq!(summary.get("installed").copied(), Some(0));
        assert_eq!(summary.get("installs").copied(), Some(2));
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn portable_exe_installs_launches_updates_and_uninstalls() {
        let mut pkg = package("tabiew", "tabiew-win-x64-0-16-0", PackageKind::PortableExe, "exe");
        pkg.source = PackageSource::Direct {
            url: "https://downloads.example.org/tw-x86_64-pc-windows-msvc.exe".to_string(),
            hosts: vec!["downloads.example.org".to_string()],
        };
        let ctx = TestContext::new("portable-exe", vec![pkg]);
        let exe_file = ctx.root.join("tw-download.exe");
        fs::write(&exe_file, b"MZ fake portable exe v1").unwrap();
        let sha = sha_of(&exe_file);
        let dl = ctx.add_download(
            "tabiew-win-x64-0-16-0",
            &exe_file,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );

        let plan = ctx.service.prepare("tabiew-win-x64-0-16-0", Some(&dl)).unwrap();
        let target = PathBuf::from(plan.target_dir.clone().unwrap());
        assert_eq!(target, default_target_dir(&ctx.apps_root, "tabiew", "tabiew-win-x64-0-16-0"));
        assert!(plan
            .warnings
            .iter()
            .any(|text| text.contains("Официальный .exe-файл будет скопирован")));
        assert!(!plan.requires_risk_acceptance);

        let started = ctx.service.confirm(&plan.id, ConfirmOptions::default()).unwrap();
        assert_eq!(started.status, InstallStatus::Extracting);
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        assert!(done.detected.is_empty());
        let result = done.result.clone().unwrap();
        assert!(result.contains("Portable EXE скопирован"), "{result}");
        let installed_file = target.join("tw-x86_64-pc-windows-msvc.exe");
        assert_eq!(fs::read(&installed_file).unwrap(), b"MZ fake portable exe v1");
        assert_eq!(
            done.executable_path.as_deref(),
            Some(installed_file.display().to_string().as_str())
        );

        let installed = ctx.service.list_installed().unwrap();
        assert_eq!(installed.len(), 1);
        let app = &installed[0];
        assert_eq!(app.kind, "portable_exe");
        assert_eq!(app.uninstall_kind, "portable_dir");
        assert_eq!(app.install_dir.as_deref(), Some(target.display().to_string().as_str()));
        assert_eq!(app.executable_path.as_deref(), Some(installed_file.display().to_string().as_str()));
        assert_eq!(app.size_bytes, Some(b"MZ fake portable exe v1".len() as u64));
        assert!(ctx.launcher.calls().is_empty(), "Portable EXE не запускает установщик");

        // Запуск установленного Portable EXE из App Hub.
        ctx.service.launch_installed(&app.id).unwrap();
        let calls = ctx.launcher.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0.program, installed_file);
        assert_eq!(calls[0].0.args, "");
        assert!(!calls[0].1, "запуск без ожидания завершения приложения");

        // Обновление Portable EXE: замена файла в папке установки с сохранением записи.
        {
            let mut index = ctx.packages.write().unwrap();
            let mut updated = index.manifest.as_ref().unwrap().packages[0].clone();
            updated.version = "2.0.0".to_string();
            *index = PackageIndex::from_specs_for_test(vec![updated]);
        }
        let exe_v2 = ctx.root.join("tw-download-v2.exe");
        fs::write(&exe_v2, b"MZ fake portable exe v2!").unwrap();
        let sha_v2 = sha_of(&exe_v2);
        let dl2 = ctx.add_download(
            "tabiew-win-x64-0-16-0",
            &exe_v2,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha_v2),
        );
        let update_plan = ctx
            .service
            .prepare_update("tabiew-win-x64-0-16-0", Some(&dl2), &app.id)
            .unwrap();
        assert_eq!(update_plan.update_installed_id.as_deref(), Some(app.id.as_str()));
        let update_started = ctx
            .service
            .confirm(&update_plan.id, ConfirmOptions::default())
            .unwrap();
        assert_eq!(update_started.status, InstallStatus::Extracting);
        let update_done = wait_install(&ctx.service, &update_plan.id).await;
        assert_eq!(update_done.status, InstallStatus::Completed, "{:?}", update_done.error);
        assert!(update_done.result.clone().unwrap().contains("Portable EXE обновлён до версии 2.0.0"));
        assert_eq!(fs::read(&installed_file).unwrap(), b"MZ fake portable exe v2!");
        let installed = ctx.service.list_installed().unwrap();
        assert_eq!(installed.len(), 1);
        assert_eq!(installed[0].id, app.id);
        assert_eq!(installed[0].version, "2.0.0");

        // Удаление: папка установки удаляется только после явного подтверждения.
        assert!(ctx.service.uninstall_app(&app.id, false).is_err());
        assert!(target.is_dir());
        let message = ctx.service.uninstall_app(&app.id, true).unwrap();
        assert!(message.contains("удалена"), "{message}");
        assert!(!target.exists());
        assert!(ctx.service.list_installed().unwrap().is_empty());
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn portable_custom_target_dir_is_validated() {
        let mut pkg = package("keel", "keel-portable", PackageKind::PortableZip, "zip");
        pkg.executable = Some("App.exe".to_string());
        let ctx = TestContext::new("targets", vec![pkg]);
        let zip_path = ctx.root.join("keel.zip");
        let dl = portable_setup(&ctx, "keel-portable", &zip_path, &[("App.exe", b"MZ")]);
        let plan = ctx.service.prepare("keel-portable", Some(&dl)).unwrap();

        let try_target = |value: &str| {
            ctx.service.confirm(
                &plan.id,
                ConfirmOptions {
                    accept_risks: false,
                    accept_special: false,
                    target_dir: Some(value.to_string()),
                    backup_config: false,
                },
            )
        };

        let relative = try_target("apps\\custom").unwrap_err();
        assert!(relative.contains("абсолютным путём"), "{relative}");

        let parent = try_target(r"C:\Users\Nobody\..\evil").unwrap_err();
        assert!(parent.contains("«..»"), "{parent}");

        let system_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
        let system_target = PathBuf::from(&system_root).join("System32").join("AppHubTestTarget");
        let system = try_target(&system_target.display().to_string()).unwrap_err();
        assert!(system.contains("системный каталог"), "{system}");

        let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
        let outside = format!("{drive}\\apphub-outside-{}", std::process::id());
        let outside_error = try_target(&outside).unwrap_err();
        assert!(outside_error.contains("внутри папки приложений"), "{outside_error}");

        let non_empty = ctx.root.join("non-empty");
        fs::create_dir_all(&non_empty).unwrap();
        fs::write(non_empty.join("file.txt"), b"keep").unwrap();
        let error = try_target(&non_empty.display().to_string()).unwrap_err();
        assert!(error.contains("не пуста"), "{error}");

        let file_target = ctx.root.join("target-file");
        fs::write(&file_target, b"file").unwrap();
        let error = try_target(&file_target.display().to_string()).unwrap_err();
        assert!(error.contains("занят файлом"), "{error}");

        // После всех отказов план остаётся в ожидании подтверждения.
        assert_eq!(ctx.service.get(&plan.id).unwrap().unwrap().status, InstallStatus::Planned);

        // Пустая существующая папка в профиле допустима.
        let custom = ctx.root.join("custom-target");
        fs::create_dir_all(&custom).unwrap();
        let started = try_target(&custom.display().to_string()).unwrap();
        assert_eq!(started.status, InstallStatus::Extracting);
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        assert!(custom.join("App.exe").is_file());
        let installed = ctx.service.list_installed().unwrap();
        assert_eq!(installed[0].install_dir.as_deref(), Some(custom.display().to_string().as_str()));
        let message = ctx.service.uninstall_app(&installed[0].id, true).unwrap();
        assert!(message.contains("удалена"), "{message}");
        assert!(!custom.exists());
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn portable_archive_error_removes_target_and_marks_failed() {
        let mut pkg = package("keel", "keel-portable", PackageKind::PortableZip, "zip");
        pkg.executable = Some("App.exe".to_string());
        let ctx = TestContext::new("archive-fail", vec![pkg]);
        let zip_path = ctx.root.join("symlink.zip");
        write_symlink_zip(&zip_path);
        let sha = sha_of(&zip_path);
        let dl = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );
        let plan = ctx.service.prepare("keel-portable", Some(&dl)).unwrap();
        let target = PathBuf::from(plan.target_dir.clone().unwrap());
        ctx.service.confirm(&plan.id, ConfirmOptions::default()).unwrap();
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Failed);
        let error = done.error.clone().unwrap();
        assert!(error.contains("символическую ссылку"), "{error}");
        assert!(!target.exists(), "частично распакованная папка должна быть удалена");
        assert!(ctx.service.list_installed().unwrap().is_empty());
        assert!(ctx
            .journal_entries()
            .iter()
            .any(|entry| entry.kind == "install" && entry.title.starts_with("Ошибка установки:")));
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn portable_executable_detection_marks_unverified() {
        let mut pkg_a = package("keel", "pkg-a", PackageKind::PortableZip, "zip");
        pkg_a.executable = None;
        let mut pkg_b = package("rustwtm", "pkg-b", PackageKind::PortableZip, "zip");
        pkg_b.executable = Some("Other.exe".to_string());
        let ctx = TestContext::new("executable", vec![pkg_a, pkg_b]);

        let zip_a = ctx.root.join("a.zip");
        let dl_a = portable_setup(&ctx, "pkg-a", &zip_a, &[("App.exe", b"MZ")]);
        let plan_a = ctx.service.prepare("pkg-a", Some(&dl_a)).unwrap();
        ctx.service.confirm(&plan_a.id, ConfirmOptions::default()).unwrap();
        let done_a = wait_install(&ctx.service, &plan_a.id).await;
        assert_eq!(done_a.status, InstallStatus::CompletedUnverified);
        let result_a = done_a.result.clone().unwrap();
        assert!(result_a.contains("executable"), "{result_a}");
        assert_eq!(done_a.executable_path, None);

        let installed_a = ctx.service.list_installed().unwrap();
        assert_eq!(installed_a.len(), 1);
        assert_eq!(installed_a[0].executable_path, None);
        let launch_error = ctx.service.launch_installed(&installed_a[0].id).unwrap_err();
        assert!(launch_error.contains("не указан или не найден"), "{launch_error}");

        let zip_b = ctx.root.join("b.zip");
        let dl_b = portable_setup(&ctx, "pkg-b", &zip_b, &[("App.exe", b"MZ")]);
        let plan_b = ctx.service.prepare("pkg-b", Some(&dl_b)).unwrap();
        ctx.service.confirm(&plan_b.id, ConfirmOptions::default()).unwrap();
        let done_b = wait_install(&ctx.service, &plan_b.id).await;
        assert_eq!(done_b.status, InstallStatus::CompletedUnverified);
        let result_b = done_b.result.clone().unwrap();
        assert!(result_b.contains("Other.exe"), "{result_b}");
        assert_eq!(done_b.executable_path, None);
        let installed_b = ctx.service.list_installed().unwrap();
        assert_eq!(installed_b.len(), 2);
        assert_eq!(installed_b[0].executable_path, None);
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn exe_installer_detects_new_program_and_uninstalls() {
        let ctx = TestContext::with_inventory(
            "exe",
            vec![package("keel", "keel-exe", PackageKind::Exe, "exe")],
            vec![program(r"HKLM\64\SOFTWARE\Old", "OldApp")],
        );
        let installer = ctx.root.join("keel-setup.exe");
        fs::write(&installer, b"MZ fake installer").unwrap();
        let sha = sha_of(&installer);
        let dl = ctx.add_download(
            "keel-exe",
            &installer,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );
        let new_program = program(r"HKLM\64\SOFTWARE\NewApp", "NewApp");
        ctx.launcher.next_ok(0);
        ctx.launcher.add_on_launch(new_program.clone());

        let plan = ctx.service.prepare("keel-exe", Some(&dl)).unwrap();
        assert!(!plan.requires_risk_acceptance);
        assert!(!plan.requires_special_confirmation);
        assert_eq!(plan.target_dir, None);

        // Папка установки для EXE не принимается.
        let error = ctx
            .service
            .confirm(
                &plan.id,
                ConfirmOptions {
                    accept_risks: false,
                    accept_special: false,
                    target_dir: Some(ctx.root.display().to_string()),
                    backup_config: false,
                },
            )
            .unwrap_err();
        assert!(error.contains("только для Portable-пакетов"), "{error}");
        assert_eq!(ctx.launcher.calls().len(), 0);

        let started = ctx.service.confirm(&plan.id, ConfirmOptions::default()).unwrap();
        assert_eq!(started.status, InstallStatus::Launching);
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        assert_eq!(done.installer_exit_code, Some(0));
        assert_eq!(done.detected, vec![new_program.clone()]);
        let result = done.result.clone().unwrap();
        assert!(result.contains("новых программ: 1"), "{result}");
        assert!(result.contains("NewApp"), "{result}");

        let calls = ctx.launcher.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0.program, installer);
        assert_eq!(calls[0].0.args, "");
        assert!(calls[0].1, "ожидание завершения установщика");
        assert_eq!(calls[0].0.working_dir.as_deref(), Some(ctx.root.as_path()));

        let installed = ctx.service.list_installed().unwrap();
        assert_eq!(installed.len(), 1);
        let app = &installed[0];
        assert_eq!(app.uninstall_kind, "external");
        assert_eq!(app.title, "NewApp");
        assert_eq!(app.version, "1.2.3");
        assert_eq!(app.registry_key.as_deref(), Some(new_program.key.as_str()));
        assert_eq!(app.uninstall_string, new_program.uninstall_string);
        assert_eq!(app.install_dir, new_program.install_location);
        assert_eq!(app.publisher.as_deref(), Some("Test Publisher"));
        assert_eq!(app.size_bytes, Some(2048 * 1024));
        assert_eq!(app.executable_path, None);

        // Штатное удаление: запускается команда из реестра с параметрами.
        ctx.launcher.next_ok(0);
        let message = ctx.service.uninstall_app(&app.id, true).unwrap();
        assert!(message.contains("кодом 0"), "{message}");
        let calls = ctx.launcher.calls();
        assert_eq!(calls.len(), 2);
        assert_eq!(
            calls[1].0.program,
            PathBuf::from(r"C:\Program Files\TestApp\NewApp-unins.exe")
        );
        assert_eq!(calls[1].0.args, "/SILENT");
        assert!(calls[1].1);
        assert!(ctx.service.list_installed().unwrap().is_empty());
        assert!(ctx
            .journal_entries()
            .iter()
            .any(|entry| entry.kind == "install" && entry.title == "Удалено: NewApp"));
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn msi_installer_uses_msiexec_and_reports_reboot() {
        let ctx = TestContext::new(
            "msi",
            vec![package("keel", "keel-msi", PackageKind::Msi, "msi")],
        );
        let installer = ctx.root.join("keel-setup.msi");
        fs::write(&installer, b"fake msi").unwrap();
        let sha = sha_of(&installer);
        let dl = ctx.add_download(
            "keel-msi",
            &installer,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );
        ctx.launcher.next_ok(3010);
        ctx.launcher
            .add_on_launch(program(r"HKLM\64\SOFTWARE\KeelMsi", "KeelMsi"));

        let plan = ctx.service.prepare("keel-msi", Some(&dl)).unwrap();
        ctx.service.confirm(&plan.id, ConfirmOptions::default()).unwrap();
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        let result = done.result.clone().unwrap();
        assert!(result.contains("кодом 3010"), "{result}");
        assert!(result.contains("перезагрузка"), "{result}");

        let calls = ctx.launcher.calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0.program, PathBuf::from("msiexec.exe"));
        assert_eq!(calls[0].0.args, format!("/i \"{}\"", installer.display()));
        assert!(calls[0].1);
        assert_eq!(ctx.service.list_installed().unwrap().len(), 1);
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn installer_results_unverified_failed_and_cancelled() {
        let ctx = TestContext::new(
            "exe-results",
            vec![package("keel", "keel-exe", PackageKind::Exe, "exe")],
        );
        let installer = ctx.root.join("keel-setup.exe");
        fs::write(&installer, b"MZ fake installer").unwrap();
        let sha = sha_of(&installer);

        let start_plan = || {
            let dl = ctx.add_download(
                "keel-exe",
                &installer,
                DownloadStatus::Verified,
                SignatureStatus::Trusted,
                Some(&sha),
            );
            let plan = ctx.service.prepare("keel-exe", Some(&dl)).unwrap();
            ctx.service.confirm(&plan.id, ConfirmOptions::default()).unwrap();
            plan.id
        };

        // Код 0, но новых записей в реестре нет → успех не подтверждён.
        ctx.launcher.next_ok(0);
        let id = start_plan();
        let done = wait_install(&ctx.service, &id).await;
        assert_eq!(done.status, InstallStatus::CompletedUnverified);
        assert!(done.result.as_deref().unwrap().contains("не обнаружено"));
        assert!(done.detected.is_empty());
        assert!(ctx.service.list_installed().unwrap().is_empty());

        // Ненулевой код установщика → ошибка с расшифровкой.
        ctx.launcher.next_ok(1603);
        let id = start_plan();
        let done = wait_install(&ctx.service, &id).await;
        assert_eq!(done.status, InstallStatus::Failed);
        let error = done.error.clone().unwrap();
        assert!(error.contains("1603"), "{error}");
        assert!(error.contains("критическая ошибка"), "{error}");

        // Пользователь отменил установку (код 1223) → отмена, не ошибка.
        ctx.launcher.next_ok(1223);
        let id = start_plan();
        let done = wait_install(&ctx.service, &id).await;
        assert_eq!(done.status, InstallStatus::Cancelled);
        assert!(done.result.as_deref().unwrap().contains("отменена пользователем"));
        assert!(done.error.is_none());

        // UAC отменён при запуске (ошибка запуска с кодом 1223) → отмена.
        ctx.launcher
            .next_err("Запуск отменён пользователем (код 1223).");
        let id = start_plan();
        let done = wait_install(&ctx.service, &id).await;
        assert_eq!(done.status, InstallStatus::Cancelled);
        assert!(done.result.as_deref().unwrap().contains("1223"));

        // Ошибка запуска без отмены → ошибка.
        ctx.launcher.next_err("Не удалось запустить «Setup.exe» (ошибка Windows 2).");
        let id = start_plan();
        let done = wait_install(&ctx.service, &id).await;
        assert_eq!(done.status, InstallStatus::Failed);
        assert!(done.error.as_deref().unwrap().contains("Windows 2"));

        // Обычный успех после серии неудач работает.
        ctx.launcher.next_ok(0);
        ctx.launcher
            .add_on_launch(program(r"HKLM\64\SOFTWARE\Good", "GoodApp"));
        let id = start_plan();
        let done = wait_install(&ctx.service, &id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        assert_eq!(ctx.service.list_installed().unwrap().len(), 1);

        assert!(ctx.service.list().unwrap().len() >= 6);
        let errors = ctx
            .journal_entries()
            .iter()
            .filter(|entry| entry.kind == "install" && entry.title.starts_with("Ошибка установки:"))
            .count();
        assert!(errors >= 2, "ошибки установки попадают в журнал");
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn uninstall_external_failure_keeps_record() {
        let ctx = TestContext::new(
            "uninstall-fail",
            vec![package("keel", "keel-exe", PackageKind::Exe, "exe")],
        );
        let installer = ctx.root.join("keel-setup.exe");
        fs::write(&installer, b"MZ fake installer").unwrap();
        let sha = sha_of(&installer);
        let dl = ctx.add_download(
            "keel-exe",
            &installer,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );
        ctx.launcher.next_ok(0);
        ctx.launcher
            .add_on_launch(program(r"HKLM\64\SOFTWARE\FailUninstall", "FailUninstall"));
        let plan = ctx.service.prepare("keel-exe", Some(&dl)).unwrap();
        ctx.service.confirm(&plan.id, ConfirmOptions::default()).unwrap();
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        let installed = ctx.service.list_installed().unwrap();
        assert_eq!(installed.len(), 1);

        ctx.launcher.next_ok(5);
        let error = ctx.service.uninstall_app(&installed[0].id, true).unwrap_err();
        assert!(error.contains("кодом 5"), "{error}");
        assert!(error.contains("запись сохранена"), "{error}");
        assert_eq!(ctx.service.list_installed().unwrap().len(), 1);
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn confirm_guards_cancel_and_changed_file() {
        let mut pkg = package("keel", "keel-portable", PackageKind::PortableZip, "zip");
        pkg.executable = Some("App.exe".to_string());
        let ctx = TestContext::new("guards", vec![pkg]);
        let zip_path = ctx.root.join("keel.zip");
        let dl = portable_setup(&ctx, "keel-portable", &zip_path, &[("App.exe", b"MZ")]);

        // Отмена ещё не подтверждённого плана.
        let plan = ctx.service.prepare("keel-portable", Some(&dl)).unwrap();
        let cancelled = ctx.service.cancel(&plan.id).unwrap();
        assert_eq!(cancelled.status, InstallStatus::Cancelled);
        assert_eq!(cancelled.result.as_deref(), Some("План установки отменён до запуска."));
        assert!(cancelled.finished_at.is_some());
        assert!(ctx.service.cancel(&plan.id).is_err());
        assert!(ctx
            .service
            .confirm(&plan.id, ConfirmOptions::default())
            .unwrap_err()
            .contains("уже завершён или отменён"));
        assert!(ctx
            .journal_entries()
            .iter()
            .any(|entry| entry.kind == "install" && entry.title.starts_with("План установки отменён:")));

        // Файл изменился после подготовки плана — подтверждение отклоняется.
        let dl2 = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha_of(&zip_path)),
        );
        let plan2 = ctx.service.prepare("keel-portable", Some(&dl2)).unwrap();
        write_zip(&zip_path, &[("App.exe", b"CHANGED")]);
        let error = ctx
            .service
            .confirm(&plan2.id, ConfirmOptions::default())
            .unwrap_err();
        assert!(error.contains("изменился после подготовки плана"), "{error}");
        assert_eq!(ctx.service.get(&plan2.id).unwrap().unwrap().status, InstallStatus::Planned);
        ctx.service.cancel(&plan2.id).unwrap();

        // Неизвестный план.
        assert!(ctx
            .service
            .confirm("inst-missing", ConfirmOptions::default())
            .unwrap_err()
            .contains("не найден"));

        // Подтверждённый план нельзя подтвердить повторно или отменить.
        let sha = sha_of(&zip_path);
        let dl3 = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );
        let plan3 = ctx.service.prepare("keel-portable", Some(&dl3)).unwrap();
        ctx.service.confirm(&plan3.id, ConfirmOptions::default()).unwrap();
        let repeat = ctx
            .service
            .confirm(&plan3.id, ConfirmOptions::default())
            .unwrap_err();
        assert!(repeat.contains("уже"), "{repeat}");
        assert!(ctx.service.cancel(&plan3.id).unwrap_err().contains("уже"));
        let done = wait_install(&ctx.service, &plan3.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        let finished_again = ctx
            .service
            .confirm(&plan3.id, ConfirmOptions::default())
            .unwrap_err();
        assert!(finished_again.contains("уже завершён или отменён"));
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn unverified_download_requires_risk_acceptance() {
        let mut pkg = package("keel", "keel-portable", PackageKind::PortableZip, "zip");
        pkg.executable = Some("App.exe".to_string());
        let ctx = TestContext::new("risk", vec![pkg]);
        let zip_path = ctx.root.join("keel.zip");
        write_zip(&zip_path, &[("App.exe", b"MZ")]);
        let dl = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::UnverifiedChecksum,
            SignatureStatus::Unsigned,
            None,
        );
        let plan = ctx.service.prepare("keel-portable", Some(&dl)).unwrap();
        assert!(plan.requires_risk_acceptance);

        let refused = ctx
            .service
            .confirm(&plan.id, ConfirmOptions::default())
            .unwrap_err();
        assert!(refused.contains("подтвердить предупреждения"), "{refused}");
        assert_eq!(ctx.service.get(&plan.id).unwrap().unwrap().status, InstallStatus::Planned);

        ctx.service
            .confirm(
                &plan.id,
                ConfirmOptions {
                    accept_risks: true,
                    accept_special: false,
                    target_dir: None,
                    backup_config: false,
                },
            )
            .unwrap();
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Completed, "{:?}", done.error);
        assert!(!done.checksum_verified);
        ctx.cleanup();
    }

    #[test]
    fn recover_interrupted_marks_only_active_installs_failed() {
        let mut pkg = package("keel", "keel-portable", PackageKind::PortableZip, "zip");
        pkg.executable = Some("App.exe".to_string());
        let ctx = TestContext::new("recover", vec![pkg]);
        let zip_path = ctx.root.join("keel.zip");
        write_zip(&zip_path, &[("App.exe", b"MZ")]);
        let sha = sha_of(&zip_path);
        let dl = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );
        let active = ctx.service.prepare("keel-portable", Some(&dl)).unwrap();
        let planned = ctx.service.prepare("keel-portable", Some(&dl)).unwrap();
        {
            let db = ctx.db.lock().unwrap();
            db.conn()
                .execute(
                    "UPDATE installs SET status = 'extracting', started_at = '2026-12-27T10:01:00.000Z' WHERE id = ?1",
                    params![active.id],
                )
                .unwrap();
            assert_eq!(recover_interrupted_installs(db.conn()).unwrap(), 1);
            assert_eq!(recover_interrupted_installs(db.conn()).unwrap(), 0);
        }
        let recovered = ctx.service.get(&active.id).unwrap().unwrap();
        assert_eq!(recovered.status, InstallStatus::Failed);
        assert!(recovered.error.as_deref().unwrap().contains("прервана"));
        assert!(recovered.finished_at.is_some());
        assert!(recovered.result.is_none());
        let untouched = ctx.service.get(&planned.id).unwrap().unwrap();
        assert_eq!(untouched.status, InstallStatus::Planned);
        assert!(untouched.finished_at.is_none());
        assert!(ctx
            .journal_entries()
            .iter()
            .any(|entry| entry.kind == "install" && entry.title.contains("Прерваны незавершённые")));
        ctx.cleanup();
    }

    #[test]
    fn scan_system_programs_uses_inventory() {
        let ctx = TestContext::with_inventory(
            "scan",
            vec![package("keel", "keel-portable", PackageKind::PortableZip, "zip")],
            vec![program(r"HKLM\64\SOFTWARE\One", "One"), program(r"HKCU\32\Software\Two", "Two")],
        );
        let programs = ctx.service.scan_system_programs().unwrap();
        assert_eq!(programs.len(), 2);
        assert_eq!(programs[0].name, "One");
        assert_eq!(programs[1].name, "Two");
        ctx.cleanup();
    }

    #[test]
    fn exe_installer_is_not_launched_without_explicit_confirmation() {
        let ctx = TestContext::new(
            "no-launch-before-confirm",
            vec![package("keel", "keel-exe", PackageKind::Exe, "exe")],
        );
        let installer = ctx.root.join("keel-setup.exe");
        fs::write(&installer, b"MZ fake installer").unwrap();
        let sha = sha_of(&installer);
        // Неподписанный файл: план требует принятия рисков.
        let dl = ctx.add_download(
            "keel-exe",
            &installer,
            DownloadStatus::Verified,
            SignatureStatus::Unsigned,
            Some(&sha),
        );
        let plan = ctx.service.prepare("keel-exe", Some(&dl)).unwrap();
        assert!(plan.requires_risk_acceptance);
        // Один лишь план установщик не запускает.
        assert!(ctx.launcher.calls().is_empty(), "prepare не должен запускать установщик");

        // Подтверждение без принятия рисков отклоняется на бэкенде — запуска нет.
        let error = ctx
            .service
            .confirm(&plan.id, ConfirmOptions::default())
            .unwrap_err();
        assert!(error.contains("подтвердить предупреждения о рисках"), "{error}");
        assert!(ctx.launcher.calls().is_empty(), "отказ подтверждения не запускает установщик");
        assert_eq!(ctx.service.get(&plan.id).unwrap().unwrap().status, InstallStatus::Planned);

        // Отмена плана также не запускает установщик и не меняет систему.
        let cancelled = ctx.service.cancel(&plan.id).unwrap();
        assert_eq!(cancelled.status, InstallStatus::Cancelled);
        assert!(ctx.launcher.calls().is_empty(), "отменённый план не запускает установщик");
        assert!(ctx
            .journal_entries()
            .iter()
            .any(|entry| entry.kind == "install" && entry.title.starts_with("План установки отменён:")));
        ctx.cleanup();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn portable_update_without_executable_keeps_installed_version() {
        let mut pkg = package("keel", "keel-portable", PackageKind::PortableZip, "zip");
        pkg.executable = None;
        pkg.version = "2.0.0".to_string();
        let ctx = TestContext::new("update-no-exe", vec![pkg]);

        let old_dir = ctx.apps_root.join("keel").join("keel-portable");
        fs::create_dir_all(&old_dir).unwrap();
        fs::write(old_dir.join("App.exe"), b"old version").unwrap();
        fs::write(old_dir.join("settings.txt"), b"user data").unwrap();
        {
            let db = ctx.db.lock().unwrap();
            db.conn()
                .execute(
                    "INSERT INTO installed_apps (id, app_id, package_id, install_id, title, version, kind, \
                     install_dir, executable_path, uninstall_kind, registry_key, uninstall_string, publisher, \
                     size_bytes, installed_at, status) \
                     VALUES ('inst-old', 'keel', 'keel-portable', 'inst-seed', 'Приложение keel', '1.0.0', \
                     'portable_zip', ?1, ?2, 'portable_dir', NULL, NULL, NULL, 10, '2026-12-27T10:00:00Z', 'installed')",
                    params![
                        old_dir.display().to_string(),
                        old_dir.join("App.exe").display().to_string()
                    ],
                )
                .unwrap();
        }
        let zip_path = ctx.root.join("update-2.0.0.zip");
        write_zip(&zip_path, &[("App.exe", b"new version"), ("data/default.txt", b"new")]);
        let sha = sha_of(&zip_path);
        let dl = ctx.add_download(
            "keel-portable",
            &zip_path,
            DownloadStatus::Verified,
            SignatureStatus::Trusted,
            Some(&sha),
        );

        let plan = ctx
            .service
            .prepare_update("keel-portable", Some(&dl), "inst-old")
            .unwrap();
        assert_eq!(plan.update_installed_id.as_deref(), Some("inst-old"));
        assert_eq!(plan.target_dir.as_deref(), Some(old_dir.display().to_string().as_str()));
        assert!(plan
            .warnings
            .iter()
            .any(|warning| warning.contains("Обновление установленной программы")));

        // Пользовательскую папку/файл при обновлении не указываем.
        let custom = ctx.service.confirm(
            &plan.id,
            ConfirmOptions {
                accept_risks: false,
                accept_special: false,
                target_dir: Some(ctx.root.display().to_string()),
                backup_config: false,
            },
        );
        assert!(custom.unwrap_err().contains("не меняется"));

        ctx.service.confirm(&plan.id, ConfirmOptions::default()).unwrap();
        let done = wait_install(&ctx.service, &plan.id).await;
        assert_eq!(done.status, InstallStatus::Failed);
        let error = done.error.clone().unwrap();
        assert!(error.contains("не указан файл запуска"), "{error}");
        assert!(error.contains("установленная версия сохранена"), "{error}");

        // Старая версия и данные пользователя не изменены; временных папок не осталось.
        assert_eq!(fs::read(old_dir.join("App.exe")).unwrap(), b"old version");
        assert_eq!(fs::read(old_dir.join("settings.txt")).unwrap(), b"user data");
        let installed = ctx.service.list_installed().unwrap();
        assert_eq!(installed.len(), 1);
        assert_eq!(installed[0].version, "1.0.0");
        assert_eq!(installed[0].status, "installed");
        let leftovers: Vec<String> = fs::read_dir(old_dir.parent().unwrap())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        assert!(
            leftovers.iter().all(|name| !name.contains(".update-") && !name.contains(".old-")),
            "{leftovers:?}"
        );
        assert!(ctx
            .journal_entries()
            .iter()
            .any(|entry| entry.kind == "install" && entry.title.starts_with("Ошибка обновления:")));
        ctx.cleanup();
    }
}

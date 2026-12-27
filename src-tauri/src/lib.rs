//! App Hub — локальный каталог и менеджер Windows-приложений.
//!
//! Этап 4: к ядру каталога (SQLite, поиск, совместимость, журнал) и безопасной
//! загрузке пакетов добавлены установка после явного подтверждения (Portable ZIP,
//! EXE, MSI), инвентаризация (реестр установленных через App Hub + чтение
//! списка программ Windows из реестра), запуск установленных Portable-программ
//! и штатное удаление. Обновления и пакетные операции — Этап 5.

pub mod app_update;
pub mod catalog;
pub mod clock;
pub mod commands;
pub mod downloads;
pub mod installs;
pub mod journal;
pub mod packages;
pub mod queue;
pub mod settings;
pub mod storage;
pub mod system;
pub mod updates;

use catalog::compat::CompatTarget;
use commands::AppState;
use downloads::manager::{DownloadLimits, DownloadService, TauriNotifier};
use downloads::transport::ReqwestTransport;
use downloads::SystemVerifier;
use installs::archive::ExtractLimits;
use installs::inventory::RegistryInventory;
use installs::launcher::ShellLauncher;
use installs::manager::{
    apps_root_for_app, recover_interrupted_installs, InstallService, TauriInstallNotifier,
};
use queue::{recover_interrupted_queue, QueueService, TauriQueueNotifier};
use std::sync::{Arc, Mutex, RwLock};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // База открывается и мигрирует до первого вызова команд; если
            // файл базы повреждён или создан более новой версией, приложение
            // не стартует с неясным состоянием, а сообщает об ошибке.
            let db_path = storage::db_path_for_app(app.handle()).map_err(std::io::Error::other)?;
            let database = storage::Database::open(&db_path).map_err(std::io::Error::other)?;
            let db = Arc::new(Mutex::new(database));

            // Незавершённые загрузки и операции установки прошлого запуска помечаем.
            {
                let guard = db
                    .lock()
                    .map_err(|_| std::io::Error::other("База данных занята при запуске."))?;
                downloads::manager::recover_interrupted(guard.conn())
                    .map_err(std::io::Error::other)?;
                recover_interrupted_installs(guard.conn()).map_err(std::io::Error::other)?;
                recover_interrupted_queue(guard.conn()).map_err(std::io::Error::other)?;
            }

            let system = system::collect();
            let package_index = Arc::new(RwLock::new(packages::load_index(app.handle())));
            let transport =
                Arc::new(ReqwestTransport::new().map_err(std::io::Error::other)?);
            let download_transport: Arc<dyn downloads::transport::Transport> = transport.clone();
            let download_dir = downloads::manager::download_dir_for_app(app.handle())
                .map_err(std::io::Error::other)?;
            let notifier = Arc::new(TauriNotifier::new(app.handle().clone()));
            let downloads = Arc::new(DownloadService::new(
                download_transport,
                package_index.clone(),
                db.clone(),
                download_dir,
                DownloadLimits::default(),
                notifier,
                Arc::new(SystemVerifier),
            ));

            let apps_root = apps_root_for_app(app.handle()).map_err(std::io::Error::other)?;
            let installs = Arc::new(InstallService::new(
                db.clone(),
                package_index.clone(),
                apps_root,
                ExtractLimits::default(),
                Arc::new(ShellLauncher),
                Arc::new(RegistryInventory),
                Arc::new(TauriInstallNotifier::new(app.handle().clone())),
            ));
            let queue = Arc::new(QueueService::new(
                db.clone(),
                package_index.clone(),
                downloads.clone(),
                installs.clone(),
                CompatTarget::from_system(&system),
                Arc::new(TauriQueueNotifier::new(app.handle().clone())),
            ));

            app.manage(AppState {
                db,
                system,
                packages: package_index,
                downloads,
                installs,
                queue,
                app_update_transport: transport,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_catalog_meta,
            commands::reload_catalog,
            commands::get_overview,
            commands::search_catalog,
            commands::get_app,
            commands::get_settings,
            commands::save_settings,
            commands::get_system_info,
            commands::get_journal,
            commands::add_journal_entry,
            commands::clear_journal,
            commands::list_packages,
            commands::get_package_index_info,
            commands::list_downloads,
            commands::start_download,
            commands::cancel_download,
            commands::retry_download,
            commands::prepare_install,
            commands::confirm_install,
            commands::cancel_install,
            commands::list_installs,
            commands::list_installed_apps,
            commands::scan_system_programs,
            commands::launch_installed,
            commands::uninstall_app,
            commands::check_updates,
            commands::get_queue,
            commands::add_queue_item,
            commands::remove_queue_item,
            commands::clear_queue_finished,
            commands::confirm_queue,
            commands::cancel_queue,
            commands::check_app_update,
            commands::open_external_url
        ])
        .run(tauri::generate_context!())
        .expect("Не удалось запустить App Hub");
}

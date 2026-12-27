//! Установка, инвентаризация и удаление (Этап 4).
//!
//! - [`archive`] — безопасная распаковка Portable ZIP;
//! - [`launcher`] — запуск установщиков/деинсталляторов/приложений (ShellExecuteEx);
//! - [`inventory`] — чтение списка установленных программ из реестра Windows;
//! - [`manager`] — план установки, подтверждение, выполнение, реестр App Hub, удаление.

pub mod archive;
pub mod inventory;
pub mod launcher;
pub mod manager;

pub use archive::{extract_zip_safely, ExtractLimits, ExtractSummary};
pub use inventory::{RegistryInventory, SystemInventory, SystemProgram};
pub use launcher::{LaunchOutcome, LaunchSpec, ProcessLauncher, ShellLauncher};
pub use manager::{
    apps_root_for_app, recover_interrupted_installs, ConfirmOptions, InstallNotifier,
    InstallService, InstallStatus, InstallTask, InstalledApp, TauriInstallNotifier, EVENT_NAME,
};

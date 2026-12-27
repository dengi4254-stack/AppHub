//! Безопасная загрузка пакетов (Этап 3).
//!
//! Подмодули:
//! - [`policy`] — HTTPS, белый список доменов, проверка каждого редиректа;
//! - [`transport`] — HTTP-клиент (`reqwest`) и абстракция для тестов;
//! - [`github`] — разрешение файла релиза через официальный API GitHub;
//! - [`integrity`] — SHA-256 и подпись Authenticode (WinVerifyTrust);
//! - [`manager`] — конечный автомат загрузки, SQLite-журнал задач, события UI.

pub mod github;
pub mod integrity;
pub mod manager;
pub mod policy;
pub mod transport;

pub use integrity::{SignatureStatus, SignatureVerifier, SystemVerifier};
pub use manager::{
    DownloadLimits, DownloadNotifier, DownloadService, DownloadStatus, DownloadTask, EVENT_NAME,
};

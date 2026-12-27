//! Проверка обновлений (Этап 5).
//!
//! Сравнение версий выполняется только при надёжном разборе обеих строк:
//! числовые сегменты `1.2.3`, необязательный префикс `v`, суффикс
//! предварительной версии `-beta.1` и метаданные сборки `+build`. Любая
//! неоднозначная строка (`latest`, `nightly`, `1.2-beta+?`) даёт `Unknown`,
//! а не догадку. Пакет для установленной программы подбирается по `app_id` и
//! типу пакета; при нескольких равноправных кандидатах обновление не
//! предлагается. Сеть не используется: сравнение идёт с локальным индексом
//! пакетов (`catalog/packages.json`).

use crate::catalog::compat::{CompatibilityInfo, CompatibilityStatus, CompatTarget};
use crate::catalog::repository;
use crate::clock;
use crate::installs::manager::{self as installs_manager, InstalledApp};
use crate::journal;
use crate::packages::{PackageIndex, PackageKind, PackageSpec};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::path::Path;

pub const FLAG_SHELL: &str = "review_possible_shell_or_desktop_change";
pub const FLAG_ADMIN: &str = "review_possible_admin_or_service";

/// Разобранная версия для детерминированного сравнения.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionKey {
    /// До четырёх числовых сегментов, дополненных нулями.
    core: [u64; 4],
    /// Идентификаторы предварительной версии (`beta`, `rc`, `1`, …).
    pre: Vec<String>,
}

impl VersionKey {
    pub fn parse(input: &str) -> Option<Self> {
        let trimmed = input.trim();
        if trimmed.is_empty() || trimmed.chars().count() > 80 {
            return None;
        }
        let trimmed = trimmed
            .strip_prefix('v')
            .or_else(|| trimmed.strip_prefix('V'))
            .unwrap_or(trimmed);
        if trimmed.is_empty() {
            return None;
        }
        let without_build = match trimmed.split_once('+') {
            Some((main, build)) => {
                if build.is_empty()
                    || !build
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
                {
                    return None;
                }
                main
            }
            None => trimmed,
        };
        let (core_text, pre_text) = match without_build.split_once('-') {
            Some((main, pre)) => (main, Some(pre)),
            None => (without_build, None),
        };
        if core_text.is_empty() {
            return None;
        }
        let segments: Vec<&str> = core_text.split('.').collect();
        if segments.is_empty() || segments.len() > 4 {
            return None;
        }
        let mut core = [0u64; 4];
        for (index, segment) in segments.iter().enumerate() {
            if segment.is_empty()
                || !segment.chars().all(|c| c.is_ascii_digit())
                || segment.len() > 18
            {
                return None;
            }
            core[index] = segment.parse::<u64>().ok()?;
        }
        let pre = match pre_text {
            None => Vec::new(),
            Some(pre) => {
                if pre.is_empty() {
                    return None;
                }
                let mut identifiers = Vec::new();
                for identifier in pre.split('.') {
                    if identifier.is_empty()
                        || !identifier
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-')
                    {
                        return None;
                    }
                    identifiers.push(identifier.to_string());
                }
                identifiers
            }
        };
        Some(VersionKey { core, pre })
    }
}

fn compare_prerelease(left: &[String], right: &[String]) -> Ordering {
    match (left.is_empty(), right.is_empty()) {
        (true, true) => return Ordering::Equal,
        // Версия без суффикса считается более новой, чем предварительная.
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        (false, false) => {}
    }
    for (a, b) in left.iter().zip(right.iter()) {
        let a_num = a.chars().all(|c| c.is_ascii_digit());
        let b_num = b.chars().all(|c| c.is_ascii_digit());
        let ordering = match (a_num, b_num) {
            (true, true) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => a.cmp(b),
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}

/// Сравнивает две версии. `None` — хотя бы одна строка не распознана надёжно.
pub fn compare_versions(left: &str, right: &str) -> Option<Ordering> {
    let a = VersionKey::parse(left)?;
    let b = VersionKey::parse(right)?;
    Some(
        a.core
            .cmp(&b.core)
            .then_with(|| compare_prerelease(&a.pre, &b.pre)),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateStatus {
    /// В индексе есть пакет с более новой версией; можно добавить в очередь.
    UpdateAvailable,
    /// Версии совпадают.
    UpToDate,
    /// Установленная версия новее пакета в индексе.
    InstalledNewer,
    /// Версии нельзя надёжно сравнить или пакет нельзя выбрать однозначно.
    Unknown,
    /// В индексе нет пакета для установленной программы.
    NoPackage,
    /// Обновление заблокировано (несовместимость, отсутствие записи каталога, нет папки).
    Blocked,
}

impl UpdateStatus {
    pub fn code(self) -> &'static str {
        match self {
            UpdateStatus::UpdateAvailable => "update_available",
            UpdateStatus::UpToDate => "up_to_date",
            UpdateStatus::InstalledNewer => "installed_newer",
            UpdateStatus::Unknown => "unknown",
            UpdateStatus::NoPackage => "no_package",
            UpdateStatus::Blocked => "blocked",
        }
    }
}

/// Результат проверки обновления для одной установленной через App Hub программы.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCandidate {
    pub installed_id: String,
    pub app_id: String,
    pub title: String,
    pub installed_version: String,
    pub installed_kind: String,
    pub uninstall_kind: String,
    pub install_dir: Option<String>,
    pub status: UpdateStatus,
    /// Пояснение статуса (почему обновление не предложено или заблокировано).
    pub note: Option<String>,
    pub available_version: Option<String>,
    pub package_id: Option<String>,
    pub package_kind: Option<String>,
    pub size_bytes: Option<u64>,
    pub source_page_url: Option<String>,
    pub compatibility: Option<CompatibilityInfo>,
    pub release_notes: Option<String>,
    pub license: Option<String>,
    pub license_warning: Option<String>,
    /// Эвристики каталога, требующие отдельного подтверждения при установке/обновлении.
    pub special_flags: Vec<String>,
    pub warnings: Vec<String>,
    pub config_paths: Vec<String>,
    pub can_queue: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatesReport {
    pub checked_at: String,
    pub total_installed: u32,
    pub available: u32,
    pub items: Vec<UpdateCandidate>,
    pub notes: Vec<String>,
}

fn license_value(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("unknown") {
        return None;
    }
    Some(trimmed.to_string())
}

fn is_missing_install(app: &InstalledApp) -> bool {
    app.uninstall_kind == "portable_dir"
        && app
            .install_dir
            .as_deref()
            .map(|dir| !Path::new(dir).is_dir())
            .unwrap_or(true)
}

fn pick_package<'a>(
    installed: &InstalledApp,
    packages: &'a [PackageSpec],
) -> Result<&'a PackageSpec, UpdateStatus> {
    let candidates: Vec<&PackageSpec> = packages
        .iter()
        .filter(|pkg| pkg.app_id == installed.app_id && pkg.kind.code() == installed.kind)
        .collect();
    if candidates.is_empty() {
        return Err(UpdateStatus::NoPackage);
    }
    if let Some(same) = candidates.iter().find(|pkg| pkg.id == installed.package_id) {
        return Ok(*same);
    }
    if candidates.len() == 1 {
        return Ok(candidates[0]);
    }
    Err(UpdateStatus::Unknown)
}

/// Проверяет обновления для всех установленных через App Hub программ по
/// локальному индексу пакетов. Ничего не запускает и не скачивает.
pub fn check_updates(
    conn: &Connection,
    packages: &PackageIndex,
    target: &CompatTarget,
) -> Result<UpdatesReport, String> {
    let installed = installs_manager::list_installed_apps(conn)?;
    let mut items: Vec<UpdateCandidate> = Vec::with_capacity(installed.len());
    for app in &installed {
        items.push(evaluate_candidate(conn, app, packages, target)?);
    }
    items.sort_by(|a, b| {
        let rank = |status: UpdateStatus| match status {
            UpdateStatus::UpdateAvailable => 0,
            UpdateStatus::Blocked => 1,
            UpdateStatus::Unknown => 2,
            UpdateStatus::NoPackage => 3,
            UpdateStatus::InstalledNewer => 4,
            UpdateStatus::UpToDate => 5,
        };
        rank(a.status)
            .cmp(&rank(b.status))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            .then_with(|| a.installed_id.cmp(&b.installed_id))
    });
    let available = items
        .iter()
        .filter(|item| item.status == UpdateStatus::UpdateAvailable)
        .count() as u32;
    Ok(UpdatesReport {
        checked_at: clock::now_iso(),
        total_installed: items.len() as u32,
        available,
        items,
        notes: vec![
            "Проверка идёт по локальному индексу пакетов (catalog/packages.json); сеть не используется."
                .to_string(),
            "Сравниваются только надёжно распознанные версии; при неоднозначности статус «не удалось сравнить»."
                .to_string(),
        ],
    })
}

fn evaluate_candidate(
    conn: &Connection,
    installed: &InstalledApp,
    packages: &PackageIndex,
    target: &CompatTarget,
) -> Result<UpdateCandidate, String> {
    let catalog = repository::get_app(conn, &installed.app_id, target)?;
    let compatibility = catalog.as_ref().map(|item| item.compatibility.clone());
    let catalog_app = catalog.as_ref().map(|item| &item.app);

    let mut candidate = UpdateCandidate {
        installed_id: installed.id.clone(),
        app_id: installed.app_id.clone(),
        title: installed.title.clone(),
        installed_version: installed.version.clone(),
        installed_kind: installed.kind.clone(),
        uninstall_kind: installed.uninstall_kind.clone(),
        install_dir: installed.install_dir.clone(),
        status: UpdateStatus::Unknown,
        note: None,
        available_version: None,
        package_id: None,
        package_kind: None,
        size_bytes: None,
        source_page_url: None,
        compatibility,
        release_notes: None,
        license: None,
        license_warning: None,
        special_flags: Vec::new(),
        warnings: Vec::new(),
        config_paths: Vec::new(),
        can_queue: false,
    };

    if is_missing_install(installed) {
        candidate.status = UpdateStatus::Blocked;
        candidate.note = Some(
            "Папка установки Portable-приложения не найдена — обновление недоступно. Удалите запись и установите приложение заново."
                .to_string(),
        );
        return Ok(candidate);
    }

    let package = match pick_package(installed, packages.packages()) {
        Ok(package) => package,
        Err(UpdateStatus::NoPackage) => {
            candidate.status = UpdateStatus::NoPackage;
            candidate.note = Some(
                "В индексе пакетов нет описания для этого приложения и типа пакета."
                    .to_string(),
            );
            return Ok(candidate);
        }
        Err(_) => {
            candidate.status = UpdateStatus::Unknown;
            candidate.note = Some(
                "В индексе несколько пакетов одного типа для этого приложения — нельзя надёжно выбрать пакет обновления."
                    .to_string(),
            );
            return Ok(candidate);
        }
    };

    candidate.available_version = Some(package.version.clone());
    candidate.package_id = Some(package.id.clone());
    candidate.package_kind = Some(package.kind.code().to_string());
    candidate.size_bytes = package.size_bytes;
    candidate.source_page_url = Some(package.source.source_page_url());
    candidate.release_notes = package
        .release_notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    candidate.license = package
        .license
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    candidate.config_paths = package.config_paths.clone();

    let Some(app) = catalog_app else {
        candidate.status = UpdateStatus::Blocked;
        candidate.note = Some(
            "Приложение не найдено в каталоге — совместимость не проверена, обновление заблокировано."
                .to_string(),
        );
        return Ok(candidate);
    };

    if let Some(compat) = &candidate.compatibility {
        if compat.status == CompatibilityStatus::Incompatible {
            candidate.status = UpdateStatus::Blocked;
            candidate.note = Some(
                "По данным каталога приложение несовместимо с текущей системой — обновление заблокировано."
                    .to_string(),
            );
            return Ok(candidate);
        }
    }

    for flag in &app.review_flags {
        if flag == FLAG_SHELL || flag == FLAG_ADMIN {
            candidate.special_flags.push(flag.clone());
        }
    }
    if candidate.special_flags.iter().any(|f| f == FLAG_SHELL) {
        candidate.warnings.push(
            "Каталог отмечает: возможно изменение оболочки или рабочего стола (эвристика каталога) — при установке потребуется отдельное подтверждение."
                .to_string(),
        );
    }
    if candidate.special_flags.iter().any(|f| f == FLAG_ADMIN) {
        candidate.warnings.push(
            "Каталог отмечает: возможны права администратора или служба (эвристика каталога) — при установке потребуется отдельное подтверждение."
                .to_string(),
        );
    }

    match compare_versions(&installed.version, &package.version) {
        None => {
            candidate.status = UpdateStatus::Unknown;
            candidate.note = Some(format!(
                "Не удалось надёжно сравнить версии «{}» и «{}» — обновление не предлагается.",
                installed.version, package.version
            ));
            return Ok(candidate);
        }
        Some(Ordering::Equal) => {
            candidate.status = UpdateStatus::UpToDate;
            candidate.note = Some("Установлена версия из индекса пакетов.".to_string());
            return Ok(candidate);
        }
        Some(Ordering::Greater) => {
            candidate.status = UpdateStatus::InstalledNewer;
            candidate.note = Some(
                "Установленная версия новее версии в индексе пакетов — обновление не требуется."
                    .to_string(),
            );
            return Ok(candidate);
        }
        Some(Ordering::Less) => {}
    }

    candidate.status = UpdateStatus::UpdateAvailable;
    candidate.can_queue = true;
    if package.kind == PackageKind::PortableZip
        && package
            .executable
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .is_none()
    {
        candidate.warnings.push(
            "В описании пакета не указан файл запуска (executable) — после обновления запуск из App Hub будет недоступен, успех не подтвердится."
                .to_string(),
        );
    }
    if let (Some(package_license), Some(catalog_license)) = (
        package.license.as_deref().and_then(license_value),
        license_value(&app.license),
    ) {
        if !package_license.eq_ignore_ascii_case(&catalog_license) {
            let warning = format!(
                "Лицензия пакета «{}» отличается от указанной в каталоге «{}» — проверьте перед обновлением.",
                package_license, catalog_license
            );
            candidate.license_warning = Some(warning.clone());
            candidate.warnings.push(warning);
        }
    }
    Ok(candidate)
}

/// Пишет событие о результате проверки обновлений в журнал (без спама при
/// каждом открытии страницы — вызывается командой по явному запросу).
pub fn log_update_check(conn: &Connection, report: &UpdatesReport) -> Result<(), String> {
    journal::add(
        conn,
        "update",
        "Проверка обновлений",
        &format!(
            "Установлено через App Hub: {} · доступно обновлений: {}. Сравнение с локальным индексом пакетов, без сети.",
            report.total_installed, report.available
        ),
    )
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::repository;
    use crate::packages::{PackageArchitecture, PackageIndex, PackageSource};
    use crate::storage::Database;
    use rusqlite::params;
    use std::fs;

    fn pkg(app_id: &str, id: &str, kind: PackageKind, version: &str) -> PackageSpec {
        PackageSpec {
            id: id.to_string(),
            app_id: app_id.to_string(),
            title: format!("Пакет {id}"),
            kind,
            architecture: PackageArchitecture::X64,
            version: version.to_string(),
            source: PackageSource::Direct {
                url: format!("https://downloads.example.org/{id}.zip"),
                hosts: vec!["downloads.example.org".to_string()],
            },
            size_bytes: Some(1024),
            sha256: None,
            executable: None,
            release_notes: None,
            license: None,
            config_paths: Vec::new(),
            notes: String::new(),
        }
    }

    fn test_target() -> CompatTarget {
        CompatTarget {
            family: Some("windows10".to_string()),
            build: Some(19045),
            architecture: Some("x64".to_string()),
            display: "Windows 10 · сборка 19045 · x64".to_string(),
        }
    }

    fn seeded_db() -> (Database, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "apphub-updates-test-{}-{}",
            std::process::id(),
            clock::now_unix_millis()
        ));
        fs::create_dir_all(&dir).unwrap();
        let mut db = Database::open_in_memory().unwrap();
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("catalog")
            .join("apps.json");
        repository::sync_manifest(db.conn_mut(), &manifest).unwrap();
        (db, dir)
    }

    fn insert_installed(
        conn: &Connection,
        id: &str,
        app_id: &str,
        package_id: &str,
        version: &str,
        kind: &str,
        install_dir: Option<&str>,
    ) {
        conn.execute(
            "INSERT INTO installed_apps (id, app_id, package_id, install_id, title, version, kind, \
             install_dir, executable_path, uninstall_kind, registry_key, uninstall_string, publisher, \
             size_bytes, installed_at, status) \
             VALUES (?1, ?2, ?3, 'inst-test', ?4, ?5, ?6, ?7, NULL, 'portable_dir', NULL, NULL, NULL, \
             1024, '2026-12-27T10:00:00Z', 'installed')",
            params![id, app_id, package_id, format!("Приложение {app_id}"), version, kind, install_dir],
        )
        .unwrap();
    }

    #[test]
    fn compares_versions_deterministically_and_rejects_ambiguous() {
        let cases = [
            ("1.2.3", "1.2.2", Ordering::Greater),
            ("1.2.10", "1.2.9", Ordering::Greater),
            ("v2.0.0", "1.9.9", Ordering::Greater),
            ("1.2", "1.2.0", Ordering::Equal),
            ("1.2.3+build.5", "1.2.3+other", Ordering::Equal),
            ("1.2.3", "1.2.3-beta", Ordering::Greater),
            ("1.2.3-beta", "1.2.3-alpha", Ordering::Greater),
            ("1.2.3-beta.2", "1.2.3-beta.10", Ordering::Less),
            ("1.2.3-beta.1", "1.2.3-beta", Ordering::Greater),
            ("0.0.0-preview", "0.0.0-alpha", Ordering::Greater),
            ("1.2.3.4", "1.2.3.3", Ordering::Greater),
        ];
        for (a, b, expected) in cases {
            assert_eq!(compare_versions(a, b), Some(expected), "{a} vs {b}");
        }
        for (a, b) in [
            ("latest", "1.0.0"),
            ("1.0.0", "nightly"),
            ("", "1.0.0"),
            ("1.2.3.4.5", "1.0.0"),
            ("1.2.x", "1.2.3"),
            ("1.2.3-", "1.2.3"),
            ("1.2.3+", "1.2.3"),
            ("1.2.3-beta+bad build", "1.2.3"),
        ] {
            assert_eq!(compare_versions(a, b), None, "{a} vs {b}");
        }
    }

    #[test]
    fn reports_updates_statuses_and_blocks_incompatible() {
        let (db, dir) = seeded_db();
        let conn = db.conn();
        let installed_dir = dir.join("keel");
        fs::create_dir_all(&installed_dir).unwrap();

        let mut available = pkg("keel", "keel-portable", PackageKind::PortableZip, "2.0.0");
        available.title = "Keel Portable".to_string();
        available.executable = Some("Keel.exe".to_string());
        available.release_notes = Some("Что нового: ускорен поиск.".to_string());
        available.license = Some("GPL-3.0-only".to_string());
        available.config_paths = vec!["data".to_string()];
        available.notes = "Тестовый пакет".to_string();

        let packages = PackageIndex::from_specs_for_test(vec![
            available,
            pkg("rustwtm", "rustwtm-portable", PackageKind::PortableZip, "1.0.0"),
            pkg("winrust", "winrust-portable", PackageKind::PortableZip, "2.9.0"),
            pkg("zoxide", "zoxide-portable", PackageKind::PortableZip, "1.0.0"),
            pkg("rexplorer", "rexplorer-portable", PackageKind::PortableZip, "2.0.0"),
            pkg("filesmate", "filesmate-a", PackageKind::PortableZip, "2.0.0"),
            pkg("filesmate", "filesmate-b", PackageKind::PortableZip, "2.0.0"),
            pkg("no-such-app", "missing-app-package", PackageKind::PortableZip, "2.0.0"),
        ]);

        insert_installed(
            conn,
            "inst-keel",
            "keel",
            "keel-portable",
            "1.0.0",
            "portable_zip",
            Some(&installed_dir.display().to_string()),
        );
        insert_installed(
            conn,
            "inst-keel-missing",
            "keel",
            "keel-portable",
            "0.9.0",
            "portable_zip",
            Some(&dir.join("gone").display().to_string()),
        );
        insert_installed(
            conn,
            "inst-rustwtm",
            "rustwtm",
            "rustwtm-portable",
            "1.0.0",
            "portable_zip",
            Some(&installed_dir.display().to_string()),
        );
        insert_installed(
            conn,
            "inst-winrust",
            "winrust",
            "winrust-portable",
            "3.0.0",
            "portable_zip",
            Some(&installed_dir.display().to_string()),
        );
        insert_installed(
            conn,
            "inst-zoxide",
            "zoxide",
            "zoxide-portable",
            "nightly",
            "portable_zip",
            Some(&installed_dir.display().to_string()),
        );
        insert_installed(
            conn,
            "inst-teka",
            "teka",
            "teka-setup",
            "1.0.0",
            "exe",
            Some(&installed_dir.display().to_string()),
        );
        insert_installed(
            conn,
            "inst-rexplorer",
            "rexplorer",
            "rexplorer-portable",
            "1.0.0",
            "portable_zip",
            Some(&installed_dir.display().to_string()),
        );
        insert_installed(
            conn,
            "inst-filesmate",
            "filesmate",
            "filesmate-old",
            "1.0.0",
            "portable_zip",
            Some(&installed_dir.display().to_string()),
        );
        insert_installed(
            conn,
            "inst-missing-app",
            "no-such-app",
            "missing-app-package",
            "1.0.0",
            "portable_zip",
            Some(&installed_dir.display().to_string()),
        );

        let report = check_updates(conn, &packages, &test_target()).unwrap();
        assert_eq!(report.total_installed, 9);
        assert_eq!(report.available, 1);
        let by_id = |id: &str| report.items.iter().find(|i| i.installed_id == id).unwrap();
        let keel = by_id("inst-keel");
        assert_eq!(keel.status, UpdateStatus::UpdateAvailable);
        assert!(keel.can_queue);
        assert_eq!(keel.available_version.as_deref(), Some("2.0.0"));
        assert_eq!(keel.package_id.as_deref(), Some("keel-portable"));
        assert_eq!(keel.release_notes.as_deref(), Some("Что нового: ускорен поиск."));
        assert_eq!(keel.config_paths, vec!["data".to_string()]);
        let license_warning = keel.license_warning.clone().unwrap();
        assert!(license_warning.contains("GPL-3.0-only"), "{license_warning}");
        assert!(keel.compatibility.is_some());

        assert_eq!(by_id("inst-keel-missing").status, UpdateStatus::Blocked);
        assert_eq!(by_id("inst-rustwtm").status, UpdateStatus::UpToDate);
        assert_eq!(by_id("inst-winrust").status, UpdateStatus::InstalledNewer);
        assert_eq!(by_id("inst-zoxide").status, UpdateStatus::Unknown);
        assert_eq!(by_id("inst-teka").status, UpdateStatus::NoPackage);
        assert_eq!(by_id("inst-rexplorer").status, UpdateStatus::Blocked);
        assert_eq!(by_id("inst-filesmate").status, UpdateStatus::Unknown);
        assert_eq!(by_id("inst-missing-app").status, UpdateStatus::Blocked);
        for item in &report.items {
            if item.status == UpdateStatus::UpdateAvailable {
                assert!(item.can_queue);
            } else {
                assert!(!item.can_queue, "{} должен быть can_queue=false", item.installed_id);
            }
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn equal_license_and_missing_executable_are_reported_honestly() {
        let (db, dir) = seeded_db();
        let conn = db.conn();
        let installed_dir = dir.join("keel");
        fs::create_dir_all(&installed_dir).unwrap();
        let mut package = pkg("keel", "keel-portable", PackageKind::PortableZip, "2.0.0");
        package.license = Some("MIT OR Apache-2.0".to_string());
        package.executable = None;
        let packages = PackageIndex::from_specs_for_test(vec![package]);
        insert_installed(
            conn,
            "inst-keel",
            "keel",
            "keel-portable",
            "1.0.0",
            "portable_zip",
            Some(&installed_dir.display().to_string()),
        );
        let report = check_updates(conn, &packages, &test_target()).unwrap();
        let item = &report.items[0];
        assert_eq!(item.status, UpdateStatus::UpdateAvailable);
        assert!(item.license_warning.is_none());
        assert!(item
            .warnings
            .iter()
            .any(|warning| warning.contains("файл запуска (executable)")));
        let _ = fs::remove_dir_all(&dir);
    }
}

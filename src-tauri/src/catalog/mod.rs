//! Типизированная модель черновика каталога и его загрузка/валидация.
//!
//! UI не хранит список приложений в коде: фронтенд получает данные
//! через Tauri-команды ядра каталога, которые читают `catalog/apps.json`,
//! импортируют записи в SQLite и выполняют поиск/фильтрацию.

pub mod compat;
pub mod labels;
pub mod repository;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

/// Версия схемы черновика, которую понимает этот прототип.
pub const SUPPORTED_SCHEMA_VERSION: &str = "0.1.0-draft";

pub const RECORD_TYPES: [&str; 3] = ["application", "ecosystem_tool", "candidate_name"];
pub const VERIFICATION_STATUSES: [&str; 4] = [
    "catalog_checked_edition_2",
    "catalog_only",
    "ecosystem_reference",
    "name_only",
];
pub const LINK_STATUSES: [&str; 6] = [
    "repository",
    "homepage",
    "search_url",
    "generic_github_url",
    "catalog_aggregator_url",
    "missing_url",
];
/// Список категорий из `catalog/schema.json` (enum поля `categories`).
pub const KNOWN_CATEGORIES: [&str; 18] = [
    "desktop_shell",
    "files",
    "monitoring",
    "network",
    "security",
    "backup",
    "development",
    "data",
    "documents",
    "graphics_media",
    "communications",
    "productivity_finance",
    "ai_tools",
    "terminals",
    "downloads",
    "browsers",
    "devices_remote",
    "communications_data_finance_games",
];

/// Значения `risk` из `catalog/schema.json` (в черновике — всегда `unknown`).
pub const RISK_VALUES: [&str; 4] = ["unknown", "low", "medium", "high"];
/// Значения `free_status` из `catalog/schema.json` (в черновике — всегда `unknown`).
pub const FREE_STATUS_VALUES: [&str; 5] = [
    "unknown",
    "free_open_source",
    "free_with_limitations",
    "conditional_free",
    "paid_service_required",
];
/// Архитектуры, допустимые схемой в поле `architectures`.
pub const ARCHITECTURES: [&str; 3] = ["x64", "arm64", "x86"];

/// `id` по схеме: `^[a-z0-9]+(?:-[a-z0-9]+)*$`.
fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogTarget {
    pub win10_minimum_planned: String,
    pub win11: String,
    pub architecture_priority: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogStats {
    pub records: usize,
    pub record_types: BTreeMap<String, u32>,
    pub verification_status: BTreeMap<String, u32>,
    pub link_status: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct OsSupport {
    #[serde(default)]
    pub supported: Option<bool>,
    #[serde(default)]
    pub minimum: Option<String>,
    #[serde(default)]
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct WindowsSupport {
    #[serde(default)]
    pub win10: OsSupport,
    #[serde(default)]
    pub win11: OsSupport,
}

/// Данные строки «Проверенные кандидаты и важные уточнения» (редакция 2).
/// Это цитаты/пересказ из каталога, а не проверка App Hub.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct Edition2Verification {
    pub checked_on: String,
    pub windows: String,
    pub stack_license: String,
    pub findings: String,
    pub recommendation: String,
}

/// Запись каталога, необходимая UI прототипа.
///
/// Поле `occurrences` (сырые вхождения из исходных MD/XLSX) намеренно не
/// передаётся во фронтенд, чтобы не раздувать IPC; оно остаётся в
/// `catalog/apps.json` и проверяется скриптами Этапа 0.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct AppRecord {
    pub id: String,
    pub name: String,
    pub record_type: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub summary_source: String,
    #[serde(default)]
    pub stack_raw: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub license_status: String,
    #[serde(default)]
    pub free_status: String,
    #[serde(default)]
    pub windows: WindowsSupport,
    #[serde(default)]
    pub architectures: Vec<String>,
    #[serde(default)]
    pub architecture_source: String,
    #[serde(default)]
    pub risk: String,
    #[serde(default)]
    pub maturity: String,
    #[serde(default)]
    pub maturity_status: String,
    #[serde(default)]
    pub official_homepage: Option<String>,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub releases: Option<String>,
    #[serde(default)]
    pub link_status: String,
    #[serde(default)]
    pub screenshots: Vec<serde_json::Value>,
    #[serde(default)]
    pub packages: Vec<serde_json::Value>,
    #[serde(default)]
    pub dependencies: Vec<serde_json::Value>,
    #[serde(default)]
    pub install_notes: Vec<serde_json::Value>,
    #[serde(default)]
    pub uninstall_notes: Vec<serde_json::Value>,
    #[serde(default)]
    pub last_verified: Option<String>,
    #[serde(default)]
    pub verification_status: String,
    #[serde(default)]
    pub catalog_sections: Vec<String>,
    #[serde(default)]
    pub catalog_groups: Vec<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub edition2_verification: Option<Edition2Verification>,
    #[serde(default)]
    pub review_flags: Vec<String>,
    #[serde(default)]
    pub audit_flags: Vec<String>,
}

/// Манифест каталога целиком (`catalog/apps.json`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogManifest {
    pub schema_version: String,
    pub catalog_version: String,
    pub generated_at: String,
    pub source_date: String,
    pub target: CatalogTarget,
    pub notes: String,
    pub stats: CatalogStats,
    pub apps: Vec<AppRecord>,
}

impl CatalogManifest {
    /// Проверяет структуру манифеста и согласованность `stats` с записями.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != SUPPORTED_SCHEMA_VERSION {
            return Err(format!(
                "Неподдерживаемая версия схемы каталога: «{}». Ожидается «{}». Нужна миграция схемы.",
                self.schema_version, SUPPORTED_SCHEMA_VERSION
            ));
        }
        if self.apps.is_empty() {
            return Err("Каталог пуст: в массиве apps нет ни одной записи.".to_string());
        }
        if self.stats.records != self.apps.len() {
            return Err(format!(
                "stats.records = {}, но записей в apps: {}.",
                self.stats.records,
                self.apps.len()
            ));
        }

        let mut ids: HashSet<&str> = HashSet::with_capacity(self.apps.len());
        let mut record_types: BTreeMap<String, u32> = BTreeMap::new();
        let mut verification_status: BTreeMap<String, u32> = BTreeMap::new();
        let mut link_status: BTreeMap<String, u32> = BTreeMap::new();

        for app in &self.apps {
            if app.id.trim().is_empty() {
                return Err(format!("Запись с пустым id: «{}».", app.name));
            }
            if !is_valid_id(&app.id) {
                return Err(format!("Недопустимый id записи: «{}».", app.id));
            }
            if !ids.insert(app.id.as_str()) {
                return Err(format!("Повторяющийся id записи: «{}».", app.id));
            }
            if app.name.trim().is_empty() {
                return Err(format!("Запись «{}» без имени.", app.id));
            }
            if !RECORD_TYPES.contains(&app.record_type.as_str()) {
                return Err(format!(
                    "Запись «{}»: неизвестный record_type «{}».",
                    app.id, app.record_type
                ));
            }
            if !VERIFICATION_STATUSES.contains(&app.verification_status.as_str()) {
                return Err(format!(
                    "Запись «{}»: неизвестный verification_status «{}».",
                    app.id, app.verification_status
                ));
            }
            if !LINK_STATUSES.contains(&app.link_status.as_str()) {
                return Err(format!(
                    "Запись «{}»: неизвестный link_status «{}».",
                    app.id, app.link_status
                ));
            }
            if app.verification_status == "catalog_checked_edition_2"
                && app.edition2_verification.is_none()
            {
                return Err(format!(
                    "Запись «{}» помечена catalog_checked_edition_2, но edition2_verification отсутствует.",
                    app.id
                ));
            }
            // Пустой список категорий допустим схемой (в черновике так у rustpaper),
            // но каждый указанный slug должен быть из перечня схемы.
            for category in &app.categories {
                if !KNOWN_CATEGORIES.contains(&category.as_str()) {
                    return Err(format!(
                        "Запись «{}»: неизвестная категория «{}».",
                        app.id, category
                    ));
                }
            }
            if !RISK_VALUES.contains(&app.risk.as_str()) {
                return Err(format!(
                    "Запись «{}»: недопустимое значение risk «{}».",
                    app.id, app.risk
                ));
            }
            if !FREE_STATUS_VALUES.contains(&app.free_status.as_str()) {
                return Err(format!(
                    "Запись «{}»: недопустимое значение free_status «{}».",
                    app.id, app.free_status
                ));
            }
            for architecture in &app.architectures {
                if !ARCHITECTURES.contains(&architecture.as_str()) {
                    return Err(format!(
                        "Запись «{}»: неизвестная архитектура «{}».",
                        app.id, architecture
                    ));
                }
            }
            if app.maturity.trim().is_empty() {
                return Err(format!("Запись «{}»: пустое значение maturity.", app.id));
            }

            *record_types.entry(app.record_type.clone()).or_insert(0) += 1;
            *verification_status
                .entry(app.verification_status.clone())
                .or_insert(0) += 1;
            *link_status.entry(app.link_status.clone()).or_insert(0) += 1;
        }

        if self.stats.record_types != record_types {
            return Err("stats.record_types не совпадает с фактическими записями.".to_string());
        }
        if self.stats.verification_status != verification_status {
            return Err(
                "stats.verification_status не совпадает с фактическими записями.".to_string(),
            );
        }
        if self.stats.link_status != link_status {
            return Err("stats.link_status не совпадает с фактическими записями.".to_string());
        }

        Ok(())
    }
}

/// Разбирает и валидирует JSON манифеста.
pub fn parse_manifest(json: &str) -> Result<CatalogManifest, String> {
    let manifest: CatalogManifest = serde_json::from_str(json)
        .map_err(|error| format!("Не удалось разобрать JSON каталога: {error}"))?;
    manifest.validate()?;
    Ok(manifest)
}

/// Читает и валидирует манифест с диска.
pub fn read_manifest(path: &Path) -> Result<CatalogManifest, String> {
    let json = fs::read_to_string(path)
        .map_err(|error| format!("Не удалось прочитать каталог {}: {error}", path.display()))?;
    parse_manifest(&json)
        .map_err(|error| format!("Каталог {} отклонён: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL_MANIFEST_JSON: &str = include_str!("../../../catalog/apps.json");

    fn real_manifest() -> CatalogManifest {
        parse_manifest(REAL_MANIFEST_JSON).expect("реальный каталог должен проходить валидацию")
    }

    #[test]
    fn loads_and_validates_stage0_manifest() {
        let manifest = real_manifest();
        assert_eq!(manifest.schema_version, "0.1.0-draft");
        assert_eq!(manifest.catalog_version, "edition-2-stage0-draft");
        assert_eq!(manifest.apps.len(), 513);
        assert_eq!(manifest.stats.records, 513);

        assert_eq!(manifest.stats.record_types.get("application"), Some(&219));
        assert_eq!(manifest.stats.record_types.get("ecosystem_tool"), Some(&8));
        assert_eq!(manifest.stats.record_types.get("candidate_name"), Some(&286));

        assert_eq!(
            manifest.stats.verification_status.get("catalog_checked_edition_2"),
            Some(&17)
        );
        assert_eq!(manifest.stats.verification_status.get("catalog_only"), Some(&205));
        assert_eq!(
            manifest.stats.verification_status.get("ecosystem_reference"),
            Some(&5)
        );
        assert_eq!(manifest.stats.verification_status.get("name_only"), Some(&286));

        assert_eq!(manifest.stats.link_status.get("repository"), Some(&148));
        assert_eq!(manifest.stats.link_status.get("homepage"), Some(&1));
        assert_eq!(manifest.stats.link_status.get("search_url"), Some(&66));
        assert_eq!(manifest.stats.link_status.get("generic_github_url"), Some(&6));
        assert_eq!(
            manifest.stats.link_status.get("catalog_aggregator_url"),
            Some(&1)
        );
        assert_eq!(manifest.stats.link_status.get("missing_url"), Some(&291));

        let checked: Vec<&AppRecord> = manifest
            .apps
            .iter()
            .filter(|app| app.verification_status == "catalog_checked_edition_2")
            .collect();
        assert_eq!(checked.len(), 17);
        assert!(checked.iter().all(|app| app.edition2_verification.is_some()));
        // Схема допускает запись без категорий — в черновике это rustpaper.
        let rustpaper = manifest
            .apps
            .iter()
            .find(|app| app.id == "rustpaper")
            .expect("запись rustpaper есть в каталоге");
        assert!(rustpaper.categories.is_empty());
        assert!(manifest.apps.iter().all(|app| app
            .categories
            .iter()
            .all(|category| KNOWN_CATEGORIES.contains(&category.as_str()))));
        // Сырые вхождения не передаются в UI, но остаются в файле каталога.
        assert!(REAL_MANIFEST_JSON.contains("\"occurrences\""));
    }

    #[test]
    fn rejects_unknown_risk_free_status_and_architecture() {
        let mut manifest = real_manifest();
        manifest.apps[0].risk = "extreme".into();
        let error = manifest.validate().expect_err("недопустимый risk должен отклоняться");
        assert!(error.contains("risk"), "{error}");

        let mut manifest = real_manifest();
        manifest.apps[0].free_status = "almost_free".into();
        let error = manifest
            .validate()
            .expect_err("недопустимый free_status должен отклоняться");
        assert!(error.contains("free_status"), "{error}");

        let mut manifest = real_manifest();
        manifest.apps[0].architectures = vec!["mips".into()];
        let error = manifest
            .validate()
            .expect_err("неизвестная архитектура должна отклоняться");
        assert!(error.contains("архитектура"), "{error}");
    }

    #[test]
    fn rejects_unknown_category_and_bad_id() {
        let mut manifest = real_manifest();
        manifest.apps[0].categories.push("not_a_category".into());
        let error = manifest.validate().expect_err("неизвестная категория должна отклоняться");
        assert!(error.contains("неизвестная категория"), "{error}");

        let mut manifest = real_manifest();
        manifest.apps[0].id = "Bad_Id".into();
        let error = manifest.validate().expect_err("недопустимый id должен отклоняться");
        assert!(error.contains("Недопустимый id"), "{error}");
    }

    #[test]
    fn rejects_unknown_schema_version() {
        let broken = REAL_MANIFEST_JSON.replacen("0.1.0-draft", "9.9.9-future", 1);
        let error = parse_manifest(&broken).expect_err("неизвестная схема должна отклоняться");
        assert!(error.contains("Неподдерживаемая версия схемы"), "{error}");
    }

    #[test]
    fn rejects_duplicate_ids() {
        let mut manifest = real_manifest();
        let duplicate = manifest.apps[0].clone();
        manifest.apps.push(duplicate);
        manifest.stats.records = manifest.apps.len();
        let error = manifest.validate().expect_err("дубликат id должен отклоняться");
        assert!(error.contains("Повторяющийся id"), "{error}");
    }

    #[test]
    fn rejects_stats_mismatch() {
        let mut manifest = real_manifest();
        manifest.stats.link_status.insert("repository".into(), 999);
        let error = manifest.validate().expect_err("несовпадение stats должно отклоняться");
        assert!(error.contains("stats.link_status"), "{error}");
    }

    #[test]
    fn rejects_checked_record_without_edition2_block() {
        let mut manifest = real_manifest();
        let app = manifest
            .apps
            .iter_mut()
            .find(|app| app.verification_status == "catalog_checked_edition_2")
            .expect("в каталоге есть проверенные записи");
        app.edition2_verification = None;
        let error = manifest.validate().expect_err("проверенная запись без findings должна отклоняться");
        assert!(error.contains("edition2_verification отсутствует"), "{error}");
    }

    #[test]
    fn rejects_broken_json() {
        let error = parse_manifest("{ not json").expect_err("битый JSON должен отклоняться");
        assert!(error.contains("Не удалось разобрать JSON"), "{error}");
    }
}

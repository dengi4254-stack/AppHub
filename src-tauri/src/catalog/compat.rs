//! Совместимость записи каталога с текущей системой (ТЗ, раздел 8).
//!
//! Статусы:
//! - `compatible` — минимум ОС и архитектура явно подтверждены полями `windows.*`
//!   и `architectures` и подходят текущей системе;
//! - `likely_compatible` — Windows-сборка заявлена (`supported = true`), но
//!   минимум ОС не указан/не распознан или архитектура в каталоге не указана;
//! - `needs_verification` — есть известные пробелы: поддержка нужной версии
//!   Windows не подтверждена (`supported = null`), но есть косвенные данные
//!   (упомянута подходящая архитектура) или подтверждена только другая версия ОС;
//! - `incompatible` — не подходит по ОС, минимальной сборке или архитектуре;
//! - `unknown` — данных недостаточно.
//!
//! «Неизвестно» никогда не превращается в «совместимо». Это расчёт по полям
//! черновика каталога, а не проверка запуском.

use crate::catalog::AppRecord;
use crate::system::SystemInfo;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatibilityStatus {
    Compatible,
    LikelyCompatible,
    NeedsVerification,
    Incompatible,
    Unknown,
}

impl CompatibilityStatus {
    /// Порядок для фасетов и интерфейса.
    pub const ALL: [CompatibilityStatus; 5] = [
        CompatibilityStatus::Compatible,
        CompatibilityStatus::LikelyCompatible,
        CompatibilityStatus::NeedsVerification,
        CompatibilityStatus::Incompatible,
        CompatibilityStatus::Unknown,
    ];

    pub fn code(self) -> &'static str {
        match self {
            CompatibilityStatus::Compatible => "compatible",
            CompatibilityStatus::LikelyCompatible => "likely_compatible",
            CompatibilityStatus::NeedsVerification => "needs_verification",
            CompatibilityStatus::Incompatible => "incompatible",
            CompatibilityStatus::Unknown => "unknown",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|status| status.code() == code)
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            CompatibilityStatus::Compatible => "Совместимо",
            CompatibilityStatus::LikelyCompatible => "Вероятно совместимо",
            CompatibilityStatus::NeedsVerification => "Требует проверки",
            CompatibilityStatus::Incompatible => "Не совместимо",
            CompatibilityStatus::Unknown => "Неизвестно",
        }
    }
}

/// Цель оценки совместимости — текущая ОС, её сборка и архитектура.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatTarget {
    /// `"windows10"`, `"windows11"` или `None`, если ОС не определена.
    pub family: Option<String>,
    pub build: Option<u64>,
    /// `"x64"`, `"arm64"`, `"x86"` или `None`.
    pub architecture: Option<String>,
    /// Человеческое описание цели для интерфейса.
    pub display: String,
}

impl CompatTarget {
    pub fn from_system(info: &SystemInfo) -> Self {
        let family = match info.windows.family.as_deref() {
            Some("windows10") => Some("windows10".to_string()),
            Some("windows11") => Some("windows11".to_string()),
            _ => None,
        };
        let architecture = match info.windows.architecture.as_deref() {
            Some("x64") => Some("x64".to_string()),
            Some("arm64") => Some("arm64".to_string()),
            Some("x86") => Some("x86".to_string()),
            _ => None,
        };
        CompatTarget {
            family,
            build: info.windows.build,
            architecture,
            display: info.windows.display.clone(),
        }
    }
}

/// Результат оценки совместимости записи с текущей системой.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatibilityInfo {
    pub status: CompatibilityStatus,
    /// Описание целевой системы, для которой считался статус.
    pub target: String,
    /// Пояснения на русском: какие поля учтены и чего не хватает.
    pub reasons: Vec<String>,
}

/// Оценка совместимости записи с целевой системой (см. правила модуля).
pub fn evaluate(app: &AppRecord, target: &CompatTarget) -> CompatibilityInfo {
    let info = |status: CompatibilityStatus, reasons: Vec<String>| CompatibilityInfo {
        status,
        target: target.display.clone(),
        reasons,
    };

    let Some(family) = target.family.as_deref() else {
        return info(
            CompatibilityStatus::Unknown,
            vec![format!(
                "Целевая ОС (Windows 10/11) не определена ({}), совместимость не оценивается.",
                target.display
            )],
        );
    };
    let Some(build) = target.build else {
        return info(
            CompatibilityStatus::Unknown,
            vec!["Не определена сборка Windows — совместимость не оценивается.".to_string()],
        );
    };

    let (support, other, os_label, other_label) = if family == "windows10" {
        (
            &app.windows.win10,
            &app.windows.win11,
            "Windows 10",
            "Windows 11",
        )
    } else {
        (
            &app.windows.win11,
            &app.windows.win10,
            "Windows 11",
            "Windows 10",
        )
    };

    // 1. Архитектура: если в каталоге перечислены архитектуры и текущей среди них нет.
    if let Some(arch) = target.architecture.as_deref() {
        if !app.architectures.is_empty() && !app.architectures.iter().any(|a| a == arch) {
            return info(
                CompatibilityStatus::Incompatible,
                vec![format!(
                    "В каталоге указаны архитектуры: {} — текущая система {arch} (по данным каталога, не проверено).",
                    app.architectures.join(", ")
                )],
            );
        }
    }

    // 2. Явная поддержка нужной версии Windows.
    match support.supported {
        Some(false) => info(
            CompatibilityStatus::Incompatible,
            vec![format!(
                "В каталоге указано: {os_label} не поддерживается (supported = false)."
            )],
        ),
        Some(true) => {
            let minimum_raw = support
                .minimum
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty());
            match minimum_raw.and_then(|raw| parse_min_build(raw, family)) {
                Some(min_build) if build < min_build => info(
                    CompatibilityStatus::Incompatible,
                    vec![format!(
                        "Требуется {os_label} сборки {min_build} или новее, текущая сборка — {build}."
                    )],
                ),
                Some(min_build) => {
                    let arch_note = match (target.architecture.as_deref(), app.architectures.is_empty()) {
                        (Some(arch), false) => {
                            if app.architectures.iter().any(|a| a == arch) {
                                format!("архитектура {arch} указана в каталоге.")
                            } else {
                                // Уже отсеяно проверкой архитектуры выше.
                                format!("архитектура {arch} в каталоге не указана.")
                            }
                        }
                        _ => "архитектура в каталоге не указана.".to_string(),
                    };
                    if target.architecture.is_some() && !app.architectures.is_empty() {
                        info(
                            CompatibilityStatus::Compatible,
                            vec![format!(
                                "{os_label}: supported = true, минимум {min_build} (текущая сборка {build}); {arch_note}"
                            )],
                        )
                    } else {
                        info(
                            CompatibilityStatus::LikelyCompatible,
                            vec![format!(
                                "{os_label}: supported = true, минимум {min_build} (текущая сборка {build}); {arch_note}"
                            )],
                        )
                    }
                }
                None => {
                    let reason = match minimum_raw {
                        Some(raw) => format!(
                            "{os_label}: supported = true, но минимальная версия «{raw}» не распознана — точный минимум не подтверждён."
                        ),
                        None => format!(
                            "{os_label}: supported = true, минимальная версия в каталоге не указана — точный минимум не подтверждён."
                        ),
                    };
                    info(CompatibilityStatus::LikelyCompatible, vec![reason])
                }
            }
        }
        None => {
            if other.supported == Some(true) {
                info(
                    CompatibilityStatus::NeedsVerification,
                    vec![format!(
                        "В каталоге подтверждена только {other_label} (supported = true); для {os_label} данных нет (supported = null)."
                    )],
                )
            } else if let Some(arch) = target.architecture.as_deref() {
                if app.architectures.iter().any(|a| a == arch) {
                    info(
                        CompatibilityStatus::NeedsVerification,
                        vec![format!(
                            "Поддержка {os_label} не подтверждена (supported = null), но архитектура {arch} упомянута в каталоге."
                        )],
                    )
                } else {
                    info(
                        CompatibilityStatus::Unknown,
                        vec![format!(
                            "Поля windows.* не заполнены (supported = null) — совместимость с {os_label} не проверялась."
                        )],
                    )
                }
            } else {
                info(
                    CompatibilityStatus::Unknown,
                    vec![format!(
                        "Поля windows.* не заполнены (supported = null) — совместимость с {os_label} не проверялась."
                    )],
                )
            }
        }
    }
}

/// Разбирает минимальную версию Windows из `windows.*.minimum` в номер сборки.
///
/// Понимает номер сборки (`17763`), версию целиком (`10.0.19045`), тег выпуска
/// (`1809`, `22H2`; для Windows 11 — `21H2`, `22H2`, `23H2`, `24H2`) и
/// необязательный префикс `>=` / `≥`. Нераспознанное значение → `None`
/// (минимум не подтверждён, статус не становится «совместимо»).
pub fn parse_min_build(raw: &str, family: &str) -> Option<u64> {
    let cleaned = raw
        .trim()
        .trim_start_matches(">=")
        .trim_start_matches('≥')
        .trim()
        .to_lowercase();
    if cleaned.is_empty() {
        return None;
    }

    if let Ok(number) = cleaned.parse::<u64>() {
        if number >= 10_240 {
            return Some(number);
        }
        return release_build(&cleaned, family);
    }

    if let Some(rest) = cleaned.strip_prefix("10.0.") {
        if let Ok(build) = rest.trim().parse::<u64>() {
            if build >= 10_240 {
                return Some(build);
            }
        }
    }

    release_build(&cleaned, family)
}

fn release_build(tag: &str, family: &str) -> Option<u64> {
    let table: &[(&str, u64)] = if family == "windows11" {
        &[
            ("21h2", 22_000),
            ("22h2", 22_621),
            ("23h2", 22_631),
            ("24h2", 26_100),
        ]
    } else {
        &[
            ("1507", 10_240),
            ("1511", 10_586),
            ("1607", 14_393),
            ("1703", 15_063),
            ("1709", 16_299),
            ("1803", 17_134),
            ("1809", 17_763),
            ("1903", 18_362),
            ("1909", 18_363),
            ("2004", 19_041),
            ("20h2", 19_042),
            ("21h1", 19_043),
            ("21h2", 19_044),
            ("22h2", 19_045),
        ]
    };
    table
        .iter()
        .find(|(name, _)| *name == tag)
        .map(|(_, build)| *build)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{OsSupport, WindowsSupport};

    fn target(family: &str, build: u64, arch: &str) -> CompatTarget {
        CompatTarget {
            family: Some(family.to_string()),
            build: Some(build),
            architecture: Some(arch.to_string()),
            display: format!("{family} build {build} {arch}"),
        }
    }

    fn win10_target() -> CompatTarget {
        target("windows10", 19_045, "x64")
    }

    fn app_with(
        win10: Option<bool>,
        min: Option<&str>,
        win11: Option<bool>,
        architectures: &[&str],
    ) -> AppRecord {
        AppRecord {
            id: "sample".into(),
            name: "Sample".into(),
            windows: WindowsSupport {
                win10: OsSupport {
                    supported: win10,
                    minimum: min.map(str::to_string),
                    confidence: "developer_claim".into(),
                },
                win11: OsSupport {
                    supported: win11,
                    minimum: None,
                    confidence: "unknown".into(),
                },
            },
            architectures: architectures.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn unknown_when_windows_fields_are_empty() {
        let app = app_with(None, None, None, &[]);
        let result = evaluate(&app, &win10_target());
        assert_eq!(result.status, CompatibilityStatus::Unknown);
        assert!(result.reasons[0].contains("не заполнены"), "{:?}", result.reasons);
    }

    #[test]
    fn needs_verification_when_only_architecture_is_mentioned() {
        let app = app_with(None, None, None, &["x64"]);
        let result = evaluate(&app, &win10_target());
        assert_eq!(result.status, CompatibilityStatus::NeedsVerification);
        assert!(result.reasons[0].contains("архитектура x64"), "{:?}", result.reasons);

        let arm_only = app_with(None, None, None, &["arm64"]);
        assert_eq!(
            evaluate(&arm_only, &win10_target()).status,
            CompatibilityStatus::Incompatible
        );
    }

    #[test]
    fn compatible_needs_supported_true_known_minimum_and_matching_arch() {
        let app = app_with(Some(true), Some("1809"), None, &["x64"]);
        let result = evaluate(&app, &win10_target());
        assert_eq!(result.status, CompatibilityStatus::Compatible);
        assert!(result.reasons[0].contains("17763"), "{:?}", result.reasons);
    }

    #[test]
    fn likely_compatible_when_minimum_or_arch_not_confirmed() {
        let no_min = app_with(Some(true), None, None, &["x64"]);
        assert_eq!(
            evaluate(&no_min, &win10_target()).status,
            CompatibilityStatus::LikelyCompatible
        );

        let no_arch = app_with(Some(true), Some("22H2"), None, &[]);
        assert_eq!(
            evaluate(&no_arch, &win10_target()).status,
            CompatibilityStatus::LikelyCompatible
        );

        let odd_min = app_with(Some(true), Some("когда-нибудь"), None, &["x64"]);
        let result = evaluate(&odd_min, &win10_target());
        assert_eq!(result.status, CompatibilityStatus::LikelyCompatible);
        assert!(result.reasons[0].contains("не распознана"), "{:?}", result.reasons);
    }

    #[test]
    fn incompatible_when_minimum_is_newer_or_support_is_false() {
        let newer = app_with(Some(true), Some("26100"), None, &["x64"]);
        let result = evaluate(&newer, &win10_target());
        assert_eq!(result.status, CompatibilityStatus::Incompatible);
        assert!(result.reasons[0].contains("26100"), "{:?}", result.reasons);

        let denied = app_with(Some(false), None, None, &[]);
        assert_eq!(
            evaluate(&denied, &win10_target()).status,
            CompatibilityStatus::Incompatible
        );
    }

    #[test]
    fn other_windows_supported_only_gives_needs_verification() {
        let app = app_with(None, None, Some(true), &[]);
        let result = evaluate(&app, &win10_target());
        assert_eq!(result.status, CompatibilityStatus::NeedsVerification);
        assert!(result.reasons[0].contains("Windows 11"), "{:?}", result.reasons);
    }

    #[test]
    fn evaluates_for_windows_11_target_independently() {
        // Подтверждена только Windows 10 — для Windows 11 это «требует проверки», не «неизвестно».
        let app = app_with(Some(true), Some("1809"), None, &["x64"]);
        let result = evaluate(&app, &target("windows11", 22_621, "x64"));
        assert_eq!(result.status, CompatibilityStatus::NeedsVerification);
        assert!(result.reasons[0].contains("Windows 11"), "{:?}", result.reasons);
        assert!(result.reasons[0].contains("Windows 10"), "{:?}", result.reasons);

        // Без каких-либо данных о Windows 11 — «неизвестно».
        let empty = app_with(None, None, None, &[]);
        let result = evaluate(&empty, &target("windows11", 22_621, "x64"));
        assert_eq!(result.status, CompatibilityStatus::Unknown);
        assert!(result.reasons[0].contains("Windows 11"), "{:?}", result.reasons);

        let win11_app = app_with(None, None, Some(true), &["arm64", "x64"]);
        assert_eq!(
            evaluate(&win11_app, &target("windows11", 22_000, "x64")).status,
            CompatibilityStatus::LikelyCompatible
        );
    }

    #[test]
    fn unknown_target_yields_unknown() {
        let app = app_with(Some(true), Some("1809"), Some(true), &["x64"]);
        let target = CompatTarget {
            family: None,
            build: None,
            architecture: None,
            display: "браузерный предпросмотр".into(),
        };
        let result = evaluate(&app, &target);
        assert_eq!(result.status, CompatibilityStatus::Unknown);
        assert!(result.reasons[0].contains("не определена"), "{:?}", result.reasons);
    }

    #[test]
    fn parses_minimum_versions() {
        assert_eq!(parse_min_build("17763", "windows10"), Some(17_763));
        assert_eq!(parse_min_build("1809", "windows10"), Some(17_763));
        assert_eq!(parse_min_build("22H2", "windows10"), Some(19_045));
        assert_eq!(parse_min_build(">= 22H2", "windows10"), Some(19_045));
        assert_eq!(parse_min_build("10.0.19041", "windows10"), Some(19_041));
        assert_eq!(parse_min_build("22H2", "windows11"), Some(22_621));
        assert_eq!(parse_min_build("24H2", "windows11"), Some(26_100));
        assert_eq!(parse_min_build("1809", "windows11"), None);
        assert_eq!(parse_min_build("soon", "windows10"), None);
        assert_eq!(parse_min_build("", "windows10"), None);
    }

    #[test]
    fn status_codes_roundtrip() {
        for status in CompatibilityStatus::ALL {
            assert_eq!(CompatibilityStatus::from_code(status.code()), Some(status));
            assert!(!status.label_ru().is_empty());
        }
        assert_eq!(CompatibilityStatus::from_code("bogus"), None);
    }
}

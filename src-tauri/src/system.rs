//! Информация о текущей системе для верхней панели, настроек и расчёта
//! совместимости. Используются крейт `os_info` и Win32 `GetDiskFreeSpaceExW`;
//! значения не покидают компьютер.

use serde::{Deserialize, Serialize};

/// Сведения о целевой ОС для оценки совместимости.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct WindowsTargetInfo {
    /// `"windows10"`, `"windows11"` или `None`, если ОС не Windows / не распознана.
    pub family: Option<String>,
    pub label: String,
    pub version: String,
    pub major: Option<u64>,
    pub minor: Option<u64>,
    pub build: Option<u64>,
    /// Нормализованная архитектура: `"x64"`, `"arm64"`, `"x86"` или `None`.
    pub architecture: Option<String>,
    /// Готовая строка для интерфейса: `Windows 10 · сборка 19045 · x64`.
    pub display: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SystemInfo {
    pub os: String,
    pub version: String,
    pub edition: Option<String>,
    pub build: Option<String>,
    pub bitness: Option<String>,
    pub architecture: Option<String>,
    pub app_version: String,
    pub windows: WindowsTargetInfo,
    /// Свободное место на системном диске (байты), если удалось определить.
    pub free_disk_bytes: Option<u64>,
}

pub fn collect() -> SystemInfo {
    let info = os_info::get();
    let version_text = info.version().to_string();
    let (major, minor, build) = parse_version(&info.version());
    let architecture = info.architecture().map(str::to_string);
    let normalized_arch = normalize_arch(architecture.as_deref());
    let windows = windows_target(
        cfg!(target_os = "windows"),
        major,
        minor,
        build,
        &version_text,
        normalized_arch.as_deref(),
    );
    SystemInfo {
        os: info.os_type().to_string(),
        version: version_text,
        edition: info.edition().map(|value| value.to_string()),
        build: build.map(|value| value.to_string()),
        bitness: Some(info.bitness().to_string()),
        architecture,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        windows,
        free_disk_bytes: free_disk_bytes(),
    }
}

fn parse_version(version: &os_info::Version) -> (Option<u64>, Option<u64>, Option<u64>) {
    match version {
        os_info::Version::Semantic(major, minor, patch) => (Some(*major), Some(*minor), Some(*patch)),
        other => parse_version_text(&other.to_string()),
    }
}

fn parse_version_text(text: &str) -> (Option<u64>, Option<u64>, Option<u64>) {
    let numbers: Vec<u64> = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect();
    if numbers.len() >= 3 {
        (Some(numbers[0]), Some(numbers[1]), Some(numbers[2]))
    } else {
        (None, None, None)
    }
}

fn normalize_arch(raw: Option<&str>) -> Option<String> {
    let lower = raw?.trim().to_ascii_lowercase();
    let normalized = match lower.as_str() {
        "x86_64" | "amd64" | "x64" => "x64",
        "aarch64" | "arm64" => "arm64",
        "x86" | "i386" | "i586" | "i686" | "x86_32" => "x86",
        _ => return None,
    };
    Some(normalized.to_string())
}

/// Определяет семейство Windows по версии ядра (как в схеме каталога):
/// Windows 11 — major 10 и сборка >= 22000; Windows 10 — major 10 и
/// сборка >= 10240. Неизвестные версии не угадываются.
fn windows_target(
    is_windows: bool,
    major: Option<u64>,
    minor: Option<u64>,
    build: Option<u64>,
    version_text: &str,
    architecture: Option<&str>,
) -> WindowsTargetInfo {
    let mut family: Option<&str> = None;
    let mut label = "не определена".to_string();

    if is_windows {
        if let (Some(major), Some(build)) = (major, build) {
            if major == 10 && build >= 22_000 {
                family = Some("windows11");
                label = "Windows 11".to_string();
            } else if major == 10 && build >= 10_240 {
                family = Some("windows10");
                label = "Windows 10".to_string();
            }
        }
        if family.is_none() && is_windows {
            label = "Windows (версия не определена)".to_string();
        }
    }

    let display = match family {
        Some(_) => {
            let mut parts = vec![label.clone()];
            if let Some(build) = build {
                parts.push(format!("сборка {build}"));
            }
            if let Some(arch) = architecture {
                parts.push(arch.to_string());
            }
            parts.join(" · ")
        }
        None => "целевая ОС не определена".to_string(),
    };

    WindowsTargetInfo {
        family: family.map(str::to_string),
        label,
        version: version_text.to_string(),
        major,
        minor,
        build,
        architecture: architecture.map(str::to_string),
        display,
    }
}

/// Свободное место на системном диске (байты); `None`, если определить не удалось.
#[cfg(windows)]
pub fn free_disk_bytes() -> Option<u64> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let root = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    let mut wide: Vec<u16> = root
        .trim()
        .trim_end_matches(['\\', '/'])
        .encode_utf16()
        .collect();
    wide.push(b'\\' as u16);
    wide.push(0);
    let mut available: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok != 0 {
        Some(available)
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn free_disk_bytes() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_non_empty_system_info() {
        let info = collect();
        assert!(!info.os.trim().is_empty(), "ОС должна определяться");
        assert!(!info.app_version.trim().is_empty());
        assert!(info.bitness.is_some());
        assert!(!info.windows.label.is_empty());
        assert!(!info.windows.display.is_empty());
        if cfg!(windows) {
            assert!(
                matches!(info.windows.family.as_deref(), Some("windows10") | Some("windows11")),
                "на Windows 10/11 семейство должно определяться: {:?}",
                info.windows
            );
            assert!(info.windows.build.is_some(), "номер сборки берётся из версии ОС");
            assert!(info.free_disk_bytes.unwrap_or(0) > 0, "свободное место на системном диске");
        }
    }

    #[test]
    fn windows_family_follows_kernel_builds() {
        let win10 = windows_target(true, Some(10), Some(0), Some(19_045), "10.0.19045", Some("x64"));
        assert_eq!(win10.family.as_deref(), Some("windows10"));
        assert_eq!(win10.label, "Windows 10");
        assert_eq!(win10.display, "Windows 10 · сборка 19045 · x64");
        assert_eq!(win10.version, "10.0.19045");

        let win11 = windows_target(true, Some(10), Some(0), Some(22_000), "10.0.22000", Some("x64"));
        assert_eq!(win11.family.as_deref(), Some("windows11"));
        assert_eq!(win11.label, "Windows 11");

        let old = windows_target(true, Some(6), Some(1), Some(7_600), "6.1.7600", Some("x64"));
        assert_eq!(old.family, None);
        assert!(!old.display.contains("Windows"));

        let not_windows = windows_target(false, Some(6), Some(8), Some(0), "6.8.0", Some("x64"));
        assert_eq!(not_windows.family, None);
        assert_eq!(not_windows.display, "целевая ОС не определена");
    }

    #[test]
    fn normalizes_architectures() {
        assert_eq!(normalize_arch(Some("x86_64")).as_deref(), Some("x64"));
        assert_eq!(normalize_arch(Some("AMD64")).as_deref(), Some("x64"));
        assert_eq!(normalize_arch(Some("aarch64")).as_deref(), Some("arm64"));
        assert_eq!(normalize_arch(Some("i686")).as_deref(), Some("x86"));
        assert_eq!(normalize_arch(Some("riscv64")), None);
        assert_eq!(normalize_arch(None), None);
    }

    #[test]
    fn parses_version_text() {
        assert_eq!(parse_version_text("10.0.19045"), (Some(10), Some(0), Some(19_045)));
        assert_eq!(parse_version_text("Unknown"), (None, None, None));
    }
}

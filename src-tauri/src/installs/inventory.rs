//! Инвентаризация: чтение списка установленных программ из реестра Windows
//! (ветки `Uninstall` в HKLM/HKCU, 64- и 32-битное представление).
//!
//! Используется для двух задач:
//! 1) подтверждение результата установки EXE/MSI (сравнение снимков «до/после»);
//! 2) справочный список «Обнаружено в Windows» в разделе «Установлено».
//!
//! Только чтение: приложение не изменяет реестр. Службы, обновления и
//! системные компоненты (`SystemComponent = 1`, `ParentKeyName`) пропускаются.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemProgram {
    /// Устойчивый ключ записи: `<HIVE>\<view>\<подключ>`.
    pub key: String,
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub install_location: Option<String>,
    pub uninstall_string: Option<String>,
    pub quiet_uninstall_string: Option<String>,
    pub hive: String,
    /// `"64"` или `"32"` — представление реестра.
    pub view: String,
    pub size_kb: Option<u64>,
    pub install_date: Option<String>,
}

/// Источник снимка установленных программ. В тестах подменяется фиктивным.
pub trait SystemInventory: Send + Sync {
    fn snapshot(&self) -> Result<Vec<SystemProgram>, String>;
}

/// Настоящий снимок из реестра Windows.
pub struct RegistryInventory;

impl SystemInventory for RegistryInventory {
    fn snapshot(&self) -> Result<Vec<SystemProgram>, String> {
        #[cfg(windows)]
        {
            scan_registry()
        }
        #[cfg(not(windows))]
        {
            Ok(Vec::new())
        }
    }
}

/// Служебная запись, которую не нужно показывать как установленную программу.
pub fn hidden_entry(
    display_name: Option<&str>,
    system_component: Option<u32>,
    parent_key: Option<&str>,
) -> bool {
    let missing_name = match display_name {
        None => true,
        Some(name) => name.trim().is_empty(),
    };
    missing_name
        || system_component == Some(1)
        || parent_key
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false)
}

#[cfg(windows)]
fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn read_raw(
    key: windows_sys::Win32::System::Registry::HKEY,
    name: &str,
) -> Option<(u32, Vec<u8>)> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::RegQueryValueExW;

    let name_w = to_wide(name);
    let mut value_type: u32 = 0;
    let mut size: u32 = 0;
    let status = unsafe {
        RegQueryValueExW(
            key,
            name_w.as_ptr(),
            std::ptr::null(),
            &mut value_type,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    if status != ERROR_SUCCESS || size == 0 || size > 64 * 1024 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    let status = unsafe {
        RegQueryValueExW(
            key,
            name_w.as_ptr(),
            std::ptr::null(),
            &mut value_type,
            buffer.as_mut_ptr(),
            &mut size,
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    buffer.truncate(size as usize);
    Some((value_type, buffer))
}

#[cfg(windows)]
fn read_string(key: windows_sys::Win32::System::Registry::HKEY, name: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{REG_EXPAND_SZ, REG_SZ};
    let (value_type, data) = read_raw(key, name)?;
    if value_type != REG_SZ && value_type != REG_EXPAND_SZ {
        return None;
    }
    let mut units: Vec<u16> = data
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    while units.last() == Some(&0) {
        units.pop();
    }
    Some(String::from_utf16_lossy(&units))
}

#[cfg(windows)]
fn read_dword(key: windows_sys::Win32::System::Registry::HKEY, name: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::REG_DWORD;
    let (value_type, data) = read_raw(key, name)?;
    if value_type == REG_DWORD && data.len() >= 4 {
        Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]]))
    } else {
        None
    }
}

#[cfg(windows)]
fn clean_optional(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

#[cfg(windows)]
fn scan_registry() -> Result<Vec<SystemProgram>, String> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
        KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };

    const UNINSTALL_SUBKEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall";
    const MAX_PROGRAMS: usize = 4000;

    let roots: [(&str, HKEY, &str, u32); 4] = [
        ("HKLM", HKEY_LOCAL_MACHINE, "64", KEY_READ | KEY_WOW64_64KEY),
        ("HKLM", HKEY_LOCAL_MACHINE, "32", KEY_READ | KEY_WOW64_32KEY),
        ("HKCU", HKEY_CURRENT_USER, "64", KEY_READ | KEY_WOW64_64KEY),
        ("HKCU", HKEY_CURRENT_USER, "32", KEY_READ | KEY_WOW64_32KEY),
    ];

    let mut programs: Vec<SystemProgram> = Vec::new();
    for (hive_name, root, view, access) in roots {
        let subkey_w = to_wide(UNINSTALL_SUBKEY);
        let mut root_key: HKEY = std::ptr::null_mut();
        let status = unsafe { RegOpenKeyExW(root, subkey_w.as_ptr(), 0, access, &mut root_key) };
        if status != ERROR_SUCCESS {
            continue;
        }
        let mut index: u32 = 0;
        loop {
            if programs.len() >= MAX_PROGRAMS {
                break;
            }
            let mut name_buf = vec![0u16; 512];
            let mut name_len: u32 = name_buf.len() as u32;
            let status = unsafe {
                RegEnumKeyExW(
                    root_key,
                    index,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            };
            if status != ERROR_SUCCESS {
                break;
            }
            index += 1;
            let sub_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            let sub_w = to_wide(&sub_name);
            let mut key: HKEY = std::ptr::null_mut();
            let status = unsafe { RegOpenKeyExW(root_key, sub_w.as_ptr(), 0, KEY_READ, &mut key) };
            if status != ERROR_SUCCESS {
                continue;
            }

            let display_name = read_string(key, "DisplayName");
            let system_component = read_dword(key, "SystemComponent");
            let parent_key = read_string(key, "ParentKeyName");
            if !hidden_entry(display_name.as_deref(), system_component, parent_key.as_deref()) {
                let name = display_name.unwrap_or_default().trim().to_string();
                let uninstall_string = clean_optional(read_string(key, "UninstallString"));
                programs.push(SystemProgram {
                    key: format!("{hive_name}\\{view}\\{sub_name}"),
                    name,
                    version: read_string(key, "DisplayVersion")
                        .unwrap_or_default()
                        .trim()
                        .to_string(),
                    publisher: read_string(key, "Publisher")
                        .unwrap_or_default()
                        .trim()
                        .to_string(),
                    install_location: clean_optional(read_string(key, "InstallLocation")),
                    uninstall_string,
                    quiet_uninstall_string: clean_optional(read_string(key, "QuietUninstallString")),
                    hive: hive_name.to_string(),
                    view: view.to_string(),
                    size_kb: read_dword(key, "EstimatedSize").map(|value| value as u64),
                    install_date: clean_optional(read_string(key, "InstallDate")),
                });
            }
            unsafe {
                RegCloseKey(key);
            }
        }
        unsafe {
            RegCloseKey(root_key);
        }
    }

    programs.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.key.cmp(&b.key))
    });
    Ok(programs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_service_and_update_entries() {
        assert!(hidden_entry(None, None, None));
        assert!(hidden_entry(Some("   "), None, None));
        assert!(hidden_entry(Some("Some Update"), Some(1), None));
        assert!(hidden_entry(Some("Some Update"), None, Some("Office")));
        assert!(!hidden_entry(Some("Sample App"), None, None));
        assert!(!hidden_entry(Some("Sample App"), Some(0), Some("")));
    }

    #[cfg(windows)]
    #[test]
    fn scans_real_registry_without_panics_and_with_unique_keys() {
        let programs = RegistryInventory
            .snapshot()
            .expect("чтение реестра не должно падать");
        // На обычной Windows список не пуст, но проверяем инварианты без жёсткого порога.
        for program in &programs {
            assert!(!program.name.trim().is_empty());
            assert!(program.key.starts_with("HKLM\\") || program.key.starts_with("HKCU\\"));
            assert!(program.view == "64" || program.view == "32");
        }
        let mut keys: Vec<&str> = programs.iter().map(|p| p.key.as_str()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), programs.len(), "ключи записей должны быть уникальны");
        let sorted: Vec<String> = programs.iter().map(|p| p.name.to_lowercase()).collect();
        let mut expected = sorted.clone();
        expected.sort();
        assert_eq!(sorted, expected, "список отсортирован по названию");
        if let Some(sample) = programs.iter().find(|p| p.uninstall_string.is_some()) {
            assert!(!sample.uninstall_string.as_deref().unwrap().is_empty());
        }
        eprintln!("обнаружено программ в реестре: {}", programs.len());
    }
}

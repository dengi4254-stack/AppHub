//! Целостность загруженных файлов: SHA-256 и подпись Authenticode (Windows).
//!
//! SHA-256 сверяется с контрольной суммой, опубликованной в описании пакета
//! (или в `digest` релиза GitHub). Подпись проверяется WinVerifyTrust без
//! сетевой проверки отзыва; издатель сертификата не извлекается.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;

pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// SHA-256 строки/байтов в нижнем регистре (64 hex-символа).
pub fn sha256_hex(data: &[u8]) -> String {
    to_hex(&Sha256::digest(data))
}

/// Проверяет формат контрольной суммы: ровно 64 шестнадцатеричных символа.
pub fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|c| c.is_ascii_hexdigit())
}

/// Считает SHA-256 файла на диске (потоково, без загрузки в память целиком).
pub fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)
        .map_err(|error| format!("Не удалось открыть файл {}: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("Не удалось прочитать файл {}: {error}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(to_hex(&hasher.finalize()))
}

/// Статус подписи Authenticode загруженного файла.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureStatus {
    /// Подпись есть и доверена системой (WinVerifyTrust = S_OK).
    Trusted,
    /// Файл не подписан (или формат не поддерживает проверку подписи).
    Unsigned,
    /// Подпись есть, но недействительна/не доверена/истекла.
    Invalid,
    /// Проверка не выполнялась (не Windows или ошибка запуска проверки).
    Unknown,
}

impl SignatureStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            SignatureStatus::Trusted => "trusted",
            SignatureStatus::Unsigned => "unsigned",
            SignatureStatus::Invalid => "invalid",
            SignatureStatus::Unknown => "unknown",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "trusted" => SignatureStatus::Trusted,
            "unsigned" => SignatureStatus::Unsigned,
            "invalid" => SignatureStatus::Invalid,
            _ => SignatureStatus::Unknown,
        }
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            SignatureStatus::Trusted => "Подпись Authenticode действительна",
            SignatureStatus::Unsigned => "Файл не подписан (Authenticode)",
            SignatureStatus::Invalid => "Подпись Authenticode недействительна",
            SignatureStatus::Unknown => "Подпись не проверялась",
        }
    }
}

/// Результат проверки подписи: статус и пояснение (код WinVerifyTrust).
pub type SignatureCheck = (SignatureStatus, Option<String>);

/// Проверка подписи файла. В тестах подменяется фиктивным верификатором.
pub trait SignatureVerifier: Send + Sync {
    fn verify(&self, path: &Path) -> SignatureCheck;
}

/// Системный верификатор: WinVerifyTrust на Windows, «не проверялась» на других ОС.
pub struct SystemVerifier;

impl SignatureVerifier for SystemVerifier {
    fn verify(&self, path: &Path) -> SignatureCheck {
        #[cfg(windows)]
        {
            verify_authenticode(path)
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            (
                SignatureStatus::Unknown,
                Some("Проверка Authenticode доступна только в Windows.".to_string()),
            )
        }
    }
}

// Коды HRESULT, которые может вернуть WinVerifyTrust.
pub const TRUST_E_NOSIGNATURE: u32 = 0x800B_0100;
pub const TRUST_E_SUBJECT_FORM_UNKNOWN: u32 = 0x800B_0003;
pub const TRUST_E_PROVIDER_UNKNOWN: u32 = 0x800B_0001;
pub const TRUST_E_BAD_DIGEST: u32 = 0x8009_6010;
pub const TRUST_E_SUBJECT_NOT_TRUSTED: u32 = 0x800B_0004;
pub const TRUST_E_EXPLICIT_DISTRUST: u32 = 0x800B_0111;
pub const TRUST_E_CERT_SIGNATURE: u32 = 0x8009_6004;
pub const CERT_E_EXPIRED: u32 = 0x800B_0101;
pub const CERT_E_UNTRUSTEDROOT: u32 = 0x800B_0109;
pub const CERT_E_CHAINING: u32 = 0x800B_010A;
pub const CERT_E_REVOKED: u32 = 0x800B_010C;
pub const CERT_E_REVOCATION_FAILURE: u32 = 0x800B_010E;
pub const CERT_E_WRONG_USAGE: u32 = 0x800B_0110;
pub const CRYPT_E_SECURITY_SETTINGS: u32 = 0x8009_2026;

/// Классификация HRESULT WinVerifyTrust: `0` — доверенная подпись,
/// «нет подписи» — неподписанный файл, остальное — недействительная подпись.
pub fn classify_verify_result(hr: i32) -> (SignatureStatus, Option<String>) {
    if hr == 0 {
        return (
            SignatureStatus::Trusted,
            Some("WinVerifyTrust: подпись Authenticode действительна (HRESULT 0x00000000).".to_string()),
        );
    }
    let code = hr as u32;
    if matches!(
        code,
        TRUST_E_NOSIGNATURE | TRUST_E_SUBJECT_FORM_UNKNOWN | TRUST_E_PROVIDER_UNKNOWN
    ) {
        return (
            SignatureStatus::Unsigned,
            Some(format!("WinVerifyTrust: файл не подписан (HRESULT 0x{code:08X}).")),
        );
    }
    let hint = match code {
        TRUST_E_BAD_DIGEST => " содержимое файла изменено после подписи;",
        CERT_E_EXPIRED => " срок действия сертификата истёк;",
        CERT_E_UNTRUSTEDROOT => " корневой сертификат не доверен системе;",
        CERT_E_REVOKED => " сертификат отозван;",
        CERT_E_REVOCATION_FAILURE => " не удалось проверить отзыв сертификата;",
        TRUST_E_EXPLICIT_DISTRUST => " подпись явно не доверена;",
        TRUST_E_SUBJECT_NOT_TRUSTED => " подпись не доверена;",
        CERT_E_WRONG_USAGE => " сертификат не предназначен для подписи кода;",
        _ => "",
    };
    (
        SignatureStatus::Invalid,
        Some(format!(
            "WinVerifyTrust: подпись недействительна или не доверена;{hint} HRESULT 0x{code:08X}."
        )),
    )
}

/// Проверка Authenticode через WinVerifyTrust (без проверки отзыва по сети).
#[cfg(windows)]
pub fn verify_authenticode(path: &Path) -> SignatureCheck {
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Security::WinTrust::{
        WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL,
        WTD_CHOICE_FILE, WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE,
        WTD_STATEACTION_VERIFY, WTD_UI_NONE,
    };
    use windows_sys::Win32::Security::WinTrust::WinVerifyTrust;

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: wide.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data: WINTRUST_DATA = unsafe { std::mem::zeroed() };
    data.cbStruct = size_of::<WINTRUST_DATA>() as u32;
    data.dwUIChoice = WTD_UI_NONE;
    data.fdwRevocationChecks = WTD_REVOKE_NONE;
    data.dwUnionChoice = WTD_CHOICE_FILE;
    data.Anonymous.pFile = &mut file_info;
    data.dwStateAction = WTD_STATEACTION_VERIFY;
    data.dwProvFlags = WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL;

    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let result = unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast(),
        )
    };

    // Освобождаем состояние проверки, выделенное WinVerifyTrust.
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            (&mut data as *mut WINTRUST_DATA).cast(),
        );
    }

    classify_verify_result(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_formats() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(is_sha256_hex(&"a".repeat(64)));
        assert!(is_sha256_hex(&("ABCDEF0123".repeat(6) + "abcd")));
        assert!(!is_sha256_hex("abc"));
        assert!(!is_sha256_hex(&"g".repeat(64)));
        assert!(!is_sha256_hex(&"a".repeat(65)));
    }

    #[test]
    fn classifies_winverifytrust_results() {
        let (status, detail) = classify_verify_result(0);
        assert_eq!(status, SignatureStatus::Trusted);
        assert!(detail.unwrap().contains("0x00000000"));

        for code in [TRUST_E_NOSIGNATURE, TRUST_E_SUBJECT_FORM_UNKNOWN, TRUST_E_PROVIDER_UNKNOWN] {
            let (status, _) = classify_verify_result(code as i32);
            assert_eq!(status, SignatureStatus::Unsigned, "0x{code:08X}");
        }

        let (status, detail) = classify_verify_result(TRUST_E_BAD_DIGEST as i32);
        assert_eq!(status, SignatureStatus::Invalid);
        let detail = detail.unwrap();
        assert!(detail.contains("содержимое файла изменено"), "{detail}");
        assert!(detail.contains("80096010"), "{detail}");

        assert_eq!(classify_verify_result(CERT_E_UNTRUSTEDROOT as i32).0, SignatureStatus::Invalid);
        assert_eq!(classify_verify_result(CERT_E_EXPIRED as i32).0, SignatureStatus::Invalid);
    }

    #[test]
    fn status_strings_roundtrip() {
        for status in [
            SignatureStatus::Trusted,
            SignatureStatus::Unsigned,
            SignatureStatus::Invalid,
            SignatureStatus::Unknown,
        ] {
            assert_eq!(SignatureStatus::from_str(status.as_str()), status);
            assert!(!status.label_ru().is_empty());
        }
        assert_eq!(SignatureStatus::from_str("bogus"), SignatureStatus::Unknown);
    }

    #[cfg(windows)]
    #[test]
    fn unsigned_file_is_reported_as_unsigned() {
        let dir = std::env::temp_dir().join(format!("apphub-sig-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("not-signed.bin");
        std::fs::write(&path, b"MZ this is not a signed PE file").unwrap();
        let (status, detail) = SystemVerifier.verify(&path);
        assert_eq!(status, SignatureStatus::Unsigned, "{detail:?}");
        assert!(detail.unwrap().contains("не подписан"));
        // Настоящие подписанные бинарники в тестах не проверяются: нужен доверенный сертификат.
        let _ = std::fs::remove_dir_all(&dir);
    }
}

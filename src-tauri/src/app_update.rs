//! Проверка обновлений самого App Hub в режиме «только уведомление».
//!
//! Приложение запрашивает у официального GitHub Releases два небольших файла:
//! `latest.json` (манифест) и `latest.json.sig` (отсоединённую подпись minisign).
//! Сначала проверяется подпись minisign встроенным публичным ключом, и только
//! потом разбирается JSON и сравнивается версия. Никакие бинарники не
//! скачиваются и не запускаются: при наличии новой версии UI показывает
//! уведомление и открывает страницу релиза для ручной загрузки.
//!
//! Сеть используется только по явному действию пользователя (кнопка в
//! настройках); фоновых запросов нет. Домены ограничены списком GitHub,
//! каждый редирект проверяется заново, размеры ответов ограничены.

use crate::clock;
use crate::downloads::policy;
use crate::downloads::transport::Transport;
use crate::updates::{compare_versions, VersionKey};
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use futures_util::StreamExt;
use minisign_verify::{PublicKey, Signature};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::time::Duration;

/// Официальный репозиторий проекта (канал обновлений и страница релизов).
pub const RELEASES_URL: &str = "https://github.com/dengi4254-stack/AppHub/releases/latest";
pub const MANIFEST_URL: &str = "https://github.com/dengi4254-stack/AppHub/releases/latest/download/latest.json";
pub const SIGNATURE_URL: &str =
    "https://github.com/dengi4254-stack/AppHub/releases/latest/download/latest.json.sig";

/// Публичный ключ minisign (формат Tauri updater: base64 от файла `.key.pub`).
/// Соответствующий приватный ключ в репозиторий не входит и хранится только
/// у владельца релиза/в секретах CI.
pub const PUBLIC_KEY_B64: &str =
    "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEQ2NjY0NEU3MzE0NjJGNzMKUldSekwwWXg1MFJtMWpEaS92eUpad0hwazY5cHoxLzg3TWJBajVLZ1VGdEx0NWRVdU9YOWQrTFQK";

/// Домены, на которые разрешены запросы манифеста и подписи (только GitHub).
pub const ALLOWED_HOSTS: &[&str] = &[
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

pub const MANIFEST_SCHEMA: u32 = 1;
pub const MAX_MANIFEST_BYTES: usize = 64 * 1024;
pub const MAX_SIGNATURE_BYTES: usize = 8 * 1024;
pub const MAX_NOTES_CHARS: usize = 4000;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_REDIRECTS: usize = 5;

/// Разобранный и проверенный подписанный манифест обновления.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppUpdateManifest {
    schema: u32,
    version: String,
    pub_date: String,
    notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppUpdateStatus {
    /// Опубликована более новая версия (подпись манифеста проверена).
    UpdateAvailable,
    /// Установленная версия совпадает с опубликованной.
    UpToDate,
    /// Установленная версия новее опубликованной (понижение не предлагается).
    InstalledNewer,
    /// Проверка не удалась: сеть, HTTP, подпись или формат манифеста.
    Unavailable,
}

/// Итог проверки обновления App Hub для UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppUpdateReport {
    pub status: AppUpdateStatus,
    pub current_version: String,
    /// Версия из подписанного манифеста (только если подпись проверена).
    pub latest_version: Option<String>,
    pub published_at: Option<String>,
    pub notes: Option<String>,
    /// Фиксированная страница релизов официального репозитория.
    pub release_url: String,
    pub checked_at: String,
    pub signature_verified: bool,
    /// Причина, если проверка не удалась.
    pub message: Option<String>,
}

fn allowed_hosts() -> Vec<String> {
    ALLOWED_HOSTS.iter().map(|host| host.to_string()).collect()
}

fn unavailable(current_version: &str, message: impl Into<String>) -> AppUpdateReport {
    AppUpdateReport {
        status: AppUpdateStatus::Unavailable,
        current_version: current_version.to_string(),
        latest_version: None,
        published_at: None,
        notes: None,
        release_url: RELEASES_URL.to_string(),
        checked_at: clock::now_iso(),
        signature_verified: false,
        message: Some(message.into()),
    }
}

/// Минимум валидации манифеста после проверки подписи.
fn validate_manifest(bytes: &[u8]) -> Result<AppUpdateManifest, String> {
    let manifest: AppUpdateManifest = serde_json::from_slice(bytes)
        .map_err(|_| "Подписанный манифест обновления имеет неожиданный формат.".to_string())?;
    if manifest.schema != MANIFEST_SCHEMA {
        return Err(format!(
            "Неподдерживаемая версия схемы манифеста обновления: {} (ожидается {}).",
            manifest.schema, MANIFEST_SCHEMA
        ));
    }
    if VersionKey::parse(&manifest.version).is_none() {
        return Err("Версия в манифесте обновления не распознана надёжно.".to_string());
    }
    if manifest.pub_date.trim().is_empty()
        || manifest.pub_date.chars().count() > 64
        || manifest.pub_date.chars().any(|c| c.is_control())
    {
        return Err("Дата публикации в манифесте обновления некорректна.".to_string());
    }
    if manifest.notes.chars().count() > MAX_NOTES_CHARS
        || manifest
            .notes
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t')
    {
        return Err("Примечания к релизу в манифесте обновления некорректны.".to_string());
    }
    Ok(manifest)
}

/// Проверяет отсоединённую подпись Tauri (`latest.json.sig`: base64 от
/// minisign-подписи) над точными байтами манифеста.
pub fn verify_manifest_signature(
    manifest_bytes: &[u8],
    signature_b64: &str,
    public_key_b64: &str,
) -> Result<(), String> {
    let pub_text = STANDARD
        .decode(public_key_b64.trim())
        .map_err(|_| "Встроенный публичный ключ обновлений повреждён.".to_string())?;
    let pub_text = String::from_utf8(pub_text)
        .map_err(|_| "Встроенный публичный ключ обновлений некорректен.".to_string())?;
    let public_key = PublicKey::decode(&pub_text)
        .map_err(|_| "Встроенный публичный ключ обновлений некорректен.".to_string())?;

    let signature_b64 = signature_b64.trim();
    if signature_b64.is_empty() || signature_b64.len() > MAX_SIGNATURE_BYTES {
        return Err("Подпись манифеста обновления пуста или слишком велика.".to_string());
    }
    let sig_text = STANDARD
        .decode(signature_b64)
        .map_err(|_| "Подпись манифеста обновления повреждена (не base64).".to_string())?;
    let sig_text = String::from_utf8(sig_text)
        .map_err(|_| "Подпись манифеста обновления повреждена (не текст UTF-8).".to_string())?;
    let signature = Signature::decode(&sig_text)
        .map_err(|_| "Подпись манифеста обновления имеет неверный формат.".to_string())?;
    public_key
        .verify(manifest_bytes, &signature, false)
        .map_err(|_| "Подпись манифеста обновления не подтверждена встроенным ключом.".to_string())
}

async fn fetch_small(
    transport: &dyn Transport,
    raw_url: &str,
    allowed_hosts: &[String],
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    let mut current = policy::check_download_url(raw_url, allowed_hosts)?;
    for hop in 0..=MAX_REDIRECTS {
        let response = tokio::time::timeout(REQUEST_TIMEOUT, transport.get(current.as_str()))
            .await
            .map_err(|_| "превышено время ожидания".to_string())??;
        if matches!(response.status, 301 | 302 | 303 | 307 | 308) {
            if hop == MAX_REDIRECTS {
                return Err("слишком много перенаправлений".to_string());
            }
            let location = response
                .location
                .ok_or_else(|| format!("перенаправление HTTP {} без заголовка Location", response.status))?;
            let next = policy::resolve_redirect(&current, &location)?;
            policy::check_url_against_hosts(&next, allowed_hosts)?;
            current = next;
            continue;
        }
        if response.status != 200 {
            return Err(format!("сервер вернул HTTP {}", response.status));
        }
        if let Some(length) = response.content_length {
            if length > max_bytes as u64 {
                return Err(format!(
                    "ответ больше допустимого размера ({} байт)",
                    max_bytes
                ));
            }
        }
        let mut body = Vec::new();
        let mut stream = response.body;
        loop {
            let next = tokio::time::timeout(REQUEST_TIMEOUT, stream.next())
                .await
                .map_err(|_| "превышено время ожидания при чтении ответа".to_string())?;
            match next {
                None => break,
                Some(Err(error)) => return Err(format!("ошибка чтения ответа: {error}")),
                Some(Ok(chunk)) => {
                    if body.len() + chunk.len() > max_bytes {
                        return Err(format!(
                            "ответ больше допустимого размера ({} байт)",
                            max_bytes
                        ));
                    }
                    body.extend_from_slice(&chunk);
                }
            }
        }
        return Ok(body);
    }
    Err("слишком много перенаправлений".to_string())
}

/// Проверка с явными URL/ключом (для тестов и будущей смены канала).
pub async fn check_with_key(
    transport: &dyn Transport,
    current_version: &str,
    public_key_b64: &str,
    manifest_url: &str,
    signature_url: &str,
    allowed_hosts: &[String],
) -> Result<AppUpdateReport, String> {
    let manifest_bytes = fetch_small(transport, manifest_url, allowed_hosts, MAX_MANIFEST_BYTES)
        .await
        .map_err(|error| format!("Не удалось получить манифест обновления: {error}."))?;
    let signature_bytes =
        fetch_small(transport, signature_url, allowed_hosts, MAX_SIGNATURE_BYTES)
            .await
            .map_err(|error| format!("Не удалось получить подпись манифеста обновления: {error}."))?;
    let signature_text = std::str::from_utf8(&signature_bytes)
        .map_err(|_| "Подпись манифеста обновления повреждена (не текст UTF-8).".to_string())?;

    verify_manifest_signature(&manifest_bytes, signature_text, public_key_b64)?;
    let manifest = validate_manifest(&manifest_bytes)?;
    let ordering = compare_versions(&manifest.version, current_version.trim())
        .ok_or_else(|| "Не удалось надёжно сравнить версии App Hub.".to_string())?;
    let status = match ordering {
        Ordering::Greater => AppUpdateStatus::UpdateAvailable,
        Ordering::Equal => AppUpdateStatus::UpToDate,
        Ordering::Less => AppUpdateStatus::InstalledNewer,
    };

    Ok(AppUpdateReport {
        status,
        current_version: current_version.trim().to_string(),
        latest_version: Some(manifest.version),
        published_at: Some(manifest.pub_date),
        notes: Some(manifest.notes),
        release_url: RELEASES_URL.to_string(),
        checked_at: clock::now_iso(),
        signature_verified: true,
        message: None,
    })
}

/// Проверяет обновление App Hub по официальному подписанному манифесту.
/// Ошибки не возвращаются как исключение, а превращаются в статус `unavailable`.
pub async fn check_for_update(transport: &dyn Transport, current_version: &str) -> AppUpdateReport {
    let hosts = allowed_hosts();
    match check_with_key(
        transport,
        current_version,
        PUBLIC_KEY_B64,
        MANIFEST_URL,
        SIGNATURE_URL,
        &hosts,
    )
    .await
    {
        Ok(report) => report,
        Err(message) => unavailable(current_version, message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloads::transport::HttpResponse;
    use bytes::Bytes;
    use futures_util::stream;
    use std::collections::HashMap;
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Mutex;

    const TEST_MANIFEST: &[u8] = r#"{"schema":1,"version":"0.2.0","pub_date":"2026-12-27T18:00:00Z","notes":"Тест: исправления и улучшения."}"#.as_bytes();
    // Подпись TEST_MANIFEST ключом из PUBLIC_KEY_B64 (tauri signer sign --app-version 0.2.0).
    const TEST_SIG_REAL: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVSekwwWXg1MFJtMXVmQkZ3dDAxNVRWYW0wZlVWdHdZL2pXanJJbVJEUnNTSTdiZFN1bzJJVGpCWVlSeFJtcHFGNGg1dW40cTlDdjlPVndldHZ1WHAyWDBmR0U0S1IwV2dnPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4MzgwNjQ4CWZpbGU6dmFsaWQuanNvbgl2ZXJzaW9uOjAuMi4wCmRMYkRVTFdRaExDcm1vb0IwemdFWjdFdXRwVHYyTzgyUThIcW8rQ1RuTUlISWNjQk1LcVFMSTFhVXJTNWdjbisyd2tiQkhXQ0w1NjNYZUZvdjNFc0NnPT0K";
    // Отдельная тестовая пара ключей (не имеет отношения к релизному ключу).
    const OTHER_PUBLIC_KEY_B64: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDI4Q0NGQjE0MTdDRjBGMzcKUldRM0Q4OFhGUHZNS0pSSlpCRUVwY3IrdGtnL1N0azA0citnMVRHTnJ0aEY5Y0tOZjdCSWpxOFkK";
    const TEST_SIG_OTHER: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRM0Q4OFhGUHZNS01MazUrYVJDVC9JWEZPeWd0aGltWmlkbGVkL2sydDFkRUY1STZ3bmRkTVZPNFdCRkgxd1pReGpyT0hzakxKN3ZVZlBmYmRLVlJpd05BTHhiZHJlUGdBPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4MzgwNjU0CWZpbGU6dmFsaWQtb3RoZXIuanNvbgl2ZXJzaW9uOjAuMi4wCmNlR3NmTTRrZGVrQ1RxVWcvOHRESlYybDVWcGFjT0N4RkJBT2l5M0pzd1FleG9LeXJFRUlHMkpvcTJDdVVlU1lvNUxsSjhNQ0JRTDJXbEtha2ZscEFBPT0K";
    const BAD_VERSION_MANIFEST: &[u8] =
        r#"{"schema":1,"version":"latest","pub_date":"2026-12-27T18:00:00Z","notes":"x"}"#.as_bytes();
    const BAD_VERSION_SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVSekwwWXg1MFJtMXNCWDJaSS9JdE5rclp4YmZRd1RzMzNWTXZ6SkYrRUplZWkwMzZ2bythSE0vcHppSjBhejN5eHpmb2YxVXMvMlFTOWh0c2ZWeVYza3ZPb1ZTTnNzWmdnPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4MzgwNjUwCWZpbGU6YmFkLXZlcnNpb24uanNvbgl2ZXJzaW9uOjAuMi4wCnNYRWdGZUZoajROTmEyR0R0SS9XQjFucThmZE1tdEU3MFRYUzRZSmtJS25kMEhNSmtWaDR5S3FuZ2txVEgvNmQxanVZU0R0OTduaVhMaUtIMHhEN0NnPT0K";
    const BAD_SCHEMA_MANIFEST: &[u8] =
        r#"{"schema":2,"version":"0.2.0","pub_date":"2026-12-27T18:00:00Z","notes":"x"}"#.as_bytes();
    const BAD_SCHEMA_SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVSekwwWXg1MFJtMW41aDNjV094Qm9nVUZxNFkwVUVHODl1V3NQRlJRSS9oeXAvOEh6Yk5tOTJBdXRzbEVrNzBxaEVHOUtyUEpsT25kVGZhbTZsVFB5dmdQUEVOODZjUkFBPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4MzgwNjUxCWZpbGU6YmFkLXNjaGVtYS5qc29uCXZlcnNpb246MC4yLjAKaG81Z0E4WXhVWE9yc0hsVy9WMXB4eENUTXhvT2wrSzdWVmh2Z1JZdkJUNGpDOXZ2cVl4TWt1WlJ0VW12YkJXSkUrNm1CekVjb1hhSjBrTkZrUWJVQ2c9PQo=";

    #[derive(Clone)]
    enum Reply {
        Ok {
            status: u16,
            location: Option<&'static str>,
            body: Vec<u8>,
        },
        Err(&'static str),
    }

    fn ok(body: &[u8]) -> Reply {
        Reply::Ok {
            status: 200,
            location: None,
            body: body.to_vec(),
        }
    }

    fn redirect(location: &'static str) -> Reply {
        Reply::Ok {
            status: 302,
            location: Some(location),
            body: Vec::new(),
        }
    }

    struct MockTransport {
        calls: Mutex<Vec<String>>,
        routes: HashMap<String, Reply>,
    }

    impl MockTransport {
        fn new(routes: &[(&str, Reply)]) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                routes: routes
                    .iter()
                    .map(|(url, reply)| (url.to_string(), reply.clone()))
                    .collect(),
            }
        }

        fn with_manifest(reply: Reply, signature: Reply) -> Self {
            Self::new(&[
                (MANIFEST_URL, reply),
                (SIGNATURE_URL, signature),
            ])
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl Transport for MockTransport {
        fn get<'a>(
            &'a self,
            url: &'a str,
        ) -> Pin<Box<dyn Future<Output = Result<HttpResponse, String>> + Send + 'a>> {
            Box::pin(async move {
                self.calls.lock().unwrap().push(url.to_string());
                let reply = self
                    .routes
                    .get(url)
                    .cloned()
                    .unwrap_or(Reply::Err("неожиданный URL запроса"));
                match reply {
                    Reply::Err(message) => Err(message.to_string()),
                    Reply::Ok {
                        status,
                        location,
                        body,
                    } => Ok(HttpResponse {
                        status,
                        location: location.map(str::to_string),
                        content_length: Some(body.len() as u64),
                        body: stream::iter(vec![Ok::<Bytes, String>(Bytes::from(body))]).boxed(),
                    }),
                }
            })
        }
    }

    async fn run_real(transport: &MockTransport) -> AppUpdateReport {
        check_for_update(transport, "0.1.0").await
    }

    async fn run_other(transport: &MockTransport, current: &str) -> Result<AppUpdateReport, String> {
        let hosts = allowed_hosts();
        check_with_key(
            transport,
            current,
            OTHER_PUBLIC_KEY_B64,
            MANIFEST_URL,
            SIGNATURE_URL,
            &hosts,
        )
        .await
    }

    #[tokio::test]
    async fn embedded_key_verifies_real_tauri_signature_and_reports_update() {
        let transport = MockTransport::with_manifest(ok(TEST_MANIFEST), ok(TEST_SIG_REAL.as_bytes()));
        let report = run_real(&transport).await;
        assert_eq!(report.status, AppUpdateStatus::UpdateAvailable, "{report:?}");
        assert!(report.signature_verified);
        assert_eq!(report.current_version, "0.1.0");
        assert_eq!(report.latest_version.as_deref(), Some("0.2.0"));
        assert_eq!(report.published_at.as_deref(), Some("2026-12-27T18:00:00Z"));
        assert!(report.notes.as_deref().unwrap().contains("исправления"));
        assert_eq!(report.release_url, RELEASES_URL);
        assert!(report.message.is_none());
        // Только манифест и подпись: никаких установщиков и других URL.
        assert_eq!(transport.calls(), vec![MANIFEST_URL.to_string(), SIGNATURE_URL.to_string()]);
    }

    #[tokio::test]
    async fn version_comparison_statuses() {
        let up_to_date = MockTransport::with_manifest(ok(TEST_MANIFEST), ok(TEST_SIG_OTHER.as_bytes()));
        let report = run_other(&up_to_date, "0.2.0").await.unwrap();
        assert_eq!(report.status, AppUpdateStatus::UpToDate);
        assert!(report.signature_verified);
        assert_eq!(report.latest_version.as_deref(), Some("0.2.0"));

        let newer_local = MockTransport::with_manifest(ok(TEST_MANIFEST), ok(TEST_SIG_OTHER.as_bytes()));
        let report = run_other(&newer_local, "0.3.0").await.unwrap();
        assert_eq!(report.status, AppUpdateStatus::InstalledNewer);
        assert_eq!(report.message, None);
    }

    #[tokio::test]
    async fn tampered_manifest_is_rejected_before_json_parsing() {
        let tampered = br#"{"schema":1,"version":"9.9.9","pub_date":"2026-12-27T18:00:00Z","notes":"x"}"#;
        let transport =
            MockTransport::with_manifest(ok(tampered), ok(TEST_SIG_OTHER.as_bytes()));
        let report = run_other(&transport, "0.1.0").await.unwrap_err();
        assert!(report.to_lowercase().contains("подпись"), "{report}");

        let not_json =
            MockTransport::with_manifest(ok(b"not json"), ok(TEST_SIG_OTHER.as_bytes()));
        let error = run_other(&not_json, "0.1.0").await.unwrap_err();
        assert!(error.to_lowercase().contains("подпись"), "{error}");
        assert!(!error.contains("формат манифеста"), "{error}");

        // Через check_for_update ошибка превращается в unavailable без утечки полей.
        let transport = MockTransport::new(&[
            (MANIFEST_URL, ok(br#"{"schema":1,"version":"9.9.9","pub_date":"x","notes":""}"#)),
            (SIGNATURE_URL, ok(TEST_SIG_REAL.as_bytes())),
        ]);
        let report = run_real(&transport).await;
        assert_eq!(report.status, AppUpdateStatus::Unavailable);
        assert!(!report.signature_verified);
        assert_eq!(report.latest_version, None);
        assert!(report.message.unwrap().to_lowercase().contains("подпись"));
    }

    #[tokio::test]
    async fn wrong_key_is_rejected() {
        let transport = MockTransport::with_manifest(ok(TEST_MANIFEST), ok(TEST_SIG_OTHER.as_bytes()));
        let report = run_real(&transport).await;
        assert_eq!(report.status, AppUpdateStatus::Unavailable);
        assert!(!report.signature_verified);
        assert_eq!(report.latest_version, None);
        assert!(report.message.unwrap().contains("не подтверждена"));
    }

    #[tokio::test]
    async fn signed_but_invalid_version_or_schema_is_rejected() {
        let manifest = MockTransport::with_manifest(ok(BAD_VERSION_MANIFEST), ok(BAD_VERSION_SIG.as_bytes()));
        let report = run_real(&manifest).await;
        assert_eq!(report.status, AppUpdateStatus::Unavailable);
        assert!(report.message.unwrap().contains("не распознана"));

        let schema = MockTransport::with_manifest(ok(BAD_SCHEMA_MANIFEST), ok(BAD_SCHEMA_SIG.as_bytes()));
        let report = run_real(&schema).await;
        assert_eq!(report.status, AppUpdateStatus::Unavailable);
        assert!(report.message.unwrap().contains("схемы"));
    }

    #[tokio::test]
    async fn redirects_are_checked_against_allowed_hosts() {
        let foreign = MockTransport::with_manifest(
            redirect("https://evil.example/latest.json"),
            ok(TEST_SIG_REAL.as_bytes()),
        );
        let report = run_real(&foreign).await;
        assert_eq!(report.status, AppUpdateStatus::Unavailable);
        assert!(report.message.unwrap().contains("не входит в список разрешённых"));
        assert_eq!(foreign.calls(), vec![MANIFEST_URL.to_string()]);

        let cdn_url = "https://objects.githubusercontent.com/apphub/latest.json";
        let allowed = MockTransport::new(&[
            (MANIFEST_URL, redirect(cdn_url)),
            (cdn_url, ok(TEST_MANIFEST)),
            (SIGNATURE_URL, ok(TEST_SIG_REAL.as_bytes())),
        ]);
        let report = run_real(&allowed).await;
        assert_eq!(report.status, AppUpdateStatus::UpdateAvailable);
        assert_eq!(
            allowed.calls(),
            vec![MANIFEST_URL.to_string(), cdn_url.to_string(), SIGNATURE_URL.to_string()]
        );
    }

    #[tokio::test]
    async fn http_errors_oversize_and_network_failures_become_unavailable() {
        let missing = MockTransport::with_manifest(
            Reply::Ok { status: 404, location: None, body: Vec::new() },
            ok(TEST_SIG_REAL.as_bytes()),
        );
        let report = run_real(&missing).await;
        assert_eq!(report.status, AppUpdateStatus::Unavailable);
        assert!(report.message.unwrap().contains("HTTP 404"));
        assert_eq!(missing.calls(), vec![MANIFEST_URL.to_string()]);

        let oversized = MockTransport::with_manifest(
            ok(&vec![b'x'; MAX_MANIFEST_BYTES + 1]),
            ok(TEST_SIG_REAL.as_bytes()),
        );
        let report = run_real(&oversized).await;
        assert!(report.message.unwrap().contains("больше допустимого размера"));

        let network = MockTransport::with_manifest(Reply::Err("нет соединения"), ok(TEST_SIG_REAL.as_bytes()));
        let report = run_real(&network).await;
        let message = report.message.unwrap();
        assert!(message.contains("Не удалось получить манифест обновления"), "{message}");
        assert!(message.contains("нет соединения"), "{message}");
        assert_eq!(network.calls(), vec![MANIFEST_URL.to_string()]);
    }

    #[tokio::test]
    async fn signature_download_failure_is_reported() {
        let transport = MockTransport::with_manifest(
            ok(TEST_MANIFEST),
            Reply::Ok { status: 404, location: None, body: Vec::new() },
        );
        let report = run_real(&transport).await;
        assert_eq!(report.status, AppUpdateStatus::Unavailable);
        let message = report.message.unwrap();
        assert!(message.contains("подпись"), "{message}");
        assert!(message.contains("HTTP 404"), "{message}");
    }

    #[test]
    fn validate_manifest_accepts_crlf_notes_and_rejects_other_controls() {
        let manifest = validate_manifest(
            br#"{"schema":1,"version":"0.2.0","pub_date":"2026-12-27T18:00:00Z","notes":"a\r\nb\tc"}"#,
        )
        .expect("CRLF и табуляция в заметках допустимы");
        assert_eq!(manifest.notes, "a\r\nb\tc");

        let error = validate_manifest(
            br#"{"schema":1,"version":"0.2.0","pub_date":"2026-12-27T18:00:00Z","notes":"a\u0007b"}"#,
        )
        .expect_err("управляющий символ BEL должен отклоняться");
        assert!(error.contains("Примечания"), "{error}");
    }

    #[test]
    fn embedded_constants_point_to_official_github_and_key_is_well_formed() {
        assert_eq!(RELEASES_URL, "https://github.com/dengi4254-stack/AppHub/releases/latest");
        assert!(MANIFEST_URL.starts_with("https://github.com/dengi4254-stack/AppHub/releases/latest/download/"));
        assert!(SIGNATURE_URL.ends_with("latest.json.sig"));
        let hosts = allowed_hosts();
        for url in [MANIFEST_URL, SIGNATURE_URL, RELEASES_URL] {
            let parsed = policy::check_download_url(url, &hosts).expect("URL должен проходить политику");
            assert_eq!(parsed.scheme(), "https");
        }
        let error = verify_manifest_signature(b"x", "not-base64!!!", PUBLIC_KEY_B64).unwrap_err();
        assert!(error.contains("повреждена"), "{error}");
        let error = verify_manifest_signature(b"x", TEST_SIG_REAL, "not-base64!!!").unwrap_err();
        assert!(error.contains("ключ"), "{error}");
    }
}

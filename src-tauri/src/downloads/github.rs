//! Получение метаданных релиза GitHub Releases по официальному API.
//!
//! Используется только для пакетов с источником `github_release`: движок
//! запрашивает `api.github.com/repos/{owner}/{repo}/releases/latest` (или
//! конкретный тег), находит файл с точным именем `asset_name` и возвращает
//! его официальный URL загрузки, размер и SHA-256 из поля `digest` (если
//! GitHub его опубликовал). Все шаги проверяются политикой доменов.

use super::integrity::is_sha256_hex;
use super::policy;
use super::transport::{ByteStream, Transport};
use futures_util::StreamExt;
use serde::Deserialize;
use std::time::Duration;

const MAX_METADATA_BYTES: usize = 2 * 1024 * 1024;
const MAX_METADATA_REDIRECTS: usize = 3;
const METADATA_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedAsset {
    pub tag: String,
    pub url: String,
    pub size_bytes: Option<u64>,
    /// SHA-256 из поля `digest` релиза GitHub (`sha256:<hex>`), если опубликован.
    pub digest_sha256: Option<String>,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    #[serde(default)]
    size: Option<u64>,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

fn encode_path_segment(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(*byte as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

fn parse_digest(digest: Option<&str>) -> Option<String> {
    let digest = digest?.trim();
    let hex = digest.strip_prefix("sha256:").or_else(|| digest.strip_prefix("SHA256:"))?;
    let hex = hex.trim().to_ascii_lowercase();
    if is_sha256_hex(&hex) {
        Some(hex)
    } else {
        None
    }
}

async fn read_limited(mut stream: ByteStream, limit: usize) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    loop {
        let next = tokio::time::timeout(METADATA_TIMEOUT, stream.next())
            .await
            .map_err(|_| "Превышено время ожидания ответа GitHub API.".to_string())?;
        match next {
            None => break,
            Some(Err(error)) => return Err(format!("Ошибка чтения ответа GitHub API: {error}")),
            Some(Ok(chunk)) => {
                if body.len() + chunk.len() > limit {
                    return Err(format!(
                        "Ответ GitHub API больше допустимого размера ({} байт).",
                        limit
                    ));
                }
                body.extend_from_slice(&chunk);
            }
        }
    }
    Ok(body)
}

/// Запрашивает метаданные релиза и возвращает выбранный файл.
///
/// `tag = None` — последний стабильный релиз; `Some(tag)` — конкретный тег.
pub async fn resolve_github_asset(
    transport: &dyn Transport,
    allowed_hosts: &[String],
    repo: &str,
    tag: Option<&str>,
    asset_name: &str,
) -> Result<ResolvedAsset, String> {
    let api_url = match tag {
        Some(tag) => format!(
            "https://api.github.com/repos/{repo}/releases/tags/{}",
            encode_path_segment(tag)
        ),
        None => format!("https://api.github.com/repos/{repo}/releases/latest"),
    };

    let mut current = policy::check_download_url(&api_url, allowed_hosts)?;
    let mut body: Option<Vec<u8>> = None;
    for hop in 0..=MAX_METADATA_REDIRECTS {
        let response = transport.get(current.as_str()).await?;
        if matches!(response.status, 301 | 302 | 303 | 307 | 308) {
            if hop == MAX_METADATA_REDIRECTS {
                return Err("Слишком много перенаправлений GitHub API.".to_string());
            }
            let location = response
                .location
                .ok_or_else(|| format!("Перенаправление GitHub API (HTTP {}) без заголовка Location.", response.status))?;
            let next = policy::resolve_redirect(&current, &location)?;
            policy::check_url_against_hosts(&next, allowed_hosts)?;
            current = next;
            continue;
        }
        if response.status != 200 {
            return Err(format!(
                "GitHub API вернул HTTP {} для запроса релиза {repo}.",
                response.status
            ));
        }
        body = Some(read_limited(response.body, MAX_METADATA_BYTES).await?);
        break;
    }
    let body = body.ok_or_else(|| "GitHub API не вернул данные релиза.".to_string())?;

    let release: GhRelease = serde_json::from_slice(&body)
        .map_err(|error| format!("Некорректный ответ GitHub API о релизе {repo}: {error}"))?;
    if release.draft {
        return Err(format!("Релиз {repo} помечен как черновик — загрузка не выполняется."));
    }
    if tag.is_none() && release.prerelease {
        return Err(format!(
            "Последний релиз {repo} помечен как предрелиз — укажите стабильный тег в описании пакета."
        ));
    }

    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == asset_name)
        .ok_or_else(|| {
            let available: Vec<&str> = release
                .assets
                .iter()
                .take(6)
                .map(|asset| asset.name.as_str())
                .collect();
            if available.is_empty() {
                format!(
                    "В релизе {repo} (тег {}) нет файлов — ожидался «{asset_name}».",
                    release.tag_name
                )
            } else {
                format!(
                    "В релизе {repo} (тег {}) нет файла «{asset_name}». Доступные файлы: {}.",
                    release.tag_name,
                    available.join(", ")
                )
            }
        })?;

    let download_url = policy::check_download_url(&asset.browser_download_url, allowed_hosts).map_err(|error| {
        format!(
            "Ссылка на файл «{}» в релизе {} отклонена: {error}",
            asset.name, release.tag_name
        )
    })?;

    Ok(ResolvedAsset {
        tag: release.tag_name,
        url: download_url.to_string(),
        size_bytes: asset.size.filter(|size| *size > 0),
        digest_sha256: parse_digest(asset.digest.as_deref()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_tags_and_parses_digests() {
        assert_eq!(encode_path_segment("v1.2.3-beta+1"), "v1.2.3-beta%2B1");
        assert_eq!(encode_path_segment("release/2026"), "release%2F2026");
        assert_eq!(
            parse_digest(Some(&format!("sha256:{}", "A".repeat(64)))),
            Some("a".repeat(64))
        );
        assert_eq!(parse_digest(Some("sha256:abc")), None);
        assert_eq!(parse_digest(Some("md5:abc")), None);
        assert_eq!(parse_digest(None), None);
    }
}

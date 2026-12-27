//! Политика безопасной загрузки: только HTTPS, только домены официального
//! источника, без логина/пароля в URL, без нестандартных портов и IP-адресов.
//!
//! Проверка выполняется и для исходного URL, и для каждого перенаправления:
//! редирект на домен, не входящий в список разрешённых для пакета, блокируется.

use url::{Host, Url};

/// Максимум перенаправлений (каждый шаг проверяется отдельно).
pub const MAX_REDIRECTS: usize = 5;

/// Проверяет, что строка — корректный HTTPS-URL без учётных данных,
/// нестандартного порта, IP-адреса и локального имени хоста.
pub fn validate_https_url(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw.trim()).map_err(|error| format!("некорректный URL: {error}"))?;
    if url.scheme() != "https" {
        return Err(format!(
            "разрешён только https, получено «{}»",
            url.scheme()
        ));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("URL не должен содержать логин или пароль".to_string());
    }
    if let Some(port) = url.port() {
        if port != 443 {
            return Err(format!("нестандартный порт {port} запрещён"));
        }
    }
    let host = url
        .host_str()
        .ok_or_else(|| "в URL нет имени хоста".to_string())?;
    validate_hostname(host)?;
    Ok(url)
}

/// Проверяет имя хоста: полное доменное имя, не IP-адрес, не localhost.
pub fn validate_hostname(host: &str) -> Result<(), String> {
    let host = host.trim().trim_end_matches('.');
    if host.is_empty() {
        return Err("пустое имя хоста".to_string());
    }
    if host.eq_ignore_ascii_case("localhost")
        || host.to_ascii_lowercase().ends_with(".localhost")
        || host.to_ascii_lowercase().ends_with(".local")
    {
        return Err(format!("локальный хост «{host}» запрещён"));
    }
    // IP-адрес в любом виде (IPv4, IPv6, десятичные формы) не является доменом.
    if host.parse::<std::net::IpAddr>().is_ok()
        || matches!(Host::parse(host), Ok(Host::Ipv4(_)) | Ok(Host::Ipv6(_)))
    {
        return Err(format!(
            "IP-адрес «{host}» запрещён — нужен домен официального источника"
        ));
    }
    if !host.contains('.') {
        return Err(format!("имя хоста «{host}» должно быть полным доменным именем"));
    }
    if host.len() > 253 {
        return Err(format!("слишком длинное имя хоста «{host}»"));
    }
    for label in host.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(format!("некорректное имя хоста «{host}»"));
        }
    }
    Ok(())
}

/// Входит ли хост в список разрешённых (точное совпадение без учёта регистра).
pub fn is_host_allowed(host: &str, allowed: &[String]) -> bool {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    allowed
        .iter()
        .any(|item| item.trim().trim_end_matches('.').eq_ignore_ascii_case(&host))
}

/// Проверяет URL для пакета: HTTPS + хост из списка разрешённых.
pub fn check_url_against_hosts(raw_url: &Url, allowed: &[String]) -> Result<(), String> {
    if raw_url.scheme() != "https" {
        return Err(format!(
            "разрешён только https, получено «{}»",
            raw_url.scheme()
        ));
    }
    let host = raw_url
        .host_str()
        .ok_or_else(|| "в URL нет имени хоста".to_string())?;
    validate_hostname(host)?;
    if !is_host_allowed(host, allowed) {
        return Err(format!(
            "домен «{host}» не входит в список разрешённых для этого пакета"
        ));
    }
    Ok(())
}

/// Разрешает относительный `Location` относительно текущего URL.
pub fn resolve_redirect(base: &Url, location: &str) -> Result<Url, String> {
    let location = location.trim();
    if location.is_empty() {
        return Err("пустой заголовок Location в перенаправлении".to_string());
    }
    base.join(location)
        .map_err(|error| format!("некорректный адрес перенаправления: {error}"))
}

/// Полная проверка шага загрузки: разбор URL, HTTPS и белый список доменов.
pub fn check_download_url(raw: &str, allowed: &[String]) -> Result<Url, String> {
    let url = validate_https_url(raw)?;
    check_url_against_hosts(&url, allowed)?;
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hosts(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn accepts_https_url_on_allowed_host() {
        let allowed = hosts(&["github.com", "objects.githubusercontent.com"]);
        let url = check_download_url("https://github.com/owner/repo/releases/download/v1/app.zip", &allowed)
            .expect("https и разрешённый домен");
        assert_eq!(url.host_str(), Some("github.com"));

        let upper = check_download_url("https://GitHub.com:443/owner/repo", &allowed).unwrap();
        assert_eq!(upper.host_str(), Some("github.com"));
        assert_eq!(upper.port(), None);
    }

    #[test]
    fn rejects_plain_http_and_other_schemes() {
        let allowed = hosts(&["github.com"]);
        for raw in [
            "http://github.com/owner/repo/app.zip",
            "ftp://github.com/app.zip",
            "file:///C:/Windows/System32/calc.exe",
            "data:text/plain,hello",
        ] {
            let error = check_download_url(raw, &allowed).expect_err("схема должна отклоняться");
            assert!(
                error.contains("https") || error.contains("некорректный URL"),
                "{raw} → {error}"
            );
        }
    }

    #[test]
    fn rejects_host_outside_allowlist_and_lookalikes() {
        let allowed = hosts(&["github.com"]);
        for raw in [
            "https://evil.example/app.zip",
            "https://github.com.evil.example/app.zip",
            "https://notgithub.com/app.zip",
            "https://raw.githubusercontent.com/owner/repo/main/app.zip",
        ] {
            let error = check_download_url(raw, &allowed).expect_err("чужой домен запрещён");
            assert!(error.contains("не входит в список разрешённых"), "{raw} → {error}");
        }
    }

    #[test]
    fn rejects_credentials_ports_and_ip_hosts() {
        let allowed = hosts(&["github.com"]);
        let error = check_download_url("https://user:pass@github.com/app.zip", &allowed);
        assert!(error.unwrap_err().contains("логин или пароль"));

        let error = check_download_url("https://github.com:8443/app.zip", &allowed);
        assert!(error.unwrap_err().contains("нестандартный порт"));

        for raw in [
            "https://127.0.0.1/app.zip",
            "https://10.0.0.5/app.zip",
            "https://[::1]/app.zip",
            "https://localhost/app.zip",
            "https://printer.local/app.zip",
        ] {
            let error = check_download_url(raw, &hosts(&["127.0.0.1", "10.0.0.5", "localhost", "printer.local"]))
                .expect_err("IP и локальные имена запрещены даже при явном указании");
            assert!(
                error.contains("запрещён"),
                "{raw} → {error}"
            );
        }
    }

    #[test]
    fn error_messages_do_not_leak_credentials_tokens_or_full_url() {
        let allowed = hosts(&["github.com"]);
        for raw in [
            "https://user:super-secret-token@github.com/app.zip",
            "https://user:super-secret-token@evil.example/app.zip?token=abc123",
            "http://github.com/app.zip?token=abc123",
            "https://github.com:8443/app.zip?token=abc123",
        ] {
            let error = check_download_url(raw, &allowed).expect_err("URL должен отклоняться");
            assert!(!error.contains("super-secret-token"), "{raw} → {error}");
            assert!(!error.contains("abc123"), "{raw} → {error}");
            assert!(!error.contains("user:"), "{raw} → {error}");
        }
        let error = validate_https_url("not a url with secret-token-xyz").unwrap_err();
        assert!(!error.contains("secret-token-xyz"), "{error}");
        let error = resolve_redirect(
            &Url::parse("https://github.com/app.zip").unwrap(),
            "http://[bad-url?token=abc123",
        )
        .unwrap_err();
        assert!(!error.contains("abc123"), "{error}");
    }

    #[test]
    fn resolves_redirects_relative_to_current_url() {
        let base = Url::parse("https://github.com/owner/repo/releases/download/v1/app.zip").unwrap();
        let absolute = resolve_redirect(&base, "https://objects.githubusercontent.com/abc").unwrap();
        assert_eq!(absolute.host_str(), Some("objects.githubusercontent.com"));
        let relative = resolve_redirect(&base, "/owner/repo/releases/download/v2/app.zip").unwrap();
        assert_eq!(
            relative.as_str(),
            "https://github.com/owner/repo/releases/download/v2/app.zip"
        );
        assert!(resolve_redirect(&base, "").is_err());
    }

    #[test]
    fn validates_hostnames() {
        assert!(validate_hostname("github.com").is_ok());
        assert!(validate_hostname("objects.githubusercontent.com").is_ok());
        assert!(validate_hostname("-bad.example").is_err());
        assert!(validate_hostname("bad_.example").is_err());
        assert!(validate_hostname("nodot").is_err());
        assert!(validate_hostname("1.2.3.4").is_err());
    }
}

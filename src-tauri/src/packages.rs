//! Индекс пакетов (`catalog/packages.json`): описания установочных файлов и
//! правила их безопасного получения.
//!
//! В поставке индекс наполнен из официальных GitHub Releases каталога;
//! ручная установка проверена только для `zoxide` и `FilesMate`, остальные
//! записи помечены в `notes` как тестовый индекс. Записи добавляются только
//! после проверки официальных источников (SHA-256 и официальный релиз).
//!
//! Поддерживаются два источника:
//! - `direct` — официальная прямая HTTPS-ссылка; в `hosts` перечислены домены
//!   источника и его CDN, которым разрешены ссылка и перенаправления;
//! - `github_release` — релиз GitHub (`repo`, необязательный `tag`, точное имя
//!   файла `asset_name`); URL получается через официальный API GitHub.

use crate::downloads::integrity::{is_sha256_hex, sha256_hex};
use crate::downloads::policy;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

pub const PACKAGES_SCHEMA_VERSION: &str = "0.1.0-draft";
pub const PACKAGE_INDEX_FILE: &str = "packages.json";
/// Разрешённые домены для источника `github_release` (API, сайт, CDN файлов).
pub const GITHUB_ALLOWED_HOSTS: [&str; 4] = [
    "github.com",
    "api.github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackageKind {
    PortableZip,
    PortableExe,
    Exe,
    Msi,
    Msix,
    Other,
}

impl PackageKind {
    pub fn code(self) -> &'static str {
        match self {
            PackageKind::PortableZip => "portable_zip",
            PackageKind::PortableExe => "portable_exe",
            PackageKind::Exe => "exe",
            PackageKind::Msi => "msi",
            PackageKind::Msix => "msix",
            PackageKind::Other => "other",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "portable_zip" => Some(PackageKind::PortableZip),
            "portable_exe" => Some(PackageKind::PortableExe),
            "exe" => Some(PackageKind::Exe),
            "msi" => Some(PackageKind::Msi),
            "msix" => Some(PackageKind::Msix),
            "other" => Some(PackageKind::Other),
            _ => None,
        }
    }

    /// Portable-пакет устанавливается в папку App Hub без запуска установщика.
    pub fn is_portable(self) -> bool {
        matches!(self, PackageKind::PortableZip | PackageKind::PortableExe)
    }

    /// Расширение файла для сохранения загрузки.
    pub fn extension(self) -> &'static str {
        match self {
            PackageKind::PortableZip => "zip",
            PackageKind::PortableExe | PackageKind::Exe => "exe",
            PackageKind::Msi => "msi",
            PackageKind::Msix => "msix",
            PackageKind::Other => "bin",
        }
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            PackageKind::PortableZip => "Portable ZIP",
            PackageKind::PortableExe => "Portable EXE",
            PackageKind::Exe => "EXE-установщик",
            PackageKind::Msi => "MSI-установщик",
            PackageKind::Msix => "MSIX-пакет",
            PackageKind::Other => "Другой файл",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackageArchitecture {
    X64,
    Arm64,
    X86,
}

impl PackageArchitecture {
    pub fn label(self) -> &'static str {
        match self {
            PackageArchitecture::X64 => "x64",
            PackageArchitecture::Arm64 => "arm64",
            PackageArchitecture::X86 => "x86",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PackageSource {
    /// Официальная прямая HTTPS-ссылка. `hosts` — домены, которым разрешены
    /// ссылка и все перенаправления (например, сайт проекта и его CDN).
    Direct { url: String, hosts: Vec<String> },
    /// Релиз GitHub: файл с точным именем `asset_name` в последнем релизе
    /// или в релизе с тегом `tag`.
    #[serde(rename = "github_release")]
    GitHubRelease {
        repo: String,
        #[serde(default)]
        tag: Option<String>,
        asset_name: String,
    },
}

impl PackageSource {
    /// Домены, которым разрешены запросы для этого пакета.
    pub fn allowed_hosts(&self) -> Vec<String> {
        match self {
            PackageSource::Direct { hosts, .. } => hosts
                .iter()
                .map(|host| host.trim().trim_end_matches('.').to_ascii_lowercase())
                .collect(),
            PackageSource::GitHubRelease { .. } => {
                GITHUB_ALLOWED_HOSTS.iter().map(|host| host.to_string()).collect()
            }
        }
    }

    /// Исходная официальная страница (для журнала и карточки) — до разрешения
    /// редиректов и API GitHub.
    pub fn source_page_url(&self) -> String {
        match self {
            PackageSource::Direct { url, .. } => url.trim().to_string(),
            PackageSource::GitHubRelease { repo, tag, .. } => match tag
                .as_deref()
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
            {
                Some(tag) => format!("https://github.com/{repo}/releases/tag/{tag}"),
                None => format!("https://github.com/{repo}/releases/latest"),
            },
        }
    }

    pub fn is_github_release(&self) -> bool {
        matches!(self, PackageSource::GitHubRelease { .. })
    }

    /// Имя файла из официального источника (для `portable_exe` — имя
    /// исполняемого файла, которое будет сохранено в папке установки).
    pub fn file_name_hint(&self) -> Option<String> {
        let raw = match self {
            PackageSource::Direct { url, .. } => url
                .split(['?', '#'])
                .next()
                .map(|path| path.rsplit('/').next().unwrap_or(""))
                .unwrap_or(""),
            PackageSource::GitHubRelease { asset_name, .. } => asset_name.trim(),
        };
        let name = raw.trim();
        if name.is_empty() || name == "." || name == ".." {
            None
        } else {
            Some(name.to_string())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageSpec {
    pub id: String,
    pub app_id: String,
    #[serde(default)]
    pub title: String,
    pub kind: PackageKind,
    pub architecture: PackageArchitecture,
    #[serde(default)]
    pub version: String,
    pub source: PackageSource,
    #[serde(default)]
    pub size_bytes: Option<u64>,
    #[serde(default)]
    pub sha256: Option<String>,
    /// Для `portable_zip`: относительный путь к запускаемому файлу внутри архива.
    #[serde(default)]
    pub executable: Option<String>,
    /// Необязательные заметки к версии/релизу для экрана обновления.
    #[serde(default)]
    pub release_notes: Option<String>,
    /// Необязательная лицензия пакета/версии — для предупреждения об изменении.
    #[serde(default)]
    pub license: Option<String>,
    /// Для `portable_zip`: относительные пути пользовательской конфигурации
    /// внутри папки установки, которые можно предложить сохранить в резервную
    /// копию при обновлении (только с явного согласия пользователя).
    #[serde(default)]
    pub config_paths: Vec<String>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageManifest {
    pub schema_version: String,
    #[serde(default)]
    pub generated_at: String,
    #[serde(default)]
    pub source_date: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub packages: Vec<PackageSpec>,
}

/// Сведения об индексе пакетов для интерфейса.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PackageIndexInfo {
    pub schema_version: String,
    pub generated_at: String,
    pub source_date: String,
    pub notes: String,
    pub count: u32,
    pub source_path: String,
    pub sha256: String,
    /// Ошибка загрузки/валидации индекса (индекс при этом пуст).
    pub error: Option<String>,
}

/// Загруженный индекс пакетов (в памяти приложения).
#[derive(Debug, Clone, Default)]
pub struct PackageIndex {
    pub manifest: Option<PackageManifest>,
    pub info: PackageIndexInfo,
}

impl PackageIndex {
    pub fn from_manifest(manifest: PackageManifest, source_path: &str, sha256: &str) -> Self {
        let info = PackageIndexInfo {
            schema_version: manifest.schema_version.clone(),
            generated_at: manifest.generated_at.clone(),
            source_date: manifest.source_date.clone(),
            notes: manifest.notes.clone(),
            count: manifest.packages.len() as u32,
            source_path: source_path.to_string(),
            sha256: sha256.to_string(),
            error: None,
        };
        Self {
            manifest: Some(manifest),
            info,
        }
    }

    /// Индекс из готовых описаний (для тестов).
    pub fn from_specs_for_test(packages: Vec<PackageSpec>) -> Self {
        Self::from_manifest(
            PackageManifest {
                schema_version: PACKAGES_SCHEMA_VERSION.to_string(),
                generated_at: String::new(),
                source_date: String::new(),
                notes: String::new(),
                packages,
            },
            "test://packages.json",
            "",
        )
    }

    pub fn empty() -> Self {
        Self {
            manifest: None,
            info: PackageIndexInfo {
                schema_version: PACKAGES_SCHEMA_VERSION.to_string(),
                ..Default::default()
            },
        }
    }

    pub fn failed(message: String) -> Self {
        let mut index = Self::empty();
        index.info.error = Some(message);
        index
    }

    pub fn packages(&self) -> &[PackageSpec] {
        self.manifest
            .as_ref()
            .map(|manifest| manifest.packages.as_slice())
            .unwrap_or(&[])
    }

    pub fn find(&self, id: &str) -> Option<&PackageSpec> {
        self.packages().iter().find(|spec| spec.id == id)
    }

    pub fn for_app(&self, app_id: &str) -> Vec<PackageSpec> {
        self.packages()
            .iter()
            .filter(|spec| spec.app_id == app_id)
            .cloned()
            .collect()
    }

    /// Идентификаторы приложений, для которых в индексе есть хотя бы один
    /// пакет поддерживаемого типа установки (Portable ZIP/EXE, EXE, MSI).
    /// Записи каталога без таких пакетов скрываются из каталога и поиска.
    pub fn installable_app_ids(&self) -> BTreeSet<String> {
        self.packages()
            .iter()
            .filter(|spec| {
                matches!(
                    spec.kind,
                    PackageKind::PortableZip
                        | PackageKind::PortableExe
                        | PackageKind::Exe
                        | PackageKind::Msi
                )
            })
            .map(|spec| spec.app_id.clone())
            .collect()
    }
}

pub fn is_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 90
        && value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn validate_repo(repo: &str) -> Result<(), String> {
    let repo = repo.trim();
    let (owner, name) = repo
        .split_once('/')
        .ok_or_else(|| format!("репозиторий «{repo}» должен быть в формате owner/name"))?;
    if repo.len() > 160 || name.contains('/') {
        return Err(format!("некорректный репозиторий «{repo}»"));
    }
    for part in [owner, name] {
        if part.is_empty()
            || part.len() > 100
            || part == "."
            || part == ".."
            || !part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err(format!("некорректный репозиторий «{repo}»"));
        }
    }
    Ok(())
}

/// Проверка одного описания пакета. Сообщения — на русском, пригодны для UI.
pub fn validate_spec(spec: &PackageSpec) -> Result<(), String> {
    if !is_slug(&spec.id) {
        return Err(format!(
            "недопустимый id пакета «{}»: разрешены строчные латинские буквы, цифры, «-» и «_» (до 90 символов).",
            spec.id
        ));
    }
    if !is_slug(&spec.app_id) {
        return Err(format!(
            "пакет «{}»: недопустимый app_id «{}».",
            spec.id, spec.app_id
        ));
    }
    if spec.title.trim().is_empty() || spec.title.chars().count() > 200 {
        return Err(format!(
            "пакет «{}»: укажите название (до 200 символов).",
            spec.id
        ));
    }
    if spec.version.trim().is_empty() || spec.version.chars().count() > 80 {
        return Err(format!(
            "пакет «{}»: укажите версию (до 80 символов).",
            spec.id
        ));
    }
    if spec.notes.chars().count() > 2000 {
        return Err(format!("пакет «{}»: примечание длиннее 2000 символов.", spec.id));
    }
    if let Some(sha) = &spec.sha256 {
        if !is_sha256_hex(sha.trim()) {
            return Err(format!(
                "пакет «{}»: sha256 должен состоять из 64 шестнадцатеричных символов.",
                spec.id
            ));
        }
    }
    if let Some(size) = spec.size_bytes {
        if size == 0 {
            return Err(format!("пакет «{}»: size_bytes должен быть больше нуля.", spec.id));
        }
    }
    if let Some(executable) = &spec.executable {
        if spec.kind != PackageKind::PortableZip {
            return Err(format!(
                "пакет «{}»: поле executable допустимо только для portable_zip.",
                spec.id
            ));
        }
        let exe = executable.trim();
        if exe.is_empty()
            || exe.chars().count() > 260
            || exe.starts_with('/')
            || exe.starts_with('\\')
            || exe.contains(':')
            || exe.chars().any(char::is_control)
            || exe
                .split(['/', '\\'])
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err(format!(
                "пакет «{}»: некорректный путь executable — нужен относительный путь внутри архива без «..».",
                spec.id
            ));
        }
    }
    if let Some(notes) = &spec.release_notes {
        if notes.chars().count() > 4000 {
            return Err(format!(
                "пакет «{}»: release_notes длиннее 4000 символов.",
                spec.id
            ));
        }
    }
    if let Some(license) = &spec.license {
        let trimmed = license.trim();
        if trimmed.is_empty()
            || trimmed.chars().count() > 200
            || trimmed.chars().any(char::is_control)
        {
            return Err(format!(
                "пакет «{}»: поле license должно быть непустым (до 200 символов).",
                spec.id
            ));
        }
    }
    if !spec.config_paths.is_empty() {
        if spec.kind != PackageKind::PortableZip {
            return Err(format!(
                "пакет «{}»: поле config_paths допустимо только для portable_zip.",
                spec.id
            ));
        }
        if spec.config_paths.len() > 32 {
            return Err(format!(
                "пакет «{}»: слишком много путей в config_paths (максимум 32).",
                spec.id
            ));
        }
        for path in &spec.config_paths {
            let p = path.trim();
            if p.is_empty()
                || p.chars().count() > 260
                || p.starts_with('/')
                || p.starts_with('\\')
                || p.contains(':')
                || p.chars().any(char::is_control)
                || p.split(['/', '\\'])
                    .any(|part| part.is_empty() || part == "." || part == "..")
            {
                return Err(format!(
                    "пакет «{}»: некорректный путь config_paths — нужны относительные пути внутри папки установки без «..».",
                    spec.id
                ));
            }
        }
    }

    match &spec.source {
        PackageSource::Direct { url, hosts } => {
            if hosts.is_empty() {
                return Err(format!(
                    "пакет «{}»: для прямой ссылки перечислите разрешённые домены в hosts.",
                    spec.id
                ));
            }
            if hosts.len() > 20 {
                return Err(format!("пакет «{}»: слишком много доменов в hosts.", spec.id));
            }
            let mut normalized: Vec<String> = Vec::with_capacity(hosts.len());
            for host in hosts {
                policy::validate_hostname(host)
                    .map_err(|error| format!("пакет «{}»: домен «{host}»: {error}", spec.id))?;
                normalized.push(host.trim().trim_end_matches('.').to_ascii_lowercase());
            }
            let parsed = policy::validate_https_url(url)
                .map_err(|error| format!("пакет «{}»: ссылка не прошла проверку: {error}", spec.id))?;
            let host = parsed
                .host_str()
                .ok_or_else(|| format!("пакет «{}»: в ссылке нет имени хоста.", spec.id))?;
            if !policy::is_host_allowed(host, &normalized) {
                return Err(format!(
                    "пакет «{}»: домен «{host}» ссылки не входит в hosts пакета.",
                    spec.id
                ));
            }
        }
        PackageSource::GitHubRelease { repo, tag, asset_name } => {
            validate_repo(repo).map_err(|error| format!("пакет «{}»: {error}", spec.id))?;
            if let Some(tag) = tag {
                let tag = tag.trim();
                if tag.is_empty() || tag.chars().count() > 100 || tag.chars().any(|c| c.is_whitespace() || c.is_control()) {
                    return Err(format!(
                        "пакет «{}»: тег релиза не должен быть пустым, содержать пробелы и быть длиннее 100 символов.",
                        spec.id
                    ));
                }
            }
            let name = asset_name.trim();
            if name.is_empty()
                || name.chars().count() > 200
                || name.contains('/')
                || name.contains('\\')
                || name.contains("..")
                || name.chars().any(char::is_control)
            {
                return Err(format!(
                    "пакет «{}»: некорректное имя файла asset_name.",
                    spec.id
                ));
            }
        }
    }

    if spec.kind == PackageKind::PortableExe {
        let name = spec.source.file_name_hint().unwrap_or_default();
        let valid = name.chars().count() <= 200
            && !name.contains(['/', '\\', ':'])
            && !name.chars().any(char::is_control)
            && name.to_ascii_lowercase().ends_with(".exe");
        if !valid {
            return Err(format!(
                "пакет «{}»: для portable_exe официальный файл должен быть одним .exe-файлом без каталогов.",
                spec.id
            ));
        }
    }
    Ok(())
}

/// Разбор и проверка индекса пакетов.
pub fn parse_manifest(json: &str) -> Result<PackageManifest, String> {
    let manifest: PackageManifest = serde_json::from_str(json)
        .map_err(|error| format!("Не удалось разобрать JSON индекса пакетов: {error}"))?;
    if manifest.schema_version != PACKAGES_SCHEMA_VERSION {
        return Err(format!(
            "Неподдерживаемая версия схемы индекса пакетов: «{}». Ожидается «{}». Нужна миграция схемы.",
            manifest.schema_version, PACKAGES_SCHEMA_VERSION
        ));
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for spec in &manifest.packages {
        validate_spec(spec)?;
        if !seen.insert(spec.id.as_str()) {
            return Err(format!("Повторяющийся id пакета: «{}».", spec.id));
        }
    }
    Ok(manifest)
}

fn display_path(path: &Path) -> String {
    match fs::canonicalize(path) {
        Ok(canonical) => {
            let text = canonical.display().to_string();
            text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
        }
        Err(_) => path.display().to_string(),
    }
}

/// Ищет `packages.json`: переменная окружения → рядом с каталогом → ресурсы сборки.
pub fn resolve_packages_path(app: &AppHandle) -> Result<Option<PathBuf>, String> {
    if let Ok(custom) = std::env::var("APP_HUB_PACKAGES_PATH") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            let path = PathBuf::from(trimmed);
            if path.is_file() {
                return Ok(Some(path));
            }
            return Err(format!(
                "Файл индекса пакетов из APP_HUB_PACKAGES_PATH не найден: {}",
                path.display()
            ));
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(catalog) = std::env::var("APP_HUB_CATALOG_PATH") {
        let catalog = catalog.trim();
        if !catalog.is_empty() {
            if let Some(parent) = PathBuf::from(catalog).parent() {
                candidates.push(parent.join(PACKAGE_INDEX_FILE));
            }
        }
    }
    if cfg!(debug_assertions) {
        candidates.push(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("catalog")
                .join(PACKAGE_INDEX_FILE),
        );
    }
    if let Ok(resource_dir) = app.path().resource_dir() {
        candidates.push(resource_dir.join("catalog").join(PACKAGE_INDEX_FILE));
        candidates.push(resource_dir.join("_up_").join("catalog").join(PACKAGE_INDEX_FILE));
        candidates.push(resource_dir.join(PACKAGE_INDEX_FILE));
    }
    Ok(candidates.into_iter().find(|path| path.is_file()))
}

/// Загружает и проверяет индекс пакетов. Ошибки не роняют приложение: они
/// попадают в `info.error`, а индекс остаётся пустым.
pub fn load_index(app: &AppHandle) -> PackageIndex {
    let path = match resolve_packages_path(app) {
        Err(message) => return PackageIndex::failed(message),
        Ok(None) => {
            let mut index = PackageIndex::empty();
            index.info.notes =
                "Файл catalog/packages.json не найден — индекс пакетов пуст.".to_string();
            return index;
        }
        Ok(Some(path)) => path,
    };
    let source = display_path(&path);
    let json = match fs::read_to_string(&path) {
        Ok(json) => json,
        Err(error) => {
            let mut index = PackageIndex::empty();
            index.info.source_path = source;
            index.info.error = Some(format!("Не удалось прочитать индекс пакетов: {error}"));
            return index;
        }
    };
    let sha = sha256_hex(json.as_bytes());
    match parse_manifest(&json) {
        Ok(manifest) => PackageIndex::from_manifest(manifest, &source, &sha),
        Err(error) => {
            let mut index = PackageIndex::empty();
            index.info.source_path = source;
            index.info.sha256 = sha;
            index.info.error = Some(format!("Индекс пакетов отклонён: {error}"));
            index
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn direct_spec() -> PackageSpec {
        PackageSpec {
            id: "sample-portable".into(),
            app_id: "sample".into(),
            title: "Sample Portable ZIP".into(),
            kind: PackageKind::PortableZip,
            architecture: PackageArchitecture::X64,
            version: "1.2.3".into(),
            source: PackageSource::Direct {
                url: "https://downloads.example.org/sample/app-1.2.3.zip".into(),
                hosts: vec!["downloads.example.org".into(), "cdn.example.org".into()],
            },
            size_bytes: Some(1024),
            sha256: Some("a".repeat(64)),
            executable: Some("Sample.exe".into()),
            release_notes: Some("Что нового в 1.2.3".into()),
            license: Some("MIT".into()),
            config_paths: vec!["data".into()],
            notes: "Тестовый пакет".into(),
        }
    }

    fn github_spec() -> PackageSpec {
        PackageSpec {
            id: "sample-setup".into(),
            app_id: "sample".into(),
            title: "Sample Setup".into(),
            kind: PackageKind::Exe,
            architecture: PackageArchitecture::X64,
            version: "1.2.3".into(),
            source: PackageSource::GitHubRelease {
                repo: "owner/sample".into(),
                tag: Some("v1.2.3".into()),
                asset_name: "Sample-Setup-x64.exe".into(),
            },
            size_bytes: None,
            sha256: None,
            executable: None,
            release_notes: None,
            license: None,
            config_paths: Vec::new(),
            notes: String::new(),
        }
    }

    fn manifest_with(packages: Vec<PackageSpec>) -> String {
        serde_json::to_string(&PackageManifest {
            schema_version: PACKAGES_SCHEMA_VERSION.into(),
            generated_at: "2026-12-27T00:00:00Z".into(),
            source_date: "2026-12-27".into(),
            notes: "test".into(),
            packages,
        })
        .unwrap()
    }

    #[test]
    fn real_packages_manifest_is_valid() {
        let manifest = parse_manifest(include_str!("../../catalog/packages.json"))
            .expect("поставляемый catalog/packages.json должен проходить валидацию");
        assert!(manifest.packages.len() >= 117, "{}", manifest.packages.len());
        assert!(manifest.packages.iter().any(|p| p.app_id == "seelen-ui"));
        assert!(manifest.packages.iter().any(|p| p.kind == PackageKind::PortableExe));
        assert!(manifest.packages.iter().any(|p| p.kind == PackageKind::PortableExe && p.app_id == "tabiew"));
        assert!(manifest.packages.iter().all(|p| p.kind != PackageKind::PortableZip || p.executable.is_some()));
        assert!(manifest.packages.iter().all(|p| p.kind != PackageKind::PortableExe || p.executable.is_none()));
    }

    #[test]
    fn real_manifest_installable_app_ids_cover_only_packaged_apps() {
        let manifest = parse_manifest(include_str!("../../catalog/packages.json")).unwrap();
        let index = PackageIndex::from_specs_for_test(manifest.packages);
        let ids = index.installable_app_ids();
        assert_eq!(ids.len(), 116, "{:?}", ids);
        for expected in ["zoxide", "filesmate", "core", "tabiew", "pueue", "opencode", "ollama"] {
            assert!(ids.contains(expected), "нет {expected}");
        }
        for excluded in ["warp", "keel", "pake", "mullvad-vpn", "wezterm"] {
            assert!(!ids.contains(excluded), "лишний {excluded}");
        }
        // Неподдерживаемый тип пакета не делает приложение установимым.
        let mut only_msix = github_spec();
        only_msix.id = "sample-msix".into();
        only_msix.kind = PackageKind::Msix;
        let index = PackageIndex::from_specs_for_test(vec![only_msix]);
        assert!(index.installable_app_ids().is_empty());
    }

    #[test]
    fn validates_portable_exe_packages() {
        let mut spec = github_spec();
        spec.kind = PackageKind::PortableExe;
        spec.source = PackageSource::GitHubRelease {
            repo: "owner/sample".into(),
            tag: Some("v1.2.3".into()),
            asset_name: "sample-x86_64-pc-windows-msvc.exe".into(),
        };
        assert!(validate_spec(&spec).is_ok(), "{:?}", validate_spec(&spec));
        assert_eq!(spec.kind.code(), "portable_exe");
        assert_eq!(PackageKind::from_code("portable_exe"), Some(PackageKind::PortableExe));
        assert!(spec.kind.is_portable());
        assert_eq!(spec.kind.extension(), "exe");
        assert_eq!(spec.kind.label_ru(), "Portable EXE");
        assert_eq!(
            spec.source.file_name_hint().as_deref(),
            Some("sample-x86_64-pc-windows-msvc.exe")
        );

        // Для portable_exe недопустимы поля executable/config_paths.
        spec.executable = Some("sample.exe".into());
        assert!(validate_spec(&spec).unwrap_err().contains("только для portable_zip"));
        spec.executable = None;
        spec.config_paths = vec!["data".into()];
        assert!(validate_spec(&spec).unwrap_err().contains("только для portable_zip"));
        spec.config_paths.clear();

        // Источник обязан быть одним .exe-файлом.
        spec.source = PackageSource::GitHubRelease {
            repo: "owner/sample".into(),
            tag: None,
            asset_name: "sample.zip".into(),
        };
        assert!(validate_spec(&spec).unwrap_err().contains("portable_exe"));
        spec.source = PackageSource::GitHubRelease {
            repo: "owner/sample".into(),
            tag: None,
            asset_name: "sample.exe".into(),
        };
        assert!(validate_spec(&spec).is_ok());
    }

    #[test]
    fn parses_valid_direct_and_github_packages() {
        let manifest = parse_manifest(&manifest_with(vec![direct_spec(), github_spec()])).unwrap();
        assert_eq!(manifest.packages.len(), 2);
        assert_eq!(manifest.packages[0].kind.label_ru(), "Portable ZIP");
        assert_eq!(manifest.packages[0].kind.extension(), "zip");
        assert_eq!(manifest.packages[1].kind.extension(), "exe");

        let index = PackageIndex::from_specs_for_test(manifest.packages.clone());
        assert_eq!(index.info.count, 2);
        assert_eq!(index.for_app("sample").len(), 2);
        assert!(index.for_app("other").is_empty());
        assert!(index.find("sample-setup").is_some());
        assert!(index.find("nope").is_none());
    }

    #[test]
    fn empty_manifest_is_valid() {
        let manifest = parse_manifest(&manifest_with(vec![])).unwrap();
        assert!(manifest.packages.is_empty());
    }

    #[test]
    fn rejects_unsupported_schema_and_broken_json() {
        let json = manifest_with(vec![]).replace(PACKAGES_SCHEMA_VERSION, "9.9.9");
        let error = parse_manifest(&json).expect_err("чужая схема отклоняется");
        assert!(error.contains("Нужна миграция схемы"), "{error}");

        let error = parse_manifest("{ not json").expect_err("битый JSON отклоняется");
        assert!(error.contains("Не удалось разобрать"), "{error}");
    }

    #[test]
    fn rejects_duplicate_ids() {
        let error = parse_manifest(&manifest_with(vec![direct_spec(), direct_spec()]))
            .expect_err("дубликат id отклоняется");
        assert!(error.contains("Повторяющийся id"), "{error}");
    }

    #[test]
    fn validates_direct_source_policy() {
        let mut spec = direct_spec();
        // http вместо https
        spec.source = PackageSource::Direct {
            url: "http://downloads.example.org/app.zip".into(),
            hosts: vec!["downloads.example.org".into()],
        };
        assert!(validate_spec(&spec).unwrap_err().contains("https"));

        // домен ссылки не входит в hosts
        spec.source = PackageSource::Direct {
            url: "https://evil.example/app.zip".into(),
            hosts: vec!["downloads.example.org".into()],
        };
        assert!(validate_spec(&spec).unwrap_err().contains("не входит в hosts"));

        // пустой hosts
        spec.source = PackageSource::Direct {
            url: "https://downloads.example.org/app.zip".into(),
            hosts: vec![],
        };
        assert!(validate_spec(&spec).unwrap_err().contains("hosts"));

        // IP-адрес и localhost в hosts запрещены
        for bad in ["127.0.0.1", "localhost", "10.0.0.1", "cdn.local"] {
            spec.source = PackageSource::Direct {
                url: format!("https://{bad}/app.zip"),
                hosts: vec![bad.into()],
            };
            let error = validate_spec(&spec).expect_err("IP/локальный хост запрещены");
            assert!(error.contains("запрещён") || error.contains("запрещена"), "{bad} → {error}");
        }

        // логин/пароль и нестандартный порт в URL
        spec.source = PackageSource::Direct {
            url: "https://user:pass@downloads.example.org/app.zip".into(),
            hosts: vec!["downloads.example.org".into()],
        };
        assert!(validate_spec(&spec).unwrap_err().contains("логин или пароль"));
        spec.source = PackageSource::Direct {
            url: "https://downloads.example.org:8443/app.zip".into(),
            hosts: vec!["downloads.example.org".into()],
        };
        assert!(validate_spec(&spec).unwrap_err().contains("порт"));
    }

    #[test]
    fn validates_github_source_fields() {
        let mut spec = github_spec();
        spec.source = PackageSource::GitHubRelease {
            repo: "owner".into(),
            tag: None,
            asset_name: "App.exe".into(),
        };
        assert!(validate_spec(&spec).unwrap_err().contains("owner/name"));

        spec.source = PackageSource::GitHubRelease {
            repo: "owner/repo/extra".into(),
            tag: None,
            asset_name: "App.exe".into(),
        };
        assert!(validate_spec(&spec).is_err());

        spec.source = PackageSource::GitHubRelease {
            repo: "owner/repo".into(),
            tag: Some("  ".into()),
            asset_name: "App.exe".into(),
        };
        assert!(validate_spec(&spec).unwrap_err().contains("тег"));

        for bad_name in ["", "../App.exe", "sub/App.exe", "sub\\App.exe", "bad name"] {
            // «bad name» с пробелом допустимо как имя файла — проверим отдельно
            if bad_name == "bad name" {
                continue;
            }
            spec.source = PackageSource::GitHubRelease {
                repo: "owner/repo".into(),
                tag: None,
                asset_name: bad_name.into(),
            };
            assert!(validate_spec(&spec).is_err(), "asset_name «{bad_name}» должен отклоняться");
        }
        spec.source = PackageSource::GitHubRelease {
            repo: "owner/repo".into(),
            tag: None,
            asset_name: "App Setup x64.exe".into(),
        };
        assert!(validate_spec(&spec).is_ok());
    }

    #[test]
    fn validates_common_fields() {
        let mut spec = direct_spec();
        spec.sha256 = Some("abc".into());
        assert!(validate_spec(&spec).unwrap_err().contains("sha256"));
        spec.sha256 = None;
        spec.size_bytes = Some(0);
        assert!(validate_spec(&spec).unwrap_err().contains("size_bytes"));
        spec.size_bytes = None;
        spec.title = "  ".into();
        assert!(validate_spec(&spec).unwrap_err().contains("название"));
        spec.title = "Ok".into();
        spec.version = "".into();
        assert!(validate_spec(&spec).unwrap_err().contains("версию"));
        spec.version = "1.0".into();
        spec.id = "Bad Id".into();
        assert!(validate_spec(&spec).unwrap_err().contains("id пакета"));
    }

    #[test]
    fn validates_portable_executable_path() {
        let mut spec = direct_spec();
        assert!(validate_spec(&spec).is_ok());
        spec.executable = Some("bin/Sample App.exe".into());
        assert!(validate_spec(&spec).is_ok());

        for bad in ["", "  ", "../evil.exe", "bin/../evil.exe", "/abs.exe", "C:\\abs.exe", "a//b.exe", "./app.exe"] {
            spec.executable = Some(bad.into());
            let error = validate_spec(&spec).expect_err("некорректный executable должен отклоняться");
            assert!(error.contains("executable"), "{bad:?} → {error}");
        }

        let mut exe = github_spec();
        exe.executable = Some("App.exe".into());
        let error = validate_spec(&exe).expect_err("executable недопустим для exe-пакета");
        assert!(error.contains("только для portable_zip"), "{error}");
    }

    #[test]
    fn parses_literal_github_release_manifest_json() {
        let json = r#"{
          "schema_version": "0.1.0-draft",
          "packages": [{
            "id": "sample-gh",
            "app_id": "sample",
            "title": "Sample GitHub Release",
            "kind": "portable_zip",
            "architecture": "x64",
            "version": "1.0.0",
            "source": {
              "type": "github_release",
              "repo": "owner/sample",
              "tag": "v1.0.0",
              "asset_name": "Sample-x64.zip"
            }
          }]
        }"#;
        let manifest = parse_manifest(json).expect("литеральный github_release должен разбираться");
        assert!(matches!(manifest.packages[0].source, PackageSource::GitHubRelease { .. }));
        let serialized = serde_json::to_string(&manifest.packages[0]).unwrap();
        assert!(serialized.contains("\"type\":\"github_release\""), "{serialized}");
    }

    #[test]
    fn validates_release_notes_license_and_config_paths() {
        let mut spec = direct_spec();
        assert!(validate_spec(&spec).is_ok());
        spec.release_notes = Some("x".repeat(4001));
        assert!(validate_spec(&spec).unwrap_err().contains("release_notes"));
        spec.release_notes = Some("Что нового".into());
        spec.license = Some("   ".into());
        assert!(validate_spec(&spec).unwrap_err().contains("license"));
        spec.license = Some("MIT OR Apache-2.0".into());
        assert!(validate_spec(&spec).is_ok());

        for bad in [
            "",
            " ",
            "../data",
            "data/../secret",
            "/abs",
            "C:\\data",
            "data//x",
            "data/./x",
            "data:stream",
        ] {
            spec.config_paths = vec![bad.into()];
            let error = validate_spec(&spec).expect_err("некорректный config_paths должен отклоняться");
            assert!(error.contains("config_paths"), "{bad:?} → {error}");
        }
        spec.config_paths = (0..33).map(|i| format!("cfg{i}")).collect();
        assert!(validate_spec(&spec).unwrap_err().contains("config_paths"));
        spec.config_paths = vec!["data".into(), "config/app.ini".into()];
        assert!(validate_spec(&spec).is_ok());

        let mut exe = github_spec();
        exe.config_paths = vec!["data".into()];
        let error = validate_spec(&exe).expect_err("config_paths недопустим для exe-пакета");
        assert!(error.contains("только для portable_zip"), "{error}");
    }

    #[test]
    fn source_helpers() {
        let spec = direct_spec();
        assert_eq!(spec.source.allowed_hosts(), vec!["downloads.example.org", "cdn.example.org"]);
        assert!(!spec.source.is_github_release());
        assert_eq!(spec.source.source_page_url(), "https://downloads.example.org/sample/app-1.2.3.zip");

        let gh = github_spec();
        assert!(gh.source.is_github_release());
        assert!(gh.source.allowed_hosts().contains(&"api.github.com".to_string()));
        assert!(gh.source.allowed_hosts().contains(&"objects.githubusercontent.com".to_string()));
        assert_eq!(gh.source.source_page_url(), "https://github.com/owner/sample/releases/tag/v1.2.3");

        let latest = PackageSpec {
            source: PackageSource::GitHubRelease {
                repo: "owner/sample".into(),
                tag: None,
                asset_name: "App.exe".into(),
            },
            ..github_spec()
        };
        assert_eq!(latest.source.source_page_url(), "https://github.com/owner/sample/releases/latest");
    }
}

//! Настройки интерфейса App Hub (пока только тема).
//!
//! Хранятся в SQLite (таблица `settings`, ключ `theme`). Файл
//! `settings.json` из Этапа 1 (каталог конфигурации приложения) больше не
//! записывается, но читается один раз: если в базе выбора темы ещё нет,
//! значение из старого файла переносится в базу.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

pub const THEME_KEY: &str = "theme";
const LEGACY_FILE_NAME: &str = "settings.json";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::System
    }
}

impl Theme {
    pub fn code(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::System => "system",
        }
    }

    pub fn from_code(code: &str) -> Result<Self, String> {
        match code.trim() {
            "light" => Ok(Theme::Light),
            "dark" => Ok(Theme::Dark),
            "system" => Ok(Theme::System),
            other => Err(format!(
                "Повреждённое значение темы в базе данных: «{other}». Ожидается light, dark или system."
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct UiSettings {
    pub theme: Theme,
}

/// Читает настройки из SQLite. `Ok(None)` — выбор темы ещё не сохранялся.
pub fn load_from_db(conn: &Connection) -> Result<Option<UiSettings>, String> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![THEME_KEY],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| format!("Не удалось прочитать настройки из базы данных: {error}"))?;
    match raw {
        None => Ok(None),
        Some(value) => Ok(Some(UiSettings {
            theme: Theme::from_code(&value)?,
        })),
    }
}

/// Сохраняет настройки в SQLite (upsert по ключу `theme`).
pub fn save_to_db(conn: &Connection, settings: &UiSettings) -> Result<(), String> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) \
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![THEME_KEY, settings.theme.code()],
    )
    .map_err(|error| format!("Не удалось сохранить настройки в базу данных: {error}"))?;
    Ok(())
}

/// Путь к устаревшему файлу `settings.json` Этапа 1.
pub fn legacy_settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join(LEGACY_FILE_NAME))
        .map_err(|error| format!("Не удалось определить каталог настроек приложения: {error}"))
}

/// Читает файл настроек Этапа 1 (`{ "theme": "dark" }`).
pub fn load_legacy_file(path: &Path) -> Result<Option<UiSettings>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let json = fs::read_to_string(path)
        .map_err(|error| format!("Не удалось прочитать настройки {}: {error}", path.display()))?;
    let settings: UiSettings = serde_json::from_str(&json)
        .map_err(|error| format!("Файл настроек {} повреждён: {error}", path.display()))?;
    Ok(Some(settings))
}

/// Выбор темы: база → (при первом запуске после Этапа 1) старый JSON → по
/// умолчанию «как в системе». Выбранное значение сразу фиксируется в базе.
pub fn resolve(conn: &Connection, legacy: Option<UiSettings>) -> Result<UiSettings, String> {
    if let Some(settings) = load_from_db(conn)? {
        return Ok(settings);
    }
    let settings = legacy.unwrap_or_default();
    save_to_db(conn, &settings)?;
    Ok(settings)
}

/// Загружает настройки для Tauri-команды `get_settings`.
pub fn load(conn: &Connection, app: &AppHandle) -> Result<UiSettings, String> {
    let legacy = legacy_settings_path(app)
        .ok()
        .and_then(|path| load_legacy_file(&path).ok().flatten());
    resolve(conn, legacy)
}

/// Сохраняет настройки для Tauri-команды `save_settings`.
pub fn save(conn: &Connection, settings: &UiSettings) -> Result<(), String> {
    save_to_db(conn, settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Database;

    #[test]
    fn default_theme_is_system() {
        assert_eq!(UiSettings::default().theme, Theme::System);
    }

    #[test]
    fn serde_uses_lowercase_theme_and_defaults_missing_field() {
        let parsed: UiSettings = serde_json::from_str("{}").expect("пустой объект допустим");
        assert_eq!(parsed.theme, Theme::System);

        let parsed: UiSettings =
            serde_json::from_str(r#"{"theme":"dark"}"#).expect("тёмная тема допустима");
        assert_eq!(parsed.theme, Theme::Dark);

        let error = serde_json::from_str::<UiSettings>(r#"{"theme":"neon"}"#)
            .expect_err("неизвестная тема должна отклоняться");
        assert!(error.to_string().contains("unknown variant"), "{error}");
    }

    #[test]
    fn roundtrip_in_sqlite_and_overwrite() {
        let db = Database::open_in_memory().unwrap();
        assert_eq!(resolve(db.conn(), None).unwrap(), UiSettings::default());
        assert_eq!(
            load_from_db(db.conn()).unwrap(),
            Some(UiSettings { theme: Theme::System }),
            "значение по умолчанию тоже фиксируется в базе"
        );

        save_to_db(db.conn(), &UiSettings { theme: Theme::Dark }).unwrap();
        assert_eq!(
            load_from_db(db.conn()).unwrap(),
            Some(UiSettings { theme: Theme::Dark })
        );

        save_to_db(db.conn(), &UiSettings { theme: Theme::Light }).unwrap();
        assert_eq!(
            load_from_db(db.conn()).unwrap(),
            Some(UiSettings { theme: Theme::Light })
        );
    }

    #[test]
    fn legacy_json_is_migrated_only_when_database_is_empty() {
        let db = Database::open_in_memory().unwrap();
        let migrated = resolve(db.conn(), Some(UiSettings { theme: Theme::Dark })).unwrap();
        assert_eq!(migrated.theme, Theme::Dark);
        assert_eq!(
            load_from_db(db.conn()).unwrap().map(|s| s.theme),
            Some(Theme::Dark),
            "перенесённое значение сохранено в базе"
        );

        // После миграции база главнее старого файла.
        let again = resolve(db.conn(), Some(UiSettings { theme: Theme::Light })).unwrap();
        assert_eq!(again.theme, Theme::Dark);
    }

    #[test]
    fn legacy_file_is_read_and_validated() {
        let dir = std::env::temp_dir().join(format!("app-hub-settings-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");

        assert_eq!(load_legacy_file(&path).unwrap(), None, "отсутствие файла — не ошибка");

        fs::write(&path, r#"{ "theme": "dark" }"#).unwrap();
        assert_eq!(
            load_legacy_file(&path).unwrap(),
            Some(UiSettings { theme: Theme::Dark })
        );

        fs::write(&path, r#"{ "theme": "neon" }"#).unwrap();
        let error = load_legacy_file(&path).expect_err("неизвестная тема в файле отклоняется");
        assert!(error.contains("повреждён"), "{error}");

        fs::write(&path, "not json").unwrap();
        assert!(load_legacy_file(&path).is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupted_database_value_is_reported() {
        let db = Database::open_in_memory().unwrap();
        db.conn()
            .execute("INSERT INTO settings (key, value) VALUES ('theme', 'neon')", [])
            .unwrap();
        let error = load_from_db(db.conn()).expect_err("повреждённое значение — ошибка");
        assert!(error.contains("Повреждённое значение темы"), "{error}");
        let error = resolve(db.conn(), Some(UiSettings { theme: Theme::Dark }))
            .expect_err("повреждённую базу не перекрываем молча");
        assert!(error.contains("Повреждённое значение темы"), "{error}");
    }
}

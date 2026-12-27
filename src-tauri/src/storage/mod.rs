//! Локальное хранилище App Hub: SQLite с версионируемыми миграциями.
//!
//! База лежит в `%LOCALAPPDATA%\local.apphub.desktop\apphub.db` (каталог
//! локальных данных приложения). Переменная окружения `APP_HUB_DB_PATH`
//! позволяет указать другой файл — для диагностики и тестовых сценариев.
//!
//! Схема базы версионируется таблицей `schema_migrations`: при старте
//! применяются только ещё не выполненные миграции из [`MIGRATIONS`].
//! База, созданная более новой версией приложения, не открывается «наугад» —
//! возвращается понятная ошибка.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

use crate::clock;

pub const DB_FILE_NAME: &str = "apphub.db";

/// Применённая миграция схемы (версия, имя, время применения в UTC).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedMigration {
    pub version: i64,
    pub name: String,
    pub applied_at: String,
}

pub struct Migration {
    pub version: i64,
    pub name: &'static str,
    pub sql: &'static str,
}

/// Все миграции схемы в порядке применения. Добавлять новые — в конец,
/// с версией на единицу больше предыдущей; уже применённые не менять.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "catalog_core",
        sql: MIGRATION_0001,
    },
    Migration {
        version: 2,
        name: "downloads",
        sql: MIGRATION_0002,
    },
    Migration {
        version: 3,
        name: "installs",
        sql: MIGRATION_0003,
    },
    Migration {
        version: 4,
        name: "queue_and_updates",
        sql: MIGRATION_0004,
    },
];

/// Версия схемы, которую понимает это приложение.
pub const SCHEMA_VERSION: i64 = 4;

const MIGRATION_0001: &str = r#"
CREATE TABLE catalog_meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE apps (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  name_sort TEXT NOT NULL,
  record_type TEXT NOT NULL,
  catalog_order INTEGER NOT NULL,
  verification_status TEXT NOT NULL,
  link_status TEXT NOT NULL,
  risk TEXT NOT NULL,
  free_status TEXT NOT NULL,
  maturity TEXT NOT NULL,
  license TEXT NOT NULL,
  license_status TEXT NOT NULL,
  stack_raw TEXT NOT NULL,
  summary_source TEXT NOT NULL,
  architectures TEXT NOT NULL,
  win10_supported INTEGER,
  win10_minimum TEXT,
  win10_confidence TEXT NOT NULL,
  win11_supported INTEGER,
  win11_minimum TEXT,
  win11_confidence TEXT NOT NULL,
  search_text TEXT NOT NULL,
  record_json TEXT NOT NULL
);

CREATE INDEX idx_apps_verification_status ON apps(verification_status);
CREATE INDEX idx_apps_record_type ON apps(record_type);
CREATE INDEX idx_apps_link_status ON apps(link_status);
CREATE INDEX idx_apps_license ON apps(license);
CREATE INDEX idx_apps_maturity ON apps(maturity);
CREATE INDEX idx_apps_risk ON apps(risk);
CREATE INDEX idx_apps_free_status ON apps(free_status);

CREATE TABLE app_categories (
  app_id TEXT NOT NULL REFERENCES apps(id) ON DELETE CASCADE,
  category TEXT NOT NULL,
  PRIMARY KEY (app_id, category)
);
CREATE INDEX idx_app_categories_category ON app_categories(category);

CREATE TABLE app_review_flags (
  app_id TEXT NOT NULL REFERENCES apps(id) ON DELETE CASCADE,
  flag TEXT NOT NULL,
  PRIMARY KEY (app_id, flag)
);
CREATE INDEX idx_app_review_flags_flag ON app_review_flags(flag);

CREATE TABLE journal (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  time TEXT NOT NULL,
  kind TEXT NOT NULL,
  title TEXT NOT NULL,
  detail TEXT NOT NULL
);

CREATE TABLE settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
"#;

/// Этап 3: история загрузок пакетов (задачи переживают перезапуск;
/// незавершённые при старте помечаются как `interrupted`).
const MIGRATION_0002: &str = r#"
CREATE TABLE downloads (
  id TEXT PRIMARY KEY,
  package_id TEXT NOT NULL,
  app_id TEXT NOT NULL,
  title TEXT NOT NULL,
  kind TEXT NOT NULL,
  version TEXT NOT NULL,
  package_json TEXT NOT NULL,
  source_url TEXT NOT NULL,
  resolved_url TEXT,
  file_path TEXT,
  expected_sha256 TEXT,
  actual_sha256 TEXT,
  size_bytes INTEGER,
  downloaded_bytes INTEGER NOT NULL DEFAULT 0,
  status TEXT NOT NULL,
  error TEXT,
  signature_status TEXT NOT NULL DEFAULT 'unknown',
  signature_detail TEXT,
  attempts INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  completed_at TEXT
);
CREATE INDEX idx_downloads_status ON downloads(status);
CREATE INDEX idx_downloads_package ON downloads(package_id);
CREATE INDEX idx_downloads_created ON downloads(created_at);
"#;

/// Этап 4: планы и операции установки, реестр установленных через App Hub программ.
const MIGRATION_0003: &str = r#"
CREATE TABLE installs (
  id TEXT PRIMARY KEY,
  package_id TEXT NOT NULL,
  app_id TEXT NOT NULL,
  title TEXT NOT NULL,
  kind TEXT NOT NULL,
  version TEXT NOT NULL,
  package_json TEXT NOT NULL,
  download_task_id TEXT,
  source_file TEXT NOT NULL,
  file_sha256 TEXT,
  status TEXT NOT NULL,
  target_dir TEXT,
  executable_path TEXT,
  installer_exit_code INTEGER,
  result TEXT,
  detected_json TEXT NOT NULL DEFAULT '[]',
  error TEXT,
  signature_status TEXT NOT NULL DEFAULT 'unknown',
  checksum_verified INTEGER NOT NULL DEFAULT 0,
  requires_risk_acceptance INTEGER NOT NULL DEFAULT 0,
  requires_special_confirmation INTEGER NOT NULL DEFAULT 0,
  warnings_json TEXT NOT NULL DEFAULT '[]',
  created_at TEXT NOT NULL,
  started_at TEXT,
  finished_at TEXT
);
CREATE INDEX idx_installs_status ON installs(status);
CREATE INDEX idx_installs_package ON installs(package_id);
CREATE INDEX idx_installs_created ON installs(created_at);

CREATE TABLE installed_apps (
  id TEXT PRIMARY KEY,
  app_id TEXT NOT NULL,
  package_id TEXT NOT NULL,
  install_id TEXT NOT NULL,
  title TEXT NOT NULL,
  version TEXT NOT NULL,
  kind TEXT NOT NULL,
  install_dir TEXT,
  executable_path TEXT,
  uninstall_kind TEXT NOT NULL,
  registry_key TEXT,
  uninstall_string TEXT,
  publisher TEXT,
  size_bytes INTEGER,
  installed_at TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'installed'
);
CREATE INDEX idx_installed_apps_app ON installed_apps(app_id);
CREATE INDEX idx_installed_apps_install ON installed_apps(install_id);
"#;

/// Этап 5: очередь установки/обновления и сведения об обновлении в планах установки.
const MIGRATION_0004: &str = r#"
ALTER TABLE installs ADD COLUMN update_installed_id TEXT;
ALTER TABLE installs ADD COLUMN backup_dir TEXT;

CREATE TABLE queue_items (
  id TEXT PRIMARY KEY,
  position INTEGER NOT NULL,
  package_id TEXT NOT NULL,
  app_id TEXT NOT NULL,
  title TEXT NOT NULL,
  action TEXT NOT NULL,
  kind TEXT NOT NULL,
  version TEXT NOT NULL,
  installed_id TEXT,
  installed_version TEXT,
  status TEXT NOT NULL,
  note TEXT,
  download_task_id TEXT,
  install_id TEXT,
  error TEXT,
  result TEXT,
  created_at TEXT NOT NULL,
  started_at TEXT,
  finished_at TEXT
);
CREATE INDEX idx_queue_items_position ON queue_items(position);
CREATE INDEX idx_queue_items_status ON queue_items(status);
CREATE INDEX idx_queue_items_package ON queue_items(package_id);
"#;

/// Открытая база данных. `Connection` не потокобезопасен, поэтому в
/// приложении он живёт под `Mutex`.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Открывает файл базы (создаёт каталог и файл при необходимости) и
    /// применяет неприменённые миграции.
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|error| {
                    format!(
                        "Не удалось создать каталог базы данных {}: {error}",
                        parent.display()
                    )
                })?;
            }
        }
        let conn = Connection::open(path)
            .map_err(|error| format!("Не удалось открыть базу данных {}: {error}", path.display()))?;
        Self::from_conn(conn)
    }

    /// База в памяти — для юнит-тестов.
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory()
            .map_err(|error| format!("Не удалось открыть базу в памяти: {error}"))?;
        Self::from_conn(conn)
    }

    fn from_conn(conn: Connection) -> Result<Self, String> {
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")
            .map_err(|error| format!("Не удалось настроить соединение SQLite: {error}"))?;
        migrate(&conn)?;
        Ok(Self { conn })
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    pub fn schema_version(&self) -> Result<i64, String> {
        schema_version(&self.conn)
    }

    pub fn applied_migrations(&self) -> Result<Vec<AppliedMigration>, String> {
        applied_migrations(&self.conn)
    }
}

/// Путь к файлу базы: `APP_HUB_DB_PATH` (если задан) или каталог локальных
/// данных приложения.
pub fn db_path_for_app(app: &AppHandle) -> Result<PathBuf, String> {
    if let Ok(custom) = std::env::var("APP_HUB_DB_PATH") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }
    app.path()
        .app_local_data_dir()
        .map(|dir| dir.join(DB_FILE_NAME))
        .map_err(|error| format!("Не удалось определить каталог данных приложения: {error}"))
}

/// Текущая версия схемы по таблице `schema_migrations`.
pub fn schema_version(conn: &Connection) -> Result<i64, String> {
    conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )
    .map_err(|error| format!("Не удалось прочитать версию схемы базы данных: {error}"))
}

/// Список применённых миграций по порядку версий.
pub fn applied_migrations(conn: &Connection) -> Result<Vec<AppliedMigration>, String> {
    let mut stmt = conn
        .prepare("SELECT version, name, applied_at FROM schema_migrations ORDER BY version ASC")
        .map_err(|error| format!("Не удалось прочитать список миграций: {error}"))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(AppliedMigration {
                version: row.get(0)?,
                name: row.get(1)?,
                applied_at: row.get(2)?,
            })
        })
        .map_err(|error| format!("Не удалось прочитать список миграций: {error}"))?;
    let mut result = Vec::new();
    for row in rows {
        result.push(row.map_err(|error| format!("Не удалось прочитать миграцию: {error}"))?);
    }
    Ok(result)
}

/// Применяет миграции из [`MIGRATIONS`] начиная с версии, следующей за текущей.
///
/// Возвращает список применённых за этот вызов миграций. Повторный вызов на
/// актуальной базе ничего не делает. Если база новее приложения — ошибка.
pub fn migrate(conn: &Connection) -> Result<Vec<AppliedMigration>, String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
           version INTEGER PRIMARY KEY,
           name TEXT NOT NULL,
           applied_at TEXT NOT NULL
         );",
    )
    .map_err(|error| format!("Не удалось создать таблицу миграций: {error}"))?;

    let current = schema_version(conn)?;
    let latest = MIGRATIONS.iter().map(|m| m.version).max().unwrap_or(0);
    if current > latest {
        return Err(format!(
            "База данных App Hub создана более новой версией приложения (схема v{current}, поддерживается до v{latest}). Обновление схемы назад не поддерживается."
        ));
    }

    let mut applied = Vec::new();
    for migration in MIGRATIONS.iter().filter(|m| m.version > current) {
        let tx = conn
            .unchecked_transaction()
            .map_err(|error| format!("Не удалось начать миграцию v{}: {error}", migration.version))?;
        tx.execute_batch(migration.sql).map_err(|error| {
            format!(
                "Миграция схемы v{} ({}) завершилась ошибкой: {error}",
                migration.version, migration.name
            )
        })?;
        let applied_at = clock::now_iso();
        tx.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
            params![migration.version, migration.name, applied_at],
        )
        .map_err(|error| format!("Не удалось зафиксировать миграцию v{}: {error}", migration.version))?;
        tx.commit()
            .map_err(|error| format!("Не удалось завершить миграцию v{}: {error}", migration.version))?;
        applied.push(AppliedMigration {
            version: migration.version,
            name: migration.name.to_string(),
            applied_at,
        });
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_database_is_migrated_to_latest() {
        let db = Database::open_in_memory().expect("база в памяти должна открываться");
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
        let migrations = db.applied_migrations().unwrap();
        assert_eq!(migrations.len(), 4);
        assert_eq!(migrations[0].version, 1);
        assert_eq!(migrations[0].name, "catalog_core");
        assert_eq!(migrations[1].version, 2);
        assert_eq!(migrations[1].name, "downloads");
        assert_eq!(migrations[2].version, 3);
        assert_eq!(migrations[2].name, "installs");
        assert_eq!(migrations[3].version, 4);
        assert_eq!(migrations[3].name, "queue_and_updates");
        assert!(migrations.iter().all(|m| m.applied_at.ends_with('Z')));

        // Таблицы ядра каталога, загрузок, установки и очереди созданы.
        for table in [
            "catalog_meta",
            "apps",
            "app_categories",
            "app_review_flags",
            "journal",
            "settings",
            "downloads",
            "installs",
            "installed_apps",
            "queue_items",
        ] {
            let exists: i64 = db
                .conn()
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                    params![table],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(exists, 1, "таблица {table} должна существовать");
        }
    }

    #[test]
    fn migrate_is_idempotent() {
        let db = Database::open_in_memory().unwrap();
        let again = migrate(db.conn()).unwrap();
        assert!(again.is_empty(), "повторная миграция не должна ничего применять");
        assert_eq!(db.applied_migrations().unwrap().len(), 4);
    }

    #[test]
    fn upgrades_database_from_schema_v1_preserving_data() {
        // Имитируем базу Этапа 2: применена только миграция v1, есть данные.
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, name TEXT NOT NULL, applied_at TEXT NOT NULL);
             INSERT INTO schema_migrations (version, name, applied_at) VALUES (1, 'catalog_core', '2026-12-27T10:00:00Z');",
        )
        .unwrap();
        conn.execute_batch(MIGRATIONS[0].sql).unwrap();
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('theme', 'dark')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO journal (time, kind, title, detail) VALUES ('2026-12-27T10:00:00Z', 'catalog', 'Старая запись', '')",
            [],
        )
        .unwrap();
        assert_eq!(schema_version(&conn).unwrap(), 1);

        let applied = migrate(&conn).unwrap();
        assert_eq!(applied.len(), 3, "применяются только новые миграции v2, v3 и v4");
        assert_eq!(applied[0].version, 2);
        assert_eq!(applied[1].version, 3);
        assert_eq!(applied[2].version, 4);
        assert_eq!(schema_version(&conn).unwrap(), 4);
        assert_eq!(applied_migrations(&conn).unwrap().len(), 4);

        // Данные предыдущей версии сохранены.
        let theme: String = conn
            .query_row("SELECT value FROM settings WHERE key = 'theme'", [], |row| row.get(0))
            .unwrap();
        assert_eq!(theme, "dark");
        let journal_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM journal", [], |row| row.get(0))
            .unwrap();
        assert_eq!(journal_count, 1);
        let tables_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('downloads', 'installs', 'installed_apps', 'queue_items')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(tables_exists, 4);
        // Новые колонки планов установки добавлены без потери старых данных.
        let has_update_column: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('installs') WHERE name IN ('update_installed_id', 'backup_dir')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(has_update_column, 2);
    }

    #[test]
    fn refuses_database_from_newer_app_version() {
        let db = Database::open_in_memory().unwrap();
        db.conn()
            .execute(
                "INSERT INTO schema_migrations (version, name, applied_at) VALUES (999, 'future', '2030-01-01T00:00:00Z')",
                [],
            )
            .unwrap();
        let error = migrate(db.conn()).expect_err("база новее приложения должна отклоняться");
        assert!(error.contains("более новой версией"), "{error}");
    }

    #[test]
    fn opens_file_database_and_creates_parent_directory() {
        let dir = std::env::temp_dir().join(format!("app-hub-db-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("nested").join("apphub.db");
        {
            let db = Database::open(&path).expect("файловая база должна создаваться");
            assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
        }
        assert!(path.is_file());
        let _ = fs::remove_dir_all(&dir);
    }
}

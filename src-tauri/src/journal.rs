//! Журнал событий App Hub. Хранится в SQLite (таблица `journal`) и
//! переживает перезапуск приложения.
//!
//! Сюда пишутся импорт каталога (из Rust), смена темы и действия с
//! демо-очередью (из UI). Реальных установок на этом этапе нет.

use crate::clock;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

/// Допустимые типы событий журнала.
pub const JOURNAL_KINDS: [&str; 7] = [
    "catalog",
    "queue",
    "settings",
    "system",
    "download",
    "install",
    "update",
];

const MAX_TITLE_CHARS: usize = 200;
const MAX_DETAIL_CHARS: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub id: i64,
    pub time: String,
    pub kind: String,
    pub title: String,
    pub detail: String,
}

fn truncate_chars(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        let mut out: String = value.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// Добавляет запись в журнал и возвращает её с присвоенным `id`.
pub fn add(conn: &Connection, kind: &str, title: &str, detail: &str) -> Result<JournalEntry, String> {
    let kind = kind.trim();
    if !JOURNAL_KINDS.contains(&kind) {
        return Err(format!(
            "Неизвестный тип записи журнала: «{kind}». Допустимо: {}.",
            JOURNAL_KINDS.join(", ")
        ));
    }
    let title = truncate_chars(title.trim(), MAX_TITLE_CHARS);
    if title.is_empty() {
        return Err("Заголовок записи журнала не может быть пустым.".to_string());
    }
    let detail = truncate_chars(detail.trim(), MAX_DETAIL_CHARS);
    let time = clock::now_iso();
    conn.execute(
        "INSERT INTO journal (time, kind, title, detail) VALUES (?1, ?2, ?3, ?4)",
        params![time, kind, title, detail],
    )
    .map_err(|error| format!("Не удалось записать событие в журнал: {error}"))?;
    let id = conn.last_insert_rowid();
    Ok(JournalEntry {
        id,
        time,
        kind: kind.to_string(),
        title,
        detail,
    })
}

/// Последние записи журнала, сначала новые. `limit` ограничивается 1..=500.
pub fn list(conn: &Connection, limit: u32) -> Result<Vec<JournalEntry>, String> {
    let limit = limit.clamp(1, 500);
    let mut stmt = conn
        .prepare("SELECT id, time, kind, title, detail FROM journal ORDER BY id DESC LIMIT ?1")
        .map_err(|error| format!("Не удалось прочитать журнал: {error}"))?;
    let rows = stmt
        .query_map(params![limit], |row| {
            Ok(JournalEntry {
                id: row.get(0)?,
                time: row.get(1)?,
                kind: row.get(2)?,
                title: row.get(3)?,
                detail: row.get(4)?,
            })
        })
        .map_err(|error| format!("Не удалось прочитать журнал: {error}"))?;
    let mut entries = Vec::new();
    for row in rows {
        entries.push(row.map_err(|error| format!("Не удалось прочитать запись журнала: {error}"))?);
    }
    Ok(entries)
}

/// Очищает журнал. Возвращает число удалённых записей.
pub fn clear(conn: &Connection) -> Result<usize, String> {
    conn.execute("DELETE FROM journal", [])
        .map_err(|error| format!("Не удалось очистить журнал: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Database;

    #[test]
    fn add_list_and_clear() {
        let db = Database::open_in_memory().unwrap();
        let first = add(db.conn(), "catalog", "Каталог импортирован", "Записей: 513").unwrap();
        let second = add(db.conn(), "queue", "В очередь добавлен «RustWTM»", "Демо-режим").unwrap();
        assert!(second.id > first.id);
        assert!(first.time.ends_with('Z'));

        let entries = list(db.conn(), 10).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "В очередь добавлен «RustWTM»", "сначала новые");
        assert_eq!(entries[1].kind, "catalog");

        assert_eq!(list(db.conn(), 1).unwrap().len(), 1);
        assert_eq!(clear(db.conn()).unwrap(), 2);
        assert!(list(db.conn(), 10).unwrap().is_empty());
    }

    #[test]
    fn rejects_unknown_kind_and_empty_title() {
        let db = Database::open_in_memory().unwrap();
        let error = add(db.conn(), "mystery", "Заголовок", "").expect_err("тип должен проверяться");
        assert!(error.contains("Неизвестный тип"), "{error}");
        let error = add(db.conn(), "system", "   ", "").expect_err("пустой заголовок недопустим");
        assert!(error.contains("не может быть пустым"), "{error}");
    }

    #[test]
    fn accepts_download_kind() {
        let db = Database::open_in_memory().unwrap();
        let entry = add(db.conn(), "download", "Загрузка начата: тест", "Пакет p").unwrap();
        assert_eq!(entry.kind, "download");
        let error = add(db.conn(), "mystery", "Заголовок", "").expect_err("тип должен проверяться");
        assert!(error.contains("Неизвестный тип"), "{error}");
    }

    #[test]
    fn truncates_long_fields() {
        let db = Database::open_in_memory().unwrap();
        let long_title = "т".repeat(500);
        let long_detail = "д".repeat(5000);
        let entry = add(db.conn(), "system", &long_title, &long_detail).unwrap();
        assert_eq!(entry.title.chars().count(), MAX_TITLE_CHARS);
        assert_eq!(entry.detail.chars().count(), MAX_DETAIL_CHARS);
        assert!(entry.title.ends_with('…'));
    }
}

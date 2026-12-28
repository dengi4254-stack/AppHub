//! Ядро каталога: импорт манифеста в SQLite, поиск, фильтры, фасеты, обзор.
//!
//! Источник данных — `catalog/apps.json` (черновик схемы `0.1.0-draft`).
//! При первом запуске и при изменении файла манифест импортируется в SQLite
//! одной транзакцией; повторный запуск с тем же SHA-256 ничего не переписывает.
//! Поиск и сводка читаются из базы; совместимость с текущей ОС вычисляется
//! по полям `windows.*` и `architectures` (см. [`super::compat`]).

use super::compat::{self, CompatTarget, CompatibilityInfo, CompatibilityStatus};
use super::labels;
use super::{
    AppRecord, CatalogManifest, CatalogStats, CatalogTarget, FREE_STATUS_VALUES, KNOWN_CATEGORIES,
    LINK_STATUSES, RECORD_TYPES, RISK_VALUES, VERIFICATION_STATUSES,
};
use crate::clock;
use crate::journal;
use crate::storage::{self, AppliedMigration};
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const DEFAULT_PAGE_SIZE: u32 = 48;
pub const MAX_PAGE_SIZE: u32 = 200;

/// Корзины зрелости для фильтра и фасетов (поле `maturity` — свободный текст).
pub const MATURITY_BUCKETS: [&str; 7] = ["A", "A/B", "B", "B/C", "C", "other", "unknown"];

const MATURITY_BUCKET_SQL: &str = "CASE WHEN maturity IN ('', 'unknown') THEN 'unknown' \
     WHEN maturity IN ('A', 'A/B', 'B', 'B/C', 'C') THEN maturity ELSE 'other' END";

const STATUS_SORT_SQL: &str = "CASE verification_status \
     WHEN 'catalog_checked_edition_2' THEN 0 \
     WHEN 'catalog_only' THEN 1 \
     WHEN 'ecosystem_reference' THEN 2 \
     WHEN 'name_only' THEN 3 ELSE 4 END ASC, catalog_order ASC";

const TYPE_SORT_SQL: &str = "CASE record_type \
     WHEN 'application' THEN 0 \
     WHEN 'ecosystem_tool' THEN 1 \
     WHEN 'candidate_name' THEN 2 ELSE 3 END ASC, catalog_order ASC";

fn db_err(error: impl std::fmt::Display) -> String {
    format!("Ошибка базы данных каталога: {error}")
}

// ---------------------------------------------------------------------------
// Модели ответов (сериализуются в UI)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CatalogMeta {
    pub schema_version: String,
    pub catalog_version: String,
    pub generated_at: String,
    pub source_date: String,
    pub target: CatalogTarget,
    pub notes: String,
    pub stats: CatalogStats,
    pub manifest_sha256: String,
    pub imported_at: String,
    pub source_path: String,
    /// `"sqlite"` в приложении; браузерный предпросмотр подставляет `"browser"`.
    pub storage: String,
    pub db_schema_version: i64,
    pub migrations: Vec<AppliedMigration>,
}

/// Итог синхронизации манифеста с базой.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncOutcome {
    pub meta: CatalogMeta,
    pub imported: bool,
    /// `"first_import"`, `"manifest_changed"` или `"unchanged"`.
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogItem {
    pub app: AppRecord,
    pub compatibility: CompatibilityInfo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FacetCount {
    pub value: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CatalogFacets {
    pub total: u32,
    pub record_types: Vec<FacetCount>,
    pub verification_status: Vec<FacetCount>,
    pub link_status: Vec<FacetCount>,
    pub categories: Vec<FacetCount>,
    pub compatibility: Vec<FacetCount>,
    pub risk: Vec<FacetCount>,
    pub free_status: Vec<FacetCount>,
    pub licenses: Vec<FacetCount>,
    pub maturity: Vec<FacetCount>,
    pub flags: Vec<FacetCount>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CatalogQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub record_type: Option<String>,
    #[serde(default)]
    pub link_status: Option<String>,
    #[serde(default)]
    pub compatibility: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub maturity: Option<String>,
    #[serde(default)]
    pub risk: Option<String>,
    #[serde(default)]
    pub free_status: Option<String>,
    #[serde(default)]
    pub flag: Option<String>,
    #[serde(default)]
    pub sort: Option<String>,
    #[serde(default)]
    pub limit: Option<u32>,
    #[serde(default)]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogSearchResult {
    pub items: Vec<CatalogItem>,
    pub total: u32,
    pub offset: u32,
    pub limit: u32,
    pub facets: CatalogFacets,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoryInfo {
    pub slug: String,
    pub count: u32,
    pub examples: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogOverview {
    pub recommendations: Vec<AppRecord>,
    pub attention: Vec<AppRecord>,
    pub categories: Vec<CategoryInfo>,
    pub facets: CatalogFacets,
}

// ---------------------------------------------------------------------------
// Метаданные
// ---------------------------------------------------------------------------

fn meta_opt(conn: &Connection, key: &str) -> Result<Option<String>, String> {
    conn.query_row(
        "SELECT value FROM catalog_meta WHERE key = ?1",
        params![key],
        |row| row.get(0),
    )
    .optional()
    .map_err(db_err)
}

fn meta_req(conn: &Connection, key: &str) -> Result<String, String> {
    meta_opt(conn, key)?.ok_or_else(|| "Каталог ещё не импортирован в базу данных.".to_string())
}

fn meta_put(conn: &Connection, key: &str, value: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO catalog_meta (key, value) VALUES (?1, ?2)",
        params![key, value],
    )
    .map(|_| ())
    .map_err(db_err)
}

/// Импортирован ли уже каталог в базу (есть ли метаданные манифеста).
pub fn is_imported(conn: &Connection) -> Result<bool, String> {
    let present: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM catalog_meta WHERE key = 'manifest_sha256'",
            [],
            |row| row.get(0),
        )
        .map_err(db_err)?;
    Ok(present > 0)
}

/// Читает метаданные импортированного каталога (включая сведения о схеме БД).
pub fn read_meta(conn: &Connection) -> Result<CatalogMeta, String> {
    let target_json = meta_req(conn, "target_json")?;
    let stats_json = meta_req(conn, "stats_json")?;
    let target: CatalogTarget = serde_json::from_str(&target_json)
        .map_err(|error| format!("Повреждены метаданные каталога (target): {error}"))?;
    let stats: CatalogStats = serde_json::from_str(&stats_json)
        .map_err(|error| format!("Повреждены метаданные каталога (stats): {error}"))?;
    Ok(CatalogMeta {
        schema_version: meta_req(conn, "schema_version")?,
        catalog_version: meta_req(conn, "catalog_version")?,
        generated_at: meta_req(conn, "generated_at")?,
        source_date: meta_req(conn, "source_date")?,
        target,
        notes: meta_opt(conn, "notes")?.unwrap_or_default(),
        stats,
        manifest_sha256: meta_req(conn, "manifest_sha256")?,
        imported_at: meta_req(conn, "imported_at")?,
        source_path: meta_opt(conn, "source_path")?.unwrap_or_default(),
        storage: "sqlite".to_string(),
        db_schema_version: storage::schema_version(conn)?,
        migrations: storage::applied_migrations(conn)?,
    })
}

// ---------------------------------------------------------------------------
// Импорт манифеста
// ---------------------------------------------------------------------------

/// SHA-256 строки манифеста в шестнадцатеричном виде (нижний регистр).
pub fn manifest_sha256(json: &str) -> String {
    let digest = Sha256::digest(json.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Читает и валидирует манифест с диска и синхронизирует его с базой.
pub fn sync_manifest(conn: &mut Connection, path: &Path) -> Result<SyncOutcome, String> {
    let json = std::fs::read_to_string(path)
        .map_err(|error| format!("Не удалось прочитать каталог {}: {error}", path.display()))?;
    let manifest = super::parse_manifest(&json)
        .map_err(|error| format!("Каталог {} отклонён: {error}", path.display()))?;
    let hash = manifest_sha256(&json);
    sync_parsed(conn, &manifest, &hash, &path.display().to_string())
}

/// Синхронизирует уже разобранный манифест с базой.
///
/// Если в базе тот же SHA-256 и совпадает число записей, импорт не выполняется.
/// Иначе таблицы каталога перезаписываются одной транзакцией, а в журнал
/// добавляется событие импорта. Журнал и настройки при этом сохраняются.
pub fn sync_parsed(
    conn: &mut Connection,
    manifest: &CatalogManifest,
    hash: &str,
    source_path: &str,
) -> Result<SyncOutcome, String> {
    let current_hash = meta_opt(conn, "manifest_sha256")?;
    let stored_apps: i64 = conn
        .query_row("SELECT COUNT(*) FROM apps", [], |row| row.get(0))
        .map_err(db_err)?;
    if current_hash.as_deref() == Some(hash) && stored_apps as usize == manifest.apps.len() {
        return Ok(SyncOutcome {
            meta: read_meta(conn)?,
            imported: false,
            reason: "unchanged".to_string(),
        });
    }
    let reason = if current_hash.is_none() {
        "first_import"
    } else {
        "manifest_changed"
    };

    let imported_at = clock::now_iso();
    let tx = conn.transaction().map_err(db_err)?;
    tx.execute("DELETE FROM app_categories", []).map_err(db_err)?;
    tx.execute("DELETE FROM app_review_flags", []).map_err(db_err)?;
    tx.execute("DELETE FROM apps", []).map_err(db_err)?;
    tx.execute("DELETE FROM catalog_meta", []).map_err(db_err)?;
    meta_put(&tx, "schema_version", &manifest.schema_version)?;
    meta_put(&tx, "catalog_version", &manifest.catalog_version)?;
    meta_put(&tx, "generated_at", &manifest.generated_at)?;
    meta_put(&tx, "source_date", &manifest.source_date)?;
    meta_put(
        &tx,
        "target_json",
        &serde_json::to_string(&manifest.target)
            .map_err(|error| format!("Не удалось сериализовать target: {error}"))?,
    )?;
    meta_put(&tx, "notes", &manifest.notes)?;
    meta_put(
        &tx,
        "stats_json",
        &serde_json::to_string(&manifest.stats)
            .map_err(|error| format!("Не удалось сериализовать stats: {error}"))?,
    )?;
    meta_put(&tx, "manifest_sha256", hash)?;
    meta_put(&tx, "imported_at", &imported_at)?;
    meta_put(&tx, "source_path", source_path)?;

    {
        let mut insert_app = tx
            .prepare(
                "INSERT INTO apps (
                   id, name, name_sort, record_type, catalog_order, verification_status,
                   link_status, risk, free_status, maturity, license, license_status,
                   stack_raw, summary_source, architectures,
                   win10_supported, win10_minimum, win10_confidence,
                   win11_supported, win11_minimum, win11_confidence,
                   search_text, record_json
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15,
                           ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23)",
            )
            .map_err(db_err)?;
        let mut insert_category = tx
            .prepare("INSERT INTO app_categories (app_id, category) VALUES (?1, ?2)")
            .map_err(db_err)?;
        let mut insert_flag = tx
            .prepare("INSERT INTO app_review_flags (app_id, flag) VALUES (?1, ?2)")
            .map_err(db_err)?;

        for (index, app) in manifest.apps.iter().enumerate() {
            let architectures = serde_json::to_string(&app.architectures)
                .map_err(|error| format!("Не удалось сериализовать architectures: {error}"))?;
            let record_json = serde_json::to_string(app)
                .map_err(|error| format!("Не удалось сериализовать запись «{}»: {error}", app.id))?;
            let search_text = build_search_text(app);
            let name_sort = name_sort_key(&app.name);
            let min10 = clean_minimum(&app.windows.win10.minimum);
            let min11 = clean_minimum(&app.windows.win11.minimum);

            insert_app
                .execute(params![
                    app.id,
                    app.name,
                    name_sort,
                    app.record_type,
                    index as i64,
                    app.verification_status,
                    app.link_status,
                    app.risk,
                    app.free_status,
                    app.maturity,
                    app.license,
                    app.license_status,
                    app.stack_raw,
                    app.summary_source,
                    architectures,
                    supported_to_sql(app.windows.win10.supported),
                    min10,
                    app.windows.win10.confidence,
                    supported_to_sql(app.windows.win11.supported),
                    min11,
                    app.windows.win11.confidence,
                    search_text,
                    record_json,
                ])
                .map_err(db_err)?;

            for category in &app.categories {
                insert_category
                    .execute(params![app.id, category])
                    .map_err(db_err)?;
            }
            for flag in &app.review_flags {
                insert_flag.execute(params![app.id, flag]).map_err(db_err)?;
            }
        }
    }

    journal::add(
        &tx,
        "catalog",
        "Каталог импортирован в SQLite",
        &format!(
            "Записей: {} · схема {} · версия {} · sha256 {}",
            manifest.apps.len(),
            manifest.schema_version,
            manifest.catalog_version,
            hash
        ),
    )?;
    tx.commit().map_err(db_err)?;

    Ok(SyncOutcome {
        meta: read_meta(conn)?,
        imported: true,
        reason: reason.to_string(),
    })
}

fn supported_to_sql(value: Option<bool>) -> Option<i64> {
    value.map(|flag| if flag { 1 } else { 0 })
}

fn clean_minimum(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

/// Ключ сортировки по названию: нижний регистр, ё→е.
fn name_sort_key(name: &str) -> String {
    name.trim().to_lowercase().replace('ё', "е")
}

/// Нормализация текста для поиска: нижний регистр, ё→е, одиночные пробелы.
pub fn normalize_search(value: &str) -> String {
    let lower = value.to_lowercase().replace('ё', "е");
    lower.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn push_label(parts: &mut Vec<String>, table: &[(&str, &'static str)], key: &str) {
    if let Some(label) = labels::lookup(table, key) {
        parts.push(label.to_string());
    }
}

/// Поисковый текст записи (нормализованный). Повторяет `searchHaystack`
/// из `src/lib/catalog.ts`: имя, описание, стек, лицензия, зрелость,
/// подписи статусов/категорий/флагов, блок проверки редакции 2.
pub fn build_search_text(app: &AppRecord) -> String {
    let mut parts: Vec<String> = vec![
        app.id.clone(),
        app.name.clone(),
        app.summary.clone(),
        app.stack_raw.clone(),
        app.license.clone(),
        app.maturity.clone(),
        app.record_type.clone(),
        app.verification_status.clone(),
        app.link_status.clone(),
    ];
    push_label(&mut parts, labels::RECORD_TYPE_LABELS, &app.record_type);
    push_label(
        &mut parts,
        labels::VERIFICATION_LABELS,
        &app.verification_status,
    );
    push_label(&mut parts, labels::LINK_STATUS_LABELS, &app.link_status);
    for category in &app.categories {
        parts.push(category.clone());
        push_label(&mut parts, labels::CATEGORY_LABELS, category);
    }
    for flag in &app.review_flags {
        if let Some(label) = labels::lookup(labels::REVIEW_FLAG_LABELS, flag) {
            parts.push(label.to_string());
        } else {
            parts.push(flag.clone());
        }
    }
    for flag in &app.audit_flags {
        if let Some(label) = labels::lookup(labels::AUDIT_FLAG_LABELS, flag) {
            parts.push(label.to_string());
        } else {
            parts.push(flag.clone());
        }
    }
    if let Some(e2) = &app.edition2_verification {
        parts.push(e2.windows.clone());
        parts.push(e2.stack_license.clone());
        parts.push(e2.findings.clone());
        parts.push(e2.recommendation.clone());
    }
    normalize_search(&parts.join(" "))
}

// ---------------------------------------------------------------------------
// Поиск
// ---------------------------------------------------------------------------

fn known<'a>(value: &'a Option<String>, allowed: &[&str]) -> Option<&'a str> {
    let trimmed = value.as_deref()?.trim();
    if allowed.contains(&trimmed) {
        Some(trimmed)
    } else {
        None
    }
}

fn push_clause(
    clauses: &mut Vec<String>,
    values: &mut Vec<Value>,
    value: Value,
    make_clause: impl FnOnce(usize) -> String,
) {
    values.push(value);
    let index = values.len();
    clauses.push(make_clause(index));
}

fn escape_like(token: &str) -> String {
    let mut out = String::with_capacity(token.len());
    for ch in token.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn order_by_sql(sort: &Option<String>) -> &'static str {
    match sort.as_deref().map(str::trim) {
        Some("name") => "name_sort ASC, catalog_order ASC",
        Some("status") => STATUS_SORT_SQL,
        Some("type") => TYPE_SORT_SQL,
        _ => "catalog_order ASC",
    }
}

fn sql_string_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// SQL-условие «значение входит в разрешённый набор идентификаторов».
/// `None` — без ограничения; пустой набор — ни одной записи.
fn allowed_condition(expr: &str, allowed: Option<&BTreeSet<String>>) -> Option<String> {
    match allowed {
        None => None,
        Some(ids) if ids.is_empty() => Some("1 = 0".to_string()),
        Some(ids) => Some(format!(
            "{expr} IN ({})",
            ids.iter()
                .map(|id| sql_string_literal(id))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Поиск и фильтрация каталога. Фильтр совместимости считается по текущей
/// ОС; фасеты — по всему каталогу (сколько записей в каждом значении).
pub fn search(
    conn: &Connection,
    query: &CatalogQuery,
    target: &CompatTarget,
) -> Result<CatalogSearchResult, String> {
    search_visible(conn, query, target, None)
}

/// То же, что [`search`], но с ограничением набора видимых записей каталога
/// (например, только приложения с пакетами в индексе).
pub fn search_visible(
    conn: &Connection,
    query: &CatalogQuery,
    target: &CompatTarget,
    allowed: Option<&BTreeSet<String>>,
) -> Result<CatalogSearchResult, String> {
    let mut clauses: Vec<String> = Vec::new();
    let mut values: Vec<Value> = Vec::new();

    let normalized_query = normalize_search(query.q.as_deref().unwrap_or(""));
    for token in normalized_query.split(' ').filter(|token| !token.is_empty()) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(format!("%{}%", escape_like(token))),
            |index| format!("search_text LIKE ?{index} ESCAPE '\\'"),
        );
    }

    if let Some(status) = known(&query.status, &VERIFICATION_STATUSES) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(status.to_string()),
            |index| format!("verification_status = ?{index}"),
        );
    }
    if let Some(record_type) = known(&query.record_type, &RECORD_TYPES) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(record_type.to_string()),
            |index| format!("record_type = ?{index}"),
        );
    }
    if let Some(category) = known(&query.category, &KNOWN_CATEGORIES) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(category.to_string()),
            |index| {
                format!(
                    "EXISTS (SELECT 1 FROM app_categories c WHERE c.app_id = apps.id AND c.category = ?{index})"
                )
            },
        );
    }
    if let Some(link_status) = known(&query.link_status, &LINK_STATUSES) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(link_status.to_string()),
            |index| format!("link_status = ?{index}"),
        );
    }
    if let Some(license) = query.license.as_deref().map(str::trim).filter(|value| {
        !value.is_empty() && value.chars().count() <= 100
    }) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(license.to_string()),
            |index| format!("license = ?{index}"),
        );
    }
    if let Some(maturity) = known(&query.maturity, &MATURITY_BUCKETS) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(maturity.to_string()),
            |index| format!("{MATURITY_BUCKET_SQL} = ?{index}"),
        );
    }
    if let Some(risk) = known(&query.risk, &RISK_VALUES) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(risk.to_string()),
            |index| format!("risk = ?{index}"),
        );
    }
    if let Some(free_status) = known(&query.free_status, &FREE_STATUS_VALUES) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(free_status.to_string()),
            |index| format!("free_status = ?{index}"),
        );
    }
    if let Some(flag) = query.flag.as_deref().map(str::trim).filter(|value| {
        !value.is_empty() && value.chars().count() <= 100
    }) {
        push_clause(
            &mut clauses,
            &mut values,
            Value::Text(flag.to_string()),
            |index| {
                format!(
                    "EXISTS (SELECT 1 FROM app_review_flags f WHERE f.app_id = apps.id AND f.flag = ?{index})"
                )
            },
        );
    }

    if let Some(condition) = allowed_condition("apps.id", allowed) {
        clauses.push(condition);
    }
    let where_sql = if clauses.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", clauses.join(" AND "))
    };
    let sql = format!(
        "SELECT record_json FROM apps{where_sql} ORDER BY {}",
        order_by_sql(&query.sort)
    );

    let mut apps: Vec<AppRecord> = Vec::new();
    {
        let mut stmt = conn.prepare(&sql).map_err(db_err)?;
        let rows = stmt
            .query_map(params_from_iter(values.iter()), |row| row.get::<_, String>(0))
            .map_err(db_err)?;
        for row in rows {
            let json = row.map_err(db_err)?;
            let app: AppRecord = serde_json::from_str(&json)
                .map_err(|error| format!("Повреждена запись каталога в базе: {error}"))?;
            apps.push(app);
        }
    }

    let compat_filter = query
        .compatibility
        .as_deref()
        .and_then(|code| CompatibilityStatus::from_code(code.trim()));
    let mut matched: Vec<CatalogItem> = Vec::with_capacity(apps.len());
    for app in apps {
        let compatibility = compat::evaluate(&app, target);
        if let Some(expected) = compat_filter {
            if compatibility.status != expected {
                continue;
            }
        }
        matched.push(CatalogItem {
            app,
            compatibility,
        });
    }

    let total = matched.len() as u32;
    let offset = query.offset.unwrap_or(0);
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);
    let items: Vec<CatalogItem> = matched
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect();
    let facets = compute_facets_visible(conn, target, allowed)?;
    Ok(CatalogSearchResult {
        items,
        total,
        offset,
        limit,
        facets,
    })
}

// ---------------------------------------------------------------------------
// Фасеты, обзор, карточка, категории
// ---------------------------------------------------------------------------

fn group_counts(conn: &Connection, sql: &str) -> Result<BTreeMap<String, u32>, String> {
    let mut stmt = conn.prepare(sql).map_err(db_err)?;
    let rows = stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))
        .map_err(db_err)?;
    let mut map = BTreeMap::new();
    for row in rows {
        let (key, count) = row.map_err(db_err)?;
        map.insert(key, count.max(0) as u32);
    }
    Ok(map)
}

fn ordered_counts(map: &BTreeMap<String, u32>, order: &[&str]) -> Vec<FacetCount> {
    let mut result: Vec<FacetCount> = order
        .iter()
        .map(|value| FacetCount {
            value: (*value).to_string(),
            count: map.get(*value).copied().unwrap_or(0),
        })
        .collect();
    for (value, count) in map {
        if !order.contains(&value.as_str()) {
            result.push(FacetCount {
                value: value.clone(),
                count: *count,
            });
        }
    }
    result
}

fn fetch_records(conn: &Connection, sql: &str) -> Result<Vec<AppRecord>, String> {
    let mut stmt = conn.prepare(sql).map_err(db_err)?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(db_err)?;
    let mut records = Vec::new();
    for row in rows {
        let json = row.map_err(db_err)?;
        let app: AppRecord = serde_json::from_str(&json)
            .map_err(|error| format!("Повреждена запись каталога в базе: {error}"))?;
        records.push(app);
    }
    Ok(records)
}

/// Фасеты по всему каталогу: сколько записей в каждом значении фильтров.
pub fn compute_facets(conn: &Connection, target: &CompatTarget) -> Result<CatalogFacets, String> {
    compute_facets_visible(conn, target, None)
}

fn facet_count_sql(conn: &Connection, sql: &str) -> Result<Vec<FacetCount>, String> {
    let mut stmt = conn.prepare(sql).map_err(db_err)?;
    let rows = stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))
        .map_err(db_err)?;
    let mut out = Vec::new();
    for row in rows {
        let (value, count) = row.map_err(db_err)?;
        out.push(FacetCount {
            value,
            count: count.max(0) as u32,
        });
    }
    Ok(out)
}

/// Фасеты с ограничением набора видимых записей каталога.
pub fn compute_facets_visible(
    conn: &Connection,
    target: &CompatTarget,
    allowed: Option<&BTreeSet<String>>,
) -> Result<CatalogFacets, String> {
    let apps_where = allowed_condition("id", allowed)
        .map(|condition| format!(" WHERE {condition}"))
        .unwrap_or_default();
    let total: i64 = conn
        .query_row(&format!("SELECT COUNT(*) FROM apps{apps_where}"), [], |row| row.get(0))
        .map_err(db_err)?;

    let record_types_map = group_counts(
        conn,
        &format!("SELECT record_type, COUNT(*) FROM apps{apps_where} GROUP BY record_type"),
    )?;
    let verification_map = group_counts(
        conn,
        &format!("SELECT verification_status, COUNT(*) FROM apps{apps_where} GROUP BY verification_status"),
    )?;
    let link_map = group_counts(
        conn,
        &format!("SELECT link_status, COUNT(*) FROM apps{apps_where} GROUP BY link_status"),
    )?;
    let risk_map = group_counts(
        conn,
        &format!("SELECT risk, COUNT(*) FROM apps{apps_where} GROUP BY risk"),
    )?;
    let free_map = group_counts(
        conn,
        &format!("SELECT free_status, COUNT(*) FROM apps{apps_where} GROUP BY free_status"),
    )?;
    let maturity_map = group_counts(
        conn,
        &format!("SELECT {MATURITY_BUCKET_SQL}, COUNT(*) FROM apps{apps_where} GROUP BY 1"),
    )?;
    let license_map = group_counts(
        conn,
        &format!(
            "SELECT CASE WHEN license = '' THEN 'unknown' ELSE license END, COUNT(*) FROM apps{apps_where} GROUP BY 1"
        ),
    )?;

    let categories = facet_count_sql(
        conn,
        &match allowed_condition("c.app_id", allowed) {
            Some(condition) => format!(
                "SELECT c.category, COUNT(*) FROM app_categories c WHERE {condition} GROUP BY c.category ORDER BY COUNT(*) DESC, c.category ASC"
            ),
            None => "SELECT category, COUNT(*) FROM app_categories GROUP BY category ORDER BY COUNT(*) DESC, category ASC".to_string(),
        },
    )?;

    let flags = facet_count_sql(
        conn,
        &match allowed_condition("f.app_id", allowed) {
            Some(condition) => format!(
                "SELECT f.flag, COUNT(*) FROM app_review_flags f WHERE {condition} GROUP BY f.flag ORDER BY COUNT(*) DESC, f.flag ASC"
            ),
            None => "SELECT flag, COUNT(*) FROM app_review_flags GROUP BY flag ORDER BY COUNT(*) DESC, flag ASC".to_string(),
        },
    )?;

    // Лицензии: известные — по убыванию количества, «unknown» — в конце.
    let mut licenses: Vec<FacetCount> = license_map
        .iter()
        .filter(|(value, _)| value.as_str() != "unknown")
        .map(|(value, count)| FacetCount {
            value: value.clone(),
            count: *count,
        })
        .collect();
    licenses.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
    if let Some(count) = license_map.get("unknown") {
        licenses.push(FacetCount {
            value: "unknown".to_string(),
            count: *count,
        });
    }

    // Совместимость считается по каждой видимой записи для текущей системы.
    let mut compat_map: BTreeMap<String, u32> = BTreeMap::new();
    for app in fetch_records(conn, &format!("SELECT record_json FROM apps{apps_where}"))? {
        let status = compat::evaluate(&app, target).status;
        *compat_map.entry(status.code().to_string()).or_insert(0) += 1;
    }
    let compat_order: Vec<&str> = CompatibilityStatus::ALL.iter().map(|s| s.code()).collect();

    Ok(CatalogFacets {
        total: total.max(0) as u32,
        record_types: ordered_counts(&record_types_map, &RECORD_TYPES),
        verification_status: ordered_counts(&verification_map, &VERIFICATION_STATUSES),
        link_status: ordered_counts(&link_map, &LINK_STATUSES),
        categories,
        compatibility: ordered_counts(&compat_map, &compat_order),
        risk: ordered_counts(&risk_map, &RISK_VALUES),
        free_status: ordered_counts(&free_map, &FREE_STATUS_VALUES),
        licenses,
        maturity: ordered_counts(&maturity_map, &MATURITY_BUCKETS),
        flags,
    })
}

/// Категории каталога с количеством записей и примерами (по 3 названия).
pub fn list_categories(conn: &Connection) -> Result<Vec<CategoryInfo>, String> {
    list_categories_visible(conn, None)
}

/// Категории каталога с учётом ограничения видимых записей.
pub fn list_categories_visible(
    conn: &Connection,
    allowed: Option<&BTreeSet<String>>,
) -> Result<Vec<CategoryInfo>, String> {
    let where_sql = allowed_condition("c.app_id", allowed)
        .map(|condition| format!(" WHERE {condition}"))
        .unwrap_or_default();
    let sql = format!(
        "SELECT c.category, a.name FROM app_categories c \
         JOIN apps a ON a.id = c.app_id{where_sql} \
         ORDER BY c.category ASC, a.catalog_order ASC"
    );
    let mut stmt = conn.prepare(&sql).map_err(db_err)?;
    let rows = stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
        .map_err(db_err)?;
    let mut map: BTreeMap<String, (u32, Vec<String>)> = BTreeMap::new();
    for row in rows {
        let (slug, name) = row.map_err(db_err)?;
        let entry = map.entry(slug).or_insert((0, Vec::new()));
        entry.0 += 1;
        if entry.1.len() < 3 {
            entry.1.push(name);
        }
    }
    let mut result: Vec<CategoryInfo> = map
        .into_iter()
        .map(|(slug, (count, examples))| CategoryInfo {
            slug,
            count,
            examples,
        })
        .collect();
    result.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.slug.cmp(&b.slug)));
    Ok(result)
}

/// Подборки для обзора: «Рекомендуем начать», «Требуют внимания», категории,
/// фасеты. Порядок записей — как в каталоге.
pub fn get_overview(conn: &Connection, target: &CompatTarget) -> Result<CatalogOverview, String> {
    get_overview_visible(conn, target, None)
}

/// Обзор с ограничением набора видимых записей каталога.
pub fn get_overview_visible(
    conn: &Connection,
    target: &CompatTarget,
    allowed: Option<&BTreeSet<String>>,
) -> Result<CatalogOverview, String> {
    let allowed_and = allowed_condition("apps.id", allowed)
        .map(|condition| format!(" AND {condition}"))
        .unwrap_or_default();
    let recommendation_sql = format!(
        "SELECT record_json FROM apps \
         WHERE verification_status = 'catalog_checked_edition_2' \
           AND record_type = 'application' \
           AND NOT EXISTS (SELECT 1 FROM app_review_flags f \
                           WHERE f.app_id = apps.id \
                             AND f.flag = 'review_possible_shell_or_desktop_change'){allowed_and} \
         ORDER BY catalog_order ASC"
    );
    let recommendation_candidates = fetch_records(conn, &recommendation_sql)?;
    let recommendations: Vec<AppRecord> = recommendation_candidates
        .into_iter()
        .filter(|app| !app.summary.trim().is_empty())
        .take(6)
        .collect();
    let attention_sql = format!(
        "SELECT record_json FROM apps \
         WHERE EXISTS (SELECT 1 FROM app_review_flags f \
                       WHERE f.app_id = apps.id \
                         AND f.flag = 'review_possible_shell_or_desktop_change'){allowed_and} \
         ORDER BY catalog_order ASC LIMIT 4"
    );
    let attention = fetch_records(conn, &attention_sql)?;
    Ok(CatalogOverview {
        recommendations,
        attention,
        categories: list_categories_visible(conn, allowed)?,
        facets: compute_facets_visible(conn, target, allowed)?,
    })
}

/// Карточка записи по `id` вместе с оценкой совместимости.
pub fn get_app(
    conn: &Connection,
    id: &str,
    target: &CompatTarget,
) -> Result<Option<CatalogItem>, String> {
    let json: Option<String> = conn
        .query_row(
            "SELECT record_json FROM apps WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_err)?;
    match json {
        None => Ok(None),
        Some(json) => {
            let app: AppRecord = serde_json::from_str(&json)
                .map_err(|error| format!("Повреждена запись каталога в базе: {error}"))?;
            let compatibility = compat::evaluate(&app, target);
            Ok(Some(CatalogItem { app, compatibility }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Database;

    const REAL_MANIFEST_JSON: &str = include_str!("../../../catalog/apps.json");

    fn real_manifest() -> CatalogManifest {
        super::super::parse_manifest(REAL_MANIFEST_JSON).expect("реальный каталог валиден")
    }

    fn seeded_db() -> Database {
        let mut db = Database::open_in_memory().expect("база в памяти");
        let manifest = real_manifest();
        let hash = manifest_sha256(REAL_MANIFEST_JSON);
        let outcome = sync_parsed(db.conn_mut(), &manifest, &hash, "test://catalog/apps.json")
            .expect("импорт реального каталога");
        assert!(outcome.imported);
        db
    }

    fn win10_x64() -> CompatTarget {
        CompatTarget {
            family: Some("windows10".into()),
            build: Some(19_045),
            architecture: Some("x64".into()),
            display: "Windows 10 · сборка 19045 · x64".into(),
        }
    }

    fn search_with(db: &Database, query: CatalogQuery) -> CatalogSearchResult {
        search(db.conn(), &query, &win10_x64()).expect("поиск не должен падать")
    }

    fn ids(result: &CatalogSearchResult) -> Vec<&str> {
        result.items.iter().map(|item| item.app.id.as_str()).collect()
    }

    #[test]
    fn imports_real_manifest_and_skips_unchanged() {
        let mut db = Database::open_in_memory().unwrap();
        let manifest = real_manifest();
        let hash = manifest_sha256(REAL_MANIFEST_JSON);
        assert_eq!(hash.len(), 64);

        let first = sync_parsed(db.conn_mut(), &manifest, &hash, "test://apps.json").unwrap();
        assert!(first.imported);
        assert_eq!(first.reason, "first_import");
        assert_eq!(first.meta.schema_version, "0.1.0-draft");
        assert_eq!(first.meta.catalog_version, "edition-2-stage0-draft");
        assert_eq!(first.meta.stats.records, 513);
        assert_eq!(first.meta.storage, "sqlite");
        assert_eq!(first.meta.db_schema_version, storage::SCHEMA_VERSION);
        assert_eq!(
            first.meta.migrations.len(),
            4,
            "v1 catalog_core + v2 downloads + v3 installs + v4 queue_and_updates"
        );
        assert_eq!(first.meta.manifest_sha256, hash);
        assert!(first.meta.imported_at.ends_with('Z'));

        let count = |table: &str| -> i64 {
            db.conn()
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0))
                .unwrap()
        };
        assert_eq!(count("apps"), 513);
        assert_eq!(count("app_categories"), 578);
        assert_eq!(count("app_review_flags"), 159);

        let entries = journal::list(db.conn(), 10).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].kind, "catalog");
        assert!(entries[0].title.contains("импортирован"), "{}", entries[0].title);

        // Повторная синхронизация с тем же хешем ничего не переписывает.
        let second = sync_parsed(db.conn_mut(), &manifest, &hash, "test://apps.json").unwrap();
        assert!(!second.imported);
        assert_eq!(second.reason, "unchanged");
        assert_eq!(journal::list(db.conn(), 10).unwrap().len(), 1, "без лишних записей журнала");

        // Изменённый манифест импортируется заново и попадает в журнал.
        let mut changed = manifest.clone();
        changed.apps[0].summary.push_str(" (изменено в тесте)");
        let third = sync_parsed(db.conn_mut(), &changed, "deadbeef", "test://apps.json").unwrap();
        assert!(third.imported);
        assert_eq!(third.reason, "manifest_changed");
        assert_eq!(journal::list(db.conn(), 10).unwrap().len(), 2);
        let item = get_app(db.conn(), &changed.apps[0].id, &win10_x64())
            .unwrap()
            .expect("запись есть");
        assert!(item.app.summary.ends_with("(изменено в тесте)"));
    }

    #[test]
    fn meta_is_missing_before_import() {
        let mut db = Database::open_in_memory().unwrap();
        assert!(!is_imported(db.conn()).unwrap());
        let error = read_meta(db.conn()).expect_err("метаданных ещё нет");
        assert!(error.contains("не импортирован"), "{error}");

        let mut manifest = real_manifest();
        manifest.schema_version = "9.9.9".into();
        // sync_manifest валидирует JSON и отклоняет чужую схему до импорта.
        let dir = std::env::temp_dir().join(format!("app-hub-sync-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("broken.json");
        std::fs::write(&path, "{ not json").unwrap();
        let error = sync_manifest(db.conn_mut(), &path).expect_err("битый JSON отклоняется");
        assert!(error.contains("отклонён"), "{error}");
        let _ = std::fs::remove_dir_all(&dir);

        let error = sync_manifest(db.conn_mut(), Path::new("Z:\\no-such-dir\\apps.json"))
            .expect_err("отсутствующий файл — ошибка");
        assert!(error.contains("Не удалось прочитать каталог"), "{error}");
        assert!(!is_imported(db.conn()).unwrap());
    }

    #[test]
    fn search_filters_by_status_type_and_category() {
        let db = seeded_db();

        let checked = search_with(&db, CatalogQuery { status: Some("catalog_checked_edition_2".into()), ..Default::default() });
        assert_eq!(checked.total, 17);
        assert!(checked.items.iter().all(|item| item.app.verification_status == "catalog_checked_edition_2"));

        assert_eq!(search_with(&db, CatalogQuery { status: Some("name_only".into()), ..Default::default() }).total, 286);
        assert_eq!(search_with(&db, CatalogQuery { status: Some("catalog_only".into()), ..Default::default() }).total, 205);
        assert_eq!(search_with(&db, CatalogQuery { status: Some("ecosystem_reference".into()), ..Default::default() }).total, 5);

        let files = search_with(&db, CatalogQuery { category: Some("files".into()), ..Default::default() });
        assert_eq!(files.total, 52);
        assert!(files.items.iter().all(|item| item.app.categories.iter().any(|c| c == "files")));

        let eco = search_with(&db, CatalogQuery { record_type: Some("ecosystem_tool".into()), ..Default::default() });
        assert_eq!(eco.total, 8);
        assert!(eco.items.iter().all(|item| item.app.record_type == "ecosystem_tool"));

        // Комбинация фильтров: пересечение условий.
        let combined = search_with(&db, CatalogQuery {
            q: Some("rust".into()),
            category: Some("ai_tools".into()),
            status: Some("catalog_checked_edition_2".into()),
            ..Default::default()
        });
        assert!(combined.total > 0 && combined.total < 17, "total={}", combined.total);
        assert!(combined.items.iter().all(|item| {
            item.app.categories.iter().any(|c| c == "ai_tools")
                && item.app.verification_status == "catalog_checked_edition_2"
        }));

        // Неизвестные значения перечислимых фильтров игнорируются.
        let bogus = search_with(&db, CatalogQuery {
            status: Some("bogus".into()),
            category: Some("bogus".into()),
            record_type: Some("bogus".into()),
            link_status: Some("bogus".into()),
            maturity: Some("bogus".into()),
            risk: Some("bogus".into()),
            free_status: Some("bogus".into()),
            compatibility: Some("bogus".into()),
            sort: Some("bogus".into()),
            ..Default::default()
        });
        assert_eq!(bogus.total, 513);
        assert_eq!(ids(&bogus)[0], "winrust", "неизвестная сортировка = порядок каталога");
    }

    #[test]
    fn search_query_tokens_case_and_wildcards() {
        let db = seeded_db();
        let count = |q: &str| search_with(&db, CatalogQuery { q: Some(q.into()), ..Default::default() }).total;

        assert_eq!(count("файловый менеджер"), 7, "keel, yazi, filesmate, teka, elio, winrust, rexplorer");
        assert_eq!(count("ФАЙЛОВЫЙ МЕНЕДЖЕР"), 7);
        assert_eq!(count("  файловый   менеджер "), 7);
        let checked_files = search_with(
            &db,
            CatalogQuery {
                q: Some("файловый менеджер".into()),
                status: Some("catalog_checked_edition_2".into()),
                ..Default::default()
            },
        );
        assert_eq!(checked_files.total, 5, "из них проверены редакцией 2");
        assert_eq!(count("RustWTM"), 1);
        assert_eq!(count("неслово-которого-нет"), 0);
        assert_eq!(count("rustwtm неслово"), 0, "все слова запроса обязательны (AND)");

        // Спецсимволы LIKE экранируются и не работают как шаблоны.
        // Неэкранированный «%» совпал бы со всеми 513 записями.
        assert_eq!(count("%"), 0);
        assert_eq!(count("%%"), 0);
        // «__» как шаблон совпало бы с любыми двумя символами; буквально его в записях нет.
        assert_eq!(count("__"), 0);
        // Одиночное подчёркивание есть буквально в кодах статусов (catalog_only и т. п.).
        assert!(count("_") > 0);

        let rustwtm = search_with(&db, CatalogQuery { q: Some("RustWTM".into()), ..Default::default() });
        assert_eq!(ids(&rustwtm), vec!["rustwtm"]);
        assert_eq!(rustwtm.items[0].app.name, "RustWTM");
    }

    #[test]
    fn search_pagination_and_limit_clamp() {
        let db = seeded_db();
        let first = search_with(&db, CatalogQuery::default());
        assert_eq!(first.total, 513);
        assert_eq!(first.items.len(), 48, "страница по умолчанию");
        assert_eq!(first.offset, 0);
        assert_eq!(first.limit, 48);
        assert_eq!(ids(&first)[0], "winrust");

        let page2 = search_with(&db, CatalogQuery { offset: Some(48), ..Default::default() });
        assert_eq!(page2.items.len(), 48);
        assert!(ids(&page2).iter().all(|id| !ids(&first).contains(id)), "страницы не пересекаются");

        let last = search_with(&db, CatalogQuery { offset: Some(500), ..Default::default() });
        assert_eq!(last.items.len(), 13);
        assert_eq!(last.total, 513);

        let beyond = search_with(&db, CatalogQuery { offset: Some(1000), ..Default::default() });
        assert_eq!(beyond.items.len(), 0);
        assert_eq!(beyond.total, 513);

        let huge = search_with(&db, CatalogQuery { limit: Some(1000), ..Default::default() });
        assert_eq!(huge.items.len(), MAX_PAGE_SIZE as usize);
        assert_eq!(huge.limit, MAX_PAGE_SIZE);
    }

    #[test]
    fn search_filters_by_license_maturity_link_flags_risk_free() {
        let db = seeded_db();
        let total = |query: CatalogQuery| search_with(&db, query).total;

        assert_eq!(total(CatalogQuery { license: Some("MIT".into()), ..Default::default() }), 25);
        assert_eq!(total(CatalogQuery { license: Some("unknown".into()), ..Default::default() }), 464);
        assert_eq!(total(CatalogQuery { license: Some("GPL-3.0".into()), ..Default::default() }), 9);
        assert_eq!(total(CatalogQuery { license: Some("no-such-license".into()), ..Default::default() }), 0);

        assert_eq!(total(CatalogQuery { maturity: Some("A".into()), ..Default::default() }), 19);
        assert_eq!(total(CatalogQuery { maturity: Some("A/B".into()), ..Default::default() }), 20);
        assert_eq!(total(CatalogQuery { maturity: Some("B/C".into()), ..Default::default() }), 24);
        assert_eq!(total(CatalogQuery { maturity: Some("C".into()), ..Default::default() }), 8);
        assert_eq!(total(CatalogQuery { maturity: Some("other".into()), ..Default::default() }), 2);
        assert_eq!(total(CatalogQuery { maturity: Some("unknown".into()), ..Default::default() }), 417);

        assert_eq!(total(CatalogQuery { link_status: Some("missing_url".into()), ..Default::default() }), 291);
        assert_eq!(total(CatalogQuery { link_status: Some("repository".into()), ..Default::default() }), 148);
        assert_eq!(total(CatalogQuery { link_status: Some("catalog_aggregator_url".into()), ..Default::default() }), 1);

        assert_eq!(total(CatalogQuery { flag: Some("review_possible_shell_or_desktop_change".into()), ..Default::default() }), 17);
        assert_eq!(total(CatalogQuery { flag: Some("review_possible_admin_or_service".into()), ..Default::default() }), 9);
        assert_eq!(total(CatalogQuery { flag: Some("review_possible_external_paid".into()), ..Default::default() }), 133);

        // В черновике risk и free_status всегда unknown.
        assert_eq!(total(CatalogQuery { risk: Some("unknown".into()), ..Default::default() }), 513);
        assert_eq!(total(CatalogQuery { risk: Some("high".into()), ..Default::default() }), 0);
        assert_eq!(total(CatalogQuery { free_status: Some("unknown".into()), ..Default::default() }), 513);
        assert_eq!(total(CatalogQuery { free_status: Some("paid_service_required".into()), ..Default::default() }), 0);
    }

    #[test]
    fn compatibility_is_computed_for_current_os() {
        let db = seeded_db();
        let win10 = win10_x64();

        let facets = compute_facets(db.conn(), &win10).unwrap();
        let compat: BTreeMap<&str, u32> = facets
            .compatibility
            .iter()
            .map(|f| (f.value.as_str(), f.count))
            .collect();
        assert_eq!(compat.get("compatible"), Some(&0));
        assert_eq!(compat.get("likely_compatible"), Some(&0));
        assert_eq!(compat.get("needs_verification"), Some(&10));
        assert_eq!(compat.get("incompatible"), Some(&1));
        assert_eq!(compat.get("unknown"), Some(&502));

        let needs = search(db.conn(), &CatalogQuery { compatibility: Some("needs_verification".into()), ..Default::default() }, &win10).unwrap();
        assert_eq!(needs.total, 10);
        assert!(needs.items.iter().all(|item| item.compatibility.status == CompatibilityStatus::NeedsVerification));

        let incompatible = search(db.conn(), &CatalogQuery { compatibility: Some("incompatible".into()), ..Default::default() }, &win10).unwrap();
        assert_eq!(ids(&incompatible), vec!["rexplorer"], "только arm64 при текущей x64");
        assert_eq!(incompatible.items[0].compatibility.status, CompatibilityStatus::Incompatible);

        assert_eq!(
            search(db.conn(), &CatalogQuery { compatibility: Some("compatible".into()), ..Default::default() }, &win10).unwrap().total,
            0
        );

        let rustwtm = get_app(db.conn(), "rustwtm", &win10).unwrap().unwrap();
        assert_eq!(rustwtm.compatibility.status, CompatibilityStatus::NeedsVerification);
        assert!(rustwtm.compatibility.reasons[0].contains("архитектура x64"));

        // Другая цель: Windows 11 arm64 — расклад статусов иной.
        let win11_arm = CompatTarget {
            family: Some("windows11".into()),
            build: Some(22_621),
            architecture: Some("arm64".into()),
            display: "Windows 11 · сборка 22621 · arm64".into(),
        };
        let facets_arm = compute_facets(db.conn(), &win11_arm).unwrap();
        let compat_arm: BTreeMap<&str, u32> = facets_arm
            .compatibility
            .iter()
            .map(|f| (f.value.as_str(), f.count))
            .collect();
        assert_eq!(compat_arm.get("needs_verification"), Some(&4));
        assert_eq!(compat_arm.get("incompatible"), Some(&7));
        assert_eq!(compat_arm.get("unknown"), Some(&502));

        // Без определённой цели совместимость не оценивается.
        let unknown_target = CompatTarget {
            family: None,
            build: None,
            architecture: None,
            display: "браузерный предпросмотр".into(),
        };
        let facets_unknown = compute_facets(db.conn(), &unknown_target).unwrap();
        let unknown_count = facets_unknown
            .compatibility
            .iter()
            .find(|f| f.value == "unknown")
            .map(|f| f.count);
        assert_eq!(unknown_count, Some(513));
    }

    #[test]
    fn visibility_filter_hides_apps_without_packages() {
        let db = seeded_db();
        let allowed: BTreeSet<String> = ["rustwtm", "zoxide", "filesmate", "pueue", "tabiew", "seelen-ui", "opencode"]
            .into_iter()
            .map(str::to_string)
            .collect();
        let query = CatalogQuery { limit: Some(200), ..Default::default() };
        let result = search_visible(db.conn(), &query, &win10_x64(), Some(&allowed)).unwrap();
        assert_eq!(result.total, allowed.len() as u32);
        assert_eq!(result.items.len(), allowed.len());
        assert!(result.items.iter().all(|item| allowed.contains(&item.app.id)));
        assert_eq!(result.facets.total, allowed.len() as u32);
        assert_eq!(result.facets.categories.iter().map(|c| c.count).sum::<u32>() > 0, true);
        let types: BTreeMap<String, u32> = result
            .facets
            .record_types
            .iter()
            .map(|f| (f.value.clone(), f.count))
            .collect();
        assert_eq!(types.get("candidate_name"), Some(&0));
        assert_eq!(types.get("application"), Some(&6));
        assert_eq!(types.get("ecosystem_tool"), Some(&1));
        let compat_total: u32 = result.facets.compatibility.iter().map(|f| f.count).sum();
        assert_eq!(compat_total, allowed.len() as u32);

        let overview = get_overview_visible(db.conn(), &win10_x64(), Some(&allowed)).unwrap();
        assert!(overview.recommendations.iter().all(|app| allowed.contains(&app.id)));
        assert!(overview.attention.iter().all(|app| allowed.contains(&app.id)));
        assert_eq!(overview.facets.total, allowed.len() as u32);
        assert!(overview.categories.iter().all(|category| category.count > 0));
        let cat_total: u32 = overview.categories.iter().map(|category| category.count).sum();
        let facets_cat_total: u32 = overview.facets.categories.iter().map(|c| c.count).sum();
        assert_eq!(cat_total, facets_cat_total);

        // Пустой набор: каталог и поиск пусты, обзор не падает.
        let empty = BTreeSet::new();
        let none = search_visible(db.conn(), &query, &win10_x64(), Some(&empty)).unwrap();
        assert_eq!(none.total, 0);
        assert!(none.items.is_empty());
        assert_eq!(none.facets.total, 0);
        assert!(none.facets.categories.is_empty());
        let empty_overview = get_overview_visible(db.conn(), &win10_x64(), Some(&empty)).unwrap();
        assert!(empty_overview.recommendations.is_empty());
        assert!(empty_overview.attention.is_empty());
        assert!(empty_overview.categories.is_empty());
        assert_eq!(empty_overview.facets.total, 0);

        // Без ограничения поведение прежнее — весь каталог (513 записей).
        let all = search_visible(db.conn(), &query, &win10_x64(), None).unwrap();
        assert_eq!(all.total, 513);
        assert_eq!(all.facets.total, 513);
    }

    #[test]
    fn sorting_orders() {
        let db = seeded_db();
        let names = search_with(&db, CatalogQuery { sort: Some("name".into()), limit: Some(3), ..Default::default() });
        let names: Vec<&str> = names.items.iter().map(|i| i.app.id.as_str()).collect();
        assert_eq!(names, vec!["abtop", "agent-usage", "agent-usage-monitor"]);

        let by_status = search_with(&db, CatalogQuery { sort: Some("status".into()), limit: Some(200), ..Default::default() });
        assert_eq!(by_status.items.len(), 200);
        assert!(by_status.items[..17].iter().all(|i| i.app.verification_status == "catalog_checked_edition_2"));
        assert_eq!(by_status.items[17].app.verification_status, "catalog_only");

        let eco = search_with(&db, CatalogQuery { sort: Some("type".into()), offset: Some(219), limit: Some(8), ..Default::default() });
        assert_eq!(eco.items.len(), 8);
        assert!(eco.items.iter().all(|i| i.app.record_type == "ecosystem_tool"));

        let names_only = search_with(&db, CatalogQuery { sort: Some("type".into()), offset: Some(227), limit: Some(5), ..Default::default() });
        assert!(names_only.items.iter().all(|i| i.app.record_type == "candidate_name"));
    }

    #[test]
    fn overview_matches_catalog_expectations() {
        let db = seeded_db();
        let overview = get_overview(db.conn(), &win10_x64()).unwrap();

        let recommended: Vec<&str> = overview.recommendations.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(recommended, vec!["rustwtm", "keel", "filesmate", "teka", "worktrunk", "cc-switch"]);
        assert!(overview.recommendations.iter().all(|a| a
            .review_flags
            .iter()
            .all(|f| f != "review_possible_shell_or_desktop_change")));

        let attention: Vec<&str> = overview.attention.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(attention, vec!["winrust", "seelen-ui", "core", "pixelperch"]);

        assert_eq!(overview.categories.len(), 18);
        assert_eq!(overview.categories[0].slug, "ai_tools");
        assert_eq!(overview.categories[0].count, 108);
        assert_eq!(overview.categories[0].examples.len(), 3);
        assert_eq!(overview.categories.iter().map(|c| c.count).sum::<u32>(), 578);
        assert!(overview.categories.iter().all(|c| !c.examples.is_empty()));

        assert_eq!(overview.facets.total, 513);
    }

    #[test]
    fn facets_cover_all_filter_values() {
        let db = seeded_db();
        let facets = compute_facets(db.conn(), &win10_x64()).unwrap();
        let map = |list: &[FacetCount]| -> BTreeMap<String, u32> {
            list.iter().map(|f| (f.value.clone(), f.count)).collect()
        };

        let types = map(&facets.record_types);
        assert_eq!(types.get("application"), Some(&219));
        assert_eq!(types.get("ecosystem_tool"), Some(&8));
        assert_eq!(types.get("candidate_name"), Some(&286));

        let verification = map(&facets.verification_status);
        assert_eq!(verification.get("catalog_checked_edition_2"), Some(&17));
        assert_eq!(verification.get("catalog_only"), Some(&205));
        assert_eq!(verification.get("ecosystem_reference"), Some(&5));
        assert_eq!(verification.get("name_only"), Some(&286));

        let links = map(&facets.link_status);
        assert_eq!(links.get("repository"), Some(&148));
        assert_eq!(links.get("homepage"), Some(&1));
        assert_eq!(links.get("search_url"), Some(&66));
        assert_eq!(links.get("generic_github_url"), Some(&6));
        assert_eq!(links.get("catalog_aggregator_url"), Some(&1));
        assert_eq!(links.get("missing_url"), Some(&291));

        assert_eq!(facets.categories.len(), 18);
        assert_eq!(facets.categories[0].value, "ai_tools");
        assert_eq!(facets.categories[0].count, 108);
        assert_eq!(facets.categories.iter().map(|c| c.count).sum::<u32>(), 578);

        assert_eq!(facets.risk.len(), 4);
        assert_eq!(map(&facets.risk).get("unknown"), Some(&513));
        assert_eq!(facets.free_status.len(), 5);
        assert_eq!(map(&facets.free_status).get("unknown"), Some(&513));

        // Лицензии: известные по убыванию количества, unknown — последняя.
        let licenses: Vec<(&str, u32)> = facets.licenses.iter().map(|f| (f.value.as_str(), f.count)).collect();
        assert_eq!(
            &licenses[..4],
            &[("MIT", 25), ("GPL-3.0", 9), ("MIT OR Apache-2.0", 5), ("AGPL-3.0", 3)]
        );
        assert_eq!(licenses.last(), Some(&("unknown", 464)));
        assert_eq!(licenses.len(), 9);

        let maturity = map(&facets.maturity);
        assert_eq!(maturity.get("A"), Some(&19));
        assert_eq!(maturity.get("B"), Some(&23));
        assert_eq!(maturity.get("other"), Some(&2));
        assert_eq!(maturity.get("unknown"), Some(&417));

        let flags: Vec<(&str, u32)> = facets.flags.iter().map(|f| (f.value.as_str(), f.count)).collect();
        assert_eq!(flags.len(), 3);
        assert_eq!(flags[0], ("review_possible_external_paid", 133));
        assert!(flags.contains(&("review_possible_shell_or_desktop_change", 17)));
        assert!(flags.contains(&("review_possible_admin_or_service", 9)));
    }

    #[test]
    fn get_app_and_windows_label_search_work() {
        let db = seeded_db();
        let win10 = win10_x64();

        let rustwtm = get_app(db.conn(), "rustwtm", &win10).unwrap().unwrap();
        assert_eq!(rustwtm.app.name, "RustWTM");
        assert!(rustwtm
            .app
            .edition2_verification
            .as_ref()
            .unwrap()
            .findings
            .contains("ZIP"));
        assert!(get_app(db.conn(), "no-such-app", &win10).unwrap().is_none());

        // Поиск находит по русским подписям категорий из search_text.
        let ai = search_with(&db, CatalogQuery { q: Some("ии-инструменты".into()), category: Some("ai_tools".into()), ..Default::default() });
        assert_eq!(ai.total, 108);
    }
}

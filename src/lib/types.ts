// Типы данных, которыми обмениваются UI и ядро каталога (Rust + SQLite).
// В браузерном предпросмотре те же формы собирает src/lib/browserBackend.ts.

export type ThemeSetting = 'light' | 'dark' | 'system';
export type ResolvedTheme = 'light' | 'dark';

export interface UiSettings {
  theme: ThemeSetting;
}

// --- Проверка обновлений самого App Hub (режим «только уведомление») ---

export type AppUpdateStatus = 'update_available' | 'up_to_date' | 'installed_newer' | 'unavailable';

/** Итог проверки подписанного манифеста обновления App Hub. */
export interface AppUpdateReport {
  status: AppUpdateStatus;
  current_version: string;
  latest_version: string | null;
  published_at: string | null;
  notes: string | null;
  release_url: string;
  checked_at: string;
  signature_verified: boolean;
  message: string | null;
}

export interface CatalogTarget {
  win10_minimum_planned: string;
  win11: string;
  architecture_priority: string[];
}

export interface CatalogStats {
  records: number;
  record_types: Record<string, number>;
  verification_status: Record<string, number>;
  link_status: Record<string, number>;
}

export interface OsSupport {
  supported: boolean | null;
  minimum: string | null;
  confidence: string;
}

export interface WindowsSupport {
  win10: OsSupport;
  win11: OsSupport;
}

/** Цитаты/пересказ строки «Проверенные кандидаты и важные уточнения» (редакция 2). */
export interface Edition2Verification {
  checked_on: string;
  windows: string;
  stack_license: string;
  findings: string;
  recommendation: string;
}

export interface AppRecord {
  id: string;
  name: string;
  record_type: string;
  summary: string;
  summary_source: string;
  stack_raw: string;
  license: string;
  license_status: string;
  free_status: string;
  windows: WindowsSupport;
  architectures: string[];
  architecture_source: string;
  risk: string;
  maturity: string;
  maturity_status: string;
  official_homepage: string | null;
  repository: string | null;
  releases: string | null;
  link_status: string;
  screenshots: unknown[];
  packages: unknown[];
  dependencies: unknown[];
  install_notes: unknown[];
  uninstall_notes: unknown[];
  last_verified: string | null;
  verification_status: string;
  catalog_sections: string[];
  catalog_groups: string[];
  categories: string[];
  edition2_verification: Edition2Verification | null;
  review_flags: string[];
  audit_flags: string[];
}

/** Полный манифест `catalog/apps.json` (используется браузерным предпросмотром и тестами). */
export interface CatalogManifest {
  schema_version: string;
  catalog_version: string;
  generated_at: string;
  source_date: string;
  target: CatalogTarget;
  notes: string;
  stats: CatalogStats;
  apps: AppRecord[];
}

export interface MigrationInfo {
  version: number;
  name: string;
  applied_at: string;
}

/** Метаданные импортированного каталога (ответ `get_catalog_meta`). */
export interface CatalogMeta {
  schema_version: string;
  catalog_version: string;
  generated_at: string;
  source_date: string;
  target: CatalogTarget;
  notes: string;
  stats: CatalogStats;
  manifest_sha256: string;
  imported_at: string;
  source_path: string;
  /** `'sqlite'` в приложении Tauri; `'browser'` в браузерном предпросмотре. */
  storage: 'sqlite' | 'browser';
  db_schema_version: number;
  migrations: MigrationInfo[];
}

/** Итог повторного чтения манифеста (`reload_catalog`). */
export interface CatalogSyncResult {
  meta: CatalogMeta;
  imported: boolean;
  /** `'first_import'`, `'manifest_changed'` или `'unchanged'`. */
  reason: string;
}

export type CompatibilityStatus =
  | 'compatible'
  | 'likely_compatible'
  | 'needs_verification'
  | 'incompatible'
  | 'unknown';

export interface CompatibilityInfo {
  status: CompatibilityStatus;
  /** Для какой системы считался статус: «Windows 10 · сборка 19045 · x64». */
  target: string;
  reasons: string[];
}

/** Запись каталога вместе с оценкой совместимости для текущей системы. */
export interface CatalogItem {
  app: AppRecord;
  compatibility: CompatibilityInfo;
}

export interface FacetCount {
  value: string;
  count: number;
}

export interface CatalogFacets {
  total: number;
  record_types: FacetCount[];
  verification_status: FacetCount[];
  link_status: FacetCount[];
  categories: FacetCount[];
  compatibility: FacetCount[];
  risk: FacetCount[];
  free_status: FacetCount[];
  licenses: FacetCount[];
  maturity: FacetCount[];
  flags: FacetCount[];
}

/** Запрос к ядру каталога (`search_catalog`). Поля — как в Rust `CatalogQuery`. */
export interface CatalogQuery {
  q?: string;
  status?: string;
  category?: string;
  record_type?: string;
  link_status?: string;
  compatibility?: string;
  license?: string;
  maturity?: string;
  risk?: string;
  free_status?: string;
  flag?: string;
  sort?: string;
  limit?: number;
  offset?: number;
}

export interface CatalogSearchResult {
  items: CatalogItem[];
  total: number;
  offset: number;
  limit: number;
  facets: CatalogFacets;
}

export interface CategoryInfo {
  slug: string;
  count: number;
  examples: string[];
}

export interface CatalogOverview {
  recommendations: AppRecord[];
  attention: AppRecord[];
  categories: CategoryInfo[];
  facets: CatalogFacets;
}

export interface WindowsTargetInfo {
  family: 'windows10' | 'windows11' | null;
  label: string;
  version: string;
  major: number | null;
  minor: number | null;
  build: number | null;
  architecture: 'x64' | 'arm64' | 'x86' | null;
  display: string;
}

export interface SystemInfo {
  os: string;
  version: string;
  edition: string | null;
  build: string | null;
  bitness: string | null;
  architecture: string | null;
  app_version: string;
  windows: WindowsTargetInfo;
  free_disk_bytes: number | null;
  /** Добавляется на стороне UI: откуда получены сведения. */
  source?: 'tauri' | 'browser';
}

export type JournalKind =
  | 'catalog'
  | 'queue'
  | 'settings'
  | 'system'
  | 'download'
  | 'install'
  | 'update';

/** Запись журнала событий (SQLite, таблица journal). */
export interface JournalEntry {
  id: number;
  time: string;
  kind: JournalKind;
  title: string;
  detail: string;
}

// --- Этап 3: пакеты и безопасная загрузка ---

export type PackageKind = 'portable_zip' | 'portable_exe' | 'exe' | 'msi' | 'msix' | 'other';
export type PackageArchitecture = 'x64' | 'arm64' | 'x86';

export type PackageSource =
  | { type: 'direct'; url: string; hosts: string[] }
  | { type: 'github_release'; repo: string; tag?: string | null; asset_name: string };

/** Описание пакета из индекса `catalog/packages.json`. */
export interface PackageSpec {
  id: string;
  app_id: string;
  title: string;
  kind: PackageKind;
  architecture: PackageArchitecture;
  version: string;
  source: PackageSource;
  size_bytes?: number | null;
  sha256?: string | null;
  /** Для `portable_zip`: относительный путь к исполняемому файлу внутри архива. */
  executable?: string | null;
  /** Необязательные заметки к версии/релизу для экрана обновления. */
  release_notes?: string | null;
  /** Необязательная лицензия пакета/версии. */
  license?: string | null;
  /** Для `portable_zip`: относительные пути конфигурации внутри папки установки. */
  config_paths?: string[];
  notes?: string;
}

/** Сведения об индексе пакетов (ответ `get_package_index_info`). */
export interface PackageIndexInfo {
  schema_version: string;
  generated_at: string;
  source_date: string;
  notes: string;
  count: number;
  source_path: string;
  sha256: string;
  error: string | null;
}

export type DownloadStatus =
  | 'queued'
  | 'downloading'
  | 'verifying'
  | 'verified'
  | 'unverified_checksum'
  | 'checksum_mismatch'
  | 'failed'
  | 'cancelled'
  | 'interrupted';

export type SignatureStatus = 'trusted' | 'unsigned' | 'invalid' | 'unknown';

/** Задача загрузки (SQLite `downloads`; приходит также событием `downloads://changed`). */
export interface DownloadTask {
  id: string;
  package_id: string;
  app_id: string;
  title: string;
  kind: string;
  version: string;
  source_url: string;
  resolved_url: string | null;
  file_path: string | null;
  expected_sha256: string | null;
  actual_sha256: string | null;
  size_bytes: number | null;
  downloaded_bytes: number;
  status: DownloadStatus;
  error: string | null;
  signature_status: SignatureStatus;
  signature_detail: string | null;
  attempts: number;
  created_at: string;
  updated_at: string;
  completed_at: string | null;
}

// --- Этап 4: установка, инвентаризация, удаление ---

export type InstallStatus =
  | 'planned'
  | 'extracting'
  | 'launching'
  | 'completed'
  | 'completed_unverified'
  | 'failed'
  | 'cancelled';

/** Запись реестра Windows из справочного списка установленных программ. */
export interface SystemProgram {
  key: string;
  name: string;
  version: string;
  publisher: string;
  install_location: string | null;
  uninstall_string: string | null;
  quiet_uninstall_string: string | null;
  hive: string;
  view: string;
  size_kb: number | null;
  install_date: string | null;
}

/** План или операция установки (таблица installs; приходит и событием installs://changed). */
export interface InstallTask {
  id: string;
  package_id: string;
  app_id: string;
  title: string;
  kind: string;
  version: string;
  download_task_id: string | null;
  source_file: string;
  file_sha256: string | null;
  status: InstallStatus;
  target_dir: string | null;
  executable_path: string | null;
  installer_exit_code: number | null;
  result: string | null;
  detected: SystemProgram[];
  error: string | null;
  signature_status: SignatureStatus;
  checksum_verified: boolean;
  requires_risk_acceptance: boolean;
  requires_special_confirmation: boolean;
  warnings: string[];
  created_at: string;
  started_at: string | null;
  finished_at: string | null;
  /** Для обновления: id записи `installed_apps`, которую заменяет операция. */
  update_installed_id: string | null;
  /** Папка резервной копии конфигурации, если пользователь её запросил. */
  backup_dir: string | null;
}

/** Запись реестра установленных через App Hub программ. */
export interface InstalledApp {
  id: string;
  app_id: string;
  package_id: string;
  install_id: string;
  title: string;
  version: string;
  kind: string;
  install_dir: string | null;
  executable_path: string | null;
  uninstall_kind: 'portable_dir' | 'external' | string;
  registry_key: string | null;
  uninstall_string: string | null;
  publisher: string | null;
  size_bytes: number | null;
  installed_at: string;
  /** `installed` | `missing` (папка Portable не найдена на диске). */
  status: 'installed' | 'missing' | string;
}

// --- Этап 5: обновления и очередь операций ---

export type UpdateStatus =
  | 'update_available'
  | 'up_to_date'
  | 'installed_newer'
  | 'unknown'
  | 'no_package'
  | 'blocked';

/** Результат проверки обновления для одной установленной программы. */
export interface UpdateCandidate {
  installed_id: string;
  app_id: string;
  title: string;
  installed_version: string;
  installed_kind: string;
  uninstall_kind: string;
  install_dir: string | null;
  status: UpdateStatus;
  note: string | null;
  available_version: string | null;
  package_id: string | null;
  package_kind: string | null;
  size_bytes: number | null;
  source_page_url: string | null;
  compatibility: CompatibilityInfo | null;
  release_notes: string | null;
  license: string | null;
  license_warning: string | null;
  special_flags: string[];
  warnings: string[];
  config_paths: string[];
  can_queue: boolean;
}

export interface UpdatesReport {
  checked_at: string;
  total_installed: number;
  available: number;
  items: UpdateCandidate[];
  notes: string[];
}

export type QueueAction = 'install' | 'update';

export type QueueStatus =
  | 'pending'
  | 'downloading'
  | 'installing'
  | 'completed'
  | 'unverified'
  | 'failed'
  | 'skipped'
  | 'cancelled';

/** Строка очереди установки/обновления (SQLite `queue_items`). */
export interface QueueItem {
  id: string;
  position: number;
  package_id: string;
  app_id: string;
  title: string;
  action: QueueAction;
  kind: string;
  version: string;
  installed_id: string | null;
  installed_version: string | null;
  status: QueueStatus;
  note: string | null;
  download_task_id: string | null;
  install_id: string | null;
  error: string | null;
  result: string | null;
  created_at: string;
  started_at: string | null;
  finished_at: string | null;
}

/** Пункт очереди с вычисленными для плана требованиями и предупреждениями. */
export interface QueueItemView extends QueueItem {
  package_title: string | null;
  size_bytes: number | null;
  planned_location: string | null;
  requires_risk_acceptance: boolean;
  requires_special_confirmation: boolean;
  special_flags: string[];
  warnings: string[];
  release_notes: string | null;
  license: string | null;
  license_warning: string | null;
  config_backup_paths: string[];
  blocking_reason: string | null;
}

export interface QueueSpecialItem {
  id: string;
  title: string;
  flags: string[];
}

export interface QueueBackupItem {
  id: string;
  title: string;
  paths: string[];
}

export interface QueueSummary {
  total: number;
  pending: number;
  active: number;
  completed: number;
  unverified: number;
  failed: number;
  skipped: number;
  cancelled: number;
  running: boolean;
  can_confirm: boolean;
  total_download_bytes: number;
  unknown_size_items: number;
  risk_item_ids: string[];
  risk_titles: string[];
  special_items: QueueSpecialItem[];
  backup_items: QueueBackupItem[];
  blockers: string[];
  notes: string[];
}

export interface QueueState {
  items: QueueItemView[];
  summary: QueueSummary;
  apps_root: string;
}

/** Фильтры каталога в hash-адресе. */
export interface CatalogFilters {
  q?: string;
  status?: string;
  category?: string;
  type?: string;
  link?: string;
  compat?: string;
  license?: string;
  maturity?: string;
  risk?: string;
  free?: string;
  flag?: string;
  sort?: string;
}

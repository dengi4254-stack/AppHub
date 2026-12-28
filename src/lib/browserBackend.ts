// Браузерный предпросмотр без Tauri: тот же каталог и те же формы данных,
// но вместо Rust/SQLite — чистые функции из catalog.ts и память вкладки.
// Это только режим разработки/предпросмотра; в приложении Tauri команды
// выполняет Rust (src-tauri/src/commands.rs).
//
// Загрузки в предпросмотре имитируются (файлы не скачиваются из сети). Чтобы
// проверить интерфейс загрузки, включите в localStorage флаг
// `apphub.previewDownload = '1'` и перезагрузите страницу: в карточке rustwtm
// появятся тестовые пакеты с явной пометкой «только предпросмотр».

import {
  compatTargetFromSystem,
  getAppLocal,
  getOverviewLocal,
  searchCatalogLocal,
} from './catalog';
import { packageSourceTitle } from './downloads';
import { isActiveQueueStatus, isTerminalQueueStatus } from './queue';
import { compareVersions } from './updates';
import type {
  CatalogItem,
  CatalogManifest,
  CatalogMeta,
  CatalogOverview,
  CatalogQuery,
  CatalogSearchResult,
  CatalogSyncResult,
  DownloadStatus,
  DownloadTask,
  InstallStatus,
  InstallTask,
  InstalledApp,
  JournalEntry,
  JournalKind,
  PackageIndexInfo,
  PackageSpec,
  QueueAction,
  QueueBackupItem,
  QueueItem,
  QueueItemView,
  QueueState,
  QueueSummary,
  SignatureStatus,
  SystemInfo,
  SystemProgram,
  UiSettings,
  UpdateCandidate,
  UpdateStatus,
  UpdatesReport,
} from './types';

export const SUPPORTED_SCHEMA_VERSION = '0.1.0-draft';
const PACKAGES_SCHEMA_VERSION = '0.1.0-draft';
/** Типы пакетов, которые App Hub умеет устанавливать (остальные не делают приложение установимым). */
const INSTALLABLE_KINDS = ['portable_zip', 'portable_exe', 'exe', 'msi'];
const SETTINGS_KEY = 'apphub.settings';
const PREVIEW_DOWNLOAD_KEY = 'apphub.previewDownload';
const DEFAULT_SETTINGS: UiSettings = { theme: 'system' };
const JOURNAL_KINDS: JournalKind[] = [
  'catalog',
  'queue',
  'settings',
  'system',
  'download',
  'install',
  'update',
];
const MAX_JOURNAL_DETAIL = 2000;
const MAX_JOURNAL_TITLE = 200;

interface LoadedCatalog {
  manifest: CatalogManifest;
  meta: CatalogMeta;
  rawText: string;
}

interface LoadedPackages {
  info: PackageIndexInfo;
  packages: PackageSpec[];
}

let catalogPromise: Promise<LoadedCatalog> | null = null;
let loaded: LoadedCatalog | null = null;
let packagesBase: LoadedPackages | null = null;
const journal: JournalEntry[] = [];
let journalSeq = 0;
let journalSeeded = false;

export function browserSystemInfo(): SystemInfo {
  const platform = typeof navigator !== 'undefined' ? navigator.platform : '';
  return {
    os: 'Браузерный предпросмотр',
    version: '',
    edition: null,
    build: null,
    bitness: null,
    architecture: platform || null,
    app_version: '0.1.0',
    windows: {
      family: null,
      label: 'не определена',
      version: '',
      major: null,
      minor: null,
      build: null,
      architecture: null,
      display: 'браузерный предпросмотр (ОС не определяется)',
    },
    free_disk_bytes: null,
    source: 'browser',
  };
}

async function sha256Hex(text: string): Promise<string> {
  try {
    if (typeof crypto !== 'undefined' && crypto.subtle) {
      const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
      return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, '0')).join('');
    }
  } catch {
    // crypto.subtle недоступен — в предпросмотре хеш не показывается
  }
  return '';
}

function validateManifest(manifest: CatalogManifest): void {
  if (!manifest || typeof manifest !== 'object' || !Array.isArray(manifest.apps)) {
    throw new Error('Файл каталога не содержит массив записей apps.');
  }
  if (manifest.schema_version !== SUPPORTED_SCHEMA_VERSION) {
    throw new Error(
      `Неподдерживаемая версия схемы каталога: «${manifest.schema_version}». Ожидается «${SUPPORTED_SCHEMA_VERSION}». Нужна миграция схемы.`,
    );
  }
  if (manifest.stats?.records !== manifest.apps.length) {
    throw new Error(
      `stats.records = ${manifest.stats?.records}, но записей в apps: ${manifest.apps.length}.`,
    );
  }
}

async function fetchCatalog(): Promise<LoadedCatalog> {
  const response = await fetch('/catalog/apps.json', { cache: 'no-store' });
  if (!response.ok) {
    throw new Error(
      `Не удалось загрузить /catalog/apps.json (HTTP ${response.status}). Запустите npm run dev или npm run preview.`,
    );
  }
  const rawText = await response.text();
  let manifest: CatalogManifest;
  try {
    manifest = JSON.parse(rawText) as CatalogManifest;
  } catch (error) {
    throw new Error(
      `Не удалось разобрать JSON каталога: ${error instanceof Error ? error.message : String(error)}`,
    );
  }
  validateManifest(manifest);
  const hash = await sha256Hex(rawText);
  const meta: CatalogMeta = {
    schema_version: manifest.schema_version,
    catalog_version: manifest.catalog_version,
    generated_at: manifest.generated_at,
    source_date: manifest.source_date,
    target: manifest.target,
    notes: manifest.notes,
    stats: manifest.stats,
    manifest_sha256: hash,
    imported_at: new Date().toISOString(),
    source_path: '/catalog/apps.json (HTTP, браузерный предпросмотр)',
    storage: 'browser',
    db_schema_version: 0,
    migrations: [],
  };
  return { manifest, meta, rawText };
}

function pushJournalEntry(kind: JournalKind, title: string, detail: string): JournalEntry {
  journalSeq += 1;
  const entry: JournalEntry = {
    id: journalSeq,
    time: new Date().toISOString(),
    kind,
    title: title.slice(0, MAX_JOURNAL_TITLE),
    detail: detail.slice(0, MAX_JOURNAL_DETAIL),
  };
  journal.unshift(entry);
  if (journal.length > 100) journal.length = 100;
  return entry;
}

function seedJournal(data: LoadedCatalog, reloaded: boolean): void {
  if (journalSeeded && !reloaded) return;
  journalSeeded = true;
  pushJournalEntry(
    'catalog',
    reloaded ? 'Каталог перечитан (браузерный предпросмотр)' : 'Каталог загружен (браузерный предпросмотр)',
    `Записей: ${data.manifest.apps.length} · схема ${data.manifest.schema_version} · версия ${data.manifest.catalog_version} · режим: браузерный предпросмотр без SQLite`,
  );
}

async function ensureLoaded(): Promise<LoadedCatalog> {
  if (!catalogPromise) {
    catalogPromise = fetchCatalog()
      .then((data) => {
        loaded = data;
        seedJournal(data, false);
        return data;
      })
      .catch((error) => {
        catalogPromise = null;
        throw error;
      });
  }
  return catalogPromise;
}

export async function browserGetCatalogMeta(): Promise<CatalogMeta> {
  const data = await ensureLoaded();
  return data.meta;
}

export async function browserReloadCatalog(): Promise<CatalogSyncResult> {
  const fresh = await fetchCatalog();
  const previous = loaded;
  const changed = !previous || fresh.rawText !== previous.rawText;
  if (changed) {
    loaded = fresh;
    catalogPromise = Promise.resolve(fresh);
    seedJournal(fresh, true);
  }
  packagesBase = null;
  return {
    meta: changed ? fresh.meta : previous!.meta,
    imported: changed,
    reason: !previous ? 'first_import' : changed ? 'manifest_changed' : 'unchanged',
  };
}

/** В каталоге и поиске видны только записи, для которых есть устанавливаемый пакет. */
async function visibleCatalogApps(data: LoadedCatalog) {
  const { packages } = await loadPackagesBase();
  const ids = new Set(
    packages.filter((item) => INSTALLABLE_KINDS.includes(item.kind)).map((item) => item.app_id),
  );
  return data.manifest.apps.filter((app) => ids.has(app.id));
}

export async function browserGetOverview(): Promise<CatalogOverview> {
  const data = await ensureLoaded();
  const apps = await visibleCatalogApps(data);
  return getOverviewLocal(apps, compatTargetFromSystem(browserSystemInfo()));
}

export async function browserSearchCatalog(query: CatalogQuery): Promise<CatalogSearchResult> {
  const data = await ensureLoaded();
  const apps = await visibleCatalogApps(data);
  return searchCatalogLocal(apps, query, compatTargetFromSystem(browserSystemInfo()));
}

export async function browserGetApp(id: string): Promise<CatalogItem | null> {
  const data = await ensureLoaded();
  return getAppLocal(data.manifest.apps, id, compatTargetFromSystem(browserSystemInfo()));
}

export async function browserGetJournal(limit = 100): Promise<JournalEntry[]> {
  await ensureLoaded();
  return journal.slice(0, Math.min(500, Math.max(1, Math.floor(limit))));
}

export async function browserAddJournalEntry(
  kind: JournalKind,
  title: string,
  detail: string,
): Promise<JournalEntry> {
  await ensureLoaded();
  if (!JOURNAL_KINDS.includes(kind)) {
    throw new Error(`Неизвестный тип записи журнала: «${kind}».`);
  }
  const trimmedTitle = title.trim();
  if (!trimmedTitle) throw new Error('Заголовок записи журнала не может быть пустым.');
  return pushJournalEntry(kind, trimmedTitle, detail.trim());
}

export async function browserClearJournal(): Promise<void> {
  journal.length = 0;
}

// ---------------------------------------------------------------------------
// Индекс пакетов (catalog/packages.json) + тестовые пакеты предпросмотра
// ---------------------------------------------------------------------------

const PREVIEW_SHA = {
  ok: '11'.repeat(32),
  slow: '22'.repeat(32),
  setup: '33'.repeat(32),
  bad: '44'.repeat(32),
};

function previewEnabled(): boolean {
  try {
    return localStorage.getItem(PREVIEW_DOWNLOAD_KEY) === '1';
  } catch {
    return false;
  }
}

/** Фиктивные пакеты для проверки интерфейса загрузки — только в браузерном предпросмотре. */
function previewPackages(): PackageSpec[] {
  if (!previewEnabled()) return [];
  return [
    {
      id: 'preview-rustwtm-zip',
      app_id: 'rustwtm',
      title: 'Тестовый пакет · Portable ZIP (только предпросмотр)',
      kind: 'portable_zip',
      architecture: 'x64',
      version: '0.0.0-preview',
      source: {
        type: 'direct',
        url: 'https://example.invalid/preview/rustwtm-0.0.0-preview.zip',
        hosts: ['example.invalid'],
      },
      size_bytes: 2_400_000,
      sha256: PREVIEW_SHA.ok,
      executable: 'RustWTM.exe',
      notes: 'Фиктивный пакет только для проверки интерфейса загрузки и установки в браузерном предпросмотре: файл не скачивается из сети, распаковка и установка имитируются. В приложении Tauri индекс пакетов пуст.',
    },
    {
      id: 'preview-rustwtm-slow',
      app_id: 'rustwtm',
      title: 'Тестовый пакет · долгая загрузка (только предпросмотр)',
      kind: 'portable_zip',
      architecture: 'x64',
      version: '0.0.0-preview',
      source: {
        type: 'github_release',
        repo: 'preview/rustwtm',
        tag: null,
        asset_name: 'RustWTM-preview-win64.zip',
      },
      size_bytes: 3_600_000,
      sha256: PREVIEW_SHA.slow,
      executable: 'RustWTM.exe',
      notes: 'Долгая имитация загрузки, чтобы проверить кнопку «Отменить» и удаление временного файла. Файл не скачивается.',
    },
    {
      id: 'preview-rustwtm-setup',
      app_id: 'rustwtm',
      title: 'Тестовый пакет · ошибка сети (только предпросмотр)',
      kind: 'exe',
      architecture: 'x64',
      version: '0.0.0-preview',
      source: {
        type: 'github_release',
        repo: 'preview/rustwtm',
        tag: 'v0.0.0-preview',
        asset_name: 'RustWTM-Setup-x64.exe',
      },
      size_bytes: 1_500_000,
      sha256: PREVIEW_SHA.setup,
      notes: 'Первая попытка имитирует сетевую ошибку на 45%; кнопка «Повторить» запускает успешную имитацию. Файл не скачивается.',
    },
    {
      id: 'preview-rustwtm-badhash',
      app_id: 'rustwtm',
      title: 'Тестовый пакет · несовпадение SHA-256 (только предпросмотр)',
      kind: 'msi',
      architecture: 'x64',
      version: '0.0.0-preview',
      source: {
        type: 'direct',
        url: 'https://example.invalid/preview/rustwtm-0.0.0-preview.msi',
        hosts: ['example.invalid'],
      },
      size_bytes: 900_000,
      sha256: PREVIEW_SHA.bad,
      notes: 'Имитирует несовпадение контрольной суммы: файл помечается как не прошедший проверку (карантин). Файл не скачивается.',
    },
  ];
}

function withPreview(base: LoadedPackages): LoadedPackages {
  const preview = previewPackages();
  if (preview.length === 0) return base;
  const packages = [...base.packages, ...preview];
  return {
    packages,
    info: {
      ...base.info,
      count: packages.length,
      notes: `${base.info.notes} Браузерный предпросмотр: включены тестовые пакеты (${preview.length}) для проверки интерфейса загрузки — файлы не скачиваются.`.trim(),
    },
  };
}

async function loadPackagesBase(): Promise<LoadedPackages> {
  if (packagesBase) return packagesBase;
  try {
    const response = await fetch('/catalog/packages.json', { cache: 'no-store' });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const text = await response.text();
    const manifest = JSON.parse(text) as {
      schema_version: string;
      generated_at?: string;
      source_date?: string;
      notes?: string;
      packages?: PackageSpec[];
    };
    if (manifest.schema_version !== PACKAGES_SCHEMA_VERSION) {
      throw new Error(`Неподдерживаемая версия схемы индекса пакетов: «${manifest.schema_version}».`);
    }
    const packages = Array.isArray(manifest.packages) ? manifest.packages : [];
    const sha = await sha256Hex(text);
    packagesBase = {
      packages,
      info: {
        schema_version: manifest.schema_version,
        generated_at: manifest.generated_at ?? '',
        source_date: manifest.source_date ?? '',
        notes: manifest.notes ?? '',
        count: packages.length,
        source_path: '/catalog/packages.json (HTTP, браузерный предпросмотр)',
        sha256: sha,
        error: null,
      },
    };
  } catch (error) {
    packagesBase = {
      packages: [],
      info: {
        schema_version: PACKAGES_SCHEMA_VERSION,
        generated_at: '',
        source_date: '',
        notes: '',
        count: 0,
        source_path: '/catalog/packages.json (HTTP, браузерный предпросмотр)',
        sha256: '',
        error: `Не удалось загрузить индекс пакетов: ${error instanceof Error ? error.message : String(error)}`,
      },
    };
  }
  return packagesBase;
}

export async function browserListPackages(appId?: string): Promise<PackageSpec[]> {
  const { packages } = withPreview(await loadPackagesBase());
  const id = appId?.trim();
  return id ? packages.filter((item) => item.app_id === id) : packages;
}

export async function browserGetPackageIndexInfo(): Promise<PackageIndexInfo> {
  return withPreview(await loadPackagesBase()).info;
}

// ---------------------------------------------------------------------------
// Имитация загрузок для предпросмотра (файлы не скачиваются)
// ---------------------------------------------------------------------------

const downloadListeners = new Set<(task: DownloadTask) => void>();
const simTasks = new Map<string, DownloadTask>();
const simStates = new Map<string, { cancelled: boolean; timers: Set<ReturnType<typeof setTimeout>> }>();
let simSeq = 0;

export function browserOnDownloadChanged(handler: (task: DownloadTask) => void): () => void {
  downloadListeners.add(handler);
  return () => {
    downloadListeners.delete(handler);
  };
}

function emitDownload(task: DownloadTask): void {
  for (const listener of downloadListeners) listener(task);
}

export async function browserListDownloads(): Promise<DownloadTask[]> {
  return [...simTasks.values()].sort(
    (a, b) => b.created_at.localeCompare(a.created_at) || b.id.localeCompare(a.id),
  );
}

function updateSim(taskId: string, patch: Partial<DownloadTask>): void {
  const task = simTasks.get(taskId);
  if (!task) return;
  const next: DownloadTask = { ...task, ...patch, updated_at: new Date().toISOString() };
  simTasks.set(taskId, next);
  emitDownload(next);
}

function scheduleSim(taskId: string, delay: number, callback: () => void): void {
  const state = simStates.get(taskId);
  if (!state || state.cancelled) return;
  const timer = setTimeout(() => {
    state.timers.delete(timer);
    if (state.cancelled) return;
    callback();
  }, delay);
  state.timers.add(timer);
}

function clearSim(taskId: string): void {
  const state = simStates.get(taskId);
  if (!state) return;
  state.cancelled = true;
  for (const timer of state.timers) clearTimeout(timer);
  state.timers.clear();
}

function startSimulation(taskId: string): void {
  const task = simTasks.get(taskId);
  if (!task) return;
  clearSim(taskId);
  const state = { cancelled: false, timers: new Set<ReturnType<typeof setTimeout>>() };
  simStates.set(taskId, state);

  const base = previewPackages().find((item) => item.id === task.package_id);
  const total = task.size_bytes ?? base?.size_bytes ?? 1_000_000;
  const isSlow = task.package_id === 'preview-rustwtm-slow';
  const isFailOnce = task.package_id === 'preview-rustwtm-setup' && task.attempts === 1;
  const isBadHash = task.package_id === 'preview-rustwtm-badhash';
  const ticks = isSlow ? 44 : 10;
  const stepMs = isSlow ? 130 : 110;

  scheduleSim(taskId, 250, () => {
    updateSim(taskId, { status: 'downloading', error: null });
    let tick = 0;
    const step = (): void => {
      if (state.cancelled) return;
      tick += 1;
      if (isFailOnce && tick === Math.ceil(ticks * 0.45)) {
        pushJournalEntry(
          'download',
          `Ошибка загрузки: ${task.title}`,
          'Браузерный предпросмотр: имитация сетевой ошибки, файл не скачивался.',
        );
        updateSim(taskId, {
          status: 'failed',
          error: 'Сетевая ошибка (имитация предпросмотра): соединение прервано на 45%.',
          completed_at: new Date().toISOString(),
        });
        return;
      }
      const downloaded = Math.min(total, Math.round((total * tick) / ticks));
      updateSim(taskId, { downloaded_bytes: downloaded, size_bytes: total });
      if (tick < ticks) {
        scheduleSim(taskId, stepMs, step);
        return;
      }
      finishSimulation(taskId, task, total, isBadHash);
    };
    step();
  });
}

function finishSimulation(taskId: string, task: DownloadTask, total: number, badHash: boolean): void {
  updateSim(taskId, {
    status: 'verifying',
    downloaded_bytes: total,
    resolved_url: packageSourceTitle({
      id: task.package_id,
      app_id: task.app_id,
      title: task.title,
      kind: task.kind as PackageSpec['kind'],
      architecture: 'x64',
      version: task.version,
      source: { type: 'direct', url: task.source_url, hosts: [] },
    }),
  });
  scheduleSim(taskId, 550, () => {
    const now = new Date().toISOString();
    if (badHash) {
      pushJournalEntry(
        'download',
        `SHA-256 не совпадает: ${task.title}`,
        'Браузерный предпросмотр: имитация несовпадения контрольной суммы, файл не скачивался.',
      );
      updateSim(taskId, {
        status: 'checksum_mismatch',
        actual_sha256: 'ff'.repeat(32),
        expected_sha256: task.expected_sha256,
        error:
          'SHA-256 не совпадает (имитация предпросмотра): файл помещён в карантин, использовать его нельзя.',
        file_path: `(предпросмотр) quarantine/${task.package_id}.${task.kind === 'msi' ? 'msi' : 'zip'}`,
        signature_status: 'unknown' as SignatureStatus,
        signature_detail: 'Файл не проверялся: контрольная сумма не совпала.',
        completed_at: now,
      });
      return;
    }
    pushJournalEntry(
      'download',
      `Загрузка завершена: ${task.title}`,
      'Браузерный предпросмотр: SHA-256 совпадает (имитация), файл не сохранялся на диск.',
    );
    updateSim(taskId, {
      status: 'verified',
      actual_sha256: task.expected_sha256,
      error: null,
      file_path: `(предпросмотр) downloads/${task.package_id}.${task.kind === 'exe' ? 'exe' : 'zip'}`,
      signature_status: 'unsigned' as SignatureStatus,
      signature_detail: 'Браузерный предпросмотр: подпись имитируется как «не подписан».',
      completed_at: now,
    });
  });
}

export async function browserStartDownload(packageId: string): Promise<DownloadTask> {
  const { packages } = withPreview(await loadPackagesBase());
  const pkg = packages.find((item) => item.id === packageId);
  if (!pkg) throw new Error(`Пакет «${packageId}» не найден в индексе пакетов.`);
  const now = new Date().toISOString();
  simSeq += 1;
  const id = `dl-preview-${Date.now()}-${simSeq}`;
  const task: DownloadTask = {
    id,
    package_id: pkg.id,
    app_id: pkg.app_id,
    title: pkg.title,
    kind: pkg.kind,
    version: pkg.version,
    source_url: packageSourceTitle(pkg),
    resolved_url: null,
    file_path: null,
    expected_sha256: pkg.sha256 ?? null,
    actual_sha256: null,
    size_bytes: pkg.size_bytes ?? null,
    downloaded_bytes: 0,
    status: 'queued',
    error: null,
    signature_status: 'unknown',
    signature_detail: null,
    attempts: 1,
    created_at: now,
    updated_at: now,
    completed_at: null,
  };
  simTasks.set(id, task);
  pushJournalEntry(
    'download',
    `Загрузка начата: ${pkg.title}`,
    'Браузерный предпросмотр: загрузка имитируется, файл не скачивается из сети и не сохраняется.',
  );
  emitDownload(task);
  startSimulation(id);
  return { ...task };
}

export async function browserCancelDownload(taskId: string): Promise<DownloadTask> {
  const task = simTasks.get(taskId);
  if (!task) throw new Error(`Загрузка «${taskId}» не найдена.`);
  if (!isSimActive(task.status)) throw new Error('Загрузка уже завершена — отменять нечего.');
  clearSim(taskId);
  pushJournalEntry(
    'download',
    `Загрузка отменена: ${task.title}`,
    'Браузерный предпросмотр: имитация отмены, временный файл не создавался.',
  );
  updateSim(taskId, {
    status: 'cancelled',
    error: null,
    completed_at: new Date().toISOString(),
  });
  return { ...simTasks.get(taskId)! };
}

export async function browserRetryDownload(taskId: string): Promise<DownloadTask> {
  const task = simTasks.get(taskId);
  if (!task) throw new Error(`Загрузка «${taskId}» не найдена.`);
  if (!isSimRetryable(task.status)) {
    throw new Error(
      task.status === 'verified' || task.status === 'unverified_checksum'
        ? 'Загрузка уже завершена успешно — повтор не требуется.'
        : 'Загрузка ещё выполняется.',
    );
  }
  const next: DownloadTask = {
    ...task,
    status: 'queued',
    error: null,
    downloaded_bytes: 0,
    actual_sha256: null,
    resolved_url: null,
    file_path: null,
    signature_status: 'unknown',
    signature_detail: null,
    attempts: task.attempts + 1,
    updated_at: new Date().toISOString(),
    completed_at: null,
  };
  simTasks.set(taskId, next);
  emitDownload(next);
  pushJournalEntry(
    'download',
    `Загрузка начата: ${task.title}`,
    `Браузерный предпросмотр: повторная попытка №${next.attempts} (имитация).`,
  );
  startSimulation(taskId);
  return { ...next };
}

function isSimActive(status: DownloadStatus): boolean {
  return status === 'queued' || status === 'downloading' || status === 'verifying';
}

function isSimRetryable(status: DownloadStatus): boolean {
  return (
    status === 'failed' ||
    status === 'cancelled' ||
    status === 'interrupted' ||
    status === 'checksum_mismatch'
  );
}

// ---------------------------------------------------------------------------
// Имитация установки, инвентаризации и удаления (только предпросмотр)
// ---------------------------------------------------------------------------

const installListeners = new Set<(task: InstallTask) => void>();
const simInstalls = new Map<string, InstallTask>();
const simInstalled: InstalledApp[] = [];
const installTimers = new Map<string, Set<ReturnType<typeof setTimeout>>>();
let installSeq = 0;

export function browserOnInstallChanged(handler: (task: InstallTask) => void): () => void {
  installListeners.add(handler);
  return () => {
    installListeners.delete(handler);
  };
}

function emitInstall(task: InstallTask): void {
  for (const listener of installListeners) listener(task);
}

function updateInstall(taskId: string, patch: Partial<InstallTask>): InstallTask | null {
  const task = simInstalls.get(taskId);
  if (!task) return null;
  const next: InstallTask = { ...task, ...patch };
  simInstalls.set(taskId, next);
  emitInstall(next);
  return next;
}

function clearInstallTimers(taskId: string): void {
  const timers = installTimers.get(taskId);
  if (!timers) return;
  for (const timer of timers) clearTimeout(timer);
  installTimers.delete(taskId);
}

function scheduleInstall(taskId: string, delay: number, callback: () => void): void {
  const timer = setTimeout(() => {
    const timers = installTimers.get(taskId);
    timers?.delete(timer);
    callback();
  }, delay);
  const timers = installTimers.get(taskId) ?? new Set<ReturnType<typeof setTimeout>>();
  timers.add(timer);
  installTimers.set(taskId, timers);
}

async function appInfoFor(appId: string, fallback: string): Promise<{ name: string; flags: string[] }> {
  try {
    const data = await ensureLoaded();
    const app = data.manifest.apps.find((item) => item.id === appId);
    return { name: app?.name ?? fallback, flags: app?.review_flags ?? [] };
  } catch {
    return { name: fallback, flags: [] };
  }
}

function isPortableKind(kind: string): boolean {
  return kind === 'portable_zip' || kind === 'portable_exe';
}

function portableExeFileName(pkg: PackageSpec): string {
  if (pkg.source.type === 'github_release') return pkg.source.asset_name.trim();
  try {
    return decodeURIComponent(new URL(pkg.source.url).pathname.split('/').pop() ?? '');
  } catch {
    return '';
  }
}

function portableExecutablePath(pkg: PackageSpec | undefined, target: string): string | null {
  if (!pkg) return null;
  if (pkg.kind === 'portable_zip') {
    const rel = pkg.executable?.trim();
    return rel ? `${target}/${rel}` : null;
  }
  if (pkg.kind === 'portable_exe') {
    const name = portableExeFileName(pkg);
    return name ? `${target}/${name}` : null;
  }
  return null;
}

export async function browserPrepareInstall(
  packageId: string,
  downloadTaskId: string | null,
): Promise<InstallTask> {
  const { packages } = withPreview(await loadPackagesBase());
  const pkg = packages.find((item) => item.id === packageId);
  if (!pkg) throw new Error(`Пакет «${packageId}» не найден в индексе пакетов.`);
  if (!INSTALLABLE_KINDS.includes(pkg.kind)) {
    throw new Error(
      'Установка пакетов этого типа пока не поддерживается: доступны Portable ZIP, Portable EXE, EXE и MSI.',
    );
  }
  const download =
    (downloadTaskId ? simTasks.get(downloadTaskId) : undefined) ??
    [...simTasks.values()]
      .filter(
        (task) =>
          task.package_id === pkg.id &&
          (task.status === 'verified' || task.status === 'unverified_checksum'),
      )
      .sort((a, b) => b.created_at.localeCompare(a.created_at) || b.id.localeCompare(a.id))[0];
  if (!download) throw new Error('Сначала скачайте пакет: завершённой загрузки для него нет.');
  if (download.status !== 'verified' && download.status !== 'unverified_checksum') {
    throw new Error(
      'Загрузка пакета не завершена успешно — установка невозможна. Скачайте пакет заново.',
    );
  }
  if (download.signature_status === 'invalid') {
    throw new Error('Подпись Authenticode недействительна — установка заблокирована.');
  }
  const info = await appInfoFor(pkg.app_id, pkg.title);
  const special = info.flags.filter(
    (flag) =>
      flag === 'review_possible_shell_or_desktop_change' ||
      flag === 'review_possible_admin_or_service',
  );
  const requiresSpecial = special.length > 0;
  const checksumVerified = download.status === 'verified' && Boolean(download.expected_sha256);
  const requiresRisk = !checksumVerified || download.signature_status !== 'trusted';

  const warnings: string[] = [];
  if (!checksumVerified) {
    warnings.push(
      'Контрольная сумма SHA-256 разработчиком не опубликована — целостность файла не подтверждена.',
    );
  }
  if (download.signature_status === 'unsigned') {
    warnings.push('Файл не подписан (Authenticode) — издатель не подтверждён.');
  } else if (download.signature_status === 'unknown') {
    warnings.push('Подпись Authenticode не проверялась.');
  }
  if (info.flags.includes('review_possible_shell_or_desktop_change')) {
    warnings.push(
      'Каталог отмечает: возможно изменение оболочки или рабочего стола (эвристика каталога, не оценка риска).',
    );
  }
  if (info.flags.includes('review_possible_admin_or_service')) {
    warnings.push(
      'Каталог отмечает: возможны права администратора или служба (эвристика каталога, не оценка риска).',
    );
  }
  if (pkg.kind === 'portable_zip') {
    warnings.push(
      'Архив будет распакован в папку установки; права администратора не требуются, установщик не запускается, приложение автоматически не стартует.',
    );
  } else if (pkg.kind === 'portable_exe') {
    warnings.push(
      'Официальный .exe-файл будет скопирован в папку установки под своим исходным именем; права администратора не требуются, установщик не запускается, приложение автоматически не стартует.',
    );
  } else if (pkg.kind === 'msi') {
    warnings.push(
      'Откроется штатный установщик Windows (msiexec.exe /i) в обычном режиме: App Hub не подавляет окна и не вводит ответы. Установщик может запросить права администратора (UAC) и изменить систему.',
    );
  } else {
    warnings.push(
      'Файл будет запущен как обычная программа (без параметров). App Hub не подавляет окна установщика и не вводит ответы; установщик может запросить права администратора (UAC) и изменить систему.',
    );
  }
  if (requiresSpecial) {
    warnings.push(
      'Запись отмечена каталогом как потенциально влияющая на системное поведение: требуется отдельное подтверждение (п. 11 ТЗ).',
    );
  }

  installSeq += 1;
  const now = new Date().toISOString();
  const task: InstallTask = {
    id: `inst-preview-${Date.now()}-${installSeq}`,
    package_id: pkg.id,
    app_id: pkg.app_id,
    title: pkg.title,
    kind: pkg.kind,
    version: pkg.version,
    download_task_id: download.id,
    source_file: download.file_path ?? `(предпросмотр) downloads/${pkg.id}`,
    file_sha256: download.actual_sha256,
    status: 'planned',
    target_dir: isPortableKind(pkg.kind)
      ? `(предпросмотр) apps/${pkg.app_id}/${pkg.id}`
      : null,
    executable_path: null,
    installer_exit_code: null,
    result: null,
    detected: [],
    error: null,
    signature_status: download.signature_status,
    checksum_verified: checksumVerified,
    requires_risk_acceptance: requiresRisk,
    requires_special_confirmation: requiresSpecial,
    warnings,
    created_at: now,
    started_at: null,
    finished_at: null,
    update_installed_id: null,
    backup_dir: null,
  };
  simInstalls.set(task.id, task);
  emitInstall(task);
  return { ...task };
}

export async function browserConfirmInstall(
  installId: string,
  options: {
    acceptRisks: boolean;
    acceptSpecial: boolean;
    targetDir?: string | null;
    backupConfig?: boolean;
  },
): Promise<InstallTask> {
  const task = simInstalls.get(installId);
  if (!task) throw new Error(`План установки «${installId}» не найден.`);
  if (task.status !== 'planned') {
    throw new Error(
      task.status === 'extracting' || task.status === 'launching'
        ? 'Установка уже выполняется.'
        : 'План установки уже завершён или отменён — создайте новый план.',
    );
  }
  if (task.requires_risk_acceptance && !options.acceptRisks) {
    throw new Error(
      'Нужно подтвердить предупреждения о рисках: файл без подтверждённой контрольной суммы или подписи.',
    );
  }
  if (task.requires_special_confirmation && !options.acceptSpecial) {
    throw new Error(
      'Нужно отдельно подтвердить возможное изменение системного поведения, отмеченное каталогом.',
    );
  }
  const customTarget = options.targetDir?.trim() ?? '';
  if (!isPortableKind(task.kind) && customTarget) {
    throw new Error('Папка установки указывается только для Portable-пакетов.');
  }
  const targetDir = isPortableKind(task.kind) ? customTarget || task.target_dir || '' : null;
  const status: InstallStatus = isPortableKind(task.kind) ? 'extracting' : 'launching';
  const now = new Date().toISOString();
  const started = updateInstall(installId, {
    status,
    target_dir: targetDir,
    started_at: now,
    error: null,
    result: null,
  })!;
  pushJournalEntry(
    'install',
    `Установка начата: ${task.title}`,
    'Браузерный предпросмотр: установка имитируется — файлы не распаковываются, установщик не запускается.',
  );
  void task;

  if (isPortableKind(task.kind)) {
    scheduleInstall(installId, 1100, () => {
      void finishBrowserPortable(installId).catch(() => undefined);
    });
  } else {
    scheduleInstall(installId, 1800, () => {
      void finishBrowserExternal(installId).catch(() => undefined);
    });
  }
  return { ...started };
}

async function finishBrowserPortable(installId: string): Promise<void> {
  const task = simInstalls.get(installId);
  if (!task) return;
  const packages = withPreview(await loadPackagesBase()).packages;
  const pkg = packages.find((item) => item.id === task.package_id);
  const info = await appInfoFor(task.app_id, task.title);
  const target = task.target_dir ?? `(предпросмотр) apps/${task.app_id}/${task.package_id}`;
  const executablePath = portableExecutablePath(pkg, target);
  const result =
    task.kind === 'portable_exe'
      ? `Portable EXE скопирован в ${target} (имитация предпросмотра; файл: ${pkg ? portableExeFileName(pkg) : '—'}).`
      : `Portable ZIP распакован в ${target} (имитация предпросмотра; файлов: 2).`;
  pushJournalEntry(
    'install',
    `Установлено: ${task.title}`,
    `${result} Браузерный предпросмотр: файлы не создавались на диске.`,
  );
  simInstalled.unshift({
    id: `${installId}:portable`,
    app_id: task.app_id,
    package_id: task.package_id,
    install_id: installId,
    title: info.name,
    version: task.version,
    kind: task.kind,
    install_dir: target,
    executable_path: executablePath,
    uninstall_kind: 'portable_dir',
    registry_key: null,
    uninstall_string: null,
    publisher: null,
    size_bytes: pkg?.size_bytes ?? null,
    installed_at: new Date().toISOString(),
    status: 'installed',
  });
  updateInstall(installId, {
    status: 'completed',
    result,
    executable_path: executablePath,
    finished_at: new Date().toISOString(),
  });
}

async function finishBrowserExternal(installId: string): Promise<void> {
  const task = simInstalls.get(installId);
  if (!task) return;
  const info = await appInfoFor(task.app_id, task.title);
  const program: SystemProgram = {
    key: `HKLM\\64\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\AppHubPreview_${installId}`,
    name: `${info.name} (имитация установки)`,
    version: task.version,
    publisher: 'Издатель не указан (предпросмотр)',
    install_location: `C:\\Program Files\\${info.name}`,
    uninstall_string: `"C:\\Program Files\\${info.name}\\unins000.exe"`,
    quiet_uninstall_string: null,
    hive: 'HKLM',
    view: '64',
    size_kb: 153600,
    install_date: '20261227',
  };
  const result = `Установщик завершился с кодом 0 (имитация). В реестре Windows обнаружено новых программ: 1 (${program.name}).`;
  pushJournalEntry(
    'install',
    `Установлено: ${task.title}`,
    `${result} Браузерный предпросмотр: установщик не запускался.`,
  );
  simInstalled.unshift({
    id: `${installId}:registry:0`,
    app_id: task.app_id,
    package_id: task.package_id,
    install_id: installId,
    title: program.name,
    version: program.version,
    kind: task.kind,
    install_dir: program.install_location,
    executable_path: null,
    uninstall_kind: 'external',
    registry_key: program.key,
    uninstall_string: program.uninstall_string,
    publisher: program.publisher,
    size_bytes: (program.size_kb ?? 0) * 1024,
    installed_at: new Date().toISOString(),
    status: 'installed',
  });
  updateInstall(installId, {
    status: 'completed',
    result,
    installer_exit_code: 0,
    detected: [program],
    finished_at: new Date().toISOString(),
  });
}

export async function browserCancelInstall(installId: string): Promise<InstallTask> {
  const task = simInstalls.get(installId);
  if (!task) throw new Error(`План установки «${installId}» не найден.`);
  if (task.status !== 'planned') {
    throw new Error(
      task.status === 'extracting' || task.status === 'launching'
        ? 'Установка уже выполняется — завершите установщик в его окне.'
        : 'Операция уже завершена.',
    );
  }
  clearInstallTimers(installId);
  const now = new Date().toISOString();
  pushJournalEntry(
    'install',
    `План установки отменён: ${task.title}`,
    'Установщик не запускался, файлы не изменялись.',
  );
  const updated = updateInstall(installId, {
    status: 'cancelled',
    result: 'План установки отменён до запуска.',
    finished_at: now,
  })!;
  return { ...updated };
}

export async function browserListInstalls(): Promise<InstallTask[]> {
  return [...simInstalls.values()].sort(
    (a, b) => b.created_at.localeCompare(a.created_at) || b.id.localeCompare(a.id),
  );
}

export async function browserListInstalledApps(): Promise<InstalledApp[]> {
  return simInstalled.map((item) => ({ ...item }));
}

export async function browserScanSystemPrograms(): Promise<SystemProgram[]> {
  return [];
}

export async function browserLaunchInstalled(installedId: string): Promise<void> {
  const app = simInstalled.find((item) => item.id === installedId);
  if (!app) throw new Error(`Запись «${installedId}» не найдена в списке установленных.`);
  if (!app.executable_path) {
    throw new Error(
      'Исполняемый файл не указан или не найден — запуск из App Hub недоступен. Откройте программу вручную.',
    );
  }
  pushJournalEntry(
    'install',
    `Запущено: ${app.title}`,
    `Файл: ${app.executable_path} · браузерный предпросмотр: программа не запускалась.`,
  );
}

export async function browserUninstallApp(
  installedId: string,
  confirmed: boolean,
): Promise<string> {
  if (!confirmed) throw new Error('Требуется явное подтверждение удаления.');
  const app = simInstalled.find((item) => item.id === installedId);
  if (!app) throw new Error(`Запись «${installedId}» не найдена в списке установленных.`);
  const index = simInstalled.findIndex((item) => item.id === installedId);
  const message =
    app.uninstall_kind === 'portable_dir'
      ? `Папка ${app.install_dir ?? ''} удалена (имитация предпросмотра).`
      : 'Штатный деинсталлятор завершился с кодом 0 (имитация предпросмотра).';
  simInstalled.splice(index, 1);
  pushJournalEntry(
    'install',
    `Удалено: ${app.title}`,
    `${message} Браузерный предпросмотр: файлы и реестр не изменялись.`,
  );
  return message;
}

// ---------------------------------------------------------------------------
// Обновления и очередь операций (Этап 5, имитация предпросмотра)
// ---------------------------------------------------------------------------

const SHELL_REVIEW_FLAG = 'review_possible_shell_or_desktop_change';
const ADMIN_REVIEW_FLAG = 'review_possible_admin_or_service';

const queueListeners = new Set<(state: QueueState) => void>();
let simQueueItems: QueueItem[] = [];
let simQueueSeq = 0;
let simQueueRunning = false;
let simQueueCancel = false;

export function browserOnQueueChanged(handler: (state: QueueState) => void): () => void {
  queueListeners.add(handler);
  return () => {
    queueListeners.delete(handler);
  };
}

function emitQueue(state: QueueState): void {
  for (const listener of queueListeners) listener(state);
}

function queueSleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function renumberBrowserQueue(): void {
  simQueueItems.sort((a, b) => a.position - b.position);
  simQueueItems.forEach((item, index) => {
    item.position = index + 1;
  });
}

function knownLicense(value?: string | null): string | null {
  const text = (value ?? '').trim();
  if (!text || text.toLowerCase() === 'unknown') return null;
  return text;
}

function browserLicenseWarning(pkgLicense: string | null | undefined, catalogLicense: string | null | undefined): string | null {
  const a = knownLicense(pkgLicense);
  const b = knownLicense(catalogLicense);
  if (!a || !b || a.toLowerCase() === b.toLowerCase()) return null;
  return `Лицензия пакета «${a}» отличается от указанной в каталоге «${b}» — проверьте перед установкой.`;
}

function browserSpecialFlags(flags: string[]): string[] {
  return flags.filter((flag) => flag === SHELL_REVIEW_FLAG || flag === ADMIN_REVIEW_FLAG);
}

async function buildBrowserQueueState(): Promise<QueueState> {
  const data = await ensureLoaded();
  const { packages } = withPreview(await loadPackagesBase());
  const target = compatTargetFromSystem(browserSystemInfo());
  const items = [...simQueueItems].sort((a, b) => a.position - b.position);
  const views: QueueItemView[] = [];
  const summary: QueueSummary = {
    total: 0,
    pending: 0,
    active: 0,
    completed: 0,
    unverified: 0,
    failed: 0,
    skipped: 0,
    cancelled: 0,
    running: simQueueRunning,
    can_confirm: false,
    total_download_bytes: 0,
    unknown_size_items: 0,
    risk_item_ids: [],
    risk_titles: [],
    special_items: [],
    backup_items: [],
    blockers: [],
    notes: [
      'Объём загрузки — оценка сверху по size_bytes из индекса; уже скачанный и проверенный файл нужной версии повторно не загружается.',
      'Зависимости в индексе пакетов не описаны — проверьте карточку приложения.',
      'Portable ZIP распаковывается в папку App Hub без прав администратора; EXE/MSI-установщики выполняются по одному, могут запросить UAC и перезагрузку Windows.',
      'Совместимость считается по черновику каталога (windows.* и architectures); «не проверено» не означает совместимость.',
    ],
  };
  for (const item of items) {
    const pkg = packages.find((candidate) => candidate.id === item.package_id);
    let catalogItem: CatalogItem | null = null;
    try {
      catalogItem = getAppLocal(data.manifest.apps, item.app_id, target);
    } catch {
      catalogItem = null;
    }
    const specialFlags = browserSpecialFlags(catalogItem?.app.review_flags ?? []);
    const installed = item.installed_id ? simInstalled.find((app) => app.id === item.installed_id) : undefined;
    const pending = item.status === 'pending';
    const warnings: string[] = [];
    let blocking: string | null = null;
    let licenseWarning: string | null = null;
    if (!pkg) {
      blocking = 'Пакет больше не описан в индексе пакетов.';
    } else if (!INSTALLABLE_KINDS.includes(pkg.kind)) {
      blocking = `Тип пакета «${pkg.kind}» не поддерживается очередью.`;
    } else if (!catalogItem) {
      blocking = 'Приложение не найдено в каталоге — совместимость не проверена.';
    } else if (catalogItem.compatibility.status === 'incompatible') {
      blocking = `Приложение несовместимо с текущей системой по данным каталога: ${catalogItem.compatibility.reasons.join(' ')}`;
    } else if (item.action === 'install') {
      const existing = simInstalled.find((app) => app.app_id === pkg.app_id && app.package_id === pkg.id);
      if (existing) {
        blocking = `Уже установлено через App Hub (версия ${existing.version}); удалите запись или выберите обновление.`;
      }
    } else if (!installed) {
      blocking = 'Запись обновляемой программы не найдена в реестре App Hub.';
    } else if (installed.app_id !== pkg.app_id || installed.package_id !== pkg.id || installed.kind !== pkg.kind) {
      blocking = 'Установленная запись не соответствует пакету.';
    } else {
      const cmp = compareVersions(installed.version, pkg.version);
      if (cmp === null) {
        blocking = `Не удалось надёжно сравнить версии «${installed.version}» и «${pkg.version}».`;
      } else if (cmp !== -1) {
        blocking = `Версия в индексе (${pkg.version}) не новее установленной (${installed.version}) — обновление не требуется.`;
      }
    }
    if (specialFlags.includes(SHELL_REVIEW_FLAG)) {
      warnings.push('Каталог отмечает: возможно изменение оболочки или рабочего стола (эвристика каталога).');
    }
    if (specialFlags.includes(ADMIN_REVIEW_FLAG)) {
      warnings.push('Каталог отмечает: возможны права администратора или служба (эвристика каталога).');
    }
    if (pkg) {
      licenseWarning = browserLicenseWarning(pkg.license, catalogItem?.app.license);
      if (licenseWarning) warnings.push(licenseWarning);
      if (pkg.kind === 'portable_zip' && !(pkg.executable ?? '').trim()) {
        warnings.push(
          'В описании пакета не указан файл запуска (executable) — Portable-установка не сможет подтвердить успех и запуск из App Hub.',
        );
      }
    }
    if (pending) {
      warnings.push(
        'Файл будет скачан или проверен заново: подпись Authenticode в предпросмотре считается не подписанной; подтвердите принятие возможного риска.',
      );
    }
    const plannedLocation = pkg
      ? isPortableKind(pkg.kind)
        ? item.action === 'update' && installed?.install_dir
          ? installed.install_dir
          : `(предпросмотр) apps/${pkg.app_id}/${pkg.id}`
        : 'Выбирает установщик (обычно Program Files)'
      : null;
    const view: QueueItemView = {
      ...item,
      package_title: pkg?.title ?? null,
      size_bytes: pkg?.size_bytes ?? null,
      planned_location: plannedLocation,
      requires_risk_acceptance: pending,
      requires_special_confirmation: specialFlags.length > 0,
      special_flags: specialFlags,
      warnings,
      release_notes: pkg?.release_notes?.trim() ? pkg.release_notes.trim() : null,
      license: pkg?.license?.trim() ? pkg.license.trim() : null,
      license_warning: licenseWarning,
      config_backup_paths: pkg?.config_paths ?? [],
      blocking_reason: pending ? blocking : null,
    };
    views.push(view);
    summary.total += 1;
    switch (item.status) {
      case 'pending':
        summary.pending += 1;
        break;
      case 'downloading':
      case 'installing':
        summary.active += 1;
        break;
      case 'completed':
        summary.completed += 1;
        break;
      case 'unverified':
        summary.unverified += 1;
        break;
      case 'failed':
        summary.failed += 1;
        break;
      case 'skipped':
        summary.skipped += 1;
        break;
      case 'cancelled':
        summary.cancelled += 1;
        break;
    }
    if (pending) {
      if (blocking) summary.blockers.push(`${item.title}: ${blocking}`);
      if (view.requires_risk_acceptance) {
        summary.risk_item_ids.push(item.id);
        summary.risk_titles.push(item.title);
      }
      if (specialFlags.length > 0) {
        summary.special_items.push({ id: item.id, title: item.title, flags: specialFlags });
      }
      if (item.action === 'update' && view.config_backup_paths.length > 0) {
        const backup: QueueBackupItem = {
          id: item.id,
          title: item.title,
          paths: view.config_backup_paths,
        };
        summary.backup_items.push(backup);
      }
      if (view.size_bytes !== null) summary.total_download_bytes += view.size_bytes;
      else summary.unknown_size_items += 1;
    }
  }
  summary.can_confirm = summary.pending > 0 && summary.blockers.length === 0 && !summary.running;
  return { items: views, summary, apps_root: '(предпросмотр) apps' };
}

export async function browserGetQueue(): Promise<QueueState> {
  await ensureLoaded();
  return buildBrowserQueueState();
}

export async function browserAddQueueItem(
  packageId: string,
  installedId?: string | null,
): Promise<QueueState> {
  await ensureLoaded();
  const { packages } = withPreview(await loadPackagesBase());
  const pkg = packages.find((item) => item.id === packageId);
  if (!pkg) throw new Error(`Пакет «${packageId}» не найден в индексе пакетов.`);
  if (!INSTALLABLE_KINDS.includes(pkg.kind)) {
    throw new Error(`Пакеты типа «${pkg.kind}» пока не поддерживаются очередью установки.`);
  }
  let action: QueueAction = 'install';
  let linked: InstalledApp | undefined;
  if (installedId) {
    linked = simInstalled.find((app) => app.id === installedId);
    if (!linked) throw new Error(`Установленная программа «${installedId}» не найдена.`);
  } else {
    linked = simInstalled.find(
      (app) => app.app_id === pkg.app_id && app.package_id === pkg.id && app.kind === pkg.kind,
    );
  }
  if (linked) {
    if (linked.app_id !== pkg.app_id || linked.package_id !== pkg.id || linked.kind !== pkg.kind) {
      throw new Error('Установленная запись не соответствует пакету — обновление невозможно.');
    }
    const cmp = compareVersions(linked.version, pkg.version);
    if (cmp === -1) {
      action = 'update';
    } else if (cmp === 0 || cmp === 1) {
      throw new Error(`«${pkg.title}» уже установлено (версия ${linked.version}); обновление не требуется.`);
    } else {
      throw new Error(
        `Не удалось надёжно сравнить установленную версию «${linked.version}» и версию пакета «${pkg.version}» — добавление в очередь невозможно.`,
      );
    }
  }
  const active = simQueueItems.find(
    (item) => item.package_id === pkg.id && (item.status === 'pending' || isActiveQueueStatus(item.status)),
  );
  if (active) {
    throw new Error(
      `Пакет «${pkg.title}» уже в очереди (${active.status === 'pending' ? 'ожидает запуска' : 'выполняется'}).`,
    );
  }
  simQueueItems = simQueueItems.filter(
    (item) => !(item.package_id === pkg.id && isTerminalQueueStatus(item.status)),
  );
  simQueueSeq += 1;
  const now = new Date().toISOString();
  const position = Math.max(0, ...simQueueItems.map((item) => item.position)) + 1;
  simQueueItems.push({
    id: `q-preview-${Date.now()}-${simQueueSeq}`,
    position,
    package_id: pkg.id,
    app_id: pkg.app_id,
    title: pkg.title,
    action,
    kind: pkg.kind,
    version: pkg.version,
    installed_id: action === 'update' && linked ? linked.id : null,
    installed_version: action === 'update' && linked ? linked.version : null,
    status: 'pending',
    note: null,
    download_task_id: null,
    install_id: null,
    error: null,
    result: null,
    created_at: now,
    started_at: null,
    finished_at: null,
  });
  renumberBrowserQueue();
  pushJournalEntry(
    'queue',
    `В очередь добавлено: ${pkg.title} (${pkg.version})`,
    `Браузерный предпросмотр: действие «${action === 'update' ? 'Обновление' : 'Установка'}», очередь хранится в памяти вкладки. Запуск — только после подтверждения плана.`,
  );
  const state = await buildBrowserQueueState();
  emitQueue(state);
  return state;
}

export async function browserRemoveQueueItem(itemId: string): Promise<QueueState> {
  const item = simQueueItems.find((entry) => entry.id === itemId);
  if (!item) throw new Error(`Пункт очереди «${itemId}» не найден.`);
  if (isActiveQueueStatus(item.status)) {
    throw new Error('Пункт уже выполняется — дождитесь завершения загрузки или установки.');
  }
  simQueueItems = simQueueItems.filter((entry) => entry.id !== itemId);
  renumberBrowserQueue();
  pushJournalEntry(
    'queue',
    `Удалено из очереди: ${item.title}`,
    'Браузерный предпросмотр: пункт удалён из памяти вкладки; файлы и установленные программы не изменялись.',
  );
  const state = await buildBrowserQueueState();
  emitQueue(state);
  return state;
}

export async function browserClearQueueFinished(): Promise<QueueState> {
  const before = simQueueItems.length;
  simQueueItems = simQueueItems.filter((item) => !isTerminalQueueStatus(item.status));
  const removed = before - simQueueItems.length;
  renumberBrowserQueue();
  if (removed > 0) {
    pushJournalEntry(
      'queue',
      'Очередь: завершённые пункты убраны (предпросмотр)',
      `Удалено записей: ${removed}. Установленные приложения в памяти вкладки сохранены.`,
    );
  }
  const state = await buildBrowserQueueState();
  emitQueue(state);
  return state;
}

export async function browserConfirmQueue(
  acceptRisks: boolean,
  specialItemIds: string[],
  backupItemIds: string[],
): Promise<QueueState> {
  if (simQueueRunning) throw new Error('Очередь уже выполняется.');
  const state = await buildBrowserQueueState();
  const pending = state.items.filter((item) => item.status === 'pending');
  if (pending.length === 0) throw new Error('В очереди нет ожидающих пунктов.');
  if (state.summary.blockers.length > 0) {
    throw new Error(`Очередь нельзя запустить: ${state.summary.blockers.join('; ')}`);
  }
  const pendingIds = new Set(pending.map((item) => item.id));
  if (state.summary.risk_item_ids.length > 0 && !acceptRisks) {
    throw new Error(`Нужно подтвердить предупреждения о рисках для: ${state.summary.risk_titles.join(', ')}.`);
  }
  const specialSet = new Set(specialItemIds);
  for (const id of specialSet) {
    if (!pendingIds.has(id)) throw new Error(`Неизвестный пункт отдельного подтверждения: «${id}».`);
  }
  const missingSpecial = state.summary.special_items.filter((entry) => !specialSet.has(entry.id));
  if (missingSpecial.length > 0) {
    throw new Error(
      `Нужно отдельно подтвердить возможное изменение системного поведения для: ${missingSpecial
        .map((entry) => entry.title)
        .join(', ')}.`,
    );
  }
  const allowedBackup = new Set(state.summary.backup_items.map((entry) => entry.id));
  const backupSet = new Set(backupItemIds.filter((id) => id.trim() !== ''));
  for (const id of backupSet) {
    if (!allowedBackup.has(id)) {
      throw new Error(`Для пункта «${id}» резервная копия конфигурации не предусмотрена.`);
    }
  }
  simQueueCancel = false;
  simQueueRunning = true;
  pushJournalEntry(
    'queue',
    `Очередь подтверждена и запущена: пунктов ${pending.length}`,
    `Браузерный предпросмотр: порядок последовательный; принятие рисков — ${acceptRisks ? 'да' : 'нет'} · отдельных подтверждений: ${specialSet.size} · резервных копий конфигурации: ${backupSet.size}. Файлы не скачиваются, установщики не запускаются.`,
  );
  const ids = pending.map((item) => item.id);
  setTimeout(() => {
    void runBrowserQueue(ids, backupSet).catch((error) => {
      simQueueRunning = false;
      pushJournalEntry('queue', 'Ошибка очереди (предпросмотр)', String(error));
    });
  }, 40);
  const after = await buildBrowserQueueState();
  emitQueue(after);
  return after;
}

export async function browserCancelQueue(): Promise<QueueState> {
  const hasWork = simQueueItems.some(
    (item) => item.status === 'pending' || isActiveQueueStatus(item.status),
  );
  if (!hasWork) throw new Error('В очереди нет ожидающих или выполняющихся пунктов.');
  if (simQueueRunning) simQueueCancel = true;
  const now = new Date().toISOString();
  let cancelled = 0;
  for (const item of simQueueItems) {
    if (item.status === 'pending') {
      item.status = 'cancelled';
      item.result = 'Очередь отменена до запуска.';
      item.finished_at = now;
      cancelled += 1;
    }
  }
  pushJournalEntry(
    'queue',
    'Очередь отменена (предпросмотр)',
    `Ожидающих пунктов отменено: ${cancelled}.${simQueueRunning ? ' Активная имитация загрузки будет остановлена; установка в процессе завершается.' : ''}`,
  );
  const state = await buildBrowserQueueState();
  emitQueue(state);
  return state;
}

async function runBrowserQueue(ids: string[], backupSet: Set<string>): Promise<void> {
  try {
    for (const id of ids) {
      const item = simQueueItems.find((entry) => entry.id === id);
      if (!item || item.status !== 'pending') continue;
      const now = new Date().toISOString();
      if (simQueueCancel) {
        item.status = 'cancelled';
        item.result = 'Очередь отменена до запуска.';
        item.finished_at = now;
        emitQueue(await buildBrowserQueueState());
        continue;
      }
      const { packages } = withPreview(await loadPackagesBase());
      const pkg = packages.find((candidate) => candidate.id === item.package_id);
      if (!pkg) {
        item.status = 'skipped';
        item.result = 'Пакет больше не описан в индексе пакетов — пункт пропущен.';
        item.finished_at = now;
        emitQueue(await buildBrowserQueueState());
        continue;
      }
      item.started_at = item.started_at ?? now;
      item.status = 'downloading';
      item.note = 'Загрузка пакета (имитация предпросмотра)…';
      emitQueue(await buildBrowserQueueState());

      let download: DownloadTask | undefined = [...simTasks.values()]
        .filter(
          (task) =>
            task.package_id === pkg.id &&
            (task.status === 'verified' || task.status === 'unverified_checksum'),
        )
        .sort((a, b) => b.created_at.localeCompare(a.created_at) || b.id.localeCompare(a.id))[0];
      if (!download) {
        const started = await browserStartDownload(pkg.id);
        item.download_task_id = started.id;
        for (let step = 0; step < 200; step += 1) {
          const current = simTasks.get(started.id);
          if (simQueueCancel && current && ['queued', 'downloading', 'verifying'].includes(current.status)) {
            await browserCancelDownload(started.id).catch(() => undefined);
          }
          if (current && !['queued', 'downloading', 'verifying'].includes(current.status)) break;
          await queueSleep(70);
        }
        download = simTasks.get(started.id);
      } else {
        item.download_task_id = download.id;
      }
      if (!download || (download.status !== 'verified' && download.status !== 'unverified_checksum')) {
        if (simQueueCancel || download?.status === 'cancelled') {
          item.status = 'cancelled';
          item.result = 'Загрузка отменена.';
        } else {
          item.status = 'failed';
          item.error = 'Загрузка пакета не удалась (имитация предпросмотра). Проверьте страницу «Очередь и загрузки» и добавьте пункт заново.';
        }
        item.note = null;
        item.finished_at = new Date().toISOString();
        emitQueue(await buildBrowserQueueState());
        if (simQueueCancel) break;
        continue;
      }

      if (simQueueCancel) {
        item.status = 'cancelled';
        item.result = 'Очередь отменена до установки.';
        item.note = null;
        item.finished_at = new Date().toISOString();
        emitQueue(await buildBrowserQueueState());
        break;
      }

      item.status = 'installing';
      item.note = 'Выполнение операции (имитация предпросмотра)…';
      emitQueue(await buildBrowserQueueState());
      await queueSleep(650);
      await completeBrowserQueueItem(item, pkg, download, backupSet);
      emitQueue(await buildBrowserQueueState());
    }
    simQueueRunning = false;
    const counts = {
      completed: simQueueItems.filter((item) => item.status === 'completed').length,
      unverified: simQueueItems.filter((item) => item.status === 'unverified').length,
      failed: simQueueItems.filter((item) => item.status === 'failed').length,
      skipped: simQueueItems.filter((item) => item.status === 'skipped').length,
      cancelled: simQueueItems.filter((item) => item.status === 'cancelled').length,
    };
    pushJournalEntry(
      'queue',
      'Очередь завершена (предпросмотр)',
      `Выполнено: ${counts.completed} · с замечаниями: ${counts.unverified} · ошибок: ${counts.failed} · пропущено: ${counts.skipped} · отменено: ${counts.cancelled}.`,
    );
    emitQueue(await buildBrowserQueueState());
  } finally {
    simQueueRunning = false;
    simQueueCancel = false;
  }
}

async function completeBrowserQueueItem(
  item: QueueItem,
  pkg: PackageSpec,
  download: DownloadTask,
  backupSet: Set<string>,
): Promise<void> {
  const info = await appInfoFor(pkg.app_id, item.title);
  const specialFlags = browserSpecialFlags(info.flags);
  const installSeqNow = installSeq + 1;
  installSeq = installSeqNow;
  const installId = `inst-preview-${Date.now()}-${installSeqNow}`;
  const now = new Date().toISOString();
  const portable = isPortableKind(pkg.kind);
  const existing = item.action === 'update' && item.installed_id
    ? simInstalled.find((app) => app.id === item.installed_id)
    : undefined;
  const target = portable
    ? (item.action === 'update' && existing?.install_dir) || `(предпросмотр) apps/${pkg.app_id}/${pkg.id}`
    : null;
  const executablePath = portable && target ? portableExecutablePath(pkg, target) : null;
  const unverified = portable && !executablePath;
  const backupRequested = backupSet.has(item.id) && (pkg.config_paths ?? []).length > 0;
  let detected: SystemProgram[] = [];
  let installed: InstalledApp;
  if (portable) {
    installed = {
      id: item.action === 'update' && item.installed_id ? item.installed_id : `${item.id}:portable`,
      app_id: pkg.app_id,
      package_id: pkg.id,
      install_id: installId,
      title: info.name,
      version: pkg.version,
      kind: pkg.kind,
      install_dir: target,
      executable_path: executablePath,
      uninstall_kind: 'portable_dir',
      registry_key: null,
      uninstall_string: null,
      publisher: null,
      size_bytes: pkg.size_bytes ?? null,
      installed_at: now,
      status: 'installed',
    };
  } else {
    const program: SystemProgram = {
      key: `HKLM\\64\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\AppHubPreview_${item.id}`,
      name: `${info.name} (имитация установки)`,
      version: pkg.version,
      publisher: 'Издатель не указан (предпросмотр)',
      install_location: `C:\\Program Files\\${info.name}`,
      uninstall_string: `"C:\\Program Files\\${info.name}\\unins000.exe"`,
      quiet_uninstall_string: null,
      hive: 'HKLM',
      view: '64',
      size_kb: 153600,
      install_date: '20261227',
    };
    detected = [program];
    installed = {
      id: item.action === 'update' && item.installed_id ? item.installed_id : `${item.id}:registry:0`,
      app_id: pkg.app_id,
      package_id: pkg.id,
      install_id: installId,
      title: program.name,
      version: pkg.version,
      kind: pkg.kind,
      install_dir: program.install_location,
      executable_path: null,
      uninstall_kind: 'external',
      registry_key: program.key,
      uninstall_string: program.uninstall_string,
      publisher: program.publisher,
      size_bytes: (program.size_kb ?? 0) * 1024,
      installed_at: now,
      status: 'installed',
    };
  }
  if (item.action === 'update' && item.installed_id) {
    const index = simInstalled.findIndex((app) => app.id === item.installed_id);
    if (index >= 0) simInstalled[index] = installed;
    else simInstalled.unshift(installed);
  } else {
    simInstalled.unshift(installed);
  }
  const result = portable
    ? pkg.kind === 'portable_exe'
      ? `Portable EXE ${item.action === 'update' ? `обновлён до версии ${pkg.version}` : 'скопирован'} в ${target} (имитация очереди предпросмотра; файл: ${pkg ? portableExeFileName(pkg) : '—'}).`
      : `Portable ZIP ${item.action === 'update' ? `обновлён до версии ${pkg.version}` : 'распакован'} в ${target} (имитация очереди предпросмотра; файлов: 2).${unverified ? ' Файл запуска (executable) не указан — запуск из App Hub недоступен.' : ''}${backupRequested ? ` Резервная копия конфигурации (имитация): ${(pkg.config_paths ?? []).join(', ')}.` : ''}`
    : `Установщик завершился с кодом 0 (имитация очереди предпросмотра). В реестре Windows обнаружено новых программ: 1 (${info.name} (имитация установки)).`;
  const task: InstallTask = {
    id: installId,
    package_id: pkg.id,
    app_id: pkg.app_id,
    title: pkg.title,
    kind: pkg.kind,
    version: pkg.version,
    download_task_id: download.id,
    source_file: download.file_path ?? `(предпросмотр) downloads/${pkg.id}`,
    file_sha256: download.actual_sha256,
    status: unverified ? 'completed_unverified' : 'completed',
    target_dir: target,
    executable_path: executablePath,
    installer_exit_code: portable ? null : 0,
    result,
    detected,
    error: null,
    signature_status: download.signature_status,
    checksum_verified: true,
    requires_risk_acceptance: true,
    requires_special_confirmation: specialFlags.length > 0,
    warnings: [],
    created_at: item.created_at,
    started_at: item.started_at,
    finished_at: now,
    update_installed_id: item.action === 'update' ? item.installed_id : null,
    backup_dir: backupRequested
      ? `(предпросмотр) apps/${pkg.app_id}/backups/${pkg.id}/${installId}`
      : null,
  };
  simInstalls.set(task.id, task);
  emitInstall(task);
  item.install_id = task.id;
  item.note = null;
  item.status = unverified ? 'unverified' : 'completed';
  item.result = result;
  item.error = null;
  item.finished_at = now;
  pushJournalEntry(
    item.action === 'update' ? 'update' : 'queue',
    item.action === 'update' ? `Обновлено: ${item.title}` : `Очередь: установлено — ${item.title}`,
    `${result} Браузерный предпросмотр: файлы не создавались, установщик не запускался.`,
  );
}

function updateStatusRank(status: UpdateStatus): number {
  switch (status) {
    case 'update_available':
      return 0;
    case 'blocked':
      return 1;
    case 'unknown':
      return 2;
    case 'no_package':
      return 3;
    case 'installed_newer':
      return 4;
    case 'up_to_date':
      return 5;
  }
}

export async function browserCheckUpdates(): Promise<UpdatesReport> {
  const data = await ensureLoaded();
  const { packages } = withPreview(await loadPackagesBase());
  const target = compatTargetFromSystem(browserSystemInfo());
  const items: UpdateCandidate[] = [];
  for (const app of simInstalled) {
    const compat = getAppLocal(data.manifest.apps, app.app_id, target);
    const catalogApp = compat?.app ?? null;
    const candidates = packages.filter(
      (pkg) => pkg.app_id === app.app_id && pkg.kind === app.kind,
    );
    let picked = candidates.find((pkg) => pkg.id === app.package_id) ?? null;
    let ambiguous = false;
    if (!picked && candidates.length === 1) picked = candidates[0];
    if (!picked && candidates.length > 1) ambiguous = true;
    const specialFlags = browserSpecialFlags(catalogApp?.review_flags ?? []);
    const candidate: UpdateCandidate = {
      installed_id: app.id,
      app_id: app.app_id,
      title: app.title,
      installed_version: app.version,
      installed_kind: app.kind,
      uninstall_kind: app.uninstall_kind,
      install_dir: app.install_dir,
      status: 'unknown',
      note: null,
      available_version: null,
      package_id: null,
      package_kind: null,
      size_bytes: null,
      source_page_url: null,
      compatibility: compat?.compatibility ?? null,
      release_notes: null,
      license: null,
      license_warning: null,
      special_flags: specialFlags,
      warnings: [],
      config_paths: [],
      can_queue: false,
    };
    if (!picked) {
      candidate.status = 'no_package';
      candidate.note = ambiguous
        ? 'В индексе несколько пакетов одного типа для этого приложения — нельзя надёжно выбрать пакет обновления.'
        : 'В индексе пакетов нет описания для этого приложения и типа пакета.';
      items.push(candidate);
      continue;
    }
    candidate.available_version = picked.version;
    candidate.package_id = picked.id;
    candidate.package_kind = picked.kind;
    candidate.size_bytes = picked.size_bytes ?? null;
    candidate.source_page_url = packageSourceTitle(picked);
    candidate.release_notes = picked.release_notes?.trim() ? picked.release_notes.trim() : null;
    candidate.license = picked.license?.trim() ? picked.license.trim() : null;
    candidate.config_paths = picked.config_paths ?? [];
    if (!catalogApp) {
      candidate.status = 'blocked';
      candidate.note = 'Приложение не найдено в каталоге — совместимость не проверена, обновление заблокировано.';
      items.push(candidate);
      continue;
    }
    if (candidate.compatibility?.status === 'incompatible') {
      candidate.status = 'blocked';
      candidate.note = 'По данным каталога приложение несовместимо с текущей системой — обновление заблокировано.';
      items.push(candidate);
      continue;
    }
    if (specialFlags.includes(SHELL_REVIEW_FLAG)) {
      candidate.warnings.push(
        'Каталог отмечает: возможно изменение оболочки или рабочего стола (эвристика каталога) — при установке потребуется отдельное подтверждение.',
      );
    }
    if (specialFlags.includes(ADMIN_REVIEW_FLAG)) {
      candidate.warnings.push(
        'Каталог отмечает: возможны права администратора или служба (эвристика каталога) — при установке потребуется отдельное подтверждение.',
      );
    }
    const cmp = compareVersions(app.version, picked.version);
    if (cmp === null) {
      candidate.status = 'unknown';
      candidate.note = `Не удалось надёжно сравнить версии «${app.version}» и «${picked.version}» — обновление не предлагается.`;
    } else if (cmp === 0) {
      candidate.status = 'up_to_date';
      candidate.note = 'Установлена версия из индекса пакетов.';
    } else if (cmp === 1) {
      candidate.status = 'installed_newer';
      candidate.note = 'Установленная версия новее версии в индексе пакетов — обновление не требуется.';
    } else {
      candidate.status = 'update_available';
      candidate.can_queue = true;
      const licenseWarning = browserLicenseWarning(picked.license, catalogApp.license);
      if (licenseWarning) {
        candidate.license_warning = licenseWarning;
        candidate.warnings.push(licenseWarning);
      }
      if (picked.kind === 'portable_zip' && !(picked.executable ?? '').trim()) {
        candidate.warnings.push(
          'В описании пакета не указан файл запуска (executable) — после обновления запуск из App Hub будет недоступен, успех не подтвердится.',
        );
      }
    }
    items.push(candidate);
  }
  items.sort(
    (a, b) =>
      updateStatusRank(a.status) - updateStatusRank(b.status) ||
      a.title.localeCompare(b.title, 'ru') ||
      a.installed_id.localeCompare(b.installed_id),
  );
  const available = items.filter((item) => item.status === 'update_available').length;
  const report: UpdatesReport = {
    checked_at: new Date().toISOString(),
    total_installed: items.length,
    available,
    items,
    notes: [
      'Проверка идёт по локальному индексу пакетов (catalog/packages.json); сеть не используется.',
      'Сравниваются только надёжно распознанные версии; при неоднозначности статус «не удалось сравнить».',
    ],
  };
  pushJournalEntry(
    'update',
    'Проверка обновлений (предпросмотр)',
    `Установлено через App Hub: ${report.total_installed} · доступно обновлений: ${report.available}. Браузерный предпросмотр: сравнение с тестовыми пакетами, без сети.`,
  );
  return report;
}

// ---------------------------------------------------------------------------
// Настройки в localStorage
// ---------------------------------------------------------------------------

export function browserGetSettings(): UiSettings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (!raw) return { ...DEFAULT_SETTINGS };
    const parsed = JSON.parse(raw) as Partial<UiSettings>;
    if (parsed.theme === 'light' || parsed.theme === 'dark' || parsed.theme === 'system') {
      return { theme: parsed.theme };
    }
  } catch {
    // повреждённые данные в localStorage — значение по умолчанию
  }
  return { ...DEFAULT_SETTINGS };
}

export function browserSaveSettings(settings: UiSettings): UiSettings {
  try {
    localStorage.setItem(SETTINGS_KEY, JSON.stringify(settings));
  } catch {
    // localStorage может быть недоступен — тема продолжит работать в памяти
  }
  return settings;
}

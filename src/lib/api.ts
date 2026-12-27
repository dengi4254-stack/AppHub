// Единый мост к локальным данным.
// В Tauri команды выполняет Rust-бэкенд (SQLite + ядро каталога), в браузерном
// предпросмотре — src/lib/browserBackend.ts на тех же данных catalog/apps.json.

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {
  browserAddJournalEntry,
  browserAddQueueItem,
  browserCancelDownload,
  browserCancelInstall,
  browserCancelQueue,
  browserCheckUpdates,
  browserClearJournal,
  browserClearQueueFinished,
  browserConfirmInstall,
  browserConfirmQueue,
  browserGetApp,
  browserGetCatalogMeta,
  browserGetJournal,
  browserGetOverview,
  browserGetPackageIndexInfo,
  browserGetQueue,
  browserGetSettings,
  browserLaunchInstalled,
  browserListDownloads,
  browserListInstalledApps,
  browserListInstalls,
  browserListPackages,
  browserOnDownloadChanged,
  browserOnInstallChanged,
  browserOnQueueChanged,
  browserPrepareInstall,
  browserReloadCatalog,
  browserRemoveQueueItem,
  browserRetryDownload,
  browserSaveSettings,
  browserScanSystemPrograms,
  browserSearchCatalog,
  browserStartDownload,
  browserSystemInfo,
  browserUninstallApp,
} from './browserBackend';
import { toCatalogQuery } from './catalog';
import type {
  AppUpdateReport,
  CatalogFilters,
  CatalogItem,
  CatalogMeta,
  CatalogOverview,
  CatalogSearchResult,
  CatalogSyncResult,
  DownloadTask,
  InstallTask,
  InstalledApp,
  JournalEntry,
  JournalKind,
  PackageIndexInfo,
  PackageSpec,
  QueueState,
  SystemInfo,
  SystemProgram,
  UiSettings,
  UpdatesReport,
} from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Импортированный каталог (в Tauri — синхронизация манифеста с SQLite). */
export async function getCatalogMeta(): Promise<CatalogMeta> {
  if (isTauriRuntime()) return invoke<CatalogMeta>('get_catalog_meta');
  return browserGetCatalogMeta();
}

/** Повторное чтение манифеста: импорт только при изменении SHA-256. */
export async function reloadCatalog(): Promise<CatalogSyncResult> {
  if (isTauriRuntime()) return invoke<CatalogSyncResult>('reload_catalog');
  return browserReloadCatalog();
}

/** Подборки обзора, категории и фасеты. */
export async function getOverview(): Promise<CatalogOverview> {
  if (isTauriRuntime()) return invoke<CatalogOverview>('get_overview');
  return browserGetOverview();
}

/** Поиск по каталогу: фильтры, сортировка, страница и фасеты. */
export async function searchCatalog(
  filters: CatalogFilters,
  limit: number,
  offset: number,
): Promise<CatalogSearchResult> {
  const query = toCatalogQuery(filters, limit, offset);
  if (isTauriRuntime()) return invoke<CatalogSearchResult>('search_catalog', { query });
  return browserSearchCatalog(query);
}

/** Карточка записи вместе с оценкой совместимости. */
export async function getApp(id: string): Promise<CatalogItem | null> {
  if (isTauriRuntime()) return invoke<CatalogItem | null>('get_app', { id });
  return browserGetApp(id);
}

export async function getSettings(): Promise<UiSettings> {
  if (isTauriRuntime()) return invoke<UiSettings>('get_settings');
  return browserGetSettings();
}

export async function saveSettings(settings: UiSettings): Promise<UiSettings> {
  if (isTauriRuntime()) return invoke<UiSettings>('save_settings', { settings });
  return browserSaveSettings(settings);
}

export async function getSystemInfo(): Promise<SystemInfo> {
  if (isTauriRuntime()) {
    const info = await invoke<SystemInfo>('get_system_info');
    return { ...info, source: 'tauri' };
  }
  return browserSystemInfo();
}

export async function getJournal(limit = 100): Promise<JournalEntry[]> {
  if (isTauriRuntime()) return invoke<JournalEntry[]>('get_journal', { limit });
  return browserGetJournal(limit);
}

export async function addJournalEntry(
  kind: JournalKind,
  title: string,
  detail: string,
): Promise<JournalEntry> {
  if (isTauriRuntime()) return invoke<JournalEntry>('add_journal_entry', { kind, title, detail });
  return browserAddJournalEntry(kind, title, detail);
}

export async function clearJournal(): Promise<void> {
  if (isTauriRuntime()) return invoke<void>('clear_journal');
  return browserClearJournal();
}

// ---------------------------------------------------------------------------
// Пакеты и безопасная загрузка (Этап 3)
// ---------------------------------------------------------------------------

/** Описания пакетов из индекса `catalog/packages.json` (можно фильтровать по приложению). */
export async function listPackages(appId?: string): Promise<PackageSpec[]> {
  if (isTauriRuntime()) return invoke<PackageSpec[]>('list_packages', { appId: appId ?? null });
  return browserListPackages(appId);
}

export async function getPackageIndexInfo(): Promise<PackageIndexInfo> {
  if (isTauriRuntime()) return invoke<PackageIndexInfo>('get_package_index_info');
  return browserGetPackageIndexInfo();
}

export async function listDownloads(): Promise<DownloadTask[]> {
  if (isTauriRuntime()) return invoke<DownloadTask[]>('list_downloads');
  return browserListDownloads();
}

export async function startDownload(packageId: string): Promise<DownloadTask> {
  if (isTauriRuntime()) return invoke<DownloadTask>('start_download', { packageId });
  return browserStartDownload(packageId);
}

export async function cancelDownload(taskId: string): Promise<DownloadTask> {
  if (isTauriRuntime()) return invoke<DownloadTask>('cancel_download', { taskId });
  return browserCancelDownload(taskId);
}

export async function retryDownload(taskId: string): Promise<DownloadTask> {
  if (isTauriRuntime()) return invoke<DownloadTask>('retry_download', { taskId });
  return browserRetryDownload(taskId);
}

/** Подписка на события загрузок (`downloads://changed` в Tauri). Возвращает функцию отписки. */
export async function onDownloadChanged(
  handler: (task: DownloadTask) => void,
): Promise<() => void> {
  if (isTauriRuntime()) {
    const unlisten = await listen<DownloadTask>('downloads://changed', (event) =>
      handler(event.payload),
    );
    return unlisten;
  }
  return browserOnDownloadChanged(handler);
}

// ---------------------------------------------------------------------------
// Установка, инвентаризация и удаление (Этап 4)
// ---------------------------------------------------------------------------

/** Формирует план установки по завершённой загрузке. Ничего не запускает. */
export async function prepareInstall(
  packageId: string,
  downloadTaskId?: string | null,
): Promise<InstallTask> {
  if (isTauriRuntime()) {
    return invoke<InstallTask>('prepare_install', {
      packageId,
      downloadTaskId: downloadTaskId ?? null,
    });
  }
  return browserPrepareInstall(packageId, downloadTaskId ?? null);
}

/** Подтверждает план и запускает установку. */
export async function confirmInstall(
  installId: string,
  options: {
    acceptRisks: boolean;
    acceptSpecial: boolean;
    targetDir?: string | null;
    backupConfig?: boolean;
  },
): Promise<InstallTask> {
  if (isTauriRuntime()) {
    return invoke<InstallTask>('confirm_install', {
      installId,
      acceptRisks: options.acceptRisks,
      acceptSpecial: options.acceptSpecial,
      targetDir: options.targetDir ?? null,
      backupConfig: options.backupConfig ?? false,
    });
  }
  return browserConfirmInstall(installId, options);
}

/** Отменяет ещё не подтверждённый план установки. */
export async function cancelInstall(installId: string): Promise<InstallTask> {
  if (isTauriRuntime()) return invoke<InstallTask>('cancel_install', { installId });
  return browserCancelInstall(installId);
}

export async function listInstalls(): Promise<InstallTask[]> {
  if (isTauriRuntime()) return invoke<InstallTask[]>('list_installs');
  return browserListInstalls();
}

export async function listInstalledApps(): Promise<InstalledApp[]> {
  if (isTauriRuntime()) return invoke<InstalledApp[]>('list_installed_apps');
  return browserListInstalledApps();
}

/** Справочный список программ из реестра Windows (в браузере — пусто). */
export async function scanSystemPrograms(): Promise<SystemProgram[]> {
  if (isTauriRuntime()) return invoke<SystemProgram[]>('scan_system_programs');
  return browserScanSystemPrograms();
}

export async function launchInstalled(installedId: string): Promise<void> {
  if (isTauriRuntime()) return invoke<void>('launch_installed', { installedId });
  return browserLaunchInstalled(installedId);
}

export async function uninstallApp(installedId: string, confirmed: boolean): Promise<string> {
  if (isTauriRuntime()) return invoke<string>('uninstall_app', { installedId, confirmed });
  return browserUninstallApp(installedId, confirmed);
}

/** Подписка на события установки (`installs://changed` в Tauri). Возвращает функцию отписки. */
export async function onInstallChanged(
  handler: (task: InstallTask) => void,
): Promise<() => void> {
  if (isTauriRuntime()) {
    const unlisten = await listen<InstallTask>('installs://changed', (event) =>
      handler(event.payload),
    );
    return unlisten;
  }
  return browserOnInstallChanged(handler);
}

// ---------------------------------------------------------------------------
// Обновления и очередь операций (Этап 5)
// ---------------------------------------------------------------------------

/** Проверяет обновления по локальному индексу пакетов (без сети). */
export async function checkUpdates(): Promise<UpdatesReport> {
  if (isTauriRuntime()) return invoke<UpdatesReport>('check_updates');
  return browserCheckUpdates();
}

/**
 * Проверяет обновление самого App Hub по подписанному манифесту в официальном
 * GitHub Releases. Ничего не скачивает и не устанавливает (только уведомление).
 */
export async function checkAppUpdate(): Promise<AppUpdateReport> {
  if (isTauriRuntime()) return invoke<AppUpdateReport>('check_app_update');
  return {
    status: 'unavailable',
    current_version: '0.1.0',
    latest_version: null,
    published_at: null,
    notes: null,
    release_url: 'https://github.com/dengi4254-stack/AppHub/releases/latest',
    checked_at: new Date().toISOString(),
    signature_verified: false,
    message:
      'В браузерном предпросмотре проверка обновлений App Hub недоступна — нужен собранный Tauri-клиент.',
  };
}

export async function getQueue(): Promise<QueueState> {
  if (isTauriRuntime()) return invoke<QueueState>('get_queue');
  return browserGetQueue();
}

export async function addQueueItem(
  packageId: string,
  installedId?: string | null,
): Promise<QueueState> {
  if (isTauriRuntime()) {
    return invoke<QueueState>('add_queue_item', {
      packageId,
      installedId: installedId ?? null,
    });
  }
  return browserAddQueueItem(packageId, installedId ?? null);
}

export async function removeQueueItem(itemId: string): Promise<QueueState> {
  if (isTauriRuntime()) return invoke<QueueState>('remove_queue_item', { itemId });
  return browserRemoveQueueItem(itemId);
}

export async function clearQueueFinished(): Promise<QueueState> {
  if (isTauriRuntime()) return invoke<QueueState>('clear_queue_finished');
  return browserClearQueueFinished();
}

export async function confirmQueue(
  acceptRisks: boolean,
  specialItemIds: string[],
  backupItemIds: string[],
): Promise<QueueState> {
  if (isTauriRuntime()) {
    return invoke<QueueState>('confirm_queue', {
      acceptRisks,
      specialItemIds,
      backupItemIds,
    });
  }
  return browserConfirmQueue(acceptRisks, specialItemIds, backupItemIds);
}

export async function cancelQueue(): Promise<QueueState> {
  if (isTauriRuntime()) return invoke<QueueState>('cancel_queue');
  return browserCancelQueue();
}

/** Подписка на события очереди (`queue://changed` в Tauri). Возвращает функцию отписки. */
export async function onQueueChanged(
  handler: (state: QueueState) => void,
): Promise<() => void> {
  if (isTauriRuntime()) {
    const unlisten = await listen<QueueState>('queue://changed', (event) =>
      handler(event.payload),
    );
    return unlisten;
  }
  return browserOnQueueChanged(handler);
}

export async function openExternal(url: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke<void>('open_external_url', { url });
    return;
  }
  window.open(url, '_blank', 'noopener,noreferrer');
}

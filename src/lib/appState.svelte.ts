import {
  addJournalEntry,
  addQueueItem as apiAddQueueItem,
  cancelDownload as apiCancelDownload,
  cancelInstall as apiCancelInstall,
  cancelQueue as apiCancelQueue,
  checkAppUpdate as apiCheckAppUpdate,
  checkUpdates as apiCheckUpdates,
  clearJournal,
  clearQueueFinished as apiClearQueueFinished,
  confirmInstall as apiConfirmInstall,
  confirmQueue as apiConfirmQueue,
  getCatalogMeta,
  getJournal,
  getOverview,
  getPackageIndexInfo,
  getQueue as apiGetQueue,
  getSettings,
  getSystemInfo,
  launchInstalled as apiLaunchInstalled,
  listDownloads,
  listInstalledApps as apiListInstalledApps,
  listInstalls as apiListInstalls,
  listPackages,
  onDownloadChanged,
  onInstallChanged,
  onQueueChanged,
  prepareInstall as apiPrepareInstall,
  reloadCatalog,
  removeQueueItem as apiRemoveQueueItem,
  retryDownload as apiRetryDownload,
  saveSettings,
  scanSystemPrograms as apiScanSystemPrograms,
  startDownload as apiStartDownload,
  uninstallApp as apiUninstallApp,
} from './api';
import { isActiveDownload } from './downloads';
import { isTerminalInstall } from './installs';
import { applyTheme, resolveTheme, systemPrefersDark } from './theme';
import type {
  AppUpdateReport,
  CatalogMeta,
  CatalogOverview,
  CatalogSyncResult,
  DownloadTask,
  InstallTask,
  InstalledApp,
  JournalEntry,
  JournalKind,
  PackageIndexInfo,
  PackageSpec,
  QueueState,
  ResolvedTheme,
  SystemInfo,
  SystemProgram,
  ThemeSetting,
  UiSettings,
  UpdatesReport,
} from './types';

const THEME_NAMES: Record<ThemeSetting, string> = {
  light: 'Светлая',
  dark: 'Тёмная',
  system: 'Как в системе',
};

function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  if (typeof error === 'string') return error;
  return 'Неизвестная ошибка';
}

function sortDownloads(tasks: DownloadTask[]): DownloadTask[] {
  return [...tasks].sort(
    (a, b) => b.created_at.localeCompare(a.created_at) || b.id.localeCompare(a.id),
  );
}

function sortInstalls(tasks: InstallTask[]): InstallTask[] {
  return [...tasks].sort(
    (a, b) => b.created_at.localeCompare(a.created_at) || b.id.localeCompare(a.id),
  );
}

class AppState {
  /** Метаданные импортированного каталога (SQLite в Tauri). */
  meta = $state<CatalogMeta | null>(null);
  /** Подборки обзора, категории и фасеты по всему каталогу. */
  overview = $state<CatalogOverview | null>(null);
  loading = $state(true);
  loadError = $state<string | null>(null);
  settings = $state<UiSettings>({ theme: 'system' });
  resolvedTheme = $state<ResolvedTheme>('light');
  system = $state<SystemInfo | null>(null);
  /** Журнал событий из SQLite (в браузерном предпросмотре — в памяти вкладки). */
  history = $state<JournalEntry[]>([]);
  historyError = $state<string | null>(null);

  /** Индекс пакетов (`catalog/packages.json`): проверенный минимум — zoxide и FilesMate. */
  packages = $state<PackageSpec[]>([]);
  packageInfo = $state<PackageIndexInfo | null>(null);
  /** Задачи загрузок из SQLite (сначала новые). */
  downloads = $state<DownloadTask[]>([]);
  downloadsError = $state<string | null>(null);

  /** Планы и операции установки из SQLite (сначала новые). */
  installs = $state<InstallTask[]>([]);
  /** Реестр установленных через App Hub программ. */
  installedApps = $state<InstalledApp[]>([]);
  /** Справочный список программ Windows из реестра (загружается по запросу). */
  systemPrograms = $state<SystemProgram[]>([]);
  systemScanError = $state<string | null>(null);
  installsError = $state<string | null>(null);

  /** Очередь установки/обновления из SQLite и её план (обновляется событием `queue://changed`). */
  queueState = $state<QueueState | null>(null);
  queueError = $state<string | null>(null);
  /** Последний отчёт проверки обновлений по локальному индексу пакетов. */
  updatesReport = $state<UpdatesReport | null>(null);
  updatesError = $state<string | null>(null);
  updatesLoading = $state(false);

  /** Результат проверки обновления самого App Hub (только уведомление). */
  appUpdate = $state<AppUpdateReport | null>(null);
  appUpdateLoading = $state(false);
  appUpdateError = $state<string | null>(null);

  private themeBound = false;
  private initialized = false;
  private unlistenDownloads: (() => void) | null = null;
  private unlistenInstalls: (() => void) | null = null;
  private unlistenQueue: (() => void) | null = null;

  async init(): Promise<void> {
    if (this.initialized) return;
    this.initialized = true;
    this.bindSystemTheme();
    try {
      this.unlistenDownloads = await onDownloadChanged((task) => this.upsertDownload(task));
    } catch (error) {
      console.warn('Не удалось подписаться на события загрузок:', error);
    }
    try {
      this.unlistenInstalls = await onInstallChanged((task) => this.upsertInstall(task));
    } catch (error) {
      console.warn('Не удалось подписаться на события установки:', error);
    }
    try {
      this.unlistenQueue = await onQueueChanged((state) => this.applyQueueState(state));
    } catch (error) {
      console.warn('Не удалось подписаться на события очереди:', error);
    }
    await this.reload();
  }

  async reload(): Promise<void> {
    this.loading = true;
    this.loadError = null;

    const [
      metaResult,
      overviewResult,
      settingsResult,
      systemResult,
      journalResult,
      packagesResult,
      packageInfoResult,
      downloadsResult,
      installsResult,
      installedAppsResult,
      queueResult,
    ] = await Promise.allSettled([
      getCatalogMeta(),
      getOverview(),
      getSettings(),
      getSystemInfo(),
      getJournal(100),
      listPackages(),
      getPackageIndexInfo(),
      listDownloads(),
      apiListInstalls(),
      apiListInstalledApps(),
      apiGetQueue(),
    ]);

    let criticalError: string | null = null;
    if (metaResult.status === 'fulfilled') {
      this.meta = metaResult.value;
    } else {
      criticalError = errorMessage(metaResult.reason);
    }
    if (overviewResult.status === 'fulfilled') {
      this.overview = overviewResult.value;
    } else if (!criticalError) {
      criticalError = `Не удалось загрузить сводку каталога: ${errorMessage(overviewResult.reason)}`;
    }
    this.loadError = criticalError;

    if (settingsResult.status === 'fulfilled') {
      this.settings = settingsResult.value;
    } else {
      console.warn(
        'Не удалось загрузить настройки, используется тема «как в системе»:',
        settingsResult.reason,
      );
      this.settings = { theme: 'system' };
    }
    this.applyCurrentTheme();

    if (systemResult.status === 'fulfilled') {
      this.system = systemResult.value;
    } else {
      console.warn('Не удалось получить сведения о системе:', systemResult.reason);
      this.system = null;
    }

    if (journalResult.status === 'fulfilled') {
      this.history = journalResult.value;
    } else {
      console.warn('Не удалось прочитать журнал:', journalResult.reason);
      this.history = [];
    }

    if (packagesResult.status === 'fulfilled') {
      this.packages = packagesResult.value;
    } else {
      console.warn('Не удалось прочитать индекс пакетов:', packagesResult.reason);
      this.packages = [];
    }
    if (packageInfoResult.status === 'fulfilled') {
      this.packageInfo = packageInfoResult.value;
    } else {
      console.warn('Не удалось получить сведения об индексе пакетов:', packageInfoResult.reason);
      this.packageInfo = null;
    }
    if (downloadsResult.status === 'fulfilled') {
      this.downloads = sortDownloads(downloadsResult.value);
    } else {
      console.warn('Не удалось прочитать историю загрузок:', downloadsResult.reason);
      this.downloads = [];
    }
    if (installsResult.status === 'fulfilled') {
      this.installs = sortInstalls(installsResult.value);
    } else {
      console.warn('Не удалось прочитать историю установки:', installsResult.reason);
      this.installs = [];
    }
    if (installedAppsResult.status === 'fulfilled') {
      this.installedApps = installedAppsResult.value;
    } else {
      console.warn('Не удалось прочитать список установленных:', installedAppsResult.reason);
      this.installedApps = [];
    }
    if (queueResult.status === 'fulfilled') {
      this.queueState = queueResult.value;
    } else {
      console.warn('Не удалось прочитать очередь операций:', queueResult.reason);
      this.queueState = null;
      this.queueError = errorMessage(queueResult.reason);
    }

    this.loading = false;
  }

  /** Перечитывает манифест и индекс пакетов: импорт каталога только при изменении SHA-256. */
  async reloadCatalog(): Promise<CatalogSyncResult> {
    const result = await reloadCatalog();
    this.meta = result.meta;
    try {
      this.overview = await getOverview();
    } catch (error) {
      console.warn('Не удалось обновить сводку после перечитывания каталога:', error);
    }
    try {
      this.packages = await listPackages();
      this.packageInfo = await getPackageIndexInfo();
    } catch (error) {
      console.warn('Не удалось перечитать индекс пакетов:', error);
    }
    try {
      this.history = await getJournal(100);
    } catch (error) {
      console.warn('Не удалось обновить журнал после перечитывания каталога:', error);
    }
    return result;
  }

  private bindSystemTheme(): void {
    if (
      this.themeBound ||
      typeof window === 'undefined' ||
      typeof window.matchMedia !== 'function'
    ) {
      return;
    }
    this.themeBound = true;
    const media = window.matchMedia('(prefers-color-scheme: dark)');
    const onChange = (): void => {
      if (this.settings.theme === 'system') this.applyCurrentTheme();
    };
    if (typeof media.addEventListener === 'function') {
      media.addEventListener('change', onChange);
    } else if (typeof media.addListener === 'function') {
      media.addListener(onChange);
    }
  }

  private applyCurrentTheme(): void {
    const resolved = resolveTheme(this.settings.theme, systemPrefersDark());
    this.resolvedTheme = resolved;
    applyTheme(resolved);
  }

  async setTheme(theme: ThemeSetting): Promise<void> {
    const previous = this.settings.theme;
    if (previous === theme) return;

    this.settings = { ...this.settings, theme };
    this.applyCurrentTheme();
    try {
      const saved = await saveSettings({ ...this.settings, theme });
      this.settings = saved;
      this.applyCurrentTheme();
      this.log(
        'settings',
        'Тема оформления изменена',
        `«${THEME_NAMES[previous]}» → «${THEME_NAMES[saved.theme]}»`,
      );
    } catch (error) {
      this.settings = { ...this.settings, theme: previous };
      this.applyCurrentTheme();
      throw new Error(`Не удалось сохранить тему: ${errorMessage(error)}`);
    }
  }

  // --- Очередь операций и обновления (Этап 5) --------------------------------

  private applyQueueState(state: QueueState): void {
    this.queueState = state;
  }

  private setQueueState(state: QueueState): QueueState {
    this.queueState = state;
    this.queueError = null;
    return state;
  }

  /** Проверяет обновления установленных через App Hub программ по локальному индексу пакетов. */
  async checkUpdates(): Promise<UpdatesReport> {
    this.updatesLoading = true;
    this.updatesError = null;
    try {
      const report = await apiCheckUpdates();
      this.updatesReport = report;
      return report;
    } catch (error) {
      this.updatesError = errorMessage(error);
      throw error;
    } finally {
      this.updatesLoading = false;
    }
  }

  /** Проверяет обновление самого App Hub по подписанному манифесту (ничего не скачивает и не устанавливает). */
  async checkAppUpdate(): Promise<AppUpdateReport> {
    this.appUpdateLoading = true;
    this.appUpdateError = null;
    try {
      const report = await apiCheckAppUpdate();
      this.appUpdate = report;
      return report;
    } catch (error) {
      this.appUpdateError = errorMessage(error);
      throw error;
    } finally {
      this.appUpdateLoading = false;
    }
  }

  async addToQueue(packageId: string, installedId?: string | null): Promise<QueueState> {
    this.queueError = null;
    try {
      return this.setQueueState(await apiAddQueueItem(packageId, installedId ?? null));
    } catch (error) {
      this.queueError = errorMessage(error);
      throw error;
    }
  }

  async removeQueueItem(itemId: string): Promise<QueueState> {
    this.queueError = null;
    try {
      return this.setQueueState(await apiRemoveQueueItem(itemId));
    } catch (error) {
      this.queueError = errorMessage(error);
      throw error;
    }
  }

  async clearQueueFinished(): Promise<QueueState> {
    this.queueError = null;
    try {
      return this.setQueueState(await apiClearQueueFinished());
    } catch (error) {
      this.queueError = errorMessage(error);
      throw error;
    }
  }

  async confirmQueue(
    acceptRisks: boolean,
    specialItemIds: string[] = [],
    backupItemIds: string[] = [],
  ): Promise<QueueState> {
    this.queueError = null;
    try {
      return this.setQueueState(await apiConfirmQueue(acceptRisks, specialItemIds, backupItemIds));
    } catch (error) {
      this.queueError = errorMessage(error);
      throw error;
    }
  }

  async cancelQueue(): Promise<QueueState> {
    this.queueError = null;
    try {
      return this.setQueueState(await apiCancelQueue());
    } catch (error) {
      this.queueError = errorMessage(error);
      throw error;
    }
  }

  // --- Пакеты и загрузки (Этап 3) -------------------------------------------

  packagesForApp(appId: string): PackageSpec[] {
    return this.packages.filter((item) => item.app_id === appId);
  }

  /** Последняя задача загрузки для пакета (список отсортирован от новых к старым). */
  latestDownloadForPackage(packageId: string): DownloadTask | null {
    return this.downloads.find((task) => task.package_id === packageId) ?? null;
  }

  private upsertDownload(task: DownloadTask): void {
    this.downloads = sortDownloads([...this.downloads.filter((item) => item.id !== task.id), task]);
    // Движок пишет итог загрузки в журнал до события о завершении —
    // по завершении обновляем список событий, чтобы «История» была актуальной.
    if (!isActiveDownload(task.status)) void this.refreshHistory();
  }

  async refreshHistory(): Promise<void> {
    try {
      this.history = await getJournal(100);
    } catch (error) {
      console.warn('Не удалось обновить журнал:', error);
    }
  }

  async startDownload(packageId: string): Promise<void> {
    this.downloadsError = null;
    try {
      const task = await apiStartDownload(packageId);
      this.upsertDownload(task);
    } catch (error) {
      this.downloadsError = errorMessage(error);
      throw error;
    }
  }

  async cancelDownload(taskId: string): Promise<void> {
    this.downloadsError = null;
    try {
      const task = await apiCancelDownload(taskId);
      this.upsertDownload(task);
    } catch (error) {
      this.downloadsError = errorMessage(error);
      throw error;
    }
  }

  async retryDownload(taskId: string): Promise<void> {
    this.downloadsError = null;
    try {
      const task = await apiRetryDownload(taskId);
      this.upsertDownload(task);
    } catch (error) {
      this.downloadsError = errorMessage(error);
      throw error;
    }
  }

  // --- Установка, инвентаризация, удаление (Этап 4) -------------------------

  /** Последний план/операция установки для пакета (список отсортирован от новых к старым). */
  latestInstallForPackage(packageId: string): InstallTask | null {
    return this.installs.find((task) => task.package_id === packageId) ?? null;
  }

  private upsertInstall(task: InstallTask): void {
    this.installs = sortInstalls([...this.installs.filter((item) => item.id !== task.id), task]);
    if (isTerminalInstall(task.status)) void this.refreshAfterInstall();
  }

  private async refreshAfterInstall(): Promise<void> {
    try {
      this.installedApps = await apiListInstalledApps();
    } catch (error) {
      console.warn('Не удалось обновить список установленных:', error);
    }
    // Состав установленного изменился — прошлый отчёт об обновлениях устарел.
    this.updatesReport = null;
    await this.refreshHistory();
  }

  async prepareInstall(packageId: string, downloadTaskId?: string | null): Promise<InstallTask> {
    this.installsError = null;
    try {
      const task = await apiPrepareInstall(packageId, downloadTaskId ?? null);
      this.upsertInstall(task);
      return task;
    } catch (error) {
      this.installsError = errorMessage(error);
      throw error;
    }
  }

  async confirmInstall(
    installId: string,
    options: { acceptRisks: boolean; acceptSpecial: boolean; targetDir?: string | null },
  ): Promise<InstallTask> {
    this.installsError = null;
    try {
      const task = await apiConfirmInstall(installId, options);
      this.upsertInstall(task);
      return task;
    } catch (error) {
      this.installsError = errorMessage(error);
      throw error;
    }
  }

  async cancelInstall(installId: string): Promise<InstallTask> {
    this.installsError = null;
    try {
      const task = await apiCancelInstall(installId);
      this.upsertInstall(task);
      return task;
    } catch (error) {
      this.installsError = errorMessage(error);
      throw error;
    }
  }

  async uninstallApp(installedId: string): Promise<string> {
    this.installsError = null;
    const message = await apiUninstallApp(installedId, true);
    this.installedApps = await apiListInstalledApps();
    this.updatesReport = null;
    await this.refreshHistory();
    return message;
  }

  async launchInstalled(installedId: string): Promise<void> {
    this.installsError = null;
    await apiLaunchInstalled(installedId);
    await this.refreshHistory();
  }

  async scanSystemPrograms(): Promise<void> {
    this.systemScanError = null;
    try {
      this.systemPrograms = await apiScanSystemPrograms();
    } catch (error) {
      this.systemScanError = errorMessage(error);
      this.systemPrograms = [];
    }
  }

  // --- Журнал ---------------------------------------------------------------

  /** Дописывает событие в журнал (SQLite в Tauri) и в локальный список UI. */
  log(kind: JournalKind, title: string, detail: string): void {
    void this.persistLog(kind, title, detail);
  }

  private async persistLog(kind: JournalKind, title: string, detail: string): Promise<void> {
    try {
      const entry = await addJournalEntry(kind, title, detail);
      this.history = [entry, ...this.history].slice(0, 100);
    } catch (error) {
      // Если запись в базу не удалась, событие всё равно видно в журнале сеанса.
      console.warn('Не удалось записать событие в журнал:', error);
      const entry: JournalEntry = {
        id: -Date.now(),
        time: new Date().toISOString(),
        kind,
        title,
        detail,
      };
      this.history = [entry, ...this.history].slice(0, 100);
    }
  }

  async clearHistory(): Promise<boolean> {
    this.historyError = null;
    try {
      await clearJournal();
      this.history = [];
      return true;
    } catch (error) {
      this.historyError = errorMessage(error);
      return false;
    }
  }

  dispose(): void {
    this.unlistenDownloads?.();
    this.unlistenDownloads = null;
    this.unlistenInstalls?.();
    this.unlistenInstalls = null;
    this.unlistenQueue?.();
    this.unlistenQueue = null;
  }
}

export const app = new AppState();

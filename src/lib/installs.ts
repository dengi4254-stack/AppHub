// Подписи и вспомогательные функции для установки и инвентаризации (Этап 4).

import type { InstallStatus, InstalledApp } from './types';

export const INSTALL_STATUS_LABELS: Record<InstallStatus, string> = {
  planned: 'Ожидает подтверждения',
  extracting: 'Распаковка…',
  launching: 'Установщик запущен…',
  completed: 'Установлено',
  completed_unverified: 'Завершено, но не подтверждено',
  failed: 'Ошибка установки',
  cancelled: 'Отменено',
};

/** Тон тега статуса (классы `.tag.ok / info / warn / bad`). */
export const INSTALL_STATUS_TONE: Record<InstallStatus, string> = {
  planned: 'warn',
  extracting: 'info',
  launching: 'info',
  completed: 'ok',
  completed_unverified: 'warn',
  failed: 'bad',
  cancelled: '',
};

export const INSTALL_KIND_LABELS: Record<string, string> = {
  portable_zip: 'Portable ZIP',
  portable_exe: 'Portable EXE',
  exe: 'EXE-установщик',
  msi: 'MSI-установщик',
};

export function installKindLabel(kind: string): string {
  return INSTALL_KIND_LABELS[kind] ?? kind;
}

/** Portable-пакеты устанавливаются в папку App Hub без запуска установщика. */
export function isPortableKind(kind: string): boolean {
  return kind === 'portable_zip' || kind === 'portable_exe';
}

export function isSupportedInstallKind(kind: string): boolean {
  return kind === 'portable_zip' || kind === 'portable_exe' || kind === 'exe' || kind === 'msi';
}

export function isActiveInstall(status: InstallStatus): boolean {
  return status === 'extracting' || status === 'launching';
}

export function isTerminalInstall(status: InstallStatus): boolean {
  return (
    status === 'completed' ||
    status === 'completed_unverified' ||
    status === 'failed' ||
    status === 'cancelled'
  );
}

export function installedStatusLabel(status: string): string {
  if (status === 'installed') return 'Установлено';
  if (status === 'missing') return 'Папка не найдена';
  return status;
}

/** Русское склонение числительных: 1 программа, 2 программы, 5 программ. */
export function pluralRu(count: number, one: string, few: string, many: string): string {
  const mod10 = Math.abs(count) % 10;
  const mod100 = Math.abs(count) % 100;
  if (mod10 === 1 && mod100 !== 11) return one;
  if (mod10 >= 2 && mod10 <= 4 && (mod100 < 12 || mod100 > 14)) return few;
  return many;
}

/** Краткая строка о пути установки для списка установленных приложений. */
export function installedLocationLabel(app: InstalledApp): string {
  if (app.uninstall_kind === 'portable_dir') {
    return app.install_dir ?? 'папка установки не записана';
  }
  return app.install_dir ?? app.registry_key ?? 'запись реестра Windows';
}

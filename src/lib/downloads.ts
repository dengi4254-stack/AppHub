// Подписи и вспомогательные функции для пакетов и загрузок (Этап 3).

import type { DownloadStatus, DownloadTask, PackageSpec, SignatureStatus } from './types';

export const PACKAGE_KIND_LABELS: Record<string, string> = {
  portable_zip: 'Portable ZIP',
  portable_exe: 'Portable EXE',
  exe: 'EXE-установщик',
  msi: 'MSI-установщик',
  msix: 'MSIX-пакет',
  other: 'Другой файл',
};

export const PACKAGE_ARCH_LABELS: Record<string, string> = {
  x64: 'x64',
  arm64: 'arm64',
  x86: 'x86',
};

export const DOWNLOAD_STATUS_LABELS: Record<DownloadStatus, string> = {
  queued: 'В очереди',
  downloading: 'Загрузка…',
  verifying: 'Проверка…',
  verified: 'Скачано · SHA-256 совпал',
  unverified_checksum: 'Скачано · SHA-256 не опубликован',
  checksum_mismatch: 'SHA-256 не совпадает',
  failed: 'Ошибка загрузки',
  cancelled: 'Отменено',
  interrupted: 'Прервано закрытием приложения',
};

/** Тон тега статуса (классы `.tag.ok / info / warn / bad`). */
export const DOWNLOAD_STATUS_TONE: Record<DownloadStatus, string> = {
  queued: '',
  downloading: 'info',
  verifying: 'info',
  verified: 'ok',
  unverified_checksum: 'warn',
  checksum_mismatch: 'bad',
  failed: 'bad',
  cancelled: '',
  interrupted: 'warn',
};

export const SIGNATURE_LABELS: Record<SignatureStatus, string> = {
  trusted: 'Подпись Authenticode действительна',
  unsigned: 'Файл не подписан (Authenticode)',
  invalid: 'Подпись Authenticode недействительна',
  unknown: 'Подпись не проверялась',
};

export function isActiveDownload(status: DownloadStatus): boolean {
  return status === 'queued' || status === 'downloading' || status === 'verifying';
}

export function isRetryableDownload(status: DownloadStatus): boolean {
  return (
    status === 'failed' ||
    status === 'cancelled' ||
    status === 'interrupted' ||
    status === 'checksum_mismatch'
  );
}

export function packageKindLabel(kind: string): string {
  return PACKAGE_KIND_LABELS[kind] ?? kind;
}

export function packageSourceLabel(pkg: PackageSpec): string {
  if (pkg.source.type === 'github_release') {
    const tag = pkg.source.tag?.trim();
    return `GitHub Releases · ${pkg.source.repo}${tag ? ` @ ${tag}` : ' · последний релиз'} · файл ${pkg.source.asset_name}`;
  }
  try {
    return `Официальная ссылка · ${new URL(pkg.source.url).host}`;
  } catch {
    return 'Официальная ссылка';
  }
}

/** Полный адрес источника (для подсказки при наведении). */
export function packageSourceTitle(pkg: PackageSpec): string {
  if (pkg.source.type === 'github_release') {
    const tag = pkg.source.tag?.trim();
    return `https://github.com/${pkg.source.repo}/releases/${tag ? `tag/${tag}` : 'latest'}`;
  }
  return pkg.source.url;
}

/** Прогресс загрузки в процентах (0–100). */
export function downloadPercent(task: DownloadTask): number {
  if (task.status === 'verified' || task.status === 'unverified_checksum') return 100;
  if (task.size_bytes && task.size_bytes > 0) {
    return Math.min(100, Math.max(0, Math.round((task.downloaded_bytes / task.size_bytes) * 100)));
  }
  return 0;
}

/** Короткая запись SHA-256 для интерфейса. */
export function formatHashShort(hash: string | null | undefined, length = 12): string {
  if (!hash) return '—';
  return hash.length > length ? `${hash.slice(0, length)}…` : hash;
}

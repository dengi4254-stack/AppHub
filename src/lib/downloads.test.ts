import { describe, expect, it } from 'vitest';
import {
  DOWNLOAD_STATUS_LABELS,
  DOWNLOAD_STATUS_TONE,
  SIGNATURE_LABELS,
  downloadPercent,
  formatHashShort,
  isActiveDownload,
  isRetryableDownload,
  packageKindLabel,
  packageSourceLabel,
  packageSourceTitle,
} from './downloads';
import type { DownloadStatus, DownloadTask, PackageSpec, SignatureStatus } from './types';

function task(overrides: Partial<DownloadTask> = {}): DownloadTask {
  return {
    id: 'dl-1',
    package_id: 'sample-portable',
    app_id: 'sample',
    title: 'Sample Portable ZIP',
    kind: 'portable_zip',
    version: '1.0.0',
    source_url: 'https://example.org/sample.zip',
    resolved_url: null,
    file_path: null,
    expected_sha256: null,
    actual_sha256: null,
    size_bytes: 1000,
    downloaded_bytes: 0,
    status: 'queued',
    error: null,
    signature_status: 'unknown',
    signature_detail: null,
    attempts: 1,
    created_at: '2026-12-27T10:00:00Z',
    updated_at: '2026-12-27T10:00:00Z',
    completed_at: null,
    ...overrides,
  };
}

function pkg(overrides: Partial<PackageSpec> = {}): PackageSpec {
  return {
    id: 'sample-portable',
    app_id: 'sample',
    title: 'Sample Portable ZIP',
    kind: 'portable_zip',
    architecture: 'x64',
    version: '1.0.0',
    source: {
      type: 'direct',
      url: 'https://downloads.example.org/sample/app-1.0.0.zip',
      hosts: ['downloads.example.org'],
    },
    size_bytes: 2048,
    sha256: 'a'.repeat(64),
    notes: '',
    ...overrides,
  };
}

describe('подписи статусов загрузки', () => {
  it('покрывают все статусы и тона', () => {
    const statuses: DownloadStatus[] = [
      'queued',
      'downloading',
      'verifying',
      'verified',
      'unverified_checksum',
      'checksum_mismatch',
      'failed',
      'cancelled',
      'interrupted',
    ];
    for (const status of statuses) {
      expect(DOWNLOAD_STATUS_LABELS[status]).toBeTruthy();
      expect(DOWNLOAD_STATUS_TONE[status]).toBeDefined();
    }
    expect(DOWNLOAD_STATUS_TONE.verified).toBe('ok');
    expect(DOWNLOAD_STATUS_TONE.checksum_mismatch).toBe('bad');
    expect(DOWNLOAD_STATUS_TONE.downloading).toBe('info');
  });

  it('различает активные и повторяемые статусы', () => {
    expect(isActiveDownload('queued')).toBe(true);
    expect(isActiveDownload('downloading')).toBe(true);
    expect(isActiveDownload('verifying')).toBe(true);
    expect(isActiveDownload('verified')).toBe(false);
    expect(isActiveDownload('failed')).toBe(false);

    for (const status of ['failed', 'cancelled', 'interrupted', 'checksum_mismatch'] as DownloadStatus[]) {
      expect(isRetryableDownload(status)).toBe(true);
    }
    expect(isRetryableDownload('verified')).toBe(false);
    expect(isRetryableDownload('downloading')).toBe(false);
  });

  it('подписи Authenticode заданы для всех статусов', () => {
    const statuses: SignatureStatus[] = ['trusted', 'unsigned', 'invalid', 'unknown'];
    for (const status of statuses) expect(SIGNATURE_LABELS[status]).toBeTruthy();
    expect(SIGNATURE_LABELS.unsigned).toContain('не подписан');
  });
});

describe('прогресс и хеши', () => {
  it('считает проценты и ограничивает диапазон', () => {
    expect(downloadPercent(task({ status: 'queued', downloaded_bytes: 0 }))).toBe(0);
    expect(downloadPercent(task({ status: 'downloading', downloaded_bytes: 450 }))).toBe(45);
    expect(downloadPercent(task({ status: 'downloading', downloaded_bytes: 5000 }))).toBe(100);
    expect(downloadPercent(task({ status: 'downloading', downloaded_bytes: 10, size_bytes: null }))).toBe(0);
    expect(downloadPercent(task({ status: 'verified', downloaded_bytes: 0 }))).toBe(100);
    expect(downloadPercent(task({ status: 'unverified_checksum', downloaded_bytes: 0 }))).toBe(100);
    expect(downloadPercent(task({ status: 'failed', downloaded_bytes: 450 }))).toBe(45);
  });

  it('сокращает SHA-256 для интерфейса', () => {
    expect(formatHashShort(null)).toBe('—');
    expect(formatHashShort('abcdef')).toBe('abcdef');
    expect(formatHashShort('a'.repeat(64))).toBe(`${'a'.repeat(12)}…`);
    expect(formatHashShort('a'.repeat(64), 8)).toBe(`${'a'.repeat(8)}…`);
  });
});

describe('подписи пакетов', () => {
  it('названия типов пакетов', () => {
    expect(packageKindLabel('portable_zip')).toBe('Portable ZIP');
    expect(packageKindLabel('portable_exe')).toBe('Portable EXE');
    expect(packageKindLabel('exe')).toBe('EXE-установщик');
    expect(packageKindLabel('msi')).toBe('MSI-установщик');
    expect(packageKindLabel('msix')).toBe('MSIX-пакет');
    expect(packageKindLabel('custom')).toBe('custom');
  });

  it('описание источника для прямой ссылки и GitHub Releases', () => {
    expect(packageSourceLabel(pkg())).toBe('Официальная ссылка · downloads.example.org');
    expect(packageSourceTitle(pkg())).toBe('https://downloads.example.org/sample/app-1.0.0.zip');

    const gh = pkg({
      source: {
        type: 'github_release',
        repo: 'owner/sample',
        tag: 'v1.2.3',
        asset_name: 'Sample-Setup-x64.exe',
      },
    });
    expect(packageSourceLabel(gh)).toBe(
      'GitHub Releases · owner/sample @ v1.2.3 · файл Sample-Setup-x64.exe',
    );
    expect(packageSourceTitle(gh)).toBe('https://github.com/owner/sample/releases/tag/v1.2.3');

    const latest = pkg({
      source: { type: 'github_release', repo: 'owner/sample', tag: null, asset_name: 'App.exe' },
    });
    expect(packageSourceLabel(latest)).toContain('последний релиз');
    expect(packageSourceTitle(latest)).toBe('https://github.com/owner/sample/releases/latest');
  });
});

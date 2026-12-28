import { describe, expect, it } from 'vitest';
import {
  INSTALL_KIND_LABELS,
  INSTALL_STATUS_LABELS,
  INSTALL_STATUS_TONE,
  installKindLabel,
  installedLocationLabel,
  installedStatusLabel,
  isActiveInstall,
  isPortableKind,
  isSupportedInstallKind,
  isTerminalInstall,
  pluralRu,
} from './installs';
import type { InstallStatus, InstalledApp } from './types';

function installed(overrides: Partial<InstalledApp> = {}): InstalledApp {
  return {
    id: 'inst-1:portable',
    app_id: 'sample',
    package_id: 'sample-portable',
    install_id: 'inst-1',
    title: 'Sample',
    version: '1.0.0',
    kind: 'portable_zip',
    install_dir: 'C:\\Users\\User\\AppData\\Local\\AppHub\\apps\\sample\\sample-portable',
    executable_path: 'C:\\Users\\User\\AppData\\Local\\AppHub\\apps\\sample\\sample-portable\\App.exe',
    uninstall_kind: 'portable_dir',
    registry_key: null,
    uninstall_string: null,
    publisher: null,
    size_bytes: 1024,
    installed_at: '2026-12-27T10:00:00Z',
    status: 'installed',
    ...overrides,
  };
}

describe('подписи установки', () => {
  it('покрывают все статусы и тона', () => {
    const statuses: InstallStatus[] = [
      'planned',
      'extracting',
      'launching',
      'completed',
      'completed_unverified',
      'failed',
      'cancelled',
    ];
    for (const status of statuses) {
      expect(INSTALL_STATUS_LABELS[status]).toBeTruthy();
      expect(INSTALL_STATUS_TONE[status]).toBeDefined();
    }
    expect(INSTALL_STATUS_TONE.completed).toBe('ok');
    expect(INSTALL_STATUS_TONE.completed_unverified).toBe('warn');
    expect(INSTALL_STATUS_TONE.failed).toBe('bad');
    expect(INSTALL_STATUS_LABELS.completed_unverified).toContain('не подтверждено');
  });

  it('различает активные и терминальные статусы', () => {
    expect(isActiveInstall('extracting')).toBe(true);
    expect(isActiveInstall('launching')).toBe(true);
    expect(isActiveInstall('planned')).toBe(false);
    expect(isActiveInstall('completed')).toBe(false);

    for (const status of ['completed', 'completed_unverified', 'failed', 'cancelled'] as InstallStatus[]) {
      expect(isTerminalInstall(status)).toBe(true);
    }
    expect(isTerminalInstall('planned')).toBe(false);
    expect(isTerminalInstall('extracting')).toBe(false);
    expect(isTerminalInstall('launching')).toBe(false);
  });

  it('поддерживаемые типы пакетов для установки', () => {
    expect(Object.keys(INSTALL_KIND_LABELS)).toEqual(['portable_zip', 'portable_exe', 'exe', 'msi']);
    expect(isSupportedInstallKind('portable_zip')).toBe(true);
    expect(isSupportedInstallKind('portable_exe')).toBe(true);
    expect(isPortableKind('portable_zip')).toBe(true);
    expect(isPortableKind('portable_exe')).toBe(true);
    expect(isPortableKind('exe')).toBe(false);
    expect(installKindLabel('portable_exe')).toBe('Portable EXE');
    expect(isSupportedInstallKind('exe')).toBe(true);
    expect(isSupportedInstallKind('msi')).toBe(true);
    expect(isSupportedInstallKind('msix')).toBe(false);
    expect(isSupportedInstallKind('msixbundle')).toBe(false);
    expect(installKindLabel('exe')).toBe('EXE-установщик');
    expect(installKindLabel('unknown_kind')).toBe('unknown_kind');
  });
});

describe('записи установленного', () => {
  it('подписи состояния', () => {
    expect(installedStatusLabel('installed')).toBe('Установлено');
    expect(installedStatusLabel('missing')).toBe('Папка не найдена');
    expect(installedStatusLabel('другое')).toBe('другое');
  });

  it('склоняет числительные для счётчиков', () => {
    expect(pluralRu(1, 'программа', 'программы', 'программ')).toBe('программа');
    expect(pluralRu(2, 'программа', 'программы', 'программ')).toBe('программы');
    expect(pluralRu(4, 'программа', 'программы', 'программ')).toBe('программы');
    expect(pluralRu(5, 'программа', 'программы', 'программ')).toBe('программ');
    expect(pluralRu(11, 'программа', 'программы', 'программ')).toBe('программ');
    expect(pluralRu(12, 'программа', 'программы', 'программ')).toBe('программ');
    expect(pluralRu(21, 'программа', 'программы', 'программ')).toBe('программа');
    expect(pluralRu(22, 'программа', 'программы', 'программ')).toBe('программы');
    expect(pluralRu(0, 'программа', 'программы', 'программ')).toBe('программ');
  });

  it('расположение Portable и внешней программы', () => {
    expect(installedLocationLabel(installed())).toContain('AppHub\\apps\\sample');
    expect(installedLocationLabel(installed({ install_dir: null }))).toBe('папка установки не записана');
    expect(
      installedLocationLabel(
        installed({
          uninstall_kind: 'external',
          install_dir: 'C:\\Program Files\\Sample',
        }),
      ),
    ).toBe('C:\\Program Files\\Sample');
    expect(
      installedLocationLabel(
        installed({
          uninstall_kind: 'external',
          install_dir: null,
          registry_key: 'HKLM\\64\\SOFTWARE\\Sample',
        }),
      ),
    ).toBe('HKLM\\64\\SOFTWARE\\Sample');
    expect(
      installedLocationLabel(
        installed({ uninstall_kind: 'external', install_dir: null, registry_key: null }),
      ),
    ).toBe('запись реестра Windows');
  });
});

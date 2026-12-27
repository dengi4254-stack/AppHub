import { describe, expect, it } from 'vitest';
import { compareVersions, parseVersion, UPDATE_STATUS_LABELS, UPDATE_STATUS_TONE } from './updates';
import type { UpdateStatus } from './types';

describe('сравнение версий', () => {
  it('сравнивает числовые версии, pre-release и build-метаданные', () => {
    expect(compareVersions('1.2.3', '1.2.2')).toBe(1);
    expect(compareVersions('1.2.10', '1.2.9')).toBe(1);
    expect(compareVersions('v2.0.0', '1.9.9')).toBe(1);
    expect(compareVersions('1.2', '1.2.0')).toBe(0);
    expect(compareVersions('1.2.3+build.5', '1.2.3+other')).toBe(0);
    expect(compareVersions('1.2.3', '1.2.3-beta')).toBe(1);
    expect(compareVersions('1.2.3-beta', '1.2.3-alpha')).toBe(1);
    expect(compareVersions('1.2.3-beta.2', '1.2.3-beta.10')).toBe(-1);
    expect(compareVersions('1.2.3-beta.1', '1.2.3-beta')).toBe(1);
    expect(compareVersions('0.0.0-preview', '0.0.0-alpha')).toBe(1);
    expect(compareVersions('1.2.3.4', '1.2.3.3')).toBe(1);
  });

  it('не угадывает при неоднозначных строках', () => {
    for (const [a, b] of [
      ['latest', '1.0.0'],
      ['1.0.0', 'nightly'],
      ['', '1.0.0'],
      ['1.2.3.4.5', '1.0.0'],
      ['1.2.x', '1.2.3'],
      ['1.2.3-', '1.2.3'],
      ['1.2.3+', '1.2.3'],
      ['1.2.3-beta+bad build', '1.2.3'],
    ]) {
      expect(compareVersions(a, b), `${a} vs ${b}`).toBeNull();
    }
    expect(parseVersion('v1.2.3-rc.1+meta')).toEqual({ core: [1, 2, 3, 0], pre: ['rc', '1'] });
  });

  it('подписи статусов обновлений заданы для всех значений', () => {
    const statuses: UpdateStatus[] = [
      'update_available',
      'up_to_date',
      'installed_newer',
      'unknown',
      'no_package',
      'blocked',
    ];
    for (const status of statuses) {
      expect(UPDATE_STATUS_LABELS[status]).toBeTruthy();
      expect(UPDATE_STATUS_TONE[status]).toBeDefined();
    }
    expect(UPDATE_STATUS_TONE.update_available).toBe('ok');
    expect(UPDATE_STATUS_TONE.blocked).toBe('bad');
  });
});

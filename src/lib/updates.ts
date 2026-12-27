// Проверка обновлений: подписи статусов и детерминированное сравнение версий
// (то же правило, что в Rust-модуле `updates.rs`).

import type { UpdateStatus } from './types';

export const UPDATE_STATUS_LABELS: Record<UpdateStatus, string> = {
  update_available: 'Доступно обновление',
  up_to_date: 'Актуальная версия',
  installed_newer: 'Установлена более новая версия',
  unknown: 'Не удалось сравнить',
  no_package: 'Нет пакета в индексе',
  blocked: 'Обновление заблокировано',
};

export const UPDATE_STATUS_TONE: Record<UpdateStatus, string> = {
  update_available: 'ok',
  up_to_date: '',
  installed_newer: 'info',
  unknown: 'warn',
  no_package: 'plain',
  blocked: 'bad',
};

interface VersionKey {
  core: [number, number, number, number];
  pre: string[];
}

export function parseVersion(input: string): VersionKey | null {
  let text = input.trim();
  if (!text || [...text].length > 80) return null;
  if (text.startsWith('v') || text.startsWith('V')) text = text.slice(1);
  if (!text) return null;
  const plus = text.indexOf('+');
  let main = text;
  if (plus >= 0) {
    const build = text.slice(plus + 1);
    if (!build || !/^[A-Za-z0-9.-]+$/.test(build)) return null;
    main = text.slice(0, plus);
  }
  const dash = main.indexOf('-');
  const coreText = dash >= 0 ? main.slice(0, dash) : main;
  const preText = dash >= 0 ? main.slice(dash + 1) : null;
  if (!coreText) return null;
  const segments = coreText.split('.');
  if (segments.length === 0 || segments.length > 4) return null;
  const core: [number, number, number, number] = [0, 0, 0, 0];
  for (let i = 0; i < segments.length; i += 1) {
    const segment = segments[i];
    if (!/^\d{1,18}$/.test(segment)) return null;
    const value = Number(segment);
    if (!Number.isSafeInteger(value)) return null;
    core[i] = value;
  }
  let pre: string[] = [];
  if (preText !== null) {
    if (!preText) return null;
    const ids = preText.split('.');
    for (const id of ids) {
      if (!id || !/^[A-Za-z0-9-]+$/.test(id)) return null;
    }
    pre = ids;
  }
  return { core, pre };
}

function comparePrerelease(left: string[], right: string[]): number {
  if (left.length === 0 && right.length === 0) return 0;
  if (left.length === 0) return 1;
  if (right.length === 0) return -1;
  const length = Math.min(left.length, right.length);
  for (let i = 0; i < length; i += 1) {
    const a = left[i];
    const b = right[i];
    const aNum = /^\d+$/.test(a);
    const bNum = /^\d+$/.test(b);
    let result = 0;
    if (aNum && bNum) {
      result = a.length - b.length || (a < b ? -1 : a > b ? 1 : 0);
    } else if (aNum !== bNum) {
      result = aNum ? -1 : 1;
    } else {
      result = a < b ? -1 : a > b ? 1 : 0;
    }
    if (result !== 0) return result < 0 ? -1 : 1;
  }
  return left.length === right.length ? 0 : left.length < right.length ? -1 : 1;
}

/** Сравнивает версии; `null` — хотя бы одна строка не распознана надёжно. */
export function compareVersions(left: string, right: string): -1 | 0 | 1 | null {
  const a = parseVersion(left);
  const b = parseVersion(right);
  if (!a || !b) return null;
  for (let i = 0; i < 4; i += 1) {
    if (a.core[i] !== b.core[i]) return a.core[i] < b.core[i] ? -1 : 1;
  }
  return comparePrerelease(a.pre, b.pre) as -1 | 0 | 1;
}

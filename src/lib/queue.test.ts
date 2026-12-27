import { describe, expect, it } from 'vitest';
import {
  isActiveQueueStatus,
  isTerminalQueueStatus,
  QUEUE_ACTION_LABELS,
  QUEUE_STATUS_LABELS,
  QUEUE_STATUS_TONE,
} from './queue';
import type { QueueAction, QueueStatus } from './types';

describe('подписи очереди', () => {
  it('задают подписи и тона для всех статусов', () => {
    const statuses: QueueStatus[] = [
      'pending',
      'downloading',
      'installing',
      'completed',
      'unverified',
      'failed',
      'skipped',
      'cancelled',
    ];
    for (const status of statuses) {
      expect(QUEUE_STATUS_LABELS[status]).toBeTruthy();
      expect(QUEUE_STATUS_TONE[status]).toBeDefined();
    }
    expect(QUEUE_STATUS_LABELS.unverified).toContain('не подтверждено');
    expect(QUEUE_STATUS_TONE.completed).toBe('ok');
    expect(QUEUE_STATUS_TONE.failed).toBe('bad');
  });

  it('различает активные и завершённые статусы', () => {
    expect(isActiveQueueStatus('downloading')).toBe(true);
    expect(isActiveQueueStatus('installing')).toBe(true);
    expect(isActiveQueueStatus('pending')).toBe(false);
    expect(isTerminalQueueStatus('completed')).toBe(true);
    expect(isTerminalQueueStatus('unverified')).toBe(true);
    expect(isTerminalQueueStatus('failed')).toBe(true);
    expect(isTerminalQueueStatus('skipped')).toBe(true);
    expect(isTerminalQueueStatus('cancelled')).toBe(true);
    expect(isTerminalQueueStatus('pending')).toBe(false);
    expect(isTerminalQueueStatus('installing')).toBe(false);
  });

  it('подписи действий установки и обновления', () => {
    const actions: QueueAction[] = ['install', 'update'];
    for (const action of actions) expect(QUEUE_ACTION_LABELS[action]).toBeTruthy();
    expect(QUEUE_ACTION_LABELS.update).toBe('Обновление');
  });
});

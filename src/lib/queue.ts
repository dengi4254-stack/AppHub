// Подписи и вспомогательные функции очереди установки/обновления (Этап 5).

import type { QueueAction, QueueStatus } from './types';

export const QUEUE_ACTION_LABELS: Record<QueueAction, string> = {
  install: 'Установка',
  update: 'Обновление',
};

export const QUEUE_STATUS_LABELS: Record<QueueStatus, string> = {
  pending: 'Ожидает подтверждения',
  downloading: 'Загрузка…',
  installing: 'Выполняется…',
  completed: 'Готово',
  unverified: 'Завершено, но не подтверждено',
  failed: 'Ошибка',
  skipped: 'Пропущено',
  cancelled: 'Отменено',
};

export const QUEUE_STATUS_TONE: Record<QueueStatus, string> = {
  pending: 'warn',
  downloading: 'info',
  installing: 'info',
  completed: 'ok',
  unverified: 'warn',
  failed: 'bad',
  skipped: 'plain',
  cancelled: '',
};

export function isActiveQueueStatus(status: QueueStatus): boolean {
  return status === 'downloading' || status === 'installing';
}

export function isTerminalQueueStatus(status: QueueStatus): boolean {
  return (
    status === 'completed' ||
    status === 'unverified' ||
    status === 'failed' ||
    status === 'skipped' ||
    status === 'cancelled'
  );
}

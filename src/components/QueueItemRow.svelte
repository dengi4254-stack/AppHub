<script lang="ts">
  import Icon from './Icon.svelte';
  import { formatBytesRu, reviewFlagLabel } from '../lib/catalog';
  import { packageKindLabel } from '../lib/downloads';
  import { isPortableKind } from '../lib/installs';
  import { isActiveQueueStatus, QUEUE_ACTION_LABELS, QUEUE_STATUS_LABELS, QUEUE_STATUS_TONE } from '../lib/queue';
  import type { DownloadTask, QueueItemView } from '../lib/types';

  let {
    view,
    index,
    download = null,
    busy = false,
    onRemove,
  }: {
    view: QueueItemView;
    index: number;
    download?: DownloadTask | null;
    busy?: boolean;
    onRemove?: (id: string) => void;
  } = $props();

  const active = $derived(isActiveQueueStatus(view.status));
  const tone = $derived(QUEUE_STATUS_TONE[view.status]);
  const actionTone = $derived(view.action === 'update' ? 'violet' : 'plain');
  const downloadLine = $derived.by(() => {
    if (!download) return null;
    if (download.status === 'queued') return 'Загрузка в очереди…';
    if (download.status === 'downloading') {
      const percent =
        download.size_bytes && download.size_bytes > 0
          ? Math.min(100, Math.round((download.downloaded_bytes / download.size_bytes) * 100))
          : null;
      return `Загрузка: ${percent !== null ? `${percent}% · ` : ''}${formatBytesRu(download.downloaded_bytes)}${
        download.size_bytes ? ` из ${formatBytesRu(download.size_bytes)}` : ''
      }`;
    }
    if (download.status === 'verifying') return 'Проверка SHA-256 и подписи…';
    if (download.status === 'verified') return 'Файл скачан, SHA-256 подтверждён';
    if (download.status === 'unverified_checksum') return 'Файл скачан, SHA-256 не опубликован';
    return null;
  });
</script>

<div class={`q-row ${view.status === 'pending' ? 'pending' : ''}`}>
  <span class="q-num">{index + 1}</span>
  <div class="q-main">
    <div class="q-name">
      <a href={`#card/${view.app_id}`}><b>{view.title}</b></a>
      <span class={`tag ${actionTone}`}>{QUEUE_ACTION_LABELS[view.action]}</span>
      <span class="tag plain">{packageKindLabel(view.kind)}</span>
      {#if view.action === 'update' && view.installed_version}
        <span class="tag plain">версия {view.installed_version} → {view.version}</span>
      {:else}
        <span class="tag plain">версия {view.version}</span>
      {/if}
      <span class={`tag ${tone}`}>{QUEUE_STATUS_LABELS[view.status]}</span>
    </div>

    {#if active || view.note}
      <div class="q-line">
        {#if active}<span class="spinner-sm" aria-hidden="true"></span>{/if}
        <span>{view.note ?? (view.status === 'downloading' ? 'Загрузка пакета…' : 'Выполняется установка…')}</span>
      </div>
    {/if}

    {#if downloadLine}
      <div class="q-line"><span>{downloadLine}</span></div>
    {/if}

    {#if view.blocking_reason && view.status === 'pending'}
      <div class="q-err" role="alert">Нельзя запустить: {view.blocking_reason}</div>
    {/if}
    {#if view.error}
      <div class="q-err" role="alert">{view.error}</div>
    {/if}
    {#if view.result && !view.error}
      <div class={`q-result ${view.status === 'unverified' ? 'warn' : ''}`}>{view.result}</div>
    {/if}

    {#if view.release_notes && view.status === 'pending'}
      <div class="q-notes">
        <b>Заметки к версии</b>
        <span>{view.release_notes}</span>
      </div>
    {/if}

    {#if view.warnings.length > 0 && (view.status === 'pending' || view.status === 'unverified')}
      <div class="q-warnings">
        {#each view.warnings as warning (warning)}
          <div class="q-warning"><Icon name="alert" class="ic-sm" /><span>{warning}</span></div>
        {/each}
      </div>
    {/if}

    <div class="q-meta">
      {#if view.planned_location}
        <span class="tag plain" title={view.planned_location}>
          Место: {isPortableKind(view.kind) ? view.planned_location : 'выбирает установщик (обычно Program Files)'}
        </span>
      {/if}
      {#if view.size_bytes}
        <span class="tag plain">объём: {formatBytesRu(view.size_bytes)}</span>
      {/if}
      {#if view.config_backup_paths.length > 0 && view.action === 'update'}
        <span class="tag plain">конфигурация для копии: {view.config_backup_paths.join(', ')}</span>
      {/if}
      {#if view.special_flags.length > 0}
        <span class="tag warn">отдельное подтверждение: {view.special_flags.map(reviewFlagLabel).join('; ')}</span>
      {/if}
      {#if view.license_warning}
        <span class="tag warn">лицензия: проверьте</span>
      {/if}
      {#if view.download_task_id}
        <span class="tag plain" title={view.download_task_id}>
          загрузка: {view.download_task_id.length > 18 ? `${view.download_task_id.slice(0, 18)}…` : view.download_task_id}
        </span>
      {/if}
      {#if view.install_id}
        <span class="tag plain" title={view.install_id}>
          операция: {view.install_id.length > 18 ? `${view.install_id.slice(0, 18)}…` : view.install_id}
        </span>
      {/if}
    </div>
    {#if view.package_title && view.package_title !== view.title}
      <div class="q-sub">Пакет: {view.package_title}</div>
    {/if}
  </div>

  <div class="q-actions">
    {#if onRemove}
      <button
        class="btn danger sm"
        type="button"
        disabled={busy || active}
        title={active
          ? 'Пункт выполняется — дождитесь завершения'
          : 'Убрать пункт из очереди (файлы и установленные программы не изменяются)'}
        onclick={() => onRemove?.(view.id)}
      >
        <Icon name="trash" class="ic-sm" /> Убрать
      </button>
    {/if}
  </div>
</div>

<style>
  .q-row {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 13px 16px;
    border-bottom: 1px solid var(--line-2);
  }

  .q-row:last-child {
    border-bottom: 0;
  }

  .q-num {
    width: 24px;
    height: 24px;
    flex: 0 0 24px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    background: var(--panel-3);
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 700;
    margin-top: 2px;
  }

  .q-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .q-name {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 8px;
  }

  .q-name a:hover b {
    color: var(--accent-ink);
  }

  .q-name b {
    font-size: 14px;
    font-weight: 650;
  }

  .q-line {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12.2px;
    color: var(--muted);
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .q-err {
    font-size: 12.2px;
    color: var(--rose-ink);
    background: var(--rose-bg);
    border: 1px solid var(--rose-border);
    border-radius: 9px;
    padding: 6px 9px;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .q-result {
    font-size: 12.2px;
    color: var(--ink-2);
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .q-result.warn {
    color: var(--amber-ink);
    background: var(--amber-bg);
    border: 1px solid var(--amber-border);
    border-radius: 9px;
    padding: 6px 9px;
  }

  .q-notes {
    background: var(--panel-2);
    border: 1px solid var(--line);
    border-radius: 9px;
    padding: 6px 9px;
    font-size: 12px;
    line-height: 1.5;
    color: var(--ink-2);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .q-notes b {
    display: block;
    font-size: 11.4px;
    color: var(--muted);
    margin-bottom: 1px;
  }

  .q-warnings {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .q-warning {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    font-size: 11.9px;
    line-height: 1.45;
    color: var(--ink-2);
    background: var(--panel-2);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 5px 8px;
  }

  .q-warning :global(.ic) {
    flex: 0 0 auto;
    margin-top: 2px;
    color: var(--amber);
  }

  .q-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-top: 1px;
  }

  .q-sub {
    font-size: 11.5px;
    color: var(--muted);
  }

  .q-actions {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 7px;
    flex: 0 0 auto;
  }

  .spinner-sm {
    width: 13px;
    height: 13px;
    flex: 0 0 13px;
    border-radius: 50%;
    border: 2px solid var(--line);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }

  @media (max-width: 760px) {
    .q-row {
      flex-wrap: wrap;
    }

    .q-actions {
      flex-direction: row;
      align-items: center;
      width: 100%;
      padding-left: 36px;
    }
  }
</style>

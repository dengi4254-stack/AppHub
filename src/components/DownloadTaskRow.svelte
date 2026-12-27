<script lang="ts">
  import Icon from './Icon.svelte';
  import { app } from '../lib/appState.svelte';
  import { formatBytesRu, formatDateTime } from '../lib/catalog';
  import {
    DOWNLOAD_STATUS_LABELS,
    DOWNLOAD_STATUS_TONE,
    SIGNATURE_LABELS,
    downloadPercent,
    formatHashShort,
    isActiveDownload,
    isRetryableDownload,
    packageKindLabel,
  } from '../lib/downloads';
  import type { DownloadTask } from '../lib/types';

  let { task }: { task: DownloadTask } = $props();

  let busy = $state(false);
  let actionError = $state('');

  const percent = $derived(downloadPercent(task));
  const active = $derived(isActiveDownload(task.status));
  const retryable = $derived(isRetryableDownload(task.status));
  const showProgress = $derived(
    task.status === 'downloading' ||
      task.status === 'verifying' ||
      task.status === 'queued' ||
      task.status === 'verified' ||
      task.status === 'unverified_checksum',
  );
  const showSignature = $derived(
    task.signature_status !== 'unknown' ||
      (task.status !== 'queued' &&
        task.status !== 'downloading' &&
        task.status !== 'verifying' &&
        task.status !== 'cancelled' &&
        task.status !== 'interrupted' &&
        task.status !== 'failed' &&
        task.status !== 'checksum_mismatch'),
  );

  async function run(action: () => Promise<void>): Promise<void> {
    if (busy) return;
    busy = true;
    actionError = '';
    try {
      await action();
    } catch (error) {
      actionError = error instanceof Error ? error.message : String(error);
    } finally {
      busy = false;
    }
  }
</script>

<div class={`dl ${active ? 'active' : ''}`}>
  <div class="dl-head">
    <div class="dl-title">
      <b>{task.title}</b>
      <span class="tag plain">{packageKindLabel(task.kind)}</span>
      <span class={`tag ${DOWNLOAD_STATUS_TONE[task.status]}`}>
        {DOWNLOAD_STATUS_LABELS[task.status]}
      </span>
    </div>
    <div class="dl-actions">
      {#if active}
        <button
          class="btn ghost sm"
          type="button"
          disabled={busy}
          onclick={() => run(() => app.cancelDownload(task.id))}
        >
          Отменить
        </button>
      {:else if retryable}
        <button
          class="btn ghost sm"
          type="button"
          disabled={busy}
          onclick={() => run(() => app.retryDownload(task.id))}
        >
          <Icon name="refresh" class="ic-sm" /> Повторить
        </button>
      {/if}
    </div>
  </div>

  {#if showProgress}
    <div
      class="dl-progress"
      role="progressbar"
      aria-valuemin="0"
      aria-valuemax="100"
      aria-valuenow={percent}
      aria-label={`Загрузка «${task.title}»: ${percent}%`}
    >
      <i class={task.status === 'verifying' ? 'verifying' : ''} style={`width:${percent}%`}></i>
    </div>
  {/if}

  <div class="dl-meta">
    <span>
      {formatBytesRu(task.downloaded_bytes)}{task.size_bytes
        ? ` из ${formatBytesRu(task.size_bytes)}`
        : ''}{task.status === 'downloading'
        ? ` · ${percent}%`
        : ''}
    </span>
    <span>Попытка: {task.attempts}</span>
    <span>Начата: {formatDateTime(task.created_at)}</span>
    {#if task.expected_sha256}
      <span title={task.expected_sha256}>SHA-256 (ожидается): {formatHashShort(task.expected_sha256)}</span>
    {/if}
    {#if task.actual_sha256}
      <span title={task.actual_sha256}>SHA-256 (факт): {formatHashShort(task.actual_sha256)}</span>
    {/if}
  </div>

  {#if showSignature}
    <div class="dl-sig">
      Подпись: {SIGNATURE_LABELS[task.signature_status]}{task.signature_detail
        ? ` · ${task.signature_detail}`
        : ''}
    </div>
  {/if}

  {#if task.error}
    <div class="dl-error" role="alert">{task.error}</div>
  {/if}

  {#if task.file_path && (task.status === 'verified' || task.status === 'unverified_checksum')}
    <div class="dl-path">Файл: <code class="code">{task.file_path}</code></div>
  {:else if task.file_path && task.status === 'checksum_mismatch'}
    <div class="dl-path">
      Карантин: <code class="code">{task.file_path}</code> — файл нельзя использовать.
    </div>
  {/if}

  {#if actionError}
    <div class="dl-error" role="alert">{actionError}</div>
  {/if}
</div>

<style>
  .dl {
    border: 1px solid var(--line);
    background: var(--panel-2);
    border-radius: 12px;
    padding: 11px 13px;
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-width: 0;
  }

  .dl.active {
    border-color: var(--accent-border);
  }

  .dl-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .dl-title {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 8px;
    min-width: 0;
  }

  .dl-title b {
    font-size: 13.4px;
    font-weight: 650;
  }

  .dl-actions {
    flex: 0 0 auto;
    display: flex;
    gap: 6px;
  }

  .dl-progress {
    height: 6px;
    border-radius: 99px;
    background: var(--panel-3);
    overflow: hidden;
  }

  .dl-progress i {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: linear-gradient(90deg, var(--accent-solid), #38bdf8);
    transition: width 0.2s ease;
  }

  .dl-progress i.verifying {
    background: linear-gradient(90deg, var(--accent-solid), #38bdf8, var(--accent-solid));
    background-size: 200% 100%;
    animation: dl-shimmer 1.1s linear infinite;
  }

  @keyframes dl-shimmer {
    from {
      background-position: 0% 0;
    }
    to {
      background-position: -200% 0;
    }
  }

  .dl-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    font-size: 11.6px;
    color: var(--muted);
  }

  .dl-sig {
    font-size: 11.8px;
    color: var(--ink-2);
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .dl-error {
    font-size: 12.2px;
    color: var(--rose-ink);
    background: var(--rose-bg);
    border: 1px solid var(--rose-border);
    border-radius: 9px;
    padding: 6px 9px;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .dl-path {
    font-size: 11.6px;
    color: var(--muted);
    overflow-wrap: anywhere;
    line-height: 1.5;
  }
</style>

<script lang="ts">
  import { formatDateTime } from '../lib/catalog';
  import {
    INSTALL_STATUS_LABELS,
    INSTALL_STATUS_TONE,
    installKindLabel,
    isActiveInstall,
  } from '../lib/installs';
  import type { InstallTask } from '../lib/types';

  let { task }: { task: InstallTask } = $props();

  const tone = $derived(INSTALL_STATUS_TONE[task.status]);
  const active = $derived(isActiveInstall(task.status));
</script>

<div class={`inst ${active ? 'active' : ''}`}>
  <div class="inst-head">
    <div class="inst-title">
      <b>{task.title}</b>
      <span class="tag plain">{installKindLabel(task.kind)}</span>
      <span class="tag plain">версия {task.version}</span>
      <span class={`tag ${tone}`}>{INSTALL_STATUS_LABELS[task.status]}</span>
    </div>
    {#if active}
      <span class="spinner-sm" aria-hidden="true"></span>
    {/if}
  </div>

  {#if active}
    <div class="inst-line">
      {#if task.status === 'extracting'}
        {task.kind === 'portable_exe' ? 'Копирование Portable EXE в' : 'Распаковка Portable ZIP в'}
        <code class="code">{task.target_dir ?? '—'}</code>…
      {:else}
        Ожидается завершение установщика в его окне{task.kind === 'msi' ? ' (msiexec.exe /i)' : ''}… App
        Hub не подавляет окна и UAC.
      {/if}
    </div>
  {/if}

  {#if task.result && !active}
    <div class={`inst-result ${task.status === 'completed_unverified' ? 'warn' : ''}`}>
      {task.result}
    </div>
  {/if}

  {#if task.error}
    <div class="inst-error" role="alert">{task.error}</div>
  {/if}

  {#if task.detected.length > 0}
    <div class="inst-line">
      Обнаружено в реестре: {task.detected
        .slice(0, 4)
        .map((entry) => entry.name)
        .join('; ')}{task.detected.length > 4 ? ` и ещё ${task.detected.length - 4}` : ''}
    </div>
  {/if}

  {#if task.executable_path && task.status === 'completed'}
    <div class="inst-line">Файл запуска: <code class="code">{task.executable_path}</code></div>
  {/if}

  <div class="inst-meta">
    <span>Создано: {formatDateTime(task.created_at)}</span>
    <span>{task.checksum_verified ? 'SHA-256 подтверждён' : 'SHA-256 не подтверждён'}</span>
    {#if task.installer_exit_code !== null}
      <span>Код установщика: {task.installer_exit_code}</span>
    {/if}
    {#if task.finished_at}
      <span>Завершено: {formatDateTime(task.finished_at)}</span>
    {/if}
  </div>
</div>

<style>
  .inst {
    border: 1px solid var(--line);
    background: var(--panel-2);
    border-radius: 12px;
    padding: 11px 13px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .inst.active {
    border-color: var(--accent-border);
  }

  .inst-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
  }

  .inst-title {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 8px;
    min-width: 0;
  }

  .inst-title b {
    font-size: 13.4px;
    font-weight: 650;
  }

  .inst-line {
    font-size: 11.9px;
    color: var(--muted);
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .inst-result {
    font-size: 12.3px;
    color: var(--ink-2);
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .inst-result.warn {
    color: var(--amber-ink);
    background: var(--amber-bg);
    border: 1px solid var(--amber-border);
    border-radius: 9px;
    padding: 6px 9px;
  }

  .inst-error {
    font-size: 12.2px;
    color: var(--rose-ink);
    background: var(--rose-bg);
    border: 1px solid var(--rose-border);
    border-radius: 9px;
    padding: 6px 9px;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .inst-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    font-size: 11.5px;
    color: var(--muted);
  }

  .spinner-sm {
    width: 16px;
    height: 16px;
    flex: 0 0 16px;
    border-radius: 50%;
    border: 2px solid var(--line);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }
</style>

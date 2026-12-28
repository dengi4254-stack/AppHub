<script lang="ts">
  import DownloadTaskRow from './DownloadTaskRow.svelte';
  import Icon from './Icon.svelte';
  import InstallPlanPanel from './InstallPlanPanel.svelte';
  import InstallTaskRow from './InstallTaskRow.svelte';
  import { app } from '../lib/appState.svelte';
  import { formatBytesRu } from '../lib/catalog';
  import {
    formatHashShort,
    packageKindLabel,
    packageSourceLabel,
    packageSourceTitle,
  } from '../lib/downloads';
  import { isActiveInstall, isSupportedInstallKind, isTerminalInstall } from '../lib/installs';
  import type { PackageSpec } from '../lib/types';

  let { pkg, appName = '' }: { pkg: PackageSpec; appName?: string } = $props();

  let busy = $state(false);
  let actionError = $state('');
  let installBusy = $state(false);
  let installError = $state('');
  let queueBusy = $state(false);
  let queueError = $state('');
  let queueNote = $state('');

  const latest = $derived(app.latestDownloadForPackage(pkg.id));
  const latestInstall = $derived(app.latestInstallForPackage(pkg.id));
  const isPreview = $derived(pkg.id.startsWith('preview-'));
  const downloadReady = $derived(
    latest !== null && (latest.status === 'verified' || latest.status === 'unverified_checksum'),
  );
  const installSupported = $derived(isSupportedInstallKind(pkg.kind));

  async function start(): Promise<void> {
    if (busy) return;
    busy = true;
    actionError = '';
    try {
      await app.startDownload(pkg.id);
    } catch (error) {
      actionError = error instanceof Error ? error.message : String(error);
    } finally {
      busy = false;
    }
  }

  async function enqueue(): Promise<void> {
    if (queueBusy) return;
    queueBusy = true;
    queueError = '';
    queueNote = '';
    try {
      const state = await app.addToQueue(pkg.id, null);
      const item = state.items.find((entry) => entry.package_id === pkg.id);
      queueNote =
        item?.action === 'update'
          ? 'Пакет добавлен в очередь как обновление установленной версии.'
          : 'Пакет добавлен в очередь установки.';
    } catch (error) {
      queueError = error instanceof Error ? error.message : String(error);
    } finally {
      queueBusy = false;
    }
  }

  async function prepare(): Promise<void> {
    if (installBusy) return;
    installBusy = true;
    installError = '';
    try {
      await app.prepareInstall(pkg.id, latest?.id ?? null);
    } catch (error) {
      installError = error instanceof Error ? error.message : String(error);
    } finally {
      installBusy = false;
    }
  }
</script>

<div class={`pkg ${isPreview ? 'preview' : ''}`}>
  <div class="pkg-head">
    <b>{pkg.title}</b>
    {#if isPreview}
      <span class="tag warn">тестовый пакет · только предпросмотр</span>
    {/if}
  </div>

  <div class="pkg-tags">
    <span class="tag">{packageKindLabel(pkg.kind)}</span>
    <span class="tag plain">архитектура {pkg.architecture}</span>
    <span class="tag plain">версия {pkg.version}</span>
    {#if pkg.size_bytes}
      <span class="tag plain">{formatBytesRu(pkg.size_bytes)}</span>
    {/if}
    {#if pkg.sha256}
      <span class="tag ok" title={pkg.sha256}>SHA-256 опубликован · {formatHashShort(pkg.sha256, 8)}</span>
    {:else}
      <span class="tag warn">SHA-256 не опубликован</span>
    {/if}
    {#if pkg.executable}
      <span class="tag plain">запуск: {pkg.executable}</span>
    {/if}
  </div>

  <dl class="kv pkg-kv">
    <dt>Источник</dt>
    <dd title={packageSourceTitle(pkg)}>{packageSourceLabel(pkg)}</dd>
    {#if pkg.notes}
      <dt>Примечание</dt>
      <dd>{pkg.notes}</dd>
    {/if}
  </dl>

  <div class="pkg-foot">
    {#if !latest}
      <div class="pkg-buttons">
        <button
          class="btn primary sm"
          type="button"
          onclick={start}
          disabled={busy}
          title={appName ? `Скачать пакет для «${appName}»` : 'Скачать пакет'}
        >
          <Icon name="download" class="ic-sm" /> {busy ? 'Запуск…' : 'Скачать'}
        </button>
        {#if installSupported}
          <button
            class="btn ghost sm"
            type="button"
            onclick={enqueue}
            disabled={queueBusy}
            title="Добавить пакет в очередь установки/обновления (загрузка и установка — после подтверждения плана)"
          >
            <Icon name="list" class="ic-sm" /> {queueBusy ? 'Добавление…' : 'В очередь'}
          </button>
        {/if}
      </div>
      <span class="tiny">
        Файл сохраняется в папку загрузок App Hub и проверяется по SHA-256 и подписи. Установка
        запускается только после отдельного подтверждения плана; в очереди загрузка и установка идут
        последовательно после подтверждения всего плана.
      </span>
      {#if actionError}
        <div class="pkg-error" role="alert">{actionError}</div>
      {/if}
    {:else}
      <DownloadTaskRow task={latest} />

      {#if downloadReady}
        <div class="pkg-install">
          {#if !installSupported}
            <p class="tiny">
              Установка пакетов типа «{packageKindLabel(pkg.kind)}» пока не поддерживается:
              доступны Portable ZIP, Portable EXE, EXE и MSI.
            </p>
          {:else if latestInstall && latestInstall.status === 'planned'}
            {#key latestInstall.id}
              <InstallPlanPanel plan={latestInstall} />
            {/key}
          {:else if latestInstall && isActiveInstall(latestInstall.status)}
            <InstallTaskRow task={latestInstall} />
          {:else if latestInstall && isTerminalInstall(latestInstall.status)}
            <InstallTaskRow task={latestInstall} />
            <div class="pkg-install-actions">
              {#if latestInstall.status === 'completed' || latestInstall.status === 'completed_unverified'}
                <a class="btn ghost sm" href="#installed">
                  <Icon name="box" class="ic-sm" /> Открыть «Установлено»
                </a>
              {/if}
              <button class="btn primary sm" type="button" disabled={installBusy} onclick={prepare}>
                <Icon name="download" class="ic-sm" />
                {installBusy
                  ? 'Подготовка…'
                  : latestInstall.status === 'failed' || latestInstall.status === 'cancelled'
                    ? 'Подготовить установку заново'
                    : 'Установить заново (новый план)…'}
              </button>
              <span class="tiny">
                Файл уже скачан и проверен; будет создан новый план установки с явным подтверждением.
                Если программа уже установлена, сначала удалите её в разделе «Установлено».
              </span>
            </div>
          {:else}
            <div class="pkg-install-actions">
              <button class="btn primary sm" type="button" disabled={installBusy} onclick={prepare}>
                <Icon name="download" class="ic-sm" />
                {installBusy
                  ? 'Подготовка…'
                  : pkg.kind === 'portable_zip'
                    ? 'Распаковать (Portable ZIP)…'
                    : pkg.kind === 'portable_exe'
                      ? 'Установить (Portable EXE)…'
                      : 'Установить…'}
              </button>
              <span class="tiny">
                Сначала откроется план установки: проверка файла, предупреждения и явное подтверждение.
                Без подтверждения установщик не запускается.
              </span>
            </div>
          {/if}

          {#if installSupported && !(latestInstall && (latestInstall.status === 'planned' || isActiveInstall(latestInstall.status)))}
            <div class="pkg-queue">
              <button
                class="btn ghost sm"
                type="button"
                onclick={enqueue}
                disabled={queueBusy}
                title="Добавить пакет в очередь установки/обновления"
              >
                <Icon name="list" class="ic-sm" /> {queueBusy ? 'Добавление…' : 'В очередь'}
              </button>
              <span class="tiny">
                Пакет попадёт в план очереди; запуск — только после подтверждения всего плана.
              </span>
            </div>
          {/if}
          {#if installError}
            <div class="pkg-error" role="alert">{installError}</div>
          {/if}
        </div>
      {/if}

      {#if actionError}
        <div class="pkg-error" role="alert">{actionError}</div>
      {/if}
    {/if}
    {#if queueError}
      <div class="pkg-error" role="alert">{queueError}</div>
    {/if}
    {#if queueNote}
      <div class="pkg-queue-note" role="status">
        {queueNote} <a class="linkbtn" href="#queue">Открыть очередь</a>
      </div>
    {/if}
  </div>
</div>

<style>
  .pkg {
    border: 1px solid var(--line);
    border-radius: 13px;
    padding: 12px 13px;
    background: var(--panel-2);
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-width: 0;
  }

  .pkg.preview {
    border-style: dashed;
    border-color: var(--amber-border);
    background: var(--amber-bg);
  }

  .pkg-head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 8px;
  }

  .pkg-head b {
    font-size: 13.6px;
    font-weight: 660;
  }

  .pkg-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .pkg-kv {
    margin: 0;
    font-size: 12.2px;
  }

  .pkg-kv dd {
    overflow-wrap: anywhere;
  }

  .pkg-foot {
    display: flex;
    flex-direction: column;
    gap: 7px;
    margin-top: 2px;
  }

  .pkg-foot .tiny {
    margin: 0;
  }

  .pkg-install {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: 2px;
  }

  .pkg-install-actions {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
  }

  .pkg-buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .pkg-queue {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 9px;
    padding-top: 7px;
    border-top: 1px dashed var(--line);
  }

  .pkg-queue .tiny {
    flex: 1 1 220px;
  }

  .pkg-queue-note {
    font-size: 12px;
    color: var(--green-ink, var(--ink-2));
    background: var(--green-bg, var(--panel));
    border: 1px solid var(--green-border, var(--line));
    border-radius: 9px;
    padding: 6px 9px;
    line-height: 1.45;
  }

  .pkg-error {
    font-size: 12.2px;
    color: var(--rose-ink);
    background: var(--rose-bg);
    border: 1px solid var(--rose-border);
    border-radius: 9px;
    padding: 6px 9px;
    overflow-wrap: anywhere;
  }
</style>

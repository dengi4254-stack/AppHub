<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import { app } from '../lib/appState.svelte';
  import { formatBytesRu, formatDateTime, reviewFlagLabel } from '../lib/catalog';
  import { packageKindLabel } from '../lib/downloads';
  import {
    UPDATE_STATUS_LABELS,
    UPDATE_STATUS_TONE,
  } from '../lib/updates';
  import type { UpdateCandidate } from '../lib/types';

  let queueBusyId = $state<string | null>(null);
  let actionError = $state('');
  let actionNote = $state('');

  const report = $derived(app.updatesReport);
  const available = $derived(report?.items.filter((item) => item.status === 'update_available') ?? []);
  const others = $derived(report?.items.filter((item) => item.status !== 'update_available') ?? []);
  const upToDate = $derived(others.filter((item) => item.status === 'up_to_date').length);
  const queuePending = $derived(app.queueState?.summary.pending ?? 0);

  async function check(): Promise<void> {
    if (app.updatesLoading) return;
    actionError = '';
    try {
      await app.checkUpdates();
    } catch (error) {
      actionError = error instanceof Error ? error.message : String(error);
    }
  }

  async function queueCandidate(item: UpdateCandidate): Promise<void> {
    if (!item.package_id || queueBusyId) return;
    queueBusyId = item.installed_id;
    actionError = '';
    actionNote = '';
    try {
      const state = await app.addToQueue(item.package_id, item.installed_id);
      const added = state.items.find((entry) => entry.package_id === item.package_id);
      actionNote = `«${item.title}» добавлено в очередь${added ? ` (${added.action === 'update' ? 'обновление' : 'установка'})` : ''}. Запуск — только после подтверждения плана очереди.`;
    } catch (error) {
      actionError = error instanceof Error ? error.message : String(error);
    } finally {
      queueBusyId = null;
    }
  }

  onMount(() => {
    if (!app.updatesReport && !app.updatesLoading) void check();
  });
</script>

<div class="page-enter">
  <div class="page-title">
    <div>
      <h1>Обновления</h1>
      <p>
        Установленные через App Hub программы сравниваются с локальным индексом пакетов — без
        сетевых запросов и без автоматического обновления
      </p>
    </div>
    <div class="upd-actions">
      {#if report}
        <span class="tiny">Проверено: {formatDateTime(report.checked_at)}</span>
      {/if}
      <button class="btn primary" type="button" onclick={check} disabled={app.updatesLoading}>
        <Icon name="refresh" class="ic-sm" />
        {app.updatesLoading ? 'Проверка…' : 'Проверить обновления'}
      </button>
    </div>
  </div>

  {#if app.updatesError || actionError}
    <div class="notice rose" role="alert" style="margin-bottom: 14px">
      <Icon name="alert" class="ic-sm" />
      <div>{actionError || app.updatesError}</div>
    </div>
  {/if}
  {#if actionNote}
    <div class="notice blue" role="status" style="margin-bottom: 14px">
      <Icon name="check" class="ic-sm" />
      <div>{actionNote} <a class="linkbtn" href="#queue">Открыть очередь</a></div>
    </div>
  {/if}
  {#if queuePending > 0}
    <div class="notice amber" style="margin-bottom: 14px">
      <Icon name="info" class="ic-sm" />
      <div>
        В очереди уже ожидают подтверждения пунктов: {queuePending}.
        <a class="linkbtn" href="#queue">Открыть план очереди</a>
      </div>
    </div>
  {/if}

  {#if app.updatesLoading && !report}
    <div class="panel loading-card" role="status">
      <span class="spinner-sm" aria-hidden="true"></span> Сверяем установленные версии с индексом
      пакетов…
    </div>
  {:else if !report}
    <div class="panel">
      <div class="empty">
        <div class="empty-icon"><Icon name="refresh" class="ic-lg" /></div>
        <h3>Обновления ещё не проверялись</h3>
        <p>
          Нажмите «Проверить обновления»: App Hub сравнит записи установленных через него программ
          с описаниями пакетов из <code class="code">catalog/packages.json</code>.
        </p>
        <button class="btn primary" type="button" onclick={check}>Проверить обновления</button>
      </div>
    </div>
  {:else if report.total_installed === 0}
    <div class="panel" style="margin-bottom: 18px">
      <div class="empty">
        <div class="empty-icon"><Icon name="refresh" class="ic-lg" /></div>
        <h3>Проверять обновления не для чего</h3>
        <p>
          Через App Hub пока ничего не установлено. Обновления проверяются только для программ из
          реестра App Hub («Установлено»); сторонние программы Windows не изменяются и не
          обновляются. Сейчас в индексе пакетов записей: {app.packageInfo?.count ?? 0}{#if (app.packageInfo?.count ?? 0) === 0}
            — в черновике каталога проверенных пакетов нет, поэтому даже после установки обновления
            появятся только после заполнения индекса.{/if}
        </p>
        <div class="empty-actions">
          <a class="btn ghost" href="#installed">Открыть «Установлено»</a>
          <a class="btn primary" href="#catalog">Перейти в каталог</a>
        </div>
      </div>
    </div>
  {:else}
    <div class="upd-stats">
      <div class="upd-stat">
        <b>{report.total_installed}</b>
        <span>установлено через App Hub</span>
      </div>
      <div class="upd-stat">
        <b class={available.length > 0 ? 'good' : ''}>{report.available}</b>
        <span>доступно обновлений</span>
      </div>
      <div class="upd-stat">
        <b>{upToDate}</b>
        <span>актуальные версии</span>
      </div>
      <div class="upd-stat">
        <b>{others.length - upToDate}</b>
        <span>без обновления / не сравнено</span>
      </div>
    </div>

    <div class="section-head">
      <h2>Доступны обновления</h2>
      <span>{available.length} из {report.total_installed} · сравнение только при надёжном разборе версий</span>
    </div>

    {#if available.length === 0}
      <div class="panel" style="margin-bottom: 18px">
        <div class="empty compact">
          <div class="empty-icon"><Icon name="check" /></div>
          <h3>Доступных обновлений нет</h3>
          <p>
            Для установленных программ либо уже стоит версия из индекса пакетов, либо подходящего
            пакета в индексе нет, либо версии нельзя надёжно сравнить — подробности ниже.
          </p>
        </div>
      </div>
    {:else}
      <div class="upd-list">
        {#each available as item (item.installed_id)}
          <article class="upd-card">
            <div class="upd-head">
              <div>
                <b>{item.title}</b>
                <span class="tag plain">{item.app_id}</span>
                {#if item.package_kind}
                  <span class="tag">{packageKindLabel(item.package_kind)}</span>
                {/if}
                {#if item.compatibility}
                  <span class={`tag ${item.compatibility.status === 'incompatible' ? 'bad' : item.compatibility.status === 'unknown' ? 'plain' : 'warn'}`}>
                    Совместимость: {item.compatibility.status === 'compatible'
                      ? 'совместимо'
                      : item.compatibility.status === 'likely_compatible'
                        ? 'вероятно совместимо'
                        : item.compatibility.status === 'needs_verification'
                          ? 'требует проверки'
                          : item.compatibility.status === 'incompatible'
                            ? 'не совместимо'
                            : 'неизвестно'}
                  </span>
                {/if}
              </div>
              <button
                class="btn primary sm"
                type="button"
                disabled={!item.can_queue || queueBusyId !== null || !item.package_id}
                onclick={() => queueCandidate(item)}
              >
                <Icon name="list" class="ic-sm" />
                {queueBusyId === item.installed_id ? 'Добавление…' : 'В очередь'}
              </button>
            </div>

            <div class="upd-versions">
              <span class="upd-ver">Установлено: <b>{item.installed_version}</b></span>
              <Icon name="arrow" class="ic-sm" />
              <span class="upd-ver new">Доступно: <b>{item.available_version ?? '—'}</b></span>
              {#if item.size_bytes}
                <span class="tag plain">{formatBytesRu(item.size_bytes)}</span>
              {/if}
              {#if item.license}
                <span class="tag plain">лицензия пакета: {item.license}</span>
              {/if}
            </div>

            {#if item.release_notes}
              <div class="upd-notes">
                <b>Заметки к версии</b>
                <p>{item.release_notes}</p>
              </div>
            {:else}
              <p class="tiny">
                Заметки к версии (release notes) в описании пакета не указаны — перед обновлением
                проверьте страницу релиза по ссылке в карточке пакета.
              </p>
            {/if}

            {#if item.warnings.length > 0}
              <div class="upd-warnings">
                {#each item.warnings as warning (warning)}
                  <div class="upd-warning"><Icon name="alert" class="ic-sm" /><span>{warning}</span></div>
                {/each}
              </div>
            {/if}

            {#if item.config_paths.length > 0}
              <div class="upd-backup">
                <Icon name="box" class="ic-sm" />
                <span>
                  При обновлении можно отдельно запросить резервную копию конфигурации по путям из
                  описания пакета: <code class="code">{item.config_paths.join(', ')}</code>. Без
                  отметки в плане очереди копия не создаётся.
                </span>
              </div>
            {/if}

            <div class="upd-meta">
              {#if item.install_dir}
                <span>Расположение: <code class="code">{item.install_dir}</code></span>
              {/if}
              {#if item.special_flags.length > 0}
                <span>
                  Требует отдельного подтверждения: {item.special_flags.map(reviewFlagLabel).join('; ')}
                </span>
              {/if}
              {#if item.source_page_url}
                <span>Источник пакета: <code class="code">{item.source_page_url}</code></span>
              {/if}
            </div>
          </article>
        {/each}
      </div>
    {/if}

    <div class="section-head">
      <h2>Остальные установленные программы</h2>
      <span>статусы по локальному индексу пакетов</span>
    </div>

    {#if others.length === 0}
      <div class="panel">
        <p class="muted" style="margin: 0">Все установленные программы имеют доступные обновления.</p>
      </div>
    {:else}
      <div class="panel">
        {#each others as item (item.installed_id)}
          <div class="upd-row">
            <div class="upd-row-main">
              <div class="upd-row-top">
                <b>{item.title}</b>
                <span class={`tag ${UPDATE_STATUS_TONE[item.status]}`}>{UPDATE_STATUS_LABELS[item.status]}</span>
                <span class="tag plain">установлено: {item.installed_version}</span>
                {#if item.available_version}
                  <span class="tag plain">в индексе: {item.available_version}</span>
                {/if}
              </div>
              {#if item.note}
                <div class="upd-row-note">{item.note}</div>
              {/if}
              {#if item.warnings.length > 0}
                <div class="upd-row-note">{item.warnings.join(' ')}</div>
              {/if}
            </div>
            <a class="linkbtn" href={`#card/${item.app_id}`}>Карточка</a>
          </div>
        {/each}
      </div>
    {/if}

    <div class="notice gray" style="margin-top: 16px">
      <Icon name="info" class="ic-sm" />
      <div>
        <b>Как устроена проверка:</b> сеть не используется — сравниваются записи установленных через
        App Hub программ с пакетами из локального индекса <code class="code">catalog/packages.json</code>.
        Версии сравниваются только при надёжном разборе (числовые сегменты, необязательные
        <code class="code">v</code>, pre-release и build-метаданные); иначе статус «Не удалось
        сравнить». Заметки к версии и лицензия берутся из описания пакета; предупреждение о лицензии
        появляется только при отличии от указанной в каталоге. Обновление выполняется только после
        добавления в очередь и явного подтверждения её плана; автоматических обновлений нет.
        {#each report.notes as note (note)}
          <br />{note}
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .upd-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 10px;
  }

  .upd-stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 12px;
    margin-bottom: 20px;
  }

  .upd-stat {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 14px;
    padding: 12px 14px;
    box-shadow: var(--shadow-sm);
  }

  .upd-stat b {
    display: block;
    font-size: 21px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .upd-stat b.good {
    color: var(--accent-ink);
  }

  .upd-stat span {
    display: block;
    font-size: 11.8px;
    color: var(--muted);
    margin-top: 1px;
  }

  .upd-list {
    display: flex;
    flex-direction: column;
    gap: 11px;
    margin-bottom: 18px;
  }

  .upd-card {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 15px;
    padding: 13px 15px;
    box-shadow: var(--shadow-sm);
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }

  .upd-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px 12px;
  }

  .upd-head > div {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 8px;
    min-width: 0;
  }

  .upd-head b {
    font-size: 14.2px;
    font-weight: 660;
  }

  .upd-versions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 9px;
    font-size: 12.6px;
  }

  .upd-ver {
    background: var(--panel-2);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 4px 8px;
  }

  .upd-ver.new {
    background: var(--accent-bg);
    border-color: var(--accent-border);
    color: var(--accent-ink);
  }

  .upd-notes {
    background: var(--panel-2);
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 8px 10px;
  }

  .upd-notes b {
    display: block;
    font-size: 11.8px;
    color: var(--muted);
    margin-bottom: 2px;
  }

  .upd-notes p {
    margin: 0;
    font-size: 12.6px;
    line-height: 1.5;
    color: var(--ink-2);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .upd-warnings {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .upd-warning {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    font-size: 12.2px;
    line-height: 1.5;
    color: var(--ink-2);
    background: var(--amber-bg);
    border: 1px solid var(--amber-border);
    border-radius: 9px;
    padding: 6px 9px;
  }

  .upd-warning :global(.ic) {
    flex: 0 0 auto;
    margin-top: 2px;
    color: var(--amber-ink);
  }

  .upd-backup {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    font-size: 12.2px;
    line-height: 1.5;
    color: var(--ink-2);
    background: var(--panel-2);
    border: 1px dashed var(--line-strong);
    border-radius: 9px;
    padding: 6px 9px;
  }

  .upd-backup :global(.ic) {
    flex: 0 0 auto;
    margin-top: 2px;
    color: var(--muted);
  }

  .upd-meta {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 11.7px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }

  .upd-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    padding: 11px 15px;
    border-bottom: 1px solid var(--line-2);
  }

  .upd-row:last-child {
    border-bottom: 0;
  }

  .upd-row-main {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .upd-row-top {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 8px;
  }

  .upd-row-top b {
    font-size: 13.3px;
    font-weight: 640;
  }

  .upd-row-note {
    font-size: 12.2px;
    color: var(--muted);
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .empty.compact {
    padding: 20px 18px 18px;
  }

  .empty-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: center;
  }

  @media (max-width: 980px) {
    .upd-stats {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>

<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import { app } from '../lib/appState.svelte';
  import { formatTime } from '../lib/catalog';
  import type { JournalKind } from '../lib/types';

  const KIND_LABELS: Record<JournalKind, string> = {
    catalog: 'Каталог',
    queue: 'Очередь',
    settings: 'Настройки',
    system: 'Система',
    download: 'Загрузка',
    install: 'Установка',
    update: 'Обновление',
  };

  let clearing = $state(false);

  async function clearAll(): Promise<void> {
    if (clearing) return;
    clearing = true;
    try {
      await app.clearHistory();
    } finally {
      clearing = false;
    }
  }
</script>

<div class="page-enter">
  <div class="page-title">
    <div>
      <h1>История</h1>
      <p>Журнал событий App Hub: каталог, настройки, загрузки, установка, обновления и очередь</p>
    </div>
    {#if app.history.length > 0}
      <div class="page-actions">
        <button class="btn ghost sm" type="button" onclick={clearAll} disabled={clearing}>
          <Icon name="trash" class="ic-sm" /> {clearing ? 'Очищаем…' : 'Очистить журнал'}
        </button>
      </div>
    {/if}
  </div>

  <div class="notice gray" style="margin-bottom: 14px">
    <Icon name="info" class="ic-sm" />
    <div>
      {#if app.meta?.storage === 'sqlite'}
        Журнал хранится в SQLite (<code class="code">apphub.db</code>, таблица <code class="code">journal</code>)
        и сохраняется между запусками. Сюда записываются импорт каталога, смена темы, загрузки
        пакетов (начало, проверка SHA-256, подпись, отмена, ошибки), установка, обновление, удаление и
        запуск программ, проверка обновлений и все действия очереди установки/обновления (добавление,
        удаление, подтверждение, запуск, завершение и отмена пунктов).
      {:else}
        Браузерный предпросмотр: журнал хранится только в памяти вкладки. В приложении Tauri он хранится в
        SQLite и сохраняется между запусками.
      {/if}
    </div>
  </div>

  {#if app.historyError}
    <div class="notice rose" style="margin-bottom: 14px" role="alert">
      <Icon name="alert" class="ic-sm" />
      <div>Не удалось очистить журнал: {app.historyError}</div>
    </div>
  {/if}

  {#if app.history.length === 0}
    <div class="panel">
      <div class="empty">
        <div class="empty-icon"><Icon name="history" class="ic-lg" /></div>
        <h3>Журнал пуст</h3>
        <p>
          Событий пока нет. Записи появляются при импорте каталога, смене темы, загрузке, установке и
          обновлении пакетов, удалении программ, проверке обновлений и работе очереди.
        </p>
        <a class="btn primary" href="#catalog">Открыть каталог</a>
      </div>
    </div>
  {:else}
    <div class="panel">
      <div class="panel-h">
        <span>События</span>
        <small>
          {app.history.length}
          {app.history.length === 1 ? 'запись' : app.history.length < 5 ? 'записи' : 'записей'} ·
          {app.meta?.storage === 'sqlite' ? 'SQLite, последние 100' : 'в памяти вкладки'}
        </small>
      </div>
      <div class="h-list">
        {#each app.history as entry (entry.id)}
          <div class="h-row">
            <span class="h-time mono">{formatTime(entry.time)}</span>
            <span
              class={`tag h-kind ${entry.kind === 'queue'
                ? 'warn'
                : entry.kind === 'download'
                  ? 'info'
                  : entry.kind === 'install'
                    ? 'violet'
                    : entry.kind === 'update'
                      ? 'ok'
                      : ''}`}
            >
              {KIND_LABELS[entry.kind] ?? entry.kind}
            </span>
            <div class="h-main">
              <b>{entry.title}</b>
              <span>{entry.detail}</span>
            </div>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .h-row {
    display: flex;
    align-items: flex-start;
    gap: 11px;
    padding: 11px 16px;
    border-bottom: 1px solid var(--line-2);
  }

  .h-row:last-child {
    border-bottom: 0;
  }

  .h-time {
    flex: 0 0 118px;
    font-size: 11.5px;
    color: var(--muted);
    padding-top: 2px;
    font-variant-numeric: tabular-nums;
  }

  .h-kind {
    flex: 0 0 84px;
    justify-content: center;
  }

  .h-main {
    flex: 1;
    min-width: 0;
  }

  .h-main b {
    display: block;
    font-size: 13px;
    font-weight: 630;
  }

  .h-main span {
    display: block;
    font-size: 12.2px;
    color: var(--muted);
    line-height: 1.45;
    margin-top: 1px;
    overflow-wrap: anywhere;
  }

  @media (max-width: 720px) {
    .h-row {
      flex-wrap: wrap;
    }

    .h-time {
      flex-basis: auto;
    }

    .h-main {
      flex-basis: 100%;
    }
  }
</style>

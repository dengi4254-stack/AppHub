<script lang="ts">
  import { onMount } from 'svelte';
  import AppTile from '../components/AppTile.svelte';
  import Icon from '../components/Icon.svelte';
  import InstallTaskRow from '../components/InstallTaskRow.svelte';
  import { app } from '../lib/appState.svelte';
  import { formatDateTime } from '../lib/catalog';
  import {
    installKindLabel,
    installedLocationLabel,
    installedStatusLabel,
    pluralRu,
  } from '../lib/installs';

  const MAX_SYSTEM_ROWS = 80;

  let pendingUninstall = $state<string | null>(null);
  let busyId = $state<string | null>(null);
  let actionError = $state('');
  let actionNote = $state('');
  let scanning = $state(false);

  const installed = $derived(app.installedApps);
  const installs = $derived(app.installs.slice(0, 20));
  const systemPrograms = $derived(app.systemPrograms);
  const registeredKeys = $derived(
    new Set(
      app.installedApps
        .map((item) => item.registry_key)
        .filter((key): key is string => Boolean(key)),
    ),
  );
  const activeInstalls = $derived(
    app.installs.filter((task) => task.status === 'extracting' || task.status === 'launching')
      .length,
  );

  async function scan(): Promise<void> {
    if (scanning) return;
    scanning = true;
    try {
      await app.scanSystemPrograms();
    } finally {
      scanning = false;
    }
  }

  async function runUninstall(installedId: string): Promise<void> {
    if (busyId) return;
    busyId = installedId;
    actionError = '';
    actionNote = '';
    try {
      const message = await app.uninstallApp(installedId);
      actionNote = message;
      pendingUninstall = null;
    } catch (error) {
      actionError = error instanceof Error ? error.message : String(error);
    } finally {
      busyId = null;
    }
  }

  async function runLaunch(installedId: string): Promise<void> {
    if (busyId) return;
    busyId = installedId;
    actionError = '';
    actionNote = '';
    try {
      await app.launchInstalled(installedId);
      actionNote = 'Команда запуска передана системе.';
    } catch (error) {
      actionError = error instanceof Error ? error.message : String(error);
    } finally {
      busyId = null;
    }
  }

  onMount(() => {
    if (app.systemPrograms.length === 0 && !app.systemScanError) void scan();
  });
</script>

<div class="page-enter">
  <div class="page-title">
    <div>
      <h1>Установлено</h1>
      <p>
        Программы, установленные через App Hub, операции установки и справочный список программ
        Windows из реестра
      </p>
    </div>
    <span class="tag">Этап 4–5 · установка, учёт, обновления и очередь</span>
  </div>

  {#if actionNote}
    <div class="notice blue" style="margin-bottom: 14px" role="status">
      <Icon name="check" class="ic-sm" />
      <div>{actionNote}</div>
    </div>
  {/if}
  {#if actionError}
    <div class="notice rose" style="margin-bottom: 14px" role="alert">
      <Icon name="alert" class="ic-sm" />
      <div>{actionError}</div>
    </div>
  {/if}

  <div class="section-head">
    <h2>Установленные через App Hub</h2>
    <span>
      {installed.length} {pluralRu(installed.length, 'программа', 'программы', 'программ')}{activeInstalls > 0
        ? ` · операций установки выполняется: ${activeInstalls}`
        : ''}
    </span>
  </div>

  <div class="panel" style="margin-bottom: 20px">
    {#if installed.length === 0}
      <div class="empty">
        <div class="empty-icon"><Icon name="box" class="ic-lg" /></div>
        <h3>Через App Hub пока ничего не установлено</h3>
        <p>
          Установка выполняется из карточки приложения: скачайте пакет, откройте план установки и
          подтвердите его. Portable ZIP/EXE устанавливаются в папку App Hub, EXE/MSI запускаются как
          обычные установщики с показом окон. {#if (app.packageInfo?.count ?? 0) === 0}
            Сейчас в индексе пакетов записей: 0 — в черновике каталога описаний пакетов нет, поэтому
            скачать и установить пока нечего. Движок установки проверен на тестовых пакетах.
          {:else}
            В индексе пакетов записей: {app.packageInfo?.count}.{#if app.meta?.storage === 'browser'}
              В браузерном предпросмотре доступны только тестовые пакеты — файлы не скачиваются и
              установка имитируется.{/if}
          {/if}
        </p>
        <a class="btn primary" href="#catalog">Открыть каталог</a>
      </div>
    {:else}
      <div class="ia-list">
        {#each installed as item (item.id)}
          <div class="ia-row">
            <AppTile id={item.app_id} name={item.title} size="sm" />
            <div class="ia-main">
              <div class="ia-top">
                <b>{item.title}</b>
                <span class="tag plain">{installKindLabel(item.kind)}</span>
                <span class="tag plain">версия {item.version}</span>
                <span class={`tag ${item.status === 'installed' ? 'ok' : 'bad'}`}>
                  {installedStatusLabel(item.status)}
                </span>
                <span class="tag plain">
                  {item.uninstall_kind === 'portable_dir' ? 'папка App Hub' : 'запись реестра Windows'}
                </span>
              </div>
              <div class="ia-meta">
                <span title={installedLocationLabel(item)}>
                  Расположение: <code class="code">{installedLocationLabel(item)}</code>
                </span>
                <span>Установлено: {formatDateTime(item.installed_at)}</span>
                {#if item.publisher}<span>Издатель: {item.publisher}</span>{/if}
                {#if item.size_bytes}<span>{Math.round(item.size_bytes / 1024)} КБ</span>{/if}
              </div>
              {#if item.executable_path && item.status === 'installed'}
                <div class="ia-meta">
                  <span>Запуск: <code class="code">{item.executable_path}</code></span>
                </div>
              {/if}

              {#if pendingUninstall === item.id}
                <div class="confirm-box" role="group" aria-label="Подтверждение удаления">
                  <b>
                    {item.uninstall_kind === 'portable_dir'
                      ? 'Удалить папку установки?'
                      : 'Запустить штатный деинсталлятор?'}
                  </b>
                  <p>
                    {#if item.uninstall_kind === 'portable_dir'}
                      Будет удалена папка <code class="code">{item.install_dir ?? '—'}</code> вместе со
                      всеми файлами внутри. Другие папки и данные пользователя не затрагиваются.
                    {:else}
                      Будет запущена команда из записи реестра:
                      <code class="code">{item.uninstall_string ?? item.registry_key ?? '—'}</code>. Это
                      обычный деинсталлятор с окнами; подтвердите удаление в его окне — App Hub не
                      подавляет его и не удаляет данные пользователя автоматически.
                    {/if}
                  </p>
                  <div class="confirm-actions">
                    <button
                      class="btn danger sm"
                      type="button"
                      disabled={busyId === item.id}
                      onclick={() => runUninstall(item.id)}
                    >
                      <Icon name="trash" class="ic-sm" />
                      {busyId === item.id ? 'Выполняется…' : 'Подтвердить удаление'}
                    </button>
                    <button
                      class="btn ghost sm"
                      type="button"
                      disabled={busyId === item.id}
                      onclick={() => (pendingUninstall = null)}
                    >
                      Отмена
                    </button>
                  </div>
                </div>
              {:else}
                <div class="ia-actions">
                  {#if item.executable_path && item.status === 'installed'}
                    <button
                      class="btn primary sm"
                      type="button"
                      disabled={busyId === item.id}
                      onclick={() => runLaunch(item.id)}
                    >
                      <Icon name="bolt" class="ic-sm" /> Запустить
                    </button>
                  {:else if item.uninstall_kind === 'external'}
                    <span class="tiny">
                      Запуск: откройте программу через «Пуск» или её ярлык. Удаление — штатным
                      деинсталлятором из реестра.
                    </span>
                  {/if}
                  <button
                    class="btn ghost sm"
                    type="button"
                    disabled={busyId === item.id}
                    onclick={() => (pendingUninstall = item.id)}
                  >
                    <Icon name="trash" class="ic-sm" /> Удалить
                  </button>
                </div>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </div>

  <div class="section-head">
    <h2>Операции установки</h2>
    <span>история планов и установок из SQLite · показаны последние {installs.length} из {app.installs.length}</span>
  </div>

  <div class="panel" style="margin-bottom: 20px">
    {#if installs.length === 0}
      <div class="empty compact">
        <div class="empty-icon"><Icon name="download" /></div>
        <h3>Операций установки ещё не было</h3>
        <p>
          План установки создаётся в карточке приложения после успешной загрузки пакета. Каждая
          операция сохраняется в SQLite вместе с результатом и кодом завершения установщика.
        </p>
      </div>
    {:else}
      <div class="inst-list">
        {#each installs as task (task.id)}
          <InstallTaskRow {task} />
        {/each}
      </div>
    {/if}
  </div>

  <div class="section-head">
    <h2>Обнаружено в Windows</h2>
    <span>
      {#if app.meta?.storage === 'sqlite'}реестр Windows · только чтение{/if}
      {#if systemPrograms.length > 0} · найдено {systemPrograms.length}{/if}
    </span>
  </div>

  <div class="panel">
    <div class="panel-h">
      <span>Программы в списке установленных Windows</span>
      <button class="btn ghost sm" type="button" onclick={scan} disabled={scanning}>
        <Icon name="refresh" class="ic-sm" /> {scanning ? 'Чтение реестра…' : 'Обновить список'}
      </button>
    </div>
    <div class="panel-body">
      {#if app.systemScanError}
        <div class="notice rose" role="alert">
          <Icon name="alert" class="ic-sm" />
          <div>Не удалось прочитать список программ: {app.systemScanError}</div>
        </div>
      {:else if app.meta?.storage === 'browser'}
        <div class="notice gray">
          <Icon name="info" class="ic-sm" />
          <div>
            Браузерный предпросмотр: реестр Windows недоступен. В приложении Tauri здесь появится
            справочный список программ Windows (только чтение).
          </div>
        </div>
      {:else if systemPrograms.length === 0}
        <p class="muted">Список пуст: записи с отображаемыми именами не найдены.</p>
      {:else}
        <div class="sys-list">
          {#each systemPrograms.slice(0, MAX_SYSTEM_ROWS) as program (program.key)}
            <div class="sys-row">
              <div class="sys-main">
                <div class="sys-name">
                  <b>{program.name}</b>
                  {#if registeredKeys.has(program.key)}
                    <span class="tag ok">установлено через App Hub</span>
                  {/if}
                </div>
                <div class="sys-meta">
                  {#if program.version}<span>версия {program.version}</span>{/if}
                  {#if program.publisher}<span>{program.publisher}</span>{/if}
                  {#if program.install_location}<span><code class="code">{program.install_location}</code></span>{/if}
                </div>
              </div>
              <span class="tag plain">{program.hive} · {program.view}-bit</span>
            </div>
          {/each}
        </div>
        {#if systemPrograms.length > MAX_SYSTEM_ROWS}
          <p class="tiny">
            Показаны первые {MAX_SYSTEM_ROWS} из {systemPrograms.length} записей.
          </p>
        {/if}
        <p class="tiny">
          Список читается из ветвей <code class="code">Uninstall</code> реестра Windows (HKLM/HKCU,
          64- и 32-битные) и не изменяется App Hub. Службы, обновления и системные компоненты
          отфильтрованы. Сторонние программы удаляйте через «Параметры Windows → Приложения»;
          установленные через App Hub — кнопкой «Удалить» выше.
        </p>
      {/if}
    </div>
  </div>
</div>

<style>
  .ia-list {
    display: flex;
    flex-direction: column;
  }

  .ia-row {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 13px 16px;
    border-bottom: 1px solid var(--line-2);
  }

  .ia-row:last-child {
    border-bottom: 0;
  }

  .ia-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .ia-top {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px 8px;
  }

  .ia-top b {
    font-size: 14px;
    font-weight: 650;
  }

  .ia-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
    font-size: 11.8px;
    color: var(--muted);
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .ia-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 2px;
  }

  .ia-actions .tiny {
    margin: 0;
  }

  .confirm-box {
    border: 1px solid var(--amber-border);
    background: var(--amber-bg);
    border-radius: 11px;
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .confirm-box b {
    font-size: 12.8px;
    color: var(--amber-ink);
  }

  .confirm-box p {
    margin: 0;
    font-size: 12.2px;
    line-height: 1.5;
    color: var(--ink-2);
    overflow-wrap: anywhere;
  }

  .confirm-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .inst-list {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 12px 14px;
  }

  .empty.compact {
    padding: 20px 18px 18px;
  }

  .sys-list {
    display: flex;
    flex-direction: column;
  }

  .sys-row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    padding: 9px 0;
    border-bottom: 1px solid var(--line-2);
  }

  .sys-row:last-child {
    border-bottom: 0;
  }

  .sys-main {
    min-width: 0;
  }

  .sys-name {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 5px 8px;
  }

  .sys-name b {
    font-size: 13px;
    font-weight: 620;
  }

  .sys-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 3px 12px;
    margin-top: 2px;
    font-size: 11.6px;
    color: var(--muted);
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .sys-row > .tag {
    flex: 0 0 auto;
  }
</style>

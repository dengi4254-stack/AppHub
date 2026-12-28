<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import { openExternal } from '../lib/api';
  import { app } from '../lib/appState.svelte';
  import { formatBytesRu, formatDate, formatDateTime } from '../lib/catalog';
  import { isActiveDownload } from '../lib/downloads';
  import { THEME_OPTIONS } from '../lib/theme';
  import type { ThemeSetting } from '../lib/types';

  let themeError = $state('');
  let reloading = $state(false);
  let reloadNote = $state('');
  let reloadError = $state('');
  let releaseError = $state('');

  const meta = $derived(app.meta);
  const sys = $derived(app.system);
  const activeDownloads = $derived(
    app.downloads.filter((task) => isActiveDownload(task.status)).length,
  );

  async function chooseTheme(value: ThemeSetting): Promise<void> {
    themeError = '';
    try {
      await app.setTheme(value);
    } catch (error) {
      themeError = error instanceof Error ? error.message : String(error);
    }
  }

  async function reloadCatalog(): Promise<void> {
    if (reloading) return;
    reloading = true;
    reloadNote = '';
    reloadError = '';
    try {
      const result = await app.reloadCatalog();
      if (result.imported) {
        reloadNote =
          result.reason === 'manifest_changed'
            ? `Файл каталога изменился — импортирован заново: записей ${result.meta.stats.records}.`
            : `Каталог импортирован: записей ${result.meta.stats.records}.`;
      } else {
        reloadNote = `Каталог не изменился (SHA-256 совпадает), повторный импорт не требовался: записей ${result.meta.stats.records}.`;
      }
    } catch (error) {
      reloadError = error instanceof Error ? error.message : String(error);
    } finally {
      reloading = false;
    }
  }

  async function checkAppUpdate(): Promise<void> {
    releaseError = '';
    try {
      await app.checkAppUpdate();
    } catch {
      // Ошибка уже сохранена в app.appUpdateError.
    }
  }

  async function openRelease(): Promise<void> {
    releaseError = '';
    const url = app.appUpdate?.release_url;
    if (!url) return;
    try {
      await openExternal(url);
    } catch (error) {
      releaseError = `Не удалось открыть страницу релиза: ${error instanceof Error ? error.message : String(error)}`;
    }
  }
</script>

<div class="page-enter">
  <div class="page-title">
    <div>
      <h1>Настройки</h1>
      <p>Тема оформления, сведения о каталоге и системе, ограничения прототипа</p>
    </div>
  </div>

  <div class="settings-grid">
    <section class="panel span-2" aria-labelledby="theme-title">
      <div class="panel-h">
        <span id="theme-title">Тема оформления</span>
        <small>
          сейчас: {app.settings.theme === 'system'
            ? `как в системе (${app.resolvedTheme === 'dark' ? 'тёмная' : 'светлая'})`
            : app.resolvedTheme === 'dark'
              ? 'тёмная'
              : 'светлая'}
        </small>
      </div>
      <div class="panel-body">
        <div class="theme-opts" role="radiogroup" aria-labelledby="theme-title">
          {#each THEME_OPTIONS as option (option.value)}
            <button
              class={`theme-opt ${app.settings.theme === option.value ? 'on' : ''}`}
              type="button"
              role="radio"
              aria-checked={app.settings.theme === option.value}
              onclick={() => chooseTheme(option.value)}
            >
              <div class="swatch {option.value}" aria-hidden="true">
                <span class="sw-side"></span>
                <span class="sw-main">
                  <i></i><i></i><i></i>
                </span>
              </div>
              <div class="theme-text">
                <b>
                  <Icon name={option.value === 'light' ? 'sun' : option.value === 'dark' ? 'moon' : 'monitor'} class="ic-sm" />
                  {option.label}
                </b>
                <span>{option.description}</span>
              </div>
              <span class="radio" aria-hidden="true"></span>
            </button>
          {/each}
        </div>
        {#if themeError}
          <div class="notice rose" style="margin-top: 11px" role="alert">
            <Icon name="alert" class="ic-sm" />
            <div>{themeError}</div>
          </div>
        {:else}
          <p class="tiny">
            Выбор темы сохраняется в SQLite (таблица <code class="code">settings</code>); при первом
            запуске после Этапа 1 значение переносится из прежнего <code class="code">settings.json</code>.
            В браузерном предпросмотре — <code class="code">localStorage</code>. Кнопка с солнцем/луной в
            верхней панели переключает светлую и тёмную тему напрямую.
          </p>
        {/if}
      </div>
    </section>

    <section class="panel span-2" aria-labelledby="app-update-title">
      <div class="panel-h">
        <span id="app-update-title">Обновление App Hub</span>
        <small>режим «только уведомление» · установлена версия {sys?.app_version ?? '0.1.0'}</small>
      </div>
      <div class="panel-body">
        <p class="tiny" style="margin-top: 0">
          Проверка запрашивает подписанный манифест <code class="code">latest.json</code> и подпись
          <code class="code">latest.json.sig</code> в официальном GitHub Releases
          (<span class="mono">dengi4254-stack/AppHub</span>), сверяет подпись minisign встроенным
          публичным ключом и сравнивает версию. Приложение не скачивает и не устанавливает обновление
          само: при наличии новой версии открывается страница релиза для ручной загрузки. Фоновых
          запросов нет — только по кнопке.
        </p>
        <div class="upd-actions-row">
          <button class="btn primary" type="button" onclick={checkAppUpdate} disabled={app.appUpdateLoading}>
            <Icon name="refresh" class="ic-sm" />
            {app.appUpdateLoading ? 'Проверяем…' : 'Проверить обновление App Hub'}
          </button>
          {#if app.appUpdate}
            <span class="tiny">Проверено: {formatDateTime(app.appUpdate.checked_at)}</span>
          {/if}
        </div>
        {#if app.appUpdateError}
          <div class="notice rose" style="margin-top: 11px" role="alert">
            <Icon name="alert" class="ic-sm" />
            <div>Не удалось выполнить проверку: {app.appUpdateError}</div>
          </div>
        {/if}
        {#if app.appUpdate}
          {#if app.appUpdate.status === 'update_available'}
            <div class="notice blue" style="margin-top: 11px" role="status">
              <Icon name="info" class="ic-sm" />
              <div>
                <b>Доступна новая версия {app.appUpdate.latest_version}.</b>
                Подпись манифеста проверена; установлена версия {app.appUpdate.current_version}.
                {#if app.appUpdate.notes}
                  <p class="upd-notes">{app.appUpdate.notes}</p>
                {/if}
                <div class="upd-actions-row">
                  <button class="btn sm" type="button" onclick={openRelease}>Открыть страницу релиза</button>
                  <span class="tiny">Скачайте установщик или portable ZIP вручную и сверьте SHA-256 с checksums.txt.</span>
                </div>
              </div>
            </div>
          {:else if app.appUpdate.status === 'up_to_date'}
            <div class="notice blue" style="margin-top: 11px" role="status">
              <Icon name="check" class="ic-sm" />
              <div>Установлена последняя опубликованная версия: {app.appUpdate.current_version}. Подпись манифеста проверена.</div>
            </div>
          {:else if app.appUpdate.status === 'installed_newer'}
            <div class="notice amber" style="margin-top: 11px" role="status">
              <Icon name="info" class="ic-sm" />
              <div>
                Установленная версия {app.appUpdate.current_version} новее опубликованной
                {app.appUpdate.latest_version ?? '—'} — понижение не предлагается. Подпись манифеста проверена.
              </div>
            </div>
          {:else}
            <div class="notice amber" style="margin-top: 11px" role="alert">
              <Icon name="alert" class="ic-sm" />
              <div>
                Не удалось проверить обновление: {app.appUpdate.message ?? 'причина не указана.'}
                Ничего не скачано и не установлено; работу можно продолжать.
              </div>
            </div>
          {/if}
        {/if}
        {#if releaseError}
          <div class="notice rose" style="margin-top: 11px" role="alert">
            <Icon name="alert" class="ic-sm" />
            <div>{releaseError}</div>
          </div>
        {/if}
        <p class="tiny">
          Артефакты App Hub не подписаны Authenticode — SmartScreen может предупреждать. Обновление
          устанавливается вручную поверх текущей версии; автоматической загрузки и запуска установщика нет.
        </p>
      </div>
    </section>

    <section class="panel" aria-labelledby="catalog-title">
      <div class="panel-h">
        <span id="catalog-title">Каталог</span>
        <button class="btn ghost sm" type="button" onclick={reloadCatalog} disabled={reloading}>
          <Icon name="refresh" class="ic-sm" /> {reloading ? 'Загрузка…' : 'Перечитать'}
        </button>
      </div>
      <div class="panel-body">
        {#if reloadNote}
          <div class="notice blue" style="margin-bottom: 11px" role="status">
            <Icon name="check" class="ic-sm" />
            <div>{reloadNote}</div>
          </div>
        {/if}
        {#if reloadError}
          <div class="notice rose" style="margin-bottom: 11px" role="alert">
            <Icon name="alert" class="ic-sm" />
            <div>{reloadError}</div>
          </div>
        {/if}
        {#if app.loadError}
          <div class="notice rose" style="margin-bottom: 11px" role="alert">
            <Icon name="alert" class="ic-sm" />
            <div>{app.loadError}</div>
          </div>
        {/if}
        {#if app.packageInfo?.error}
          <div class="notice rose" style="margin-bottom: 11px" role="alert">
            <Icon name="alert" class="ic-sm" />
            <div>Индекс пакетов: {app.packageInfo.error}</div>
          </div>
        {/if}
        {#if meta}
          <dl class="kv">
            <dt>Версия каталога</dt>
            <dd class="mono">{meta.catalog_version}</dd>
            <dt>Версия схемы</dt>
            <dd class="mono">{meta.schema_version}</dd>
            <dt>Дата источника</dt>
            <dd>{formatDate(meta.source_date)}</dd>
            <dt>Сгенерирован</dt>
            <dd>{meta.generated_at}</dd>
            <dt>Записей</dt>
            <dd>
              {meta.stats.records}
              <span class="kv-sub">
                в исходном каталоге; доступно для установки: {app.overview?.facets.total ?? 0}, остальные
                скрыты из каталога и поиска
              </span>
            </dd>
            <dt>SHA-256 манифеста</dt>
            <dd class="mono sha" title={meta.manifest_sha256 || 'хеш недоступен'}>
              {meta.manifest_sha256 ? `${meta.manifest_sha256.slice(0, 16)}…` : '— (недоступен в предпросмотре)'}
            </dd>
            <dt>Импортирован</dt>
            <dd>{formatDateTime(meta.imported_at)}</dd>
            <dt>Путь к манифесту</dt>
            <dd class="mono path">{meta.source_path}</dd>
            <dt>Хранилище</dt>
            <dd>
              {#if meta.storage === 'sqlite'}
                SQLite · схема БД v{meta.db_schema_version}
              {:else}
                браузерный предпросмотр (без SQLite)
              {/if}
            </dd>
            <dt>Цель проекта</dt>
            <dd>
              Windows 10 {meta.target.win10_minimum_planned} (плановый минимум) · Windows 11:
              {meta.target.win11} · {meta.target.architecture_priority.join(', ')}
            </dd>
            <dt>Индекс пакетов</dt>
            <dd>
              {app.packageInfo?.count ?? 0} записей{#if app.packageInfo?.source_path}
                · <span class="mono path">{app.packageInfo.source_path}</span>{/if}
            </dd>
            <dt>Загрузки</dt>
            <dd>
              {app.downloads.length} в истории · активных: {activeDownloads}
              {#if app.downloads.length > 0}
                · <a class="linkbtn" href="#queue">открыть очередь и загрузки</a>
              {/if}
            </dd>
            <dt>Установка</dt>
            <dd>
              {app.installedApps.length} программ через App Hub · операций установки: {app.installs.length}
              {#if app.installs.length > 0}
                · <a class="linkbtn" href="#installed">открыть «Установлено»</a>
              {/if}
            </dd>
            <dt>Очередь операций</dt>
            <dd>
              {#if app.queueState}
                всего {app.queueState.summary.total} · ожидает {app.queueState.summary.pending} · выполняется
                {app.queueState.summary.active} · готово {app.queueState.summary.completed}
                {#if app.queueState.summary.total > 0 || app.queueState.summary.completed > 0}
                  · <a class="linkbtn" href="#queue">открыть очередь</a>
                {/if}
              {:else}
                недоступна
              {/if}
            </dd>
            <dt>Обновления</dt>
            <dd>
              {#if app.updatesReport}
                доступно {app.updatesReport.available} из {app.updatesReport.total_installed} проверенных
                {#if app.updatesReport.total_installed > 0}
                  · <a class="linkbtn" href="#updates">открыть «Обновления»</a>
                {/if}
              {:else}
                не проверялись ·
                <a class="linkbtn" href="#updates">проверить по локальному индексу</a>
              {/if}
            </dd>
          </dl>
          {#if meta.migrations.length > 0}
            <div class="migrations">
              <span class="sub-label">Миграции схемы БД</span>
              <div class="mig-list">
                {#each meta.migrations as migration (migration.version)}
                  <span class="tag" title={`применена ${formatDateTime(migration.applied_at)}`}>
                    v{migration.version} · {migration.name}
                  </span>
                {/each}
              </div>
            </div>
          {/if}
          <p class="tiny">
            Источник: <code class="code">catalog/apps.json</code> и индекс пакетов
            <code class="code">catalog/packages.json</code>. Файлы читает, проверяет и импортирует в
            SQLite Rust-бэкенд; UI не содержит списков приложений. «Перечитать» сверяет SHA-256 каталога
            (импортирует только при изменении) и заново читает индекс пакетов.
          </p>
        {:else}
          <p class="muted">Каталог не загружен.</p>
        {/if}
      </div>
    </section>

    <section class="panel" aria-labelledby="system-title">
      <div class="panel-h">
        <span id="system-title">Система и приложение</span>
        <small>{sys?.source === 'tauri' ? 'данные из Rust' : 'браузерный предпросмотр'}</small>
      </div>
      <div class="panel-body">
        {#if sys}
          <dl class="kv">
            <dt>ОС</dt>
            <dd>{sys.os}{sys.version ? ` · ${sys.version}` : ''}</dd>
            <dt>Выпуск</dt>
            <dd>{sys.edition ?? 'не определён'}</dd>
            <dt>Сборка</dt>
            <dd>{sys.build ?? 'не определена'}</dd>
            <dt>Архитектура</dt>
            <dd>{sys.architecture ?? 'не определена'}{sys.bitness ? ` · ${sys.bitness}` : ''}</dd>
            <dt>Цель совместимости</dt>
            <dd>
              {sys.windows.family
                ? sys.windows.display
                : 'не определена (в браузерном предпросмотре ОС не оценивается)'}
            </dd>
            <dt>Свободно на диске</dt>
            <dd>{sys.free_disk_bytes !== null ? formatBytesRu(sys.free_disk_bytes) : 'не определено'}</dd>
            <dt>Версия App Hub</dt>
            <dd>{sys.app_version}</dd>
            <dt>Режим работы</dt>
            <dd>
              {sys.source === 'tauri'
                ? 'Tauri-приложение (данные из Rust-бэкенда)'
                : 'Браузерный предпросмотр (данные по HTTP из Vite)'}
            </dd>
          </dl>
          {#if sys.source === 'browser'}
            <p class="tiny">
              В браузерном предпросмотре ОС не определяется: сведения о системе приходят из Rust
              только в собранном приложении Tauri.
            </p>
          {/if}
        {:else}
          <p class="muted">Сведения о системе недоступны.</p>
        {/if}
      </div>
    </section>

    <section class="panel span-2" aria-labelledby="limits-title">
      <div class="panel-h">
        <span id="limits-title">Что не реализовано и ограничено</span>
        <small>честный список ограничений прототипа</small>
      </div>
      <div class="panel-body">
        <div class="limits">
          <div class="limit">
            <span class="tag">2</span>
            <div><b>Пакеты в индексе</b><span>В <code class="code">catalog/packages.json</code> 117 записей: 2 проверенных Portable ZIP (zoxide, FilesMate) и 115 пакетов из официальных GitHub Releases с SHA-256 из digest GitHub (установщики EXE/MSI, Portable ZIP и Portable EXE). Ручная установка новых 115 пакетов не проверялась — это тестовый индекс; часть приложений без официальных релизов и кандидаты без подтверждения не включены.</span></div>
          </div>
          <div class="limit">
            <span class="tag warn">локально</span>
            <div><b>Проверка обновлений</b><span>Сравнение идёт только с локальным индексом пакетов (<code class="code">catalog/packages.json</code>), без сетевых запросов к GitHub/сайтам и без автоматического обновления. Версии сравниваются только при надёжном разборе; release notes и лицензия берутся из описания пакета (если указаны). Сторонние программы Windows не проверяются.</span></div>
          </div>
          <div class="limit">
            <span class="tag warn">SQLite</span>
            <div><b>Очередь и пакетные операции</b><span>Очередь хранится в SQLite и переживает перезапуск; пункты выполняются последовательно после подтверждения плана (включая отдельные подтверждения для эвристик системного поведения). Резервная копия конфигурации Portable-обновления создаётся только по путям <code class="code">config_paths</code> из описания пакета и только с явной отметки; для EXE/MSI копирование конфигурации не выполняется.</span></div>
          </div>
          <div class="limit">
            <span class="tag warn">черновик</span>
            <div><b>Данные каталога</b><span>Схема 0.1.0-draft: windows.*, risk, free_status, screenshots и packages каталога не заполнены — положительных статусов совместимости нет; findings редакции 2 — цитаты из каталога, не проверка App Hub. Индекс пакетов содержит только две проверенные записи (zoxide, FilesMate).</span></div>
          </div>
          <div class="limit">
            <span class="tag warn">позже</span>
            <div><b>Сетевое обновление каталога</b><span>Каталог и индекс пакетов читаются из локальных файлов; GitHub API используется только при загрузке пакета. Автоматическое обновление каталога и метаданных релизов — на следующих этапах.</span></div>
          </div>
          <div class="limit">
            <span class="tag warn">позже</span>
            <div><b>Пределы проверки подписи и отката</b><span>Подпись Authenticode проверяется WinVerifyTrust без проверки отзыва по сети и без извлечения издателя; неподписанный файл не блокируется, но требует подтверждения. Автоматические точки восстановления и откат изменений системы не реализованы; удаление Portable удаляет только записанную папку установки.</span></div>
          </div>
        </div>
      </div>
    </section>
  </div>
</div>

<style>
  .settings-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
    align-items: start;
  }

  .upd-actions-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
  }

  .upd-notes {
    margin: 8px 0;
    white-space: pre-wrap;
    font-size: 12.5px;
    color: var(--muted);
  }

  .span-2 {
    grid-column: 1 / -1;
  }

  .sha,
  .path {
    font-size: 11px;
    overflow-wrap: anywhere;
  }

  .migrations {
    margin-top: 10px;
  }

  .sub-label {
    display: block;
    font-size: 10.5px;
    font-weight: 650;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--soft);
    margin-bottom: 6px;
  }

  .mig-list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .theme-opts {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 11px;
  }

  .theme-opt {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 10px;
    text-align: left;
    padding: 12px;
    border-radius: 13px;
    border: 1px solid var(--line);
    background: var(--panel-2);
    color: var(--ink);
    position: relative;
    transition:
      border-color 0.15s,
      box-shadow 0.15s;
  }

  .theme-opt:hover {
    border-color: var(--accent-border);
  }

  .theme-opt.on {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--ring);
    background: var(--panel);
  }

  .swatch {
    height: 64px;
    border-radius: 9px;
    border: 1px solid var(--line);
    display: flex;
    overflow: hidden;
  }

  .sw-side {
    width: 26%;
    display: block;
  }

  .sw-main {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 9px 8px;
  }

  .sw-main i {
    display: block;
    height: 7px;
    border-radius: 99px;
  }

  .sw-main i:nth-child(1) {
    width: 70%;
  }

  .sw-main i:nth-child(2) {
    width: 92%;
  }

  .sw-main i:nth-child(3) {
    width: 50%;
  }

  .swatch.light {
    background: #edf2f8;
  }

  .swatch.light .sw-side {
    background: #ffffff;
    border-right: 1px solid #dbe3ee;
  }

  .swatch.light .sw-main i {
    background: #ffffff;
    border: 1px solid #dbe3ee;
  }

  .swatch.light .sw-main i:first-child {
    background: #2563eb;
    border-color: #2563eb;
  }

  .swatch.dark {
    background: #0a1120;
    border-color: #23324e;
  }

  .swatch.dark .sw-side {
    background: #0e1930;
    border-right: 1px solid #23324e;
  }

  .swatch.dark .sw-main i {
    background: #101a2e;
    border: 1px solid #2a3b5c;
  }

  .swatch.dark .sw-main i:first-child {
    background: #60a5fa;
    border-color: #60a5fa;
  }

  .swatch.system {
    background: linear-gradient(90deg, #edf2f8 50%, #0a1120 50%);
  }

  .swatch.system .sw-side {
    background: linear-gradient(90deg, #ffffff 50%, #0e1930 50%);
    border-right: 1px solid rgba(120, 140, 170, 0.35);
  }

  .swatch.system .sw-main i {
    background: linear-gradient(90deg, #ffffff 50%, #14223b 50%);
    border: 1px solid rgba(120, 140, 170, 0.35);
  }

  .swatch.system .sw-main i:first-child {
    background: linear-gradient(90deg, #2563eb 50%, #60a5fa 50%);
    border-color: transparent;
  }

  .theme-text b {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13.6px;
    font-weight: 650;
  }

  .theme-text span {
    display: block;
    font-size: 12px;
    color: var(--muted);
    line-height: 1.45;
    margin-top: 3px;
  }

  .radio {
    position: absolute;
    top: 20px;
    right: 20px;
    width: 17px;
    height: 17px;
    border-radius: 50%;
    border: 2px solid var(--line-strong);
    background: var(--panel);
  }

  .theme-opt.on .radio {
    border-color: var(--accent);
  }

  .theme-opt.on .radio:after {
    content: '';
    position: absolute;
    inset: 3px;
    border-radius: 50%;
    background: var(--accent);
  }

  .limits {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 9px;
  }

  .limit {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--panel-2);
    border: 1px solid var(--line);
  }

  .limit .tag {
    flex: 0 0 auto;
    margin-top: 1px;
  }

  .limit b {
    display: block;
    font-size: 12.8px;
    font-weight: 640;
  }

  .limit span:not(.tag) {
    display: block;
    font-size: 12.1px;
    color: var(--muted);
    line-height: 1.45;
    margin-top: 1px;
  }

  @media (max-width: 1020px) {
    .settings-grid {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 820px) {
    .theme-opts {
      grid-template-columns: 1fr;
    }

    .limits {
      grid-template-columns: 1fr;
    }
  }
</style>

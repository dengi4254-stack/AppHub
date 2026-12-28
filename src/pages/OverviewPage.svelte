<script lang="ts">
  import AppTile from '../components/AppTile.svelte';
  import Icon from '../components/Icon.svelte';
  import StatusPill from '../components/StatusPill.svelte';
  import { app } from '../lib/appState.svelte';
  import {
    CATEGORY_QUICK_PICKS,
    categoryLabel,
    formatDateTime,
    hasValue,
    licenseOrUnknown,
    maturityOrUnknown,
    RECORD_TYPE_LABELS,
    reviewFlagLabel,
    stackOrUnknown,
  } from '../lib/catalog';
  import { isActiveDownload } from '../lib/downloads';
  import { buildCatalogHash } from '../lib/router';

  let heroQuery = $state('');

  const meta = $derived(app.meta);
  const stats = $derived(meta?.stats);
  const overview = $derived(app.overview);
  const facets = $derived(overview?.facets ?? null);
  const hiddenCount = $derived(
    Math.max(0, (meta?.stats.records ?? 0) - (facets?.total ?? 0)),
  );
  const recommended = $derived(overview?.recommendations ?? []);
  const attention = $derived(overview?.attention ?? []);

  function linkCount(value: string): number {
    return facets?.link_status.find((item) => item.value === value)?.count ?? 0;
  }
  function countOf(list: { value: string; count: number }[] | undefined, value: string): number {
    return list?.find((item) => item.value === value)?.count ?? 0;
  }

  const missingDirectLinks = $derived(
    linkCount('missing_url') + linkCount('search_url') + linkCount('generic_github_url') + linkCount('catalog_aggregator_url'),
  );
  const directLinks = $derived(linkCount('repository') + linkCount('homepage'));

  const compat = $derived({
    compatible: countOf(facets?.compatibility, 'compatible'),
    likely: countOf(facets?.compatibility, 'likely_compatible'),
    needs: countOf(facets?.compatibility, 'needs_verification'),
    incompatible: countOf(facets?.compatibility, 'incompatible'),
    unknown: countOf(facets?.compatibility, 'unknown'),
  });

  const flagSummary = $derived(
    (facets?.flags ?? [])
      .map((item) => `${reviewFlagLabel(item.value)} — ${item.count}`)
      .join('; ') || 'флагов нет',
  );

  const unknownRisk = $derived(countOf(facets?.risk, 'unknown'));
  const unknownFree = $derived(countOf(facets?.free_status, 'unknown'));
  const activeDownloads = $derived(app.downloads.filter((task) => isActiveDownload(task.status)).length);
  const queueSummary = $derived(app.queueState?.summary ?? null);
  const updatesText = $derived(
    app.updatesReport
      ? `доступно обновлений: ${app.updatesReport.available}`
      : 'обновления не проверялись',
  );
  const packagesSummary = $derived(
    (app.packageInfo?.count ?? 0) === 0
      ? `индекс пакетов пуст (0) — скачивать и устанавливать пока нечего; движок проверен на тестовых пакетах · установлено через App Hub: ${app.installedApps.length} · ${updatesText}`
      : `в индексе пакетов ${app.packageInfo?.count} · загрузок в истории ${app.downloads.length}${activeDownloads > 0 ? ` (выполняется ${activeDownloads})` : ''} · установлено через App Hub: ${app.installedApps.length} · ${updatesText}`,
  );
  const queueText = $derived(
    queueSummary
      ? `в очереди: ожидает ${queueSummary.pending} · выполняется ${queueSummary.active} · готово ${queueSummary.completed}${queueSummary.unverified > 0 ? ` · с замечаниями ${queueSummary.unverified}` : ''}${queueSummary.failed > 0 ? ` · ошибок ${queueSummary.failed}` : ''}`
      : 'очередь недоступна',
  );

  function submitHero(event: SubmitEvent): void {
    event.preventDefault();
    const query = heroQuery.trim();
    location.hash = buildCatalogHash(query ? { q: query } : {});
  }
</script>

<div class="page-enter">
  <section class="hero" aria-labelledby="overview-title">
    <h1 id="overview-title">Добро пожаловать в App Hub</h1>
    <p>
      Локальный каталог Windows-приложений из подборки Rust. Найдите программу, изучите честные
      данные каталога, добавьте её в очередь и подтвердите план — установка, обновление и удаление без
      скрытых действий.
    </p>
    <form class="hero-search" role="search" onsubmit={submitHero}>
      <Icon name="search" />
      <input
        bind:value={heroQuery}
        type="search"
        placeholder="Поиск программ, функций и инструментов…"
        aria-label="Поиск по каталогу"
        autocomplete="off"
      />
      <button class="btn primary hero-go" type="submit">Найти</button>
    </form>
    <div class="chips" aria-label="Быстрые переходы в категории">
      <span class="chips-label">Например:</span>
      {#each CATEGORY_QUICK_PICKS as slug (slug)}
        <a class="chip" href={buildCatalogHash({ category: slug })}>{categoryLabel(slug)}</a>
      {/each}
      <a class="chip" href={buildCatalogHash({ status: 'catalog_checked_edition_2' })}>
        Проверено редакцией 2
      </a>
    </div>
  </section>

  {#if stats}
    <div class="stats" aria-label="Сводка каталога">
      <div class="stat">
        <b>{facets?.total ?? 0}</b>
        <span>доступно для установки</span>
        <small>
          из {stats.records} записей каталога Edition 2 · {hiddenCount} без пакетов скрыты
        </small>
      </div>
      <div class="stat">
        <b>{countOf(facets?.record_types, 'application')}</b>
        <span>приложений</span>
        <small>
          ещё {countOf(facets?.record_types, 'ecosystem_tool')} инструментов экосистемы · только
          записи с пакетами в индексе
        </small>
      </div>
      <div class="stat">
        <b>{countOf(facets?.verification_status, 'catalog_checked_edition_2')}</b>
        <span>проверено редакцией 2</span>
        <small>
          остальные: {countOf(facets?.verification_status, 'catalog_only')} только каталог,
          {countOf(facets?.verification_status, 'ecosystem_reference')} инструменты экосистемы
        </small>
      </div>
      <div class="stat">
        <b>{app.installedApps.length}</b>
        <span>установлено через App Hub</span>
        <small>
          {#if app.installedApps.length === 0}
            установка после подтверждения готова; в индексе пакетов {app.packageInfo?.count ?? 0}
          {:else}
            Portable, EXE и MSI · операций установки: {app.installs.length} · {updatesText}
          {/if}
        </small>
      </div>
    </div>
  {/if}

  <div class="section-head">
    <h2>Рекомендуем начать</h2>
    <span>Проверено редакцией 2 · без флага изменения оболочки · порядок каталога</span>
  </div>

  {#if recommended.length > 0}
    <div class="grid3">
      {#each recommended as item (item.id)}
        <a class="rec" href={`#card/${item.id}`}>
          <div class="rec-top">
            <AppTile id={item.id} name={item.name} />
            <div class="rec-name">
              <h3>{item.name}</h3>
              <div class="sub">
                {RECORD_TYPE_LABELS[item.record_type] ?? item.record_type} · {item.categories
                  .map(categoryLabel)
                  .join(' · ')}
              </div>
            </div>
          </div>
          <p>{item.summary || 'Описание в каталоге отсутствует.'}</p>
          <div class="meta">
            {#if hasValue(item.stack_raw)}<span class="tag">{stackOrUnknown(item)}</span>{/if}
            {#if hasValue(item.license)}<span class="tag">{licenseOrUnknown(item)}</span>{/if}
            {#if hasValue(item.maturity)}<span class="tag">{maturityOrUnknown(item)}</span>{/if}
          </div>
          <div class="rec-foot">
            <StatusPill status={item.verification_status} />
            <span class="more">Подробнее <Icon name="arrow" class="ic-sm" /></span>
          </div>
        </a>
      {/each}
    </div>
  {:else}
    <div class="panel empty">В каталоге нет записей, подходящих под условия подборки.</div>
  {/if}

  <div class="split">
    <section class="panel" aria-labelledby="attention-title">
      <div class="panel-h">
        <span id="attention-title">Требуют внимания</span>
        <small>review_flags — эвристики, не оценка риска</small>
      </div>
      {#each attention as item (item.id)}
        <a class="attn" href={`#card/${item.id}`}>
          <AppTile id={item.id} name={item.name} size="sm" />
          <div class="txt">
            <b>{item.name}</b>
            <small>{item.review_flags.map(reviewFlagLabel).join(' · ')}</small>
          </div>
          <StatusPill status={item.verification_status} short />
        </a>
      {/each}
      {#if attention.length === 0}
        <div class="empty">Записей с такими флагами нет.</div>
      {/if}
    </section>

    <section class="panel" aria-labelledby="data-title">
      <div class="panel-h">
        <span id="data-title">Что известно о данных</span>
        <small>ограничения черновика</small>
      </div>
      <div class="data-rows">
        <div class="data-row">
          <span class="k">Проверено ред. 2</span>
          <span class="v">{countOf(facets?.verification_status, 'catalog_checked_edition_2')} из {facets?.total ?? 0} доступных для установки</span>
        </div>
        <div class="data-row">
          <span class="k">Прямая ссылка</span>
          <span class="v">{directLinks} записей (репозиторий или офиц. сайт)</span>
        </div>
        <div class="data-row">
          <span class="k">Без прямой ссылки</span>
          <span class="v">{missingDirectLinks}: нет URL, поиск GitHub, агрегатор, generic</span>
        </div>
        <div class="data-row">
          <span class="k">Совместимость</span>
          <span class="v">
            {#if app.system?.windows.family}
              для {app.system.windows.display}: совместимо {compat.compatible} · вероятно {compat.likely} ·
              требует проверки {compat.needs} · не совместимо {compat.incompatible} · неизвестно {compat.unknown}
            {:else}
              не оценивается в браузерном предпросмотре; в приложении считается по windows.* и architectures
            {/if}
          </span>
        </div>
        <div class="data-row">
          <span class="k">Риск и бесплатность</span>
          <span class="v">
            <code class="code">risk</code> = unknown у {unknownRisk} из {stats?.records ?? 0}, <code class="code">free_status</code>
            = unknown у {unknownFree} — не классифицированы
          </span>
        </div>
        <div class="data-row">
          <span class="k">Флаги проверки</span>
          <span class="v">{flagSummary}</span>
        </div>
        <div class="data-row">
          <span class="k">Скриншоты и пакеты</span>
          <span class="v">не заполнены — показаны честные заглушки</span>
        </div>
        <div class="data-row">
          <span class="k">Пакеты и загрузки</span>
          <span class="v">{packagesSummary}</span>
        </div>
        <div class="data-row">
          <span class="k">Очередь и обновления</span>
          <span class="v">{queueText} · {updatesText} · план очереди требует явного подтверждения</span>
        </div>
        <div class="data-row">
          <span class="k">Хранилище</span>
          <span class="v">
            {#if meta?.storage === 'sqlite'}
              SQLite · схема БД v{meta.db_schema_version} · импорт {formatDateTime(meta.imported_at)}
            {:else}
              браузерный предпросмотр (без SQLite; в приложении — SQLite)
            {/if}
          </span>
        </div>
      </div>
      <div class="data-note">
        <div class="notice gray">
          <Icon name="info" class="ic-sm" />
          <div>
            Названия, описания, лицензии и findings редакции 2 взяты из
            <code class="code">catalog/apps.json</code>; поиск, фильтры и фасеты считает ядро каталога.
            Это не гарантия совместимости или бесплатности: проверка совместимости идёт только по
            заполненным полям черновика, а обновления сравниваются с локальным индексом пакетов.
          </div>
        </div>
      </div>
    </section>
  </div>
</div>

<style>
  .hero {
    padding: 26px 28px 24px;
    border-radius: 20px;
    background: linear-gradient(135deg, var(--hero-from) 0%, var(--hero-mid) 55%, var(--hero-to) 100%);
    border: 1px solid var(--hero-border);
    box-shadow: var(--shadow-md);
    position: relative;
    overflow: hidden;
  }

  .hero:after {
    content: '';
    position: absolute;
    right: -90px;
    top: -120px;
    width: 330px;
    height: 330px;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(56, 189, 248, 0.18), transparent 65%);
    pointer-events: none;
  }

  .hero h1 {
    margin: 0 0 6px;
    font-size: 27px;
    line-height: 1.18;
    letter-spacing: -0.025em;
    font-weight: 680;
  }

  .hero p {
    margin: 0;
    color: var(--muted);
    font-size: 13.5px;
    max-width: 680px;
  }

  .hero-search {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 54px;
    background: var(--input-bg);
    border: 1px solid var(--line-strong);
    border-radius: 14px;
    padding: 0 8px 0 14px;
    margin-top: 18px;
    max-width: 760px;
    box-shadow: 0 6px 18px rgba(37, 99, 235, 0.07);
    position: relative;
    z-index: 1;
  }

  .hero-search:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 4px var(--ring);
  }

  .hero-search > :global(.ic) {
    color: var(--muted);
  }

  .hero-search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    font-size: 15px;
    background: transparent;
    color: var(--ink);
  }

  .hero-search input::placeholder {
    color: var(--soft);
  }

  .hero-go {
    padding: 9px 18px;
    border-radius: 10px;
    flex: 0 0 auto;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 7px;
    margin-top: 12px;
    position: relative;
    z-index: 1;
  }

  .chips-label {
    font-size: 12px;
    color: var(--soft);
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 13px;
    margin-top: 16px;
  }

  .stat {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 14px;
    padding: 13px 15px;
    box-shadow: var(--shadow-sm);
  }

  .stat b {
    display: block;
    font-size: 21px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .stat span {
    display: block;
    font-size: 11.8px;
    color: var(--muted);
    margin-top: 1px;
  }

  .stat small {
    display: block;
    font-size: 11px;
    color: var(--soft);
    margin-top: 4px;
    line-height: 1.35;
  }

  .grid3 {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 15px;
  }

  .rec {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 18px;
    padding: 17px 17px 15px;
    box-shadow: 0 6px 18px rgba(15, 23, 42, 0.045);
    display: flex;
    flex-direction: column;
    gap: 9px;
    text-align: left;
    transition:
      transform 0.15s,
      box-shadow 0.15s,
      border-color 0.15s;
    min-width: 0;
  }

  .rec:hover {
    transform: translateY(-2px);
    box-shadow: var(--shadow-lg);
    border-color: var(--accent-border);
  }

  .rec-top {
    display: flex;
    align-items: center;
    gap: 11px;
    min-width: 0;
  }

  .rec-name {
    min-width: 0;
  }

  .rec h3 {
    margin: 0;
    font-size: 15.5px;
    font-weight: 660;
    letter-spacing: -0.01em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rec .sub {
    font-size: 11.5px;
    color: var(--muted);
    margin-top: 1px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rec p {
    margin: 0;
    font-size: 12.8px;
    color: var(--ink-2);
    line-height: 1.45;
    min-height: 56px;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }

  .rec-foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: auto;
    padding-top: 4px;
  }

  .more {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    color: var(--accent-ink);
    font-size: 12.5px;
    font-weight: 600;
  }

  .split {
    display: grid;
    grid-template-columns: 1.1fr 0.9fr;
    gap: 15px;
    align-items: start;
    margin-top: 24px;
  }

  .attn {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 11px 16px;
    width: 100%;
    border-bottom: 1px solid var(--line-2);
    text-align: left;
    transition: background 0.12s;
  }

  .attn:last-child {
    border-bottom: 0;
  }

  .attn:hover {
    background: var(--row-hover);
  }

  .attn .txt {
    flex: 1;
    min-width: 0;
  }

  .attn b {
    display: block;
    font-size: 13.3px;
    font-weight: 640;
  }

  .attn small {
    display: block;
    font-size: 11.8px;
    color: var(--muted);
    margin-top: 1px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .data-rows {
    padding: 6px 16px 4px;
  }

  .data-row {
    display: flex;
    gap: 10px;
    align-items: baseline;
    padding: 7px 0;
    border-bottom: 1px dashed var(--line-2);
    font-size: 12.3px;
  }

  .data-row:last-child {
    border-bottom: 0;
  }

  .data-row .k {
    color: var(--muted);
    width: 138px;
    flex: 0 0 138px;
  }

  .data-row .v {
    font-weight: 540;
    color: var(--ink-2);
    min-width: 0;
  }

  .data-note {
    padding: 4px 16px 15px;
  }

  @media (max-width: 1120px) {
    .grid3 {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @media (max-width: 980px) {
    .stats {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .split {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 720px) {
    .hero {
      padding: 20px 18px;
    }

    .hero h1 {
      font-size: 23px;
    }

    .hero-go {
      display: none;
    }

    .grid3 {
      grid-template-columns: 1fr;
    }
  }
</style>

<script lang="ts">
  import AppTile from '../components/AppTile.svelte';
  import Icon from '../components/Icon.svelte';
  import StatusPill from '../components/StatusPill.svelte';
  import { searchCatalog } from '../lib/api';
  import { app } from '../lib/appState.svelte';
  import {
    categoryLabel,
    COMPATIBILITY_LABELS,
    COMPATIBILITY_ORDER,
    COMPATIBILITY_TONE,
    FREE_STATUS_LABELS,
    FREE_STATUS_ORDER,
    hasValue,
    licenseOrUnknown,
    LINK_STATUS_LABELS,
    LINK_STATUS_ORDER,
    MATURITY_LABELS,
    MATURITY_ORDER,
    maturityOrUnknown,
    RECORD_TYPE_LABELS,
    RECORD_TYPE_ORDER,
    reviewFlagLabel,
    RISK_LABELS,
    RISK_ORDER,
    SORT_OPTIONS,
    stackOrUnknown,
    VERIFICATION_LABELS,
    VERIFICATION_ORDER,
    VERIFICATION_TONE,
  } from '../lib/catalog';
  import { buildCatalogHash, type Route } from '../lib/router';
  import type { CatalogFacets, CatalogItem, FacetCount } from '../lib/types';

  const PAGE_SIZE = 48;

  interface FilterState {
    q: string;
    status: string;
    category: string;
    type: string;
    link: string;
    compat: string;
    license: string;
    maturity: string;
    risk: string;
    free: string;
    flag: string;
    sort: string;
  }

  const EMPTY_FILTERS: FilterState = {
    q: '',
    status: '',
    category: '',
    type: '',
    link: '',
    compat: '',
    license: '',
    maturity: '',
    risk: '',
    free: '',
    flag: '',
    sort: 'catalog',
  };

  let { route }: { route: Route } = $props();

  // Фильтры живут локально и пишутся в hash через replaceState, чтобы
  // курсор в поле поиска не терялся; изменения маршрута приходят вниз (эффект).
  let filters = $state<FilterState>({ ...EMPTY_FILTERS });

  let items = $state<CatalogItem[]>([]);
  let total = $state(0);
  let facets = $state<CatalogFacets | null>(app.overview?.facets ?? null);
  let loading = $state(true);
  let loadingMore = $state(false);
  let error = $state<string | null>(null);

  let requestSeq = 0;
  let debounceTimer: ReturnType<typeof setTimeout> | undefined;

  // Параметры приходят снаружи (клик по категории, поиск в шапке, «назад»).
  $effect(() => {
    filters = {
      q: route.q ?? '',
      status: route.status ?? '',
      category: route.category ?? '',
      type: route.type ?? '',
      link: route.link ?? '',
      compat: route.compat ?? '',
      license: route.license ?? '',
      maturity: route.maturity ?? '',
      risk: route.risk ?? '',
      free: route.free ?? '',
      flag: route.flag ?? '',
      sort: route.sort ?? 'catalog',
    };
  });

  const hasActiveFilters = $derived(
    Boolean(
      filters.q.trim() ||
        filters.status ||
        filters.category ||
        filters.type ||
        filters.link ||
        filters.compat ||
        filters.license ||
        filters.maturity ||
        filters.risk ||
        filters.free ||
        filters.flag ||
        filters.sort !== 'catalog',
    ),
  );

  async function runSearch(append: boolean): Promise<void> {
    if (append && (loading || loadingMore)) return;
    const seq = ++requestSeq;
    if (append) loadingMore = true;
    else loading = true;
    error = null;
    const offset = append ? items.length : 0;
    try {
      const result = await searchCatalog({ ...filters }, PAGE_SIZE, offset);
      if (seq !== requestSeq) return;
      items = append ? [...items, ...result.items] : result.items;
      total = result.total;
      facets = result.facets;
    } catch (caught) {
      if (seq !== requestSeq) return;
      error = caught instanceof Error ? caught.message : String(caught);
      if (!append) {
        items = [];
        total = 0;
      }
    } finally {
      if (seq === requestSeq) {
        loading = false;
        loadingMore = false;
      }
    }
  }

  function scheduleSearch(): void {
    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      debounceTimer = undefined;
      void runSearch(false);
    }, 120);
  }

  // Любое изменение фильтров — новый запрос к ядру каталога.
  $effect(() => {
    // Явное чтение всех полей, чтобы эффект зависел от каждого фильтра.
    const snapshot = { ...filters };
    void snapshot;
    scheduleSearch();
    return () => {
      if (debounceTimer) clearTimeout(debounceTimer);
    };
  });

  function pushHash(): void {
    const hash = buildCatalogHash({ ...filters });
    if (location.hash !== hash) history.replaceState(null, '', hash);
  }

  function setFilter(key: keyof FilterState, value: string): void {
    filters[key] = value;
    pushHash();
  }

  function onSearchInput(event: Event): void {
    filters.q = (event.currentTarget as HTMLInputElement).value;
    pushHash();
  }

  function toggleStatus(key: string): void {
    filters.status = filters.status === key ? '' : key;
    pushHash();
  }

  function resetFilters(): void {
    filters = { ...EMPTY_FILTERS };
    pushHash();
  }

  function facetCount(list: FacetCount[] | undefined, value: string): number {
    return list?.find((item) => item.value === value)?.count ?? 0;
  }

  const statusOptions = $derived(
    VERIFICATION_ORDER.map((key) => ({
      key,
      label: VERIFICATION_LABELS[key],
      count: facetCount(facets?.verification_status, key),
    })),
  );
  const categoryOptions = $derived(
    (facets?.categories ?? [])
      .map((item) => ({ slug: item.value, label: categoryLabel(item.value), count: item.count }))
      .sort((a, b) => a.label.localeCompare(b.label, 'ru')),
  );
  const typeOptions = $derived(
    RECORD_TYPE_ORDER.map((key) => ({
      key,
      label: RECORD_TYPE_LABELS[key],
      count: facetCount(facets?.record_types, key),
    })),
  );
  const linkOptions = $derived(
    LINK_STATUS_ORDER.map((key) => ({
      key,
      label: LINK_STATUS_LABELS[key],
      count: facetCount(facets?.link_status, key),
    })),
  );
  const compatOptions = $derived(
    COMPATIBILITY_ORDER.map((key) => ({
      key,
      label: COMPATIBILITY_LABELS[key],
      count: facetCount(facets?.compatibility, key),
    })),
  );
  const licenseOptions = $derived(
    (facets?.licenses ?? []).map((item) => ({
      value: item.value,
      label: item.value === 'unknown' ? 'Не указана' : item.value,
      count: item.count,
    })),
  );
  const maturityOptions = $derived(
    MATURITY_ORDER.map((key) => ({
      key,
      label: MATURITY_LABELS[key] ?? key,
      count: facetCount(facets?.maturity, key),
    })),
  );
  const riskOptions = $derived(
    RISK_ORDER.map((key) => ({
      key,
      label: RISK_LABELS[key] ?? key,
      count: facetCount(facets?.risk, key),
    })),
  );
  const freeOptions = $derived(
    FREE_STATUS_ORDER.map((key) => ({
      key,
      label: FREE_STATUS_LABELS[key] ?? key,
      count: facetCount(facets?.free_status, key),
    })),
  );
  const flagOptions = $derived(
    (facets?.flags ?? []).map((item) => ({
      value: item.value,
      label: reviewFlagLabel(item.value),
      count: item.count,
    })),
  );

  const compatCounts = $derived({
    compatible: facetCount(facets?.compatibility, 'compatible'),
    likely: facetCount(facets?.compatibility, 'likely_compatible'),
    needs: facetCount(facets?.compatibility, 'needs_verification'),
    incompatible: facetCount(facets?.compatibility, 'incompatible'),
    unknown: facetCount(facets?.compatibility, 'unknown'),
  });

  const unfilledFilterSelected = $derived(
    (filters.compat !== '' && facetCount(facets?.compatibility, filters.compat) === 0) ||
      (filters.risk !== '' && facetCount(facets?.risk, filters.risk) === 0) ||
      (filters.free !== '' && facetCount(facets?.free_status, filters.free) === 0),
  );
</script>

<div class="page-enter">
  <div class="page-title">
    <div>
      <h1>Каталог</h1>
      <p>
        Черновик каталога Edition 2{app.meta ? ` · ${app.meta.catalog_version}` : ''} · доступно для
        установки: {facets?.total ?? '—'} из {app.meta?.stats.records ?? '—'} записей каталога · записи
        без пакетов скрыты из каталога и поиска · поиск и фильтры выполняет ядро каталога
        {app.meta?.storage === 'sqlite' ? ' (SQLite)' : ' (браузерный предпросмотр)'}
      </p>
    </div>
    {#if hasActiveFilters}
      <div class="page-actions">
        <button class="btn ghost sm" type="button" onclick={resetFilters}>
          <Icon name="filter" class="ic-sm" />Сбросить фильтры
        </button>
      </div>
    {/if}
  </div>

  <div class="filterbar">
    <div class="search-row">
      <label class="cat-search">
        <Icon name="search" class="ic-sm" />
        <input
          value={filters.q}
          oninput={onSearchInput}
          type="search"
          placeholder="Название, описание, стек, лицензия, категория, findings…"
          aria-label="Поиск по каталогу"
          autocomplete="off"
        />
      </label>
      <label class="cat-select sort-select">
        <span>Сортировка</span>
        <select
          value={filters.sort}
          onchange={(event) => setFilter('sort', event.currentTarget.value)}
          aria-label="Сортировка"
        >
          {#each SORT_OPTIONS as option (option.value)}
            <option value={option.value}>{option.label}</option>
          {/each}
        </select>
      </label>
    </div>

    <div class="filter-row" role="group" aria-label="Статус проверки">
      <button
        class={`fbtn ${filters.status === '' ? 'on' : ''}`}
        type="button"
        onclick={() => toggleStatus('')}
        aria-pressed={filters.status === ''}
      >
        Все <span class="c">{facets?.total ?? 0}</span>
      </button>
      {#each statusOptions as option (option.key)}
        <button
          class={`fbtn ${filters.status === option.key ? 'on' : ''}`}
          type="button"
          onclick={() => toggleStatus(option.key)}
          aria-pressed={filters.status === option.key}
        >
          {option.label} <span class="c">{option.count}</span>
        </button>
      {/each}
    </div>

    <div class="filter-row" aria-label="Основные фильтры">
      <label class="cat-select">
        <span>Категория</span>
        <select
          value={filters.category}
          onchange={(event) => setFilter('category', event.currentTarget.value)}
          aria-label="Категория"
        >
          <option value="">Все категории</option>
          {#each categoryOptions as option (option.slug)}
            <option value={option.slug}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
      <label class="cat-select">
        <span>Тип записи</span>
        <select
          value={filters.type}
          onchange={(event) => setFilter('type', event.currentTarget.value)}
          aria-label="Тип записи"
        >
          <option value="">Все типы</option>
          {#each typeOptions as option (option.key)}
            <option value={option.key}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
      <label class="cat-select">
        <span>Источник</span>
        <select
          value={filters.link}
          onchange={(event) => setFilter('link', event.currentTarget.value)}
          aria-label="Статус ссылки на источник"
        >
          <option value="">Любой источник</option>
          {#each linkOptions as option (option.key)}
            <option value={option.key}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
      <label class="cat-select">
        <span>Флаг проверки</span>
        <select
          value={filters.flag}
          onchange={(event) => setFilter('flag', event.currentTarget.value)}
          aria-label="Эвристический флаг для ручной проверки"
        >
          <option value="">Все записи</option>
          {#each flagOptions as option (option.value)}
            <option value={option.value}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
    </div>

    <div class="filter-row" aria-label="Совместимость, лицензия, зрелость и риск">
      <label class="cat-select">
        <span>Совместимость</span>
        <select
          value={filters.compat}
          onchange={(event) => setFilter('compat', event.currentTarget.value)}
          aria-label="Совместимость с текущей системой"
        >
          <option value="">Любая</option>
          {#each compatOptions as option (option.key)}
            <option value={option.key}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
      <label class="cat-select">
        <span>Лицензия</span>
        <select
          value={filters.license}
          onchange={(event) => setFilter('license', event.currentTarget.value)}
          aria-label="Лицензия"
        >
          <option value="">Любая</option>
          {#each licenseOptions as option (option.value)}
            <option value={option.value}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
      <label class="cat-select">
        <span>Зрелость</span>
        <select
          value={filters.maturity}
          onchange={(event) => setFilter('maturity', event.currentTarget.value)}
          aria-label="Зрелость (редакционная оценка каталога)"
        >
          <option value="">Любая</option>
          {#each maturityOptions as option (option.key)}
            <option value={option.key}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
      <label class="cat-select">
        <span>Риск</span>
        <select
          value={filters.risk}
          onchange={(event) => setFilter('risk', event.currentTarget.value)}
          aria-label="Риск"
        >
          <option value="">Любой</option>
          {#each riskOptions as option (option.key)}
            <option value={option.key}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
      <label class="cat-select">
        <span>Бесплатность</span>
        <select
          value={filters.free}
          onchange={(event) => setFilter('free', event.currentTarget.value)}
          aria-label="Бесплатность"
        >
          <option value="">Любая</option>
          {#each freeOptions as option (option.key)}
            <option value={option.key}>{option.label} · {option.count}</option>
          {/each}
        </select>
      </label>
    </div>
  </div>

  <p class="list-note" aria-live="polite">
    Найдено: <b>{total}</b> из {facets?.total ?? 0} доступных для установки
    {#if hasActiveFilters}
      <span class="active-note">· фильтры активны</span>
    {/if}
    {#if loading && items.length > 0}
      <span class="active-note">· обновляем…</span>
    {/if}
  </p>

  <p class="compat-note">
    <Icon name="info" class="ic-sm" />
    <span>
      {#if app.system?.windows.family}
        Совместимость для текущей системы ({app.system.windows.display}):
        <b>Совместимо</b> {compatCounts.compatible} · <b>Вероятно совместимо</b> {compatCounts.likely} ·
        <b>Требует проверки</b> {compatCounts.needs} · <b>Не совместимо</b> {compatCounts.incompatible} ·
        <b>Неизвестно</b> {compatCounts.unknown}.
      {:else}
        Совместимость не оценивается: целевая ОС не определена (браузерный предпросмотр); в приложении
        Tauri статус считается по полям <code class="code">windows.*</code> и
        <code class="code">architectures</code> для вашей Windows.
      {/if}
      {#if compatCounts.compatible + compatCounts.likely === 0}
        Положительных статусов нет: поля <code class="code">windows.*</code> в черновике не заполнены
        (unknown у всех записей){#if compatCounts.needs + compatCounts.incompatible > 0}; «Требует проверки» и «Не совместимо» основаны только на упомянутой в каталоге архитектуре{/if}.
      {/if}
      Это расчёт App Hub по данным каталога, а не проверка запуском.
    </span>
  </p>

  {#if error}
    <div class="panel empty" role="alert">
      <div class="empty-icon"><Icon name="alert" /></div>
      <h3>Не удалось выполнить запрос к каталогу</h3>
      <p>{error}</p>
      <button class="btn primary" type="button" onclick={() => runSearch(false)}>Повторить</button>
    </div>
  {:else if loading && items.length === 0}
    <div class="panel loading-row" role="status" aria-live="polite">
      <span class="spinner-sm" aria-hidden="true"></span> Запрос к ядру каталога…
    </div>
  {:else if items.length === 0}
    <div class="panel empty">
      <div class="empty-icon"><Icon name="search" /></div>
      <h3>Ничего не найдено</h3>
      <p>
        {#if filters.q.trim()}
          По запросу «{filters.q.trim()}» нет записей с выбранными фильтрами.
        {:else}
          С выбранными фильтрами записей нет.
        {/if}
        Попробуйте изменить запрос или сбросить условия.
      </p>
      {#if unfilledFilterSelected}
        <p class="tiny empty-hint">
          Выбран фильтр по значению, которого нет в черновике каталога: поля
          <code class="code">windows.*</code>, <code class="code">risk</code> и
          <code class="code">free_status</code> пока не заполнены. Фильтр вернёт записи после того, как
          данные появятся в каталоге.
        </p>
      {/if}
      <button class="btn primary" type="button" onclick={resetFilters}>Сбросить фильтры</button>
    </div>
  {:else}
    <div class="cat-list" aria-busy={loading}>
      {#each items as hit (hit.app.id)}
        <a class="cat-row" href={`#card/${hit.app.id}`}>
          <AppTile id={hit.app.id} name={hit.app.name} size="sm" />
          <div class="cat-main">
            <div class="cat-top">
              <b>{hit.app.name}</b>
              <span class="cat-id">{hit.app.id}</span>
              {#if hit.app.record_type !== 'application'}
                <span class="tag">{RECORD_TYPE_LABELS[hit.app.record_type] ?? hit.app.record_type}</span>
              {/if}
              {#if hit.compatibility.status !== 'unknown'}
                <span
                  class={`tag ${COMPATIBILITY_TONE[hit.compatibility.status]}`}
                  title={hit.compatibility.reasons.join(' ')}
                >
                  {COMPATIBILITY_LABELS[hit.compatibility.status]}
                </span>
              {/if}
            </div>
            <p class="cat-summary">
              {hit.app.summary.trim()
                ? hit.app.summary
                : 'Описание в каталоге отсутствует — запись есть только по имени.'}
            </p>
            <div class="cat-meta">
              {#each hit.app.categories as slug (slug)}
                <span class="tag plain">{categoryLabel(slug)}</span>
              {/each}
              {#if hit.app.categories.length === 0}
                <span class="tag plain">Категория не назначена</span>
              {/if}
              {#if hasValue(hit.app.stack_raw)}
                <span class="tag">{stackOrUnknown(hit.app)}</span>
              {/if}
              {#if hasValue(hit.app.license)}
                <span class="tag">{licenseOrUnknown(hit.app)}</span>
              {/if}
              {#if hasValue(hit.app.maturity)}
                <span class="tag">{maturityOrUnknown(hit.app)}</span>
              {/if}
            </div>
          </div>
          <div class="cat-side">
            {#if VERIFICATION_TONE[hit.app.verification_status]}
              <StatusPill status={hit.app.verification_status} short />
            {/if}
            <Icon name="arrow" class="ic-sm cat-arrow" />
          </div>
        </a>
      {/each}
    </div>

    {#if items.length < total}
      <div class="more-wrap">
        <button
          class="btn ghost"
          type="button"
          onclick={() => runSearch(true)}
          disabled={loadingMore || loading}
        >
          {#if loadingMore}
            Загружаем…
          {:else}
            Показать ещё {Math.min(PAGE_SIZE, total - items.length)} из {total - items.length}
          {/if}
        </button>
        <span class="tiny">Показано {items.length} из {total}</span>
      </div>
    {/if}
  {/if}
</div>

<style>
  .filterbar {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-bottom: 11px;
  }

  .search-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 9px;
  }

  .cat-search {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 44px;
    background: var(--input-bg);
    border: 1px solid var(--line-strong);
    border-radius: 12px;
    padding: 0 13px;
    color: var(--muted);
    flex: 1 1 420px;
    max-width: 760px;
    min-width: 0;
  }

  .cat-search:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 4px var(--ring);
  }

  .cat-search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    font-size: 14px;
    color: var(--ink);
  }

  .cat-search input::placeholder {
    color: var(--soft);
  }

  .filter-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 7px;
  }

  .cat-select {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 0 4px 0 11px;
    height: 36px;
    font-size: 12.3px;
    color: var(--muted);
    min-width: 0;
    max-width: 100%;
  }

  .cat-select:focus-within {
    border-color: var(--accent-border);
    box-shadow: 0 0 0 3px var(--ring);
  }

  .cat-select select {
    border: 0;
    outline: 0;
    background: transparent;
    font-size: 12.6px;
    color: var(--ink-2);
    font-weight: 560;
    height: 32px;
    max-width: 300px;
    min-width: 0;
    text-overflow: ellipsis;
  }

  .sort-select {
    flex: 0 0 auto;
  }

  .list-note {
    font-size: 12.4px;
    color: var(--muted);
    margin: 0 2px 8px;
  }

  .list-note b {
    color: var(--ink-2);
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .active-note {
    color: var(--accent-ink);
  }

  .compat-note {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin: 0 0 12px;
    padding: 8px 11px;
    border: 1px solid var(--line);
    background: var(--panel-2);
    border-radius: 10px;
    font-size: 11.8px;
    line-height: 1.5;
    color: var(--muted);
  }

  .compat-note :global(.ic) {
    flex: 0 0 auto;
    margin-top: 1px;
    color: var(--soft);
  }

  .compat-note b {
    color: var(--ink-2);
    font-weight: 620;
  }

  .loading-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 18px 20px;
    font-size: 13px;
    color: var(--muted);
  }

  .spinner-sm {
    width: 17px;
    height: 17px;
    flex: 0 0 17px;
    border-radius: 50%;
    border: 2px solid var(--line);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }

  .empty-hint {
    max-width: 560px;
    margin: 0 auto 14px;
  }

  .cat-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    transition: opacity 0.15s;
  }

  .cat-list[aria-busy='true'] {
    opacity: 0.72;
  }

  .cat-row {
    display: flex;
    align-items: flex-start;
    gap: 13px;
    padding: 13px 15px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 14px;
    box-shadow: var(--shadow-sm);
    transition:
      border-color 0.15s,
      box-shadow 0.15s,
      transform 0.15s;
    min-width: 0;
  }

  .cat-row:hover {
    border-color: var(--accent-border);
    box-shadow: var(--shadow-md);
    transform: translateY(-1px);
  }

  .cat-main {
    flex: 1;
    min-width: 0;
  }

  .cat-top {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 6px 8px;
  }

  .cat-top b {
    font-size: 14.5px;
    font-weight: 660;
    letter-spacing: -0.01em;
    color: var(--ink);
  }

  .cat-id {
    font-family: var(--mono);
    font-size: 11px;
    color: var(--soft);
  }

  .cat-summary {
    margin: 3px 0 0;
    font-size: 12.7px;
    line-height: 1.45;
    color: var(--ink-2);
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .cat-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-top: 8px;
  }

  .cat-side {
    display: flex;
    align-items: center;
    gap: 9px;
    flex: 0 0 auto;
    padding-top: 3px;
  }

  .cat-side :global(.cat-arrow) {
    color: var(--soft);
  }

  .cat-row:hover :global(.cat-arrow) {
    color: var(--accent-ink);
  }

  .more-wrap {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 18px 0 4px;
  }

  .more-wrap .tiny {
    margin: 0;
  }

  @media (max-width: 720px) {
    .cat-side {
      flex-direction: column;
      align-items: flex-end;
    }

    .cat-select select {
      max-width: 210px;
    }
  }
</style>

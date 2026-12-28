<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import { app } from '../lib/appState.svelte';
  import { categoryLabel } from '../lib/catalog';
  import { buildCatalogHash } from '../lib/router';

  const counts = $derived(
    (app.overview?.categories ?? [])
      .map((item) => ({ ...item, label: categoryLabel(item.slug) }))
      .sort((a, b) => b.count - a.count || a.label.localeCompare(b.label, 'ru')),
  );
  const totalLinks = $derived(counts.reduce((sum, item) => sum + item.count, 0));
  const maxCount = $derived(counts[0]?.count ?? 1);
</script>

<div class="page-enter">
  <div class="page-title">
    <div>
      <h1>Категории</h1>
      <p>
        Категории вычисляются из поля <code class="code">categories</code> записей каталога.
        Количество и примеры считает ядро каталога{app.meta?.storage === 'sqlite' ? ' (SQLite)' : ''}; одна
        запись может относиться к нескольким категориям.
      </p>
    </div>
  </div>

  <div class="cat-grid">
    {#each counts as item (item.slug)}
      <a class="cat-card" href={buildCatalogHash({ category: item.slug })}>
        <div class="cc-head">
          <div class="cc-icon"><Icon name="layers" /></div>
          <div class="cc-title">
            <h3>{item.label}</h3>
            <span class="mono">{item.slug}</span>
          </div>
          <b class="cc-count">{item.count}</b>
        </div>
        <div class="cc-bar" aria-hidden="true">
          <i style={`width:${Math.max(4, Math.round((item.count / maxCount) * 100))}%`}></i>
        </div>
        <p class="cc-examples">
          {#each item.examples as name, index (name + index)}
            {#if index > 0}<span class="dot-sep">·</span>{/if}{name}
          {/each}
          {#if item.count > item.examples.length}
            <span class="more-note">и ещё {item.count - item.examples.length}</span>
          {/if}
        </p>
        <span class="cc-link">Открыть в каталоге <Icon name="arrow" class="ic-sm" /></span>
      </a>
    {/each}
  </div>

  {#if counts.length > 0}
    <p class="tiny categories-foot">
      Всего категорий: {counts.length} · распределений по категориям: {totalLinks} (у записей может
      быть несколько категорий) · доступно для установки записей: {app.overview?.facets.total ?? 0}.
    </p>
  {/if}
</div>

<style>
  .cat-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 14px;
  }

  .cat-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 16px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 16px;
    box-shadow: var(--shadow-sm);
    transition:
      border-color 0.15s,
      box-shadow 0.15s,
      transform 0.15s;
    min-width: 0;
  }

  .cat-card:hover {
    border-color: var(--accent-border);
    box-shadow: var(--shadow-md);
    transform: translateY(-2px);
  }

  .cc-head {
    display: flex;
    align-items: center;
    gap: 11px;
    min-width: 0;
  }

  .cc-icon {
    width: 38px;
    height: 38px;
    flex: 0 0 38px;
    border-radius: 11px;
    display: grid;
    place-items: center;
    background: var(--accent-bg);
    color: var(--accent-ink);
  }

  .cc-title {
    flex: 1;
    min-width: 0;
  }

  .cc-title h3 {
    margin: 0;
    font-size: 14px;
    font-weight: 650;
    letter-spacing: -0.01em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cc-title span {
    display: block;
    font-size: 10.5px;
    color: var(--soft);
    margin-top: 1px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cc-count {
    font-size: 20px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--ink);
    font-variant-numeric: tabular-nums;
  }

  .cc-bar {
    height: 5px;
    border-radius: 99px;
    background: var(--panel-3);
    overflow: hidden;
  }

  .cc-bar i {
    display: block;
    height: 100%;
    border-radius: 99px;
    background: linear-gradient(90deg, var(--accent-solid), #38bdf8);
  }

  .cc-examples {
    margin: 0;
    font-size: 12.3px;
    color: var(--ink-2);
    line-height: 1.5;
    min-height: 37px;
  }

  .dot-sep {
    color: var(--soft);
    margin: 0 3px;
  }

  .more-note {
    color: var(--muted);
    margin-left: 5px;
    white-space: nowrap;
  }

  .cc-link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 12.3px;
    font-weight: 620;
    color: var(--accent-ink);
    margin-top: auto;
  }

  .categories-foot {
    margin-top: 16px;
    padding: 0 2px;
  }

  @media (max-width: 1120px) {
    .cat-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }

  @media (max-width: 720px) {
    .cat-grid {
      grid-template-columns: 1fr;
    }
  }
</style>

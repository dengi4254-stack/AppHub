<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';
  import { app } from '../lib/appState.svelte';
  import { buildCatalogHash } from '../lib/router';

  let {
    crumbs = [],
  }: { crumbs?: { label: string; href?: string }[] } = $props();

  let query = $state('');
  let searchEl = $state<HTMLInputElement | undefined>();

  function submitSearch(event: SubmitEvent): void {
    event.preventDefault();
    const value = query.trim();
    if (!value) return;
    location.hash = buildCatalogHash({ q: value });
    query = '';
  }

  async function toggleTheme(): Promise<void> {
    const next = app.resolvedTheme === 'dark' ? 'light' : 'dark';
    try {
      await app.setTheme(next);
    } catch (error) {
      console.error(error);
    }
  }

  onMount(() => {
    const onKeydown = (event: KeyboardEvent): void => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        searchEl?.focus();
        searchEl?.select();
      }
    };
    window.addEventListener('keydown', onKeydown);
    return () => window.removeEventListener('keydown', onKeydown);
  });

  const osChip = $derived.by(() => {
    const info = app.system;
    if (!info) return 'Определение ОС…';
    if (info.source === 'browser') return 'Браузерный предпросмотр';
    return [info.os, info.version, info.architecture ?? info.bitness].filter(Boolean).join(' · ');
  });

  const themeActionLabel = $derived(
    app.resolvedTheme === 'dark' ? 'Включить светлую тему' : 'Включить тёмную тему',
  );
</script>

<header class="topbar">
  <nav class="crumbs" aria-label="Хлебные крошки">
    {#each crumbs as crumb, index (crumb.label + index)}
      {#if index > 0}<span class="sep" aria-hidden="true">/</span>{/if}
      {#if crumb.href}
        <a href={crumb.href}>{crumb.label}</a>
      {:else}
        <b>{crumb.label}</b>
      {/if}
    {/each}
  </nav>

  <form class="top-search" role="search" onsubmit={submitSearch}>
    <Icon name="search" class="ic-sm" />
    <input
      bind:this={searchEl}
      bind:value={query}
      type="search"
      placeholder="Поиск по каталогу…"
      aria-label="Поиск по каталогу"
      autocomplete="off"
    />
    <kbd>Ctrl K</kbd>
  </form>

  <div class="tools">
    {#if app.system?.edition}
      <span class="os-chip" title={`${app.system.os} ${app.system.edition}`}>{osChip}</span>
    {:else}
      <span class="os-chip">{osChip}</span>
    {/if}
    <span class="proto-tag" title="Прототип: проверенные пакеты (zoxide, FilesMate), проверка обновлений по локальному индексу, очередь и уведомление об обновлении App Hub. Сборка без подписи Authenticode.">
      прототип
    </span>
    <button class="icon-btn" type="button" onclick={toggleTheme} title={themeActionLabel} aria-label={themeActionLabel}>
      <Icon name={app.resolvedTheme === 'dark' ? 'sun' : 'moon'} />
    </button>
  </div>
</header>

<style>
  .topbar {
    display: flex;
    align-items: center;
    gap: 14px;
    height: 64px;
    padding: 0 30px;
    background: var(--topbar-bg);
    backdrop-filter: blur(14px);
    border-bottom: 1px solid var(--line);
    position: sticky;
    top: 0;
    z-index: 9;
  }

  .crumbs {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12.5px;
    color: var(--muted);
    flex: 0 1 auto;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
  }

  .crumbs b {
    color: var(--ink-2);
    font-weight: 620;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .crumbs a {
    color: var(--muted);
    font-weight: 540;
  }

  .crumbs a:hover {
    color: var(--accent-ink);
  }

  .sep {
    color: var(--soft);
  }

  .top-search {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 8px;
    background: var(--input-bg);
    border: 1px solid var(--line);
    border-radius: 11px;
    padding: 0 11px;
    height: 38px;
    width: 300px;
    max-width: 100%;
    box-shadow: 0 1px 2px rgba(15, 23, 42, 0.03);
    color: var(--soft);
  }

  .top-search:focus-within {
    border-color: var(--accent-border);
    box-shadow: 0 0 0 4px var(--ring);
  }

  .top-search input {
    border: 0;
    outline: 0;
    background: transparent;
    font-size: 13px;
    width: 100%;
    min-width: 0;
    color: var(--ink);
  }

  .top-search input::placeholder {
    color: var(--soft);
  }

  .top-search input::-webkit-search-cancel-button {
    cursor: pointer;
  }

  .top-search kbd {
    font: 11px var(--mono);
    color: var(--muted);
    border: 1px solid var(--line);
    border-radius: 5px;
    padding: 0 5px;
    background: var(--kbd-bg);
    white-space: nowrap;
  }

  .tools {
    display: flex;
    align-items: center;
    gap: 9px;
    flex: 0 0 auto;
  }

  .os-chip {
    font-size: 11.5px;
    color: var(--muted);
    border: 1px solid var(--line);
    background: var(--panel-2);
    border-radius: 999px;
    padding: 4px 10px;
    white-space: nowrap;
  }

  .proto-tag {
    font-size: 11px;
    font-weight: 600;
    color: var(--amber-ink);
    background: var(--amber-bg);
    border: 1px solid var(--amber-border);
    border-radius: 999px;
    padding: 3px 9px;
    white-space: nowrap;
  }

  .icon-btn {
    width: 38px;
    height: 38px;
    flex: 0 0 38px;
    border-radius: 11px;
    border: 1px solid var(--line);
    background: var(--panel);
    display: grid;
    place-items: center;
    color: var(--muted);
    transition:
      color 0.15s,
      border-color 0.15s,
      background 0.15s;
  }

  .icon-btn:hover {
    color: var(--ink);
    border-color: var(--line-strong);
    background: var(--hover);
  }

  @media (max-width: 1240px) {
    .os-chip {
      display: none;
    }
  }

  @media (max-width: 900px) {
    .topbar {
      padding: 0 18px;
      gap: 10px;
    }

    .crumbs {
      display: none;
    }

    .top-search {
      margin-left: 0;
      flex: 1;
    }

    .top-search kbd {
      display: none;
    }
  }
</style>

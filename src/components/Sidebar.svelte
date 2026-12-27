<script lang="ts">
  import Icon from './Icon.svelte';
  import { NAV_ITEMS, type RouteName } from '../lib/router';

  let {
    routeName,
    catalogCount = 0,
    queueCount = 0,
  }: { routeName: RouteName; catalogCount?: number; queueCount?: number } = $props();

  function isActive(name: RouteName): boolean {
    if (routeName === 'card') return name === 'catalog';
    return routeName === name;
  }
</script>

<aside class="side" aria-label="Основная навигация">
  <a class="brand" href="#overview" aria-label="App Hub — на обзор">
    <div class="brand-logo" aria-hidden="true">AH</div>
    <div class="brand-text">
      <strong>App Hub</strong>
      <span>каталог и установка</span>
    </div>
  </a>

  <div class="nav-label">Разделы</div>
  <nav class="nav" aria-label="Разделы приложения">
    {#each NAV_ITEMS as item (item.name)}
      <a
        class={`nav-item ${isActive(item.name) ? 'on' : ''}`}
        href={`#${item.name}`}
        aria-current={isActive(item.name) ? 'page' : undefined}
        title={item.label}
      >
        <Icon name={item.icon} />
        <span class="label">{item.label}</span>
        {#if item.name === 'catalog' && catalogCount > 0}
          <span class="num">{catalogCount}</span>
        {/if}
        {#if item.name === 'queue' && queueCount > 0}
          <span class="num accent" title="Пунктов очереди, ожидающих запуска или выполняющихся">{queueCount}</span>
        {/if}
      </a>
    {/each}
  </nav>

  <div class="side-foot">
    <div class="side-note">
      <b>Прототип · пакеты и обновления</b><br />
      В индексе zoxide и FilesMate; проверка обновлений по локальному индексу, план очереди, пакетные
      операции с подтверждением и уведомление об обновлении App Hub. Каталог — черновик 0.1.0-draft.
    </div>
    <a
      class={`nav-item ${routeName === 'settings' ? 'on' : ''}`}
      href="#settings"
      aria-current={routeName === 'settings' ? 'page' : undefined}
      title="Настройки"
    >
      <Icon name="settings" />
      <span class="label">Настройки</span>
    </a>
    <div class="side-version">v0.1.0 · Tauri 2 + Svelte</div>
  </div>
</aside>

<style>
  .side {
    width: 246px;
    flex: 0 0 246px;
    position: sticky;
    top: 0;
    height: 100vh;
    padding: 18px 14px 14px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    background: var(--sidebar-bg);
    backdrop-filter: blur(16px);
    border-right: 1px solid var(--sidebar-border);
    z-index: 10;
    overflow-y: auto;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 2px 6px 4px;
  }

  .brand-logo {
    width: 40px;
    height: 40px;
    flex: 0 0 40px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    color: #fff;
    font-weight: 800;
    font-size: 13px;
    letter-spacing: 0.04em;
    background: linear-gradient(140deg, #1e3a8a, #2563eb 55%, #38bdf8);
    box-shadow: 0 8px 18px rgba(37, 99, 235, 0.32);
  }

  .brand-text strong {
    display: block;
    font-size: 15.5px;
    font-weight: 680;
    letter-spacing: -0.01em;
  }

  .brand-text span {
    display: block;
    font-size: 11.5px;
    color: var(--muted);
    margin-top: 1px;
  }

  .nav-label {
    font-size: 10.5px;
    font-weight: 650;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--soft);
    padding: 4px 10px 0;
  }

  .nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 9px 11px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: var(--nav-ink);
    font-size: 13.5px;
    font-weight: 520;
    text-align: left;
    transition:
      background 0.15s,
      color 0.15s;
  }

  .nav-item:hover {
    background: var(--nav-hover);
    color: var(--ink);
  }

  .nav-item.on {
    background: var(--accent-bg);
    color: var(--accent-ink);
    font-weight: 640;
  }

  .num {
    margin-left: auto;
    font-size: 11px;
    font-weight: 650;
    color: var(--muted);
    background: var(--num-bg);
    border-radius: 999px;
    padding: 1px 7px;
    font-variant-numeric: tabular-nums;
  }

  .nav-item.on .num {
    background: var(--accent-border);
    color: var(--accent-ink);
  }

  .num.accent,
  .nav-item.on .num.accent {
    background: var(--accent-solid);
    color: #fff;
  }

  .side-foot {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .side-note {
    font-size: 11.5px;
    color: var(--muted);
    line-height: 1.45;
    background: var(--panel-2);
    border: 1px solid var(--line);
    border-radius: 11px;
    padding: 9px 10px;
  }

  .side-note b {
    color: var(--ink-2);
    font-weight: 600;
  }

  .side-version {
    font-size: 10.5px;
    color: var(--soft);
    padding: 1px 8px 0;
    line-height: 1.35;
  }

  @media (max-width: 1080px) {
    .side {
      width: 76px;
      flex-basis: 76px;
      padding: 14px 9px 12px;
      gap: 10px;
    }

    .brand {
      justify-content: center;
      padding: 2px 0 4px;
    }

    .brand-text,
    .nav-label,
    .label,
    .side-note,
    .side-version {
      display: none;
    }

    .nav-item {
      justify-content: center;
      padding: 11px 0;
      position: relative;
    }

    .num {
      position: absolute;
      top: 3px;
      right: 3px;
      margin: 0;
      font-size: 9px;
      padding: 0 4px;
      min-width: 16px;
      text-align: center;
    }
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './components/Icon.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import Topbar from './components/Topbar.svelte';
  import { getApp } from './lib/api';
  import { app } from './lib/appState.svelte';
  import { parseHash, SECTION_TITLES, type Route } from './lib/router';
  import CardPage from './pages/CardPage.svelte';
  import CatalogPage from './pages/CatalogPage.svelte';
  import CategoriesPage from './pages/CategoriesPage.svelte';
  import HistoryPage from './pages/HistoryPage.svelte';
  import InstalledPage from './pages/InstalledPage.svelte';
  import OverviewPage from './pages/OverviewPage.svelte';
  import QueuePage from './pages/QueuePage.svelte';
  import SettingsPage from './pages/SettingsPage.svelte';
  import UpdatesPage from './pages/UpdatesPage.svelte';

  let route = $state<Route>(parseHash(typeof location !== 'undefined' ? location.hash : ''));
  let cardTitle = $state<string | null>(null);

  function syncRoute(): void {
    route = parseHash(location.hash);
    window.scrollTo(0, 0);
  }

  async function retry(): Promise<void> {
    await app.reload();
  }

  // Название записи для хлебных крошек карточки (сама карточка грузит данные отдельно).
  $effect(() => {
    const id = route.name === 'card' ? route.id : undefined;
    cardTitle = null;
    if (!id) return;
    let cancelled = false;
    getApp(id)
      .then((item) => {
        if (!cancelled) cardTitle = item?.app.name ?? null;
      })
      .catch(() => {
        if (!cancelled) cardTitle = null;
      });
    return () => {
      cancelled = true;
    };
  });

  onMount(() => {
    syncRoute();
    void app.init();
    window.addEventListener('hashchange', syncRoute);
    return () => window.removeEventListener('hashchange', syncRoute);
  });

  const crumbs = $derived.by((): { label: string; href?: string }[] => {
    if (route.name === 'overview') return [{ label: 'Обзор' }];
    if (route.name === 'catalog') return [{ label: 'Каталог' }];
    if (route.name === 'card') {
      return [
        { label: 'Каталог', href: '#catalog' },
        { label: cardTitle ?? route.id ?? 'Карточка' },
      ];
    }
    return [{ label: SECTION_TITLES[route.name] }];
  });

  const queueCount = $derived(
    (app.queueState?.summary.pending ?? 0) + (app.queueState?.summary.active ?? 0),
  );
  const ready = $derived(Boolean(app.meta && app.overview));
</script>

<div class="shell">
  <Sidebar
    routeName={route.name}
    catalogCount={app.overview?.facets.total ?? app.meta?.stats.records ?? 0}
    queueCount={queueCount}
  />

  <div class="content">
    <Topbar {crumbs} />

    <main class="main">
      <div class="wrap">
        {#if app.loading && !ready}
          <div class="panel boot" role="status" aria-live="polite">
            <span class="spinner" aria-hidden="true"></span>
            <div>
              <b>Загружаем каталог…</b>
              <span>Открываем локальную базу SQLite, проверяем catalog/apps.json и считаем фасеты.</span>
            </div>
          </div>
        {:else if app.loadError && !ready}
          <div class="panel boot error" role="alert">
            <div class="boot-icon"><Icon name="alert" class="ic-lg" /></div>
            <div class="boot-text">
              <b>Не удалось загрузить каталог</b>
              <p>{app.loadError}</p>
              <button class="btn primary" type="button" onclick={retry}>
                <Icon name="refresh" class="ic-sm" /> Повторить
              </button>
            </div>
          </div>
        {:else}
          {#if app.loadError}
            <div class="notice rose" role="alert" style="margin-bottom: 14px">
              <Icon name="alert" class="ic-sm" />
              <div>
                <b>Не удалось перечитать каталог.</b> Показаны ранее загруженные данные. {app.loadError}
              </div>
            </div>
          {/if}

          {#if app.appUpdate?.status === 'update_available'}
            <div class="notice blue" role="status" style="margin-bottom: 14px">
              <Icon name="info" class="ic-sm" />
              <div>
                <b>Доступна новая версия App Hub {app.appUpdate.latest_version}.</b>
                Подпись манифеста проверена; обновление устанавливается вручную.
                <a class="linkbtn" href="#settings">Открыть настройки и страницу релиза</a>
              </div>
            </div>
          {/if}

          {#if route.name === 'overview'}
            <OverviewPage />
          {:else if route.name === 'catalog'}
            <CatalogPage {route} />
          {:else if route.name === 'categories'}
            <CategoriesPage />
          {:else if route.name === 'card'}
            {#key route.id}
              <CardPage id={route.id} />
            {/key}
          {:else if route.name === 'installed'}
            <InstalledPage />
          {:else if route.name === 'updates'}
            <UpdatesPage />
          {:else if route.name === 'queue'}
            <QueuePage />
          {:else if route.name === 'history'}
            <HistoryPage />
          {:else if route.name === 'settings'}
            <SettingsPage />
          {/if}
        {/if}
      </div>
    </main>
  </div>
</div>

<style>
  .shell {
    display: flex;
    min-height: 100vh;
  }

  .content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .main {
    flex: 1;
    padding: 22px 30px 44px;
  }

  .wrap {
    max-width: 1180px;
    margin: 0 auto;
    min-width: 0;
  }

  .boot {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 22px 24px;
    margin-top: 24px;
  }

  .boot b {
    display: block;
    font-size: 14.5px;
    font-weight: 650;
    margin-bottom: 2px;
  }

  .boot span {
    font-size: 12.6px;
    color: var(--muted);
  }

  .boot.error {
    align-items: flex-start;
    border-color: var(--rose-border);
    background: var(--rose-bg);
  }

  .boot-icon {
    width: 44px;
    height: 44px;
    flex: 0 0 44px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    background: var(--panel);
    color: var(--rose);
  }

  .boot-text {
    min-width: 0;
  }

  .boot-text p {
    margin: 0 0 12px;
    font-size: 12.8px;
    color: var(--rose-ink);
    overflow-wrap: anywhere;
    line-height: 1.5;
  }

  .spinner {
    width: 22px;
    height: 22px;
    flex: 0 0 22px;
    border-radius: 50%;
    border: 2.5px solid var(--line);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }

  @media (max-width: 900px) {
    .main {
      padding: 18px 18px 36px;
    }
  }
</style>

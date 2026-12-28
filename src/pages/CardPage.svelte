<script lang="ts">
  import AppTile from '../components/AppTile.svelte';
  import Icon from '../components/Icon.svelte';
  import PackageCard from '../components/PackageCard.svelte';
  import StatusPill from '../components/StatusPill.svelte';
  import { getApp, openExternal } from '../lib/api';
  import { app } from '../lib/appState.svelte';
  import {
    auditFlagLabel,
    CATEGORY_LABELS,
    COMPATIBILITY_LABELS,
    COMPATIBILITY_TONE,
    displayOrUnknown,
    edition2Date,
    formatDate,
    getPrimaryLink,
    getReleasesLink,
    hasValue,
    licenseOrUnknown,
    LINK_STATUS_LABELS,
    maturityOrUnknown,
    RECORD_TYPE_LABELS,
    reviewFlagLabel,
    stackOrUnknown,
    VERIFICATION_LABELS,
  } from '../lib/catalog';
  import { appDescription } from '../lib/descriptions';
  import { isTerminalQueueStatus } from '../lib/queue';
  import { buildCatalogHash } from '../lib/router';
  import type { CatalogItem, Edition2Verification, OsSupport } from '../lib/types';

  let { id }: { id?: string } = $props();

  type Tab = 'overview' | 'requirements' | 'sources';
  let tab = $state<Tab>('overview');

  let hit = $state<CatalogItem | null>(null);
  let loading = $state(true);
  let loadError = $state<string | null>(null);
  let attempt = $state(0);

  $effect(() => {
    const targetId = id;
    void attempt;
    hit = null;
    loadError = null;
    if (!targetId) {
      loading = false;
      return;
    }
    let cancelled = false;
    loading = true;
    getApp(targetId)
      .then((result) => {
        if (!cancelled) {
          hit = result;
          loading = false;
        }
      })
      .catch((error) => {
        if (!cancelled) {
          loadError = error instanceof Error ? error.message : String(error);
          loading = false;
        }
      });
    return () => {
      cancelled = true;
    };
  });

  let queueHeaderBusy = $state(false);
  let queueHeaderError = $state('');

  const item = $derived(hit?.app ?? null);
  const compatibility = $derived(hit?.compatibility ?? null);
  const queuedCount = $derived(
    item
      ? (app.queueState?.items ?? []).filter(
          (entry) => entry.app_id === item.id && !isTerminalQueueStatus(entry.status),
        ).length
      : 0,
  );
  const packages = $derived(item ? app.packagesForApp(item.id) : []);
  const packageInfo = $derived(app.packageInfo);
  const e2 = $derived<Edition2Verification | null>(item?.edition2_verification ?? null);
  const primaryLink = $derived(item ? getPrimaryLink(item) : null);
  const releasesLink = $derived(item ? getReleasesLink(item) : null);
  const hasReviewFlags = $derived((item?.review_flags.length ?? 0) > 0);
  const hasAuditFlags = $derived((item?.audit_flags.length ?? 0) > 0);
  const sourceDescription = $derived(item ? appDescription(item.id) : null);
  const sourceDescriptionText = $derived.by(() => {
    const desc = sourceDescription;
    if (!desc) return '';
    const text = (desc.text ?? '').trim();
    const short = (desc.short ?? '').trim();
    return text && text !== short ? text : '';
  });
  const previewUrl = $derived.by(() => {
    for (const raw of [item?.repository, item?.releases]) {
      if (!raw) continue;
      const match = raw.trim().match(/^https?:\/\/github\.com\/([A-Za-z0-9_.-]+)\/([A-Za-z0-9_.-]+?)(?:\.git)?(?:[/?#]|$)/);
      if (match) return `https://opengraph.githubassets.com/1/${match[1]}/${match[2]}`;
    }
    return null;
  });

  function goBack(): void {
    if (history.length > 1) history.back();
    else location.hash = buildCatalogHash();
  }

  async function queueApp(): Promise<void> {
    if (queueHeaderBusy || !item) return;
    if (packages.length !== 1) return;
    queueHeaderBusy = true;
    queueHeaderError = '';
    try {
      await app.addToQueue(packages[0].id, null);
    } catch (error) {
      queueHeaderError = error instanceof Error ? error.message : String(error);
    } finally {
      queueHeaderBusy = false;
    }
  }

  async function open(url: string): Promise<void> {
    try {
      await openExternal(url);
    } catch (error) {
      console.error('Не удалось открыть ссылку:', error);
    }
  }

  function windowsLabel(value: OsSupport): string {
    if (value.supported === true) return `поддерживается${value.minimum ? ` · ${value.minimum}` : ''}`;
    if (value.supported === false) return 'не поддерживается по данным каталога';
    return 'не проверено (supported: null)';
  }

  function shortUrl(url: string | null | undefined): string {
    if (!url) return '';
    return url.replace(/^https?:\/\//, '').replace(/\/$/, '');
  }
</script>

<div class="page-enter">
  <button class="backlink" type="button" onclick={goBack}>
    <Icon name="back" class="ic-sm" /> Назад
  </button>

  {#if loading}
    <div class="panel loading-card" role="status" aria-live="polite">
      <span class="spinner-sm" aria-hidden="true"></span> Загружаем карточку из базы каталога…
    </div>
  {:else if loadError}
    <div class="panel empty" role="alert">
      <div class="empty-icon"><Icon name="alert" /></div>
      <h3>Не удалось загрузить карточку</h3>
      <p>{loadError}</p>
      <button class="btn primary" type="button" onclick={() => (attempt += 1)}>
        <Icon name="refresh" class="ic-sm" /> Повторить
      </button>
    </div>
  {:else if !item}
    <div class="panel empty">
      <div class="empty-icon"><Icon name="search" /></div>
      <h3>Запись не найдена</h3>
      <p>
        В каталоге нет записи с идентификатором <code class="code">{id ?? '—'}</code>. Возможно,
        ссылка устарела или содержит опечатку.
      </p>
      <a class="btn primary" href="#catalog">Открыть каталог</a>
    </div>
  {:else}
    <section class="card-head">
      <div class="head-main">
        <AppTile id={item.id} name={item.name} size="lg" />
        <div class="head-text">
          <div class="head-tags">
            <span class="tag">{RECORD_TYPE_LABELS[item.record_type] ?? item.record_type}</span>
            {#each item.categories as slug (slug)}
              <a class="tag tag-link" href={buildCatalogHash({ category: slug })}>
                {CATEGORY_LABELS[slug] ?? slug}
              </a>
            {:else}
              <span class="tag plain">Категория не назначена</span>
            {/each}
          </div>
          <h1>
            {item.name}
            <span class="head-id">{item.id}</span>
          </h1>
          <p class="head-summary">
            {item.summary.trim()
              ? item.summary
              : 'Описание в черновике каталога отсутствует — запись присутствует только по имени.'}
          </p>
        </div>
      </div>

      <div class="head-actions">
        <StatusPill status={item.verification_status} />
        {#if queuedCount > 0}
          <a class="linkbtn" href="#queue">
            <Icon name="list" class="ic-sm" /> В очереди: {queuedCount} · открыть очередь
          </a>
        {:else if packages.length === 1}
          <button
            class="btn primary"
            type="button"
            onclick={queueApp}
            disabled={queueHeaderBusy}
            title="Добавить пакет в очередь; загрузка и установка — только после подтверждения плана"
          >
            <Icon name="list" class="ic-sm" /> {queueHeaderBusy ? 'Добавление…' : 'В очередь'}
          </button>
        {:else if packages.length > 1}
          <span class="tag plain">В очередь: выберите пакет ниже</span>
        {/if}
        {#if primaryLink}
          <button class="btn ghost" type="button" onclick={() => open(primaryLink.url)} title={primaryLink.url}>
            <Icon name="external" class="ic-sm" /> {primaryLink.label}
          </button>
        {/if}
        {#if releasesLink}
          <button class="btn ghost" type="button" onclick={() => open(releasesLink.url)} title={releasesLink.url}>
            Релизы
          </button>
        {/if}
      </div>
    </section>

    {#if sourceDescription && (sourceDescription.short || sourceDescription.text)}
      <section class="panel app-desc" aria-label="Описание из источника">
        <div class="panel-h">
          <span>Описание из источника</span>
          <small>{sourceDescription.source_label ?? 'Официальный источник'}</small>
        </div>
        <div class="panel-body">
          {#if sourceDescription.short}
            <p class="app-desc-short">{sourceDescription.short}</p>
          {/if}
          {#if sourceDescriptionText}
            <p class="app-desc-text">{sourceDescriptionText}</p>
          {/if}
          {#if sourceDescription.source_url}
            <p class="tiny">
              Источник:
              <button
                class="linkbtn"
                type="button"
                title={sourceDescription.source_url}
                onclick={() => open(sourceDescription.source_url ?? '')}
              >
                {shortUrl(sourceDescription.source_url)}
              </button>
              — текст приведён из источника без перевода и смысловой правки.
            </p>
          {/if}
        </div>
      </section>
    {/if}

    {#if previewUrl}
      <section class="card-preview-wrap" aria-label="Превью на GitHub">
        <img
          class="card-preview"
          src={previewUrl}
          alt={`Превью репозитория ${item.name} на GitHub`}
          loading="lazy"
          referrerpolicy="no-referrer"
        />
        <span class="tiny">Превью репозитория GitHub (не скриншот интерфейса приложения)</span>
      </section>
    {/if}

    {#if queueHeaderError}
      <div class="notice rose" role="alert">
        <Icon name="alert" class="ic-sm" />
        <div>Не удалось добавить в очередь: {queueHeaderError}</div>
      </div>
    {/if}

    {#if item.verification_status === 'catalog_checked_edition_2' && !e2}
      <div class="notice rose">
        <Icon name="alert" class="ic-sm" />
        <div>Запись помечена как проверенная редакцией 2, но блок с её findings отсутствует.</div>
      </div>
    {/if}

    <div class="tabs" role="tablist" aria-label="Разделы карточки">
      <button class={`tab ${tab === 'overview' ? 'on' : ''}`} role="tab" aria-selected={tab === 'overview'} type="button" onclick={() => (tab = 'overview')}>
        Обзор
      </button>
      <button class={`tab ${tab === 'requirements' ? 'on' : ''}`} role="tab" aria-selected={tab === 'requirements'} type="button" onclick={() => (tab = 'requirements')}>
        Требования и совместимость
      </button>
      <button class={`tab ${tab === 'sources' ? 'on' : ''}`} role="tab" aria-selected={tab === 'sources'} type="button" onclick={() => (tab = 'sources')}>
        Источники и метаданные
      </button>
    </div>

    {#if tab === 'overview'}
      <div class="card-grid">
        <div class="col">
          <section class="panel">
            <div class="panel-h">
              <span>Заявлено редакцией 2</span>
              {#if e2}
                <small>независимая проверка App Hub ещё не проводилась</small>
              {:else}
                <small>блок отсутствует</small>
              {/if}
            </div>
            <div class="panel-body">
              {#if e2}
                <div class="e2-head">
                  <span class="tag">Дата проверки: {e2.checked_on || '—'}</span>
                  {#if e2.windows}<span class="tag">Windows: {e2.windows}</span>{/if}
                  {#if e2.stack_license}<span class="tag">Стек и лицензия: {e2.stack_license}</span>{/if}
                </div>
                <blockquote class="quote">
                  <b>Findings</b>
                  {e2.findings || 'Не заполнено.'}
                </blockquote>
                <blockquote class="quote">
                  <b>Рекомендация редакции 2</b>
                  {e2.recommendation || 'Не заполнено.'}
                </blockquote>
                <p class="tiny">
                  Текст приведён из поля <code class="code">edition2_verification</code> черновика
                  каталога. Это обзор источников редакцией 2, а не проверка App Hub и не гарантия
                  совместимости, безопасности или бесплатности.
                </p>
              {:else}
                <div class="notice gray">
                  <Icon name="info" class="ic-sm" />
                  <div>
                    Редакция 2 не проверяла эту запись. В каталоге для неё есть только базовые поля
                    (имя, описание из каталога, стек, ссылка), а findings и рекомендация отсутствуют.
                    Запись не проверялась App Hub.
                  </div>
                </div>
              {/if}
            </div>
          </section>

          <section class="panel">
            <div class="panel-h">
              <span>Эвристики для ручной проверки</span>
              <small>review_flags — не оценка риска</small>
            </div>
            <div class="panel-body">
              {#if hasReviewFlags}
                <div class="flag-list">
                  {#each item.review_flags as flag (flag)}
                    <div class="flag-row">
                      <span class="flag-bullet"><Icon name="alert" class="ic-sm" /></span>
                      <div>
                        <b>{reviewFlagLabel(flag)}</b>
                        <span class="mono flag-code">{flag}</span>
                      </div>
                    </div>
                  {/each}
                </div>
                <p class="tiny">
                  Флаги <code class="code">review_flags</code> — эвристики каталога для ручной
                  проверки: они не означают, что приложение вредоносное, опасное или платное. Поля
                  <code class="code">risk</code> и <code class="code">free_status</code> у записи
                  имеют значение <code class="code">unknown</code>.
                </p>
              {:else}
                <div class="notice gray">
                  <Icon name="check" class="ic-sm" />
                  <div>
                    Эвристических флагов у записи нет. Это не значит, что она безопасна или
                    проверена: поля <code class="code">risk</code> и
                    <code class="code">free_status</code> имеют значение
                    <code class="code">unknown</code>.
                  </div>
                </div>
              {/if}

              {#if hasAuditFlags}
                <div class="audit-block">
                  <div class="sub-label">Флаги аудита этапа 0</div>
                  <div class="flag-chips">
                    {#each item.audit_flags as flag (flag)}
                      <span class="tag" title={flag}>{auditFlagLabel(flag)}</span>
                    {/each}
                  </div>
                </div>
              {/if}
            </div>
          </section>
        </div>

        <div class="col">
          <section class="panel">
            <div class="panel-h"><span>Кратко из каталога</span></div>
            <div class="panel-body">
              <dl class="kv">
                <dt>Тип записи</dt>
                <dd>{RECORD_TYPE_LABELS[item.record_type] ?? item.record_type}</dd>
                <dt>Совместимость</dt>
                <dd>
                  {#if compatibility}
                    <span class={`tag ${COMPATIBILITY_TONE[compatibility.status]}`}>
                      {COMPATIBILITY_LABELS[compatibility.status]}
                    </span>
                    <span class="kv-sub">с текущей системой</span>
                  {:else}
                    —
                  {/if}
                </dd>
                <dt>Стек</dt>
                <dd>{stackOrUnknown(item)}</dd>
                <dt>Лицензия</dt>
                <dd>
                  {licenseOrUnknown(item)}
                  {#if hasValue(item.license_status)}
                    <span class="kv-sub mono">{item.license_status}</span>
                  {/if}
                </dd>
                <dt>Зрелость</dt>
                <dd>
                  {maturityOrUnknown(item)}
                  {#if hasValue(item.maturity_status)}
                    <span class="kv-sub mono">{item.maturity_status}</span>
                  {/if}
                </dd>
                <dt>Архитектуры</dt>
                <dd>{item.architectures.length > 0 ? item.architectures.join(', ') : 'не указаны'}</dd>
                <dt>Windows 10</dt>
                <dd>{windowsLabel(item.windows.win10)}</dd>
                <dt>Windows 11</dt>
                <dd>{windowsLabel(item.windows.win11)}</dd>
                <dt>Статус ссылки</dt>
                <dd>{LINK_STATUS_LABELS[item.link_status] ?? item.link_status}</dd>
                <dt>Проверка каталога</dt>
                <dd>{VERIFICATION_LABELS[item.verification_status] ?? item.verification_status}</dd>
                <dt>Дата проверки</dt>
                <dd>{item.last_verified ? formatDate(item.last_verified) : '—'}</dd>
                {#if e2}
                  <dt>Проверено ред. 2</dt>
                  <dd>{edition2Date(e2)}</dd>
                {/if}
              </dl>
            </div>
          </section>

          <section class="panel">
            <div class="panel-h">
              <span>Ссылки</span>
              <small>открываются в системном браузере</small>
            </div>
            <div class="panel-body links-body">
              {#if primaryLink}
                <button class="link-row" type="button" onclick={() => open(primaryLink.url)}>
                  <div>
                    <b>{primaryLink.label}</b>
                    <span>{shortUrl(primaryLink.url)}</span>
                  </div>
                  <Icon name="external" class="ic-sm" />
                </button>
              {:else}
                <div class="notice amber">
                  <Icon name="alert" class="ic-sm" />
                  <div>
                    Прямая официальная ссылка в каталоге не указана: статус ссылки —
                    «{LINK_STATUS_LABELS[item.link_status] ?? item.link_status}». Поисковые
                    страницы и агрегаторы не выдаём за официальный источник.
                  </div>
                </div>
              {/if}
              {#if releasesLink}
                <button class="link-row" type="button" onclick={() => open(releasesLink.url)}>
                  <div>
                    <b>Релизы</b>
                    <span>{shortUrl(releasesLink.url)}</span>
                  </div>
                  <Icon name="external" class="ic-sm" />
                </button>
              {/if}
              {#if item.official_homepage && primaryLink?.kind !== 'homepage'}
                <button class="link-row" type="button" onclick={() => open(item.official_homepage ?? '')}>
                  <div>
                    <b>Официальный сайт</b>
                    <span>{shortUrl(item.official_homepage)}</span>
                  </div>
                  <Icon name="external" class="ic-sm" />
                </button>
              {/if}
            </div>
          </section>

          <section class="panel">
            <div class="panel-h">
              <span>Скриншоты</span>
              <small>нейтральная заглушка</small>
            </div>
            <div class="panel-body">
              <div class="shot-placeholder" aria-label="Скриншот недоступен">
                <Icon name="monitor" class="ic-xl" />
                <b>Скриншот не загружен</b>
                <span>
                  В черновике каталога поле <code class="code">screenshots</code> пустое. Здесь будет
                  нейтральная заглушка, а не изображение из сети.
                </span>
              </div>
            </div>
          </section>
        </div>
      </div>
    {:else if tab === 'requirements'}
      <div class="card-grid">
        {#if compatibility}
          <section class="panel span-2">
            <div class="panel-h">
              <span>Совместимость с текущей системой</span>
              <small>{compatibility.target}</small>
            </div>
            <div class="panel-body">
              <div class="compat-head">
                <span class={`tag ${COMPATIBILITY_TONE[compatibility.status]}`}>
                  {COMPATIBILITY_LABELS[compatibility.status]}
                </span>
                <span class="tiny">
                  расчёт App Hub по полям <code class="code">windows.*</code> и
                  <code class="code">architectures</code> — не проверка запуском
                </span>
              </div>
              <ul class="compat-reasons">
                {#each compatibility.reasons as reason (reason)}
                  <li>{reason}</li>
                {/each}
              </ul>
            </div>
          </section>
        {/if}

        <section class="panel">
          <div class="panel-h">
            <span>Совместимость с Windows по данным каталога</span>
            <small>поля windows.*; App Hub их не проверял</small>
          </div>
          <div class="panel-body">
            <div class="req-grid">
              <div class="req-card">
                <span class="req-os">Windows 10</span>
                <b>{windowsLabel(item.windows.win10)}</b>
                <span class="mono">supported: {String(item.windows.win10.supported)} · minimum: {String(item.windows.win10.minimum)}</span>
                <small>confidence: {item.windows.win10.confidence || 'unknown'}</small>
              </div>
              <div class="req-card">
                <span class="req-os">Windows 11</span>
                <b>{windowsLabel(item.windows.win11)}</b>
                <span class="mono">supported: {String(item.windows.win11.supported)} · minimum: {String(item.windows.win11.minimum)}</span>
                <small>confidence: {item.windows.win11.confidence || 'unknown'}</small>
              </div>
            </div>
            <p class="tiny">
              Целевые платформы проекта по манифесту каталога:
              {displayOrUnknown(app.meta?.target.win10_minimum_planned, 'не указано')} (Windows 10,
              план) и Windows 11 ({displayOrUnknown(app.meta?.target.win11, 'не указано')}), архитектура
              {app.meta?.target.architecture_priority.join(', ') ?? '—'}. Это цель проекта, а не
              подтверждённая совместимость конкретной записи.
            </p>
          </div>
        </section>

        <section class="panel">
          <div class="panel-h"><span>Архитектуры, лицензия и риск</span></div>
          <div class="panel-body">
            <dl class="kv">
              <dt>Архитектуры</dt>
              <dd>
                {item.architectures.length > 0 ? item.architectures.join(', ') : 'не указаны'}
                {#if hasValue(item.architecture_source)}
                  <span class="kv-sub mono">{item.architecture_source}</span>
                {/if}
              </dd>
              <dt>Лицензия</dt>
              <dd>
                {licenseOrUnknown(item)}
                {#if hasValue(item.license_status)}
                  <span class="kv-sub mono">{item.license_status}</span>
                {/if}
              </dd>
              <dt>Бесплатность</dt>
              <dd>
                <code class="code">{item.free_status || 'unknown'}</code>
                <span class="kv-sub">не проверялась</span>
              </dd>
              <dt>Риск</dt>
              <dd>
                <code class="code">{item.risk || 'unknown'}</code>
                <span class="kv-sub">не оценивался</span>
              </dd>
              <dt>Зрелость</dt>
              <dd>
                {maturityOrUnknown(item)}
                {#if hasValue(item.maturity_status)}
                  <span class="kv-sub mono">{item.maturity_status}</span>
                {/if}
              </dd>
              <dt>Тип записи</dt>
              <dd>{RECORD_TYPE_LABELS[item.record_type] ?? item.record_type}</dd>
            </dl>
          </div>
        </section>

        <section class="panel span-2">
          <div class="panel-h">
            <span>Пакеты и загрузка</span>
            <small>
              индекс пакетов: {packageInfo?.count ?? 0} · безопасная загрузка и установка после подтверждения
            </small>
          </div>
          <div class="panel-body">
            {#if packageInfo?.error}
              <div class="notice rose" style="margin-bottom: 11px" role="alert">
                <Icon name="alert" class="ic-sm" />
                <div>{packageInfo.error}</div>
              </div>
            {/if}
            {#if packages.length > 0}
              <div class="pkg-list">
                {#each packages as pkg (pkg.id)}
                  <PackageCard {pkg} appName={item.name} />
                {/each}
              </div>
              <p class="tiny">
                «Скачать» запускает настоящую загрузку в приложении Tauri: HTTPS и белый список доменов,
                проверка каждого перенаправления, SHA-256 и подписи Authenticode, отмена и повтор. После
                успешной загрузки в карточке появляется кнопка установки: сначала создаётся план с
                предупреждениями, затем Portable ZIP/EXE устанавливается в папку App Hub или запускается
                EXE/MSI-установщик — только после явного подтверждения. Результат и установленные программы — в разделе
                «Установлено».
              </p>
            {:else}
              <div class="notice gray">
                <Icon name="info" class="ic-sm" />
                <div>
                  <b>Для этой записи в индексе пакетов нет описаний.</b> В черновике каталога поле
                  <code class="code">packages</code> не заполнено, проверенных официальных ссылок на
                  установочные файлы нет — скачивание и установка недоступны. Движок безопасной загрузки
                  и установки (HTTPS и белый список доменов, SHA-256, подпись Authenticode, отмена и
                  повтор; план установки, подтверждение, установка Portable ZIP/EXE, запуск EXE/MSI с
                  показом окон, реестр установленного, удаление) реализован на Этапах 3–4 и проверен на
                  тестовых пакетах.
                </div>
              </div>
            {/if}
          </div>
        </section>

        <section class="panel span-2">
          <div class="panel-h">
            <span>Зависимости и заметки об установке</span>
            <small>поля черновика каталога; заполнятся после проверки источников</small>
          </div>
          <div class="panel-body">
            <div class="empty-fields">
              <div class="ef-row">
                <b>Зависимости</b>
                <span>
                  {item.dependencies.length > 0
                    ? `Записей: ${item.dependencies.length}`
                    : 'В черновике каталога не заполнены.'}
                </span>
              </div>
              <div class="ef-row">
                <b>Заметки об установке</b>
                <span>
                  {item.install_notes.length > 0
                    ? `Записей: ${item.install_notes.length}`
                    : 'В черновике каталога не заполнены. План установки формируется из завершённой загрузки в карточке пакета; заметки редакции каталога не заменяют его предупреждений.'}
                </span>
              </div>
              <div class="ef-row">
                <b>Заметки об удалении</b>
                <span>
                  {item.uninstall_notes.length > 0
                    ? `Записей: ${item.uninstall_notes.length}`
                    : 'В черновике каталога не заполнены.'}
                </span>
              </div>
            </div>
            <div class="notice gray" style="margin-top:12px">
              <Icon name="info" class="ic-sm" />
              <div>
                App Hub безопасно скачивает пакеты из индекса и устанавливает
                Portable ZIP, Portable EXE, EXE и MSI только после явного подтверждения плана:
                Portable-пакеты устанавливаются в папку App Hub без запуска установщика, EXE/MSI запускаются как
                обычные установщики с показом окон (UAC появляется, только если его требует сам
                установщик), а результат сверяется по файлам или новым записям в реестре Windows.
                Кнопка «В очередь» добавляет пакет в сохраняемую очередь (SQLite): загрузка,
                установка или обновление начнутся только после подтверждения полного плана очереди.
                Обновления сравниваются с локальным индексом пакетов на странице «Обновления».
              </div>
            </div>
          </div>
        </section>
      </div>
    {:else}
      <div class="card-grid">
        <section class="panel">
          <div class="panel-h"><span>Ссылки и источники</span></div>
          <div class="panel-body">
            <dl class="kv">
              <dt>Официальный сайт</dt>
              <dd>
                {#if item.official_homepage}
                  <button class="linkbtn inline-link" type="button" onclick={() => open(item.official_homepage ?? '')}>
                    {shortUrl(item.official_homepage)} <Icon name="external" class="ic-sm" />
                  </button>
                {:else}
                  <span class="muted">null — не указан</span>
                {/if}
              </dd>
              <dt>Репозиторий</dt>
              <dd>
                {#if item.repository}
                  <button class="linkbtn inline-link" type="button" onclick={() => open(item.repository ?? '')}>
                    {shortUrl(item.repository)} <Icon name="external" class="ic-sm" />
                  </button>
                {:else}
                  <span class="muted">null — не указан</span>
                {/if}
              </dd>
              <dt>Релизы</dt>
              <dd>
                {#if item.releases}
                  <button class="linkbtn inline-link" type="button" onclick={() => open(item.releases ?? '')}>
                    {shortUrl(item.releases)} <Icon name="external" class="ic-sm" />
                  </button>
                {:else}
                  <span class="muted">null — не указан</span>
                {/if}
              </dd>
              <dt>Статус ссылки</dt>
              <dd>
                {LINK_STATUS_LABELS[item.link_status] ?? item.link_status}
                <span class="kv-sub mono">{item.link_status}</span>
              </dd>
            </dl>
            {#if !primaryLink}
              <div class="notice amber" style="margin-top:12px">
                <Icon name="alert" class="ic-sm" />
                <div>
                  У записи нет прямой ссылки на репозиторий или официальный сайт. В каталоге сохранён
                  только статус ссылки «{LINK_STATUS_LABELS[item.link_status] ?? item.link_status}».
                </div>
              </div>
            {/if}
          </div>
        </section>

        <section class="panel">
          <div class="panel-h"><span>Метаданные записи</span></div>
          <div class="panel-body">
            <dl class="kv">
              <dt>ID записи</dt>
              <dd class="mono">{item.id}</dd>
              <dt>Статус проверки</dt>
              <dd>
                {VERIFICATION_LABELS[item.verification_status] ?? item.verification_status}
                <span class="kv-sub mono">{item.verification_status}</span>
              </dd>
              <dt>Дата проверки</dt>
              <dd>{item.last_verified ? formatDate(item.last_verified) : '—'}</dd>
              <dt>Источник описания</dt>
              <dd class="mono">{displayOrUnknown(item.summary_source, 'нет')}</dd>
              <dt>Разделы каталога</dt>
              <dd>
                {item.catalog_sections.length > 0
                  ? item.catalog_sections.join(', ')
                  : '—'}
              </dd>
              <dt>Группы каталога</dt>
              <dd>{item.catalog_groups.length > 0 ? item.catalog_groups.join(' · ') : '—'}</dd>
            </dl>
            <p class="tiny">
              Значения приведены из <code class="code">catalog/apps.json</code> без изменений.
              Неизвестные значения не додумываются и помечаются как <code class="code">unknown</code>
              / «не указано».
            </p>
          </div>
        </section>
      </div>
    {/if}
  {/if}
</div>

<style>
  .backlink {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 0;
    background: none;
    color: var(--muted);
    font-size: 12.6px;
    font-weight: 560;
    padding: 4px 2px;
    margin-bottom: 12px;
  }

  .backlink:hover {
    color: var(--accent-ink);
  }

  .loading-card {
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

  .compat-head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 10px;
    margin-bottom: 9px;
  }

  .compat-head .tiny {
    margin: 0;
  }

  .compat-reasons {
    margin: 0;
    padding-left: 18px;
    font-size: 12.6px;
    line-height: 1.55;
    color: var(--ink-2);
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .pkg-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-bottom: 10px;
  }

  .app-desc {
    margin-bottom: 14px;
  }

  .app-desc .panel-body {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .app-desc-short {
    margin: 0;
    font-size: 14.5px;
    font-weight: 600;
    line-height: 1.5;
    color: var(--ink);
    white-space: pre-line;
  }

  .app-desc-text {
    margin: 0;
    font-size: 13.5px;
    line-height: 1.65;
    color: var(--ink-2);
    white-space: pre-line;
  }

  .app-desc .tiny {
    margin: 0;
  }

  .card-preview-wrap {
    margin: 0 0 16px;
    border: 1px solid var(--line);
    border-radius: 16px;
    overflow: hidden;
    background: var(--panel);
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .card-preview {
    display: block;
    width: auto;
    max-width: 100%;
    height: auto;
    max-height: 240px;
    object-fit: contain;
    background: #ffffff;
  }

  .card-preview-wrap .tiny {
    display: block;
    align-self: stretch;
    text-align: center;
    padding: 6px 12px;
  }

  .card-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 18px;
    flex-wrap: wrap;
    padding: 20px 22px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 18px;
    box-shadow: var(--shadow-sm);
    margin-bottom: 14px;
  }

  .head-main {
    display: flex;
    align-items: flex-start;
    gap: 15px;
    flex: 1 1 380px;
    min-width: 0;
  }

  .head-text {
    min-width: 0;
  }

  .head-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    margin-bottom: 6px;
  }

  .tag-link:hover {
    border-color: var(--accent-border);
    color: var(--accent-ink);
  }

  .head-text h1 {
    margin: 0;
    font-size: 25px;
    font-weight: 690;
    letter-spacing: -0.025em;
    line-height: 1.15;
  }

  .head-id {
    font-family: var(--mono);
    font-size: 12px;
    font-weight: 500;
    color: var(--soft);
    margin-left: 8px;
    letter-spacing: 0;
    vertical-align: middle;
  }

  .head-summary {
    margin: 6px 0 0;
    font-size: 13.2px;
    line-height: 1.5;
    color: var(--ink-2);
    max-width: 760px;
  }

  .head-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    flex: 0 1 auto;
  }

  .queued-actions {
    display: inline-flex;
    align-items: center;
    gap: 9px;
  }

  .tabs {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--line);
    margin-bottom: 14px;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .tabs::-webkit-scrollbar {
    display: none;
  }

  .tab {
    border: 0;
    background: none;
    padding: 9px 13px 11px;
    font-size: 13px;
    font-weight: 580;
    color: var(--muted);
    border-bottom: 2px solid transparent;
    margin-bottom: -1px;
    white-space: nowrap;
  }

  .tab:hover {
    color: var(--ink);
  }

  .tab.on {
    color: var(--accent-ink);
    border-bottom-color: var(--accent);
    font-weight: 650;
  }

  .card-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(0, 0.9fr);
    gap: 14px;
    align-items: start;
  }

  .col {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }

  .span-2 {
    grid-column: 1 / -1;
  }

  .e2-head {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 10px;
  }

  .flag-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .flag-row {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    padding: 9px 11px;
    border-radius: 10px;
    background: var(--amber-bg);
    border: 1px solid var(--amber-border);
  }

  .flag-bullet {
    color: var(--amber);
    display: grid;
    place-items: center;
    margin-top: 1px;
  }

  .flag-row b {
    display: block;
    font-size: 12.8px;
    font-weight: 630;
    color: var(--amber-ink);
  }

  .flag-code {
    display: block;
    font-size: 10.5px;
    color: var(--amber-ink);
    opacity: 0.75;
    margin-top: 1px;
  }

  .audit-block {
    margin-top: 14px;
    padding-top: 12px;
    border-top: 1px solid var(--line-2);
  }

  .sub-label {
    font-size: 11px;
    font-weight: 650;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
    margin-bottom: 7px;
  }

  .flag-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .kv-sub {
    display: block;
    font-size: 10.8px;
    color: var(--muted);
    margin-top: 1px;
    font-weight: 500;
  }

  .links-body {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .link-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    width: 100%;
    text-align: left;
    padding: 10px 12px;
    border-radius: 11px;
    border: 1px solid var(--line);
    background: var(--panel-2);
    color: var(--ink-2);
    transition:
      border-color 0.15s,
      background 0.15s;
  }

  .link-row:hover {
    border-color: var(--accent-border);
    background: var(--accent-bg);
    color: var(--accent-ink);
  }

  .link-row b {
    display: block;
    font-size: 12.8px;
    font-weight: 620;
  }

  .link-row span {
    display: block;
    font-size: 11.5px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }

  .shot-placeholder {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    text-align: center;
    padding: 26px 18px;
    border-radius: 12px;
    border: 1px dashed var(--shot-border);
    background: linear-gradient(135deg, var(--shot-a), var(--shot-b));
    color: var(--shot-ink);
  }

  .shot-placeholder :global(.ic) {
    color: var(--shot-soft);
  }

  .shot-placeholder b {
    font-size: 13px;
    font-weight: 630;
  }

  .shot-placeholder span {
    font-size: 11.8px;
    color: var(--shot-soft);
    max-width: 290px;
    line-height: 1.45;
  }

  .req-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
    margin-bottom: 10px;
  }

  .req-card {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 12px 13px;
    border-radius: 12px;
    background: var(--panel-2);
    border: 1px solid var(--line);
    min-width: 0;
  }

  .req-os {
    font-size: 11px;
    font-weight: 650;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }

  .req-card b {
    font-size: 13.5px;
    font-weight: 640;
    color: var(--ink);
  }

  .req-card .mono {
    font-size: 10.5px;
    color: var(--muted);
    overflow-wrap: anywhere;
  }

  .req-card small {
    font-size: 11px;
    color: var(--soft);
  }

  .empty-fields {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 9px;
  }

  .ef-row {
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--panel-2);
    border: 1px solid var(--line);
  }

  .ef-row b {
    display: block;
    font-size: 12.6px;
    font-weight: 630;
    color: var(--ink);
    margin-bottom: 2px;
  }

  .ef-row span {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.45;
  }

  .inline-link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 12.7px;
    overflow-wrap: anywhere;
    text-align: left;
  }

  @media (max-width: 1020px) {
    .card-grid {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 640px) {
    .req-grid,
    .empty-fields {
      grid-template-columns: 1fr;
    }

    .card-head {
      padding: 16px;
    }

    .head-actions {
      justify-content: flex-start;
    }
  }
</style>

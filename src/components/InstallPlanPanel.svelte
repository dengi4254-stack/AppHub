<script lang="ts">
  import Icon from './Icon.svelte';
  import { app } from '../lib/appState.svelte';
  import { formatHashShort, SIGNATURE_LABELS } from '../lib/downloads';
  import { installKindLabel, isPortableKind } from '../lib/installs';
  import type { InstallTask } from '../lib/types';

  let { plan }: { plan: InstallTask } = $props();

  let acceptRisks = $state(false);
  let acceptSpecial = $state(false);
  let targetDir = $state('');
  let busy = $state(false);
  let error = $state('');

  // Сброс формы при появлении другого плана (компонент пересоздаётся по key).
  $effect(() => {
    const planId = plan.id;
    void planId;
    acceptRisks = false;
    acceptSpecial = false;
    targetDir = plan.target_dir ?? '';
    busy = false;
    error = '';
  });

  const canConfirm = $derived(
    !busy &&
      (!plan.requires_risk_acceptance || acceptRisks) &&
      (!plan.requires_special_confirmation || acceptSpecial),
  );

  async function confirm(): Promise<void> {
    if (!canConfirm) return;
    busy = true;
    error = '';
    try {
      await app.confirmInstall(plan.id, {
        acceptRisks,
        acceptSpecial,
        targetDir: isPortableKind(plan.kind) ? targetDir : null,
      });
    } catch (caught) {
      error = caught instanceof Error ? caught.message : String(caught);
    } finally {
      busy = false;
    }
  }

  async function cancel(): Promise<void> {
    if (busy) return;
    busy = true;
    error = '';
    try {
      await app.cancelInstall(plan.id);
    } catch (caught) {
      error = caught instanceof Error ? caught.message : String(caught);
    } finally {
      busy = false;
    }
  }
</script>

<div class="plan" role="group" aria-label={`План установки: ${plan.title}`}>
  <div class="plan-head">
    <b><Icon name="shield" class="ic-sm" /> План установки · {plan.title}</b>
    <span class="tag warn">ожидает подтверждения</span>
  </div>

  <dl class="kv plan-kv">
    <dt>Тип</dt>
    <dd>{installKindLabel(plan.kind)} · версия {plan.version}</dd>
    {#if isPortableKind(plan.kind)}
      <dt>Папка установки</dt>
      <dd>
        <input
          class="plan-input"
          type="text"
          bind:value={targetDir}
          spellcheck="false"
          aria-label="Папка установки Portable-пакета"
        />
      </dd>
    {/if}
    <dt>Файл</dt>
    <dd><code class="code">{plan.source_file}</code></dd>
    {#if plan.file_sha256}
      <dt>SHA-256 файла</dt>
      <dd class="mono" title={plan.file_sha256}>{formatHashShort(plan.file_sha256, 16)}</dd>
    {/if}
    <dt>Подпись</dt>
    <dd>{SIGNATURE_LABELS[plan.signature_status]}</dd>
    <dt>Контрольная сумма</dt>
    <dd>
      {plan.checksum_verified
        ? 'подтверждена: SHA-256 совпал при загрузке'
        : 'не подтверждена: сумма разработчиком не опубликована'}
    </dd>
  </dl>

  {#if plan.warnings.length > 0}
    <div class="plan-warnings">
      {#each plan.warnings as warning (warning)}
        <div class="plan-warn"><Icon name="alert" class="ic-sm" /><span>{warning}</span></div>
      {/each}
    </div>
  {/if}

  {#if plan.requires_risk_acceptance}
    <label class="plan-check">
      <input type="checkbox" bind:checked={acceptRisks} />
      <span>
        Понимаю предупреждения: файл без подтверждённой контрольной суммы и/или подписи. Продолжить
        установку.
      </span>
    </label>
  {/if}

  {#if plan.requires_special_confirmation}
    <label class="plan-check special">
      <input type="checkbox" bind:checked={acceptSpecial} />
      <span>
        <b>Отдельное подтверждение:</b> каталог отмечает возможное изменение системного поведения
        (оболочка/рабочий стол или права администратора/служба). Подтверждаю установку отдельно от
        общего согласия.
      </span>
    </label>
  {/if}

  <div class="plan-actions">
    <button class="btn primary" type="button" disabled={!canConfirm} onclick={confirm}>
      <Icon name="download" class="ic-sm" />
      {busy
        ? 'Запуск…'
        : plan.kind === 'portable_zip'
          ? 'Подтвердить и распаковать'
          : plan.kind === 'portable_exe'
            ? 'Подтвердить и скопировать'
            : 'Подтвердить и запустить установщик'}
    </button>
    <button class="btn ghost" type="button" disabled={busy} onclick={cancel}>Отменить план</button>
    <span class="tiny">
      Установщик запускается только после этого подтверждения; App Hub не подавляет его окна и не
      вводит ответы за пользователя.
    </span>
  </div>

  {#if error}
    <div class="plan-error" role="alert">{error}</div>
  {/if}
</div>

<style>
  .plan {
    border: 1px solid var(--accent-border);
    background: var(--accent-bg);
    border-radius: 13px;
    padding: 12px 13px;
    display: flex;
    flex-direction: column;
    gap: 9px;
    min-width: 0;
  }

  .plan-head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 6px 10px;
  }

  .plan-head b {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13.6px;
    font-weight: 660;
  }

  .plan-kv {
    margin: 0;
    font-size: 12.2px;
  }

  .plan-kv dd {
    overflow-wrap: anywhere;
  }

  .plan-input {
    width: 100%;
    min-width: 0;
    font-family: var(--mono);
    font-size: 11.5px;
    color: var(--ink);
    background: var(--input-bg);
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    padding: 5px 8px;
    outline: 0;
  }

  .plan-input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--ring);
  }

  .plan-warnings {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .plan-warn {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    font-size: 12.2px;
    line-height: 1.5;
    color: var(--ink-2);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 9px;
    padding: 6px 9px;
  }

  .plan-warn :global(.ic) {
    flex: 0 0 auto;
    margin-top: 2px;
    color: var(--amber);
  }

  .plan-check {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 12.4px;
    line-height: 1.5;
    color: var(--ink-2);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 8px 10px;
    cursor: pointer;
  }

  .plan-check input {
    margin-top: 3px;
    flex: 0 0 auto;
    accent-color: var(--accent-solid);
  }

  .plan-check.special {
    border-color: var(--amber-border);
    background: var(--amber-bg);
    color: var(--amber-ink);
  }

  .plan-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .plan-actions .tiny {
    margin: 0;
    flex: 1 1 220px;
  }

  .plan-error {
    font-size: 12.2px;
    color: var(--rose-ink);
    background: var(--rose-bg);
    border: 1px solid var(--rose-border);
    border-radius: 9px;
    padding: 6px 9px;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }
</style>

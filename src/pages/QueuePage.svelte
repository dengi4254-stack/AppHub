<script lang="ts">
  import DownloadTaskRow from '../components/DownloadTaskRow.svelte';
  import Icon from '../components/Icon.svelte';
  import QueueItemRow from '../components/QueueItemRow.svelte';
  import { app } from '../lib/appState.svelte';
  import { formatBytesRu, formatDateTime, reviewFlagLabel } from '../lib/catalog';
  import { isActiveDownload, packageKindLabel } from '../lib/downloads';
  import { isPortableKind } from '../lib/installs';
  import type { DownloadTask, QueueItemView } from '../lib/types';

  let confirmBusy = $state(false);
  let cancelBusy = $state(false);
  let clearBusy = $state(false);
  let rowBusyId = $state<string | null>(null);
  let confirmError = $state('');
  let actionNote = $state('');
  let cancelConfirm = $state(false);
  let acceptRisks = $state(false);
  let specialChecked = $state<Record<string, boolean>>({});
  let backupChecked = $state<Record<string, boolean>>({});

  const queue = $derived(app.queueState);
  const items = $derived(queue?.items ?? []);
  const summary = $derived(queue?.summary ?? null);
  const pendingItems = $derived(items.filter((item) => item.status === 'pending'));
  const terminalCount = $derived(
    summary
      ? summary.completed + summary.unverified + summary.failed + summary.skipped + summary.cancelled
      : 0,
  );
  const activeDownloads = $derived(
    app.downloads.filter((task) => isActiveDownload(task.status)).length,
  );
  const hasWork = $derived((summary?.pending ?? 0) > 0 || (summary?.active ?? 0) > 0);
  const pendingKey = $derived(pendingItems.map((item) => item.id).join('|'));
  const packageTypes = $derived(
    [...new Set(pendingItems.map((item) => packageKindLabel(item.kind)))].join(', ') || '—',
  );
  const hasExternalInstaller = $derived(pendingItems.some((item) => !isPortableKind(item.kind)));
  const hasPortable = $derived(pendingItems.some((item) => isPortableKind(item.kind)));
  const riskDone = $derived((summary?.risk_item_ids.length ?? 0) === 0 || acceptRisks);
  const specialDone = $derived(
    (summary?.special_items ?? []).every((entry) => specialChecked[entry.id] === true),
  );
  const canConfirm = $derived(
    Boolean(summary?.can_confirm) && riskDone && specialDone && !confirmBusy,
  );

  // При изменении состава ожидающих пунктов прежние отметки подтверждений сбрасываются.
  $effect(() => {
    const key = pendingKey;
    void key;
    acceptRisks = false;
    specialChecked = {};
    backupChecked = {};
    cancelConfirm = false;
  });

  function downloadFor(item: QueueItemView): DownloadTask | null {
    if (!item.download_task_id) return null;
    return app.downloads.find((task) => task.id === item.download_task_id) ?? null;
  }

  function toggleSpecial(id: string, checked: boolean): void {
    specialChecked = { ...specialChecked, [id]: checked };
  }

  function toggleBackup(id: string, checked: boolean): void {
    backupChecked = { ...backupChecked, [id]: checked };
  }

  async function removeItem(itemId: string): Promise<void> {
    if (rowBusyId) return;
    rowBusyId = itemId;
    confirmError = '';
    actionNote = '';
    try {
      await app.removeQueueItem(itemId);
    } catch (error) {
      confirmError = error instanceof Error ? error.message : String(error);
    } finally {
      rowBusyId = null;
    }
  }

  async function clearFinished(): Promise<void> {
    if (clearBusy) return;
    clearBusy = true;
    confirmError = '';
    actionNote = '';
    try {
      await app.clearQueueFinished();
    } catch (error) {
      confirmError = error instanceof Error ? error.message : String(error);
    } finally {
      clearBusy = false;
    }
  }

  async function confirmQueue(): Promise<void> {
    if (!canConfirm || !summary) return;
    confirmBusy = true;
    confirmError = '';
    actionNote = '';
    try {
      const specialIds = summary.special_items
        .filter((entry) => specialChecked[entry.id] === true)
        .map((entry) => entry.id);
      const backupIds = summary.backup_items
        .filter((entry) => backupChecked[entry.id] === true)
        .map((entry) => entry.id);
      await app.confirmQueue(acceptRisks, specialIds, backupIds);
      actionNote =
        'Очередь подтверждена и запущена: пункты выполняются последовательно. Сторонние установщики — по одному, с показом окон и UAC.';
    } catch (error) {
      confirmError = error instanceof Error ? error.message : String(error);
    } finally {
      confirmBusy = false;
    }
  }

  async function cancelQueue(): Promise<void> {
    if (cancelBusy) return;
    if (!cancelConfirm) {
      cancelConfirm = true;
      return;
    }
    cancelBusy = true;
    confirmError = '';
    actionNote = '';
    try {
      await app.cancelQueue();
      actionNote =
        'Очередь отменена: ожидающие пункты помечены «Отменено», активная загрузка остановлена. Уже запущенный установщик не прерывается — завершите его в его окне.';
    } catch (error) {
      confirmError = error instanceof Error ? error.message : String(error);
    } finally {
      cancelBusy = false;
      cancelConfirm = false;
    }
  }
</script>

<div class="page-enter">
  <div class="page-title">
    <div>
      <h1>Очередь и загрузки</h1>
      <p>
        Очередь установки и обновления с планом и подтверждением, а также история загрузок пакетов
      </p>
    </div>
    <span class="tag plain">
      {app.meta?.storage === 'sqlite' ? 'SQLite · очередь сохраняется' : 'браузерный предпросмотр · очередь в памяти'}
    </span>
  </div>

  {#if actionNote}
    <div class="notice blue" role="status" style="margin-bottom: 14px">
      <Icon name="check" class="ic-sm" />
      <div>{actionNote}</div>
    </div>
  {/if}
  {#if confirmError || app.queueError}
    <div class="notice rose" role="alert" style="margin-bottom: 14px">
      <Icon name="alert" class="ic-sm" />
      <div>{confirmError || app.queueError}</div>
    </div>
  {/if}

  <div class="section-head">
    <h2>Очередь установки и обновления</h2>
    <span>
      {#if summary}
        всего пунктов: {summary.total} · ожидают: {summary.pending} · выполняется: {summary.active} · готово: {summary.completed}{#if summary.unverified > 0} · с замечаниями: {summary.unverified}{/if}{#if summary.failed > 0} · ошибок: {summary.failed}{/if}{#if summary.skipped > 0} · пропущено: {summary.skipped}{/if}{#if summary.cancelled > 0} · отменено: {summary.cancelled}{/if}
      {:else}
        состояние очереди загружается…
      {/if}
    </span>
  </div>

  {#if app.meta?.storage === 'browser'}
    <div class="notice amber" style="margin-bottom: 14px">
      <Icon name="info" class="ic-sm" />
      <div>
        <b>Браузерный предпросмотр:</b> очередь и имитация загрузки/установки хранятся только в памяти
        вкладки; файлы не скачиваются и не распаковываются, установщики не запускаются. Реальная
        очередь с SQLite, загрузчиком и установкой работает в приложении Tauri.
      </div>
    </div>
  {/if}

  {#if items.length === 0}
    <div class="panel" style="margin-bottom: 20px">
      <div class="empty">
        <div class="empty-icon"><Icon name="list" class="ic-lg" /></div>
        <h3>Очередь пуста</h3>
        <p>
          Добавьте пакет кнопкой «В очередь» в карточке приложения или обновление на странице
          «Обновления». Пока вы не подтвердите план, ничего не скачивается и не устанавливается;
          черновик очереди сохраняется между запусками.
        </p>
        <div class="empty-actions">
          <a class="btn ghost" href="#updates">Проверить обновления</a>
          <a class="btn primary" href="#catalog">Перейти в каталог</a>
        </div>
      </div>
    </div>
  {:else if summary}
    <div class="panel" style="margin-bottom: 16px">
      <div class="panel-h">
        <span>
          {summary.total}
          {summary.total === 1 ? 'пункт' : summary.total < 5 ? 'пункта' : 'пунктов'} в очереди
        </span>
        <div class="q-head-actions">
          {#if terminalCount > 0}
            <button class="btn ghost sm" type="button" onclick={clearFinished} disabled={clearBusy}>
              <Icon name="trash" class="ic-sm" /> {clearBusy ? 'Очистка…' : 'Убрать завершённые'}
            </button>
          {/if}
          {#if hasWork}
            <button
              class="btn ghost sm {cancelConfirm ? 'danger' : ''}"
              type="button"
              onclick={cancelQueue}
              disabled={cancelBusy}
              title="Отменить ожидающие пункты и активную загрузку; запущенный установщик завершается в своём окне"
            >
              {cancelBusy ? 'Отмена…' : cancelConfirm ? 'Подтвердить отмену очереди' : summary.running ? 'Отменить очередь' : 'Отменить ожидающие'}
            </button>
          {/if}
        </div>
      </div>
      {#if cancelConfirm}
        <div class="cancel-box" role="group" aria-label="Подтверждение отмены очереди">
          <b>Отменить очередь?</b>
          <p>
            Ожидающие пункты будут помечены «Отменено», активная загрузка остановится. Уже запущенный
            EXE/MSI-установщик не прерывается принудительно — завершите его в его окне. Установленные
            программы и скачанные файлы не удаляются.
          </p>
          <div class="q-head-actions">
            <button class="btn danger sm" type="button" onclick={cancelQueue} disabled={cancelBusy}>
              Подтвердить отмену очереди
            </button>
            <button class="btn ghost sm" type="button" onclick={() => (cancelConfirm = false)}>
              Назад
            </button>
          </div>
        </div>
      {/if}
      <div class="q-rows">
        {#each items as entry, index (entry.id)}
          <QueueItemRow
            view={entry}
            {index}
            download={downloadFor(entry)}
            busy={rowBusyId === entry.id}
            onRemove={removeItem}
          />
        {/each}
      </div>
    </div>

    {#if summary.running}
      <div class="notice blue" style="margin-bottom: 14px" role="status">
        <span class="spinner-sm" aria-hidden="true"></span>
        <div>
          <b>Очередь выполняется.</b> Активных пунктов: {summary.active}, ожидает: {summary.pending}.
          Новые пункты можно добавлять — они потребуют отдельного подтверждения после завершения
          текущих.
        </div>
      </div>
    {:else if pendingItems.length === 0}
      <div class="notice gray" style="margin-bottom: 14px">
        <Icon name="info" class="ic-sm" />
        <div>
          Ожидающих пунктов нет. Итог: готово — {summary.completed}, с замечаниями — {summary.unverified},
          ошибок — {summary.failed}, пропущено — {summary.skipped}, отменено — {summary.cancelled}.
          Проверьте результаты в «Установлено», журнале и на странице «Обновления»; завершённые пункты
          можно убрать кнопкой «Убрать завершённые».
        </div>
      </div>
    {/if}

    {#if pendingItems.length > 0 && summary}
      <div class="section-head">
        <h2>План очереди</h2>
        <span>
          ожидает подтверждения: {pendingItems.length} · объём загрузки: {formatBytesRu(summary.total_download_bytes)}{#if summary.unknown_size_items > 0} (+ {summary.unknown_size_items} без размера){/if}
        </span>
      </div>

      <div class="panel plan-box">
        <div class="plan-grid">
          <div class="plan-fact">
            <b>Состав и версии</b>
            <ul>
              {#each pendingItems as entry (entry.id)}
                <li>
                  {entry.title} — {entry.action === 'update' ? 'обновление до' : 'установка'} {entry.version}
                  {#if entry.action === 'update' && entry.installed_version}
                    <span class="muted">(сейчас {entry.installed_version})</span>
                  {/if}
                  <span class="muted">· {packageKindLabel(entry.kind)}</span>
                </li>
              {/each}
            </ul>
          </div>
          <div class="plan-fact">
            <b>Объём загрузки</b>
            <span>
              {formatBytesRu(summary.total_download_bytes)}{#if summary.unknown_size_items > 0}, у {summary.unknown_size_items} пакет(ов) размер не указан{/if}.
              Оценка сверху по <code class="code">size_bytes</code> индекса: уже скачанный и проверенный
              файл нужной версии повторно не загружается.
            </span>
          </div>
          <div class="plan-fact">
            <b>Типы пакетов</b>
            <span>{packageTypes}</span>
          </div>
          <div class="plan-fact">
            <b>Место установки</b>
            <ul>
              {#each pendingItems as entry (entry.id)}
                <li>
                  {entry.title}: {#if isPortableKind(entry.kind)}
                    <code class="code">{entry.planned_location ?? 'папка App Hub'}</code>
                  {:else}
                    выбирает установщик (обычно Program Files)
                  {/if}
                </li>
              {/each}
            </ul>
            {#if queue?.apps_root}<span class="muted">Корень Portable-приложений App Hub: <code class="code">{queue.apps_root}</code></span>{/if}
          </div>
          <div class="plan-fact">
            <b>Права и UAC</b>
            <span>
              {#if hasExternalInstaller}
                EXE/MSI-установщики могут запросить права администратора (обычный системный запрос
                UAC) и изменить систему; App Hub не подавляет окна и не вводит ответы и сам права не
                повышает.{#if hasPortable} Portable-пакеты устанавливаются без прав администратора.{/if}
              {:else}
                Portable-пакеты устанавливаются в папку App Hub без прав администратора; установщик не
                запускается.
              {/if}
            </span>
          </div>
          <div class="plan-fact">
            <b>Зависимости и перезагрузки</b>
            <span>
              Зависимости в индексе пакетов не описаны — проверьте карточки приложений.
              {#if hasExternalInstaller}
                EXE/MSI-установщики могут потребовать перезагрузку Windows (коды 3010/1641); пункты
                выполняются последовательно по одному.
              {:else}
                Portable-пакеты перезагрузку не требуют.
              {/if}
            </span>
          </div>
        </div>

        {#if summary.blockers.length > 0}
          <div class="plan-block">
            <b>Очередь нельзя запустить — устраните причины:</b>
            <ul>
              {#each summary.blockers as blocker (blocker)}
                <li>{blocker}</li>
              {/each}
            </ul>
            <span class="muted">Уберите проблемные пункты кнопкой «Убрать» или обновите данные каталога/индекса пакетов.</span>
          </div>
        {/if}

        {#if summary.risk_item_ids.length > 0}
          <label class="plan-check warn">
            <input
              type="checkbox"
              checked={acceptRisks}
              onchange={(event) => (acceptRisks = event.currentTarget.checked)}
            />
            <span>
              <b>Принимаю предупреждения о рисках</b> для: {summary.risk_titles.join(', ')}. Файл может
              быть без подтверждённой контрольной суммы и/или без доверенной подписи Authenticode;
              подпись окончательно проверяется после загрузки, и при недоверенной подписи установка
              без этого согласия невозможна.
            </span>
          </label>
        {/if}

        {#each summary.special_items as entry (entry.id)}
          <label class="plan-check special">
            <input
              type="checkbox"
              checked={specialChecked[entry.id] === true}
              onchange={(event) => toggleSpecial(entry.id, event.currentTarget.checked)}
            />
            <span>
              <b>Отдельное подтверждение для «{entry.title}»:</b> каталог отмечает возможное изменение
              системного поведения ({entry.flags.map(reviewFlagLabel).join('; ')}). Подтверждаю
              установку/обновление этого пункта отдельно от общего согласия; App Hub не меняет оболочку
              и системные механизмы самостоятельно.
            </span>
          </label>
        {/each}

        {#each summary.backup_items as entry (entry.id)}
          <label class="plan-check backup">
            <input
              type="checkbox"
              checked={backupChecked[entry.id] === true}
              onchange={(event) => toggleBackup(entry.id, event.currentTarget.checked)}
            />
            <span>
              <b>Сохранить резервную копию конфигурации «{entry.title}»</b> (пути из описания пакета:
              <code class="code">{entry.paths.join(', ')}</code>). Копируются только эти пути из папки
              установки в папку резервных копий App Hub; без отметки копия не создаётся. Убедитесь, что
              в файлах нет секретов, которые не должны копироваться.
            </span>
          </label>
        {/each}

        <div class="plan-actions">
          <button class="btn primary" type="button" onclick={confirmQueue} disabled={!canConfirm}>
            <Icon name="download" class="ic-sm" />
            {confirmBusy ? 'Запуск…' : 'Подтвердить и запустить очередь'}
          </button>
          <button class="btn ghost" type="button" onclick={cancelQueue} disabled={cancelBusy}>
            Отменить ожидающие
          </button>
          {#if !specialDone}
            <span class="tiny warn-text">Отметьте отдельные подтверждения для всех отмеченных каталогом пунктов.</span>
          {:else if !riskDone}
            <span class="tiny warn-text">Отметьте принятие предупреждений о рисках.</span>
          {:else if summary.blockers.length > 0}
            <span class="tiny warn-text">Сначала устраните блокирующие причины.</span>
          {:else}
            <span class="tiny">
              После подтверждения пункты выполняются последовательно: загрузка (если файла ещё нет) →
              проверка SHA-256 и подписи → установка Portable ZIP/EXE или запуск установщика EXE/MSI.
              Запущенный установщик не подавляется и не отменяется принудительно.
            </span>
          {/if}
        </div>

        <div class="plan-notes">
          {#each summary.notes as note (note)}
            <div class="plan-note"><Icon name="info" class="ic-sm" /><span>{note}</span></div>
          {/each}
        </div>
      </div>
    {/if}
  {/if}

  {#if queue?.summary && queue.summary.notes.length > 0}
    <p class="tiny">
      Очередь хранится {app.meta?.storage === 'sqlite' ? 'в SQLite и переживает перезапуск' : 'только в памяти вкладки (предпросмотр)'}.
      При закрытии приложения во время загрузки или установки активный пункт при следующем запуске
      помечается ошибкой «прервано». Удаление установленных программ и обновления — в разделах
      «Установлено» и «Обновления».
      {#if queue.items.some((item) => item.started_at)}
        Последняя активность очереди: {formatDateTime(
          queue.items
            .map((item) => item.finished_at || item.started_at)
            .filter((value): value is string => Boolean(value))
            .sort()
            .at(-1) ?? new Date().toISOString(),
        )}.
      {/if}
    </p>
  {/if}

  <div class="section-head">
    <h2>Загрузки</h2>
    <span>
      SQLite{app.meta?.storage === 'sqlite' ? '' : ' (в предпросмотре — имитация)'} · всего {app.downloads.length}{activeDownloads > 0
        ? ` · выполняется ${activeDownloads}`
        : ''}
    </span>
  </div>

  <div class="panel">
    {#if app.downloadsError}
      <div class="notice rose" style="margin: 12px 14px" role="alert">
        <Icon name="alert" class="ic-sm" />
        <div>{app.downloadsError}</div>
      </div>
    {/if}
    {#if app.downloads.length === 0}
      <div class="empty dl-empty">
        <div class="empty-icon"><Icon name="download" class="ic-lg" /></div>
        <h3>Загрузок ещё не было</h3>
        <p>
          Загрузка запускается кнопкой «Скачать» в карточке приложения или автоматически при выполнении
          пункта очереди — она появляется, когда для записи есть пакет в индексе
          <code class="code">catalog/packages.json</code>.
          {#if (app.packageInfo?.count ?? 0) === 0}
            Сейчас в индексе {app.packageInfo?.count ?? 0} записей: в черновике каталога Edition 2 поле
            <code class="code">packages</code> не заполнено, проверенных официальных ссылок на
            установочные файлы нет. Движок загрузки и установки проверен на тестовых пакетах.
          {:else}
            В индексе пакетов записей: {app.packageInfo?.count}.
          {/if}
        </p>
        <a class="btn ghost" href="#catalog">Открыть каталог</a>
      </div>
    {:else}
      <div class="dl-list">
        {#each app.downloads as task (task.id)}
          <DownloadTaskRow {task} />
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .q-head-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 7px;
  }

  .q-rows {
    display: flex;
    flex-direction: column;
  }

  .cancel-box {
    margin: 0 14px 12px;
    padding: 10px 12px;
    border: 1px solid var(--amber-border);
    background: var(--amber-bg);
    border-radius: 11px;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .cancel-box b {
    font-size: 12.8px;
    color: var(--amber-ink);
  }

  .cancel-box p {
    margin: 0;
    font-size: 12.2px;
    line-height: 1.5;
    color: var(--ink-2);
  }

  .plan-box {
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 11px;
    margin-bottom: 18px;
  }

  .plan-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 11px;
  }

  .plan-fact {
    background: var(--panel-2);
    border: 1px solid var(--line);
    border-radius: 11px;
    padding: 9px 11px;
    font-size: 12.2px;
    line-height: 1.5;
    color: var(--ink-2);
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .plan-fact b {
    display: block;
    font-size: 11.8px;
    color: var(--muted);
    font-weight: 640;
    margin-bottom: 3px;
  }

  .plan-fact ul,
  .plan-block ul {
    margin: 0;
    padding-left: 17px;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .plan-fact .muted,
  .plan-fact span.muted {
    color: var(--muted);
    font-size: 11.5px;
  }

  .plan-block {
    background: var(--rose-bg);
    border: 1px solid var(--rose-border);
    border-radius: 11px;
    padding: 9px 11px;
    font-size: 12.2px;
    line-height: 1.5;
    color: var(--rose-ink);
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .plan-check {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 12.3px;
    line-height: 1.5;
    color: var(--ink-2);
    background: var(--panel-2);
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

  .plan-check.warn {
    border-color: var(--amber-border);
    background: var(--amber-bg);
  }

  .plan-check.special {
    border-color: var(--amber-border);
    background: var(--amber-bg);
    color: var(--amber-ink);
  }

  .plan-check.backup {
    border-style: dashed;
    border-color: var(--line-strong);
  }

  .plan-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }

  .plan-actions .tiny {
    margin: 0;
    flex: 1 1 240px;
  }

  .warn-text {
    color: var(--amber-ink);
  }

  .plan-notes {
    display: flex;
    flex-direction: column;
    gap: 5px;
    border-top: 1px dashed var(--line);
    padding-top: 10px;
  }

  .plan-note {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    font-size: 11.8px;
    color: var(--muted);
    line-height: 1.5;
  }

  .plan-note :global(.ic) {
    flex: 0 0 auto;
    margin-top: 2px;
  }

  .empty-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: center;
  }

  .dl-empty {
    padding: 22px 20px 18px;
  }

  .dl-list {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 12px 14px;
  }

  .spinner-sm {
    width: 14px;
    height: 14px;
    flex: 0 0 14px;
    border-radius: 50%;
    border: 2px solid var(--line);
    border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }

  @media (max-width: 860px) {
    .plan-grid {
      grid-template-columns: 1fr;
    }
  }
</style>

import type {
  AppRecord,
  CatalogFacets,
  CatalogFilters,
  CatalogItem,
  CatalogOverview,
  CatalogQuery,
  CatalogSearchResult,
  CategoryInfo,
  CompatibilityInfo,
  CompatibilityStatus,
  Edition2Verification,
  FacetCount,
  SystemInfo,
} from './types';

export const SHELL_FLAG = 'review_possible_shell_or_desktop_change';

export const VERIFICATION_LABELS: Record<string, string> = {
  catalog_checked_edition_2: 'Проверено редакцией 2',
  catalog_only: 'Только каталог',
  ecosystem_reference: 'Экосистема',
  name_only: 'Только имя',
};

export const VERIFICATION_SHORT: Record<string, string> = {
  catalog_checked_edition_2: 'Ред. 2',
  catalog_only: 'Каталог',
  ecosystem_reference: 'Экосистема',
  name_only: 'Имя',
};

export const VERIFICATION_ORDER = [
  'catalog_checked_edition_2',
  'catalog_only',
  'ecosystem_reference',
  'name_only',
] as const;

export type PillTone = 'blue' | 'teal' | 'amber' | 'rose' | 'violet' | 'gray';

export const VERIFICATION_TONE: Record<string, PillTone> = {
  catalog_checked_edition_2: 'teal',
  catalog_only: 'gray',
  ecosystem_reference: 'violet',
  name_only: 'amber',
};

export const RECORD_TYPE_LABELS: Record<string, string> = {
  application: 'Приложение',
  ecosystem_tool: 'Инструмент экосистемы',
  candidate_name: 'Имя-кандидат',
};

export const RECORD_TYPE_ORDER = ['application', 'ecosystem_tool', 'candidate_name'] as const;

export const LINK_STATUS_LABELS: Record<string, string> = {
  repository: 'Репозиторий',
  homepage: 'Официальный сайт',
  search_url: 'Только поиск GitHub',
  generic_github_url: 'Общая ссылка GitHub',
  catalog_aggregator_url: 'Ссылка на агрегатор',
  missing_url: 'Ссылка не найдена',
};

export const LINK_STATUS_ORDER = [
  'repository',
  'homepage',
  'search_url',
  'generic_github_url',
  'catalog_aggregator_url',
  'missing_url',
] as const;

export const CATEGORY_LABELS: Record<string, string> = {
  ai_tools: 'ИИ-инструменты',
  development: 'Разработка',
  graphics_media: 'Графика и медиа',
  files: 'Файлы и проводники',
  documents: 'Документы',
  communications_data_finance_games: 'Связь, данные, финансы, игры',
  terminals: 'Терминалы',
  network: 'Сеть',
  monitoring: 'Мониторинг и диагностика',
  desktop_shell: 'Рабочий стол и оболочка',
  devices_remote: 'Устройства и удалённый доступ',
  productivity_finance: 'Продуктивность и финансы',
  data: 'Данные',
  security: 'Безопасность',
  downloads: 'Загрузки',
  communications: 'Коммуникации',
  backup: 'Резервное копирование',
  browsers: 'Браузеры',
};

export const REVIEW_FLAG_LABELS: Record<string, string> = {
  [SHELL_FLAG]: 'Возможно изменение оболочки или рабочего стола',
  review_possible_admin_or_service: 'Возможны права администратора или служба',
  review_possible_external_paid: 'Возможны платные внешние сервисы',
};

export const AUDIT_FLAG_LABELS: Record<string, string> = {
  mentioned_win10_list: 'Упомянут в списке для Windows 10',
  mentioned_win11_list: 'Упомянут в списке для Windows 11',
  duplicate_occurrences: 'Несколько вхождений в каталоге',
  also_in_section_5_names: 'Также в списке имён раздела 5',
  appears_in_multiple_section5_groups: 'В нескольких группах раздела 5',
  catalog_aggregator_url_not_upstream: 'Ссылка ведёт на агрегатор, не на upstream',
  generic_github_url: 'Общая ссылка GitHub без конкретного репозитория',
  malformed_md_link: 'Повреждённая Markdown-ссылка в исходнике',
  missing_url: 'Ссылка отсутствует',
  multiple_distinct_urls: 'Несколько разных URL в каталоге',
  name_only: 'Запись только с именем',
  name_only_from_2_2: 'Имя из раздела 2.2 без описания',
  name_only_from_section_5: 'Имя из списка раздела 5',
  search_url_not_upstream: 'Ссылка на поиск GitHub, не на upstream',
  stack_missing: 'Стек не указан',
  summary_missing: 'Описание отсутствует',
};

// --- Совместимость, риск, бесплатность, зрелость, сортировка (Этап 2) ---

export const COMPATIBILITY_ORDER: readonly CompatibilityStatus[] = [
  'compatible',
  'likely_compatible',
  'needs_verification',
  'incompatible',
  'unknown',
];

export const COMPATIBILITY_LABELS: Record<CompatibilityStatus, string> = {
  compatible: 'Совместимо',
  likely_compatible: 'Вероятно совместимо',
  needs_verification: 'Требует проверки',
  incompatible: 'Не совместимо',
  unknown: 'Неизвестно',
};

/** Тон тега совместимости в интерфейсе. */
export const COMPATIBILITY_TONE: Record<CompatibilityStatus, string> = {
  compatible: 'ok',
  likely_compatible: 'info',
  needs_verification: 'warn',
  incompatible: 'bad',
  unknown: '',
};

export const RISK_ORDER = ['unknown', 'low', 'medium', 'high'] as const;

export const RISK_LABELS: Record<string, string> = {
  unknown: 'Неизвестно',
  low: 'Низкий',
  medium: 'Средний',
  high: 'Высокий',
};

export const FREE_STATUS_ORDER = [
  'unknown',
  'free_open_source',
  'free_with_limitations',
  'conditional_free',
  'paid_service_required',
] as const;

export const FREE_STATUS_LABELS: Record<string, string> = {
  unknown: 'Неизвестно',
  free_open_source: 'Открытый исходный код',
  free_with_limitations: 'Бесплатно с ограничениями',
  conditional_free: 'Условно бесплатно',
  paid_service_required: 'Нужен платный сервис',
};

export const MATURITY_ORDER = ['A', 'A/B', 'B', 'B/C', 'C', 'other', 'unknown'] as const;

export const MATURITY_LABELS: Record<string, string> = {
  A: 'A',
  'A/B': 'A/B',
  B: 'B',
  'B/C': 'B/C',
  C: 'C',
  other: 'Другая оценка',
  unknown: 'Не указана',
};

export const SORT_OPTIONS = [
  { value: 'catalog', label: 'Порядок каталога' },
  { value: 'name', label: 'По названию (А–Я)' },
  { value: 'status', label: 'По статусу проверки' },
  { value: 'type', label: 'По типу записи' },
] as const;

export const CATEGORY_QUICK_PICKS = ['files', 'terminals', 'ai_tools', 'monitoring'];

export function categoryLabel(slug: string): string {
  return CATEGORY_LABELS[slug] ?? slug;
}

export function reviewFlagLabel(flag: string): string {
  return REVIEW_FLAG_LABELS[flag] ?? flag;
}

export function auditFlagLabel(flag: string): string {
  return AUDIT_FLAG_LABELS[flag] ?? flag;
}

export function compatibilityLabel(status: string): string {
  return COMPATIBILITY_LABELS[status as CompatibilityStatus] ?? status;
}

// ---------------------------------------------------------------------------
// Совместимость с текущей системой — зеркало src-tauri/src/catalog/compat.rs
// ---------------------------------------------------------------------------

export interface CompatTarget {
  family: 'windows10' | 'windows11' | null;
  build: number | null;
  architecture: 'x64' | 'arm64' | 'x86' | null;
  display: string;
}

export function compatTargetFromSystem(system: SystemInfo | null | undefined): CompatTarget {
  const w = system?.windows;
  const family = w?.family === 'windows10' || w?.family === 'windows11' ? w.family : null;
  const architecture =
    w?.architecture === 'x64' || w?.architecture === 'arm64' || w?.architecture === 'x86'
      ? w.architecture
      : null;
  return {
    family,
    build: typeof w?.build === 'number' ? w.build : null,
    architecture,
    display: w?.display || 'целевая ОС не определена',
  };
}

const RELEASE_BUILDS: Record<'windows10' | 'windows11', Record<string, number>> = {
  windows10: {
    '1507': 10240,
    '1511': 10586,
    '1607': 14393,
    '1703': 15063,
    '1709': 16299,
    '1803': 17134,
    '1809': 17763,
    '1903': 18362,
    '1909': 18363,
    '2004': 19041,
    '20h2': 19042,
    '21h1': 19043,
    '21h2': 19044,
    '22h2': 19045,
  },
  windows11: {
    '21h2': 22000,
    '22h2': 22621,
    '23h2': 22631,
    '24h2': 26100,
  },
};

/** Минимальная версия Windows → номер сборки; нераспознанное → null. */
export function parseMinBuild(raw: string, family: 'windows10' | 'windows11'): number | null {
  let cleaned = raw.trim();
  if (cleaned.startsWith('>=')) cleaned = cleaned.slice(2).trim();
  else if (cleaned.startsWith('≥')) cleaned = cleaned.slice(1).trim();
  cleaned = cleaned.toLowerCase();
  if (!cleaned) return null;

  if (/^\d+$/.test(cleaned)) {
    const number = Number(cleaned);
    if (number >= 10240) return number;
    return RELEASE_BUILDS[family][cleaned] ?? null;
  }
  if (cleaned.startsWith('10.0.')) {
    const rest = cleaned.slice('10.0.'.length).trim();
    if (/^\d+$/.test(rest)) {
      const build = Number(rest);
      if (build >= 10240) return build;
    }
  }
  return RELEASE_BUILDS[family][cleaned] ?? null;
}

/** Расчёт совместимости записи с целевой системой (те же правила, что в Rust). */
export function evaluateCompatibility(app: AppRecord, target: CompatTarget): CompatibilityInfo {
  const info = (status: CompatibilityStatus, reasons: string[]): CompatibilityInfo => ({
    status,
    target: target.display,
    reasons,
  });

  if (!target.family) {
    return info('unknown', [
      `Целевая ОС (Windows 10/11) не определена (${target.display}), совместимость не оценивается.`,
    ]);
  }
  if (target.build === null) {
    return info('unknown', ['Не определена сборка Windows — совместимость не оценивается.']);
  }
  const build = target.build;
  const osLabel = target.family === 'windows10' ? 'Windows 10' : 'Windows 11';
  const otherLabel = target.family === 'windows10' ? 'Windows 11' : 'Windows 10';
  const support = target.family === 'windows10' ? app.windows.win10 : app.windows.win11;
  const other = target.family === 'windows10' ? app.windows.win11 : app.windows.win10;

  if (
    target.architecture &&
    app.architectures.length > 0 &&
    !app.architectures.includes(target.architecture)
  ) {
    return info('incompatible', [
      `В каталоге указаны архитектуры: ${app.architectures.join(', ')} — текущая система ${target.architecture} (по данным каталога, не проверено).`,
    ]);
  }

  if (support.supported === false) {
    return info('incompatible', [
      `В каталоге указано: ${osLabel} не поддерживается (supported = false).`,
    ]);
  }

  if (support.supported === true) {
    const minimumRaw = support.minimum?.trim() || null;
    const minBuild = minimumRaw ? parseMinBuild(minimumRaw, target.family) : null;
    if (minBuild !== null && build < minBuild) {
      return info('incompatible', [
        `Требуется ${osLabel} сборки ${minBuild} или новее, текущая сборка — ${build}.`,
      ]);
    }
    if (minBuild !== null) {
      let archNote = 'архитектура в каталоге не указана.';
      if (target.architecture && app.architectures.length > 0) {
        archNote = app.architectures.includes(target.architecture)
          ? `архитектура ${target.architecture} указана в каталоге.`
          : `архитектура ${target.architecture} в каталоге не указана.`;
      }
      const reason = `${osLabel}: supported = true, минимум ${minBuild} (текущая сборка ${build}); ${archNote}`;
      return target.architecture && app.architectures.length > 0
        ? info('compatible', [reason])
        : info('likely_compatible', [reason]);
    }
    return info('likely_compatible', [
      minimumRaw
        ? `${osLabel}: supported = true, но минимальная версия «${minimumRaw}» не распознана — точный минимум не подтверждён.`
        : `${osLabel}: supported = true, минимальная версия в каталоге не указана — точный минимум не подтверждён.`,
    ]);
  }

  // supported === null
  if (other.supported === true) {
    return info('needs_verification', [
      `В каталоге подтверждена только ${otherLabel} (supported = true); для ${osLabel} данных нет (supported = null).`,
    ]);
  }
  if (target.architecture && app.architectures.includes(target.architecture)) {
    return info('needs_verification', [
      `Поддержка ${osLabel} не подтверждена (supported = null), но архитектура ${target.architecture} упомянута в каталоге.`,
    ]);
  }
  return info('unknown', [
    `Поля windows.* не заполнены (supported = null) — совместимость с ${osLabel} не проверялась.`,
  ]);
}

// ---------------------------------------------------------------------------
// Поиск и фильтрация в браузерном предпросмотре (зеркало repository.rs)
// ---------------------------------------------------------------------------

/** Нормализация для поиска: нижний регистр, ё→е, одиночные пробелы. */
export function normalizeText(value: string): string {
  return value.toLowerCase().replace(/ё/g, 'е').replace(/\s+/g, ' ').trim();
}

function pushLabel(parts: string[], labels: Record<string, string>, key: string): void {
  const label = labels[key];
  if (label) parts.push(label);
}

/** Поисковый текст записи; совпадает с `build_search_text` в Rust. */
export function buildSearchText(app: AppRecord): string {
  const parts: string[] = [
    app.id,
    app.name,
    app.summary,
    app.stack_raw,
    app.license,
    app.maturity,
    app.record_type,
    app.verification_status,
    app.link_status,
  ];
  pushLabel(parts, RECORD_TYPE_LABELS, app.record_type);
  pushLabel(parts, VERIFICATION_LABELS, app.verification_status);
  pushLabel(parts, LINK_STATUS_LABELS, app.link_status);
  for (const slug of app.categories) {
    parts.push(slug);
    pushLabel(parts, CATEGORY_LABELS, slug);
  }
  for (const flag of app.review_flags) parts.push(REVIEW_FLAG_LABELS[flag] ?? flag);
  for (const flag of app.audit_flags) parts.push(AUDIT_FLAG_LABELS[flag] ?? flag);
  const e2 = app.edition2_verification;
  if (e2) parts.push(e2.windows, e2.stack_license, e2.findings, e2.recommendation);
  return normalizeText(parts.join(' '));
}

export function maturityBucket(maturity: string): string {
  if (maturity === '' || maturity === 'unknown') return 'unknown';
  if (maturity === 'A' || maturity === 'A/B' || maturity === 'B' || maturity === 'B/C' || maturity === 'C') {
    return maturity;
  }
  return 'other';
}

function compareStrings(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

function nameSortKey(name: string): string {
  return name.trim().toLowerCase().replace(/ё/g, 'е');
}

function pickValue(value: string | undefined, allowed: readonly string[]): string {
  const trimmed = value?.trim() ?? '';
  return allowed.includes(trimmed) ? trimmed : '';
}

function orderedCounts(map: Map<string, number>, order: readonly string[]): FacetCount[] {
  const result: FacetCount[] = order.map((value) => ({ value, count: map.get(value) ?? 0 }));
  const extras = [...map.keys()].filter((key) => !order.includes(key)).sort(compareStrings);
  for (const value of extras) result.push({ value, count: map.get(value) ?? 0 });
  return result;
}

function countBy<T>(items: readonly T[], key: (item: T) => string): Map<string, number> {
  const map = new Map<string, number>();
  for (const item of items) {
    const value = key(item);
    map.set(value, (map.get(value) ?? 0) + 1);
  }
  return map;
}

/** Фасеты по всему каталогу (зеркало `compute_facets` в Rust). */
export function buildFacetsLocal(apps: readonly AppRecord[], target: CompatTarget): CatalogFacets {
  const categories = new Map<string, number>();
  for (const app of apps) {
    for (const slug of app.categories) categories.set(slug, (categories.get(slug) ?? 0) + 1);
  }
  const categoryFacets: FacetCount[] = [...categories.entries()]
    .map(([value, count]) => ({ value, count }))
    .sort((a, b) => b.count - a.count || compareStrings(a.value, b.value));

  const flags = new Map<string, number>();
  for (const app of apps) {
    for (const flag of app.review_flags) flags.set(flag, (flags.get(flag) ?? 0) + 1);
  }
  const flagFacets: FacetCount[] = [...flags.entries()]
    .map(([value, count]) => ({ value, count }))
    .sort((a, b) => b.count - a.count || compareStrings(a.value, b.value));

  const licenseMap = countBy(apps, (app) => (app.license === '' ? 'unknown' : app.license));
  const licenses: FacetCount[] = [...licenseMap.entries()]
    .filter(([value]) => value !== 'unknown')
    .map(([value, count]) => ({ value, count }))
    .sort((a, b) => b.count - a.count || compareStrings(a.value, b.value));
  if (licenseMap.has('unknown')) licenses.push({ value: 'unknown', count: licenseMap.get('unknown')! });

  return {
    total: apps.length,
    record_types: orderedCounts(countBy(apps, (app) => app.record_type), RECORD_TYPE_ORDER),
    verification_status: orderedCounts(
      countBy(apps, (app) => app.verification_status),
      VERIFICATION_ORDER,
    ),
    link_status: orderedCounts(countBy(apps, (app) => app.link_status), LINK_STATUS_ORDER),
    categories: categoryFacets,
    compatibility: orderedCounts(
      countBy(apps, (app) => evaluateCompatibility(app, target).status),
      COMPATIBILITY_ORDER,
    ),
    risk: orderedCounts(countBy(apps, (app) => app.risk), RISK_ORDER),
    free_status: orderedCounts(countBy(apps, (app) => app.free_status), FREE_STATUS_ORDER),
    licenses,
    maturity: orderedCounts(countBy(apps, (app) => maturityBucket(app.maturity)), MATURITY_ORDER),
    flags: flagFacets,
  };
}

/** Поиск, фильтры, сортировка и пагинация (зеркало `repository::search`). */
export function searchCatalogLocal(
  apps: readonly AppRecord[],
  query: CatalogQuery,
  target: CompatTarget,
): CatalogSearchResult {
  const tokens = normalizeText(query.q ?? '').split(' ').filter(Boolean);
  const haystacks = tokens.length > 0 ? apps.map((app) => buildSearchText(app)) : [];
  const status = pickValue(query.status, VERIFICATION_ORDER);
  const recordType = pickValue(query.record_type, RECORD_TYPE_ORDER);
  const category = pickValue(query.category, Object.keys(CATEGORY_LABELS));
  const linkStatus = pickValue(query.link_status, LINK_STATUS_ORDER);
  const licenseRaw = query.license?.trim() ?? '';
  const license = [...licenseRaw].length <= 100 ? licenseRaw : '';
  const maturity = pickValue(query.maturity, MATURITY_ORDER);
  const risk = pickValue(query.risk, RISK_ORDER);
  const freeStatus = pickValue(query.free_status, FREE_STATUS_ORDER);
  const flagRaw = query.flag?.trim() ?? '';
  const flag = [...flagRaw].length <= 100 ? flagRaw : '';
  const compatFilter = pickValue(query.compatibility, COMPATIBILITY_ORDER) as
    | CompatibilityStatus
    | '';

  const indexed = apps.map((app, index) => ({
    app,
    index,
    haystack: haystacks[index] ?? '',
  }));

  const matched: (CatalogItem & { index: number })[] = [];
  for (const entry of indexed) {
    const { app } = entry;
    if (tokens.length > 0 && !tokens.every((token) => entry.haystack.includes(token))) continue;
    if (status && app.verification_status !== status) continue;
    if (recordType && app.record_type !== recordType) continue;
    if (category && !app.categories.includes(category)) continue;
    if (linkStatus && app.link_status !== linkStatus) continue;
    if (license && app.license !== license) continue;
    if (maturity && maturityBucket(app.maturity) !== maturity) continue;
    if (risk && app.risk !== risk) continue;
    if (freeStatus && app.free_status !== freeStatus) continue;
    if (flag && !app.review_flags.includes(flag)) continue;
    const compatibility = evaluateCompatibility(app, target);
    if (compatFilter && compatibility.status !== compatFilter) continue;
    matched.push({ app, compatibility, index: entry.index });
  }

  const sort = query.sort?.trim() ?? 'catalog';
  const statusRank = (value: string): number => {
    const rank = (VERIFICATION_ORDER as readonly string[]).indexOf(value);
    return rank >= 0 ? rank : VERIFICATION_ORDER.length;
  };
  const typeRank = (value: string): number => {
    const rank = (RECORD_TYPE_ORDER as readonly string[]).indexOf(value);
    return rank >= 0 ? rank : RECORD_TYPE_ORDER.length;
  };
  matched.sort((a, b) => {
    if (sort === 'name') {
      return (
        compareStrings(nameSortKey(a.app.name), nameSortKey(b.app.name)) || a.index - b.index
      );
    }
    if (sort === 'status') {
      return (
        statusRank(a.app.verification_status) - statusRank(b.app.verification_status) ||
        a.index - b.index
      );
    }
    if (sort === 'type') {
      return typeRank(a.app.record_type) - typeRank(b.app.record_type) || a.index - b.index;
    }
    return a.index - b.index;
  });

  const total = matched.length;
  const offset = Math.max(0, Math.floor(query.offset ?? 0));
  const limit = Math.min(200, Math.max(1, Math.floor(query.limit ?? 48)));
  const items: CatalogItem[] = matched
    .slice(offset, offset + limit)
    .map(({ app, compatibility }) => ({ app, compatibility }));

  return {
    items,
    total,
    offset,
    limit,
    facets: buildFacetsLocal(apps, target),
  };
}

export function getCategoriesLocal(apps: readonly AppRecord[]): CategoryInfo[] {
  const map = new Map<string, { count: number; examples: string[] }>();
  for (const app of apps) {
    for (const slug of app.categories) {
      const entry = map.get(slug) ?? { count: 0, examples: [] };
      entry.count += 1;
      if (entry.examples.length < 3) entry.examples.push(app.name);
      map.set(slug, entry);
    }
  }
  return [...map.entries()]
    .map(([slug, value]) => ({ slug, count: value.count, examples: value.examples }))
    .sort((a, b) => b.count - a.count || compareStrings(a.slug, b.slug));
}

/** Подборки обзора (зеркало `repository::get_overview`). */
export function getOverviewLocal(apps: readonly AppRecord[], target: CompatTarget): CatalogOverview {
  const recommendations = apps
    .filter(
      (app) =>
        app.verification_status === 'catalog_checked_edition_2' &&
        app.record_type === 'application' &&
        app.summary.trim().length > 0 &&
        !app.review_flags.includes(SHELL_FLAG),
    )
    .slice(0, 6);
  const attention = apps.filter((app) => app.review_flags.includes(SHELL_FLAG)).slice(0, 4);
  return {
    recommendations,
    attention,
    categories: getCategoriesLocal(apps),
    facets: buildFacetsLocal(apps, target),
  };
}

export function getAppLocal(
  apps: readonly AppRecord[],
  id: string,
  target: CompatTarget,
): CatalogItem | null {
  const app = apps.find((item) => item.id === id);
  if (!app) return null;
  return { app, compatibility: evaluateCompatibility(app, target) };
}

/** Фильтры из hash-адреса → запрос к ядру каталога. */
export function toCatalogQuery(
  filters: CatalogFilters,
  limit?: number,
  offset?: number,
): CatalogQuery {
  const query: CatalogQuery = {};
  if (filters.q?.trim()) query.q = filters.q.trim();
  if (filters.status?.trim()) query.status = filters.status.trim();
  if (filters.category?.trim()) query.category = filters.category.trim();
  if (filters.type?.trim()) query.record_type = filters.type.trim();
  if (filters.link?.trim()) query.link_status = filters.link.trim();
  if (filters.compat?.trim()) query.compatibility = filters.compat.trim();
  if (filters.license?.trim()) query.license = filters.license.trim();
  if (filters.maturity?.trim()) query.maturity = filters.maturity.trim();
  if (filters.risk?.trim()) query.risk = filters.risk.trim();
  if (filters.free?.trim()) query.free_status = filters.free.trim();
  if (filters.flag?.trim()) query.flag = filters.flag.trim();
  if (filters.sort?.trim() && filters.sort.trim() !== 'catalog') query.sort = filters.sort.trim();
  if (limit !== undefined) query.limit = limit;
  if (offset !== undefined) query.offset = offset;
  return query;
}

// ---------------------------------------------------------------------------
// Ссылки, отображение, форматирование
// ---------------------------------------------------------------------------

export interface PrimaryLink {
  url: string;
  label: string;
  kind: 'repository' | 'homepage' | 'releases';
}

/** Прямая официальная ссылка из нормализованных полей (не поиск и не агрегатор). */
export function getPrimaryLink(app: AppRecord): PrimaryLink | null {
  if (app.repository) return { url: app.repository, label: 'Репозиторий', kind: 'repository' };
  if (app.official_homepage) {
    return { url: app.official_homepage, label: 'Официальный сайт', kind: 'homepage' };
  }
  return null;
}

export function getReleasesLink(app: AppRecord): PrimaryLink | null {
  if (app.releases) return { url: app.releases, label: 'Релизы', kind: 'releases' };
  return null;
}

const TILE_GRADIENTS = [
  'linear-gradient(135deg,#1e3a8a,#3b82f6)',
  'linear-gradient(135deg,#0f766e,#22d3ee)',
  'linear-gradient(135deg,#5b21b6,#a78bfa)',
  'linear-gradient(135deg,#0369a1,#38bdf8)',
  'linear-gradient(135deg,#0e7490,#2dd4bf)',
  'linear-gradient(135deg,#4338ca,#818cf8)',
  'linear-gradient(135deg,#7c2d12,#fb923c)',
  'linear-gradient(135deg,#134e4a,#2dd4bf)',
  'linear-gradient(135deg,#1d4ed8,#60a5fa)',
  'linear-gradient(135deg,#6d28d9,#c084fc)',
];

/** Детерминированная плитка-инициал (не логотип приложения). */
export function tileGradient(id: string): string {
  let hash = 0;
  for (let i = 0; i < id.length; i += 1) {
    hash = (hash * 31 + id.charCodeAt(i)) >>> 0;
  }
  return TILE_GRADIENTS[hash % TILE_GRADIENTS.length];
}

export function appInitial(name: string): string {
  const cleaned = name.replace(/[^A-Za-zА-Яа-яЁё0-9]/g, '');
  return (cleaned.slice(0, 1) || '?').toUpperCase();
}

export function hasValue(value: unknown): boolean {
  if (value === null || value === undefined) return false;
  if (typeof value === 'string') return value.trim().length > 0 && value.trim() !== 'unknown';
  return true;
}

/** Отображаемое значение поля или честная пометка об отсутствии данных. */
export function displayOrUnknown(value: string | null | undefined, unknownLabel = 'не указано'): string {
  if (!hasValue(value)) return unknownLabel;
  return String(value);
}

export function stackOrUnknown(app: AppRecord): string {
  return displayOrUnknown(app.stack_raw, 'не указан');
}

export function licenseOrUnknown(app: AppRecord): string {
  return displayOrUnknown(app.license, 'не проверена');
}

export function maturityOrUnknown(app: AppRecord): string {
  return displayOrUnknown(app.maturity, 'нет оценки');
}

export function edition2Date(e2: Edition2Verification | null): string {
  return e2?.checked_on ?? '—';
}

export function formatDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return new Intl.DateTimeFormat('ru-RU', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
  }).format(date);
}

export function formatTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return new Intl.DateTimeFormat('ru-RU', {
    day: '2-digit',
    month: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  }).format(date);
}

export function formatDateTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return new Intl.DateTimeFormat('ru-RU', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  }).format(date);
}

export function formatBytesRu(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined || !Number.isFinite(bytes) || bytes < 0) return '—';
  const units = ['Б', 'КБ', 'МБ', 'ГБ', 'ТБ'];
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = unit === 0 ? 0 : value >= 100 ? 0 : 1;
  return `${value.toLocaleString('ru-RU', { maximumFractionDigits: digits })} ${units[unit]}`;
}

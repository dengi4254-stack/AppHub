import type { IconName } from './icons';
import type { CatalogFilters } from './types';

export type RouteName =
  | 'overview'
  | 'catalog'
  | 'categories'
  | 'card'
  | 'installed'
  | 'updates'
  | 'queue'
  | 'history'
  | 'settings';

export interface Route extends CatalogFilters {
  name: RouteName;
  id?: string;
}

export const NAV_ITEMS: { name: RouteName; label: string; icon: IconName }[] = [
  { name: 'overview', label: 'Обзор', icon: 'home' },
  { name: 'catalog', label: 'Каталог', icon: 'grid' },
  { name: 'categories', label: 'Категории', icon: 'layers' },
  { name: 'installed', label: 'Установлено', icon: 'box' },
  { name: 'updates', label: 'Обновления', icon: 'refresh' },
  { name: 'queue', label: 'Очередь', icon: 'list' },
  { name: 'history', label: 'История', icon: 'clock' },
];

export const SECTION_TITLES: Record<RouteName, string> = {
  overview: 'Обзор',
  catalog: 'Каталог',
  categories: 'Категории',
  card: 'Карточка приложения',
  installed: 'Установлено',
  updates: 'Обновления',
  queue: 'Очередь',
  history: 'История',
  settings: 'Настройки',
};

/** Параметры фильтров каталога в hash-адресе (порядок фиксирован). */
const FILTER_KEYS = [
  'q',
  'status',
  'category',
  'type',
  'link',
  'compat',
  'license',
  'maturity',
  'risk',
  'free',
  'flag',
  'sort',
] as const;

function clean(value: string | null | undefined): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

/** Собирает hash для каталога с непустыми параметрами. */
export function buildCatalogHash(filters: CatalogFilters = {}): string {
  const params = new URLSearchParams();
  for (const key of FILTER_KEYS) {
    const value = clean(filters[key]);
    // Сортировка по умолчанию в адрес не пишется — короткие ссылки без лишнего шума.
    if (key === 'sort' && value === 'catalog') continue;
    if (value) params.set(key, value);
  }
  const query = params.toString();
  return query ? `#catalog?${query}` : '#catalog';
}

/** Собирает hash для произвольного маршрута. */
export function routeToHash(route: Route): string {
  if (route.name === 'catalog') return buildCatalogHash(route);
  if (route.name === 'card') return `#card/${encodeURIComponent(route.id ?? '')}`;
  return `#${route.name}`;
}

/** Разбирает hash в маршрут; неизвестные значения ведут на обзор. */
export function parseHash(hash: string): Route {
  const raw = hash.replace(/^#\/?/, '');
  if (!raw) return { name: 'overview' };

  if (raw.startsWith('catalog')) {
    const queryIndex = raw.indexOf('?');
    const params = new URLSearchParams(queryIndex >= 0 ? raw.slice(queryIndex + 1) : '');
    const route: Route = { name: 'catalog' };
    for (const key of FILTER_KEYS) {
      const value = clean(params.get(key));
      if (value) route[key] = value;
    }
    return route;
  }

  if (raw.startsWith('card/')) {
    let id = raw.slice('card/'.length);
    try {
      id = decodeURIComponent(id);
    } catch {
      // оставляем как есть
    }
    return id ? { name: 'card', id } : { name: 'catalog' };
  }

  const name = raw.split('?')[0] as RouteName;
  if (NAV_ITEMS.some((item) => item.name === name) || name === 'settings') {
    return { name };
  }
  return { name: 'overview' };
}

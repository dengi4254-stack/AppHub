import { describe, expect, it } from 'vitest';
import { buildCatalogHash, parseHash, routeToHash } from './router';

describe('hash-роутинг', () => {
  it('разбирает основные разделы', () => {
    expect(parseHash('')).toEqual({ name: 'overview' });
    expect(parseHash('#overview').name).toBe('overview');
    expect(parseHash('#catalog').name).toBe('catalog');
    expect(parseHash('#categories').name).toBe('categories');
    expect(parseHash('#queue').name).toBe('queue');
    expect(parseHash('#history').name).toBe('history');
    expect(parseHash('#settings').name).toBe('settings');
    expect(parseHash('#installed').name).toBe('installed');
    expect(parseHash('#updates').name).toBe('updates');
  });

  it('разбирает карточку и декодирует id', () => {
    expect(parseHash('#card/rustwtm')).toEqual({ name: 'card', id: 'rustwtm' });
    expect(parseHash('#card/seelen%2Dui')).toEqual({ name: 'card', id: 'seelen-ui' });
    expect(parseHash('#card/')).toEqual({ name: 'catalog' });
  });

  it('неизвестный маршрут ведёт на обзор', () => {
    expect(parseHash('#nonsense')).toEqual({ name: 'overview' });
    expect(parseHash('#/catalog')).toMatchObject({ name: 'catalog' });
  });

  it('собирает и разбирает параметры каталога', () => {
    const hash = buildCatalogHash({ q: 'файловый менеджер', category: 'files', status: 'catalog_only' });
    const route = parseHash(hash);
    expect(route).toMatchObject({
      name: 'catalog',
      q: 'файловый менеджер',
      category: 'files',
      status: 'catalog_only',
    });
    expect(route.type).toBeUndefined();
    expect(hash.startsWith('#catalog?')).toBe(true);

    const empty = buildCatalogHash({ q: '   ', category: '' });
    expect(empty).toBe('#catalog');
  });

  it('поддерживает расширенные фильтры ядра каталога', () => {
    const hash = buildCatalogHash({
      q: 'rust',
      status: 'catalog_only',
      category: 'ai_tools',
      type: 'application',
      link: 'repository',
      compat: 'needs_verification',
      license: 'MIT OR Apache-2.0',
      maturity: 'A/B',
      risk: 'unknown',
      free: 'unknown',
      flag: 'review_possible_external_paid',
      sort: 'name',
    });
    expect(hash.startsWith('#catalog?')).toBe(true);
    expect(parseHash(hash)).toEqual({
      name: 'catalog',
      q: 'rust',
      status: 'catalog_only',
      category: 'ai_tools',
      type: 'application',
      link: 'repository',
      compat: 'needs_verification',
      license: 'MIT OR Apache-2.0',
      maturity: 'A/B',
      risk: 'unknown',
      free: 'unknown',
      flag: 'review_possible_external_paid',
      sort: 'name',
    });

    // Порядок параметров фиксирован, пустые значения опускаются.
    expect(buildCatalogHash({ sort: 'catalog' })).toBe('#catalog');
    expect(buildCatalogHash({ sort: 'name', compat: 'unknown', q: ' ai ' })).toBe(
      '#catalog?q=ai&compat=unknown&sort=name',
    );
  });

  it('routeToHash использует те же правила', () => {
    expect(routeToHash({ name: 'overview' })).toBe('#overview');
    expect(routeToHash({ name: 'card', id: 'cc-switch' })).toBe('#card/cc-switch');
    expect(routeToHash({ name: 'catalog', q: 'ai', type: 'ecosystem_tool' })).toBe(
      '#catalog?q=ai&type=ecosystem_tool',
    );
  });
});

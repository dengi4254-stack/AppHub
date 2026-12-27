import { describe, expect, it } from 'vitest';
import catalogJson from '../../catalog/apps.json';
import {
  appInitial,
  buildFacetsLocal,
  buildSearchText,
  categoryLabel,
  evaluateCompatibility,
  formatBytesRu,
  getAppLocal,
  getCategoriesLocal,
  getOverviewLocal,
  getPrimaryLink,
  maturityBucket,
  normalizeText,
  parseMinBuild,
  searchCatalogLocal,
  tileGradient,
  type CompatTarget,
} from './catalog';
import type { AppRecord, CatalogManifest, CatalogQuery, CatalogSearchResult } from './types';

const catalog = catalogJson as unknown as CatalogManifest;
const apps = catalog.apps;

const WIN10_X64: CompatTarget = {
  family: 'windows10',
  build: 19045,
  architecture: 'x64',
  display: 'Windows 10 · сборка 19045 · x64',
};

const WIN11_ARM64: CompatTarget = {
  family: 'windows11',
  build: 22621,
  architecture: 'arm64',
  display: 'Windows 11 · сборка 22621 · arm64',
};

function run(query: CatalogQuery, target: CompatTarget = WIN10_X64): CatalogSearchResult {
  return searchCatalogLocal(apps, query, target);
}

function ids(result: CatalogSearchResult): string[] {
  return result.items.map((item) => item.app.id);
}

function record(overrides: Partial<AppRecord>): AppRecord {
  return {
    ...apps[0],
    id: 'sample',
    name: 'Sample',
    categories: ['files'],
    architectures: [],
    risk: 'unknown',
    free_status: 'unknown',
    maturity: 'unknown',
    license: 'unknown',
    review_flags: [],
    audit_flags: [],
    edition2_verification: null,
    official_homepage: null,
    repository: null,
    releases: null,
    ...overrides,
  };
}

describe('черновик каталога как источник данных', () => {
  it('содержит 513 записей и согласованные счётчики', () => {
    expect(apps).toHaveLength(513);
    expect(catalog.schema_version).toBe('0.1.0-draft');
    expect(catalog.stats.records).toBe(513);
    expect(catalog.stats.record_types.application).toBe(219);
    expect(catalog.stats.verification_status.catalog_checked_edition_2).toBe(17);
    expect(catalog.stats.link_status.missing_url).toBe(291);
  });

  it('не зашивает записи в UI-модули: id и имена берутся из JSON', () => {
    const rustwtm = apps.find((app) => app.id === 'rustwtm');
    expect(rustwtm?.name).toBe('RustWTM');
    expect(rustwtm?.edition2_verification?.findings).toContain('ZIP');
    expect(apps.filter((app) => app.edition2_verification !== null)).toHaveLength(17);
  });
});

describe('совместимость с текущей системой (зеркало Rust)', () => {
  it('на реальном черновике: 502 неизвестно, 10 требует проверки, 1 не совместимо (x64)', () => {
    const facets = buildFacetsLocal(apps, WIN10_X64);
    const compat = Object.fromEntries(facets.compatibility.map((f) => [f.value, f.count]));
    expect(compat).toEqual({
      compatible: 0,
      likely_compatible: 0,
      needs_verification: 10,
      incompatible: 1,
      unknown: 502,
    });

    const rustwtm = getAppLocal(apps, 'rustwtm', WIN10_X64)!;
    expect(rustwtm.compatibility.status).toBe('needs_verification');
    expect(rustwtm.compatibility.reasons[0]).toContain('архитектура x64');

    const rexplorer = getAppLocal(apps, 'rexplorer', WIN10_X64)!;
    expect(rexplorer.compatibility.status).toBe('incompatible');
    expect(rexplorer.compatibility.reasons[0]).toContain('arm64');

    const zoxide = getAppLocal(apps, 'zoxide', WIN10_X64)!;
    expect(zoxide.compatibility.status).toBe('unknown');
    expect(zoxide.compatibility.reasons[0]).toContain('не заполнены');
  });

  it('другая цель — Windows 11 arm64: 4 требует проверки, 7 не совместимо', () => {
    const facets = buildFacetsLocal(apps, WIN11_ARM64);
    const compat = Object.fromEntries(facets.compatibility.map((f) => [f.value, f.count]));
    expect(compat.needs_verification).toBe(4);
    expect(compat.incompatible).toBe(7);
    expect(compat.unknown).toBe(502);
  });

  it('фильтр по совместимости работает', () => {
    const needs = run({ compatibility: 'needs_verification' });
    expect(needs.total).toBe(10);
    expect(needs.items.every((item) => item.compatibility.status === 'needs_verification')).toBe(true);
    expect(ids(run({ compatibility: 'incompatible' }))).toEqual(['rexplorer']);
    expect(run({ compatibility: 'compatible' }).total).toBe(0);
  });

  it('правила статусов: совместимо, вероятно, не совместимо, требует проверки, неизвестно', () => {
    const supports = (win10: boolean | null, min: string | null) => ({
      win10: { supported: win10, minimum: min, confidence: 'developer_claim' },
      win11: { supported: null, minimum: null, confidence: 'unknown' },
    });

    const full = record({ windows: supports(true, '1809'), architectures: ['x64'] });
    expect(evaluateCompatibility(full, WIN10_X64).status).toBe('compatible');

    const noArch = record({ windows: supports(true, '22H2'), architectures: [] });
    expect(evaluateCompatibility(noArch, WIN10_X64).status).toBe('likely_compatible');

    const noMin = record({ windows: supports(true, null), architectures: ['x64'] });
    expect(evaluateCompatibility(noMin, WIN10_X64).status).toBe('likely_compatible');

    const oddMin = record({ windows: supports(true, 'когда-нибудь'), architectures: ['x64'] });
    const oddResult = evaluateCompatibility(oddMin, WIN10_X64);
    expect(oddResult.status).toBe('likely_compatible');
    expect(oddResult.reasons[0]).toContain('не распознана');

    const newer = record({ windows: supports(true, '26100'), architectures: ['x64'] });
    expect(evaluateCompatibility(newer, WIN10_X64).status).toBe('incompatible');

    const denied = record({ windows: supports(false, null), architectures: [] });
    expect(evaluateCompatibility(denied, WIN10_X64).status).toBe('incompatible');

    const otherOnly = record({
      windows: {
        win10: { supported: null, minimum: null, confidence: 'unknown' },
        win11: { supported: true, minimum: null, confidence: 'developer_claim' },
      },
    });
    const otherResult = evaluateCompatibility(otherOnly, WIN10_X64);
    expect(otherResult.status).toBe('needs_verification');
    expect(otherResult.reasons[0]).toContain('Windows 11');

    const armOnly = record({ architectures: ['arm64'] });
    expect(evaluateCompatibility(armOnly, WIN10_X64).status).toBe('incompatible');

    const empty = record({});
    expect(evaluateCompatibility(empty, WIN10_X64).status).toBe('unknown');

    const noTarget = evaluateCompatibility(full, {
      family: null,
      build: null,
      architecture: null,
      display: 'браузерный предпросмотр',
    });
    expect(noTarget.status).toBe('unknown');
  });

  it('разбирает минимальные версии Windows', () => {
    expect(parseMinBuild('17763', 'windows10')).toBe(17763);
    expect(parseMinBuild('1809', 'windows10')).toBe(17763);
    expect(parseMinBuild('22H2', 'windows10')).toBe(19045);
    expect(parseMinBuild('>= 22H2', 'windows10')).toBe(19045);
    expect(parseMinBuild('10.0.19041', 'windows10')).toBe(19041);
    expect(parseMinBuild('22H2', 'windows11')).toBe(22621);
    expect(parseMinBuild('24H2', 'windows11')).toBe(26100);
    expect(parseMinBuild('1809', 'windows11')).toBeNull();
    expect(parseMinBuild('soon', 'windows10')).toBeNull();
    expect(parseMinBuild('', 'windows10')).toBeNull();
  });
});

describe('searchCatalogLocal: фильтры, поиск и пагинация', () => {
  it('фильтрует по статусу проверки, категории и типу записи', () => {
    expect(run({ status: 'catalog_checked_edition_2' }).total).toBe(17);
    expect(run({ status: 'name_only' }).total).toBe(286);
    expect(run({ status: 'catalog_only' }).total).toBe(205);
    expect(run({ status: 'ecosystem_reference' }).total).toBe(5);

    const files = run({ category: 'files' });
    expect(files.total).toBe(52);
    expect(files.items.every((item) => item.app.categories.includes('files'))).toBe(true);

    const eco = run({ record_type: 'ecosystem_tool' });
    expect(eco.total).toBe(8);
    expect(eco.items.every((item) => item.app.record_type === 'ecosystem_tool')).toBe(true);
  });

  it('ищет по имени, описанию, стеку, лицензии, findings и русским подписям', () => {
    expect(run({ q: 'файловый менеджер' }).total).toBe(7);
    expect(run({ q: 'ФАЙЛОВЫЙ МЕНЕДЖЕР' }).total).toBe(7);
    expect(run({ q: '  файловый   менеджер ' }).total).toBe(7);
    expect(
      run({ q: 'файловый менеджер', status: 'catalog_checked_edition_2' }).total,
    ).toBe(5);
    expect(ids(run({ q: 'RustWTM' }))).toEqual(['rustwtm']);
    expect(run({ q: 'неслово-которого-нет' }).total).toBe(0);
    expect(run({ q: 'rustwtm неслово' }).total).toBe(0);

    // «%» — не шаблон LIKE; «__» буквально не встречается, «_» есть в кодах статусов.
    expect(run({ q: '%' }).total).toBe(0);
    expect(run({ q: '%%' }).total).toBe(0);
    expect(run({ q: '__' }).total).toBe(0);
    expect(run({ q: '_' }).total).toBeGreaterThan(0);

    // Поиск по русской подписи категории из search_text.
    expect(run({ q: 'ии-инструменты', category: 'ai_tools' }).total).toBe(108);

    const rustwtm = apps.find((app) => app.id === 'rustwtm')!;
    expect(buildSearchText(rustwtm)).toContain('проверено редакцией 2');
  });

  it('нормализует регистр и ё→е', () => {
    expect(normalizeText('  Ёлка   ФАЙЛ ')).toBe('елка файл');
  });

  it('комбинирует поиск, категорию и статус', () => {
    const result = run({ q: 'rust', category: 'ai_tools', status: 'catalog_checked_edition_2' });
    expect(result.total).toBeGreaterThan(0);
    expect(result.total).toBeLessThan(17);
    expect(
      result.items.every(
        (item) =>
          item.app.categories.includes('ai_tools') &&
          item.app.verification_status === 'catalog_checked_edition_2',
      ),
    ).toBe(true);
  });

  it('игнорирует неизвестные значения перечислимых фильтров', () => {
    expect(
      run({
        status: 'bogus',
        category: 'bogus',
        record_type: 'bogus',
        link_status: 'bogus',
        maturity: 'bogus',
        risk: 'bogus',
        free_status: 'bogus',
        compatibility: 'bogus',
        sort: 'bogus',
      }).total,
    ).toBe(513);
  });

  it('фильтрует по лицензии, зрелости, источнику, флагам, риску и бесплатности', () => {
    expect(run({ license: 'MIT' }).total).toBe(25);
    expect(run({ license: 'unknown' }).total).toBe(464);
    expect(run({ license: 'GPL-3.0' }).total).toBe(9);
    expect(run({ license: 'no-such-license' }).total).toBe(0);

    expect(run({ maturity: 'A' }).total).toBe(19);
    expect(run({ maturity: 'A/B' }).total).toBe(20);
    expect(run({ maturity: 'B/C' }).total).toBe(24);
    expect(run({ maturity: 'C' }).total).toBe(8);
    expect(run({ maturity: 'other' }).total).toBe(2);
    expect(run({ maturity: 'unknown' }).total).toBe(417);

    expect(run({ link_status: 'missing_url' }).total).toBe(291);
    expect(run({ link_status: 'repository' }).total).toBe(148);
    expect(run({ link_status: 'catalog_aggregator_url' }).total).toBe(1);

    expect(run({ flag: 'review_possible_shell_or_desktop_change' }).total).toBe(17);
    expect(run({ flag: 'review_possible_admin_or_service' }).total).toBe(9);
    expect(run({ flag: 'review_possible_external_paid' }).total).toBe(133);

    expect(run({ risk: 'unknown' }).total).toBe(513);
    expect(run({ risk: 'high' }).total).toBe(0);
    expect(run({ free_status: 'unknown' }).total).toBe(513);
    expect(run({ free_status: 'paid_service_required' }).total).toBe(0);
  });

  it('считает зрелость по корзинам', () => {
    expect(maturityBucket('A')).toBe('A');
    expect(maturityBucket('B/D для shell replacement')).toBe('other');
    expect(maturityBucket('unknown')).toBe('unknown');
    expect(maturityBucket('')).toBe('unknown');
  });

  it('пагинация: по умолчанию 48, смещения и ограничение 200', () => {
    const first = run({});
    expect(first.total).toBe(513);
    expect(first.items).toHaveLength(48);
    expect(first.offset).toBe(0);
    expect(first.limit).toBe(48);
    expect(ids(first)[0]).toBe('winrust');

    const page2 = run({ offset: 48 });
    expect(page2.items).toHaveLength(48);
    expect(ids(page2).some((id) => ids(first).includes(id))).toBe(false);

    expect(run({ offset: 500 }).items).toHaveLength(13);
    expect(run({ offset: 1000 }).items).toHaveLength(0);
    expect(run({ offset: 1000 }).total).toBe(513);

    const huge = run({ limit: 1000 });
    expect(huge.items).toHaveLength(200);
    expect(huge.limit).toBe(200);
  });

  it('сортировка: каталог, название, статус, тип', () => {
    const names = run({ sort: 'name', limit: 3 });
    expect(ids(names)).toEqual(['abtop', 'agent-usage', 'agent-usage-monitor']);

    const byStatus = run({ sort: 'status', limit: 200 });
    expect(
      byStatus.items.slice(0, 17).every((i) => i.app.verification_status === 'catalog_checked_edition_2'),
    ).toBe(true);
    expect(byStatus.items[17].app.verification_status).toBe('catalog_only');

    const eco = run({ sort: 'type', offset: 219, limit: 8 });
    expect(eco.items).toHaveLength(8);
    expect(eco.items.every((i) => i.app.record_type === 'ecosystem_tool')).toBe(true);

    const namesOnly = run({ sort: 'type', offset: 227, limit: 5 });
    expect(namesOnly.items.every((i) => i.app.record_type === 'candidate_name')).toBe(true);
  });
});

describe('фасеты, обзор, категории и ссылки', () => {
  it('фасеты покрывают все значения фильтров', () => {
    const facets = buildFacetsLocal(apps, WIN10_X64);
    const map = (list: { value: string; count: number }[]) =>
      Object.fromEntries(list.map((f) => [f.value, f.count]));

    expect(facets.total).toBe(513);
    expect(map(facets.record_types)).toEqual({ application: 219, ecosystem_tool: 8, candidate_name: 286 });
    expect(map(facets.verification_status)).toEqual({
      catalog_checked_edition_2: 17,
      catalog_only: 205,
      ecosystem_reference: 5,
      name_only: 286,
    });
    expect(map(facets.link_status)).toEqual({
      repository: 148,
      homepage: 1,
      search_url: 66,
      generic_github_url: 6,
      catalog_aggregator_url: 1,
      missing_url: 291,
    });

    expect(facets.categories).toHaveLength(18);
    expect(facets.categories[0]).toEqual({ value: 'ai_tools', count: 108 });
    expect(facets.categories.reduce((sum, c) => sum + c.count, 0)).toBe(578);

    expect(facets.risk).toHaveLength(4);
    expect(map(facets.risk).unknown).toBe(513);
    expect(facets.free_status).toHaveLength(5);
    expect(map(facets.free_status).unknown).toBe(513);

    // Лицензии: известные по убыванию количества, unknown — последняя.
    expect(facets.licenses.slice(0, 4).map((f) => [f.value, f.count])).toEqual([
      ['MIT', 25],
      ['GPL-3.0', 9],
      ['MIT OR Apache-2.0', 5],
      ['AGPL-3.0', 3],
    ]);
    expect(facets.licenses).toHaveLength(9);
    expect(facets.licenses[facets.licenses.length - 1]).toEqual({ value: 'unknown', count: 464 });

    expect(map(facets.maturity)).toEqual({
      A: 19,
      'A/B': 20,
      B: 23,
      'B/C': 24,
      C: 8,
      other: 2,
      unknown: 417,
    });

    expect(facets.flags).toHaveLength(3);
    expect(facets.flags[0]).toEqual({ value: 'review_possible_external_paid', count: 133 });
    expect(facets.flags).toContainEqual({ value: 'review_possible_shell_or_desktop_change', count: 17 });
    expect(facets.flags).toContainEqual({ value: 'review_possible_admin_or_service', count: 9 });
  });

  it('обзор: рекомендации, «требуют внимания» и категории', () => {
    const overview = getOverviewLocal(apps, WIN10_X64);
    expect(overview.recommendations.map((a) => a.id)).toEqual([
      'rustwtm',
      'keel',
      'filesmate',
      'teka',
      'worktrunk',
      'cc-switch',
    ]);
    expect(
      overview.recommendations.every(
        (a) => !a.review_flags.includes('review_possible_shell_or_desktop_change'),
      ),
    ).toBe(true);
    expect(overview.attention.map((a) => a.id)).toEqual(['winrust', 'seelen-ui', 'core', 'pixelperch']);
    expect(overview.categories).toHaveLength(18);
    expect(overview.categories[0]).toMatchObject({ slug: 'ai_tools', count: 108 });
    expect(overview.categories[0].examples).toHaveLength(3);
    expect(overview.categories.reduce((sum, c) => sum + c.count, 0)).toBe(578);
    expect(overview.facets.total).toBe(513);
  });

  it('категории: примеры идут в порядке каталога', () => {
    const categories = getCategoriesLocal(apps);
    expect(categories[0].slug).toBe('ai_tools');
    expect(categories[0].examples).toHaveLength(3);
    expect(categories.every((c) => c.examples.length > 0)).toBe(true);
  });

  it('карточка по id и прямая ссылка только для repository/homepage', () => {
    expect(getAppLocal(apps, 'rustwtm', WIN10_X64)?.app.edition2_verification?.findings).toContain('ZIP');
    expect(getAppLocal(apps, 'no-such-app', WIN10_X64)).toBeNull();

    expect(getPrimaryLink(apps.find((app) => app.id === 'rustwtm')!)?.kind).toBe('repository');
    expect(getPrimaryLink(apps.find((app) => app.id === 'windhawk')!)?.kind).toBe('homepage');
    expect(getPrimaryLink(apps.find((app) => app.id === 'wisp')!)).toBeNull();
    expect(getPrimaryLink(apps.find((app) => app.id === 'lm-studio')!)).toBeNull();
  });

  it('подписи, плитки и форматирование детерминированы', () => {
    expect(categoryLabel('ai_tools')).toBe('ИИ-инструменты');
    expect(categoryLabel('unknown_slug')).toBe('unknown_slug');
    expect(tileGradient('rustwtm')).toBe(tileGradient('rustwtm'));
    expect(appInitial('RustWTM')).toBe('R');
    expect(appInitial('7-Zip')).toBe('7');
    expect(formatBytesRu(null)).toBe('—');
    expect(formatBytesRu(1536)).toMatch(/^1[,.]5\s?КБ$/);
  });
});

import { describe, expect, it } from 'vitest';
import { appDescription, descriptionsCount } from './descriptions';

describe('описания из официальных источников', () => {
  it('содержит описания для приложений с GitHub-репозиторием', () => {
    expect(descriptionsCount()).toBeGreaterThan(350);
    const core = appDescription('core');
    expect(core?.short).toContain('keyboard launcher');
    expect(core?.source_url).toContain('github.com/pleiades-org/Core');
    expect((core?.text ?? '').length).toBeGreaterThan(40);
    expect(core?.source_label).toContain('GitHub');
  });

  it('даёт описание найденного репозитория для кандидата', () => {
    const warp = appDescription('warp');
    expect(warp?.source_kind).toBe('candidate_github');
    expect(warp?.short).toContain('Warp');
    expect(warp?.source_url).toContain('github.com/warpdotdev/warp');
  });

  it('возвращает null для записи без описания', () => {
    expect(appDescription('no-such-app-id')).toBeNull();
  });
});

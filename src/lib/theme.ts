import type { ResolvedTheme, ThemeSetting } from './types';

export interface ThemeOption {
  value: ThemeSetting;
  label: string;
  description: string;
}

export const THEME_OPTIONS: ThemeOption[] = [
  {
    value: 'light',
    label: 'Светлая',
    description: 'Светлый Fluent: белые панели, синий акцент, мягкие тени.',
  },
  {
    value: 'dark',
    label: 'Тёмная',
    description: 'Та же компоновка в тёмной палитре: глубокий синий фон и приглушённые панели.',
  },
  {
    value: 'system',
    label: 'Как в системе',
    description: 'Следовать параметру Windows «Режим приложения» (светлый/тёмный).',
  },
];

/** Чистая функция выбора темы: пригодится и в UI, и в тестах. */
export function resolveTheme(setting: ThemeSetting, prefersDark: boolean): ResolvedTheme {
  if (setting === 'dark') return 'dark';
  if (setting === 'light') return 'light';
  return prefersDark ? 'dark' : 'light';
}

export function systemPrefersDark(): boolean {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return false;
  return window.matchMedia('(prefers-color-scheme: dark)').matches;
}

export function applyTheme(theme: ResolvedTheme): void {
  if (typeof document === 'undefined') return;
  document.documentElement.dataset.theme = theme;
  document.documentElement.style.colorScheme = theme;
}

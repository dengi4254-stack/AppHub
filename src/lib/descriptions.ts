// Описания из официальных источников (GitHub: поле description и фрагмент README).
// Файл `catalog/descriptions.json` собирается скриптом из GitHub API; текст не
// переводится и не переписывается — в карточке он показывается как есть.
// Для 286 записей `candidate_name` используется описание найденного репозитория
// (кандидат не считается проверенным App Hub).

import raw from '../../catalog/descriptions.json';

export interface AppDescription {
  short?: string;
  text?: string;
  source_kind?: string;
  source_label?: string;
  source_url?: string;
}

const apps = ((raw as { apps?: Record<string, AppDescription> }).apps ?? {}) as Record<
  string,
  AppDescription
>;

export function appDescription(id: string): AppDescription | null {
  return apps[id] ?? null;
}

export function descriptionsCount(): number {
  return Object.keys(apps).length;
}

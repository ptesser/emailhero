import { DOCUMENT, inject, Injectable, isDevMode, LOCALE_ID } from '@angular/core';

export type Language = 'en' | 'it';

const storageKey = 'language';
const paths: Record<Language, string> = { en: '/', it: '/it/' };

const isLanguage = (value: string | null | undefined): value is Language =>
  value === 'en' || value === 'it';

function preferredLanguage(
  storage: Pick<Storage, 'getItem'>,
  systemLanguages: readonly string[],
): Language {
  const stored = storage.getItem(storageKey);
  if (isLanguage(stored)) {
    return stored;
  }
  return systemLanguages.map((tag) => tag.split('-')[0]).find(isLanguage) ?? 'en';
}

/** The window always opens on the English build, which hands over when another one is preferred. */
export function startRedirect(
  pathname: string,
  storage: Pick<Storage, 'getItem'>,
  systemLanguages: readonly string[],
  // ng serve has a single language
  singleLanguage = isDevMode(),
): string | null {
  const path = paths[preferredLanguage(storage, systemLanguages)];
  const atStart = pathname === '/' || pathname === '/index.html';
  return singleLanguage || !atStart || path === '/' ? null : path;
}

@Injectable({ providedIn: 'root' })
export class LanguageSettings {
  private readonly window = inject(DOCUMENT).defaultView;

  readonly current: Language = inject(LOCALE_ID).startsWith('it') ? 'it' : 'en';

  use(language: Language): void {
    this.window?.localStorage.setItem(storageKey, language);
    this.window?.location.assign(paths[language]);
  }
}

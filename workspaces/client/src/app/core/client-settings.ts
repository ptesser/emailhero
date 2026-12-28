import { DOCUMENT, inject, Injectable } from '@angular/core';
import { TUI_DARK_MODE_DEFAULT_KEY } from '@taiga-ui/core';

/** The entries of the window's storage that an export carries; the last topic stays behind. */
const keys = [
  'language',
  // the theme, where Taiga keeps it
  TUI_DARK_MODE_DEFAULT_KEY,
  'layout',
  'grouping',
  'sidebar',
  'notes',
  'sidebarWidth',
  'waitingLabel',
  'hiddenLabels',
  'filters',
];

/** The settings this window keeps on this computer, as an export carries them. */
@Injectable({ providedIn: 'root' })
export class ClientSettings {
  private readonly window = inject(DOCUMENT).defaultView;

  read(): Record<string, string> {
    const storage = this.window?.localStorage;
    return Object.fromEntries(
      keys.flatMap((key) => {
        const value = storage?.getItem(key);
        return value === null || value === undefined ? [] : [[key, value]];
      }),
    );
  }

  /** Only the known entries; the window uses them once it opens again. */
  restore(settings: Record<string, unknown>): void {
    for (const key of keys) {
      const value = settings[key];
      if (typeof value === 'string') this.window?.localStorage.setItem(key, value);
    }
  }

  reopen(): void {
    this.window?.location.assign('/');
  }
}

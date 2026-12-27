import { effect, inject, Injectable, signal } from '@angular/core';
import { TUI_DARK_MODE, TUI_DARK_MODE_KEY } from '@taiga-ui/core';
import { WA_LOCAL_STORAGE } from '@ng-web-apis/common';
import { Desktop } from './desktop';

/** System follows macOS, also while the app is open. */
export type Theme = 'system' | 'light' | 'dark';

/**
 * The theme chosen on this computer. Taiga keeps the choice and puts the dark theme on the page;
 * this names the choice and gives the title bar the same look.
 */
@Injectable({ providedIn: 'root' })
export class ThemeSettings {
  private readonly dark = inject(TUI_DARK_MODE);
  private readonly desktop = inject(Desktop);

  readonly theme = signal<Theme>(this.stored());
  /** Whether the app looks dark now, chosen or from macOS. */
  readonly isDark = this.dark.asReadonly();

  constructor() {
    effect(() => {
      const theme = this.theme();
      if (this.desktop.available)
        void this.desktop.useWindowTheme(theme === 'system' ? null : theme);
    });
  }

  use(theme: Theme): void {
    if (theme === 'system') this.dark.reset();
    else this.dark.set(theme === 'dark');
    this.theme.set(theme);
  }

  private stored(): Theme {
    const saved = inject(WA_LOCAL_STORAGE)?.getItem(inject(TUI_DARK_MODE_KEY));
    return saved ? (saved === 'true' ? 'dark' : 'light') : 'system';
  }
}

import { computed, inject, Injectable, resource } from '@angular/core';
import { Desktop } from './desktop';

/** The Gmail labels of all accounts, shared by the pages that show them or change them. */
@Injectable({ providedIn: 'root' })
export class GmailLabels {
  private readonly desktop = inject(Desktop);

  private readonly list = resource({
    loader: async () => (this.desktop.available ? this.desktop.gmailLabels() : []),
  });
  private readonly colors = resource({
    loader: async () => (this.desktop.available ? this.desktop.labelPalette() : []),
  });
  readonly labels = computed(() => (this.list.hasValue() ? this.list.value() : []));
  readonly palette = computed(() => (this.colors.hasValue() ? this.colors.value() : []));

  reload(): void {
    this.list.reload();
  }
}

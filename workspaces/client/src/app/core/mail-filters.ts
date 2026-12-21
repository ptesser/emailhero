import { Injectable, signal } from '@angular/core';

/** What the user chose beside the search, the same in every page that shows mail. */
@Injectable({ providedIn: 'root' })
export class MailFilters {
  /** A label made in Gmail, by name. */
  readonly label = signal<string | null>(null);

  toggleLabel(name: string): void {
    this.label.update((label) => (label === name ? null : name));
  }
}

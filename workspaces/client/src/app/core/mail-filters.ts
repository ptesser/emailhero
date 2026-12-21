import { computed, DOCUMENT, effect, inject, Injectable, signal } from '@angular/core';
import { Account, MessageFilters, Place } from './desktop';

const key = 'filters';
const defaults: MessageFilters = { accountId: null, place: 'inbox', label: null, months: 12 };

/** What the user chose beside the search, the same in every page that shows mail, remembered. */
@Injectable({ providedIn: 'root' })
export class MailFilters {
  private readonly storage = inject(DOCUMENT).defaultView?.localStorage;
  private readonly stored = this.read();

  readonly accountId = signal(this.stored.accountId);
  readonly place = signal<Place>(this.stored.place);
  readonly label = signal(this.stored.label);
  readonly months = signal(this.stored.months);

  readonly chosen = computed<MessageFilters>(() => ({
    accountId: this.accountId(),
    place: this.place(),
    label: this.label(),
    months: this.months(),
  }));
  readonly changed = computed(() => {
    const chosen = this.chosen();
    return Object.entries(defaults).some(
      ([name, value]) => chosen[name as keyof MessageFilters] !== value,
    );
  });

  constructor() {
    effect(() => this.storage?.setItem(key, JSON.stringify(this.chosen())));
  }

  /** An account that is gone counts as all of them. */
  among(accounts: readonly Account[] | undefined): MessageFilters {
    const chosen = this.chosen();
    const known = accounts?.some((account) => account.id === chosen.accountId && account.connected);
    return known ? chosen : { ...chosen, accountId: null };
  }

  /** A label is often on mail that a filter of Gmail kept out of the inbox. */
  toggleLabel(name: string): void {
    if (this.label() === name) {
      this.label.set(null);
      return;
    }
    this.label.set(name);
    this.place.set('all');
  }

  reset(): void {
    this.accountId.set(defaults.accountId);
    this.place.set(defaults.place);
    this.label.set(defaults.label);
    this.months.set(defaults.months);
  }

  private read(): MessageFilters {
    try {
      return { ...defaults, ...JSON.parse(this.storage?.getItem(key) ?? '{}') };
    } catch {
      return defaults;
    }
  }
}

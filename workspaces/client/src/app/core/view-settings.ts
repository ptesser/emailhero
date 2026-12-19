import { DOCUMENT, inject, Injectable, signal } from '@angular/core';

const options = {
  /** The list beside the message, or alone with a line for each message. */
  layout: ['panes', 'rows'],
  grouping: ['messages', 'threads'],
} as const;

export type Layout = (typeof options.layout)[number];
export type Grouping = (typeof options.grouping)[number];

/** How the user wants to see the messages, remembered on this computer. */
@Injectable({ providedIn: 'root' })
export class ViewSettings {
  private readonly storage = inject(DOCUMENT).defaultView?.localStorage;

  readonly layout = signal<Layout>(this.stored('layout'));
  readonly grouping = signal<Grouping>(this.stored('grouping'));

  useLayout(layout: Layout): void {
    this.storage?.setItem('layout', layout);
    this.layout.set(layout);
  }

  useGrouping(grouping: Grouping): void {
    this.storage?.setItem('grouping', grouping);
    this.grouping.set(grouping);
  }

  private stored<Name extends keyof typeof options>(name: Name): (typeof options)[Name][number] {
    const known: readonly string[] = options[name];
    const value = this.storage?.getItem(name) ?? '';
    return (known.includes(value) ? value : known[0]) as (typeof options)[Name][number];
  }
}

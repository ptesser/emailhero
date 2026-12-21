import { DOCUMENT, inject, Injectable, signal, WritableSignal } from '@angular/core';

const options = {
  /** The list beside the message, or alone with a line for each message. */
  layout: ['panes', 'rows'],
  grouping: ['messages', 'threads'],
  sidebar: ['open', 'closed'],
  notes: ['open', 'closed'],
} as const;

export type Layout = (typeof options.layout)[number];
export type Grouping = (typeof options.grouping)[number];

/** How the user wants to see the app, remembered on this computer. */
@Injectable({ providedIn: 'root' })
export class ViewSettings {
  private readonly storage = inject(DOCUMENT).defaultView?.localStorage;

  readonly layout = signal<Layout>(this.stored('layout'));
  readonly grouping = signal<Grouping>(this.stored('grouping'));
  readonly sidebarOpen = signal(this.stored('sidebar') === 'open');
  readonly notesOpen = signal(this.stored('notes') === 'open');
  /** The Gmail label of the conversations where the user waits for a reply. */
  readonly waitingLabel = signal(this.storage?.getItem('waitingLabel') || null);
  /** The last topic looked for, found again on the way back from a message. */
  readonly topic = signal(this.storage?.getItem('topic') ?? '');

  useLayout(layout: Layout): void {
    this.storage?.setItem('layout', layout);
    this.layout.set(layout);
  }

  useGrouping(grouping: Grouping): void {
    this.storage?.setItem('grouping', grouping);
    this.grouping.set(grouping);
  }

  toggleSidebar(): void {
    this.toggle('sidebar', this.sidebarOpen);
  }

  toggleNotes(): void {
    this.toggle('notes', this.notesOpen);
  }

  useWaitingLabel(label: string | null): void {
    this.storage?.setItem('waitingLabel', label ?? '');
    this.waitingLabel.set(label);
  }

  useTopic(topic: string): void {
    this.storage?.setItem('topic', topic);
    this.topic.set(topic);
  }

  private toggle(name: 'sidebar' | 'notes', open: WritableSignal<boolean>): void {
    open.update((value) => !value);
    this.storage?.setItem(name, open() ? 'open' : 'closed');
  }

  private stored<Name extends keyof typeof options>(name: Name): (typeof options)[Name][number] {
    const known: readonly string[] = options[name];
    const value = this.storage?.getItem(name) ?? '';
    return (known.includes(value) ? value : known[0]) as (typeof options)[Name][number];
  }
}

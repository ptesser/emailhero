import { DOCUMENT, inject, Injectable, signal, WritableSignal } from '@angular/core';

const options = {
  /** The list beside the message, or alone with a line for each message. */
  layout: ['panes', 'rows'],
  grouping: ['messages', 'threads'],
  sidebar: ['open', 'closed'],
  notes: ['open', 'closed'],
} as const;

/** The width of the open sidebar, in pixels. */
export const sidebarWidths = { least: 192, usual: 224, most: 448 } as const;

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
  readonly sidebarWidth = signal(
    this.withinSidebar(Number(this.storage?.getItem('sidebarWidth') || sidebarWidths.usual)),
  );
  /** The Gmail label of the conversations where the user waits for a reply. */
  readonly waitingLabel = signal(this.storage?.getItem('waitingLabel') || null);
  /** Gmail labels left out of the sidebar; Gmail still has them. */
  readonly hiddenLabels = signal<readonly string[]>(this.storedList('hiddenLabels'));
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

  useSidebarWidth(width: number): void {
    const within = this.withinSidebar(width);
    this.storage?.setItem('sidebarWidth', String(within));
    this.sidebarWidth.set(within);
  }

  useWaitingLabel(label: string | null): void {
    this.storage?.setItem('waitingLabel', label ?? '');
    this.waitingLabel.set(label);
  }

  hideLabel(name: string): void {
    this.useHiddenLabels([...this.hiddenLabels(), name]);
  }

  showLabels(): void {
    this.useHiddenLabels([]);
  }

  useTopic(topic: string): void {
    this.storage?.setItem('topic', topic);
    this.topic.set(topic);
  }

  private useHiddenLabels(names: readonly string[]): void {
    this.storage?.setItem('hiddenLabels', JSON.stringify(names));
    this.hiddenLabels.set(names);
  }

  private storedList(name: string): readonly string[] {
    try {
      const value: unknown = JSON.parse(this.storage?.getItem(name) ?? '[]');
      return Array.isArray(value) ? value.filter((item) => typeof item === 'string') : [];
    } catch {
      return [];
    }
  }

  private withinSidebar(width: number): number {
    const known = Number.isFinite(width) ? Math.round(width) : sidebarWidths.usual;
    return Math.min(sidebarWidths.most, Math.max(sidebarWidths.least, known));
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

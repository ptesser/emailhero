import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { TuiIcon } from '@taiga-ui/core';
import { LabelCount } from '../../core/desktop';
import { labelTree } from '../../shared/gmail-label/label-tree';
import { labelKey } from '../../shared/label-picker/label-picker';

/** What the user asked to do with the labels: make one, change one, or delete one. */
export type LabelTask =
  | { kind: 'new'; start: string }
  | { kind: 'edit'; label: LabelCount }
  | { kind: 'delete'; label: LabelCount };

const within = (name: string, hidden: string) => {
  const [key, top] = [labelKey(name), labelKey(hidden)];
  return key === top || key.startsWith(`${top}/`);
};

@Component({
  selector: 'app-label-nav',
  imports: [TuiIcon],
  templateUrl: './label-nav.html',
  styleUrl: './label-nav.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabelNav {
  readonly labels = input.required<readonly LabelCount[]>();
  readonly selected = input<string | null>(null);
  /** Labels left out of the list, with the ones inside them. */
  readonly hidden = input<readonly string[]>([]);
  /** False when no account may change its labels. */
  readonly canManage = input(false);
  readonly picked = output<string>();
  readonly asked = output<LabelTask>();
  readonly hid = output<string>();
  readonly shownHidden = output();

  protected readonly newLabel = $localize`:@@label-nav.new:New label`;
  protected readonly menuFor = signal<string | null>(null);
  private readonly shown = computed(() =>
    this.labels().filter((label) => !this.hidden().some((name) => within(label.name, name))),
  );
  protected readonly hiddenCount = computed(() => this.labels().length - this.shown().length);
  protected readonly lines = computed(() => labelTree(this.shown()));

  protected actionsFor(name: string): string {
    return $localize`:@@label-nav.actions:Actions for ${name}:name:`;
  }

  protected toggleMenu(name: string): void {
    this.menuFor.update((open) => (open === name ? null : name));
  }

  protected ask(task: LabelTask): void {
    this.menuFor.set(null);
    this.asked.emit(task);
  }

  protected hide(name: string): void {
    this.menuFor.set(null);
    this.hid.emit(name);
  }
}

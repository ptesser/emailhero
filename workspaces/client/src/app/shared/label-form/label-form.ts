import {
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  linkedSignal,
  output,
} from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiInput } from '@taiga-ui/core';
import { Account, LabelColor, LabelCount } from '../../core/desktop';
import { Choice } from '../choice-group/choice-group';
import { ChoiceSelect } from '../choice-select/choice-select';
import { GmailLabelView } from '../gmail-label/gmail-label';
import { labelKey } from '../label-picker/label-picker';

/** A label as saved: its whole name, its colour, and for a new one the account, null for all. */
export interface LabelSave {
  name: string;
  color: LabelColor | null;
  accountId: number | null;
}

const parentOf = (name: string) => name.slice(0, Math.max(name.lastIndexOf('/'), 0));
const lastPart = (name: string) => name.slice(name.lastIndexOf('/') + 1);

/** The name, the place among the others and the colour of a Gmail label, new or not. */
@Component({
  selector: 'app-label-form',
  imports: [ChoiceSelect, FormsModule, GmailLabelView, TuiButton, TuiInput],
  templateUrl: './label-form.html',
  styleUrl: './label-form.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabelForm {
  readonly labels = input.required<readonly LabelCount[]>();
  readonly palette = input.required<readonly LabelColor[]>();
  /** The label changed; null for a new one. */
  readonly editing = input<LabelCount | null>(null);
  /** The whole name a new label starts from, such as the label it goes inside and a slash. */
  readonly start = input('');
  /** Where a new label can go; the choice shows with more than one. */
  readonly accounts = input<readonly Account[]>([]);
  /** The conversations a new label also goes on. */
  readonly applyCount = input(0);
  readonly saved = output<LabelSave>();
  readonly cancelled = output();

  private readonly initial = computed(() => this.editing()?.name ?? this.start());
  protected readonly name = linkedSignal(() => lastPart(this.initial()));
  protected readonly parent = linkedSignal(() => parentOf(this.initial()));
  // the same colour when the labels are read again, so that a choice being made stays
  private readonly initialColor = computed<LabelColor | null>(
    () => {
      const editing = this.editing();
      const known = this.palette().find((color) => color.background === editing?.background);
      return editing ? (known ?? null) : (this.palette()[4] ?? null);
    },
    { equal: (a, b) => a?.background === b?.background },
  );
  protected readonly color = linkedSignal(() => this.initialColor());
  protected readonly accountId = linkedSignal<number | null>(() => null);

  protected readonly parents = computed<readonly Choice<string>[]>(() => {
    const editing = this.editing()?.name;
    const own = editing && labelKey(editing);
    return [
      { value: '', name: $localize`:@@label-form.top:None: first level` },
      ...this.labels()
        .map((label) => label.name)
        .filter((name) => !own || (labelKey(name) !== own && !labelKey(name).startsWith(`${own}/`)))
        .map((name) => ({ value: name, name })),
    ];
  });
  protected readonly accountChoices = computed<readonly Choice<number | null>[]>(() => [
    { value: null, name: $localize`:@@label-form.all-accounts:All accounts` },
    ...this.accounts().map((account) => ({ value: account.id, name: account.email })),
  ]);
  protected readonly whole = computed(() =>
    [this.parent(), this.name().trim()].filter(Boolean).join('/'),
  );
  protected readonly problem = computed<'slash' | 'taken' | null>(() => {
    if (this.name().includes('/')) return 'slash';
    const whole = labelKey(this.whole());
    const own = this.editing() && labelKey(this.editing()!.name);
    const taken = this.labels().some(
      (label) => labelKey(label.name) === whole && labelKey(label.name) !== own,
    );
    return taken ? 'taken' : null;
  });
  protected readonly complete = computed(() => this.name().trim() !== '' && !this.problem());
  protected readonly preview = computed(() => ({
    name: this.whole() || '…',
    background: this.color()?.background ?? null,
    text: this.color()?.text ?? null,
  }));

  protected submit(): void {
    if (this.complete()) {
      this.saved.emit({ name: this.whole(), color: this.color(), accountId: this.accountId() });
    }
  }
}

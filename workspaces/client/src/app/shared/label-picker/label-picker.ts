import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiAutoFocus } from '@taiga-ui/cdk/directives/auto-focus';
import { TuiButton, TuiCheckbox, TuiInput } from '@taiga-ui/core';
import { LabelCount } from '../../core/desktop';
import { GmailLabelView } from '../gmail-label/gmail-label';

/** Whether all the conversations concerned have a label, or only some of them. */
export type LabelState = 'all' | 'some';

/** A label to put on, or to take off when all have it. */
export interface LabelToggle {
  name: string;
  added: boolean;
}

/** The key of a label in the states: Gmail does not tell names apart by case. */
export const labelKey = (name: string) => name.toLowerCase();

/** Gmail labels to put on or take off, found by part of their name; a new name can be created. */
@Component({
  selector: 'app-label-picker',
  imports: [FormsModule, GmailLabelView, TuiAutoFocus, TuiButton, TuiCheckbox, TuiInput],
  templateUrl: './label-picker.html',
  styleUrl: './label-picker.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabelPicker {
  readonly labels = input.required<readonly LabelCount[]>();
  /** By `labelKey`; a label missing here is on none. */
  readonly states = input.required<ReadonlyMap<string, LabelState>>();
  readonly toggled = output<LabelToggle>();
  readonly createAsked = output<string>();
  readonly closed = output();

  protected readonly text = signal('');
  protected readonly name = computed(() => this.text().trim());
  protected readonly items = computed(() => {
    const name = labelKey(this.name());
    return this.labels()
      .filter((label) => labelKey(label.name).includes(name))
      .map((label) => ({ label, state: this.states().get(labelKey(label.name)) ?? null }));
  });
  protected readonly mixed = computed(() => [...this.states().values()].includes('some'));
  protected readonly canCreate = computed(() => {
    const name = labelKey(this.name());
    return name !== '' && !this.labels().some((label) => labelKey(label.name) === name);
  });

  protected toggle(name: string, state: LabelState | null): void {
    this.toggled.emit({ name, added: state !== 'all' });
  }

  protected create(): void {
    if (this.canCreate()) this.createAsked.emit(this.name());
  }
}

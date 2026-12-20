import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { Choice } from '../../shared/choice-group/choice-group';
import { ChoiceSelect } from '../../shared/choice-select/choice-select';

@Component({
  selector: 'app-label-picker',
  imports: [ChoiceSelect],
  templateUrl: './label-picker.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabelPicker {
  readonly labels = input.required<readonly string[]>();
  readonly selected = input.required<string | null>();
  readonly picked = output<string | null>();

  protected readonly choices = computed<readonly Choice<string | null>[]>(() => [
    { value: null, name: $localize`:@@label-picker.none:None` },
    ...this.labels().map((label) => ({ value: label, name: label })),
  ]);
}

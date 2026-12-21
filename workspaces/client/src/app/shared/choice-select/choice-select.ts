import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiIdentityMatcher, TuiStringHandler } from '@taiga-ui/cdk/types';
import { TuiDataList } from '@taiga-ui/core/components/data-list';
import { TuiSelect } from '@taiga-ui/kit/components/select';
import { TuiChevron } from '@taiga-ui/kit/directives/chevron';
import { Choice } from '../choice-group/choice-group';

/** One of many alternatives, in a menu. */
@Component({
  selector: 'app-choice-select',
  imports: [FormsModule, TuiChevron, TuiDataList, TuiSelect],
  templateUrl: './choice-select.html',
  styleUrl: './choice-select.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChoiceSelect<Value> {
  readonly label = input.required<string>();
  readonly choices = input.required<readonly Choice<Value>[]>();
  readonly selected = input.required<Value>();
  readonly chosen = output<Value>();

  /** The menu holds the choices themselves: Taiga reads a null value as nothing chosen. */
  protected readonly current = computed(
    () => this.choices().find((choice) => choice.value === this.selected()) ?? null,
  );
  protected readonly stringify: TuiStringHandler<Choice<Value>> = (choice) => choice.name;
  protected readonly same: TuiIdentityMatcher<Choice<Value>> = (a, b) => a.value === b.value;

  protected choose(choice: Choice<Value> | null): void {
    if (choice && choice.value !== this.selected()) this.chosen.emit(choice.value);
  }
}

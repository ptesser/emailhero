import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';

export interface Choice<Value> {
  value: Value;
  name: string;
}

/** A few alternatives side by side, one of them on. */
@Component({
  selector: 'app-choice-group',
  imports: [TuiButton],
  templateUrl: './choice-group.html',
  styleUrl: './choice-group.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChoiceGroup<Value> {
  readonly label = input.required<string>();
  readonly choices = input.required<readonly Choice<Value>[]>();
  readonly selected = input.required<Value>();
  readonly chosen = output<Value>();
}

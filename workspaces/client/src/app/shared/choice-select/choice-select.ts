import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { Choice } from '../choice-group/choice-group';

/** One of many alternatives, in a menu. The content, if any, is the visible label. */
@Component({
  selector: 'app-choice-select',
  templateUrl: './choice-select.html',
  styleUrl: './choice-select.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChoiceSelect<Value> {
  /** For assistive technology, when there is no visible label. */
  readonly label = input<string>();
  readonly choices = input.required<readonly Choice<Value>[]>();
  readonly selected = input.required<Value>();
  readonly chosen = output<Value>();

  protected choose(event: Event): void {
    this.chosen.emit(this.choices()[(event.target as HTMLSelectElement).selectedIndex].value);
  }
}

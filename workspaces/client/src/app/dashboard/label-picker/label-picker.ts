import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';

@Component({
  selector: 'app-label-picker',
  templateUrl: './label-picker.html',
  styleUrl: './label-picker.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabelPicker {
  readonly labels = input.required<readonly string[]>();
  readonly selected = input.required<string | null>();
  readonly picked = output<string | null>();

  protected pick(event: Event): void {
    this.picked.emit((event.target as HTMLSelectElement).value || null);
  }
}

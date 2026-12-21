import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TuiIcon } from '@taiga-ui/core';
import { LabelCount } from '../../core/desktop';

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
  readonly picked = output<string>();
}

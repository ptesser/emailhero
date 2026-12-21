import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiIcon } from '@taiga-ui/core';
import { LabelCount } from '../../core/desktop';
import { labelTree } from '../../shared/gmail-label/label-tree';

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

  protected readonly lines = computed(() => labelTree(this.labels()));
}

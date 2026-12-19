import { ChangeDetectionStrategy, Component, input, model } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { Account } from '../../core/desktop';

@Component({
  selector: 'app-account-filter',
  imports: [TuiButton],
  templateUrl: './account-filter.html',
  styleUrl: './account-filter.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AccountFilter {
  readonly accounts = input.required<readonly Account[]>();
  /** Null for all the accounts. */
  readonly selected = model<number | null>(null);
}

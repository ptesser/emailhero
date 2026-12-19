import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { Account } from '../../core/desktop';

@Component({
  selector: 'app-account-item',
  imports: [TuiButton],
  templateUrl: './account-item.html',
  styleUrl: './account-item.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AccountItem {
  readonly account = input.required<Account>();
  readonly busy = input(false);
  readonly reconnected = output();
  readonly removed = output<{ erase: boolean }>();

  protected readonly confirming = signal(false);

  protected remove(erase: boolean): void {
    this.confirming.set(false);
    this.removed.emit({ erase });
  }
}

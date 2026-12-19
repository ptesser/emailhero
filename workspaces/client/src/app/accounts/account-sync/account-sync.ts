import { DatePipe, DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { AccountSync } from '../../core/desktop';
import { CommandError } from '../../shared/command-error/command-error';

// At the limit Google sets for each user.
const messagesPerMinute = 90;

@Component({
  selector: 'app-account-sync',
  imports: [CommandError, DatePipe, DecimalPipe, TuiButton],
  templateUrl: './account-sync.html',
  styleUrl: './account-sync.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AccountSyncView {
  readonly sync = input.required<AccountSync>();
  readonly started = output();
  readonly extended = output<{ everything: boolean }>();

  protected readonly minutesLeft = computed(() =>
    Math.ceil(this.sync().pending / messagesPerMinute),
  );
}

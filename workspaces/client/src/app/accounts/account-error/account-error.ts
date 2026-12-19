import { ChangeDetectionStrategy, Component, input } from '@angular/core';

/** What a failed account command means to the user. */
@Component({
  selector: 'app-account-error',
  templateUrl: './account-error.html',
  styleUrl: './account-error.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AccountError {
  readonly code = input.required<string>();
}

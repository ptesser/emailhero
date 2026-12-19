import { ChangeDetectionStrategy, Component, input } from '@angular/core';

/** What a failed command means to the user. */
@Component({
  selector: 'app-command-error',
  templateUrl: './command-error.html',
  styleUrl: './command-error.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CommandError {
  readonly code = input.required<string>();
}

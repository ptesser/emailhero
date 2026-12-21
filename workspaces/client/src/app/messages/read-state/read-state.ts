import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';

/** Whether a message is read, whether Gmail knows it, and the switch. */
@Component({
  selector: 'app-read-state',
  imports: [TuiButton],
  templateUrl: './read-state.html',
  styleUrl: './read-state.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ReadState {
  readonly unread = input.required<boolean>();
  readonly canChangeMail = input.required<boolean>();
  /** Changed here, and Gmail does not have it yet. */
  readonly pending = input.required<boolean>();
  /** Whether it becomes unread. */
  readonly changed = output<boolean>();
}

import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';

/** The quick actions on a row of the list: read state, Gmail, trash. */
@Component({
  selector: 'app-row-actions',
  imports: [TuiButton],
  templateUrl: './row-actions.html',
  styleUrl: './row-actions.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RowActions {
  readonly unread = input.required<boolean>();
  /** The message in Gmail. */
  readonly url = input.required<string>();
  /** The actions are for a whole conversation. */
  readonly conversation = input(false);
  /** Whether it becomes unread. */
  readonly readChanged = output<boolean>();
  readonly trashed = output();
}

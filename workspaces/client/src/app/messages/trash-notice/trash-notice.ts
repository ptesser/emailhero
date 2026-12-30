import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { UndoNotice } from '../../shared/undo-notice/undo-notice';

/** What one deletion moved to the trash. */
export interface TrashedView {
  conversation: boolean;
  conversations: number;
  messages: number;
}

/** How long the user has to take a deletion back, unless the pointer rests on the notice. */
export const shownFor = 8000;

/** Tells that mail went to the trash, with the way to take it back. */
@Component({
  selector: 'app-trash-notice',
  imports: [UndoNotice],
  templateUrl: './trash-notice.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TrashNotice {
  /** Null when there is nothing to tell; each new deletion starts the time again. */
  readonly trashed = input.required<TrashedView | null>();
  readonly undone = output();
  readonly closed = output();

  protected readonly shownFor = shownFor;
}

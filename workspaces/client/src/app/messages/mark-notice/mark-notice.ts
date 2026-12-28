import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { Mark } from '../../core/desktop';
import { UndoNotice } from '../../shared/undo-notice/undo-notice';
import { shownFor } from '../trash-notice/trash-notice';

/** A mark put on conversations, or taken off, with how many changed. */
export interface MarkDone {
  mark: Mark;
  added: boolean;
  conversations: number;
}

/** Tells what a label, the star, importance or archiving changed, with the way to take it back. */
@Component({
  selector: 'app-mark-notice',
  imports: [UndoNotice],
  templateUrl: './mark-notice.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MarkNotice {
  /** Null when there is nothing to tell; each new change starts the time again. */
  readonly done = input.required<MarkDone | null>();
  readonly undone = output();
  readonly closed = output();

  protected readonly shownFor = shownFor;
  protected readonly what = computed(() => {
    const done = this.done();
    if (!done) return null;
    const { mark, added } = done;
    return mark.kind === 'label'
      ? { kind: added ? 'label-on' : 'label-off', name: mark.name }
      : { kind: `${mark.kind}-${added ? 'on' : 'off'}`, name: '' };
  });
}

import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiButton, TuiNotificationTemplate } from '@taiga-ui/core';

/** How long the user has to take a deletion back, unless the pointer rests on the notice. */
const shownFor = 8000;

/** Tells that mail went to the trash, with the way to take it back. */
@Component({
  selector: 'app-trash-notice',
  imports: [TuiButton, TuiNotificationTemplate],
  templateUrl: './trash-notice.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TrashNotice {
  /** What went: null when there is nothing to tell. */
  readonly trashed = input.required<'message' | 'conversation' | null>();
  readonly undone = output();
  readonly closed = output();

  protected readonly options = computed(() => ({
    autoClose: shownFor,
    label:
      this.trashed() === 'conversation'
        ? $localize`:@@trash-notice.conversation:Conversation moved to the trash.`
        : $localize`:@@trash-notice.message:Message moved to the trash.`,
  }));

  protected changed(open: boolean): void {
    if (!open) {
      this.closed.emit();
    }
  }
}

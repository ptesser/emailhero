import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, input, linkedSignal, output } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton } from '@taiga-ui/core';
import { Note } from '../../core/desktop';

@Component({
  selector: 'app-message-notes',
  imports: [DatePipe, FormsModule, TuiButton],
  templateUrl: './message-notes.html',
  styleUrl: './message-notes.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageNotes {
  readonly messageId = input.required<number>();
  readonly notes = input.required<readonly Note[]>();
  readonly added = output<string>();
  readonly deleted = output<number>();

  /** Kept until the note is saved, as saving can fail. */
  protected readonly draft = linkedSignal<{ message: number; count: number }, string>({
    source: () => ({ message: this.messageId(), count: this.notes().length }),
    computation: (now, previous) =>
      previous && previous.source.message === now.message && previous.source.count >= now.count
        ? previous.value
        : '',
  });

  protected save(): void {
    const body = this.draft().trim();
    if (body) {
      this.added.emit(body);
    }
  }
}

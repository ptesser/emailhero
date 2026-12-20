import { DatePipe } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  linkedSignal,
  output,
} from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton } from '@taiga-ui/core';
import { Note } from '../../core/desktop';

interface Shown {
  message: number;
  notes: readonly Note[];
}

interface Draft {
  /** The note being changed; null for a new one. */
  id: number | null;
  body: string;
}

const empty: Draft = { id: null, body: '' };
const bodyOf = (notes: readonly Note[], id: number | null) =>
  notes.find((note) => note.id === id)?.body;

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
  readonly updated = output<{ id: number; body: string }>();
  readonly deleted = output<number>();

  protected readonly latestFirst = computed(() => [...this.notes()].reverse());

  /** Kept until the note is saved, as saving can fail. */
  protected readonly draft = linkedSignal<Shown, Draft>({
    source: () => ({ message: this.messageId(), notes: this.notes() }),
    computation: (now, previous) => {
      if (!previous || previous.source.message !== now.message) {
        return empty;
      }
      const { source, value } = previous;
      const saved =
        value.id === null
          ? now.notes.length > source.notes.length
          : bodyOf(now.notes, value.id) !== bodyOf(source.notes, value.id);
      return saved ? empty : value;
    },
  });

  protected write(body: string): void {
    this.draft.update((draft) => ({ ...draft, body }));
  }

  protected edit({ id, body }: Note): void {
    this.draft.set({ id, body });
  }

  protected cancel(): void {
    this.draft.set(empty);
  }

  protected save(): void {
    const { id, body: written } = this.draft();
    const body = written.trim();
    if (!body) {
      return;
    }
    if (id === null) {
      this.added.emit(body);
    } else if (body === bodyOf(this.notes(), id)) {
      this.cancel();
    } else {
      this.updated.emit({ id, body });
    }
  }
}

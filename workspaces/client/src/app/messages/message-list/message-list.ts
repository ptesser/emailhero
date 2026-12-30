import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiCheckbox } from '@taiga-ui/core';
import { LabelCount, Mark, MessageSummary } from '../../core/desktop';
import { labelKey, LabelPicker, LabelState } from '../../shared/label-picker/label-picker';
import { Layout } from '../../core/view-settings';
import { MessageRow } from '../message-row/message-row';
import { RowActions } from '../row-actions/row-actions';
import { threadCover } from './thread';

/** A message to move to the trash, or its conversation, with the messages of the list that go. */
export interface TrashRequest {
  id: number;
  conversation: boolean;
  messages: readonly number[];
}

/** A mark to put on the conversations of messages, or to take off. */
export interface MarkRequest {
  ids: readonly number[];
  mark: Mark;
  added: boolean;
}

/** A new label, for the conversations of messages. */
export interface LabelRequest {
  ids: readonly number[];
  name: string;
}

/** Messages of the list to mark read or unread. */
export interface ReadRequest {
  messages: readonly number[];
  unread: boolean;
}

/** The conversation from its cover, unless it is a message of its own. */
function trashRequest(messages: readonly MessageSummary[]): TrashRequest {
  return {
    id: messages[0].id,
    conversation: messages.length > 1,
    messages: messages.map((message) => message.id),
  };
}

@Component({
  selector: 'app-message-list',
  imports: [FormsModule, LabelPicker, MessageRow, RowActions, TuiButton, TuiCheckbox],
  templateUrl: './message-list.html',
  styleUrl: './message-list.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageList {
  /** Conversations from the oldest message; a message on its own is a conversation of one. */
  readonly threads = input.required<readonly (readonly MessageSummary[])[]>();
  readonly total = input.required<number>();
  readonly selected = input<number | null>(null);
  readonly layout = input<Layout>('panes');
  /** Tells which account got each message. */
  readonly showAccount = input(false);
  /** Conversations can be chosen together, to archive them or label them. */
  readonly canMark = input(false);
  readonly labels = input<readonly LabelCount[]>([]);
  readonly opened = output<number>();
  readonly moreAsked = output();
  readonly trashed = output<TrashRequest>();
  /** The conversations chosen, to the trash together. */
  readonly chosenTrashed = output<readonly TrashRequest[]>();
  readonly readChanged = output<ReadRequest>();
  readonly marked = output<MarkRequest>();
  readonly labelCreateAsked = output<LabelRequest>();

  protected readonly words = {
    archive: $localize`:@@message-list.archive:Archive`,
    markRead: $localize`:@@message-list.mark-read:Mark as read`,
    markUnread: $localize`:@@message-list.mark-unread:Mark as unread`,
    star: $localize`:@@message-list.star:Star`,
    labels: $localize`:@@message-list.labels:Labels`,
    trash: $localize`:@@message-list.trash:Delete`,
    clear: $localize`:@@message-list.clear:Choose none`,
  };
  private readonly expanded = signal<ReadonlySet<number>>(new Set());
  private readonly chosenKeys = signal<ReadonlySet<number>>(new Set());
  /** The last box ticked or cleared, where a range chosen with Shift starts. */
  private anchor: number | null = null;
  private shiftHeld = false;
  protected readonly picking = signal(false);
  protected readonly items = computed(() =>
    this.threads().map((messages) => {
      // the first message stays the same when replies arrive
      const key = messages[0].id;
      return {
        key,
        messages,
        cover: threadCover(messages),
        expanded: this.expanded().has(key),
        chosen: this.chosenKeys().has(key),
      };
    }),
  );
  /** The conversations chosen that are still in the list. */
  protected readonly chosen = computed(() => this.items().filter((item) => item.chosen));
  protected readonly allChosen = computed(
    () => this.items().length > 0 && this.chosen().length === this.items().length,
  );
  /** Ticked when all are chosen, dashed when only some are. */
  protected readonly allBox = computed(() =>
    this.allChosen() ? true : this.chosen().length ? null : false,
  );
  protected readonly anyUnread = computed(() =>
    this.chosen().some((item) => item.messages.some((message) => message.unread)),
  );
  protected readonly allStarred = computed(() =>
    this.chosen().every((item) => item.messages.some((message) => message.starred)),
  );
  protected readonly states = computed(() => {
    const chosen = this.chosen();
    const counts = new Map<string, number>();
    for (const { messages } of chosen) {
      const names = new Set(messages.flatMap((m) => m.labels.map((l) => labelKey(l.name))));
      names.forEach((name) => counts.set(name, (counts.get(name) ?? 0) + 1));
    }
    return new Map<string, LabelState>(
      [...counts].map(([name, count]) => [name, count === chosen.length ? 'all' : 'some']),
    );
  });

  /** Called on click, before the change, as only the click tells whether Shift is held. */
  protected noteShift(event: MouseEvent): void {
    this.shiftHeld = event.shiftKey;
  }

  /** With Shift, all those from the last box to this one take its new state. */
  protected choose(key: number): void {
    const keys = this.items().map((item) => item.key);
    const from = this.anchor === null ? -1 : keys.indexOf(this.anchor);
    const to = keys.indexOf(key);
    const range = this.shiftHeld && from >= 0 && to >= 0;
    this.shiftHeld = false;
    this.anchor = key;
    this.chosenKeys.update((chosen) => {
      const next = new Set(chosen);
      const on = !next.has(key);
      const span = range ? keys.slice(Math.min(from, to), Math.max(from, to) + 1) : [key];
      span.forEach((each) => (on ? next.add(each) : next.delete(each)));
      return next;
    });
  }

  protected chooseAll(): void {
    this.chosenKeys.set(new Set(this.allChosen() ? [] : this.items().map((item) => item.key)));
    this.anchor = null;
    this.picking.set(false);
  }

  /** Read if any is unread, else unread; the choice stays. */
  protected readChosen(): void {
    this.readChanged.emit({
      messages: this.chosen().flatMap((item) => item.messages.map((message) => message.id)),
      unread: !this.anyUnread(),
    });
  }

  protected trashChosen(): void {
    this.chosenTrashed.emit(this.chosen().map(({ messages }) => trashRequest(messages)));
    this.clearChoice();
  }

  protected clearChoice(): void {
    this.chosenKeys.set(new Set());
    this.anchor = null;
    this.picking.set(false);
  }

  protected markChosen(mark: Mark, added: boolean): void {
    this.marked.emit({ ids: this.chosenIds(), mark, added });
    // archived, they leave the inbox
    if (mark.kind === 'inbox') this.clearChoice();
  }

  protected createForChosen(name: string): void {
    this.labelCreateAsked.emit({ ids: this.chosenIds(), name });
    this.picking.set(false);
  }

  private chosenIds(): number[] {
    return this.chosen().map((item) => item.messages[0].id);
  }

  protected toggle(key: number): void {
    this.expanded.update((expanded) => {
      const next = new Set(expanded);
      if (!next.delete(key)) {
        next.add(key);
      }
      return next;
    });
  }

  protected trashThread(messages: readonly MessageSummary[]): void {
    this.trashed.emit(trashRequest(messages));
  }

  /** A conversation becomes read as a whole, or unread as a whole. */
  protected markThread(messages: readonly MessageSummary[], unread: boolean): void {
    this.readChanged.emit({ messages: messages.map((message) => message.id), unread });
  }

  protected trashMessage(id: number): void {
    this.trashed.emit({ id, conversation: false, messages: [id] });
  }

  protected open(key: number, message: MessageSummary): void {
    this.expanded.update((expanded) => new Set(expanded).add(key));
    this.opened.emit(message.id);
  }
}

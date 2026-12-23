import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { MessageSummary } from '../../core/desktop';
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

/** Messages of the list to mark read or unread. */
export interface ReadRequest {
  messages: readonly number[];
  unread: boolean;
}

@Component({
  selector: 'app-message-list',
  imports: [MessageRow, RowActions, TuiButton],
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
  readonly opened = output<number>();
  readonly moreAsked = output();
  readonly trashed = output<TrashRequest>();
  readonly readChanged = output<ReadRequest>();

  private readonly expanded = signal<ReadonlySet<number>>(new Set());
  protected readonly items = computed(() =>
    this.threads().map((messages) => {
      // the first message stays the same when replies arrive
      const key = messages[0].id;
      return { key, messages, cover: threadCover(messages), expanded: this.expanded().has(key) };
    }),
  );

  protected toggle(key: number): void {
    this.expanded.update((expanded) => {
      const next = new Set(expanded);
      if (!next.delete(key)) {
        next.add(key);
      }
      return next;
    });
  }

  /** The conversation from its cover, unless it is a message of its own. */
  protected trashThread(messages: readonly MessageSummary[]): void {
    this.trashed.emit({
      id: messages[0].id,
      conversation: messages.length > 1,
      messages: messages.map((message) => message.id),
    });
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

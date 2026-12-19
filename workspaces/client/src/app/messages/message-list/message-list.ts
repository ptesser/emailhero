import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { MessageSummary } from '../../core/desktop';
import { Layout } from '../../core/view-settings';
import { MessageRow } from '../message-row/message-row';
import { threadCover } from './thread';

@Component({
  selector: 'app-message-list',
  imports: [MessageRow, TuiButton],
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

  protected open(key: number, message: MessageSummary): void {
    this.expanded.update((expanded) => new Set(expanded).add(key));
    this.opened.emit(message.id);
  }
}

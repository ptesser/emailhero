import { DatePipe } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  linkedSignal,
  output,
} from '@angular/core';
import { TuiButton, TuiIcon, TuiLink } from '@taiga-ui/core';
import { DraftKind, LabelCount, Mark, MessageDetail, Recipient, Tag } from '../../core/desktop';
import { GmailLabelView } from '../../shared/gmail-label/gmail-label';
import { labelKey, LabelPicker, LabelState } from '../../shared/label-picker/label-picker';
import { FileSizePipe } from '../file-size/file-size';
import { MessageBody } from '../message-body/message-body';
import { MessageNotes } from '../message-notes/message-notes';
import { MessageTags } from '../message-tags/message-tags';
import { ReadState } from '../read-state/read-state';

/** A mark put on a conversation, or taken off. */
export interface MarkChange {
  mark: Mark;
  added: boolean;
}

@Component({
  selector: 'app-message-view',
  imports: [
    DatePipe,
    FileSizePipe,
    GmailLabelView,
    LabelPicker,
    MessageBody,
    MessageNotes,
    MessageTags,
    ReadState,
    TuiButton,
    TuiIcon,
    TuiLink,
  ],
  templateUrl: './message-view.html',
  styleUrl: './message-view.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '(document:keydown)': 'shortcut($event)' },
})
export class MessageView {
  protected readonly words = {
    starred: $localize`:@@message.starred:Starred`,
    important: $localize`:@@message.important:Important`,
    labels: $localize`:@@message-view.labels:Gmail labels`,
  };
  readonly message = input.required<MessageDetail>();
  readonly allTags = input.required<readonly Tag[]>();
  readonly notesOpen = input.required<boolean>();
  /** The Gmail labels to choose from. */
  readonly labels = input<readonly LabelCount[]>([]);
  readonly notesToggled = output();
  readonly tagged = output<string>();
  readonly untagged = output<number>();
  readonly noteAdded = output<string>();
  readonly noteUpdated = output<{ id: number; body: string }>();
  readonly noteDeleted = output<number>();
  /** Whether it becomes unread. */
  readonly readChanged = output<boolean>();
  /** To Gmail's trash. */
  readonly trashed = output();
  readonly composeAsked = output<Exclude<DraftKind, 'new'>>();
  /** Put on its conversation, or taken off. */
  readonly marked = output<MarkChange>();
  /** A new label, for its conversation. */
  readonly labelCreateAsked = output<string>();

  private readonly messageId = computed(() => this.message().id);
  /** The label menu, closed again for another message, not when the same one is read again. */
  protected readonly picking = linkedSignal({ source: this.messageId, computation: () => false });
  protected readonly states = computed(
    () =>
      new Map<string, LabelState>(
        this.message().labels.map((label) => [labelKey(label.name), 'all']),
      ),
  );

  protected readonly to = computed(() => this.recipients('to'));
  protected readonly cc = computed(() => this.recipients('cc'));
  protected readonly attachments = computed(() =>
    this.message().attachments.filter((attachment) => !attachment.isInline),
  );

  protected mark(mark: Mark, added: boolean): void {
    this.marked.emit({ mark, added });
  }

  /** L opens the label menu, as in Gmail, unless the key is typed into a field. */
  protected shortcut(event: KeyboardEvent): void {
    const target = event.target as HTMLElement | null;
    const typing = target?.closest('input, textarea, select, [contenteditable="true"]');
    const plain = !event.ctrlKey && !event.metaKey && !event.altKey;
    if (event.key.toLowerCase() === 'l' && plain && !typing && this.message().canChangeMail) {
      event.preventDefault();
      this.picking.set(true);
    }
  }

  private recipients(kind: Recipient['kind']): string {
    return this.message()
      .recipients.filter((recipient) => recipient.kind === kind)
      .map((recipient) => recipient.name || recipient.address)
      .join(', ');
  }
}

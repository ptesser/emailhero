import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiButton, TuiIcon, TuiLink } from '@taiga-ui/core';
import { DraftKind, MessageDetail, Recipient, Tag } from '../../core/desktop';
import { GmailLabelView } from '../../shared/gmail-label/gmail-label';
import { FileSizePipe } from '../file-size/file-size';
import { MessageBody } from '../message-body/message-body';
import { MessageNotes } from '../message-notes/message-notes';
import { MessageTags } from '../message-tags/message-tags';
import { ReadState } from '../read-state/read-state';

@Component({
  selector: 'app-message-view',
  imports: [
    DatePipe,
    FileSizePipe,
    GmailLabelView,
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
})
export class MessageView {
  readonly message = input.required<MessageDetail>();
  readonly allTags = input.required<readonly Tag[]>();
  readonly notesOpen = input.required<boolean>();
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

  protected readonly to = computed(() => this.recipients('to'));
  protected readonly cc = computed(() => this.recipients('cc'));
  protected readonly attachments = computed(() =>
    this.message().attachments.filter((attachment) => !attachment.isInline),
  );

  private recipients(kind: Recipient['kind']): string {
    return this.message()
      .recipients.filter((recipient) => recipient.kind === kind)
      .map((recipient) => recipient.name || recipient.address)
      .join(', ');
  }
}

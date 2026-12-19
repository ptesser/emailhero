import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { TuiLink } from '@taiga-ui/core';
import { MessageDetail, Recipient } from '../../core/desktop';
import { FileSizePipe } from '../file-size/file-size';
import { MessageBody } from '../message-body/message-body';

@Component({
  selector: 'app-message-view',
  imports: [DatePipe, FileSizePipe, MessageBody, TuiLink],
  templateUrl: './message-view.html',
  styleUrl: './message-view.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageView {
  readonly message = input.required<MessageDetail>();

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

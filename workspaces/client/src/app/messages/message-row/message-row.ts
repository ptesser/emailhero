import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiIcon } from '@taiga-ui/core';
import { MessageSummary } from '../../core/desktop';
import { Layout } from '../../core/view-settings';
import { GmailLabelView } from '../../shared/gmail-label/gmail-label';
import { TagLabelView } from '../../shared/tag-label/tag-label';

@Component({
  selector: 'app-message-row',
  imports: [DatePipe, GmailLabelView, TagLabelView, TuiIcon],
  templateUrl: './message-row.html',
  styleUrl: './message-row.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageRow {
  readonly message = input.required<MessageSummary>();
  readonly layout = input<Layout>('panes');
  readonly current = input(false);
  /** A reply under its conversation, which already tells the subject. */
  readonly nested = input(false);
  readonly showAccount = input(false);
  readonly opened = output();

  protected readonly dateFormat = computed(() => {
    const isToday = new Date(this.message().sentAt).toDateString() === new Date().toDateString();
    return isToday ? 'shortTime' : 'mediumDate';
  });
}

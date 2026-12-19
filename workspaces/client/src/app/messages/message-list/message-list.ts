import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { TuiButton, TuiIcon } from '@taiga-ui/core';
import { MessageSummary } from '../../core/desktop';

@Component({
  selector: 'app-message-list',
  imports: [DatePipe, TuiButton, TuiIcon],
  templateUrl: './message-list.html',
  styleUrl: './message-list.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageList {
  readonly messages = input.required<readonly MessageSummary[]>();
  readonly total = input.required<number>();
  readonly selected = input<number | null>(null);
  /** Tells which account got each message. */
  readonly showAccount = input(false);
  readonly opened = output<number>();
  readonly moreAsked = output();

  protected dateFormat(sentAt: number): string {
    const isToday = new Date(sentAt).toDateString() === new Date().toDateString();
    return isToday ? 'shortTime' : 'mediumDate';
  }
}

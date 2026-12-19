import { ChangeDetectionStrategy, Component, model } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiInput } from '@taiga-ui/core';

@Component({
  selector: 'app-message-search',
  imports: [FormsModule, TuiInput],
  templateUrl: './message-search.html',
  styleUrl: './message-search.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageSearch {
  readonly query = model('');

  // typed as they are in every language, like in Gmail
  protected readonly filters = [
    'from:ada',
    'to:team@example.com',
    'subject:"new order"',
    'label:work',
    'tag:urgent',
    'has:note',
    'is:unread',
    'has:attachment',
    'after:2026-01-31',
    'before:2026-12-31',
    '-draft',
  ];

  protected add(filter: string): void {
    this.query.update((query) => `${query} ${filter}`.trim());
  }
}

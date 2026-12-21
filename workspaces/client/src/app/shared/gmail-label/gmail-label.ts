import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { TuiIcon } from '@taiga-ui/core';
import { GmailLabel } from '../../core/desktop';

@Component({
  selector: 'app-gmail-label',
  imports: [TuiIcon],
  templateUrl: './gmail-label.html',
  styleUrl: './gmail-label.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: {
    '[style.background]': 'label().background',
    '[style.color]': 'label().text',
    '[class.coloured]': 'label().background !== null',
  },
})
export class GmailLabelView {
  readonly label = input.required<GmailLabel>();
}

import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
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

  /** Gmail nests a label under another with a slash in its name. */
  protected readonly parent = computed(() => {
    const name = this.label().name;
    const end = name.lastIndexOf('/');
    return end > 0 ? name.slice(0, end) : null;
  });
  protected readonly name = computed(() =>
    this.label().name.slice((this.parent()?.length ?? -1) + 1),
  );
}

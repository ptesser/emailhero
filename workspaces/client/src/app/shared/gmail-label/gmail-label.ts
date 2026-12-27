import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { TuiIcon } from '@taiga-ui/core';
import { GmailLabel } from '../../core/desktop';
import { readableText } from './readable-text';

@Component({
  selector: 'app-gmail-label',
  imports: [TuiIcon],
  templateUrl: './gmail-label.html',
  styleUrl: './gmail-label.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: {
    '[style.--label-background]': 'label().background',
    '[style.--label-text]': 'text()',
    '[class.coloured]': 'label().background !== null',
  },
})
export class GmailLabelView {
  readonly label = input.required<GmailLabel>();

  protected readonly text = computed(() => {
    const { background, text } = this.label();
    return background ? readableText(background, text) : null;
  });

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

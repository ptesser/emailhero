import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { LabelCount } from '../../core/desktop';
import { labelKey } from '../../shared/label-picker/label-picker';

/** Asks before a Gmail label is deleted, telling what it is on and what moves up. */
@Component({
  selector: 'app-label-delete',
  imports: [TuiButton],
  templateUrl: './label-delete.html',
  styleUrl: './label-delete.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabelDelete {
  readonly label = input.required<LabelCount>();
  readonly labels = input.required<readonly LabelCount[]>();
  readonly confirmed = output();
  readonly cancelled = output();

  /** The labels right inside this one, which go to the first level. */
  protected readonly children = computed(() => {
    const prefix = `${labelKey(this.label().name)}/`;
    return this.labels()
      .map((label) => label.name)
      .filter((name) => {
        const key = labelKey(name);
        return key.startsWith(prefix) && !key.slice(prefix.length).includes('/');
      })
      .map((name) => name.slice(prefix.length))
      .join(', ');
  });
}

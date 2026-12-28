import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiStringHandler } from '@taiga-ui/cdk/types';
import { TuiIcon } from '@taiga-ui/core/components/icon';
import { TuiDataList } from '@taiga-ui/core/components/data-list';
import { TuiDropdownOptionsDirective } from '@taiga-ui/core/portals/dropdown';
import { TuiComboBox } from '@taiga-ui/kit/components/combo-box';
import { TuiChevron } from '@taiga-ui/kit/directives/chevron';
import { LabelCount } from '../../core/desktop';
import { LabelLine, labelTree } from '../gmail-label/label-tree';

/** A Gmail label, found by typing part of its name; null for none. */
@Component({
  selector: 'app-label-select',
  imports: [
    FormsModule,
    TuiChevron,
    TuiComboBox,
    TuiDataList,
    TuiDropdownOptionsDirective,
    TuiIcon,
  ],
  templateUrl: './label-select.html',
  styleUrl: './label-select.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LabelSelect {
  readonly label = input.required<string>();
  readonly labels = input.required<readonly LabelCount[]>();
  readonly selected = input.required<string | null>();
  /** What choosing no label means here. */
  readonly none = input.required<string>();
  readonly picked = output<string | null>();

  protected readonly query = signal('');
  protected readonly stringify: TuiStringHandler<string | null> = (name) => name ?? '';

  /** A chosen label that Gmail no longer lists stays, so the filter can be seen and undone. */
  private readonly all = computed<readonly LabelCount[]>(() => {
    const chosen = this.selected();
    const known = chosen === null || this.labels().some(({ name }) => name === chosen);
    return known
      ? this.labels()
      : [...this.labels(), { name: chosen, background: null, text: null, messages: 0 }];
  });
  /** The tree; while searching, the matching labels by their whole name. */
  protected readonly lines = computed<readonly LabelLine[]>(() => {
    const query = this.query().trim().toLowerCase();
    if (!query || query === this.selected()?.toLowerCase()) return labelTree(this.all());
    return this.all()
      .filter(({ name }) => name.toLowerCase().includes(query))
      .map((label) => ({ path: label.name, name: label.name, depth: 0, label }));
  });
  protected readonly color = computed(
    () => this.all().find(({ name }) => name === this.selected())?.background ?? null,
  );

  protected choose(name: string | null): void {
    this.query.set('');
    if (name !== this.selected()) this.picked.emit(name);
  }
}

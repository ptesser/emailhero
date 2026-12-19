import { ChangeDetectionStrategy, Component, computed, input, model } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { Tag } from '../../core/desktop';
import { TagLabelView } from '../../shared/tag-label/tag-label';

/** Adds and removes the tags as terms of the search. */
@Component({
  selector: 'app-tag-filter',
  imports: [TagLabelView, TuiButton],
  templateUrl: './tag-filter.html',
  styleUrl: './tag-filter.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TagFilter {
  readonly tags = input.required<readonly Tag[]>();
  readonly query = model('');

  protected readonly items = computed(() =>
    this.tags().map((tag) => {
      const term = `tag:"${tag.name}"`;
      return { tag, term, on: this.query().includes(term) };
    }),
  );

  protected toggle(term: string, on: boolean): void {
    this.query.update((query) =>
      (on ? query.replace(term, '') : `${query} ${term}`).replace(/\s+/g, ' ').trim(),
    );
  }
}

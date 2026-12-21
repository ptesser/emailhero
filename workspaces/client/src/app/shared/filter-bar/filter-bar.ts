import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { Account, MessageFilters, Place } from '../../core/desktop';
import { Choice, ChoiceGroup } from '../choice-group/choice-group';
import { ChoiceSelect } from '../choice-select/choice-select';

@Component({
  selector: 'app-filter-bar',
  imports: [ChoiceGroup, ChoiceSelect, TuiButton],
  templateUrl: './filter-bar.html',
  styleUrl: './filter-bar.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FilterBar {
  readonly filters = input.required<MessageFilters>();
  readonly accounts = input.required<readonly Account[]>();
  /** The names of the Gmail labels. */
  readonly labels = input.required<readonly string[]>();
  readonly changed = input(false);
  readonly placeChange = output<Place>();
  readonly accountChange = output<number | null>();
  readonly labelChange = output<string | null>();
  readonly monthsChange = output<number | null>();
  readonly cleared = output();

  protected readonly places: readonly Choice<Place>[] = [
    { value: 'inbox', name: $localize`:@@filters.inbox:Inbox` },
    { value: 'archived', name: $localize`:@@filters.archived:Archived` },
    { value: 'all', name: $localize`:@@filters.all-mail:All mail` },
  ];
  protected readonly periods: readonly Choice<number | null>[] = [
    { value: 1, name: $localize`:@@filters.months-1:This month` },
    { value: 3, name: $localize`:@@dashboard.months-3:3 months` },
    { value: 6, name: $localize`:@@dashboard.months-6:6 months` },
    { value: 12, name: $localize`:@@dashboard.months-12:12 months` },
    { value: null, name: $localize`:@@filters.months-all:All time` },
  ];
  protected readonly accountChoices = computed<Choice<number | null>[]>(() => [
    { value: null, name: $localize`:@@account-filter.all:All accounts` },
    ...this.accounts().map((account) => ({ value: account.id, name: account.email })),
  ]);
  protected readonly labelChoices = computed<Choice<string | null>[]>(() => {
    const chosen = this.filters().label;
    const names =
      chosen === null || this.labels().includes(chosen)
        ? this.labels()
        : [...this.labels(), chosen];
    return [
      { value: null, name: $localize`:@@filters.any-label:Any label` },
      ...names.map((name) => ({ value: name, name })),
    ];
  });
}

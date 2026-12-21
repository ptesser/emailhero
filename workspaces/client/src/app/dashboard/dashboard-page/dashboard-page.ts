import { DecimalPipe, formatNumber } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  inject,
  linkedSignal,
  LOCALE_ID,
  resource,
  signal,
} from '@angular/core';
import { Params, RouterLink } from '@angular/router';
import { TuiLink, TuiLoader } from '@taiga-ui/core';
import { Dashboard, Desktop, errorCode } from '../../core/desktop';
import { ViewSettings } from '../../core/view-settings';
import { Choice } from '../../shared/choice-group/choice-group';
import { ChoiceSelect } from '../../shared/choice-select/choice-select';
import { CommandError } from '../../shared/command-error/command-error';
import { ArrivalMap } from '../arrival-map/arrival-map';
import { Bar, BarList } from '../bar-list/bar-list';
import { LabelPicker } from '../label-picker/label-picker';
import { MonthChart } from '../month-chart/month-chart';
import { StatTile } from '../stat-tile/stat-tile';
import { WaitingList } from '../waiting-list/waiting-list';

const refreshEvery = 60_000;

@Component({
  selector: 'app-dashboard-page',
  imports: [
    ArrivalMap,
    BarList,
    ChoiceSelect,
    CommandError,
    DecimalPipe,
    LabelPicker,
    MonthChart,
    RouterLink,
    StatTile,
    TuiLink,
    TuiLoader,
    WaitingList,
  ],
  templateUrl: './dashboard-page.html',
  styleUrl: './dashboard-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DashboardPage {
  private readonly desktop = inject(Desktop);
  private readonly locale = inject(LOCALE_ID);
  protected readonly view = inject(ViewSettings);

  protected readonly periods: readonly Choice<number>[] = [
    { value: 3, name: $localize`:@@dashboard.months-3:3 months` },
    { value: 6, name: $localize`:@@dashboard.months-6:6 months` },
    { value: 12, name: $localize`:@@dashboard.months-12:12 months` },
  ];
  protected readonly months = signal(12);
  protected readonly accountId = signal<number | null>(null);

  private readonly accountList = resource({ loader: () => this.desktop.accounts() });
  protected readonly accounts = computed<readonly Choice<number | null>[] | undefined>(() =>
    this.accountList.hasValue()
      ? [
          { value: null, name: $localize`:@@account-filter.all:All accounts` },
          ...this.accountList
            .value()
            .filter((account) => account.connected)
            .map((account) => ({ value: account.id, name: account.email })),
        ]
      : undefined,
  );
  private readonly labelList = resource({ loader: () => this.desktop.gmailLabels() });
  protected readonly labels = computed(() =>
    this.labelList.hasValue() ? this.labelList.value().map((label) => label.name) : [],
  );

  protected readonly figures = resource({
    params: () => ({
      accountId: this.accountId(),
      months: this.months(),
      label: this.view.waitingLabel(),
    }),
    loader: ({ params }) => this.desktop.dashboard(params.accountId, params.months, params.label),
  });
  /** The last figures stay until the next ones are here. */
  protected readonly shown = linkedSignal<Dashboard | undefined, Dashboard | undefined>({
    source: () => (this.figures.hasValue() ? this.figures.value() : undefined),
    computation: (figures, previous) => figures ?? previous?.value,
  });

  protected readonly senders = computed<Bar[]>(() =>
    (this.shown()?.senders ?? []).map(({ name, address, messages }) => ({
      name: name || address,
      detail: name ? address : undefined,
      value: messages,
      params: this.messagesWith(`from:${address}`),
    })),
  );
  protected readonly tags = computed<Bar[]>(() =>
    (this.shown()?.tags ?? []).map(({ tag, messages }) => ({
      name: tag.name,
      value: messages,
      params: this.messagesWith(`tag:"${tag.name}"`),
    })),
  );
  protected readonly replyTime = computed(() => {
    const minutes = this.shown()?.replyMinutes ?? null;
    if (minutes === null) {
      return '–';
    }
    const [value, unit] =
      minutes < 60
        ? [minutes, 'minute']
        : minutes < 48 * 60
          ? [minutes / 60, 'hour']
          : [minutes / 60 / 24, 'day'];
    return new Intl.NumberFormat(this.locale, {
      style: 'unit',
      unit,
      unitDisplay: 'long',
      maximumFractionDigits: 0,
    }).format(value);
  });

  constructor() {
    const timer = setInterval(() => this.figures.reload(), refreshEvery);
    inject(DestroyRef).onDestroy(() => clearInterval(timer));
  }

  protected number(value: number): string {
    return formatNumber(value, this.locale, '1.0-0');
  }

  protected codeOf(error: Error): string {
    return errorCode(error.cause ?? error);
  }

  private messagesWith(term: string): Params {
    const query = `${term} after:${this.shown()?.since}`;
    const account = this.accountId();
    return account === null ? { query } : { query, account };
  }
}

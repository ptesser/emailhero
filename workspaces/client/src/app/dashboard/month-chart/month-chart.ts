import { DatePipe, DecimalPipe, formatNumber } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  inject,
  input,
  linkedSignal,
  LOCALE_ID,
} from '@angular/core';
import { MonthFigures } from '../../core/desktop';

/** The first round number from a value on whose half is whole, for the line in the middle. */
export function axisTop(value: number): number {
  const power = 10 ** Math.floor(Math.log10(Math.max(value, 1)));
  return [1, 2, 3, 4, 5, 6, 8, 10]
    .map((step) => step * power)
    .find((top) => top >= value && top % 2 === 0)!;
}

@Component({
  selector: 'app-month-chart',
  imports: [DatePipe, DecimalPipe],
  templateUrl: './month-chart.html',
  styleUrl: './month-chart.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MonthChart {
  private readonly locale = inject(LOCALE_ID);
  readonly months = input.required<readonly MonthFigures[]>();

  protected readonly top = computed(() =>
    axisTop(Math.max(0, ...this.months().flatMap(({ received, sent }) => [received, sent]))),
  );
  protected readonly items = computed(() =>
    this.months().map((figures) => {
      const [year, month] = figures.month.split('-').map(Number);
      return {
        ...figures,
        figures: this.describe(figures),
        date: new Date(year, month - 1),
        receivedHeight: (figures.received / this.top()) * 100,
        sentHeight: (figures.sent / this.top()) * 100,
      };
    }),
  );
  /** The month under the pointer or with the focus, at first the last one. */
  protected readonly shown = linkedSignal(() => this.items().length - 1);

  private describe({ received, sent }: MonthFigures): string {
    const [receivedCount, sentCount] = [received, sent].map((n) => formatNumber(n, this.locale));
    return $localize`:@@month-chart.figures:${receivedCount}:received: received, ${sentCount}:sent: sent`;
  }
}

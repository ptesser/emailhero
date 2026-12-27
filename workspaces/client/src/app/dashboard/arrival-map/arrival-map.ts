import { DatePipe, DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, linkedSignal } from '@angular/core';

/** From nothing to the most, one hue: the steps are in the style, a set for each theme. */
const ramp = [0, 1, 2, 3, 4].map((step) => `var(--step-${step})`);
const monday = new Date(2024, 0, 1);

interface Slot {
  day: number;
  slot: number;
}

@Component({
  selector: 'app-arrival-map',
  imports: [DatePipe, DecimalPipe],
  templateUrl: './arrival-map.html',
  styleUrl: './arrival-map.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ArrivalMap {
  /** By day of the week, from Monday, and by two hours. */
  readonly arrivals = input.required<readonly (readonly number[])[]>();

  protected readonly ramp = ramp;
  protected readonly hours = [0, 4, 8, 12, 16, 20];

  private readonly most = computed(() => Math.max(1, ...this.arrivals().flat()));
  protected readonly days = computed(() =>
    this.arrivals().map((slots, day) => ({
      date: new Date(2024, 0, monday.getDate() + day),
      slots: slots.map((messages) => ({
        messages,
        color: ramp[Math.ceil((messages / this.most()) * (ramp.length - 1))],
      })),
    })),
  );
  /** The slot under the pointer, at first the busiest. */
  protected readonly shown = linkedSignal<Slot>(() => {
    const day = this.arrivals().findIndex((slots) => slots.includes(this.most()));
    return day < 0 ? { day: 0, slot: 0 } : { day, slot: this.arrivals()[day].indexOf(this.most()) };
  });
}

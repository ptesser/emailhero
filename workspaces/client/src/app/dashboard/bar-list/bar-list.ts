import { DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { Params, RouterLink } from '@angular/router';

export interface Bar {
  name: string;
  detail?: string;
  value: number;
  /** The search of the messages behind the value. */
  params: Params;
}

/** Values to compare, each a link to its messages. */
@Component({
  selector: 'app-bar-list',
  imports: [DecimalPipe, RouterLink],
  templateUrl: './bar-list.html',
  styleUrl: './bar-list.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BarList {
  readonly bars = input.required<readonly Bar[]>();

  private readonly most = computed(() => Math.max(1, ...this.bars().map((bar) => bar.value)));
  protected readonly items = computed(() =>
    this.bars().map((bar) => ({ ...bar, share: bar.value / this.most() })),
  );
}

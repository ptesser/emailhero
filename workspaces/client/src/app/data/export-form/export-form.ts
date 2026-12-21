import {
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  LOCALE_ID,
  output,
  signal,
  inject,
} from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton } from '@taiga-ui/core/components/button';
import { TuiCheckbox } from '@taiga-ui/core/components/checkbox';
import { ExportChoice, ExportEstimate } from '../../core/desktop';

/** About this many bytes for the settings and the account addresses. */
const SMALL_PARTS = 4096;

@Component({
  selector: 'app-export-form',
  imports: [FormsModule, TuiButton, TuiCheckbox],
  templateUrl: './export-form.html',
  styleUrl: './export-form.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ExportForm {
  readonly estimate = input<ExportEstimate | null>(null);
  readonly busy = input(false);
  readonly exported = output<ExportChoice>();

  private readonly locale = inject(LOCALE_ID);
  protected readonly choice = signal<ExportChoice>({ settings: true, accounts: true, mail: false });

  protected readonly size = computed(() => {
    const estimate = this.estimate();
    if (!estimate) return null;
    const { settings, accounts, mail } = this.choice();
    const bytes =
      estimate.annotations + (settings || accounts ? SMALL_PARTS : 0) + (mail ? estimate.mail : 0);
    return readableSize(bytes, this.locale);
  });

  protected toggle(part: keyof ExportChoice, on: boolean): void {
    this.choice.update((choice) => ({ ...choice, [part]: on }));
  }
}

export function readableSize(bytes: number, locale: string): string {
  const [unit, size] =
    bytes >= 1e9
      ? ['gigabyte', bytes / 1e9]
      : bytes >= 1e6
        ? ['megabyte', bytes / 1e6]
        : ['kilobyte', Math.max(bytes / 1e3, 1)];
  return new Intl.NumberFormat(locale, {
    style: 'unit',
    unit,
    maximumFractionDigits: unit === 'gigabyte' ? 1 : 0,
  }).format(size);
}

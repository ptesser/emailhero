import { inject, LOCALE_ID, Pipe, PipeTransform } from '@angular/core';

const units = ['byte', 'kilobyte', 'megabyte', 'gigabyte'];

@Pipe({ name: 'fileSize' })
export class FileSizePipe implements PipeTransform {
  private readonly locale = inject(LOCALE_ID);

  transform(bytes: number): string {
    const power = Math.min(Math.floor(Math.log10(Math.max(bytes, 1)) / 3), units.length - 1);
    return new Intl.NumberFormat(this.locale, {
      style: 'unit',
      unit: units[power],
      maximumFractionDigits: 1,
    }).format(bytes / 1000 ** power);
  }
}

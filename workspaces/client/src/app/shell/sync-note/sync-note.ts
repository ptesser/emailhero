import {
  ChangeDetectionStrategy,
  Component,
  computed,
  inject,
  input,
  LOCALE_ID,
} from '@angular/core';
import { AccountSync } from '../../core/desktop';

/** How old the downloaded mail is, by the account updated longest ago, and what waits for Gmail. */
@Component({
  selector: 'app-sync-note',
  templateUrl: './sync-note.html',
  styles: ':host { display: flex; flex-direction: column; gap: 0.25rem; }',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SyncNote {
  private readonly format = new Intl.RelativeTimeFormat(inject(LOCALE_ID), { numeric: 'auto' });

  readonly syncs = input.required<readonly AccountSync[]>();

  protected readonly downloading = computed(() =>
    this.syncs().some((sync) => sync.running && sync.pending > 0),
  );
  /** Changes made in the app that Gmail does not have yet. */
  protected readonly waiting = computed(() =>
    this.syncs().reduce((sum, sync) => sum + sync.changes, 0),
  );
  protected readonly updated = computed(() => {
    const times = this.syncs().map((sync) => sync.lastSyncedAt);
    const known = times.filter((time) => time !== null);
    if (!known.length || known.length < times.length) {
      return null;
    }
    const minutes = Math.max(0, Math.round((Date.now() - Math.min(...known)) / 60_000));
    if (minutes < 60) {
      return this.format.format(-minutes, 'minute');
    }
    return minutes < 48 * 60
      ? this.format.format(-Math.round(minutes / 60), 'hour')
      : this.format.format(-Math.round(minutes / 60 / 24), 'day');
  });
}

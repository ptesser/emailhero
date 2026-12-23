import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  DOCUMENT,
  effect,
  inject,
  input,
  output,
  signal,
} from '@angular/core';
import { TuiButton, TuiIcon } from '@taiga-ui/core';

/** What one deletion moved to the trash. */
export interface TrashedView {
  conversation: boolean;
  messages: number;
}

/** How long the user has to take a deletion back, unless the pointer rests on the notice. */
export const shownFor = 8000;
const tick = 200;

/** Tells that mail went to the trash, with the way to take it back and the time left to. */
@Component({
  selector: 'app-trash-notice',
  imports: [TuiButton, TuiIcon],
  templateUrl: './trash-notice.html',
  styleUrl: './trash-notice.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TrashNotice {
  /** Null when there is nothing to tell; each new deletion starts the time again. */
  readonly trashed = input.required<TrashedView | null>();
  readonly undone = output();
  readonly closed = output();

  protected readonly left = signal(shownFor);
  protected readonly held = signal(false);
  protected readonly seconds = computed(() => Math.ceil(this.left() / 1000));
  protected readonly share = computed(() => (this.left() / shownFor) * 100);
  protected readonly reduced = signal(false);

  constructor() {
    effect(() => {
      this.trashed();
      this.left.set(shownFor);
      this.held.set(false);
    });
    const media = inject(DOCUMENT).defaultView?.matchMedia?.('(prefers-reduced-motion: reduce)');
    const follow = () => this.reduced.set(media?.matches ?? false);
    follow();
    media?.addEventListener('change', follow);
    const timer = setInterval(() => this.count(), tick);
    inject(DestroyRef).onDestroy(() => {
      clearInterval(timer);
      media?.removeEventListener('change', follow);
    });
  }

  private count(): void {
    if (this.trashed() === null || this.held()) return;
    const left = this.left() - tick;
    this.left.set(Math.max(left, 0));
    if (left <= 0) this.closed.emit();
  }
}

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
import { TUI_DARK_MODE, TuiButton, TuiIcon } from '@taiga-ui/core';

const tick = 200;

/**
 * Tells that something was done, with the way to take it back and the time left to; the time
 * waits while the pointer or the focus rests on it. The content is what was done.
 */
@Component({
  selector: 'app-undo-notice',
  imports: [TuiButton, TuiIcon],
  templateUrl: './undo-notice.html',
  styleUrl: './undo-notice.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class UndoNotice {
  /** Null when there is nothing to tell; each new value starts the time again. */
  readonly shown = input.required<unknown>();
  readonly icon = input.required<string>();
  /** Milliseconds. */
  readonly duration = input.required<number>();
  /** Without the close button, when closing would mean something else than Undo or waiting. */
  readonly closable = input(true);
  readonly undone = output();
  /** Closed by the user. */
  readonly closed = output();
  readonly elapsed = output();

  protected readonly left = signal(0);
  protected readonly held = signal(false);
  protected readonly seconds = computed(() => Math.ceil(this.left() / 1000));
  protected readonly share = computed(() => (this.left() / this.duration()) * 100);
  protected readonly reduced = signal(false);
  /** The notice takes the opposite theme of the app, to stand out of it. */
  protected readonly dark = inject(TUI_DARK_MODE);

  constructor() {
    effect(() => {
      this.shown();
      this.left.set(this.duration());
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
    if (this.shown() === null || this.held() || this.left() <= 0) return;
    const left = this.left() - tick;
    this.left.set(Math.max(left, 0));
    if (left <= 0) this.elapsed.emit();
  }
}

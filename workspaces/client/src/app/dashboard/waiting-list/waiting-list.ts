import { ChangeDetectionStrategy, Component, computed, input, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TuiButton } from '@taiga-ui/core';
import { Waiting } from '../../core/desktop';

const day = 24 * 60 * 60 * 1000;
const shownAtFirst = 5;

@Component({
  selector: 'app-waiting-list',
  imports: [RouterLink, TuiButton],
  templateUrl: './waiting-list.html',
  styleUrl: './waiting-list.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class WaitingList {
  readonly waiting = input.required<Waiting>();
  /** Tells why each conversation is here. */
  readonly showReason = input(false);

  private readonly all = signal(false);
  protected readonly threads = computed(() => {
    const threads = this.all()
      ? this.waiting().threads
      : this.waiting().threads.slice(0, shownAtFirst);
    const now = Date.now();
    return threads.map((thread) => ({ ...thread, days: Math.floor((now - thread.sentAt) / day) }));
  });

  protected showAll(): void {
    this.all.set(true);
  }
}

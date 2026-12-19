import { DecimalPipe } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  inject,
  linkedSignal,
  resource,
  signal,
} from '@angular/core';
import { toObservable, toSignal } from '@angular/core/rxjs-interop';
import { RouterLink } from '@angular/router';
import { TuiLink, TuiLoader } from '@taiga-ui/core';
import { debounceTime } from 'rxjs';
import { Desktop, errorCode, FoundMessages } from '../../core/desktop';
import { CommandError } from '../../shared/command-error/command-error';
import { AccountFilter } from '../account-filter/account-filter';
import { MessageList } from '../message-list/message-list';
import { MessageSearch } from '../message-search/message-search';
import { MessageView } from '../message-view/message-view';

const pageSize = 50;
const typingPause = 250;
const refreshEvery = 5000;

@Component({
  selector: 'app-messages-page',
  imports: [
    AccountFilter,
    CommandError,
    DecimalPipe,
    MessageList,
    MessageSearch,
    MessageView,
    RouterLink,
    TuiLink,
    TuiLoader,
  ],
  templateUrl: './messages-page.html',
  styleUrl: './messages-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessagesPage {
  private readonly desktop = inject(Desktop);

  protected readonly query = signal('');
  protected readonly accountId = signal<number | null>(null);
  protected readonly selected = signal<number | null>(null);
  private readonly settledQuery = toSignal(
    toObservable(this.query).pipe(debounceTime(typingPause)),
    { initialValue: '' },
  );
  private readonly limit = linkedSignal({
    source: () => [this.settledQuery(), this.accountId()],
    computation: () => pageSize,
  });

  private readonly accountList = resource({ loader: () => this.desktop.accounts() });
  protected readonly accounts = computed(() =>
    this.accountList.hasValue()
      ? this.accountList.value().filter((account) => account.connected)
      : undefined,
  );
  private readonly syncs = resource({ loader: () => this.desktop.syncStatus() });
  protected readonly syncing = computed(
    () => this.syncs.hasValue() && this.syncs.value().some((sync) => sync.running),
  );
  /** Changes when a sync may have changed the messages. */
  private readonly mailStamp = linkedSignal<string | undefined, string>({
    source: () =>
      this.syncs.hasValue()
        ? this.syncs
            .value()
            .map((sync) => `${sync.accountId}:${sync.messages}:${sync.lastSyncedAt}`)
            .join()
        : undefined,
    computation: (stamp, previous) => stamp ?? previous?.value ?? '',
  });

  protected readonly search = resource({
    params: () => ({
      query: this.settledQuery(),
      accountId: this.accountId(),
      limit: this.limit(),
      stamp: this.mailStamp(),
    }),
    loader: ({ params }) => this.desktop.findMessages(params.query, params.accountId, params.limit),
  });
  /** The last result stays until the next one is here, so that the list does not flash. */
  protected readonly found = linkedSignal<FoundMessages | undefined, FoundMessages | undefined>({
    source: () => (this.search.hasValue() ? this.search.value() : undefined),
    computation: (found, previous) => found ?? previous?.value,
  });
  protected readonly message = resource({
    params: () => this.selected() ?? undefined,
    loader: ({ params }) => this.desktop.readMessage(params),
  });

  constructor() {
    const timer = setInterval(() => this.syncs.reload(), refreshEvery);
    inject(DestroyRef).onDestroy(() => clearInterval(timer));
  }

  protected showMore(): void {
    this.limit.update((limit) => limit + pageSize);
  }

  protected codeOf(error: Error): string {
    return errorCode(error.cause ?? error);
  }
}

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
import { ActivatedRoute, RouterLink } from '@angular/router';
import { TuiButton, TuiLink, TuiLoader } from '@taiga-ui/core';
import { debounceTime } from 'rxjs';
import {
  Desktop,
  DraftKind,
  errorCode,
  FoundThreads,
  MessageDetail,
  MessageFilters,
  Trashed,
} from '../../core/desktop';
import { GmailLabels } from '../../core/gmail-labels';
import { MailFilters } from '../../core/mail-filters';
import { Grouping, Layout, ViewSettings } from '../../core/view-settings';
import { Choice, ChoiceGroup } from '../../shared/choice-group/choice-group';
import { CommandError } from '../../shared/command-error/command-error';
import { FilterBar } from '../../shared/filter-bar/filter-bar';
import { LabelForm, LabelSave } from '../../shared/label-form/label-form';
import { UndoNotice } from '../../shared/undo-notice/undo-notice';
import { ComposePanel, Opening, SendRequest } from '../compose-panel/compose-panel';
import {
  LabelRequest,
  MarkRequest,
  MessageList,
  ReadRequest,
  TrashRequest,
} from '../message-list/message-list';
import { MarkDone, MarkNotice } from '../mark-notice/mark-notice';
import { MessageSearch } from '../message-search/message-search';
import { MessageView } from '../message-view/message-view';
import { ReconnectNote } from '../reconnect-note/reconnect-note';
import { TagFilter } from '../tag-filter/tag-filter';
import { TrashedView, TrashNotice } from '../trash-notice/trash-notice';

const pageSize = 50;
const typingPause = 250;
const refreshEvery = 5000;
/** The time to take a sent mail back: nothing reaches Gmail before it ends. */
export const sendDelay = 5000;

interface Composing {
  opening: Opening;
  /** The message answered or forwarded. */
  original: MessageDetail | null;
}

interface Search {
  query: string;
  filters: MessageFilters;
  limit: number;
  grouping: Grouping;
}

interface Results extends FoundThreads {
  grouping: Grouping;
}

const numberOrNull = (value: string | null) => (value === null ? null : Number(value));

@Component({
  selector: 'app-messages-page',
  imports: [
    ChoiceGroup,
    CommandError,
    ComposePanel,
    DecimalPipe,
    FilterBar,
    LabelForm,
    MarkNotice,
    MessageList,
    MessageSearch,
    MessageView,
    ReconnectNote,
    RouterLink,
    TagFilter,
    TrashNotice,
    TuiButton,
    TuiLink,
    TuiLoader,
    UndoNotice,
  ],
  templateUrl: './messages-page.html',
  styleUrl: './messages-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessagesPage {
  private readonly desktop = inject(Desktop);
  protected readonly view = inject(ViewSettings);
  protected readonly filters = inject(MailFilters);

  protected readonly layouts: readonly Choice<Layout>[] = [
    { value: 'panes', name: $localize`:@@messages.panes:Panes` },
    { value: 'rows', name: $localize`:@@messages.rows:Extended rows` },
  ];
  protected readonly groupings: readonly Choice<Grouping>[] = [
    { value: 'messages', name: $localize`:@@messages.single:Single messages` },
    { value: 'threads', name: $localize`:@@messages.threads:Conversations` },
  ];

  /** Other pages link to a search or to a message. */
  private readonly asked = inject(ActivatedRoute).snapshot.queryParamMap;
  protected readonly query = signal(this.asked.get('query') ?? '');
  protected readonly selected = signal(numberOrNull(this.asked.get('message')));
  private readonly settledQuery = toSignal(
    toObservable(this.query).pipe(debounceTime(typingPause)),
    { initialValue: this.query() },
  );

  private readonly accountList = resource({ loader: () => this.desktop.accounts() });
  protected readonly accounts = computed(() =>
    this.accountList.hasValue()
      ? this.accountList.value().filter((account) => account.connected)
      : undefined,
  );
  /** Connected when the app only asked to read the mail. */
  protected readonly readOnly = computed(() =>
    (this.accounts() ?? [])
      .filter((account) => !account.canChangeMail)
      .map((account) => account.email),
  );
  protected readonly chosen = computed<MessageFilters>(() => this.filters.among(this.accounts()));
  protected readonly gmailLabels = inject(GmailLabels);
  protected readonly labels = this.gmailLabels.labels;
  private readonly limit = linkedSignal({
    source: () => [this.settledQuery(), this.chosen(), this.view.grouping()],
    computation: () => pageSize,
  });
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
      filters: this.chosen(),
      limit: this.limit(),
      grouping: this.view.grouping(),
      stamp: this.mailStamp(),
    }),
    loader: ({ params }) => this.find(params),
  });
  /** The last result stays until the next one is here, so that the list does not flash. */
  protected readonly found = linkedSignal<Results | undefined, Results | undefined>({
    source: () => (this.search.hasValue() ? this.search.value() : undefined),
    computation: (found, previous) => found ?? previous?.value,
  });
  /** Opening marks the conversation read once: marked unread again, it stays so while open. */
  private markedOnOpening: number | null = null;
  protected readonly message = resource({
    params: () => this.selected() ?? undefined,
    loader: ({ params }) => this.readOnOpening(params),
  });
  private readonly tagList = resource({ loader: () => this.desktop.tags() });
  protected readonly tags = computed(() => (this.tagList.hasValue() ? this.tagList.value() : []));
  protected readonly error = signal<string | null>(null);
  /** The last deletion, while it can be taken back. */
  protected readonly lastTrash = signal<{ trashed: Trashed[]; conversation: boolean } | null>(null);
  /** A new deletion replaces the one before: Undo takes back only the last. */
  protected readonly trashedView = computed<TrashedView | null>(() => {
    const last = this.lastTrash();
    return (
      last && {
        conversation: last.conversation,
        conversations: last.trashed.length,
        messages: last.trashed.reduce((sum, each) => sum + each.messages.length, 0),
      }
    );
  });

  /** The last mark put on conversations or taken off, while it can be taken back. */
  protected readonly lastMark = signal<(MarkRequest & { changed: number[] }) | null>(null);
  protected readonly markDone = computed<MarkDone | null>(() => {
    const last = this.lastMark();
    return last && { mark: last.mark, added: last.added, conversations: last.changed.length };
  });
  /** A new label asked for from the list or the message, with its conversations. */
  protected readonly creating = signal<LabelRequest | null>(null);

  /** The accounts that can send mail. */
  protected readonly senders = computed(() =>
    (this.accounts() ?? []).filter((account) => account.canChangeMail),
  );
  protected readonly composing = signal<Composing | null>(null);
  /** A mail sent, while it can be taken back. */
  protected readonly pendingSend = signal<(SendRequest & Composing) | null>(null);
  /** Why the mail in the composer did not leave. */
  protected readonly sendFailure = signal<string | null>(null);
  protected readonly sendDelay = sendDelay;

  protected readonly listShown = computed(
    () => this.view.layout() === 'panes' || this.selected() === null,
  );
  protected readonly messageShown = computed(
    () => this.view.layout() === 'panes' || this.selected() !== null,
  );

  constructor() {
    const timer = setInterval(() => this.syncs.reload(), refreshEvery);
    inject(DestroyRef).onDestroy(() => {
      clearInterval(timer);
      // leaving the page does not take the mail back
      void this.sendNow();
    });
  }

  protected compose(kind: DraftKind, original: MessageDetail | null = null): void {
    const accountId = this.chosen().accountId ?? this.senders()[0]?.id;
    if (accountId === undefined) return;
    this.sendFailure.set(null);
    this.composing.set({
      opening: { kind, messageId: original?.id ?? null, accountId },
      original,
    });
  }

  protected askSend(request: SendRequest): void {
    const composing = this.composing();
    this.composing.set(null);
    this.pendingSend.set({
      ...request,
      opening: { draft: request.draft },
      original: composing?.original ?? null,
    });
  }

  protected undoSend(): void {
    const pending = this.pendingSend();
    this.pendingSend.set(null);
    if (pending) {
      this.composing.set({ opening: { draft: pending.draft }, original: pending.original });
    }
  }

  protected async sendNow(): Promise<void> {
    const pending = this.pendingSend();
    if (!pending) return;
    this.pendingSend.set(null);
    this.sendFailure.set(null);
    try {
      await this.desktop.sendDraft(pending.draft.id, pending.html);
    } catch (error) {
      this.sendFailure.set(errorCode(error));
      this.composing.set({ opening: { draft: pending.draft }, original: pending.original });
    }
  }

  protected showMore(): void {
    this.limit.update((limit) => limit + pageSize);
  }

  protected tag(message: number, name: string): Promise<void> {
    return this.run(() => this.desktop.tagMessage(message, name));
  }

  protected untag(message: number, tag: number): Promise<void> {
    return this.run(() => this.desktop.untagMessage(message, tag));
  }

  protected addNote(message: number, body: string): Promise<void> {
    return this.run(() => this.desktop.addNote(message, body));
  }

  protected updateNote({ id, body }: { id: number; body: string }): Promise<void> {
    return this.run(() => this.desktop.updateNote(id, body));
  }

  protected deleteNote(note: number): Promise<void> {
    return this.run(() => this.desktop.deleteNote(note));
  }

  protected markRead(message: number, unread: boolean): Promise<void> {
    return this.run(() => this.desktop.markRead(message, unread));
  }

  protected markMany({ messages, unread }: ReadRequest): Promise<void> {
    return this.run(async () => {
      await Promise.all(messages.map((message) => this.desktop.markRead(message, unread)));
    });
  }

  protected mark(request: MarkRequest): Promise<void> {
    return this.run(async () => {
      const changed = await this.desktop.markConversations(
        request.ids,
        request.mark,
        request.added,
      );
      this.lastMark.set(changed.length ? { ...request, changed } : null);
    });
  }

  protected async undoMark(): Promise<void> {
    const last = this.lastMark();
    this.lastMark.set(null);
    if (last) {
      await this.run(async () => {
        await this.desktop.markConversations(last.changed, last.mark, !last.added);
      });
    }
  }

  protected async createLabel({ ids }: LabelRequest, { name, color }: LabelSave): Promise<void> {
    this.creating.set(null);
    await this.run(() => this.desktop.createLabel(name, color, { kind: 'of', ids: [...ids] }));
    if (!this.error()) await this.mark({ ids, mark: { kind: 'label', name }, added: true });
  }

  protected trash(request: TrashRequest): Promise<void> {
    return this.trashMany([request]);
  }

  /** One after the other, as each goes through the queue to Gmail; Undo takes back all. */
  protected async trashMany(requests: readonly TrashRequest[]): Promise<void> {
    if (requests.some(({ messages }) => messages.includes(this.selected() ?? -1))) {
      this.open(null);
    }
    await this.run(async () => {
      const trashed: Trashed[] = [];
      try {
        for (const { id, conversation } of requests) {
          const moved = await this.desktop.trash(id, conversation);
          if (moved) trashed.push(moved);
        }
      } finally {
        const conversation = requests.length > 1 || requests.some((each) => each.conversation);
        this.lastTrash.set(trashed.length ? { trashed, conversation } : null);
      }
    });
  }

  protected async untrash(): Promise<void> {
    const last = this.lastTrash();
    this.lastTrash.set(null);
    if (last) {
      await this.run(async () => {
        for (const trashed of last.trashed) await this.desktop.untrash(trashed);
      });
    }
  }

  protected open(message: number | null): void {
    this.error.set(null);
    this.selected.set(message);
    // a reply stays with its message; its draft is kept
    const original = this.composing()?.original;
    if (original && original.id !== message) this.composing.set(null);
  }

  protected codeOf(error: Error): string {
    return errorCode(error.cause ?? error);
  }

  private async readOnOpening(id: number): Promise<MessageDetail | null> {
    const message = await this.desktop.readMessage(id);
    if (!message || this.markedOnOpening === id) {
      return message;
    }
    this.markedOnOpening = id;
    try {
      if (!(await this.desktop.markConversationRead(id))) return message;
    } catch (error) {
      this.error.set(errorCode(error));
      return message;
    }
    this.search.reload();
    return this.desktop.readMessage(id);
  }

  private async find({ query, filters, limit, grouping }: Search): Promise<Results> {
    if (grouping === 'threads') {
      return { grouping, ...(await this.desktop.findThreads(query, filters, limit)) };
    }
    const { total, messages } = await this.desktop.findMessages(query, filters, limit);
    return { grouping, total, threads: messages.map((message) => [message]) };
  }

  private async run(command: () => Promise<void>): Promise<void> {
    this.error.set(null);
    try {
      await command();
    } catch (error) {
      this.error.set(errorCode(error));
    }
    this.message.reload();
    this.search.reload();
    this.tagList.reload();
    this.gmailLabels.reload();
  }
}

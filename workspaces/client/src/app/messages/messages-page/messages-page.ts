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
import { Desktop, errorCode, FoundThreads, MessageFilters, Topic } from '../../core/desktop';
import { MailFilters } from '../../core/mail-filters';
import { Grouping, Layout, ViewSettings } from '../../core/view-settings';
import { Choice, ChoiceGroup } from '../../shared/choice-group/choice-group';
import { CommandError } from '../../shared/command-error/command-error';
import { FilterBar } from '../../shared/filter-bar/filter-bar';
import { MessageList } from '../message-list/message-list';
import { MessageSearch } from '../message-search/message-search';
import { MessageView } from '../message-view/message-view';
import { TopicGraph } from '../../topics/topic-graph/topic-graph';
import { TopicLinks } from '../../topics/topic-links/topic-links';
import { TopicTimeline } from '../../topics/topic-timeline/topic-timeline';
import { TagFilter } from '../tag-filter/tag-filter';

const pageSize = 50;
const typingPause = 250;
const refreshEvery = 5000;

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
    DecimalPipe,
    FilterBar,
    MessageList,
    MessageSearch,
    MessageView,
    RouterLink,
    TagFilter,
    TopicGraph,
    TopicLinks,
    TopicTimeline,
    TuiButton,
    TuiLink,
    TuiLoader,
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
    { value: 'graph', name: $localize`:@@messages.graph:Graph` },
  ];
  protected readonly linkChoices: readonly Choice<boolean>[] = [
    { value: true, name: $localize`:@@messages.strong-links:Strong links` },
    { value: false, name: $localize`:@@messages.all-links:All links` },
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
  protected readonly chosen = computed<MessageFilters>(() => this.filters.among(this.accounts()));
  private readonly labelList = resource({ loader: () => this.desktop.gmailLabels() });
  protected readonly labels = computed(() =>
    this.labelList.hasValue() ? this.labelList.value().map((label) => label.name) : [],
  );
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

  protected readonly graphShown = computed(() => this.view.layout() === 'graph');

  protected readonly search = resource({
    params: () =>
      this.graphShown()
        ? undefined
        : {
            query: this.settledQuery(),
            filters: this.chosen(),
            limit: this.limit(),
            grouping: this.view.grouping(),
            stamp: this.mailStamp(),
          },
    loader: ({ params }) => this.find(params),
  });
  /** The last result stays until the next one is here, so that the list does not flash. */
  protected readonly found = linkedSignal<Results | undefined, Results | undefined>({
    source: () => (this.search.hasValue() ? this.search.value() : undefined),
    computation: (found, previous) => found ?? previous?.value,
  });
  protected readonly semantic = resource({
    params: () => (this.graphShown() ? {} : undefined),
    loader: () => this.desktop.semanticStatus(),
  });
  /** Changes as the model reads more mail. */
  private readonly readStamp = linkedSignal<number | undefined, number>({
    source: () => (this.semantic.hasValue() ? this.semantic.value().done : undefined),
    computation: (done, previous) => done ?? previous?.value ?? 0,
  });
  protected readonly topic = resource({
    params: () =>
      this.graphShown() &&
      this.semantic.hasValue() &&
      this.semantic.value().enabled &&
      this.settledQuery().trim()
        ? { query: this.settledQuery(), filters: this.chosen(), stamp: this.readStamp() }
        : undefined,
    loader: ({ params }) => this.desktop.findTopic(params.query, params.filters),
  });
  protected readonly foundTopic = linkedSignal<Topic | undefined, Topic | undefined>({
    source: () => (this.topic.hasValue() ? this.topic.value() : undefined),
    computation: (topic, previous) => topic ?? previous?.value,
  });
  protected readonly strongOnly = signal(true);
  protected readonly topicEdges = computed(() =>
    (this.foundTopic()?.edges ?? []).filter((edge) => edge.strong || !this.strongOnly()),
  );
  /** By position in the graph; the closest to the topic at first. */
  protected readonly conversation = linkedSignal({
    source: () => this.foundTopic(),
    computation: () => 0,
  });

  protected readonly message = resource({
    params: () => this.selected() ?? undefined,
    loader: ({ params }) => this.desktop.readMessage(params),
  });
  private readonly tagList = resource({ loader: () => this.desktop.tags() });
  protected readonly tags = computed(() => (this.tagList.hasValue() ? this.tagList.value() : []));
  protected readonly error = signal<string | null>(null);

  protected readonly listShown = computed(
    () => this.view.layout() === 'panes' || this.selected() === null,
  );
  protected readonly messageShown = computed(
    () => this.view.layout() === 'panes' || this.selected() !== null,
  );

  constructor() {
    const timer = setInterval(() => {
      this.syncs.reload();
      if (this.graphShown()) this.semantic.reload();
    }, refreshEvery);
    inject(DestroyRef).onDestroy(() => clearInterval(timer));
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

  protected open(message: number | null): void {
    this.error.set(null);
    this.selected.set(message);
  }

  protected codeOf(error: Error): string {
    return errorCode(error.cause ?? error);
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
  }
}

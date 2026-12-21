import { DecimalPipe } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  effect,
  inject,
  linkedSignal,
  resource,
  signal,
} from '@angular/core';
import { toObservable, toSignal } from '@angular/core/rxjs-interop';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { TuiInput, TuiLink, TuiLoader } from '@taiga-ui/core';
import { debounceTime } from 'rxjs';
import { Desktop, errorCode, MessageFilters, Topic } from '../../core/desktop';
import { MailFilters } from '../../core/mail-filters';
import { ViewSettings } from '../../core/view-settings';
import { Choice, ChoiceGroup } from '../../shared/choice-group/choice-group';
import { CommandError } from '../../shared/command-error/command-error';
import { FilterBar } from '../../shared/filter-bar/filter-bar';
import { TopicGraph } from '../topic-graph/topic-graph';
import { TopicLinks } from '../topic-links/topic-links';
import { TopicTimeline } from '../topic-timeline/topic-timeline';

const typingPause = 250;
const refreshEvery = 5000;

/** The conversations of a topic, found by what they mean, as a graph. */
@Component({
  selector: 'app-topics-page',
  imports: [
    ChoiceGroup,
    CommandError,
    DecimalPipe,
    FilterBar,
    FormsModule,
    RouterLink,
    TopicGraph,
    TopicLinks,
    TopicTimeline,
    TuiInput,
    TuiLink,
    TuiLoader,
  ],
  templateUrl: './topics-page.html',
  styleUrl: './topics-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TopicsPage {
  private readonly desktop = inject(Desktop);
  private readonly router = inject(Router);
  private readonly view = inject(ViewSettings);
  protected readonly filters = inject(MailFilters);

  protected readonly linkChoices: readonly Choice<boolean>[] = [
    { value: true, name: $localize`:@@messages.strong-links:Strong links` },
    { value: false, name: $localize`:@@messages.all-links:All links` },
  ];

  protected readonly query = signal(this.view.topic());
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

  protected readonly semantic = resource({ loader: () => this.desktop.semanticStatus() });
  /** Changes as the model reads more mail. */
  private readonly readStamp = linkedSignal<number | undefined, number>({
    source: () => (this.semantic.hasValue() ? this.semantic.value().done : undefined),
    computation: (done, previous) => done ?? previous?.value ?? 0,
  });
  protected readonly topic = resource({
    params: () =>
      this.semantic.hasValue() && this.semantic.value().enabled && this.settledQuery().trim()
        ? { query: this.settledQuery(), filters: this.chosen(), stamp: this.readStamp() }
        : undefined,
    loader: ({ params }) => this.desktop.findTopic(params.query, params.filters),
  });
  protected readonly found = linkedSignal<Topic | undefined, Topic | undefined>({
    source: () => (this.topic.hasValue() ? this.topic.value() : undefined),
    computation: (topic, previous) => topic ?? previous?.value,
  });
  protected readonly strongOnly = signal(true);
  protected readonly edges = computed(() =>
    (this.found()?.edges ?? []).filter((edge) => edge.strong || !this.strongOnly()),
  );
  /** By position in the graph; the closest to the topic at first. */
  protected readonly conversation = linkedSignal({
    source: () => this.found(),
    computation: () => 0,
  });

  constructor() {
    effect(() => this.view.useTopic(this.settledQuery()));
    const timer = setInterval(() => this.semantic.reload(), refreshEvery);
    inject(DestroyRef).onDestroy(() => clearInterval(timer));
  }

  protected open(message: number): void {
    void this.router.navigate(['/messages'], { queryParams: { message } });
  }

  protected codeOf(error: Error): string {
    return errorCode(error.cause ?? error);
  }
}

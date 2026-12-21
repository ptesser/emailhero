import { DatePipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TopicNode } from '../../core/desktop';
import { TagLabelView } from '../../shared/tag-label/tag-label';

/** The conversations of a topic, the latest first. */
@Component({
  selector: 'app-topic-timeline',
  imports: [DatePipe, TagLabelView],
  templateUrl: './topic-timeline.html',
  styleUrl: './topic-timeline.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TopicTimeline {
  readonly nodes = input.required<readonly TopicNode[]>();
  /** By position among the nodes. */
  readonly selected = input.required<number>();
  readonly picked = output<number>();

  protected readonly rows = computed(() =>
    this.nodes()
      .map((node, index) => ({ node, index }))
      .sort((one, another) => another.node.lastAt - one.node.lastAt),
  );
}

import { DatePipe, DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { TopicEdge, TopicNode } from '../../core/desktop';

/** The chosen conversation of a topic, and those similar to it. */
@Component({
  selector: 'app-topic-links',
  imports: [DatePipe, DecimalPipe, TuiButton],
  templateUrl: './topic-links.html',
  styleUrl: './topic-links.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TopicLinks {
  readonly nodes = input.required<readonly TopicNode[]>();
  readonly edges = input.required<readonly TopicEdge[]>();
  /** By position. */
  readonly selected = input.required<number>();
  readonly picked = output<number>();
  /** With the id of its last message. */
  readonly opened = output<number>();

  protected readonly node = computed(() => this.nodes()[this.selected()]);
  protected readonly links = computed(() =>
    this.edges()
      .filter((edge) => edge.from === this.selected() || edge.to === this.selected())
      .map((edge) => {
        const other = edge.from === this.selected() ? edge.to : edge.from;
        return { ...edge, other, node: this.nodes()[other] };
      })
      .sort((one, another) => another.similarity - one.similarity),
  );
}

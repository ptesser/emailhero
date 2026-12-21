import { DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import {
  forceCollide,
  forceLink,
  forceManyBody,
  forceSimulation,
  forceX,
  forceY,
  SimulationNodeDatum,
} from 'd3-force';
import { TopicEdge, TopicNode } from '../../core/desktop';
import { tagColors } from '../../shared/tag-label/tag-label';

interface Point extends SimulationNodeDatum {
  radius: number;
}

/** Between 8 and 92 per cent of the plot. */
const margin = 8;
/** Besides the chosen conversation, the closest ones that show their name. */
const named = 4;

export const radiusOf = (node: TopicNode) => 6 + Math.min(node.messages, 12);

/** Similar conversations close to each other, in per cent of the plot. */
export function layOut(
  nodes: readonly TopicNode[],
  edges: readonly TopicEdge[],
): { x: number; y: number }[] {
  const points: Point[] = nodes.map((node) => ({ radius: radiusOf(node) }));
  const links = edges.map((edge) => ({
    source: edge.from,
    target: edge.to,
    similarity: edge.similarity,
  }));
  forceSimulation(points)
    .force(
      'link',
      forceLink<Point, (typeof links)[number]>(links)
        .distance((link) => 40 + (1 - link.similarity) * 300)
        .strength((link) => link.similarity),
    )
    .force('charge', forceManyBody().strength(-300))
    .force(
      'collide',
      forceCollide<Point>((point) => point.radius + 36),
    )
    .force('x', forceX().strength(0.04))
    .force('y', forceY().strength(0.08))
    .stop()
    .tick(300);
  const scale = (values: number[]) => {
    const [low, high] = [Math.min(...values), Math.max(...values)];
    return values.map((value) =>
      high === low ? 50 : margin + ((value - low) / (high - low)) * (100 - 2 * margin),
    );
  };
  const xs = scale(points.map((point) => point.x ?? 0));
  const ys = scale(points.map((point) => point.y ?? 0));
  return points.map((_, index) => ({ x: xs[index], y: ys[index] }));
}

@Component({
  selector: 'app-topic-graph',
  imports: [DecimalPipe],
  templateUrl: './topic-graph.html',
  styleUrl: './topic-graph.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TopicGraph {
  readonly nodes = input.required<readonly TopicNode[]>();
  readonly edges = input.required<readonly TopicEdge[]>();
  /** By position. */
  readonly selected = input.required<number>();
  readonly picked = output<number>();

  private readonly positions = computed(() => layOut(this.nodes(), this.edges()));
  private readonly links = computed(() =>
    this.edges()
      .filter((edge) => edge.from === this.selected() || edge.to === this.selected())
      .sort((one, other) => other.similarity - one.similarity)
      .map((edge) => (edge.from === this.selected() ? edge.to : edge.from)),
  );
  private readonly near = computed(() => new Set([this.selected(), ...this.links()]));
  private readonly named = computed(
    () => new Set([this.selected(), ...this.links().slice(0, named)]),
  );
  protected readonly points = computed(() =>
    this.nodes().map((node, index) => ({
      node,
      ...this.positions()[index],
      size: radiusOf(node) * 2,
      color: node.tag ? tagColors[node.tag.color] : 'var(--tui-text-tertiary)',
      faded: !this.near().has(index),
      named: this.named().has(index),
    })),
  );
  protected readonly lines = computed(() =>
    this.edges().map((edge) => {
      const [from, to] = [this.positions()[edge.from], this.positions()[edge.to]];
      return {
        x1: from.x,
        y1: from.y,
        x2: to.x,
        y2: to.y,
        width: 1 + (edge.similarity - 0.5) * 8,
        near: edge.from === this.selected() || edge.to === this.selected(),
      };
    }),
  );
}

import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { TagLabel } from '../../core/desktop';

/** Readable on the light and on the dark background, in the order the core counts them. */
export const tagColors = [
  '#526ed3',
  '#b8474e',
  '#2b9480',
  '#9a5fc0',
  '#c26a00',
  '#3d8f3a',
  '#a9714f',
  '#7b8794',
] as const;

@Component({
  selector: 'app-tag-label',
  templateUrl: './tag-label.html',
  styleUrl: './tag-label.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TagLabelView {
  readonly tag = input.required<TagLabel>();

  protected readonly color = computed(() => tagColors[this.tag().color]);
}

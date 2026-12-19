import { DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { TuiButton } from '@taiga-ui/core';
import { Tag, TagLabel } from '../../core/desktop';
import { TagLabelView } from '../../shared/tag-label/tag-label';
import { TagForm } from '../tag-form/tag-form';

@Component({
  selector: 'app-tag-item',
  imports: [DecimalPipe, TagForm, TagLabelView, TuiButton],
  templateUrl: './tag-item.html',
  styleUrl: './tag-item.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TagItem {
  readonly tag = input.required<Tag>();
  readonly allTags = input.required<readonly Tag[]>();
  readonly updated = output<TagLabel>();
  readonly merged = output<{ into: number }>();
  readonly deleted = output();

  protected readonly doing = signal<'editing' | 'merging' | 'deleting' | null>(null);
  protected readonly others = computed(() =>
    this.allTags().filter((tag) => tag.id !== this.tag().id),
  );

  protected update(change: { name: string; color: number }): void {
    this.doing.set(null);
    this.updated.emit({ id: this.tag().id, ...change });
  }

  protected merge(into: number): void {
    this.doing.set(null);
    this.merged.emit({ into });
  }

  protected delete(): void {
    this.doing.set(null);
    this.deleted.emit();
  }
}

import { DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiCheckbox } from '@taiga-ui/core';
import { Tag, TagLabel } from '../../core/desktop';
import { TagLabelView } from '../../shared/tag-label/tag-label';
import { TagForm } from '../tag-form/tag-form';

@Component({
  selector: 'app-tag-item',
  imports: [DecimalPipe, FormsModule, TagForm, TagLabelView, TuiButton, TuiCheckbox],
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
  /** False when no account may change its labels in Gmail. */
  readonly canConvert = input(false);
  /** The tag becomes a Gmail label; true when the tag goes afterwards. */
  readonly converted = output<boolean>();

  protected readonly doing = signal<'editing' | 'merging' | 'deleting' | 'converting' | null>(null);
  protected readonly removeTag = signal(true);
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

  protected convert(): void {
    this.doing.set(null);
    this.converted.emit(this.removeTag());
  }

  protected delete(): void {
    this.doing.set(null);
    this.deleted.emit();
  }
}

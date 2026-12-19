import {
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  linkedSignal,
  output,
} from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiInput } from '@taiga-ui/core';
import { TagLabel } from '../../core/desktop';
import { tagColors } from '../../shared/tag-label/tag-label';

/** The name of a new tag, or the name and the colour of one that exists. */
@Component({
  selector: 'app-tag-form',
  imports: [FormsModule, TuiButton, TuiInput],
  templateUrl: './tag-form.html',
  styleUrl: './tag-form.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TagForm {
  readonly tag = input<TagLabel | null>(null);
  readonly saved = output<{ name: string; color: number }>();
  readonly cancelled = output();

  protected readonly colors = tagColors;
  protected readonly name = linkedSignal(() => this.tag()?.name ?? '');
  protected readonly color = linkedSignal(() => this.tag()?.color ?? 0);
  protected readonly complete = computed(() => this.name().trim() !== '');

  protected submit(): void {
    if (this.complete()) {
      this.saved.emit({ name: this.name().trim(), color: this.color() });
    }
  }
}

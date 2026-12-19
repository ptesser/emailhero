import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiInput } from '@taiga-ui/core';
import { Tag, TagLabel } from '../../core/desktop';
import { TagLabelView } from '../../shared/tag-label/tag-label';

/** The tags of a message, with a menu to add one that exists or a new one. */
@Component({
  selector: 'app-message-tags',
  imports: [FormsModule, TagLabelView, TuiButton, TuiInput],
  templateUrl: './message-tags.html',
  styleUrl: './message-tags.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageTags {
  readonly tags = input.required<readonly TagLabel[]>();
  readonly allTags = input.required<readonly Tag[]>();
  readonly added = output<string>();
  readonly removed = output<number>();

  protected readonly adding = signal(false);
  protected readonly text = signal('');
  protected readonly name = computed(() => this.text().trim());
  protected readonly choices = computed(() => {
    const present = new Set(this.tags().map((tag) => tag.id));
    const name = this.name().toLowerCase();
    return this.allTags().filter(
      (tag) => !present.has(tag.id) && tag.name.toLowerCase().includes(name),
    );
  });
  protected readonly isNew = computed(() => {
    const name = this.name().toLowerCase();
    return name !== '' && !this.allTags().some((tag) => tag.name.toLowerCase() === name);
  });

  protected toggle(): void {
    this.text.set('');
    this.adding.update((adding) => !adding);
  }

  protected add(name: string): void {
    if (name) {
      this.toggle();
      this.added.emit(name);
    }
  }
}

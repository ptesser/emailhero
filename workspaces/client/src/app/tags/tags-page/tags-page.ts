import { ChangeDetectionStrategy, Component, inject, resource, signal } from '@angular/core';
import { TuiButton, TuiLoader } from '@taiga-ui/core';
import { Desktop, errorCode, TagLabel } from '../../core/desktop';
import { CommandError } from '../../shared/command-error/command-error';
import { TagForm } from '../tag-form/tag-form';
import { TagItem } from '../tag-item/tag-item';

@Component({
  selector: 'app-tags-page',
  imports: [CommandError, TagForm, TagItem, TuiButton, TuiLoader],
  templateUrl: './tags-page.html',
  styleUrl: './tags-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TagsPage {
  private readonly desktop = inject(Desktop);

  protected readonly tags = resource({ loader: () => this.desktop.tags() });
  protected readonly creating = signal(false);
  protected readonly error = signal<string | null>(null);

  protected readonly errorCode = errorCode;

  protected create(name: string): Promise<void> {
    this.creating.set(false);
    return this.run(() => this.desktop.createTag(name));
  }

  protected update(tag: TagLabel): Promise<void> {
    return this.run(() => this.desktop.updateTag(tag));
  }

  protected merge(id: number, into: number): Promise<void> {
    return this.run(() => this.desktop.mergeTag(id, into));
  }

  protected delete(id: number): Promise<void> {
    return this.run(() => this.desktop.deleteTag(id));
  }

  private async run(command: () => Promise<void>): Promise<void> {
    this.error.set(null);
    try {
      await command();
    } catch (error) {
      this.error.set(errorCode(error));
    }
    this.tags.reload();
  }
}

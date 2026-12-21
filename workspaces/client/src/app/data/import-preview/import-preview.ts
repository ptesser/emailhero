import { DatePipe, DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton } from '@taiga-ui/core/components/button';
import { TuiRadio } from '@taiga-ui/core/components/radio';
import { ImportFile, MergeStrategy } from '../../core/desktop';

/** What importing a file would do, and how to settle what differs. */
@Component({
  selector: 'app-import-preview',
  imports: [DatePipe, DecimalPipe, FormsModule, TuiButton, TuiRadio],
  templateUrl: './import-preview.html',
  styleUrl: './import-preview.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ImportPreviewView {
  readonly file = input.required<ImportFile>();
  readonly busy = input(false);
  readonly imported = output<MergeStrategy>();
  readonly cancelled = output();

  protected readonly strategy = signal<MergeStrategy>('keep_newest');
  protected readonly strategies: readonly { value: MergeStrategy; name: string; note: string }[] = [
    {
      value: 'keep_newest',
      name: $localize`:@@import.keep-newest:Keep the newest`,
      note: $localize`:@@import.keep-newest-note:(recommended) between the one in the file and the one here.`,
    },
    {
      value: 'skip',
      name: $localize`:@@import.skip:Keep the one here`,
      note: $localize`:@@import.skip-note:and leave out the one in the file.`,
    },
    {
      value: 'overwrite',
      name: $localize`:@@import.overwrite:Use the one in the file`,
      note: $localize`:@@import.overwrite-note:instead of the one here, settings included.`,
    },
  ];
  protected readonly nothingToDo = computed(() => {
    const { counts, newAccounts } = this.file().preview;
    return !counts.new && !counts.conflicting && !counts.orphaned && !newAccounts.length;
  });
  protected readonly hasMail = computed(() => this.file().preview.sections.includes('mail'));
}

import { DecimalPipe } from '@angular/common';
import { ChangeDetectionStrategy, Component, inject, resource, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TuiButton } from '@taiga-ui/core/components/button';
import { ClientSettings } from '../../core/client-settings';
import { Desktop, errorCode, ImportFile, ImportOutcome, MergeStrategy } from '../../core/desktop';
import { Choice, ChoiceGroup } from '../../shared/choice-group/choice-group';
import { CommandError } from '../../shared/command-error/command-error';
import { ExportForm } from '../export-form/export-form';
import { ImportPreviewView } from '../import-preview/import-preview';

type Tab = 'export' | 'import';

/** Export what the user made in the app, and import it back. */
@Component({
  selector: 'app-data-page',
  imports: [
    ChoiceGroup,
    CommandError,
    DecimalPipe,
    ExportForm,
    ImportPreviewView,
    RouterLink,
    TuiButton,
  ],
  templateUrl: './data-page.html',
  styleUrl: './data-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DataPage {
  private readonly desktop = inject(Desktop);
  private readonly settings = inject(ClientSettings);

  protected readonly tabs: readonly Choice<Tab>[] = [
    { value: 'export', name: $localize`:@@data.export:Export` },
    { value: 'import', name: $localize`:@@data.import:Import` },
  ];
  protected readonly tab = signal<Tab>('export');
  protected readonly estimate = resource({ loader: () => this.desktop.exportEstimate() });
  protected readonly busy = signal(false);
  protected readonly error = signal<string | null>(null);
  protected readonly exportedTo = signal<string | null>(null);
  protected readonly file = signal<ImportFile | null>(null);
  protected readonly outcome = signal<ImportOutcome | null>(null);

  protected show(tab: Tab): void {
    this.tab.set(tab);
    this.error.set(null);
  }

  protected exportData(choice: Parameters<Desktop['exportData']>[1]): Promise<void> {
    return this.run(async () => {
      const dialog = {
        title: $localize`:@@data.export-title:Export the data of Email Enhancer`,
        fileName: `email-enhancer-export-${today()}.zip`,
      };
      const settings = choice.settings ? this.settings.read() : null;
      this.exportedTo.set(await this.desktop.exportData(dialog, choice, settings));
    });
  }

  protected chooseFile(): Promise<void> {
    return this.run(async () => {
      const title = $localize`:@@data.import-title:Choose an export of Email Enhancer`;
      const file = await this.desktop.chooseImport({ title });
      if (file) {
        this.file.set(file);
        this.outcome.set(null);
      }
    });
  }

  protected importData(file: ImportFile, strategy: MergeStrategy): Promise<void> {
    return this.run(async () => {
      const outcome = await this.desktop.importData(file.path, strategy);
      if (outcome.clientSettings) this.settings.restore(outcome.clientSettings);
      this.outcome.set(outcome);
      this.file.set(null);
    });
  }

  protected cancel(): void {
    this.file.set(null);
  }

  protected reopen(): void {
    this.settings.reopen();
  }

  private async run(work: () => Promise<void>): Promise<void> {
    this.busy.set(true);
    this.error.set(null);
    try {
      await work();
    } catch (failure) {
      this.error.set(errorCode(failure));
    } finally {
      this.busy.set(false);
    }
  }
}

/** The local date, as a file name sorts it. */
function today(): string {
  const now = new Date();
  const two = (part: number) => String(part).padStart(2, '0');
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}

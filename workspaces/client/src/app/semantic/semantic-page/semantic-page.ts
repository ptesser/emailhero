import { DecimalPipe } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  inject,
  linkedSignal,
  resource,
  signal,
} from '@angular/core';
import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { TuiButton, TuiCheckbox, TuiLink, TuiLoader } from '@taiga-ui/core';
import { Desktop, errorCode, SemanticStatus } from '../../core/desktop';
import { Choice } from '../../shared/choice-group/choice-group';
import { ChoiceSelect } from '../../shared/choice-select/choice-select';
import { CommandError } from '../../shared/command-error/command-error';

const refreshEvery = 2000;

interface Reading {
  done: number;
  at: number;
}

/** Turns the search by meaning on and tells how the reading of the mail goes. */
@Component({
  selector: 'app-semantic-page',
  imports: [
    ChoiceSelect,
    CommandError,
    DecimalPipe,
    FormsModule,
    RouterLink,
    TuiButton,
    TuiCheckbox,
    TuiLink,
    TuiLoader,
  ],
  templateUrl: './semantic-page.html',
  styleUrl: './semantic-page.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SemanticPage {
  private readonly desktop = inject(Desktop);

  protected readonly models: readonly Choice<string>[] = [
    { value: 'bge-m3', name: $localize`:@@semantic.model-default:bge-m3 (recommended)` },
    {
      value: 'qwen3-embedding:0.6b',
      name: $localize`:@@semantic.model-small:qwen3-embedding:0.6b (faster)`,
    },
    {
      value: 'qwen3-embedding:4b',
      name: $localize`:@@semantic.model-large:qwen3-embedding:4b (slower, maybe more precise)`,
    },
  ];

  protected readonly status = resource({ loader: () => this.desktop.semanticStatus() });
  /** The last status stays while the next one is read. */
  protected readonly shown = linkedSignal<SemanticStatus | undefined, SemanticStatus | undefined>({
    source: () => (this.status.hasValue() ? this.status.value() : undefined),
    computation: (status, previous) => status ?? previous?.value,
  });
  protected readonly share = computed(() => {
    const status = this.shown();
    return status && status.total > 0 ? status.done / status.total : 0;
  });
  /** From the first reading seen on this page, to tell how long is left. */
  private readonly start = linkedSignal<SemanticStatus | undefined, Reading | undefined>({
    source: () => this.shown(),
    computation: (status, previous) =>
      status?.state !== 'working'
        ? undefined
        : (previous?.value ?? { done: status.done, at: Date.now() }),
  });
  protected readonly minutesLeft = computed(() => {
    const [status, start] = [this.shown(), this.start()];
    if (!status || !start || status.done <= start.done) return null;
    const perMinute = ((status.done - start.done) / (Date.now() - start.at)) * 60_000;
    return Math.max(1, Math.round((status.total - status.done) / perMinute));
  });
  protected readonly error = signal<string | null>(null);

  constructor() {
    const timer = setInterval(() => this.status.reload(), refreshEvery);
    inject(DestroyRef).onDestroy(() => clearInterval(timer));
  }

  protected turn(enabled: boolean, status: SemanticStatus): Promise<void> {
    return this.run(() => this.desktop.setSemantic(enabled, status.model));
  }

  protected use(model: string, status: SemanticStatus): Promise<void> {
    return this.run(() => this.desktop.setSemantic(status.enabled, model));
  }

  protected pause(paused: boolean): Promise<void> {
    return this.run(() => this.desktop.pauseIndex(paused));
  }

  protected retry(status: SemanticStatus): Promise<void> {
    return this.run(() => this.desktop.setSemantic(status.enabled, status.model));
  }

  protected codeOf(error: Error): string {
    return errorCode(error.cause ?? error);
  }

  private async run(command: () => Promise<void>): Promise<void> {
    this.error.set(null);
    try {
      await command();
    } catch (error) {
      this.error.set(errorCode(error));
    }
    this.status.reload();
  }
}

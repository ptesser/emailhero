import { DatePipe, formatDate } from '@angular/common';
import {
  ChangeDetectionStrategy,
  Component,
  computed,
  DestroyRef,
  effect,
  inject,
  input,
  linkedSignal,
  LOCALE_ID,
  output,
  resource,
  signal,
  untracked,
} from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiLoader, TuiTextfield } from '@taiga-ui/core';
import {
  Account,
  Desktop,
  Draft,
  DraftContent,
  DraftKind,
  errorCode,
  ForwardedFile,
  MAX_MAIL_BYTES,
  MessageDetail,
  OutgoingFile,
} from '../../core/desktop';
import { Choice } from '../../shared/choice-group/choice-group';
import { ChoiceSelect } from '../../shared/choice-select/choice-select';
import { CommandError } from '../../shared/command-error/command-error';
import { RichEditor } from '../../shared/rich-editor/rich-editor';
import { MessageBody } from '../message-body/message-body';
import { OutgoingFiles } from '../outgoing-files/outgoing-files';
import { Recipients, RecipientFields } from '../recipient-fields/recipient-fields';
import { mailBody, quoteHtml, quotePieces, shortName } from './mail-body';

/** A mail to begin, from a message or not, or a draft to go on with. */
export type Opening =
  { kind: DraftKind; messageId: number | null; accountId: number } | { draft: Draft };

export interface SendRequest {
  draft: Draft;
  /** The body as the reader will see it. */
  html: string;
}

/** How long typing rests before the draft is saved. */
export const savePause = 800;

/** Under its message, reduced to a bar, or over the whole pane. */
export type ComposeSize = 'docked' | 'bar' | 'whole';

/** Errors that the recipients fields show. */
const fieldErrors = ['no-recipient', 'invalid-address'];

/** Writes a mail and keeps it as a draft while it is written. */
@Component({
  selector: 'app-compose-panel',
  imports: [
    ChoiceSelect,
    CommandError,
    DatePipe,
    FormsModule,
    MessageBody,
    OutgoingFiles,
    RecipientFields,
    RichEditor,
    TuiButton,
    TuiLoader,
    TuiTextfield,
  ],
  templateUrl: './compose-panel.html',
  styleUrl: './compose-panel.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: {
    '[class.bar]': "docked() && size() === 'bar'",
    '[class.whole]': "!docked() || size() === 'whole'",
  },
})
export class ComposePanel {
  private readonly desktop = inject(Desktop);
  private readonly locale = inject(LOCALE_ID);

  readonly opening = input.required<Opening>();
  /** The accounts that can send. */
  readonly accounts = input.required<readonly Account[]>();
  /** The message answered or forwarded, for the quote. */
  readonly original = input<MessageDetail | null>(null);
  /** Why the last send of this draft failed. */
  readonly failure = input<string | null>(null);
  readonly sendAsked = output<SendRequest>();
  readonly closed = output();

  protected readonly id = signal<number | null>(null);
  protected readonly accountId = signal(0);
  protected readonly content = signal<DraftContent | null>(null);
  protected readonly savedAt = signal<number | null>(null);
  protected readonly error = signal<string | null>(null);
  protected readonly discarding = signal(false);
  protected readonly size = signal<ComposeSize>('docked');
  /** A reply sits under its message; a new mail has the pane. */
  protected readonly docked = computed(() => this.original() !== null);
  protected readonly shownError = computed(() => this.error() ?? this.failure());

  private readonly kind = computed(() => this.content()?.kind);
  protected readonly foldable = computed(
    () => this.kind() === 'reply' || this.kind() === 'replyAll',
  );
  /** A reply shows its recipients in a line, until they are to be changed. */
  protected readonly fieldsOpen = linkedSignal(
    () => !this.foldable() || fieldErrors.includes(this.failure() ?? ''),
  );
  protected readonly addressees = computed(() => {
    const { to, cc, bcc } = this.recipients();
    return [...to, ...cc, ...bcc].map(shortName).join(', ');
  });

  private readonly signatureOf = resource({
    params: () => (this.content() ? this.accountId() : undefined),
    loader: ({ params }) => this.desktop.signature(params),
  });
  protected readonly signature = computed(() =>
    this.signatureOf.hasValue() ? this.signatureOf.value().html : '',
  );
  private readonly quoteDate = computed(() => {
    const original = this.original();
    return original ? formatDate(original.sentAt, 'medium', this.locale) : '';
  });
  protected readonly quote = computed(() =>
    quoteHtml(this.content()?.kind ?? 'new', this.original(), this.quoteDate()),
  );
  /** A reply can bring the message in, to answer it piece by piece. */
  protected readonly canCutQuote = computed(
    () => this.foldable() && this.quote() !== '' && !this.content()?.inlineQuote,
  );
  protected readonly recipients = computed<Recipients>(() => {
    const { to, cc, bcc } = this.content() ?? { to: [], cc: [], bcc: [] };
    return { to, cc, bcc };
  });
  protected readonly accountChoices = computed<Choice<number>[]>(() =>
    this.accounts().map((account) => ({ value: account.id, name: account.email })),
  );
  /** Wide enough for the longest address, with room for the chevron. */
  protected readonly senderWidth = computed(() => {
    const longest = Math.max(...this.accounts().map((account) => account.email.length));
    return `calc(${longest}ch + 5rem)`;
  });
  protected readonly from = computed(
    () => this.accounts().find((account) => account.id === this.accountId())?.email ?? '',
  );
  protected readonly tooLarge = computed(() => {
    const content = this.content();
    const bytes =
      (content?.files.reduce((sum, file) => sum + file.sizeBytes, 0) ?? 0) +
      (content?.forwarded.reduce((sum, file) => sum + (file.sizeBytes ?? 0), 0) ?? 0);
    return bytes > MAX_MAIL_BYTES;
  });
  protected readonly title = computed(() => {
    switch (this.content()?.kind) {
      case 'reply':
        return $localize`:@@compose.title-reply:Reply`;
      case 'replyAll':
        return $localize`:@@compose.title-reply-all:Reply to all`;
      case 'forward':
        return $localize`:@@compose.title-forward:Forward`;
      default:
        return $localize`:@@compose.title-new:New mail`;
    }
  });
  protected readonly editorLabel = $localize`:@@compose.text:Text of the mail`;
  protected readonly fromLabel = $localize`:@@compose.from:From`;

  private timer: ReturnType<typeof setTimeout> | undefined;
  /** Saves one after the other, so that a new draft is inserted once. */
  private saving: Promise<Draft | null> = Promise.resolve(null);

  constructor() {
    effect(() => {
      const opening = this.opening();
      untracked(() => void this.open(opening));
    });
    inject(DestroyRef).onDestroy(() => {
      if (this.timer !== undefined) void this.save();
    });
  }

  protected update(change: Partial<DraftContent>): void {
    this.content.update((content) => content && { ...content, ...change });
    this.discarding.set(false);
    this.error.set(null);
    clearTimeout(this.timer);
    this.timer = setTimeout(() => void this.save(), savePause);
  }

  protected cutQuote(): void {
    const original = this.original();
    if (!original) return;
    const html = this.content()?.html ?? '';
    this.update({ html: html + quotePieces(original, this.quoteDate()), inlineQuote: true });
  }

  protected changeAccount(accountId: number): void {
    this.accountId.set(accountId);
    this.update({});
  }

  protected async attach(): Promise<void> {
    await this.run(async () => {
      const files = await this.desktop.attachFiles({
        title: $localize`:@@compose.attach-title:Attach files`,
      });
      if (files.length) this.update({ files: [...(this.content()?.files ?? []), ...files] });
    });
  }

  protected async detach(file: OutgoingFile): Promise<void> {
    this.update({ files: (this.content()?.files ?? []).filter((kept) => kept.id !== file.id) });
    await this.run(() => this.desktop.detachFile(file.id));
  }

  protected dropForwarded(file: ForwardedFile): void {
    this.update({ forwarded: (this.content()?.forwarded ?? []).filter((kept) => kept !== file) });
  }

  protected async send(): Promise<void> {
    const content = this.content();
    if (!content) return;
    if (!content.to.length && !content.cc.length && !content.bcc.length) {
      this.error.set('no-recipient');
      this.fieldsOpen.set(true);
      return;
    }
    const draft = await this.save();
    if (draft) {
      const signature = content.signature ? this.signature() : null;
      const quote = content.inlineQuote ? '' : this.quote();
      this.sendAsked.emit({ draft, html: mailBody(content.html, signature, quote) });
    }
  }

  protected async close(): Promise<void> {
    if (this.timer !== undefined) await this.save();
    this.closed.emit();
  }

  protected async discard(): Promise<void> {
    clearTimeout(this.timer);
    this.timer = undefined;
    await this.saving;
    const id = this.id();
    await this.run(async () => {
      if (id !== null) await this.desktop.deleteDraft(id);
      this.closed.emit();
    });
  }

  private async open(opening: Opening): Promise<void> {
    await this.run(async () => {
      if ('draft' in opening) {
        this.show(opening.draft.id, opening.draft.accountId, opening.draft.content);
        this.savedAt.set(opening.draft.updatedAt);
        return;
      }
      const started = await this.desktop.startDraft(
        opening.kind,
        opening.messageId,
        opening.accountId,
      );
      const kept = (await this.desktop.drafts()).find(
        (draft) =>
          draft.content.kind === started.content.kind &&
          draft.content.original === started.content.original,
      );
      if (kept) {
        this.show(kept.id, kept.accountId, kept.content);
        this.savedAt.set(kept.updatedAt);
      } else {
        this.show(null, started.accountId, started.content);
        this.savedAt.set(null);
      }
    });
  }

  private show(id: number | null, accountId: number, content: DraftContent): void {
    this.id.set(id);
    this.accountId.set(accountId);
    this.content.set(content);
  }

  private save(): Promise<Draft | null> {
    clearTimeout(this.timer);
    this.timer = undefined;
    this.saving = this.saving.then(async () => {
      const content = this.content();
      if (!content) return null;
      try {
        const draft = await this.desktop.saveDraft(this.id(), this.accountId(), content);
        this.id.set(draft.id);
        this.savedAt.set(draft.updatedAt);
        return draft;
      } catch (error) {
        this.error.set(errorCode(error));
        return null;
      }
    });
    return this.saving;
  }

  private async run(command: () => Promise<void>): Promise<void> {
    this.error.set(null);
    try {
      await command();
    } catch (error) {
      this.error.set(errorCode(error));
    }
  }
}

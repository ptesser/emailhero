import { ChangeDetectionStrategy, Component, input, OnInit, output, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiCheckbox, TuiTextfield } from '@taiga-ui/core';
import { TuiTextarea } from '@taiga-ui/kit/components/textarea';
import { Signature } from '../../core/desktop';
import { MessageBody } from '../../messages/message-body/message-body';
import { RichEditor } from '../../shared/rich-editor/rich-editor';
import { Choice, ChoiceGroup } from '../../shared/choice-group/choice-group';

type Mode = 'editor' | 'html';

/** Tags the editor keeps; HTML with others opens as source, so nothing is lost on opening. */
const editorTags = new Set(['p', 'br', 'strong', 'b', 'em', 'i', 'a', 'ul', 'ol', 'li']);

export function fitsTheEditor(html: string): boolean {
  return [...html.matchAll(/<\/?([a-z][a-z0-9]*)/gi)].every((tag) =>
    editorTags.has(tag[1].toLowerCase()),
  );
}

@Component({
  selector: 'app-signature-form',
  imports: [
    FormsModule,
    TuiButton,
    TuiCheckbox,
    TuiTextarea,
    TuiTextfield,
    ChoiceGroup,
    MessageBody,
    RichEditor,
  ],
  templateUrl: './signature-form.html',
  styleUrl: './signature-form.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SignatureForm implements OnInit {
  readonly signature = input.required<Signature>();
  readonly saved = output<Signature>();
  readonly cancelled = output();

  protected readonly mode = signal<Mode>('editor');
  protected readonly html = signal('');
  protected readonly onReplies = signal(false);

  protected readonly modes: readonly Choice<Mode>[] = [
    { value: 'editor', name: $localize`:@@signature.mode-editor:Editor` },
    { value: 'html', name: $localize`:@@signature.mode-html:HTML` },
  ];
  protected readonly fitsTheEditor = fitsTheEditor;
  protected readonly label = $localize`:@@signature.label:Signature`;

  ngOnInit(): void {
    const { html, onReplies } = this.signature();
    this.html.set(html);
    this.onReplies.set(onReplies);
    this.mode.set(fitsTheEditor(html) ? 'editor' : 'html');
  }

  protected save(): void {
    this.saved.emit({ html: this.html().trim(), onReplies: this.onReplies() });
  }
}

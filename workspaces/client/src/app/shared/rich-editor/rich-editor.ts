import {
  afterNextRender,
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  effect,
  ElementRef,
  inject,
  input,
  model,
  signal,
  viewChild,
} from '@angular/core';
import { FormsModule } from '@angular/forms';
import { TuiButton, TuiTextfield } from '@taiga-ui/core';
import { Editor } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { quotePiece } from './quote-piece';

interface Marks {
  bold: boolean;
  italic: boolean;
  link: boolean;
  bullets: boolean;
  numbers: boolean;
}

const pieceLabels = {
  answer: $localize`:@@rich-editor.answer-here:Reply here`,
  remove: $localize`:@@rich-editor.remove-piece:Remove this piece`,
};

const none: Marks = { bold: false, italic: false, link: false, bullets: false, numbers: false };

/**
 * Text with bold, italic, links and lists, as HTML. Built on tiptap: Taiga's own editor needs
 * about forty packages of peers for the few marks mail asks for.
 */
@Component({
  selector: 'app-rich-editor',
  imports: [FormsModule, TuiButton, TuiTextfield],
  templateUrl: './rich-editor.html',
  styleUrl: './rich-editor.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RichEditor {
  /** Empty when there is no text. */
  readonly html = model('');
  readonly label = input.required<string>();

  protected readonly marks = signal(none);
  protected readonly linking = signal(false);
  protected readonly address = signal('');

  private readonly area = viewChild.required<ElementRef<HTMLElement>>('area');
  private editor: Editor | null = null;

  constructor() {
    afterNextRender(() => {
      this.editor = new Editor({
        element: this.area().nativeElement,
        extensions: [
          StarterKit.configure({
            blockquote: false,
            code: false,
            codeBlock: false,
            heading: false,
            horizontalRule: false,
            strike: false,
            underline: false,
            link: { openOnClick: false, autolink: true, defaultProtocol: 'https' },
          }),
          quotePiece(pieceLabels),
        ],
        content: this.html(),
        editorProps: {
          attributes: { role: 'textbox', 'aria-multiline': 'true', 'aria-label': this.label() },
        },
        onUpdate: ({ editor }) => this.html.set(editor.isEmpty ? '' : editor.getHTML()),
        onTransaction: ({ editor }) =>
          this.marks.set({
            bold: editor.isActive('bold'),
            italic: editor.isActive('italic'),
            link: editor.isActive('link'),
            bullets: editor.isActive('bulletList'),
            numbers: editor.isActive('orderedList'),
          }),
      });
    });
    effect(() => {
      const html = this.html();
      const editor = this.editor;
      if (editor && html !== (editor.isEmpty ? '' : editor.getHTML())) {
        editor.commands.setContent(html, { emitUpdate: false });
      }
    });
    inject(DestroyRef).onDestroy(() => this.editor?.destroy());
  }

  protected toggle(mark: 'bold' | 'italic' | 'bullets' | 'numbers'): void {
    const chain = this.editor?.chain().focus();
    if (!chain) {
      return;
    }
    const commands = {
      bold: () => chain.toggleBold(),
      italic: () => chain.toggleItalic(),
      bullets: () => chain.toggleBulletList(),
      numbers: () => chain.toggleOrderedList(),
    };
    commands[mark]().run();
  }

  protected link(): void {
    if (this.marks().link) {
      this.editor?.chain().focus().extendMarkRange('link').unsetLink().run();
      return;
    }
    this.address.set('');
    this.linking.set(true);
  }

  protected addLink(): void {
    const address = this.address().trim();
    this.linking.set(false);
    if (address) {
      const href = /^(https?:|mailto:)/i.test(address) ? address : `https://${address}`;
      this.editor?.chain().focus().extendMarkRange('link').setLink({ href }).run();
    }
  }
}

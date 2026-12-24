import Blockquote from '@tiptap/extension-blockquote';

export interface PieceLabels {
  answer: string;
  remove: string;
}

/** How mail readers that do not style quotes still show one. */
const quoteStyle = 'margin:0 0 0 0.8ex;border-left:1px solid #ccc;padding-left:1ex';

function button(text: string, className: string, label = text): HTMLButtonElement {
  const element = document.createElement('button');
  element.type = 'button';
  element.className = className;
  element.textContent = text;
  element.setAttribute('aria-label', label);
  return element;
}

/** A quoted piece, which can be taken away or answered right under it. */
export function quotePiece(labels: PieceLabels) {
  return Blockquote.extend({
    addNodeView() {
      return ({ editor, getPos }) => {
        const dom = document.createElement('div');
        dom.className = 'piece';
        const contentDOM = document.createElement('blockquote');
        const tools = document.createElement('div');
        tools.className = 'piece-tools';
        tools.contentEditable = 'false';
        const answer = button(`+ ${labels.answer}`, 'answer', labels.answer);
        const remove = button('×', 'remove', labels.remove);
        tools.append(answer, remove);
        dom.append(contentDOM, tools);

        const range = () => {
          const from = getPos();
          const node = from === undefined ? null : editor.state.doc.nodeAt(from);
          return from === undefined || !node ? null : { from, to: from + node.nodeSize };
        };
        answer.addEventListener('click', () => {
          const at = range();
          if (at) {
            editor
              .chain()
              .insertContentAt(at.to, { type: 'paragraph' })
              .setTextSelection(at.to + 1)
              .focus()
              .run();
          }
        });
        remove.addEventListener('click', () => {
          const at = range();
          if (at) editor.chain().deleteRange(at).focus().run();
        });

        return {
          dom,
          contentDOM,
          stopEvent: (event) => tools.contains(event.target as Node),
          ignoreMutation: (mutation) =>
            mutation.type !== 'selection' && tools.contains(mutation.target),
        };
      };
    },
  }).configure({ HTMLAttributes: { style: quoteStyle } });
}

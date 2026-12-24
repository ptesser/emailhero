// the test browser has no media queries, which Taiga reads
window.matchMedia ??= () =>
  ({
    matches: false,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  }) as never;

// nor editing commands, with which Taiga types the option picked into a combo box
document.execCommand ??= (command: string, _ui?: boolean, text?: string) => {
  const field = document.activeElement;
  if (!(field instanceof HTMLInputElement)) return false;
  field.value = command === 'insertText' ? (text ?? '') : '';
  field.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: command }));
  return true;
};

// nor layout, which the editor and the chip field ask for when they scroll to the caret
Element.prototype.scrollTo ??= () => undefined;
Range.prototype.getClientRects ??= () => [] as never;
Range.prototype.getBoundingClientRect ??= () => new DOMRect();

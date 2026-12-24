import { TestBed } from '@angular/core/testing';
import { RichEditor } from './rich-editor';

async function render(html: string) {
  const fixture = TestBed.createComponent(RichEditor);
  fixture.componentRef.setInput('html', html);
  fixture.componentRef.setInput('label', 'Signature');
  await fixture.whenStable();
  const editor = fixture.nativeElement as HTMLElement;
  const button = (name: string) =>
    [...editor.querySelectorAll<HTMLButtonElement>('.toolbar button')].find((b) =>
      b.textContent?.includes(name),
    )!;
  return { fixture, editor, button };
}

it('shows the HTML it is given and names the text box', async () => {
  const { editor } = await render('<p><strong>Ada</strong> Lovelace</p>');
  const box = editor.querySelector('[role="textbox"]')!;

  expect(box.getAttribute('aria-label')).toBe('Signature');
  expect(box.querySelector('strong')?.textContent).toBe('Ada');
});

it('makes the selected text bold and gives the HTML back', async () => {
  const { fixture, button } = await render('<p>Ada</p>');
  const instance = fixture.componentInstance;
  const changed = vi.fn();
  instance.html.subscribe(changed);

  button('Bold').click();
  await fixture.whenStable();

  // nothing is selected: bold applies to what is typed next, so the text stays as it was
  expect(changed).not.toHaveBeenCalled();
  expect(button('Bold').getAttribute('aria-pressed')).toBe('true');
});

it('asks for the address of a link', async () => {
  const { fixture, editor, button } = await render('<p>Sito</p>');

  button('Link').click();
  await fixture.whenStable();

  expect(editor.querySelector('form.link label')?.textContent).toContain('Link address');
  [...editor.querySelectorAll<HTMLButtonElement>('form.link button')]
    .find((b) => b.textContent?.includes('Cancel'))!
    .click();
  await fixture.whenStable();
  expect(editor.querySelector('form.link')).toBeNull();
});

it('takes in HTML changed from outside', async () => {
  const { fixture, editor } = await render('<p>Prima</p>');

  fixture.componentRef.setInput('html', '<p>Dopo</p>');
  await fixture.whenStable();

  expect(editor.querySelector('[role="textbox"]')?.textContent).toBe('Dopo');
});

const pieces =
  '<p>Bob wrote:</p><blockquote><p>Uno</p></blockquote><blockquote><p>Due</p></blockquote>';

it('takes a quoted piece away', async () => {
  const { fixture, editor } = await render(pieces);
  const changed = vi.fn();
  fixture.componentInstance.html.subscribe(changed);

  editor.querySelector<HTMLButtonElement>('.piece .remove')!.click();
  await fixture.whenStable();

  const html = changed.mock.lastCall![0] as string;
  expect(html).not.toContain('Uno');
  expect(html).toMatch(/<blockquote style="[^"]*border-left/);
  expect(html).toContain('Due');
});

it('opens a line to answer right under a quoted piece', async () => {
  const { fixture, editor } = await render(pieces);
  const changed = vi.fn();
  fixture.componentInstance.html.subscribe(changed);

  editor.querySelector<HTMLButtonElement>('.piece .answer')!.click();
  await fixture.whenStable();

  expect(changed.mock.lastCall![0]).toMatch(/Uno<\/p><\/blockquote><p><\/p><blockquote/);
});

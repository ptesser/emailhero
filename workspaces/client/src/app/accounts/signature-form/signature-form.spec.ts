import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Signature } from '../../core/desktop';
import { fitsTheEditor, SignatureForm } from './signature-form';

async function render(signature: Signature) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(SignatureForm);
  fixture.componentRef.setInput('signature', signature);
  await fixture.whenStable();
  const form = fixture.nativeElement as HTMLElement;
  const saved = vi.fn();
  fixture.componentInstance.saved.subscribe(saved);
  const choose = async (name: string) => {
    [...form.querySelectorAll<HTMLButtonElement>('app-choice-group button')]
      .find((button) => button.textContent?.includes(name))!
      .click();
    await fixture.whenStable();
  };
  return { fixture, form, saved, choose };
}

it('opens in the editor a signature it can keep whole', async () => {
  const { form } = await render({ html: '<p><b>Ada</b></p>', onReplies: false });

  expect(form.querySelector('app-rich-editor')).not.toBeNull();
  expect(form.querySelector('textarea')).toBeNull();
});

it('opens as HTML a signature the editor would simplify, and shows it isolated', async () => {
  const html = '<table><tr><td style="color:red">Ada</td></tr></table>';
  const { form, saved } = await render({ html, onReplies: true });

  expect(form.querySelector('textarea')?.value).toBe(html);
  expect(form.querySelector('.hint')?.textContent).toContain('keeps only bold');
  expect(form.querySelector('.preview app-message-body')).not.toBeNull();
  form.querySelector<HTMLButtonElement>('button[type="submit"]')!.click();

  expect(saved).toHaveBeenCalledExactlyOnceWith({ html, onReplies: true });
});

it('switches between the editor and the HTML', async () => {
  const { form, choose } = await render({ html: '', onReplies: false });

  await choose('HTML');
  expect(form.querySelector('textarea')).not.toBeNull();
  expect(form.querySelector('.preview')).toBeNull();
  await choose('Editor');
  expect(form.querySelector('app-rich-editor')).not.toBeNull();
});

it('tells which HTML the editor keeps', () => {
  expect(fitsTheEditor('<p>Ada <a href="x">sito</a><br></p><ul><li>1</li></ul>')).toBe(true);
  expect(fitsTheEditor('<div><img src="logo.png"></div>')).toBe(false);
});

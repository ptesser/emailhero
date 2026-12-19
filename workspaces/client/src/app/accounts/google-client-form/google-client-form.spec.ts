import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { GoogleClientInfo, NewGoogleClient } from '../../core/desktop';
import { GoogleClientForm } from './google-client-form';

async function render(current: GoogleClientInfo | null = null) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(GoogleClientForm);
  fixture.componentRef.setInput('current', current);
  const saved: NewGoogleClient[] = [];
  fixture.componentInstance.saved.subscribe((client) => saved.push(client));
  await fixture.whenStable();
  const form = fixture.nativeElement as HTMLElement;
  const field = (name: string) => form.querySelector<HTMLInputElement>(`[name=${name}]`)!;
  const submit = form.querySelector<HTMLButtonElement>('[type=submit]')!;
  const type = async (name: string, value: string) => {
    field(name).value = value;
    field(name).dispatchEvent(new Event('input'));
    await fixture.whenStable();
  };
  return { field, saved, submit, type };
}

it('saves the trimmed client, without a secret when there is none', async () => {
  const { saved, submit, type } = await render();
  expect(submit.disabled).toBe(true);

  await type('clientId', ' c1 ');
  submit.click();
  await type('clientSecret', 's1 ');
  submit.click();

  expect(saved).toEqual([
    { clientId: 'c1', clientSecret: null },
    { clientId: 'c1', clientSecret: 's1' },
  ]);
});

it('starts from the client in use and hides the secret', async () => {
  const { field } = await render({ clientId: 'c1', hasSecret: true });

  expect(field('clientId').value).toBe('c1');
  expect(field('clientSecret').value).toBe('');
  expect(field('clientSecret').type).toBe('password');
});

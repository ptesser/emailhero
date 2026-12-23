import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { Recipients, RecipientFields } from './recipient-fields';

async function render(recipients: Recipients) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(RecipientFields);
  fixture.componentRef.setInput('recipients', recipients);
  await fixture.whenStable();
  const fields = fixture.nativeElement as HTMLElement;
  const changed = vi.fn();
  fixture.componentInstance.changed.subscribe(changed);
  return { fixture, fields, changed };
}

it('shows each address as a chip, and Cc and Bcc only when asked for', async () => {
  const { fixture, fields } = await render({ to: ['bob@shop.example'], cc: [], bcc: [] });

  expect(fields.querySelector('tui-input-chip')?.textContent).toContain('bob@shop.example');
  expect(fields.querySelectorAll('input[tuiInputChip]').length).toBe(1);
  fields.querySelector<HTMLElement>('.copies')!.click();
  await fixture.whenStable();

  expect(fields.querySelectorAll('input[tuiInputChip]').length).toBe(3);
});

it('opens with Cc when the mail already has copies', async () => {
  const { fields } = await render({ to: [], cc: ['team@example.com'], bcc: [] });

  expect(fields.querySelector('.copies')).toBeNull();
  expect(fields.textContent).toContain('team@example.com');
});

it('adds an address typed and confirmed with Enter', async () => {
  const { fixture, fields, changed } = await render({ to: [], cc: [], bcc: [] });
  const input = fields.querySelector<HTMLInputElement>('input[tuiInputChip]')!;

  input.value = 'carla@example.com';
  input.dispatchEvent(new Event('input'));
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  await fixture.whenStable();

  expect(changed).toHaveBeenCalledWith({ to: ['carla@example.com'], cc: [], bcc: [] });
});

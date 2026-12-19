import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { TagLabel } from '../../core/desktop';
import { TagForm } from './tag-form';

async function render(tag: TagLabel | null) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(TagForm);
  fixture.componentRef.setInput('tag', tag);
  const saved = vi.fn();
  fixture.componentInstance.saved.subscribe(saved);
  await fixture.whenStable();
  return { fixture, form: fixture.nativeElement as HTMLElement, saved };
}

it('changes the name and the colour of a tag', async () => {
  const { form, saved } = await render({ id: 1, name: 'Urgent', color: 2 });
  const colors = form.querySelectorAll<HTMLInputElement>('[type=radio]');
  expect(colors[2].checked).toBe(true);

  colors[5].click();
  form.querySelector<HTMLElement>('[type=submit]')!.click();

  expect(saved).toHaveBeenCalledWith({ name: 'Urgent', color: 5 });
});

it('asks only the name of a new tag, and not an empty one', async () => {
  const { form } = await render(null);

  expect(form.querySelector('[type=radio]')).toBeNull();
  expect(form.querySelector<HTMLButtonElement>('[type=submit]')!.disabled).toBe(true);
});

import { TestBed } from '@angular/core/testing';
import { TagFilter } from './tag-filter';

it('puts a tag in the search and takes it out', async () => {
  const fixture = TestBed.createComponent(TagFilter);
  fixture.componentRef.setInput('tags', [
    { id: 1, name: 'To pay', color: 0, messages: 1, accounts: [] },
  ]);
  fixture.componentRef.setInput('query', 'invoice');
  await fixture.whenStable();
  const button = (fixture.nativeElement as HTMLElement).querySelector('button')!;

  button.click();
  await fixture.whenStable();
  expect(fixture.componentInstance.query()).toBe('invoice tag:"To pay"');
  expect(button.getAttribute('aria-pressed')).toBe('true');

  button.click();
  expect(fixture.componentInstance.query()).toBe('invoice');
});

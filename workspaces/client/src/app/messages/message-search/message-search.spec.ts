import { TestBed } from '@angular/core/testing';
import { provideTaiga } from '@taiga-ui/core';
import { MessageSearch } from './message-search';

async function render(query: string) {
  TestBed.configureTestingModule({ providers: [provideTaiga()] });
  const fixture = TestBed.createComponent(MessageSearch);
  fixture.componentRef.setInput('query', query);
  await fixture.whenStable();
  return { fixture, search: fixture.nativeElement as HTMLElement };
}

it('hands over what is typed', async () => {
  const { fixture, search } = await render('');
  const input = search.querySelector('input')!;

  input.value = 'invoice';
  input.dispatchEvent(new Event('input'));

  expect(fixture.componentInstance.query()).toBe('invoice');
});

it('adds an example to the search', async () => {
  const { fixture, search } = await render('invoice');

  const examples = [...search.querySelectorAll('button')];
  examples.find((button) => button.textContent.includes('is:unread'))!.click();

  expect(fixture.componentInstance.query()).toBe('invoice is:unread');
});

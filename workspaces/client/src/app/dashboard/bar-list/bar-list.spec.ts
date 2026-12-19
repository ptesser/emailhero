import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { BarList } from './bar-list';

it('compares the values and links to the messages', async () => {
  TestBed.configureTestingModule({ providers: [provideRouter([])] });
  const fixture = TestBed.createComponent(BarList);
  fixture.componentRef.setInput('bars', [
    { name: 'Bob', detail: 'bob@example.com', value: 2000, params: { query: 'from:bob' } },
    { name: 'Eve', value: 500, params: { query: 'from:eve' } },
  ]);
  await fixture.whenStable();
  const list = fixture.nativeElement as HTMLElement;

  const shares = [...list.querySelectorAll<HTMLElement>('.value')].map((value) =>
    value.style.getPropertyValue('--share'),
  );
  expect(shares).toEqual(['1', '0.25']);
  expect(list.textContent).toContain('2,000');
  expect(list.querySelector('a')?.getAttribute('href')).toBe('/messages?query=from:bob');
});

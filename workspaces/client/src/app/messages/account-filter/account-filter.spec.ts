import { TestBed } from '@angular/core/testing';
import { AccountFilter } from './account-filter';

it('picks one account and goes back to all', async () => {
  const fixture = TestBed.createComponent(AccountFilter);
  fixture.componentRef.setInput('accounts', [
    { id: 7, provider: 'gmail', email: 'ada@example.com', connected: true },
  ]);
  await fixture.whenStable();
  const [all, ada] = (fixture.nativeElement as HTMLElement).querySelectorAll('button');

  ada.click();
  await fixture.whenStable();
  expect(fixture.componentInstance.selected()).toBe(7);
  expect(ada.getAttribute('aria-pressed')).toBe('true');

  all.click();
  expect(fixture.componentInstance.selected()).toBeNull();
});

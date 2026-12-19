import { TestBed } from '@angular/core/testing';
import { AccountError } from './account-error';

it.each([
  ['api-disabled', 'Gmail API is not enabled'],
  ['rejected', 'client secret'],
  ['something new', 'Something went wrong'],
])('explains %s', async (code, text) => {
  const fixture = TestBed.createComponent(AccountError);
  fixture.componentRef.setInput('code', code);
  await fixture.whenStable();

  const alert = (fixture.nativeElement as HTMLElement).querySelector('[role=alert]');
  expect(alert?.textContent).toContain(text);
});

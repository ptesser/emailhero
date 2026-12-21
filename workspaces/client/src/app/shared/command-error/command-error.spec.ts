import { TestBed } from '@angular/core/testing';
import { CommandError } from './command-error';

it.each([
  ['api-disabled', 'Gmail API is not enabled'],
  ['rejected', 'client secret'],
  ['damaged-export', 'This file is damaged'],
  ['something new', 'Something went wrong'],
])('explains %s', async (code, text) => {
  const fixture = TestBed.createComponent(CommandError);
  fixture.componentRef.setInput('code', code);
  await fixture.whenStable();

  const alert = (fixture.nativeElement as HTMLElement).querySelector('[role=alert]');
  expect(alert?.textContent).toContain(text);
});

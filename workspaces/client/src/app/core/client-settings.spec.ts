import { TestBed } from '@angular/core/testing';
import { ClientSettings } from './client-settings';

afterEach(() => localStorage.clear());

it('carries the known settings and nothing else', () => {
  localStorage.setItem('language', 'it');
  localStorage.setItem('tuiDark', 'true');
  localStorage.setItem('filters', '{"place":"all"}');
  localStorage.setItem('topic', 'fatture');
  const settings = TestBed.inject(ClientSettings);

  // other spec files share the storage, and may still write to it
  const read = settings.read();
  expect(read).toMatchObject({ language: 'it', tuiDark: 'true', filters: '{"place":"all"}' });
  expect(read).not.toHaveProperty('topic');

  localStorage.clear();
  settings.restore({ layout: 'rows', topic: 'x', sidebarWidth: 300 });
  expect([localStorage.getItem('layout'), localStorage.getItem('topic')]).toEqual(['rows', null]);
  expect(localStorage.getItem('sidebarWidth')).toBeNull();
});

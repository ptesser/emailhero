import { TestBed } from '@angular/core/testing';
import { FileSizePipe } from './file-size';

it.each([
  [0, '0 byte'],
  [999, '999 byte'],
  [1500, '1.5 kB'],
  [2_000_000, '2 MB'],
])('writes %d bytes as %s', (bytes, text) => {
  const pipe = TestBed.runInInjectionContext(() => new FileSizePipe());

  expect(pipe.transform(bytes)).toBe(text);
});

import { contrast, readableText } from './readable-text';

it('measures the contrast as WCAG does', () => {
  expect(contrast('#ffffff', '#000000')).toBeCloseTo(21);
  expect(contrast('#fad165', '#ffffff')).toBeCloseTo(1.46, 2);
});

it('keeps the colour of Gmail when it reads well, and changes it when it does not', () => {
  expect(readableText('#000000', '#ffffff')).toBe('#ffffff');
  expect(readableText('#fad165', '#ffffff')).toBe('#1b1f3b');
  expect(readableText('#285bac', '#c9daf8')).toBe('#c9daf8');
  expect(readableText('#0b4f30', null)).toBe('#ffffff');
});
